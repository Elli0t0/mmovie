//! Background metadata job: match pending titles against TMDB, fill
//! details/episodes, cache images. DB lock only for short queries.
//!
//! Failure rules: network/search failure leaves title `pending` (never
//! `not_found`); only a successful search with no confident hit marks
//! `not_found`. Image failures counted, repairable later. Duplicate
//! TMDB ids merge into the existing row.

use crate::error::{CoreError, Result};
use crate::images::ImageCache;
use crate::tmdb::models::{MovieDetails, SearchHit, TvDetails};
use crate::tmdb::{matcher::pick_best, Tmdb};
use rusqlite::{params, Connection, OptionalExtension};
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct EnrichSummary {
    pub matched: usize,
    pub not_found: usize,
    pub failed: usize,
    pub images_failed: usize,
}

impl EnrichSummary {
    pub fn merge(&mut self, other: EnrichSummary) {
        self.matched += other.matched;
        self.not_found += other.not_found;
        self.failed += other.failed;
        self.images_failed += other.images_failed;
    }
}

struct Pending {
    id: i64,
    kind: String,
    title: String,
    year: Option<u16>,
}

fn pending_titles(conn: &Connection) -> Result<Vec<Pending>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, COALESCE(parsed_title, title), year FROM titles \
         WHERE match_status = 'pending' AND hidden = 0 ORDER BY id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Pending {
            id: r.get(0)?,
            kind: r.get(1)?,
            title: r.get(2)?,
            year: r.get::<_, Option<i64>>(3)?.map(|y| y as u16),
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Cast JSON with local photo paths (`profile`, relative to image dir)
/// alongside the TMDB `profile_path`. `profiles` aligns with `cast`.
fn cast_json(cast: &[crate::tmdb::models::CastMember], profiles: &[Option<String>]) -> String {
    let items: Vec<serde_json::Value> = cast
        .iter()
        .take(20)
        .enumerate()
        .map(|(i, c)| {
            serde_json::json!({
                "name": c.name,
                "character": c.character,
                "profile_path": c.profile_path,
                "profile": profiles.get(i).cloned().flatten(),
            })
        })
        .collect();
    serde_json::Value::Array(items).to_string()
}

/// Titles enriched at once. TMDB API calls (search/details) are the
/// scarce resource; 8 in flight is well within TMDB limits and turns
/// 435 sequential round-trip chains into ~55 waves.
const ENRICH_CONCURRENCY: usize = 8;
/// Image downloads in flight across all titles (poster + 2 backdrop
/// sizes + up to 15 cast photos per title would otherwise burst to
/// 8 x 18 = 144 sockets through the user's proxy/VPN).
const IMAGE_CONCURRENCY: usize = 24;

/// Shared, cloneable image downloader with a global concurrency gate.
#[derive(Clone)]
struct ImageFetcher {
    tmdb: Arc<Tmdb>,
    images: Arc<ImageCache>,
    gate: Arc<Semaphore>,
}

impl ImageFetcher {
    fn new(tmdb: Arc<Tmdb>, images: Arc<ImageCache>) -> Self {
        Self {
            tmdb,
            images,
            gate: Arc::new(Semaphore::new(IMAGE_CONCURRENCY)),
        }
    }

    fn from_refs(tmdb: &Tmdb, images: &ImageCache) -> Self {
        Self::new(Arc::new(tmdb.clone()), Arc::new(images.clone()))
    }

    /// Fetch one image; error is logged and reported for counting.
    async fn image(&self, kind: &str, path: &Option<String>) -> (Option<String>, bool) {
        let Some(path) = path else {
            return (None, false);
        };
        let _permit = self.gate.acquire().await.ok();
        match self.images.ensure(self.tmdb.http(), kind, path).await {
            Ok(p) => (p, false),
            Err(e) => {
                eprintln!("mmovie: image download failed ({kind}{path}): {e}");
                (None, true)
            }
        }
    }

    /// Backdrop at both sizes concurrently: w1280 + w780 thumb.
    async fn backdrop(&self, path: &Option<String>) -> (Option<String>, usize) {
        let ((backdrop, bf), (_, tf)) = tokio::join!(
            self.image("backdrops", path),
            self.image("backdrops_sm", path)
        );
        (backdrop, bf as usize + tf as usize)
    }

    /// Cast photos (top 15, w185) downloaded concurrently (gated),
    /// order preserved. Returns (cast_json, download failures).
    async fn cast(&self, cast: &[crate::tmdb::models::CastMember]) -> (String, usize) {
        let mut set = tokio::task::JoinSet::new();
        for (i, c) in cast.iter().take(15).enumerate() {
            let (me, path) = (self.clone(), c.profile_path.clone());
            set.spawn(async move { (i, me.image("cast", &path).await) });
        }
        let mut profiles: Vec<Option<String>> = vec![None; cast.len().min(15)];
        let mut failed = 0usize;
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok((i, (local, f))) => {
                    failed += f as usize;
                    profiles[i] = local;
                }
                Err(e) => {
                    eprintln!("mmovie: cast photo task failed: {e}");
                    failed += 1;
                }
            }
        }
        (cast_json(cast, &profiles), failed)
    }

    /// Poster + backdrop + cast photos, all concurrent.
    async fn title_images(
        &self,
        poster_path: &Option<String>,
        backdrop_path: &Option<String>,
        cast: &[crate::tmdb::models::CastMember],
    ) -> (
        (Option<String>, bool),
        (Option<String>, usize),
        (String, usize),
    ) {
        tokio::join!(
            self.image("posters", poster_path),
            self.backdrop(backdrop_path),
            self.cast(cast)
        )
    }

    fn ambient(&self, poster: &Option<String>) -> Option<String> {
        poster.as_deref().and_then(|p| self.images.ambient_for(p))
    }
}

fn genres_json(genres: &[crate::tmdb::models::Genre]) -> String {
    let names: Vec<&str> = genres.iter().map(|g| g.name.as_str()).collect();
    serde_json::to_string(&names).unwrap_or_default()
}

fn year_of(date: &Option<String>) -> Option<u16> {
    date.as_deref()
        .and_then(|d| d.get(..4))
        .and_then(|y| y.parse().ok())
}

pub struct MatchFields {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<u16>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub tagline: Option<String>,
    pub runtime_min: Option<i64>,
    pub genres_json: String,
    pub cast_json: String,
    pub rating: Option<f64>,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub franchise_id: Option<i64>,
    pub franchise_name: Option<String>,
    pub ambient_rgb: Option<String>,
    /// IMDb id, or Some("") when TMDB has none (tried sentinel).
    pub imdb_id: Option<String>,
}

/// Normalise a TMDB IMDb id: valid "tt…" kept, anything else becomes
/// the '' sentinel so repair does not re-ask TMDB forever.
fn clean_imdb(id: &Option<String>) -> Option<String> {
    Some(match id {
        Some(v) if v.starts_with("tt") && v.len() > 2 => v.clone(),
        _ => String::new(),
    })
}

