//! OMDb client for IMDb ratings. TMDB has no IMDb score, so ratings
//! come from omdbapi.com with the user's own free API key, fetched
//! once per title (by IMDb id) and cached in the DB forever.

use crate::error::{CoreError, Result};

const API: &str = "https://www.omdbapi.com/";

pub struct Omdb {
    http: reqwest::Client,
    key: String,
}

impl Omdb {
    pub fn new(key: &str, proxy: Option<&str>) -> Result<Self> {
        Ok(Self {
            http: crate::tmdb::http_client(proxy)?,
            key: key.to_string(),
        })
    }

    /// IMDb rating for `imdb_id` ("tt…"). `Ok(None)` = OMDb knows the
    /// title but has no rating ("N/A") or does not know it at all.
    /// `Err` = network failure or a rejected key, so the caller can
    /// stop instead of burning the daily quota on every title.
    pub async fn imdb_rating(&self, imdb_id: &str) -> Result<Option<f64>> {
        let resp = self
            .http
            .get(API)
            .query(&[("apikey", self.key.as_str()), ("i", imdb_id)])
            .send()
            .await?;
        let body = resp.error_for_status()?.text().await?;
        parse_rating(&body)
    }
}

/// Parse an OMDb JSON body into a rating. Pure, unit-tested.
pub fn parse_rating(body: &str) -> Result<Option<f64>> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| CoreError::Other(format!("OMDb bad JSON: {e}")))?;
    if v.get("Response").and_then(|r| r.as_str()) == Some("False") {
        let msg = v
            .get("Error")
            .and_then(|e| e.as_str())
            .unwrap_or("unknown OMDb error");
        // A bad key fails every request: surface it so backfill stops.
        // "Incorrect IMDb ID." / not-found is per-title: no rating.
        if msg.to_lowercase().contains("api key") || msg.to_lowercase().contains("limit") {
            return Err(CoreError::Other(format!("OMDb: {msg}")));
        }
        return Ok(None);
    }
    match v.get("imdbRating").and_then(|r| r.as_str()) {
        Some(s) => Ok(s.parse::<f64>().ok().filter(|r| *r > 0.0)),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rating_ok_na_and_errors() {
        assert_eq!(
            parse_rating(r#"{"imdbRating":"8.8","Response":"True"}"#).unwrap(),
            Some(8.8)
        );
        assert_eq!(
            parse_rating(r#"{"imdbRating":"N/A","Response":"True"}"#).unwrap(),
            None
        );
        assert_eq!(
            parse_rating(r#"{"Response":"False","Error":"Incorrect IMDb ID."}"#).unwrap(),
            None
        );
        assert!(parse_rating(r#"{"Response":"False","Error":"Invalid API key!"}"#).is_err());
        assert!(parse_rating("not json").is_err());
    }
}
