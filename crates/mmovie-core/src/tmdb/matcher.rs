use super::models::SearchHit;
use std::collections::HashSet;

/// Lowercase, strip punctuation and leading articles, collapse spaces.
pub fn normalize(title: &str) -> String {
    let cleaned: String = title
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}' | '\u{2018}' | '`'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let words = match words.first() {
        Some(&"the") | Some(&"a") | Some(&"an") if words.len() > 1 => &words[1..],
        _ => &words[..],
    };
    words.join(" ")
}

fn tokens(s: &str) -> HashSet<String> {
    normalize(s).split_whitespace().map(str::to_owned).collect()
}

fn title_score(hit_title: &str, wanted: &str) -> i64 {
    let (h, w) = (tokens(hit_title), tokens(wanted));
    if h.is_empty() || w.is_empty() {
        return 0;
    }
    if h == w {
        return 100;
    }
    if w.is_subset(&h) || h.is_subset(&w) {
        return 70;
    }
    let inter = h.intersection(&w).count() as f64;
    let union = h.union(&w).count() as f64;
    (inter / union * 50.0) as i64
}

fn score(hit: &SearchHit, title: &str, year: Option<u16>) -> i64 {
    let hit_title = hit.title.as_deref().unwrap_or("");
    let ts = title_score(hit_title, title);
    if ts == 0 {
        return -100;
    }
    let mut s = ts;
    if let (Some(want), Some(got)) = (year, hit.year()) {
        match want.abs_diff(got) {
            0 => s += 50,
            1 => s += 25,
            _ => s -= 30,
        }
    }
    s += (hit.popularity.unwrap_or(0.0).min(100.0) / 10.0) as i64;
    s
}

/// Pick the best hit if confident, or clearly ahead of the runner-up.
pub fn pick_best<'a>(
    hits: &'a [SearchHit],
    title: &str,
    year: Option<u16>,
) -> Option<&'a SearchHit> {
    let mut scored: Vec<(i64, &SearchHit)> =
        hits.iter().map(|h| (score(h, title, year), h)).collect();
    scored.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    let (best, hit) = *scored.first()?;
    // No year to disambiguate: an obscure pre-1960 hit is almost
    // certainly a wrong auto-match (personal videos); leave unmatched.
    if year.is_none() && hit.year().is_some_and(|y| y < 1960) && hit.popularity.unwrap_or(0.0) < 3.0
    {
        return None;
    }
    let second = scored.get(1).map(|(s, _)| *s).unwrap_or(0);
    if best >= 90 || (best >= 60 && (scored.len() == 1 || best as f64 >= second as f64 * 1.5)) {
        Some(hit)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: i64, title: &str, date: &str, pop: f64) -> SearchHit {
        SearchHit {
            id,
            title: Some(title.into()),
            release_date: Some(date.into()),
            popularity: Some(pop),
            poster_path: None,
            overview: None,
        }
    }

    #[test]
    fn normalize_strips_article_and_punct() {
        assert_eq!(normalize("The Dark Knight!"), "dark knight");
        assert_eq!(normalize("Ocean's Eleven"), "oceans eleven");
    }

    #[test]
    fn clarksons_farm_apostrophe() {
        let hits = vec![hit(1, "Clarkson's Farm", "2021-06-11", 60.0)];
        assert_eq!(pick_best(&hits, "Clarksons Farm", None).unwrap().id, 1);
        assert_eq!(
            pick_best(&hits, "Clarkson's Farm", Some(2021)).unwrap().id,
            1
        );
    }

    #[test]
    fn no_year_obscure_old_hit_rejected() {
        let hits = vec![hit(1, "How Ned Got the Raise", "1912-01-01", 0.2)];
        assert!(pick_best(&hits, "How Ned Got the Raise", None).is_none());
        let hits = vec![hit(2, "Metropolis", "1927-01-10", 20.0)];
        assert_eq!(pick_best(&hits, "Metropolis", None).unwrap().id, 2);
        // With a year the same old hit is allowed.
        let hits = vec![hit(1, "How Ned Got the Raise", "1912-01-01", 0.2)];
        assert_eq!(
            pick_best(&hits, "How Ned Got the Raise", Some(1912))
                .unwrap()
                .id,
            1
        );
    }

    #[test]
    fn picks_exact_title_and_year() {
        let hits = vec![
            hit(1, "Dune", "1984-12-14", 40.0),
            hit(2, "Dune", "2021-09-15", 90.0),
        ];
        assert_eq!(pick_best(&hits, "Dune", Some(2021)).unwrap().id, 2);
    }

    #[test]
    fn rejects_unrelated() {
        let hits = vec![hit(1, "Something Else", "2020-01-01", 10.0)];
        assert!(pick_best(&hits, "Inception", Some(2010)).is_none());
    }

    #[test]
    fn year_off_by_one_ok() {
        let hits = vec![hit(1, "Inception", "2011-01-01", 80.0)];
        assert_eq!(pick_best(&hits, "Inception", Some(2010)).unwrap().id, 1);
    }
    #[test]
    fn marvel_prefix_subset_matches() {
        let hits = vec![hit(1, "Marvel's Jessica Jones", "2015-11-20", 50.0)];
        assert_eq!(pick_best(&hits, "Jessica Jones", None).unwrap().id, 1);
    }

    #[test]
    fn dune_year_picks_original_over_part_two() {
        let hits = vec![
            hit(1, "Dune: Part Two", "2024-03-01", 90.0),
            hit(2, "Dune", "2021-09-15", 80.0),
        ];
        assert_eq!(pick_best(&hits, "Dune", Some(2021)).unwrap().id, 2);
    }
}
