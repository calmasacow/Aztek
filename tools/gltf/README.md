# glTF validator runner

Local test-runner tooling for the Khronos glTF Validator over exported glTF/GLB files and the checked-in fixture
corpus. Aztek's normal build and test tools do not use Node; this tool is only for validating glTF files by hand or
from a test-runner job.

## Setup

The runner uses the official `gltf-validator` npm package, pinned to `2.0.0-dev.3.10` in `package.json` and
`package-lock.json`. From the repository root, with Node.js 20 or newer (tested with Node 24):

```sh
npm ci --prefix tools/gltf
```

`node_modules` stays untracked (`tools/gltf/.gitignore`). If Node or the pinned package is missing, `validate.sh` and
`validate.mjs` exit with status 2 and print the setup command instead of failing with a stack trace.

## Running

```sh
# One file, several files, a directory or a quoted glob:
tools/gltf/validate.sh path/to/scene.glb
tools/gltf/validate.sh exports/ 'renders/**/*.gltf'

# The synthetic fixture corpus, checked against manifest expectations:
tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json

# One structured JSON report for a script or CI:
tools/gltf/validate.sh --json path/to/scene.glb
```

In file/directory/glob mode, each file passes when the validator reports zero errors; warnings, infos and hints are
printed for action. In `--manifest` mode, each fixture must match its `validator.outcome` (`pass` means zero errors,
`fail` means one or more errors) and every issue code listed in `validator.codes`. Directories are searched recursively
for `.glb` and `.gltf`; globs are expanded with Node's `fs.globSync`, so quote them in the shell. External buffers and
images referenced by a `.gltf` are read relative to that file, including percent-encoded paths. Data URIs and `.glb`
bufferView images are handled by the validator. Aztek's `.gltf` exports keep image URIs relative by copying out-of-tree
images beside the file (and `-separateBuffer` writes the buffer as a sibling `.bin`), so exported folders validate and
stay portable.

Exit status: 0 when every file passes its expectation, 1 when any validation or expectation fails, 2 for usage, setup
or missing-input errors.

## Files

- `package.json`, `package-lock.json`: pinned official `gltf-validator` package; `npm ci --prefix tools/gltf` restores it.
- `validate.sh`: shell entry point that checks Node and the installed package before calling `validate.mjs`.
- `validate.mjs`: runner with file/directory/glob and manifest modes, text and `--json` output.
- `BASELINE.md`: current Aztek glTF support and gaps, baseline validator results, and commands for companion work.

The fixture corpus and its provenance notes live in
[`crates/aztek_host/tests/fixtures/gltf`](../../crates/aztek_host/tests/fixtures/gltf/README.md); the Rust host test
`crates/aztek_host/tests/gltf_fixtures.rs` reads its `manifest.json` without needing Node.
