pub mod matcher;
pub mod models;

use crate::error::{CoreError, Result};
use models::{MovieDetails, SearchHit, SearchResp, SeasonDetails, TvDetails};
use serde::de::DeserializeOwned;
use std::time::Duration;

const API: &str = "https://api.themoviedb.org/3";

/// Shared HTTP client (bundled Mozilla roots: reqwest 0.13's default
/// platform verifier panics on Android unless JNI-initialised).
#[allow(deprecated)]
pub fn http_client(proxy: Option<&str>) -> Result<reqwest::Client> {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|e| CoreError::Other(e.to_string()))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let mut b = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("mmovie/0.1")
        .use_preconfigured_tls(tls);
    if let Some(p) = proxy.filter(|p| !p.is_empty()) {
        b = b.proxy(reqwest::Proxy::all(p)?);
    }
    Ok(b.build()?)
}

#[derive(Clone)]
pub struct Tmdb {
    http: reqwest::Client,
    token: String,
    lang: String,
}

impl Tmdb {
    /// `proxy` accepts http://host:port or socks5h://host:port.
    /// `token` is the TMDB v4 API Read Access Token (Bearer).
    pub fn new(token: &str, lang: &str, proxy: Option<&str>) -> Result<Self> {
        Ok(Self {
            http: http_client(proxy)?,
            token: token.to_string(),
            lang: lang.into(),
        })
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        // Retry with backoff on HTTP 429 (rate limit) and transient errors.
        let mut delay = Duration::from_millis(500);
        for attempt in 0..4 {
            let resp = self
                .http
                .get(format!("{API}{path}"))
                .bearer_auth(&self.token)
                .query(query)
                .send()
                .await;
            match resp {
                Ok(r) if r.status().as_u16() == 429 && attempt < 3 => {
                    tokio::time::sleep(delay).await;
                    delay *= 2;
                }
                Ok(r) => return Ok(r.error_for_status()?.json().await?),
                Err(e) if attempt < 3 && (e.is_connect() || e.is_timeout()) => {
                    tokio::time::sleep(delay).await;
                    delay *= 2;
                }
                Err(e) => return Err(CoreError::Http(e)),
            }
        }
        Err(CoreError::Other("TMDB request failed after retries".into()))
    }

    pub async fn search_movie(&self, title: &str, year: Option<u16>) -> Result<Vec<SearchHit>> {
        let mut q = vec![
            ("query", title.to_string()),
            ("language", self.lang.clone()),
        ];
        if let Some(y) = year {
            q.push(("year", y.to_string()));
        }
        let r: SearchResp = self.get("/search/movie", &q).await?;
        Ok(r.results)
    }

    pub async fn search_tv(&self, title: &str, year: Option<u16>) -> Result<Vec<SearchHit>> {
        let mut q = vec![
            ("query", title.to_string()),
            ("language", self.lang.clone()),
        ];
        if let Some(y) = year {
            q.push(("first_air_date_year", y.to_string()));
        }
        let r: SearchResp = self.get("/search/tv", &q).await?;
        Ok(r.results)
    }

    pub async fn movie_details(&self, id: i64) -> Result<MovieDetails> {
        self.get(
            &format!("/movie/{id}"),
            &[
                ("append_to_response", "credits".into()),
                ("language", self.lang.clone()),
            ],
        )
        .await
    }

    pub async fn tv_details(&self, id: i64) -> Result<TvDetails> {
        self.get(
            &format!("/tv/{id}"),
            &[
                ("append_to_response", "credits,external_ids".into()),
                ("language", self.lang.clone()),
            ],
        )
        .await
    }

    pub async fn season_details(&self, tv_id: i64, season: i64) -> Result<SeasonDetails> {
        self.get(
            &format!("/tv/{tv_id}/season/{season}"),
            &[("language", self.lang.clone())],
        )
        .await
    }
}
