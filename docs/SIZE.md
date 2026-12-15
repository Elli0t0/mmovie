# Size report

Release profile (root Cargo.toml): opt-level "s", lto, codegen-units 1,
panic abort, strip.

| Milestone | Version | JS bundle | JS gzip | CSS | Binary/APK |
|---|---|---|---|---|---|
| M0 | 0.0.1 | 219 kB | 68.6 kB | 6.1 kB | not measured |
| M4 | 0.0.5 | 348 kB | 107.7 kB | — | not measured |
| M7 | 0.0.8 | 359.7 kB | 110.8 kB | 13.4 kB | measure with `cargo build --release` + `cargo bloat --release` on Arch |

Binary size is not measured in the dev VM (no WebKitGTK); measure on Arch
and fill this table. Android APK size pending the generated Android project.

M10 (0.1.0): JS bundle ~360 kB (111 kB gzip). Binary/APK unmeasured in dev VM.

- Inter Variable latin woff2: 48,368 B in UI dist (Step 6 Phase 2); APK impact to confirm on release.
