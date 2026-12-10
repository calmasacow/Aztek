#!/usr/bin/env bash
# Run cargo with a small CPU set and an address-space cap, for several agents working on one host.
# tools/ci/limited-cargo.sh [cargo args...]
# Set AZTEK_CPU_SET per agent (2-4 cores) and leave the rest to the defaults.
set -euo pipefail
cpus="${AZTEK_CPU_SET:-0-3}"
mem="${AZTEK_MEM_KB:-12000000}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-1}"
export CMAKE_BUILD_PARALLEL_LEVEL="${CMAKE_BUILD_PARALLEL_LEVEL:-2}"
ulimit -v "$mem" 2>/dev/null || true
exec taskset -c "$cpus" cargo "$@"
