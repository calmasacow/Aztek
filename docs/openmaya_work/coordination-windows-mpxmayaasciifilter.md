# Windows MPxMayaAsciiFilter failure, build 1566

Date: 2026-12-10
Build: https://github.com/srlegrand/Aztek/actions/runs/48614760978
Windows job: `windows`, `Test` step
Test: `crates/aztek_host/tests/python_api_mpxmayaasciifilter.rs`

## Failure

`python_api_mpxmayaasciifilter` failed on Windows while writing the scene:

```text
RuntimeError: D:/a/Aztek/Aztek/crates/aztek_host/C/.aztek_mpxasciifilter.ma.tmp:
The system cannot find the path specified. (os error 3)
```

The test uses `tempfile.gettempdir()`, which is `C:/Users/.../AppData/Local/Temp` on the Windows runner. The writer tried to create the temporary file under `crates/aztek_host/C/`, so the drive letter was lost and `C:` was treated as a relative path component.

## Cause

`maya.OpenMaya.MFileObject` is the 1.0 class from `crates/aztek_host/python/om1_core.py`, which has drive-aware path-list splitting. `maya.OpenMayaMPx.MPxMayaAsciiFilter` is still the 2.0 implementation in `crates/aztek_host/python/om_plugin.py`:

```python
MPxMayaAsciiFilter = _om2.MPxMayaAsciiFilter
```

Its `_copy_file` checks for the 2.0 `MFileObject`:

```python
if isinstance(file, MFileObject):
    return MFileObject(file)
copy = MFileObject()
copy.setRawFullName(file.rawFullName())
```

A 1.0 `MFileObject` is a different class, so it takes the `setRawFullName` path. The copy is the 2.0 `MFileObject` from `om_msg.py`, whose `expandedPath()` still does:

```python
self._path.split(":")[0]
```

For `C:/...`, that returns `C`, so the resolved full name becomes `C/...` relative to the current directory.

The Linux jobs do not see this because `/tmp` has no drive letter.

## Fix on main

`a3d9b9cc` (`fix: keep a 1.0 MFileObject's own resolved path in MPxMayaAsciiFilter, so Windows drives survive`) adds the 1.0 object's own `resolvedFullName()` to the copy. This is the right direction for the failure above.

Please confirm on a Windows run that:

- `python_api_mpxmayaasciifilter` passes with a `C:` temp path;
- the filter still works when handed a 2.0 `MFileObject`;
- the full `tools/ci/test-workspace.sh` Windows run reaches the end without the `C:` path regression.

The CI changes in this branch only affect batch reporting, cleanup and retry behavior. They do not modify `om_plugin.py`, `om1_core.py`, `om_msg.py` or `om1_mpx.py`.
