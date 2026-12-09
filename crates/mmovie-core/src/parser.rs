//! Filename parser: relative path -> movie or episode.
//!
//! Handles dotted release names (`Movie.Name.2019.1080p.BluRay.x264.mkv`),
//! parenthesised years (`Movie Name (2019).mkv`), `S01E02` and `1x02`
//! episode markers, season folders, and bare episode files whose series
//! title comes from the parent folder.

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Parsed {
    Movie {
        title: String,
        year: Option<u16>,
    },
    Episode {
        series_title: String,
        year: Option<u16>,
        season: u32,
        episode: u32,
    },
}

static RE_SXXEXX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|[^a-z0-9])s(\d{1,2})[ ._-]?e(\d{1,3})").unwrap());
static RE_NXM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|[^0-9])(\d{1,2})x(\d{2,3})(?:[^0-9]|$)").unwrap());
static RE_YEAR_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\[(]((?:19|20)\d{2})[\])]").unwrap());
static RE_JUNK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[\s.\[(_-](2160p|1080p|720p|480p|4k|uhd|bluray|blu-ray|brrip|bdrip|web-?dl|webrip|hdrip|dvdrip|hdtv|x264|x265|h\.?264|h\.?265|hevc|aac|ac3|dts|10bit|remux|proper|repack|extended|unrated|multi)(?:[\s.\])_-]|$)").unwrap()
});
static RE_SEASON_DIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(season|series|s)[ ._-]?\d+$|^specials?$").unwrap());

/// Year of a name: prefer a parenthesised/bracketed year, else the last
/// year-like number (so "Blade Runner 2049 (2017)" -> 2017, and
/// "2001 A Space Odyssey (1968)" -> 1968).
fn find_year(s: &str) -> Option<u16> {
    if let Some(c) = RE_YEAR_PAREN.captures_iter(s).last() {
        if let Some(y) = c.get(1).and_then(|m| m.as_str().parse().ok()) {
            return Some(y);
        }
    }
    // Manual scan: a regex consuming the trailing separator would miss
    // the next year in "Blade.Runner.2049.2017" (shared '.' separator).
    let bytes = s.as_bytes();
    let mut found = None;
    for i in 0..bytes.len().saturating_sub(3) {
        let w = &bytes[i..i + 4];
        let is_year =
            (w.starts_with(b"19") || w.starts_with(b"20")) && w.iter().all(|b| b.is_ascii_digit());
        if !is_year {
            continue;
        }
        let before_ok = i == 0 || matches!(bytes[i - 1], b' ' | b'.' | b'(' | b'[' | b'_' | b'-');
        let after_ok =
            i + 4 == bytes.len() || matches!(bytes[i + 4], b' ' | b'.' | b')' | b']' | b'_' | b'-');
        if before_ok && after_ok {
            found = s[i..i + 4].parse().ok();
        }
    }
    found
}

