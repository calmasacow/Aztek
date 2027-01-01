#!/usr/bin/env bash
# The workspace has one integration-test binary per file, and every one of them statically links the heavy crates.
# Building the whole set at once needs more disk than a runner has, so build and run the integration tests a batch
# at a time and delete each batch's binaries before the next one.
# tools/ci/test-workspace.sh [--quick] [batch size]
#   --quick  lib/bin/doc tests plus a small cross-crate set of integration suites. Linux runs the full set; the
#            other platforms run this, then build, package and smoke test their own binary.
set -euo pipefail
quick=0
rest=()
for a in "$@"; do
  case "$a" in
    --quick) quick=1 ;;
    *) rest+=("$a") ;;
  esac
done
batch="${rest[0]:-40}"
case "$batch" in ''|*[!0-9]*|0) batch=40 ;; esac
target="${CARGO_TARGET_DIR:-target}"
# No more compiler jobs than the machine has cores and memory for.
jobs=$(tools/build-jobs.sh)
export CARGO_BUILD_JOBS="$jobs"
# Batches that failed. Every batch runs to the end, so one run shows every failing test, not only the first.
failed=()

# Libraries, binaries and doc tests are a few binaries each: run them the ordinary way.
cargo test --workspace --lib --bins
cargo test --workspace --doc

# A representative set across crates: core behaviour, files, shading, animation, commands, host MEL/Python, USD and
# UV. Linux runs every suite; these give the other platforms real coverage without 800 separate test links.
quick_tests=(
  aztek_core:core
  aztek_dg:evaluation
  aztek_geo:normals
  aztek_geo:render_mesh
  aztek_scene:ma_file
  aztek_scene:mb_file
  aztek_scene:shading
  aztek_scene:anim_more
  aztek_scene:commands
  aztek_scene:sound
  aztek_host:basics
  aztek_host:basics_python
  aztek_host:shading_mel
  aztek_host:scene_import
  aztek_host:mel
  aztek_host:channel_box_slide
  aztek_host:what_is_script_path
  aztek_usd:export
  aztek_uv:uv
)
if [ "$quick" = 1 ]; then
  for entry in "${quick_tests[@]}"; do
    pkg=${entry%%:*}
    name=${entry#*:}
    if ! cargo test --no-fail-fast -p "$pkg" --test "$name"; then
      failed+=("$pkg --test $name")
    fi
    find "$target/debug" -type f \( -name "$name-????????????????" -o -name "$name-????????????????.*" \) -delete 2>/dev/null || true
  done
  if [ "${#failed[@]}" -gt 0 ]; then
    echo "::error::failing suites: $(IFS=';'; echo "${failed[*]}" | sed 's/;/; /g')"
    exit 1
  fi
  exit 0
fi

for dir in crates/*/; do
  [ -d "$dir/tests" ] || continue
  # The package name, from the [package] table (aztek_app also names a binary). awk, not sed: BSD sed on macOS
  # rejects the closing } straight after the substitute's p, which is what GNU sed accepts.
  pkg=$(awk -F'"' '/^\[package\]/{seen=1; next} seen && /^\[/{exit} seen && /^name[[:space:]]*=/{print $2; exit}' "$dir/Cargo.toml")
  [ -n "$pkg" ] || continue
  names=()
  for f in "$dir"tests/*.rs; do
    [ -e "$f" ] || continue
    names+=("$(basename "$f" .rs)")
  done
  [ "${#names[@]}" -gt 0 ] || continue

  total="${#names[@]}"
  batches=$(( (total + batch - 1) / batch ))
  for ((i = 0; i < total; i += batch)); do
    chunk=("${names[@]:i:batch}")
    args=()
    for n in "${chunk[@]}"; do args+=(--test "$n"); done
    first=$((i + 1))
    last=$((i + ${#chunk[@]}))
    batch_no=$((i / batch + 1))
    echo "::group::$pkg: tests $first-$last of $total (batch $batch_no/$batches)"
    cargo test --no-fail-fast -p "$pkg" "${args[@]}" || failed+=("$pkg tests $first-$last")
    echo "::endgroup::"
    # The binaries are no longer needed; the next batch relinks only its own. Cargo keeps them in debug/deps or, with
    # its newer build-dir layout, in debug/build/<package>/<hash>/out, so look for them anywhere under debug. One
    # scan for the whole batch, not one per test: this is the slow part on Windows, which is also why the match is by
    # name (test-<16 hex>, plus .d and .dSYM sidecars) with ? rather than a regex: BSD find on macOS has no -regex.
    expr=()
    for n in "${chunk[@]}"; do
      [ "${#expr[@]}" -gt 0 ] && expr+=(-o)
      expr+=(-name "$n-????????????????" -o -name "$n-????????????????.*")
    done
    find "$target/debug" -type f \( "${expr[@]}" \) -delete 2>/dev/null || true
    df -h "$target" 2>/dev/null | tail -n 1 || true
  done
done

if [ "${#failed[@]}" -gt 0 ]; then
  echo "::error::failing batches: $(IFS=';'; echo "${failed[*]}" | sed 's/;/; /g')"
  exit 1
fi
