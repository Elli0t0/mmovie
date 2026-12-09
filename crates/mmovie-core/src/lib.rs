//! mmovie-core: all business logic for mmovie.
//!
//! Pure Rust, no Tauri dependency, fully unit-testable with `cargo test`.

pub mod db;
pub mod error;
pub mod indexer;
pub mod parser;
pub mod scanner;
