#!/usr/bin/env bash
# Runs a test command, retrying only failures that look like infrastructure.
#
# A deterministic test failure is reported once and exits immediately. This keeps a
# two-hour suite from being run twice just to hit the same assertion again.
# usage: tools/ci/retry-tests.sh <attempts> <command...>
set -uo pipefail
n=$1
shift

# Failures cargo, the linker and the downloaders report when the runner itself is
# the problem. Anything else is treated as a deterministic test or build failure.
transient='No space left|LNK1180|insufficient disk space|Bus error|ld terminated|link\.exe.*failed|checksum failed|failed to download|Could not resolve|Connection (timed out|reset)|Temporary failure|Killed|signal: 9|out of memory|Cannot allocate memory'

for i in $(seq 1 "$n"); do
  log=$(mktemp)
  "$@" 2>&1 | tee "$log"
  rc=${PIPESTATUS[0]}
  if [ "$rc" = 0 ]; then
    rm -f "$log"
    exit 0
  fi
  if ! grep -Eqi "$transient" "$log"; then
    echo "::error::deterministic failure (exit $rc); not retrying" >&2
    rm -f "$log"
    exit "$rc"
  fi
  rm -f "$log"
  if [ "$i" = "$n" ]; then
    echo "::error::failed $n times ($rc): $*" >&2
    exit "$rc"
  fi
  echo "::warning::attempt $i of $n failed ($rc): $*. Retrying after a transient failure." >&2
  export CARGO_BUILD_JOBS=1 CMAKE_BUILD_PARALLEL_LEVEL=1 RUST_TEST_THREADS=1
  sleep $((i * 60))
done