impl MatchFields {
    fn from_movie(
        d: &MovieDetails,
        poster: Option<String>,
        backdrop: Option<String>,
        cast_json: String,
        ambient_rgb: Option<String>,
    ) -> Self {
        Self {
            tmdb_id: d.id,
            title: d.title.clone(),
            original_title: d.original_title.clone(),
            year: year_of(&d.release_date),
            release_date: d.release_date.clone(),
            overview: d.overview.clone(),
            tagline: d.tagline.clone(),
            runtime_min: d.runtime,
            genres_json: genres_json(&d.genres),
            cast_json,
            rating: d.vote_average,
            poster,
            backdrop,
            franchise_id: d.belongs_to_collection.as_ref().map(|c| c.id),
            franchise_name: d.belongs_to_collection.as_ref().map(|c| c.name.clone()),
            ambient_rgb,
            imdb_id: clean_imdb(&d.imdb_id),
        }
    }
    fn from_tv(
        d: &TvDetails,
        poster: Option<String>,
        backdrop: Option<String>,
        cast_json: String,
        ambient_rgb: Option<String>,
    ) -> Self {
        Self {
            tmdb_id: d.id,
            title: d.name.clone(),
            original_title: d.original_name.clone(),
            year: year_of(&d.first_air_date),
            release_date: d.first_air_date.clone(),
            overview: d.overview.clone(),
            tagline: d.tagline.clone(),
            runtime_min: d.episode_run_time.first().copied(),
            genres_json: genres_json(&d.genres),
            cast_json,
            rating: d.vote_average,
            poster,
            backdrop,
            franchise_id: None,
            franchise_name: None,
            ambient_rgb,
            imdb_id: clean_imdb(&d.external_ids.as_ref().and_then(|e| e.imdb_id.clone())),
        }
    }
}

/// Move everything from `dup` into `keep`, then delete `dup`.
fn merge_into(conn: &Connection, dup: i64, keep: i64) -> Result<()> {
    conn.execute(
        "UPDATE files SET title_id = ?1 WHERE title_id = ?2",
        params![keep, dup],
    )?;
    let eps: Vec<(i64, i64, i64)> = {
        let mut st =
            conn.prepare("SELECT id, season, episode FROM episodes WHERE series_id = ?1")?;
        let mapped = st.query_map([dup], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let mut v = Vec::new();
        for r in mapped {
            v.push(r?);
        }
        v
    };
    for (eid, season, episode) in eps {
        let same: Option<i64> = conn
            .query_row(
                "SELECT id FROM episodes WHERE series_id = ?1 AND season = ?2 AND episode = ?3",
                params![keep, season, episode],
                |r| r.get(0),
            )
            .optional()?;
        match same {
            Some(k) => {
                conn.execute(
                    "UPDATE files SET episode_id = ?1 WHERE episode_id = ?2",
                    params![k, eid],
                )?;
            }
            None => {
                conn.execute(
                    "UPDATE episodes SET series_id = ?1 WHERE id = ?2",
                    params![keep, eid],
                )?;
            }
        }
    }
    conn.execute(
        "INSERT OR IGNORE INTO collection_items (collection_id, title_id, position) \
         SELECT collection_id, ?1, position FROM collection_items WHERE title_id = ?2",
        params![keep, dup],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO user_data (title_id, rating, notes, favorite) \
         SELECT ?1, rating, notes, favorite FROM user_data WHERE title_id = ?2",
        params![keep, dup],
    )?;
    conn.execute("DELETE FROM titles WHERE id = ?1", [dup])?;
    Ok(())
}

/// Save a match, merging into an existing row if this TMDB id is
/// already known. Returns the id that survives.
fn save_match(
    conn: &Connection,
    title_id: i64,
    kind: &str,
    f: &MatchFields,
    status: &str,
) -> Result<i64> {
    let tx = conn.unchecked_transaction()?;
    let dup: Option<i64> = tx
        .query_row(
            "SELECT id FROM titles WHERE kind = ?1 AND tmdb_id = ?2 AND id <> ?3",
            params![kind, f.tmdb_id, title_id],
            |r| r.get(0),
        )
        .optional()?;
    let target = match dup {
        Some(keep) => {
            merge_into(&tx, title_id, keep)?;
            keep
        }
        None => title_id,
    };
    tx.execute(
        "UPDATE titles SET tmdb_id = ?1, title = ?2, original_title = ?3, year = ?4, \
         overview = ?5, tagline = ?6, runtime_min = ?7, genres = ?8, cast_json = ?9, \
         tmdb_rating = ?10, poster_path = COALESCE(?11, poster_path), \
         backdrop_path = COALESCE(?12, backdrop_path), match_status = ?13, \
         release_date = COALESCE(?14, release_date), franchise_id = ?15, \
         franchise_name = ?16, ambient_rgb = COALESCE(?17, ambient_rgb), \
         imdb_rating = CASE WHEN ?18 IS NOT NULL AND ?18 <> '' AND ?18 IS NOT imdb_id \
                            THEN NULL ELSE imdb_rating END, \
         imdb_id = CASE WHEN ?18 IS NOT NULL AND ?18 <> '' THEN ?18 \
                        WHEN imdb_id IS NULL THEN ?18 ELSE imdb_id END \
         WHERE id = ?19",
        params![
            f.tmdb_id,
            f.title,
            f.original_title,
            f.year.map(|y| y as i64),
            f.overview,
            f.tagline,
            f.runtime_min,
            f.genres_json,
            f.cast_json,
            f.rating,
            f.poster,
            f.backdrop,
            status,
            f.release_date,
            f.franchise_id,
            f.franchise_name,
            f.ambient_rgb,
            f.imdb_id,
            target
        ],
    )?;
    tx.commit()?;
    Ok(target)
}

enum Lookup {
    Hit(SearchHit),
    NoMatch,
    Failed(String),
}

async fn lookup(tmdb: &Tmdb, p: &Pending) -> Lookup {
    let query = p.title.replace('-', " ");
    let search = |year: Option<u16>| {
        let query = &query;
        async move {
            if p.kind == "series" {
                tmdb.search_tv(query, year).await
            } else {
                tmdb.search_movie(query, year).await
            }
        }
    };
    let hits = match search(p.year).await {
        Ok(h) if h.is_empty() && p.year.is_some() => search(None).await,
        other => other,
    };
    match hits {
        Ok(h) => match pick_best(&h, &p.title, p.year) {
            Some(x) => Lookup::Hit(x.clone()),
            None => Lookup::NoMatch,
        },
        Err(e) => Lookup::Failed(e.to_string()),
    }
}

/// Fill episode names/etc. for a matched series (surviving id).
async fn fill_episodes(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    series_id: i64,
    tmdb_id: i64,
) -> Result<()> {
    let seasons: Vec<i64> = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT DISTINCT season FROM episodes WHERE series_id = ?1")?;
        let rows = stmt.query_map(params![series_id], |r| r.get(0))?;
        let mut v = Vec::new();
        for r in rows {
            v.push(r?);
        }
        v
    };
    for season in seasons {
        match tmdb.season_details(tmdb_id, season).await {
            Ok(sd) => {
                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                for ep in &sd.episodes {
                    if let Err(e) = conn.execute(
                        "UPDATE episodes SET name = ?1, overview = ?2, still_path = ?3, \
                         runtime_min = ?4, air_date = ?5 \
                         WHERE series_id = ?6 AND season = ?7 AND episode = ?8",
                        params![
                            ep.name,
                            ep.overview,
                            ep.still_path,
                            ep.runtime,
                            ep.air_date,
                            series_id,
                            season,
                            ep.episode_number
                        ],
                    ) {
                        eprintln!("mmovie: episode update failed: {e}");
                    }
                }
            }
            Err(e) => eprintln!("mmovie: season details failed (s{season}): {e}"),
        }
    }
    Ok(())
}

