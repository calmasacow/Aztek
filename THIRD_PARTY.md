# Third-party material

Aztek is MIT-0. Six pieces of it come from elsewhere under the MIT licence, which asks for its notice to go with copies,
and one, the `ocio` crate, under BSD-3-Clause, which asks the same.

The programs and packages also carry Qt and PySide6/shiboken6, under the LGPL, and Python, under the PSF licence. They
are not part of the source: every build fetches them (`tools/qt/fetch-qt.sh`, `tools/python/fetch-pyside.sh`) and every
package installs them beside Aztek. Qt: https://www.qt.io/licensing. PySide6 and shiboken6:
https://doc.qt.io/qtforpython-6/licenses.html, LGPL-3.0-only or GPL-2.0-only or GPL-3.0-only. Python 3.13:
https://docs.python.org/3/license.html.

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

`crates/vendor/openusd/` is the `openusd` crate, version 0.8.0 as published on crates.io (https://github.com/mxpv/openusd),
with its examples and tests left out and its `zip` dependency moved from 8 to 9, which takes a few small changes in
`src/usdz/reader.rs` and `src/usd_utils/package.rs`. It is built into the program in place of the crates.io copy until
a release past 0.8.0 makes the same move.

Copyright (c) 2024 Maksym Pavlenko. Licence: MIT, full text in `crates/vendor/openusd/LICENSE`.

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
