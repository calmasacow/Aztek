#!/usr/bin/env bash
# Runs the Khronos glTF Validator over glTF/GLB files, directories, globs or the fixture manifest.
# Node is only needed for this local test runner; the Aztek build does not use it.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
if ! command -v node >/dev/null 2>&1; then
  echo "gltf-validator: Node.js was not found on PATH." >&2
  echo "Install Node.js 20 or newer (this checkout was tested with Node 24), then run from the repository root:" >&2
  echo "  npm ci --prefix tools/gltf" >&2
  exit 2
fi
if [ ! -f "$here/node_modules/gltf-validator/package.json" ]; then
  echo "gltf-validator: the pinned package is not installed under tools/gltf/node_modules." >&2
  echo "Run from the repository root (Node.js 20 or newer):" >&2
  echo "  npm ci --prefix tools/gltf" >&2
  echo "Then run this script again. See tools/gltf/README.md." >&2
  exit 2
fi
exec node "$here/validate.mjs" "$@"