/// Outcome of one title in a concurrent pool.
#[derive(Default)]
struct TitleOutcome {
    summary: EnrichSummary,
    /// TMDB lookup itself failed (counts toward the unreachable abort).
    lookup_failed: bool,
    /// DB/fatal error: stop spawning, surface after draining.
    fatal: Option<String>,
}

impl From<String> for TitleOutcome {
    fn from(fatal: String) -> Self {
        Self {
            fatal: Some(fatal),
            ..Default::default()
        }
    }
}

/// Run `make(item)` with at most `concurrency` tasks in flight,
/// refilling as tasks finish (completion order, not input order).
/// `on_done` fires per completed task. Stops spawning new work after
/// `abort_after` consecutive failures (completion order) or any fatal
/// outcome; running tasks drain. Returns (outcomes, aborted).
async fn run_pool<I, O, F, Fut>(
    items: Vec<I>,
    concurrency: usize,
    abort_after: Option<usize>,
    is_failure: impl Fn(&O) -> bool,
    is_fatal: impl Fn(&O) -> bool,
    mut on_done: impl FnMut(&O),
    mut make: F,
) -> (Vec<O>, bool)
where
    I: Send + 'static,
    O: Send + From<String> + 'static,
    F: FnMut(I) -> Fut,
    Fut: std::future::Future<Output = O> + Send + 'static,
{
    let mut iter = items.into_iter();
    let mut set = tokio::task::JoinSet::new();
    for item in iter.by_ref().take(concurrency.max(1)) {
        set.spawn(make(item));
    }
    let mut outcomes = Vec::new();
    let mut consecutive_failures = 0usize;
    let mut aborted = false;
    while let Some(joined) = set.join_next().await {
        let outcome = match joined {
            Ok(o) => o,
            Err(e) => O::from(format!("metadata task failed: {e}")),
        };
        on_done(&outcome);
        if is_fatal(&outcome) {
            aborted = true;
        } else if is_failure(&outcome) {
            consecutive_failures += 1;
            if abort_after.is_some_and(|n| consecutive_failures >= n) {
                aborted = true;
            }
        } else {
            consecutive_failures = 0;
        }
        outcomes.push(outcome);
        if !aborted {
            for item in iter.by_ref().take(concurrency.max(1) - set.len()) {
                set.spawn(make(item));
            }
        }
    }
    (outcomes, aborted)
}

/// Enrich one pending title (network + images outside the DB lock;
/// only the save / not_found update / episode fill take the lock, so
/// duplicate-TMDB merges stay serialised inside save_match).
async fn enrich_one(
    db: Arc<Mutex<Connection>>,
    tmdb: Arc<Tmdb>,
    fetcher: ImageFetcher,
    p: Pending,
) -> TitleOutcome {
    let mut out = TitleOutcome::default();
    match lookup(&tmdb, &p).await {
        Lookup::Failed(e) => {
            eprintln!("mmovie: TMDB search failed for {}: {e}", p.title);
            out.summary.failed += 1;
            out.lookup_failed = true;
        }
        Lookup::NoMatch => {
            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
            match conn.execute(
                "UPDATE titles SET match_status = 'not_found' WHERE id = ?1",
                params![p.id],
            ) {
                Ok(_) => out.summary.not_found += 1,
                Err(e) => out.fatal = Some(e.to_string()),
            }
        }
        Lookup::Hit(hit) => {
            // Details + all images, then one locked save.
            let fields = if p.kind == "series" {
                match tmdb.tv_details(hit.id).await {
                    Ok(d) => {
                        let ((poster, pf), (backdrop, bf), (cast, cf)) = fetcher
                            .title_images(&d.poster_path, &d.backdrop_path, &d.credits.cast)
                            .await;
                        out.summary.images_failed += pf as usize + bf + cf;
                        let ambient = fetcher.ambient(&poster);
                        Some(MatchFields::from_tv(&d, poster, backdrop, cast, ambient))
                    }
                    Err(e) => {
                        eprintln!("mmovie: tv details failed for {}: {e}", p.title);
                        out.summary.failed += 1;
                        None
                    }
                }
            } else {
                match tmdb.movie_details(hit.id).await {
                    Ok(d) => {
                        let ((poster, pf), (backdrop, bf), (cast, cf)) = fetcher
                            .title_images(&d.poster_path, &d.backdrop_path, &d.credits.cast)
                            .await;
                        out.summary.images_failed += pf as usize + bf + cf;
                        let ambient = fetcher.ambient(&poster);
                        Some(MatchFields::from_movie(&d, poster, backdrop, cast, ambient))
                    }
                    Err(e) => {
                        eprintln!("mmovie: movie details failed for {}: {e}", p.title);
                        out.summary.failed += 1;
                        None
                    }
                }
            };
            if let Some(fields) = fields {
                let saved = {
                    let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                    save_match(&conn, p.id, &p.kind, &fields, "matched")
                };
                match saved {
                    Ok(surviving) => {
                        out.summary.matched += 1;
                        if p.kind == "series" {
                            if let Err(e) = fill_episodes(&db, &tmdb, surviving, hit.id).await {
                                out.fatal = Some(e.to_string());
                            }
                        }
                    }
                    Err(e) => out.fatal = Some(e.to_string()),
                }
            }
        }
    }
    out
}

