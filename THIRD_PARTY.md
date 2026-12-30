# Third-party material

Aztek is MIT-0. Six pieces of it come from elsewhere under the MIT licence, which asks for its notice to go with copies,
and one, the `ocio` crate, under BSD-3-Clause, which asks the same.

The programs and packages also carry Qt and PySide6/shiboken6, under the LGPL, and Python, under the PSF licence. They
are not part of the source: every build fetches them (`tools/qt/fetch-qt.sh`, `tools/python/fetch-pyside.sh`) and every
package installs them beside Aztek. Qt: https://www.qt.io/licensing. PySide6 and shiboken6:
https://doc.qt.io/qtforpython-6/licenses.html, LGPL-3.0-only or GPL-2.0-only or GPL-3.0-only. Python 3.13:
https://docs.python.org/3/license.html.

The programs and packages also carry Intel Open Image Denoise 2.5.1 and the oneTBB it uses, under the Apache License
2.0, as Intel publishes them at https://github.com/RenderKit/oidn/releases, unmodified. They are not part of the source
either: every build fetches them (`tools/oidn/fetch-oidn.sh`). Their licence and third-party notices go with them, in
`share/doc/aztek/oidn` on Linux, `Contents/Resources/oidn` on macOS and `oidn\` beside `aztek.exe` on Windows.
Copyright 2018 Intel Corporation; oneTBB copyright 2005-2025 Intel Corporation.

## Binary scene type ids

`crates/aztek_scene/data/mb/typeids.dat`, the four-character ids of node types in `.mb` files, is from
maya-scenefile-parser (https://github.com/mottosso/maya-scenefile-parser, also https://github.com/agibli/sansapp),
unmodified. It is built into the program.

Copyright (c) 2016 Alon Gibli. Licence: MIT, full text in `crates/aztek_scene/data/mb/LICENSE`.

## mGear's solvers

`crates/aztek_host/tests/mgear_plugins/mgear_solvers/` is the source of mGear's `mgear_solvers` plug-in (the `src/` folder of
https://github.com/mgear-dev/mgear at commit 62d9708 of 06/11/2026, after mGear 5.4.5), unmodified. It is built
with Aztek's plug-in kit by the tests only; Aztek does not ship it.

Copyright (c) 2011-2018 Jeremie Passerin, Miquel Campos; 2018 onwards the mGear-Dev Organization. Licence: MIT, full
text in `crates/aztek_host/tests/mgear_plugins/mgear_solvers/LICENSE`.

## mGear's weight driver

`crates/aztek_host/tests/mgear_plugins/mGearWeightDriver/` is the source of mGear's `mGearWeightDriver` plug-in (the `source/` folder of
https://github.com/mgear-dev/mgear_weightDriver at commit 65a0133 of 06/04/2026, version 3.6.3), unmodified but for
its `CMakeLists.txt` and build environment folder, which are left out. It is built
with Aztek's plug-in kit by the tests only; Aztek does not ship it.

Copyright (c) 2021 Ingo Clemens, brave rabbit. Licence: MIT, full text in `crates/aztek_host/tests/mgear_plugins/mGearWeightDriver/LICENSE`.

## cvWrap

`crates/aztek_host/tests/mgear_plugins/cvwrap/` is the source of the `cvwrap` plug-in as mGear publishes it (the `src/` folder of
https://github.com/mgear-dev/cvwrap at commit 882469a of 19/05/2021, a fork of https://github.com/chadmv/cvwrap),
unmodified but for its `CMakeLists.txt`, which is left out, with the repository's `LICENSE` beside it. It is built
with Aztek's plug-in kit by the tests only; Aztek does not ship it.

Copyright (c) 2015 Chad Vernon. Licence: MIT, full text in `crates/aztek_host/tests/mgear_plugins/cvwrap/LICENSE`.

## openusd

USD stages are read and written through the `openusd` and `openusd-schemas` crates (https://github.com/mxpv/openusd), at
git revision 9ba06114fdb6a43e33f534cc0f8fa4aa1292ee2c, the one Moho pins, so both read the same stages. Built into the
program unmodified. Copyright (c) 2024 Maksym Pavlenko. Licence: MIT.

## Moho

The USD stages the viewport shows and Harold renders are read through Moho (https://github.com/doubleailes/Moho), a
scene index over openusd stages in the model of Hydra 2.0, at git revision 2559589ddbe0a049e0964a7e316073c6116cc73a.
It brings in `openusd-mtlx` from the same openusd revision. Built into the program unmodified. Copyright (c) 2026
Philippe Llerena. Licence: MIT.

## ocio

Harold converts textures in colour spaces other than sRGB, linear Rec.709 and raw (ACEScg, ACES2065-1, P3, Rec.2020,
camera logs) through the `ocio` crate, version 0.3 (https://github.com/doubleailes/ocio-rs), a Rust port of
OpenColorIO, with its built-in studio config. It is built into the program unmodified, from crates.io. Licence:
BSD-3-Clause, which asks for this notice to go with copies of the program:

```
Copyright Contributors to the OpenColorIO Project.
Copyright (c) 2026 Philippe Llerena.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

* Redistributions of source code must retain the above copyright
  notice, this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright
  notice, this list of conditions and the following disclaimer in the
  documentation and/or other materials provided with the distribution.
* Neither the name of the copyright holder nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## opensubdiv-rs

The tests compare Aztek's subdivision with OpenSubdiv's rules through the `opensubdiv-rs` crate, version 0.7
(https://github.com/doubleailes/OpenSubdiv-rs), a Rust port of OpenSubdiv, from crates.io (`crates/aztek_geo/tests/opensubdiv.rs`).
Aztek does not ship it. Copyright (c) 2026 Philippe Llerena. Licence: MIT, and for the parts translated from
OpenSubdiv the Tomorrow Open Source Technology License 1.0; both texts and its NOTICE are in the crate.

## The reference's command list

`parity/commands.tsv` and `parity/command_flags.tsv`, the parity ledger's first rows, list the reference's commands and
their flags by name only, taken from the command stubs of the `types-maya` package, version 0.6.1, on PyPI. Licence:
MIT, full text in `tools/reference_capture/types-maya-LICENSE`.

## Test files

`crates/aztek_scene/tests/data/mb/` holds two `.mb` files used only by the tests, each with its MIT licence beside it;
`crates/aztek_scene/tests/data/mb/README.md` says where they are from. They are not part of the program.
