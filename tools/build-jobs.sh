#!/usr/bin/env bash
# Prints how many jobs a build may run at once on this machine, so that it leaves room for everything else:
#   tools/build-jobs.sh             the number, with a line on stderr saying what it was worked out from
#   AZTEK_JOBS=6 tools/build-jobs.sh   6, whatever the machine has
# The number is the smaller of two: the cores less one (less two from eight cores on), and the free memory, less 2 GB
# kept back, at 2 GB a job. It is never below one. In a release build on Linux on 01/01/2027 the compiler took 3.4 GB
# for aztek_scene, 2.1 GB for aztek_host and at most 1.4 GB for anything else; three jobs together peaked at 4.0 GB.
# CARGO_BUILD_JOBS and CMAKE_BUILD_PARALLEL_LEVEL, when set, lower it and never raise it: CI sets them to two, and to
# one after a failure.
# build-jobs.ps1 is the same for Windows: change both together.
set -euo pipefail

is_count() { case "${1:-}" in '' | *[!0-9]* | 0*) return 1 ;; esac; }

if [ -n "${AZTEK_JOBS:-}" ]; then
  is_count "$AZTEK_JOBS" || { echo "AZTEK_JOBS is '$AZTEK_JOBS': give a number of jobs, 1 or more" >&2; exit 1; }
  echo "Building with $AZTEK_JOBS jobs at once (AZTEK_JOBS)." >&2
  echo "$AZTEK_JOBS"
  exit 0
fi

# Cores, and megabytes of memory a program could take without anything being swapped out: free, or only caching files.
cores='' free=''
if [ "$(uname -s)" = Darwin ]; then
  cores=$(sysctl -n hw.logicalcpu 2>/dev/null || true)
  free=$(vm_stat 2>/dev/null | awk '
    /page size of/ { for (i = 1; i < NF; i++) if ($i == "of") size = $(i + 1) }
    /^Pages free:/ || /^Pages purgeable:/ || /^File-backed pages:/ { sub(/\.$/, "", $NF); pages += $NF }
    END { if (size && pages) printf "%d", pages * size / 1048576 }' || true)
else
  cores=$(nproc 2>/dev/null || true)
  # MSYS, on Windows, has no MemAvailable.
  free=$(awk '/^MemFree:/ { f = $2 } /^MemAvailable:/ { a = $2 } END { if (a == "") a = f; if (a != "") printf "%d", a / 1024 }' \
    "${AZTEK_MEMINFO:-/proc/meminfo}" 2>/dev/null || true)
  # A container may be allowed less than the machine has.
  group=${AZTEK_CGROUP:-/sys/fs/cgroup}
  limit=$(cat "$group/memory.max" 2>/dev/null || true)
  if is_count "$limit"; then
    used=$(cat "$group/memory.current" 2>/dev/null || echo 0)
    left=$(((limit - used) / 1048576))
    [ "$left" -ge 0 ] || left=0
    if [ -z "$free" ] || [ "$left" -lt "$free" ]; then free=$left; fi
  fi
fi

# What can't be read is taken as little: a slow build is better than a frozen machine.
is_count "$cores" || cores=2
[ -n "$free" ] || free=4096

jobs=$((cores - 1))
[ "$cores" -lt 8 ] || jobs=$((cores - 2))
by_memory=$(((free - 2048) / 2048))
[ "$by_memory" -ge "$jobs" ] || jobs=$by_memory
for cap in "${CARGO_BUILD_JOBS:-}" "${CMAKE_BUILD_PARALLEL_LEVEL:-}"; do
  if is_count "$cap" && [ "$cap" -lt "$jobs" ]; then jobs=$cap; fi
done
[ "$jobs" -ge 1 ] || jobs=1

echo "Building with $jobs job(s) at once: $cores cores, $((free / 1024)) GB of memory free. AZTEK_JOBS=<n> sets another number." >&2
echo "$jobs"
