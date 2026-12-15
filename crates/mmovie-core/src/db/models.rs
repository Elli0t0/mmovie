use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Library {
    pub id: i64,
    pub location: String,
    pub label: Option<String>,
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Title {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i64>,
    pub release_date: Option<String>,
    pub tmdb_id: Option<i64>,
    pub overview: Option<String>,
    pub tagline: Option<String>,
    pub runtime_min: Option<i64>,
    pub genres: Option<String>,
    pub cast_json: Option<String>,
    pub tmdb_rating: Option<f64>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub match_status: String,
    pub added_at: i64,
    pub franchise_id: Option<i64>,
    pub franchise_name: Option<String>,
    pub ambient_rgb: Option<String>,
    pub imdb_id: Option<String>,
    pub imdb_rating: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Franchise {
    pub franchise_id: i64,
    pub name: String,
    /// Title ids sorted by release year (oldest first).
    pub title_ids: Vec<i64>,
    /// First unwatched title (in year order) that has an available file.
    pub next_title_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Episode {
    pub id: i64,
    pub series_id: i64,
    pub season: i64,
    pub episode: i64,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub still_path: Option<String>,
    pub runtime_min: Option<i64>,
    pub air_date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediaFile {
    pub id: i64,
    pub library_id: i64,
    pub location: String,
    pub rel_path: String,
    pub size: i64,
    pub modified: i64,
    pub title_id: Option<i64>,
    pub episode_id: Option<i64>,
    pub missing: bool,
}

/// Slim list DTO (Phase 1.2): only what a card / hero tile needs.
/// `list_titles` / `list_watchlist` / `home_feed` return this instead of
/// the full `Title` (no overview / cast_json / genres over IPC per row).
#[derive(Debug, Clone, Serialize)]
pub struct TitleCard {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub year: Option<i64>,
    pub runtime_min: Option<i64>,
    pub tmdb_rating: Option<f64>,
    pub imdb_rating: Option<f64>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub match_status: String,
    pub added_at: i64,
    pub tagline: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomeFeed {
    pub recent_movies: Vec<TitleCard>,
    pub recent_series: Vec<TitleCard>,
    pub favorites: Vec<TitleCard>,
    pub mosaic: Vec<TitleCard>,
    pub hero: Vec<TitleCard>,
    pub film_of_day: Option<TitleCard>,
    pub on_this_day: Vec<TitleCard>,
}
