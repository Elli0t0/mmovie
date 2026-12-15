use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SearchHit {
    pub id: i64,
    #[serde(default, alias = "name")]
    pub title: Option<String>,
    #[serde(default, alias = "first_air_date")]
    pub release_date: Option<String>,
    #[serde(default)]
    pub popularity: Option<f64>,
    #[serde(default)]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub overview: Option<String>,
}

impl SearchHit {
    pub fn year(&self) -> Option<u16> {
        self.release_date
            .as_deref()
            .and_then(|d| d.get(..4))
            .and_then(|y| y.parse().ok())
    }
}

#[derive(Debug, Deserialize)]
pub struct SearchResp {
    pub results: Vec<SearchHit>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Genre {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CastMember {
    pub name: String,
    #[serde(default)]
    pub character: Option<String>,
    #[serde(default)]
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Credits {
    #[serde(default)]
    pub cast: Vec<CastMember>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionRef {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MovieDetails {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub tagline: Option<String>,
    #[serde(default)]
    pub runtime: Option<i64>,
    #[serde(default)]
    pub genres: Vec<Genre>,
    #[serde(default)]
    pub vote_average: Option<f64>,
    #[serde(default)]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub backdrop_path: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub credits: Credits,
    #[serde(default)]
    pub belongs_to_collection: Option<CollectionRef>,
    #[serde(default)]
    pub imdb_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExternalIds {
    #[serde(default)]
    pub imdb_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TvDetails {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub original_name: Option<String>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub tagline: Option<String>,
    #[serde(default)]
    pub episode_run_time: Vec<i64>,
    #[serde(default)]
    pub genres: Vec<Genre>,
    #[serde(default)]
    pub vote_average: Option<f64>,
    #[serde(default)]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub backdrop_path: Option<String>,
    #[serde(default)]
    pub first_air_date: Option<String>,
    #[serde(default)]
    pub credits: Credits,
    #[serde(default)]
    pub external_ids: Option<ExternalIds>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EpisodeDetails {
    pub episode_number: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub still_path: Option<String>,
    #[serde(default)]
    pub runtime: Option<i64>,
    #[serde(default)]
    pub air_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeasonDetails {
    pub season_number: i64,
    #[serde(default)]
    pub episodes: Vec<EpisodeDetails>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_movie_search_fixture() {
        let json = r#"{"results":[{"id":27205,"title":"Inception",
            "release_date":"2010-07-15","popularity":83.9,
            "poster_path":"/9gk7adHYeDvHkCSEqAvQNLV5Uge.jpg"}]}"#;
        let r: SearchResp = serde_json::from_str(json).unwrap();
        assert_eq!(r.results[0].id, 27205);
        assert_eq!(r.results[0].year(), Some(2010));
    }

    #[test]
    fn parse_tv_search_fixture() {
        let json = r#"{"results":[{"id":1396,"name":"Breaking Bad",
            "first_air_date":"2008-01-20","popularity":120.0,"poster_path":null}]}"#;
        let r: SearchResp = serde_json::from_str(json).unwrap();
        assert_eq!(r.results[0].title.as_deref(), Some("Breaking Bad"));
        assert_eq!(r.results[0].year(), Some(2008));
    }

    #[test]
    fn parse_movie_details_fixture() {
        let json = r#"{"id":27205,"title":"Inception","runtime":148,
            "genres":[{"id":28,"name":"Action"}],
            "imdb_id":"tt1375666",
            "belongs_to_collection":{"id":10,"name":"Inception Collection"},
            "credits":{"cast":[{"name":"Leonardo DiCaprio","character":"Cobb",
            "profile_path":"/x.jpg"}]}}"#;
        let d: MovieDetails = serde_json::from_str(json).unwrap();
        assert_eq!(d.runtime, Some(148));
        assert_eq!(d.imdb_id.as_deref(), Some("tt1375666"));
        assert_eq!(d.belongs_to_collection.as_ref().map(|c| c.id), Some(10));
        assert_eq!(d.genres[0].name, "Action");
        assert_eq!(d.credits.cast[0].character.as_deref(), Some("Cobb"));
    }

    #[test]
    fn parse_season_fixture() {
        let json = r#"{"season_number":1,"episodes":[
            {"episode_number":1,"name":"Pilot","runtime":58,"air_date":"2008-01-20"}]}"#;
        let s: SeasonDetails = serde_json::from_str(json).unwrap();
        assert_eq!(s.episodes[0].name.as_deref(), Some("Pilot"));
    }
}
