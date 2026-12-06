#!/usr/bin/env bash
# Harold's performance gate. Renders the benchmark scenes on this machine and can compare the result with a recorded
# baseline. Local only: it is deliberately not part of the shared CI, whose runners cannot give stable timings.
#
#   tools/harold_bench.sh --record docs/harold-bench-baseline.json
#   tools/harold_bench.sh --compare docs/harold-bench-baseline.json
#   tools/harold_bench.sh --compare docs/harold-bench-baseline.json --size 1920x1080
#
# The comparison uses process CPU time, not wall clock, so it survives a busy machine. Run both the baseline and the
# comparison on an otherwise idle machine when the numbers will be trusted.
set -euo pipefail
shopt -s nullglob
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

size=960x540
aa=3
repeat=5
record=""
compare=""
label=""
scenes=()
hss=()

usage() {
    cat <<'EOF'
usage: tools/harold_bench.sh [options]

  --record FILE    write the run as JSON to FILE
  --compare FILE   compare this run with a recorded baseline; exits non-zero on a regression or hash change
  --size WxH       image size (default 960x540)
  --aa N           camera samples (default 3)
  --repeat N       runs per scene, median reported (default 5)
  --scene NAME     a built-in scene: cornell, spheres, glass, textured, hair, or all (default all)
  --hss FILE       render an exported Harold scene file as an extra scene; files under
                   tools/harold_bench/scenes/ are always added
  --label TEXT     a free-form label stored in the JSON
  -h, --help       this text
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --record) record=$2; shift 2 ;;
        --compare) compare=$2; shift 2 ;;
        --size) size=$2; shift 2 ;;
        --aa) aa=$2; shift 2 ;;
        --repeat) repeat=$2; shift 2 ;;
        --scene) scenes+=("$2"); shift 2 ;;
        --hss) hss+=("$2"); shift 2 ;;
        --label) label=$2; shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "harold_bench: unknown argument $1" >&2; usage >&2; exit 2 ;;
    esac
done

if [ -z "$record" ] && [ -z "$compare" ]; then
    record=$(mktemp "${TMPDIR:-/tmp}/harold_bench.XXXXXX.json")
    trap 'rm -f "$record"' EXIT
fi

args=(--size "$size" --aa "$aa" --repeat "$repeat" --json)
if [ ${#scenes[@]} -eq 0 ]; then
    args+=(--scene all)
else
    for s in "${scenes[@]}"; do args+=(--scene "$s"); done
fi
for f in tools/harold_bench/scenes/*.hss; do
    hss+=("$f")
done
for f in "${hss[@]}"; do
    [ -f "$f" ] || { echo "harold_bench: no such scene file: $f" >&2; exit 2; }
    args+=(--hss "$f")
done
[ -n "$label" ] && args+=(--label "$label")

out=${record:-$(mktemp "${TMPDIR:-/tmp}/harold_bench.XXXXXX.json")}
[ -n "$record" ] || trap 'rm -f "$out"' EXIT

cargo run --quiet --release -p aztek_render --example harold_bench -- "${args[@]}" >"$out"
echo "harold_bench: wrote $out"

if [ -n "$compare" ]; then
    python3 tools/harold_bench_compare.py "$compare" "$out"
fi