/// Enrich all pending titles, ENRICH_CONCURRENCY at a time.
/// `on_progress(done, total)` after each completed title. Aborts
/// spawning after 3 consecutive lookup failures (TMDB likely
/// unreachable), drains running titles, leaves the rest `pending`.
pub async fn enrich_pending(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    images: &ImageCache,
    mut on_progress: impl FnMut(usize, usize) + Send,
) -> Result<EnrichSummary> {
    let pending = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        pending_titles(&conn)?
    };
    let total = pending.len();
    let tmdb = Arc::new(tmdb.clone());
    let fetcher = ImageFetcher::new(tmdb.clone(), Arc::new(images.clone()));
    let mut done = 0usize;
    let (outcomes, aborted) = run_pool(
        pending,
        ENRICH_CONCURRENCY,
        Some(3),
        |o: &TitleOutcome| o.lookup_failed,
        |o: &TitleOutcome| o.fatal.is_some(),
        |_| {
            done += 1;
            on_progress(done, total);
        },
        |p| enrich_one(db.clone(), tmdb.clone(), fetcher.clone(), p),
    )
    .await;
    let mut summary = EnrichSummary::default();
    for o in outcomes {
        summary.merge(o.summary);
        if let Some(fatal) = o.fatal {
            return Err(CoreError::Other(fatal));
        }
    }
    if aborted {
        return Err(CoreError::Other(
            "TMDB unreachable — check token / proxy / VPN".into(),
        ));
    }
    Ok(summary)
}

struct RepairCandidate {
    id: i64,
    kind: String,
    tmdb_id: i64,
}

fn repair_candidates(conn: &Connection, limit: i64) -> Result<Vec<RepairCandidate>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, tmdb_id FROM titles \
         WHERE match_status IN ('matched', 'manual') AND tmdb_id IS NOT NULL AND hidden = 0 \
           AND (poster_path IS NULL OR ambient_rgb IS NULL OR imdb_id IS NULL \
                OR (cast_json LIKE '%\"profile_path\":\"/%' \
                    AND cast_json NOT LIKE '%\"profile\":\"cast/%')) \
         ORDER BY id LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |r| {
        Ok(RepairCandidate {
            id: r.get(0)?,
            kind: r.get(1)?,
            tmdb_id: r.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Source of a title's release date for the cheap year pass. A trait
/// so tests can mock TMDB (A6) without network.
pub trait YearFetcher: Clone + Send + Sync + 'static {
    fn fetch_date(
        &self,
        kind: String,
        tmdb_id: i64,
    ) -> impl std::future::Future<Output = Result<Option<String>>> + Send;
}

impl YearFetcher for Arc<Tmdb> {
    async fn fetch_date(&self, kind: String, tmdb_id: i64) -> Result<Option<String>> {
        // Details only — no image/cast downloads (that is the heavy pass).
        if kind == "series" {
            Ok(self.tv_details(tmdb_id).await?.first_air_date)
        } else {
            Ok(self.movie_details(tmdb_id).await?.release_date)
        }
    }
}

fn year_candidates(conn: &Connection) -> Result<Vec<RepairCandidate>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, tmdb_id FROM titles \
         WHERE match_status IN ('matched', 'manual') AND tmdb_id IS NOT NULL AND hidden = 0 \
           AND year IS NULL AND release_date IS NULL ORDER BY id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(RepairCandidate {
            id: r.get(0)?,
            kind: r.get(1)?,
            tmdb_id: r.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Titles still needing any metadata repair (cheap year pass or the
/// capped heavy poster/cast pass). Drives "Refresh metadata now"
/// looping until this reaches 0 (or stops making progress).
pub fn metadata_repair_candidates(conn: &Connection) -> Result<usize> {
    let n: i64 = conn.query_row(
        "SELECT count(*) FROM titles \
         WHERE match_status IN ('matched', 'manual') AND tmdb_id IS NOT NULL AND hidden = 0 \
           AND (poster_path IS NULL OR ambient_rgb IS NULL OR imdb_id IS NULL \
                OR (year IS NULL AND release_date IS NULL) \
                OR (cast_json LIKE '%\"profile_path\":\"/%' \
                    AND cast_json NOT LIKE '%\"profile\":\"cast/%'))",
        [],
        |r| r.get(0),
    )?;
    Ok(n as usize)
}

/// Cheap, uncapped year repair (A6/B6): details calls only, batches
/// of 20, concurrency 4, one retry per title. Returns (repaired,
/// failed) and records the summary for Diagnostics.
pub async fn repair_years_network<F: YearFetcher>(
    db: &Arc<Mutex<Connection>>,
    fetcher: F,
) -> Result<(usize, usize)> {
    let candidates = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        year_candidates(&conn)?
    };
    let (mut repaired, mut failed) = (0usize, 0usize);
    for batch in candidates.chunks(20) {
        for group in batch.chunks(4) {
            let mut set = tokio::task::JoinSet::new();
            for c in group {
                let fetcher = fetcher.clone();
                let (id, kind, tmdb_id) = (c.id, c.kind.clone(), c.tmdb_id);
                set.spawn(async move {
                    let first = fetcher.fetch_date(kind.clone(), tmdb_id).await;
                    let result = match first {
                        Ok(v) => Ok(v),
                        Err(_) => fetcher.fetch_date(kind, tmdb_id).await, // retry once
                    };
                    (id, result)
                });
            }
            while let Some(joined) = set.join_next().await {
                let (id, result) = match joined {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("mmovie: year repair task failed: {e}");
                        failed += 1;
                        continue;
                    }
                };
                match result {
                    Ok(Some(date)) if date.len() >= 4 => {
                        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                        conn.execute(
                            "UPDATE titles SET release_date = ?1, \
                             year = CAST(substr(?1, 1, 4) AS INTEGER) WHERE id = ?2",
                            params![date, id],
                        )?;
                        repaired += 1;
                    }
                    Ok(_) => {
                        eprintln!("mmovie: TMDB has no release date for title {id}");
                        failed += 1;
                    }
                    Err(e) => {
                        eprintln!("mmovie: year repair failed for title {id}: {e}");
                        failed += 1;
                    }
                }
            }
        }
    }
    {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::queries::record_repair(&conn, repaired, failed)?;
    }
    Ok((repaired, failed))
}

/// Download one season's episode stills (Phase E): max 4 concurrent,
/// already-cached files skipped by ensure(), errors ignored silently
/// (offline = number tiles, no toast). Returns stills now cached.
pub async fn cache_stills(paths: &[String], http: &reqwest::Client, images: &ImageCache) -> usize {
    let images = Arc::new(ImageCache::new(images.dir().to_path_buf()));
    let mut cached = 0usize;
    for group in paths.chunks(4) {
        let mut set = tokio::task::JoinSet::new();
        for path in group {
            let (http, images, path) = (http.clone(), images.clone(), path.clone());
            set.spawn(async move { images.ensure(&http, "stills", &path).await });
        }
        while let Some(joined) = set.join_next().await {
            if matches!(joined, Ok(Ok(Some(_)))) {
                cached += 1;
            }
        }
    }
    cached
}

/// Local ambient backfill for ALL titles with a cached poster but no
/// color: pure file decode, no network, no cap. Cheap enough to run
/// on app start and in every enrich spawn. Returns titles filled.
/// Titles that stay colorless are logged with the reason (poster file
/// missing from cache vs JPEG decode failure) instead of silently
/// being skipped — that silence is why some titles had no color.
pub fn backfill_ambient_local(db: &Arc<Mutex<Connection>>, images: &ImageCache) -> Result<usize> {
    let rows: Vec<(i64, String, String)> = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare(
            "SELECT id, title, poster_path FROM titles \
             WHERE poster_path IS NOT NULL AND ambient_rgb IS NULL ORDER BY id",
        )?;
        let mapped = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let mut v = Vec::new();
        for r in mapped {
            v.push(r?);
        }
        v
    };
    let mut filled = 0usize;
    for (id, title, poster) in rows {
        match images.ambient_for(&poster) {
            Some(color) => {
                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                conn.execute(
                    "UPDATE titles SET ambient_rgb = ?1 WHERE id = ?2",
                    params![color, id],
                )?;
                filled += 1;
            }
            None => {
                let path = images.dir().join(&poster);
                let reason = if path.exists() {
                    "poster JPEG decode failed"
                } else {
                    "poster file missing from cache"
                };
                eprintln!("mmovie: no ambient color for '{title}' ({poster}): {reason}");
            }
        }
    }
    Ok(filled)
}

/// Titles with an IMDb id but no cached rating yet (network cap).
fn imdb_candidates(conn: &Connection, limit: i64) -> Result<Vec<(i64, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, imdb_id FROM titles \
         WHERE imdb_id LIKE 'tt%' AND imdb_rating IS NULL ORDER BY id LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Fetch IMDb ratings from OMDb for titles that have an IMDb id but
/// no cached rating. Cap 50 network calls per run (free key is
/// 1,000/day); each rating is stored once and never re-fetched.
/// OMDb "N/A" is stored as 0.0 (tried sentinel, UI shows only > 0).
/// Stops after 3 consecutive failures (bad key / offline).
pub async fn backfill_imdb(
    db: &Arc<Mutex<Connection>>,
    omdb_key: &str,
    proxy: Option<&str>,
) -> Result<usize> {
    let candidates = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        imdb_candidates(&conn, 50)?
    };
    if candidates.is_empty() {
        return Ok(0);
    }
    let omdb = crate::omdb::Omdb::new(omdb_key, proxy)?;
    let mut filled = 0usize;
    let mut failures = 0usize;
    for (id, imdb_id) in candidates {
        match omdb.imdb_rating(&imdb_id).await {
            Ok(rating) => {
                failures = 0;
                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                conn.execute(
                    "UPDATE titles SET imdb_rating = ?1 WHERE id = ?2",
                    params![rating.unwrap_or(0.0), id],
                )?;
                if rating.is_some() {
                    filled += 1;
                }
            }
            Err(e) => {
                eprintln!("mmovie: OMDb rating failed for {imdb_id}: {e}");
                failures += 1;
                if failures >= 3 {
                    break;
                }
            }
        }
    }
    Ok(filled)
}

/// Repair one candidate (details + images concurrent, locked update).
async fn repair_one(
    db: Arc<Mutex<Connection>>,
    tmdb: Arc<Tmdb>,
    fetcher: ImageFetcher,
    c: RepairCandidate,
) -> TitleOutcome {
    let mut out = TitleOutcome::default();
    let (poster_path, backdrop_path, cast, imdb_id, release_date) = if c.kind == "series" {
        match tmdb.tv_details(c.tmdb_id).await {
            Ok(d) => (
                d.poster_path,
                d.backdrop_path,
                d.credits.cast,
                clean_imdb(&d.external_ids.as_ref().and_then(|e| e.imdb_id.clone())),
                d.first_air_date.clone(),
            ),
            Err(e) => {
                eprintln!("mmovie: repair tv details failed ({}): {e}", c.id);
                out.summary.failed += 1;
                return out;
            }
        }
    } else {
        match tmdb.movie_details(c.tmdb_id).await {
            Ok(d) => (
                d.poster_path,
                d.backdrop_path,
                d.credits.cast,
                clean_imdb(&d.imdb_id),
                d.release_date.clone(),
            ),
            Err(e) => {
                eprintln!("mmovie: repair movie details failed ({}): {e}", c.id);
                out.summary.failed += 1;
                return out;
            }
        }
    };
    let ((poster, pf), (backdrop, bf), (cast, cf)) = fetcher
        .title_images(&poster_path, &backdrop_path, &cast)
        .await;
    out.summary.images_failed += pf as usize + bf + cf;
    let has_cast_photo = cast.contains("\"profile\":\"cast/");
    let ambient = fetcher.ambient(&poster);
    if ambient.is_none() && poster.is_some() {
        eprintln!(
            "mmovie: no ambient color after repair for title {}: poster decode failed",
            c.id
        );
    }
    let updated = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE titles SET poster_path = COALESCE(?1, poster_path), \
             backdrop_path = COALESCE(?2, backdrop_path), \
             cast_json = CASE WHEN ?6 THEN ?3 ELSE cast_json END, \
             ambient_rgb = COALESCE(?4, ambient_rgb), \
             imdb_rating = CASE WHEN ?5 IS NOT NULL AND ?5 <> '' AND ?5 IS NOT imdb_id \
                                THEN NULL ELSE imdb_rating END, \
             imdb_id = CASE WHEN ?5 IS NOT NULL AND ?5 <> '' THEN ?5 \
                            WHEN imdb_id IS NULL THEN ?5 ELSE imdb_id END, \
             release_date = COALESCE(release_date, ?8), \
             year = COALESCE(year, CAST(substr(?8, 1, 4) AS INTEGER)) \
             WHERE id = ?7",
            params![
                poster,
                backdrop,
                cast,
                ambient,
                imdb_id,
                has_cast_photo,
                c.id,
                release_date.filter(|d| d.len() >= 4)
            ],
        )
    };
    match updated {
        Ok(_) => {
            if poster.is_some() || has_cast_photo {
                out.summary.matched += 1;
            }
        }
        Err(e) => out.fatal = Some(e.to_string()),
    }
    out
}

