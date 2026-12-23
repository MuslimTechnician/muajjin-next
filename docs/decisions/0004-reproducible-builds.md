# 0004 — Reproducible builds

- Status: accepted
- Date: 2026-12-24

## Why

Users install a binary. To trust it, they must be able to build the same binary from the same
source and get the same bytes. Reproducibility also makes an F-Droid binary comparable with an
upstream build, and it catches accidental non-determinism (absolute paths, timestamps, build
counters) before it becomes normal.

Reproducibility is not retrofitted. It is a property of the build from the first commit,
because the settings that provide it are cheap now and expensive later.

## What is pinned

| Component | Pinned in |
| --- | --- |
| Rust toolchain, components, Android targets | `rust-toolchain.toml` |
| Rust dependencies (exact versions, resolved) | `Cargo.lock`, built with `--locked` |
| UniFFI and every crate | `Cargo.toml` workspace dependencies |
| Gradle | `gradle/wrapper/gradle-wrapper.properties`, including a SHA-256 of the distribution |
| Android Gradle plugin, Kotlin, Compose, JNA, JUnit | `apps/android/gradle/libs.versions.toml` |
| Gradle dependencies (checksums) | `apps/android/gradle/verification-metadata.xml` |
| Android SDK, build-tools, NDK | `apps/android/app/build.gradle.kts` |
| Java language level | `compileOptions` (`17`); CI runs JDK 21 |
| cargo-ndk, cargo-deny | documented versions, installed with `--locked` in CI |

Dependency verification is strict: a dependency whose checksum is not listed fails the build.
Bumping a dependency therefore requires regenerating the metadata in the same commit.

## What the build does to stay deterministic

- **Path remapping.** `scripts/build-rust-android.sh` passes
  `--remap-path-prefix` for the repository root, `CARGO_HOME` and `RUSTUP_HOME`, so a build in
  `/home/a/project` and a build in `/tmp/b/project` produce the same object code.
- **No build id.** `-C link-arg=-Wl,--build-id=none`. The GNU build id hashes layout and can
  differ with link order; nothing here needs it.
- **Single codegen unit, LTO, no incremental.** `codegen-units = 1`, `lto = "fat"`,
  `incremental = false` in the release profile. Parallel code generation and incremental
  artifacts are common sources of layout differences.
- **Symbols kept, debug info dropped.** `strip = "debuginfo"`, because UniFFI reads binding
  metadata from symbols in the library. AGP strips the packaged libraries afterwards.
- **No dependency metadata block in the APK.** `dependenciesInfo` is off for both APK and
  bundle. This also avoids an F-Droid scanner rejection of the extra signing block.
- **No manual `zipalign`.** Alignment is produced by AGP, so there is one implementation, not
  two that can disagree.
- **No embedded build time or version code derived from the environment.** `versionCode` and
  `versionName` are literals in `app/build.gradle.kts`.
- **UTF-8 and a fixed locale** in Gradle (`file.encoding=UTF-8`); the reproduction check runs
  with `TZ=UTC` and `LC_ALL=C.UTF-8`.

## How it is verified

`scripts/verify-repro.sh`:

1. copies the working tree (tracked files plus untracked files that are not ignored) to two
   directories with different absolute paths;
2. builds the unsigned release APK in each with `--no-build-cache`;
3. compares the SHA-256 of the two APKs, and fails if they differ.

Two different paths are the point: a rebuild in the same directory would not exercise the path
remapping. CI runs the same script in the `repro` workflow.

## What it does not cover yet

- **Signed APKs.** This repository does not sign. Once signing exists, comparing two signed
  APKs byte for byte will not work directly (signature blocks differ); verification will need
  either a signature-aware comparison or a comparison of the unsigned content, and that
  decision belongs to the merge back.
- **The F-Droid build recipe.** F-Droid builds in its own environment with its own toolchain.
  Matching it needs the same JDK, SDK, NDK and Rust versions there, plus a recipe that builds
  the Rust libraries before Gradle.
- **Toolchain provisioning.** CI uses the runner image's JDK and a downloaded Android SDK.
  Pinning the runner image or moving to a container would close this gap.
- **Host library builds.** Only the Android artifacts are compared today. iOS and web builds
  will need their own checks.

## Changing this record

Any change to compiler flags, profile settings, or build tooling must state its effect on
reproducibility in the pull request, and `scripts/verify-repro.sh` must pass before merge.
