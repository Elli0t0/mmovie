//! mmovie-core: all business logic for mmovie.
//!
//! Pure Rust, no Tauri dependency, fully unit-testable with `cargo test`.

pub mod db;
pub mod error;
pub mod images;
pub mod indexer;
pub mod metadata;
pub mod omdb;
pub mod parser;
pub mod player;
pub mod scanner;
pub mod settings;
pub mod tmdb;
