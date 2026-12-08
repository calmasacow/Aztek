//! Python 1.0 environment and directory utility results.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn system_utilities() {
    let script = CString::new(
        r#"
import os
import tempfile
from pathlib import Path
from maya.OpenMaya import MCommonSystemUtils as system, MStatus, MString

assert system.className() == "MCommonSystemUtils"
key = "AZTEK_TEST_SYSTEM_UTILS_VALUE"
os.environ.pop(key, None)
try:
    assert system.getEnv(key) == ""
    assert system.putEnv(key, "known value") == MStatus.kSuccess
    result = MString("old")
    assert system.getEnv(key, result) == MStatus.kSuccess
    assert result == "known value"
    status = MStatus(MStatus.kFailure)
    assert system.getEnv(key, status) == "known value"
    assert status == MStatus.kSuccess
    assert system.getEnv("", result) == MStatus.kInvalidParameter
    assert result == ""
    assert system.getEnv("", status) == ""
    assert status == MStatus.kInvalidParameter
    assert system.putEnv("", "ignored") == MStatus.kInvalidParameter
finally:
    os.environ.pop(key, None)

with tempfile.TemporaryDirectory() as temporary:
    folder = Path(temporary) / "parent" / "child"
    assert system.makeDirectory(str(folder)) == MStatus.kSuccess
    assert folder.is_dir()
    assert system.makeDirectory(str(folder)) == MStatus.kSuccess
    file = folder / "file"
    file.touch()
    assert system.makeDirectory(str(file)) == MStatus.kFailure
    assert system.makeDirectory("") == MStatus.kInvalidParameter
print("system utilities passed")
"#,
    )
    .unwrap();
    aztek_python(script.as_ptr());
    let ptr = aztek_take_log();
    let log: Value = serde_json::from_slice(unsafe { CStr::from_ptr(ptr) }.to_bytes()).unwrap();
    aztek_free(ptr);
    let entries = log.as_array().unwrap();
    assert!(entries.iter().all(|entry| entry["kind"] != 2), "{log}");
    assert!(
        entries
            .iter()
            .any(|entry| entry["text"] == "system utilities passed"),
        "{log}"
    );
}
