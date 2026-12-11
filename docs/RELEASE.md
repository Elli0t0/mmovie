# Release

Version scheme: PATCH 0–10, then MINOR+1 and PATCH 0 (0.0.10 → 0.1.0).
Use `scripts/bump-version.sh`, add the CHANGELOG entry, tag `vX.Y.Z`.

## Linux (AppImage)

```bash
npm --prefix ui ci && npm run tauri build -- --bundles appimage
# artifact: src-tauri/target/release/bundle/appimage/mmovie_<version>_amd64.AppImage
```

Arch package: `packaging/arch/PKGBUILD` (update pkgver + sha256sums).

## Android (signed APK)

Requires the generated Android project (docs/ANDROID.md) and a keystore
you keep forever — losing it means users cannot upgrade in place.

```bash
keytool -genkeypair -v -keystore mmovie-release.keystore \
  -alias mmovie -keyalg RSA -keysize 2048 -validity 10000
# configure signing in src-tauri/gen/android (keystore.properties, gitignored)
npm run tauri android build -- --apk --target aarch64
```

Never commit the keystore or its passwords.

## GitHub Release

Tag `vX.Y.Z`, attach the AppImage and APK, paste the CHANGELOG section.
Verify the tag matches Cargo.toml / tauri.conf.json / package.json first.
