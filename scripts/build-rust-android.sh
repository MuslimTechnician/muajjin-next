#!/usr/bin/env bash
#
# Build the Rust engine for Android and generate the Kotlin bindings.
#
# Outputs (both inside the Android build directory, never committed):
#   apps/android/app/build/rustJniLibs/<abi>/libmuajjin_ffi.so
#   apps/android/app/build/generated/uniffi/kotlin/org/muslimtechnician/muajjin/core/*.kt
#
# Requirements: cargo-ndk, a pinned Rust toolchain (rust-toolchain.toml) and NDK 28.2+.

set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

# cargo-ndk locates the NDK through these variables. Gradle only passes them on when they are
# already set, so resolve the SDK once here and fail with a readable message if it is missing.
if [[ -z "${ANDROID_HOME:-}" && -z "${ANDROID_SDK_ROOT:-}" && -z "${ANDROID_NDK_HOME:-}" ]]; then
  if [[ -d "${HOME}/Android/Sdk" ]]; then
    export ANDROID_HOME="${HOME}/Android/Sdk"
  else
    echo "error: set ANDROID_HOME (or ANDROID_NDK_HOME) to your Android SDK directory" >&2
    exit 1
  fi
fi
export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-${ANDROID_HOME}}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  ndk_version="$(
    sed -n 's/^[[:space:]]*ndkVersion[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' \
      apps/android/app/build.gradle.kts | head -n 1
  )"
  if [[ -z "$ndk_version" ]]; then
    echo "error: could not read ndkVersion from apps/android/app/build.gradle.kts" >&2
    exit 1
  fi
  ANDROID_NDK_HOME="${ANDROID_HOME}/ndk/${ndk_version}"
  if [[ ! -d "$ANDROID_NDK_HOME" ]]; then
    echo "error: NDK ${ndk_version} not found at ${ANDROID_NDK_HOME}" >&2
    echo "install it with: sdkmanager \"ndk;${ndk_version}\"" >&2
    exit 1
  fi
  export ANDROID_NDK_HOME
fi
echo "using NDK: ${ANDROID_NDK_HOME}"

# Cargo does not track which NDK the cargo-ndk linker wrapper resolved, so a cached build could
# silently keep a binary linked against a different NDK. The stamp makes that visible and
# forces a relink when the NDK moves.
target_dir="${CARGO_TARGET_DIR:-$repo_root/target}"
ndk_stamp="$target_dir/.muajjin-ndk"
if [[ -f "$ndk_stamp" && "$(cat "$ndk_stamp")" != "$ANDROID_NDK_HOME" ]]; then
  echo "NDK changed since the last build; forcing a relink"
  cargo clean --package muajjin-ffi >/dev/null 2>&1 || true
fi
mkdir -p "$target_dir"
printf '%s' "$ANDROID_NDK_HOME" > "$ndk_stamp"

abis="${MUAJJIN_ABIS:-arm64-v8a,armeabi-v7a,x86_64}"
profile="${MUAJJIN_CARGO_PROFILE:-release}"

jni_libs_dir="$repo_root/apps/android/app/build/rustJniLibs"
bindings_dir="$repo_root/apps/android/app/build/generated/uniffi/kotlin"

IFS=',' read -r -a abi_list <<< "$abis"
target_args=()
for abi in "${abi_list[@]}"; do
  target_args+=(-t "$abi")
done

# Reproducibility: absolute build paths are erased from the binaries so that two checkouts in
# different directories produce the same bytes, and the GNU build id (which embeds the link
# time and output path) is dropped.
rustflags=(
  "--remap-path-prefix=${repo_root}=/muajjin-next"
  "--remap-path-prefix=${CARGO_HOME:-${HOME}/.cargo}=/cargo"
  "--remap-path-prefix=${RUSTUP_HOME:-${HOME}/.rustup}=/rustup"
  "-C link-arg=-Wl,--build-id=none"
)
export RUSTFLAGS="${rustflags[*]} ${RUSTFLAGS:-}"

rm -rf "$jni_libs_dir" "$bindings_dir"
mkdir -p "$jni_libs_dir" "$bindings_dir"

echo "building engine for: ${abi_list[*]} (profile: ${profile})"
cargo ndk "${target_args[@]}" \
  -o "$jni_libs_dir" \
  build --profile "$profile" --locked --package muajjin-ffi

reference_library="$jni_libs_dir/${abi_list[0]}/libmuajjin_ffi.so"

echo "generating Kotlin bindings from ${reference_library#"$repo_root"/}"
cargo run --quiet --locked --package muajjin-ffi --features bindgen-cli --bin uniffi-bindgen -- \
  generate \
  --library "$reference_library" \
  --language kotlin \
  --out-dir "$bindings_dir" \
  --no-format

echo "done"
