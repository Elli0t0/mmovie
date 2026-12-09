use super::models::SearchHit;

/// Lowercase, strip punctuation and leading articles, collapse spaces.
pub fn normalize(title: &str) -> String {
    let cleaned: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let words = match words.first() {
        Some(&"the") | Some(&"a") | Some(&"an") if words.len() > 1 => &words[1..],
        _ => &words[..],
    };
    words.join(" ")
}

fn score(hit: &SearchHit, title: &str, year: Option<u16>) -> i64 {
    let hit_title = hit.title.as_deref().unwrap_or("");
    let mut s: i64 = 0;
    if normalize(hit_title) == normalize(title) {
        s += 100;
    } else if normalize(hit_title).contains(&normalize(title))
        || normalize(title).contains(&normalize(hit_title))
    {
        s += 40;
    }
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

/// Pick the best hit if confident (exact-ish title, year not contradicting).
pub fn pick_best<'a>(
    hits: &'a [SearchHit],
    title: &str,
    year: Option<u16>,
) -> Option<&'a SearchHit> {
    let best = hits.iter().max_by_key(|h| score(h, title, year))?;
    if score(best, title, year) >= 90 {
        Some(best)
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
        }
    }

    #[test]
    fn normalize_strips_article_and_punct() {
        assert_eq!(normalize("The Dark Knight!"), "dark knight");
        assert_eq!(normalize("Ocean's Eleven"), "ocean s eleven");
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
}
