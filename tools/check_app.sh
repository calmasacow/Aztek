#!/usr/bin/env bash
# Compiles the shell's C++ (app/src) with clang and GCC as strict C++20, in a few minutes and without building Rust:
# what MSVC, AppleClang or GCC would stop on shows here before the long Windows, macOS and Linux builds reach it.
# Builds and runs the colour picker's test too, which needs only Qt.
# Two files at a time, so a syntax check stays light on runner memory.
# tools/check_app.sh. Needs Qt 6 development files and CMake; Ninja when it is there.
set -uo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
fail=0
gen=()
command -v ninja >/dev/null && gen=(-G Ninja)
for cxx in clang++ g++; do
  command -v "$cxx" >/dev/null || { echo "$cxx: not installed, skipped"; continue; }
  dir=$(mktemp -d)
  # The moc and uic output is all a syntax check needs: Python and the Rust build stay out of it.
  if ! cmake -S "$root" -B "$dir" "${gen[@]}" -DCMAKE_CXX_COMPILER="$cxx" -DCMAKE_EXPORT_COMPILE_COMMANDS=ON -DAZTEK_PYTHON=OFF -DAZTEK_TEST_COLOR_PICKER=ON -DCMAKE_AUTOGEN_ORIGIN_DEPENDS=OFF >"$dir/configure.log" 2>&1; then
    echo "$cxx: configure failed"; tail -20 "$dir/configure.log"; fail=1; continue
  fi
  if ! cmake --build "$dir" --target aztek_autogen >"$dir/autogen.log" 2>&1; then
    echo "$cxx: moc failed"; tail -20 "$dir/autogen.log"; fail=1; continue
  fi
  # Each app/src file's own command, compiling nothing out.
  python3 - "$dir/compile_commands.json" "$root/app/src/" >"$dir/commands.sh" <<'EOF'
import json, shlex, sys
for e in json.load(open(sys.argv[1])):
    if not e["file"].startswith(sys.argv[2]):
        continue
    args = shlex.split(e["command"]) if "command" in e else e["arguments"]
    out = []
    skip = False
    for a in args:
        if skip:
            skip = False
            continue
        if a in ("-o", "-MF", "-MT"):
            skip = True
            continue
        if a == "-MD":
            continue
        out.append(a)
    print("cd " + shlex.quote(e["directory"]) + " && " + shlex.join(out + ["-fsyntax-only"]))
EOF
  # Two files at a time: -fsyntax-only keeps memory low, and the check catches the same errors.
  check_cmd() {
    local out
    if ! out=$(bash -c "$1" 2>&1); then
      printf '%s\n' "$out" | grep -E "error" | head -8
      return 1
    fi
  }
  export -f check_cmd
  tr '\n' '\0' <"$dir/commands.sh" | xargs -0 -P2 -n1 bash -c 'check_cmd "$@"' _ || fail=1
  if ! cmake --build "$dir" --target color_picker_test >"$dir/test.log" 2>&1; then
    echo "$cxx: the colour picker test did not build"; tail -20 "$dir/test.log"; fail=1
  elif ! (cd "$dir" && ctest --output-on-failure -R '^color_picker$') >"$dir/test.log" 2>&1; then
    echo "$cxx: the colour picker test failed"; tail -20 "$dir/test.log"; fail=1
  fi
  rm -rf "$dir"
done
[ $fail = 0 ] && echo "app: no errors under clang or GCC, colour picker test passed"
exit $fail
