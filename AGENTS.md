# AGENTS.md

Working agreement for this repository. It applies to humans and to automated agents alike.

## What this repository is

A temporary rebuild of Muajjin with one Rust engine and native UI per platform. It will be
merged back into `MuslimTechnician/muajjin`; this repository never ships a release.

Do not copy text, translations, artwork, store metadata, documentation or code from the old
repository. It may be read only for continuity facts: the released application id, signing
continuity, the format of existing user data, and F-Droid requirements.

## Non-negotiable architecture

- **The engine is Rust and is shared.** Every platform calls the same `core` crate.
- **The core is pure.** Inputs are explicit (date, coordinates, settings); outputs are values
  (UTC instants, derived dates). No clock reads, no files, no network, no global state, no
  environment variables, no locale defaults. If a function needs "now", callers pass it in.
- **`ffi/` is a boundary, not a layer.** It may rename, unwrap and convert. It may not
  calculate, validate, default or format. Anything worth testing belongs in `core`.
- **Kotlin holds no domain logic.** No prayer arithmetic, no Hijri arithmetic, no timezone
  database handling, no coordinate maths. Kotlin reads platform state, calls the engine and
  renders the result.
- **Native UI only.** No Capacitor, React, Flutter, Compose Multiplatform, Kotlin
  Multiplatform or any other cross-platform UI toolkit. Android uses Jetpack Compose, iOS
  will use SwiftUI, web will be its own thing.
- **Platform folders exist only when the platform does.** No placeholder `ios/`, `web/` or
  `wasm/` directories.

## Rules that are easy to break

- `Cargo.lock` and `gradle/verification-metadata.xml` are committed and must stay accurate.
  Always build with `--locked`.
- Generated artefacts are never committed: UniFFI Kotlin sources, `strings.xml`, `jniLibs`,
  APKs. They are built by `scripts/build-rust-android.sh` and `cargo xtask i18n generate`.
- Versions are pinned exactly in `rust-toolchain.toml`, `Cargo.toml`, `libs.versions.toml`,
  `gradle-wrapper.properties` and the NDK version in `apps/android/app/build.gradle.kts`.
  Bumping one is a reviewed change, not a side effect.
- Nothing in this repository signs, tags or publishes. No keystores, no release workflows.
- `i18n/en.json` is the reference catalogue. `i18n/bn.json` must contain exactly the same
  keys and placeholders; `cargo xtask i18n check` enforces it.
- The build must stay reproducible. Run `scripts/verify-repro.sh` before proposing changes
  that touch the engine, the Android build or the toolchain.

## Versioning

- This repository: `versionName 0.1.0`, `versionCode 1`, application id
  `org.muslimtechnician.muajjin.next` (debug builds add `.debug`).
- After the merge back: `3.0.0` / `300`, application id `org.muslimtechnician.muajjin`,
  continuing the current release series `2.7.5` / `275`.

## Commands

```sh
cargo test --locked                    # engine and task tests
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo deny check
cargo xtask i18n check                 # catalogue validation
cargo xtask i18n generate              # Android string resources

cd apps/android && ./gradlew lint testDebugUnitTest assembleDebug assembleRelease
scripts/build-rust-android.sh          # engine -> .so + Kotlin bindings
scripts/verify-repro.sh                # two clean builds, byte comparison
```

`ANDROID_HOME` must point at an Android SDK with platform 37.2, build-tools 37.0.0 and NDK
28.2.13676358.

## Decision records

Design decisions are recorded in `docs/decisions/`. If a change contradicts a record, write a
new record that supersedes it instead of editing history silently.
