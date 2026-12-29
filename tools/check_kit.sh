#!/usr/bin/env bash
# Compiles the plug-in kit, its samples and the mGear plug-ins the tests build with clang and GCC, to catch in a minute what would fail the
# macOS (clang) and Linux builds: tools/check_kit.sh. Two files at a time, so a syntax check stays light on runner memory; only errors fail it;
# the plug-ins' own warnings are theirs.
set -uo pipefail
cd "$(dirname "$0")/.."
fail=0
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
for cxx in clang++ g++; do
  command -v "$cxx" >/dev/null || { echo "$cxx: not installed, skipped"; continue; }
  # C++14, the oldest the kit's plug-ins are built with, and C++20, the VFX Reference Platform CY2027 standard.
  for std in c++14 c++20; do
    for f in devkit/src/*.cpp crates/aztek_host/tests/mgear_plugins/*/*.cpp devkit/samples/*/*.cpp devkit/tests/*.cpp; do
      [ -f "$f" ] || continue
      printf '%s\0%s\0%s\0' "$cxx" "$std" "$f" >> "$tmp"
    done
  done
done

check_one() {
  local cxx=$1 std=$2 f=$3 out msg
  if ! out=$("$cxx" -std="$std" -DREQUIRE_IOSTREAM -D_BOOL -DLINUX -fsyntax-only -Idevkit/include -Idevkit/src -I"$(dirname "$f")" "$f" 2>&1); then
    msg=$(printf '%s -std=%s %s:\n' "$cxx" "$std" "$f"; printf '%s\n' "$out" | grep -E "error" | head -5)
    printf '%s\n' "$msg"
    return 1
  fi
}
export -f check_one
if [ -s "$tmp" ]; then
  xargs -0 -P2 -n3 bash -c 'check_one "$@"' _ < "$tmp" || fail=1
fi
[ $fail = 0 ] && echo "kit and plug-ins: no errors"
exit $fail
