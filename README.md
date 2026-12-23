# muajjin-next

A rebuild of Muajjin with a single Rust calculation engine and platform-specific native UI.

This repository is temporary. It exists so the new architecture can be developed and
reviewed in isolation, and it will be merged back into
[MuslimTechnician/muajjin](https://github.com/MuslimTechnician/muajjin).

## Status

Foundation only. There is no prayer-time logic, no Hijri conversion, and no product UI yet.
The engine exposes a single version function so that the Rust → UniFFI → Kotlin path is
proven end to end before any real work starts.

## Architecture

The engine is written once in Rust and used by every platform. Each platform draws its own
native UI on top of it.

```
        Rust core (pure, no I/O)
                 │
              UniFFI                 ← the only binding layer, no logic
        ┌────────┼────────┐
     Kotlin    Swift     Web            ← platform UI, per-platform toolkits
    (Android)  (iOS)    (future)
```

The core is a pure function library: date, coordinates and settings in, UTC instants and
derived values out. It never reads the clock, the filesystem or the network. Kotlin holds no
calculation logic; it converts platform values to core types, calls the engine, and renders
the result.

Android is the first platform. iOS in Swift and a web build come later; the folders for
them do not exist yet on purpose.

## Layout

| Path                 | Contents                                                              |
| -------------------- | --------------------------------------------------------------------- |
| `core/`              | Rust calculation engine. Pure, no I/O, no `unsafe`.                   |
| `ffi/`               | UniFFI wrapper crate. Binding surface only, no logic.                 |
| `apps/android/`      | Kotlin Gradle project, Jetpack Compose UI.                            |
| `i18n/`              | `en.json` and `bn.json`, the source of truth for user-facing strings. |
| `testdata/`          | Golden cases for prayer times and Hijri dates.                        |
| `xtask/`             | Repo tasks: i18n generation and validation.                           |
| `scripts/`           | Build and reproducibility entry points.                               |
| `docs/decisions/`    | Architecture decision records.                                        |
| `.github/workflows/` | CI: Rust, Android, reproducibility.                                   |

## Requirements

- Rust 1.99.1 (pinned by `rust-toolchain.toml`)
- Android SDK with platform 37.2, build-tools 37.0.0
- Android NDK 28.2.13676358
- JDK 21
- Gradle 9.9.4 (pinned by the wrapper, no system install needed)
- `cargo-ndk` 4.1.2 and `cargo-deny` 0.22.3

Set `ANDROID_HOME` to the SDK directory; the Android build and `scripts/build-rust-android.sh`
both read it.

## Build

```sh
# Rust
cargo test --locked
cargo run -p xtask -- i18n check

# Android (debug, installs nothing, builds the Rust libraries first)
cd apps/android
./gradlew assembleDebug
```

The Gradle build calls `scripts/build-rust-android.sh`, which compiles the engine for every
Android ABI, generates the Kotlin bindings from UniFFI, and places both under `app/build/`.
Neither the bindings nor the shared libraries are committed.

## Reproduction check

```sh
scripts/verify-repro.sh
```

Builds the unsigned release APK twice from a clean state and compares the SHA-256 of both
APKs. CI runs the same script. See `docs/decisions/0004-reproducible-builds.md`.

## Versions

Development builds in this repository are `0.1.0` (`versionCode 1`) with the temporary
application id `org.muslimtechnician.muajjin.next`. The first release after merging back
into the main repository is `3.0.0` (`versionCode 300`), continuing from `2.7.5` / `275`.
The application id returns to `org.muslimtechnician.muajjin` at that point.

## License

MIT. See [LICENSE](LICENSE).