fn clean_title(raw: &str) -> String {
    // Cut at the first junk token, then at the year that find_year picks.
    let mut end = raw.len();
    if let Some(m) = RE_JUNK.find(raw) {
        end = end.min(m.start());
    }
    if let Some(year) = find_year(raw) {
        // Find that year's last occurrence and cut before it, unless it is
        // the whole title (e.g. the movie "2012").
        let needle = year.to_string();
        if let Some(pos) = raw.rfind(&needle) {
            if pos > 0 {
                end = end.min(pos.saturating_sub(1));
            }
        }
    }
    raw[..end]
        .replace(['.', '_'], " ")
        .trim_matches(|c: char| c.is_whitespace() || c == '-' || c == '(' || c == '[')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn find_episode(stem: &str) -> Option<(u32, u32, usize)> {
    if let Some(c) = RE_SXXEXX.captures(stem) {
        return Some((c[1].parse().ok()?, c[2].parse().ok()?, c.get(0)?.start()));
    }
    if let Some(c) = RE_NXM.captures(stem) {
        return Some((c[1].parse().ok()?, c[2].parse().ok()?, c.get(0)?.start()));
    }
    None
}

/// `rel` is the path relative to the library root, using '/' or '\\'.
pub fn parse_relative_path(rel: &str) -> Parsed {
    let parts: Vec<&str> = rel.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    let file = parts.last().copied().unwrap_or("");
    let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file);
    let dirs = &parts[..parts.len().saturating_sub(1)];

    if let Some((season, episode, idx)) = find_episode(stem) {
        let mut title = clean_title(&stem[..idx]);
        if title.is_empty() {
            // Fall back to the nearest parent dir that is not "Season N".
            title = dirs
                .iter()
                .rev()
                .find(|d| !RE_SEASON_DIR.is_match(d))
                .map(|d| clean_title(d))
                .unwrap_or_default();
        }
        let year = find_year(&stem[..idx]).or_else(|| dirs.iter().rev().find_map(|d| find_year(d)));
        return Parsed::Episode {
            series_title: title,
            year,
            season,
            episode,
        };
    }

    let mut title = clean_title(stem);
    let mut year = find_year(stem);
    if title.is_empty() {
        if let Some(d) = dirs.last() {
            title = clean_title(d);
            year = year.or_else(|| find_year(d));
        }
    }
    Parsed::Movie { title, year }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie(title: &str, year: Option<u16>) -> Parsed {
        Parsed::Movie {
            title: title.into(),
            year,
        }
    }
    fn ep(title: &str, year: Option<u16>, season: u32, episode: u32) -> Parsed {
        Parsed::Episode {
            series_title: title.into(),
            year,
            season,
            episode,
        }
    }

    #[test]
    fn movie_dotted() {
        assert_eq!(
            parse_relative_path("Inception.2010.1080p.BluRay.x264.mkv"),
            movie("Inception", Some(2010))
        );
    }
    #[test]
    fn movie_parenthesised_year() {
        assert_eq!(
            parse_relative_path("Inception (2010).mkv"),
            movie("Inception", Some(2010))
        );
    }
    #[test]
    fn movie_bracket_year() {
        assert_eq!(
            parse_relative_path("Inception [2010] 1080p.mkv"),
            movie("Inception", Some(2010))
        );
    }
    #[test]
    fn movie_no_year() {
        assert_eq!(
            parse_relative_path("Inception.mkv"),
            movie("Inception", None)
        );
    }
    #[test]
    fn movie_underscores() {
        assert_eq!(
            parse_relative_path("The_Dark_Knight_2008_720p.mp4"),
            movie("The Dark Knight", Some(2008))
        );
    }
    #[test]
    fn movie_year_in_title_parenthesised() {
        assert_eq!(
            parse_relative_path("Blade Runner 2049 (2017).mkv"),
            movie("Blade Runner 2049", Some(2017))
        );
    }
    #[test]
    fn movie_year_leading_title() {
        assert_eq!(
            parse_relative_path("2001 A Space Odyssey (1968).mkv"),
            movie("2001 A Space Odyssey", Some(1968))
        );
    }
    #[test]
    fn movie_year_is_title() {
        assert_eq!(
            parse_relative_path("2012 (2009).mkv"),
            movie("2012", Some(2009))
        );
    }
    #[test]
    fn movie_dotted_year_in_title() {
        assert_eq!(
            parse_relative_path("Blade.Runner.2049.2017.2160p.WEB-DL.mkv"),
            movie("Blade Runner 2049", Some(2017))
        );
    }
    #[test]
    fn movie_uppercase_ext_and_junk() {
        assert_eq!(
            parse_relative_path("DUNE.2021.2160P.UHD.BLURAY.REMUX.MKV"),
            movie("DUNE", Some(2021))
        );
    }
    #[test]
    fn movie_webdl_h265() {
        assert_eq!(
            parse_relative_path("Past.Lives.2023.1080p.WEB-DL.H.265.mkv"),
            movie("Past Lives", Some(2023))
        );
    }
    #[test]
    fn movie_in_folder() {
        assert_eq!(
            parse_relative_path("Movies/Inception (2010)/Inception (2010).mkv"),
            movie("Inception", Some(2010))
        );
    }
    #[test]
    fn movie_no_year_junk_only() {
        assert_eq!(
            parse_relative_path("Some.Movie.720p.WEBRip.x264.mkv"),
            movie("Some Movie", None)
        );
    }
    #[test]
    fn episode_sxxexx_dotted() {
        assert_eq!(
            parse_relative_path("Breaking.Bad.S02E05.720p.mkv"),
            ep("Breaking Bad", None, 2, 5)
        );
    }
    #[test]
    fn episode_in_season_dir() {
        assert_eq!(
            parse_relative_path("Breaking Bad/Season 2/S02E05.mkv"),
            ep("Breaking Bad", None, 2, 5)
        );
    }
    #[test]
    fn episode_nxm() {
        assert_eq!(
            parse_relative_path("Show Name - 1x02 - Title.mkv"),
            ep("Show Name", None, 1, 2)
        );
    }
    #[test]
    fn episode_with_year() {
        assert_eq!(
            parse_relative_path("True.Detective.2014.S01E01.1080p.mkv"),
            ep("True Detective", Some(2014), 1, 1)
        );
    }
    #[test]
    fn episode_lowercase() {
        assert_eq!(
            parse_relative_path("the.office.s03e07.mkv"),
            ep("the office", None, 3, 7)
        );
    }
    #[test]
    fn episode_specials_season_zero() {
        assert_eq!(
            parse_relative_path("Show/Specials/S00E01.mkv"),
            ep("Show", None, 0, 1)
        );
    }
    #[test]
    fn episode_season_dir_variants() {
        assert_eq!(
            parse_relative_path("Show Name/Season.1/S01E02.mkv"),
            ep("Show Name", None, 1, 2)
        );
        assert_eq!(
            parse_relative_path("Show Name/S1/S01E02.mkv"),
            ep("Show Name", None, 1, 2)
        );
    }
    #[test]
    fn episode_title_from_folder_with_year() {
        assert_eq!(
            parse_relative_path("Fargo (2014)/Season 1/S01E01.mkv"),
            ep("Fargo", Some(2014), 1, 1)
        );
    }
    #[test]
    fn episode_three_digit() {
        assert_eq!(
            parse_relative_path("Long Show S01E102.mkv"),
            ep("Long Show", None, 1, 102)
        );
    }
    #[test]
    fn episode_windows_separators() {
        assert_eq!(
            parse_relative_path("Breaking Bad\\Season 2\\S02E05.mkv"),
            ep("Breaking Bad", None, 2, 5)
        );
    }
    #[test]
    fn episode_underscores() {
        assert_eq!(
            parse_relative_path("Better_Call_Saul_S06E13_1080p.mkv"),
            ep("Better Call Saul", None, 6, 13)
        );
    }
    #[test]
    fn movie_resolution_not_episode() {
        assert_eq!(
            parse_relative_path("Movie.2020.1920x1080.mkv"),
            movie("Movie", Some(2020))
        );
    }
    #[test]
    fn movie_hyphen_title() {
        assert_eq!(
            parse_relative_path("Spider-Man (2002).mkv"),
            movie("Spider-Man", Some(2002))
        );
    }
    #[test]
    fn movie_apostrophe() {
        assert_eq!(
            parse_relative_path("Ocean's Eleven (2001).mkv"),
            movie("Ocean's Eleven", Some(2001))
        );
    }
    #[test]
    fn episode_dash_separator() {
        assert_eq!(
            parse_relative_path("Show Name - S01E02 - Episode Title.mkv"),
            ep("Show Name", None, 1, 2)
        );
    }
    #[test]
    fn movie_extended_edition() {
        assert_eq!(
            parse_relative_path("The.Lord.of.the.Rings.2001.Extended.1080p.mkv"),
            movie("The Lord of the Rings", Some(2001))
        );
    }
    #[test]
    fn no_separator_is_not_episode() {
        // SxxExx glued to the title is not treated as an episode marker.
        assert_eq!(
            parse_relative_path("ShowS01E02.mkv"),
            movie("ShowS01E02", None)
        );
    }
}
