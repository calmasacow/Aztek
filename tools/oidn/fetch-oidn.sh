#!/usr/bin/env bash
# Intel Open Image Denoise, the denoiser Harold's denoiser imager runs (crates/aztek_render/src/oidn.rs): the official
# release build, checked against its published SHA-256. Apache-2.0; its notices go with the program (THIRD_PARTY.md).
#   tools/oidn/fetch-oidn.sh <folder>
# Unpacks lib/ and doc/ into <folder> and prints <folder>. Nothing is downloaded when it is already there. Where Intel
# publishes no build (Linux on aarch64) it prints nothing and the program uses Harold's own denoiser.
set -euo pipefail

DEST=${1:?usage: fetch-oidn.sh <folder>}
. "$(dirname "$0")/../bundle/versions.sh"
VERSION=$OIDN_VERSION

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) KIND=x86_64.linux SUM=743c3e2aff8c220d5d70fe6cb970fb3d36f2702d2693c61d1d148e404cf37cd6 ;;
  Darwin-arm64) KIND=arm64.macos SUM=98e0aca8e7ab69e9f4f0191582a500fd8b0d9085d68662f18ab6469e934a6efd ;;
  Darwin-x86_64) KIND=x86_64.macos SUM=a4341639005a33ce0d944bd7c771ce34de1465be7eb3189b7c3b5b0064429832 ;;
  *) echo "No Open Image Denoise $VERSION build for $(uname -s) $(uname -m): Harold's own denoiser is used" >&2; exit 0 ;;
esac

if [ -f "$DEST/.aztek-oidn-$VERSION" ]; then
  echo "$DEST"
  exit 0
fi

NAME="oidn-$VERSION.$KIND"
URL="https://github.com/RenderKit/oidn/releases/download/v$VERSION/$NAME.tar.gz"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
echo "Downloading Open Image Denoise $VERSION: $URL" >&2
curl -fL --retry 5 --retry-delay 10 -o "$TMP/oidn.tar.gz" "$URL" >&2
# macOS has shasum rather than sha256sum.
if command -v sha256sum >/dev/null; then GOT=$(sha256sum "$TMP/oidn.tar.gz"); else GOT=$(shasum -a 256 "$TMP/oidn.tar.gz"); fi
[ "${GOT%% *}" = "$SUM" ] || { echo "Open Image Denoise download: checksum mismatch" >&2; exit 1; }
tar -xzf "$TMP/oidn.tar.gz" -C "$TMP" "$NAME/lib" "$NAME/doc"
rm -rf "$DEST"
mkdir -p "$DEST"
mv "$TMP/$NAME/lib" "$TMP/$NAME/doc" "$DEST/"
touch "$DEST/.aztek-oidn-$VERSION"
echo "$DEST"
