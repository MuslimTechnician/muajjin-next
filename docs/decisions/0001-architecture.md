# 0001 — Architecture: one Rust engine, native UI per platform

- Status: accepted
- Date: 2026-12-24

## Context

Muajjin currently ships a web interface inside a native shell, with prayer-time computation
implemented in TypeScript for the app and reimplemented in Java for the Android widget. Two
implementations of the same religious calculation is a correctness risk: they can disagree,
and every fix has to be made twice.

The rebuild separates the part that must be identical everywhere from the part that must feel
native on each platform.

## Decision

1. **One calculation engine, written in Rust.** It lives in `core/` and is shared by every
   platform. Rust is chosen for a single implementation, strong typing over dates and numbers,
   straightforward cross-compilation, and available bindings for Android, iOS and web.

2. **The engine is pure.** A call takes its inputs explicitly — date, coordinates, settings —
   and returns values: UTC instants, Hijri dates, derived moments. It never reads the clock,
   the filesystem, the network, the environment or a global. Consequences:
   - the same call with the same inputs always returns the same output, on every platform;
   - results can be pinned by golden cases in `testdata/` without mocks;
   - "now" is a value supplied by the caller, never something the engine looks up.

3. **`ffi/` is a boundary, not a layer.** It exposes engine calls to foreign languages through
   UniFFI and does nothing else: no calculation, no validation, no defaults, no formatting, no
   platform behaviour. If a value needs shaping, it is shaped in `core/` where it is tested
   once.

4. **Each platform has its own native UI.** Android uses Kotlin and Jetpack Compose, iOS will
   use Swift and SwiftUI, web will be built with web technology. No Capacitor, no React, no
   Flutter, no Compose Multiplatform, no Kotlin Multiplatform, no WebView-based shell.

5. **Android is first.** It is the only platform that exists today. `apps/ios/` and `apps/web/`
   will be created when work on them starts, not before.

6. **Platform code holds no domain logic.** Kotlin (and later Swift and TypeScript) may read
   platform state, convert it to engine inputs, call the engine, and render results. It may not
   compute prayer times, convert Hijri dates, resolve time zones or apply calculation methods.

7. **Bindings are generated, never written by hand and never committed.** They are produced
   from the compiled library during the build, so they cannot drift from the Rust API.

## Consequences

- The engine can be tested exhaustively on the host, once, for all platforms.
- Three UI implementations eventually exist. That is the accepted cost of native UI.
- An Android build now needs a Rust toolchain and the NDK in addition to the Android SDK.
  This affects local setup, CI and the F-Droid recipe, and is recorded in the build
  documentation.
- UniFFI pulls JNA into the Android app for FFI marshalling. That is a real dependency with
  its own cost; it is pinned and verified like any other.
- Any engine change is a change to every platform's behaviour at once. The golden cases are
  the guard, so they must be written before the behaviour they describe.

## Explicitly not decided here

Feature scope — which calculations, settings, screens and platforms are in or out — is
undecided and recorded as open questions in `0003-feature-scope.md`.
