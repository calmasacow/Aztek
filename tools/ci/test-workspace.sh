#!/usr/bin/env bash
# The workspace has one integration-test binary per file, and every one of them statically links the heavy crates.
# Building the whole set at once needs more disk than a runner has, so build and run the integration tests a batch
# at a time and delete each batch's binaries before the next one.
# tools/ci/test-workspace.sh [batch size]
set -euo pipefail
batch="${1:-40}"
target="${CARGO_TARGET_DIR:-target}"

# Libraries, binaries and doc tests are a few binaries each: run them the ordinary way.
cargo test --workspace --lib --bins
cargo test --workspace --doc

for dir in crates/*/; do
  [ -d "$dir/tests" ] || continue
  # The package name, from the [package] table (aztek_app also names a binary).
  pkg=$(sed -n '/^\[package\]/,/^\[/{s/^name[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p}' "$dir/Cargo.toml" | head -n 1)
  [ -n "$pkg" ] || continue
  names=()
  for f in "$dir"tests/*.rs; do
    [ -e "$f" ] || continue
    names+=("$(basename "$f" .rs)")
  done
  [ "${#names[@]}" -gt 0 ] || continue

  for ((i = 0; i < ${#names[@]}; i += batch)); do
    chunk=("${names[@]:i:batch}")
    args=()
    for n in "${chunk[@]}"; do args+=(--test "$n"); done
    echo "::group::$pkg: ${#chunk[@]} of ${#names[@]} integration tests"
    cargo test -p "$pkg" "${args[@]}"
    echo "::endgroup::"
    # The binaries are no longer needed; the next batch relinks only its own. Cargo keeps them in debug/deps or, with
    # its newer build-dir layout, in debug/build/<package>/<hash>/out, so look for them anywhere under debug.
    for n in "${chunk[@]}"; do
      find "$target/debug" -type f -regextype posix-extended -regex ".*/$n-[0-9a-f]{16}(\\.exe)?" -delete 2>/dev/null || true
    done
    df -h "$target" 2>/dev/null | tail -n 1 || true
  done
done
