#!/usr/bin/env bash
# Packages a staged Linux app for the native architecture.
# Usage: packaging/arch/build-arch.sh <appdir> [output dir]
# Run as a regular user on Arch Linux with makepkg and fakeroot.
set -euo pipefail

AZTEK_SOURCE=$(cd "$(dirname "$0")/../.." && pwd)
AZTEK_BUNDLE=$(cd "${1:?usage: build-arch.sh <appdir> [output dir]}" && pwd)
[ -x "$AZTEK_BUNDLE/AppRun" ] || { echo "no AppRun in $AZTEK_BUNDLE" >&2; exit 1; }
AZTEK_VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$AZTEK_SOURCE/Cargo.toml")
AZTEK_VERSION=${AZTEK_VERSION//-/.}
export AZTEK_SOURCE AZTEK_BUNDLE AZTEK_VERSION

mkdir -p "${2:-$AZTEK_SOURCE/dist}"
OUT=$(cd "${2:-$AZTEK_SOURCE/dist}" && pwd)
WORK=$(mktemp -d "$OUT/.arch.XXXXXXXX")
trap 'rm -rf "$WORK"' EXIT
cp "$AZTEK_SOURCE/packaging/arch/PKGBUILD" "$WORK/"
(cd "$WORK" && PKGDEST="$WORK" PKGEXT=.pkg.tar.zst makepkg --nodeps)
mv "$WORK/"*.pkg.tar.zst "$OUT/"
