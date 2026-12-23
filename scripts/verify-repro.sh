#!/usr/bin/env bash
#
# Reproducibility check: build the unsigned release APK twice, from the same sources, in two
# different directories, and compare the results byte for byte.
#
# Two different paths matter. A same-directory rebuild hides path leakage into the binaries,
# which is exactly the class of bug that makes a published APK unverifiable.
#
# The two builds run one after another and each tree is removed as soon as its APK has been
# copied out, so the check needs space for one build at a time.
#
# Usage: scripts/verify-repro.sh
#   TMPDIR=/path  where the scratch trees are created (default: system temp)
# Exit status: 0 when both APKs are identical, 1 otherwise.

set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

if [[ -z "${ANDROID_HOME:-}" && -z "${ANDROID_SDK_ROOT:-}" && -d "${HOME}/Android/Sdk" ]]; then
  export ANDROID_HOME="${HOME}/Android/Sdk"
fi

work_dir="$(mktemp -d "${TMPDIR:-/tmp}/muajjin-repro.XXXXXXXX")"
artifacts="$work_dir/artifacts"
mkdir -p "$artifacts"
cleanup() { rm -rf "$work_dir"; }
trap cleanup EXIT

# Copy exactly what would be committed: tracked files plus untracked files that are not
# ignored. Build outputs, caches and downloaded toolchains stay behind.
copy_tree() {
  local destination="$1"
  mkdir -p "$destination"
  git -C "$repo_root" ls-files -z --cached --others --exclude-standard |
    tar -C "$repo_root" --null -T - -cf - |
    tar -C "$destination" -xf -
}

build_variant() {
  local label="$1" destination="$2" apk_out="$3"

  echo "==> ${label}: copying sources to ${destination}" >&2
  copy_tree "$destination"

  echo "==> ${label}: building" >&2
  (
    cd "$destination/apps/android"
    TZ=UTC LC_ALL=C.UTF-8 ./gradlew --no-daemon --no-build-cache --quiet assembleRelease
  ) >&2

  local apk="$destination/apps/android/app/build/outputs/apk/release/app-release-unsigned.apk"
  if [[ ! -f "$apk" ]]; then
    echo "error: expected an unsigned release APK at ${apk}" >&2
    exit 1
  fi

  cp "$apk" "$apk_out"

  # Free the space before the next build: one build tree at a time.
  echo "==> ${label}: removing the build tree" >&2
  rm -rf "$destination"
}

build_variant "first build" "$work_dir/a" "$artifacts/first.apk"
build_variant "second build" "$work_dir/b" "$artifacts/second.apk"

first_hash="$(sha256sum "$artifacts/first.apk" | cut -d' ' -f1)"
second_hash="$(sha256sum "$artifacts/second.apk" | cut -d' ' -f1)"

echo
echo "first  build: ${first_hash}"
echo "second build: ${second_hash}"

if [[ "$first_hash" == "$second_hash" ]]; then
  echo "reproducible: the two unsigned release APKs are identical"
  exit 0
fi

echo "not reproducible: the two unsigned release APKs differ" >&2
echo "keep the scratch tree with TMPDIR and compare: unzip -lv <apk>, diff the entry lists," >&2
echo "then look for absolute paths, timestamps or build counters inside the entries" >&2
exit 1
