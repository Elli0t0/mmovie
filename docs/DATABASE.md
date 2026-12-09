# Database

SQLite via rusqlite (bundled), migrations via rusqlite_migration
(`crates/mmovie-core/migrations/`, applied in order, tracked with
`user_version`). One connection behind `Arc<Mutex<_>>` in the app,
WAL + foreign keys on.

Schema: `libraries`, `titles` (movie|series), `episodes`, `files`
(exactly one of title_id/episode_id), `watch_state`, `user_data`,
`collections` + `collection_items`, `settings`. See
`migrations/0001_init.sql` for the full definition.

Settings keys: `tmdb_token`, `tmdb_language` (default `en-US`),
`proxy_url`, `player_linux_path` (default `mpv`), `player_android`
(`chooser` | package name).