/// Re-try poster/backdrop/cast-photo downloads and IMDb-id lookup for
/// matched titles missing any of them, ENRICH_CONCURRENCY at a time.
/// Network part caps at 50 per run; the local ambient backfill above
/// it is uncapped. `matched` counts titles repaired.
pub async fn repair_missing_posters(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    images: &ImageCache,
) -> Result<EnrichSummary> {
    backfill_ambient_local(db, images)?;
    let candidates = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        repair_candidates(&conn, 50)?
    };
    let tmdb = Arc::new(tmdb.clone());
    let fetcher = ImageFetcher::new(tmdb.clone(), Arc::new(images.clone()));
    let (outcomes, _) = run_pool(
        candidates,
        ENRICH_CONCURRENCY,
        None,
        |_: &TitleOutcome| false,
        |o: &TitleOutcome| o.fatal.is_some(),
        |_| {},
        |c| repair_one(db.clone(), tmdb.clone(), fetcher.clone(), c),
    )
    .await;
    let mut summary = EnrichSummary::default();
    for o in outcomes {
        summary.merge(o.summary);
        if let Some(fatal) = o.fatal {
            return Err(CoreError::Other(fatal));
        }
    }
    Ok(summary)
}

/// Backfill w780 backdrop thumbs (`backdrops_sm/`) for already-matched
/// titles: sequential (one at a time, low priority), cancellable via
/// `cancel`, stops after 3 consecutive failures (offline). Titles whose
/// thumb is already cached are skipped without network. Returns filled.
pub async fn backfill_backdrop_thumbs(
    db: &Arc<Mutex<Connection>>,
    http: &reqwest::Client,
    images: &ImageCache,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<usize> {
    use std::sync::atomic::Ordering;
    let paths: Vec<String> = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare(
            "SELECT DISTINCT backdrop_path FROM titles \
             WHERE backdrop_path LIKE 'backdrops/%' ORDER BY backdrop_path",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut v = Vec::new();
        for r in rows {
            v.push(r?);
        }
        v
    };
    let mut filled = 0usize;
    let mut failures = 0usize;
    for rel in paths {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let file = rel.trim_start_matches("backdrops/");
        if images.has_cached(&format!("backdrops_sm/{file}")) {
            continue;
        }
        match images
            .ensure(http, "backdrops_sm", &format!("/{file}"))
            .await
        {
            Ok(Some(_)) => {
                filled += 1;
                failures = 0;
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("mmovie: backdrop thumb failed ({rel}): {e}");
                failures += 1;
                if failures >= 3 {
                    break;
                }
            }
        }
    }
    Ok(filled)
}

/// Apply a user-chosen TMDB match ("Fix match" dialog).
pub async fn apply_manual_match(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    images: &ImageCache,
    title_id: i64,
    tmdb_id: i64,
) -> Result<()> {
    let kind: String = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT kind FROM titles WHERE id = ?1",
            params![title_id],
            |r| r.get(0),
        )?
    };
    let fetcher = ImageFetcher::from_refs(tmdb, images);
    if kind == "series" {
        let d = tmdb.tv_details(tmdb_id).await?;
        let ((poster, _), (backdrop, _), (cast, _)) = fetcher
            .title_images(&d.poster_path, &d.backdrop_path, &d.credits.cast)
            .await;
        let ambient = fetcher.ambient(&poster);
        let fields = MatchFields::from_tv(&d, poster, backdrop, cast, ambient);
        let surviving = {
            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
            save_match(&conn, title_id, &kind, &fields, "manual")?
        };
        fill_episodes(db, tmdb, surviving, tmdb_id).await?;
    } else {
        let d = tmdb.movie_details(tmdb_id).await?;
        let ((poster, _), (backdrop, _), (cast, _)) = fetcher
            .title_images(&d.poster_path, &d.backdrop_path, &d.credits.cast)
            .await;
        let ambient = fetcher.ambient(&poster);
        let fields = MatchFields::from_movie(&d, poster, backdrop, cast, ambient);
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        save_match(&conn, title_id, &kind, &fields, "manual")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn fields(tmdb_id: i64, title: &str) -> MatchFields {
        MatchFields {
            tmdb_id,
            title: title.into(),
            original_title: None,
            year: Some(2021),
            release_date: Some("2021-03-25".into()),
            overview: None,
            tagline: None,
            runtime_min: None,
            genres_json: "[]".into(),
            cast_json: "[]".into(),
            rating: Some(8.0),
            poster: Some("posters/x.jpg".into()),
            backdrop: None,
            franchise_id: Some(77),
            franchise_name: Some("Invincible Collection".into()),
            ambient_rgb: Some("#d21e28".into()),
            imdb_id: Some("tt1234567".into()),
        }
    }

    #[tokio::test]
    async fn run_pool_is_concurrent_capped_and_aborts() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        // Concurrency: 16 items, cap 8, later items finish first.
        let in_flight = Arc::new(AtomicUsize::new(0));
        let max_seen = Arc::new(AtomicUsize::new(0));
        let mut progress = 0usize;
        let (outcomes, aborted) = run_pool(
            (0..16).collect::<Vec<_>>(),
            8,
            Some(3),
            |o: &TitleOutcome| o.lookup_failed,
            |o: &TitleOutcome| o.fatal.is_some(),
            |_| progress += 1,
            |i| {
                let (in_flight, max_seen) = (in_flight.clone(), max_seen.clone());
                async move {
                    let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                    max_seen.fetch_max(now, Ordering::SeqCst);
                    tokio::time::sleep(std::time::Duration::from_millis((16 - i) as u64)).await;
                    in_flight.fetch_sub(1, Ordering::SeqCst);
                    TitleOutcome {
                        summary: EnrichSummary {
                            matched: 1,
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }
            },
        )
        .await;
        assert!(!aborted);
        assert_eq!(outcomes.len(), 16);
        assert_eq!(progress, 16);
        assert_eq!(
            outcomes.iter().map(|o| o.summary.matched).sum::<usize>(),
            16
        );
        let max = max_seen.load(Ordering::SeqCst);
        assert!((2..=8).contains(&max), "max in flight was {max}");

        // Abort: all lookups fail -> stop spawning after 3 consecutive,
        // drain running, most of the 20 never start.
        let (outcomes, aborted) = run_pool(
            (0..20).collect::<Vec<_>>(),
            2,
            Some(3),
            |o: &TitleOutcome| o.lookup_failed,
            |o: &TitleOutcome| o.fatal.is_some(),
            |_| {},
            |_| async {
                TitleOutcome {
                    lookup_failed: true,
                    ..Default::default()
                }
            },
        )
        .await;
        assert!(aborted);
        assert!(
            outcomes.len() < 20,
            "abort spawned everything: {}",
            outcomes.len()
        );
    }

    #[test]
    fn save_match_writes_year() {
        let conn = open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO titles (id, kind, title, parsed_title) \
             VALUES (1, 'series', 'Invincible', 'Invincible')",
            [],
        )
        .unwrap();
        let id = save_match(&conn, 1, "series", &fields(123, "INVINCIBLE"), "matched").unwrap();
        assert_eq!(id, 1);
        let (year, status, rd): (Option<i64>, String, Option<String>) = conn
            .query_row(
                "SELECT year, match_status, release_date FROM titles WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(year, Some(2021));
        assert_eq!(rd.as_deref(), Some("2021-03-25"));
        assert_eq!(status, "matched");
    }

    #[test]
    fn save_match_merges_duplicate_tmdb_id() {
        let conn = open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO libraries (id, location) VALUES (1, '/lib')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO titles (id, kind, title, parsed_title, tmdb_id, match_status) \
             VALUES (1, 'series', 'INVINCIBLE', 'Invincible', 123, 'matched')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO titles (id, kind, title, parsed_title) \
             VALUES (2, 'series', 'Invincible', 'Invincible')",
            [],
        )
        .unwrap();
        for (eid, series, ep) in [(1, 1, 1), (2, 2, 1), (3, 2, 2)] {
            conn.execute(
                "INSERT INTO episodes (id, series_id, season, episode) VALUES (?1, ?2, 1, ?3)",
                params![eid, series, ep],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO files (library_id, location, rel_path, size, modified, episode_id) \
                 VALUES (1, ?1, ?1, 1, 1, ?2)",
                params![format!("/lib/e{eid}.mkv"), eid],
            )
            .unwrap();
        }
        conn.execute("INSERT INTO collections (id, name) VALUES (1, 'Favs')", [])
            .unwrap();
        conn.execute(
            "INSERT INTO collection_items (collection_id, title_id) VALUES (1, 2)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO user_data (title_id, rating, favorite) VALUES (2, 9, 1)",
            [],
        )
        .unwrap();

        let surviving =
            save_match(&conn, 2, "series", &fields(123, "INVINCIBLE"), "matched").unwrap();
        assert_eq!(surviving, 1);
        let titles: i64 = conn
            .query_row("SELECT count(*) FROM titles", [], |r| r.get(0))
            .unwrap();
        assert_eq!(titles, 1);
        let eps: i64 = conn
            .query_row(
                "SELECT count(*) FROM episodes WHERE series_id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(eps, 2);
        let files: i64 = conn
            .query_row(
                "SELECT count(*) FROM files f JOIN episodes e ON e.id = f.episode_id \
                 WHERE e.series_id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(files, 3);
        let (rating, favorite): (Option<f64>, i64) = conn
            .query_row(
                "SELECT rating, favorite FROM user_data WHERE title_id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((rating, favorite), (Some(9.0), 1));
        let in_collection: i64 = conn
            .query_row(
                "SELECT count(*) FROM collection_items WHERE title_id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(in_collection, 1);
    }

    #[test]
    fn repair_candidates_only_matched_without_poster_capped() {
        let conn = open_in_memory().unwrap();
        for i in 1..=60 {
            conn.execute(
                "INSERT INTO titles (kind, title, tmdb_id, match_status) \
                 VALUES ('movie', ?1, ?2, 'matched')",
                params![format!("M{i}"), i],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, imdb_id, year) \
             VALUES ('movie', 'HasPoster', 999, 'matched', 'posters/a.jpg', '#112233', 'tt0000999', 2020)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO titles (kind, title, match_status) VALUES ('movie', 'Pending', 'pending')",
            [],
        )
        .unwrap();
        assert_eq!(repair_candidates(&conn, 50).unwrap().len(), 50);
        // Poster present but cast photos not downloaded yet -> candidate.
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, cast_json, imdb_id, year) \
             VALUES ('movie', 'CastMissing', 1000, 'matched', 'posters/b.jpg', '#112233', \
                     '[{\"name\":\"A\",\"profile_path\":\"/a.jpg\",\"profile\":null}]', 'tt0001000', 2020)",
            [],
        )
        .unwrap();
        // Poster + local cast photo -> not a candidate.
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, cast_json, imdb_id, year) \
             VALUES ('movie', 'CastDone', 1001, 'matched', 'posters/c.jpg', '#112233', \
                     '[{\"name\":\"A\",\"profile_path\":\"/a.jpg\",\"profile\":\"cast/a.jpg\"}]', 'tt0001001', 2020)",
            [],
        )
        .unwrap();
        let ids: Vec<i64> = repair_candidates(&conn, 100)
            .unwrap()
            .iter()
            .map(|c| c.tmdb_id)
            .collect();
        assert!(ids.contains(&1000));
        assert!(!ids.contains(&1001));
        assert!(!ids.contains(&999));
        // Poster present but ambient missing -> candidate (backfill).
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path) \
             VALUES ('movie', 'AmbientMissing', 1002, 'matched', 'posters/d.jpg')",
            [],
        )
        .unwrap();
        let ids: Vec<i64> = repair_candidates(&conn, 100)
            .unwrap()
            .iter()
            .map(|c| c.tmdb_id)
            .collect();
        assert!(ids.contains(&1002));
        // Everything present but imdb_id never looked up -> candidate;
        // '' sentinel (TMDB has none) -> not a candidate again.
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb) \
             VALUES ('movie', 'ImdbMissing', 1003, 'matched', 'posters/e.jpg', '#112233')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, imdb_id, year) \
             VALUES ('movie', 'ImdbNone', 1004, 'matched', 'posters/f.jpg', '#112233', '', 2020)",
            [],
        )
        .unwrap();
        let ids: Vec<i64> = repair_candidates(&conn, 100)
            .unwrap()
            .iter()
            .map(|c| c.tmdb_id)
            .collect();
        assert!(ids.contains(&1003));
        assert!(!ids.contains(&1004));
        // Everything present but year missing -> NOT a heavy-repair
        // candidate; the cheap repair_years_network pass owns years (A6).
        conn.execute(
            "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, imdb_id) \
             VALUES ('series', 'YearMissing', 1005, 'matched', 'posters/g.jpg', '#112233', 'tt0001005')",
            [],
        )
        .unwrap();
        let ids: Vec<i64> = repair_candidates(&conn, 100)
            .unwrap()
            .iter()
            .map(|c| c.tmdb_id)
            .collect();
        assert!(!ids.contains(&1005));
    }

    #[test]
    fn save_match_stores_imdb_and_resets_rating_on_change() {
        let conn = open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO titles (id, kind, title, parsed_title) VALUES (1, 'movie', 'X', 'X')",
            [],
        )
        .unwrap();
        save_match(&conn, 1, "movie", &fields(10, "X"), "matched").unwrap();
        conn.execute("UPDATE titles SET imdb_rating = 8.8 WHERE id = 1", [])
            .unwrap();
        // Same imdb id re-matched: cached rating kept.
        save_match(&conn, 1, "movie", &fields(10, "X"), "matched").unwrap();
        let (imdb, rating): (Option<String>, Option<f64>) = conn
            .query_row(
                "SELECT imdb_id, imdb_rating FROM titles WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(imdb.as_deref(), Some("tt1234567"));
        assert_eq!(rating, Some(8.8));
        // Different imdb id (wrong match fixed): stale rating cleared.
        let mut f = fields(11, "Y");
        f.imdb_id = Some("tt7654321".into());
        save_match(&conn, 1, "movie", &f, "manual").unwrap();
        let rating: Option<f64> = conn
            .query_row("SELECT imdb_rating FROM titles WHERE id = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(rating, None);
        assert_eq!(clean_imdb(&None).as_deref(), Some(""));
        assert_eq!(clean_imdb(&Some("junk".into())).as_deref(), Some(""));
    }

    #[test]
    fn imdb_candidates_only_unrated_with_id() {
        let conn = open_in_memory().unwrap();
        for (title, imdb, rating) in [
            ("A", Some("tt0000001"), None),
            ("B", Some("tt0000002"), Some(8.0)),
            ("C", Some(""), None),
            ("D", None, None),
            ("E", Some("tt0000005"), Some(0.0)),
        ] {
            conn.execute(
                "INSERT INTO titles (kind, title, imdb_id, imdb_rating) VALUES ('movie', ?1, ?2, ?3)",
                params![title, imdb, rating],
            )
            .unwrap();
        }
        let c = imdb_candidates(&conn, 50).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].1, "tt0000001");
    }

    #[test]
    fn backfill_ambient_local_uncapped() {
        let dir = tempfile::tempdir().unwrap();
        let posters = dir.path().join("posters");
        std::fs::create_dir_all(&posters).unwrap();
        const JPEG: &[u8] = include!("test_poster_jpeg.inc");
        std::fs::write(posters.join("x.jpg"), JPEG).unwrap();
        let db = Arc::new(Mutex::new(open_in_memory().unwrap()));
        {
            let conn = db.lock().unwrap();
            for i in 0..60 {
                conn.execute(
                    "INSERT INTO titles (kind, title, poster_path) VALUES ('movie', ?1, 'posters/x.jpg')",
                    params![format!("M{i}")],
                )
                .unwrap();
            }
            // Missing file + undecodable file: logged, left NULL, no error.
            conn.execute(
                "INSERT INTO titles (kind, title, poster_path) VALUES ('movie', 'Gone', 'posters/gone.jpg')",
                [],
            )
            .unwrap();
            std::fs::write(posters.join("bad.jpg"), b"not a jpeg").unwrap();
            conn.execute(
                "INSERT INTO titles (kind, title, poster_path) VALUES ('movie', 'Bad', 'posters/bad.jpg')",
                [],
            )
            .unwrap();
        }
        let images = ImageCache::new(dir.path().to_path_buf());
        assert_eq!(backfill_ambient_local(&db, &images).unwrap(), 60);
        let conn = db.lock().unwrap();
        let missing: i64 = conn
            .query_row(
                "SELECT count(*) FROM titles WHERE ambient_rgb IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(missing, 2);
    }

    #[test]
    fn cast_json_includes_local_profile() {
        use crate::tmdb::models::CastMember;
        let cast = vec![
            CastMember {
                name: "A".into(),
                character: Some("Hero".into()),
                profile_path: Some("/a.jpg".into()),
            },
            CastMember {
                name: "B".into(),
                character: None,
                profile_path: None,
            },
        ];
        let json = cast_json(&cast, &[Some("cast/a.jpg".into()), None]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["profile"], "cast/a.jpg");
        assert_eq!(v[0]["profile_path"], "/a.jpg");
        assert!(v[1]["profile"].is_null());
    }

    #[test]
    fn year_of_parses_date() {
        assert_eq!(year_of(&Some("2021-03-25".into())), Some(2021));
        assert_eq!(year_of(&None), None);
        assert_eq!(year_of(&Some("".into())), None);
    }
    #[tokio::test]
    async fn cache_stills_skips_already_cached() {
        let dir = tempfile::tempdir().unwrap();
        let stills = dir.path().join("stills");
        std::fs::create_dir_all(&stills).unwrap();
        std::fs::write(stills.join("a.jpg"), b"cached").unwrap();
        let images = ImageCache::new(dir.path().to_path_buf());
        let http = crate::tmdb::http_client(None).unwrap();
        // Only the cached still: ensure() returns before any network.
        let n = cache_stills(&["/a.jpg".to_string()], &http, &images).await;
        assert_eq!(n, 1);
        assert_eq!(std::fs::read(stills.join("a.jpg")).unwrap(), b"cached");
        assert_eq!(cache_stills(&[], &http, &images).await, 0);
    }
    #[tokio::test]
    async fn backfill_thumbs_skips_cached_and_honours_cancel() {
        let dir = tempfile::tempdir().unwrap();
        let sm = dir.path().join("backdrops_sm");
        std::fs::create_dir_all(&sm).unwrap();
        std::fs::write(sm.join("a.jpg"), b"x").unwrap(); // already cached
        let db = Arc::new(Mutex::new(open_in_memory().unwrap()));
        {
            let conn = db.lock().unwrap();
            for (t, bd) in [("A", "backdrops/a.jpg"), ("B", "backdrops/b.jpg")] {
                conn.execute(
                    "INSERT INTO titles (kind, title, backdrop_path) VALUES ('movie', ?1, ?2)",
                    params![t, bd],
                )
                .unwrap();
            }
        }
        let images = ImageCache::new(dir.path().to_path_buf());
        let http = crate::tmdb::http_client(None).unwrap();
        // Cancelled up front: B is never fetched, no network touched.
        let cancel = std::sync::atomic::AtomicBool::new(true);
        assert_eq!(
            backfill_backdrop_thumbs(&db, &http, &images, &cancel)
                .await
                .unwrap(),
            0
        );
        assert!(!sm.join("b.jpg").exists());
        // Only the cached one present: skipped, still no network.
        db.lock()
            .unwrap()
            .execute("DELETE FROM titles WHERE title='B'", [])
            .unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        assert_eq!(
            backfill_backdrop_thumbs(&db, &http, &images, &cancel)
                .await
                .unwrap(),
            0
        );
    }

    #[derive(Clone)]
    struct MockYears;
    impl YearFetcher for MockYears {
        async fn fetch_date(&self, _kind: String, tmdb_id: i64) -> Result<Option<String>> {
            Ok(Some(format!("{}-01-15", 2000 + tmdb_id)))
        }
    }

    #[tokio::test]
    async fn repair_years_network_fills_all_without_heavy_pass() {
        let db = Arc::new(Mutex::new(open_in_memory().unwrap()));
        {
            let conn = db.lock().unwrap();
            for (kind, tmdb) in [("series", 1), ("series", 2), ("movie", 3)] {
                // Poster/cast/imdb complete: heavy pass must not pick
                // these up; only the year is missing.
                conn.execute(
                    "INSERT INTO titles (kind, title, tmdb_id, match_status, poster_path, ambient_rgb, imdb_id) \
                     VALUES (?1, 'T', ?2, 'matched', 'posters/x.jpg', '#112233', 'tt0000001')",
                    params![kind, tmdb],
                )
                .unwrap();
            }
            assert_eq!(repair_candidates(&conn, 50).unwrap().len(), 0);
            assert_eq!(metadata_repair_candidates(&conn).unwrap(), 3);
        }
        let (repaired, failed) = repair_years_network(&db, MockYears).await.unwrap();
        assert_eq!((repaired, failed), (3, 0));
        let conn = db.lock().unwrap();
        let years: Vec<i64> = {
            let mut stmt = conn
                .prepare("SELECT year FROM titles ORDER BY tmdb_id")
                .unwrap();
            let rows = stmt.query_map([], |r| r.get(0)).unwrap();
            rows.collect::<std::result::Result<_, _>>().unwrap()
        };
        assert_eq!(years, vec![2001, 2002, 2003]);
        assert_eq!(metadata_repair_candidates(&conn).unwrap(), 0);
        let health = crate::db::queries::library_health(&conn).unwrap();
        assert_eq!((health.total, health.matched, health.year_null), (3, 3, 0));
        assert_eq!(health.last_repair_repaired, Some(3));
        assert!(health.last_repair_at.is_some());
    }
}
