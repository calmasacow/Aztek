#!/usr/bin/env bash
# Copies Open Image Denoise, as tools/oidn/fetch-oidn.sh unpacked it, into a bundle's library folder: the library the
# program loads, its core with the trained weights, the CPU, CUDA and HIP device modules, and TBB. The SYCL module
# (Intel GPUs, about 30 MB more with its runtime) is left out; on such a machine the library runs on the CPU.
#   packaging/linux/stage-oidn.sh <oidn folder> <lib folder>
# An empty <oidn folder> (no build for the machine) copies nothing.
set -euo pipefail
SRC=${1:-}
LIB=${2:?usage: stage-oidn.sh <oidn folder> <lib folder>}
[ -n "$SRC" ] || exit 0
mkdir -p "$LIB"
. "$(dirname "$0")/../../tools/bundle/versions.sh"
V=$OIDN_VERSION
# Each under the name its users ask for: the program opens libOpenImageDenoise.so.2, the core finds its device modules
# by their full version beside it, and the CPU module links libtbb.so.12.
for f in libOpenImageDenoise.so.2 "libOpenImageDenoise_core.so.$V" "libOpenImageDenoise_device_cpu.so.$V" \
         "libOpenImageDenoise_device_cuda.so.$V" "libOpenImageDenoise_device_hip.so.$V" libtbb.so.12 libtbbbind.so.3; do
  [ -e "$SRC/lib/$f" ] || { echo "Open Image Denoise: $SRC/lib/$f is missing" >&2; exit 1; }
  cp -pL "$SRC/lib/$f" "$LIB/$f"
  chmod 755 "$LIB/$f"
done
mkdir -p "$LIB/../share/doc/aztek/oidn"
cp -p "$SRC/doc/LICENSE.txt" "$SRC/doc/third-party-programs.txt" "$SRC/doc/third-party-programs-oneTBB.txt" \
  "$LIB/../share/doc/aztek/oidn/"
