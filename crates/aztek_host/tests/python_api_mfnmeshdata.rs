//! Python 1.0 mesh data attachment and inherited geometry state.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn mesh_data() {
    let script = CString::new(
        r#"
from maya.OpenMaya import MFn, MFnMeshData, MFnMatrixData, MObject

assert MFnMeshData.className() == "MFnMeshData"
fn = MFnMeshData()
assert fn.type() == MFn.kMeshData
assert fn.object().isNull()
data = fn.create()
assert isinstance(data, MObject)
assert data.apiType() == MFn.kMeshData
assert fn.object() == data

attached = MFnMeshData(data)
assert attached.object() == data
assert attached.type() == MFn.kMeshData
assert attached.matrixIsIdentity()
attached.addObjectGroup(12)
assert fn.hasObjectGroup(12)
assert not MFnMeshData(MFnMeshData().create()).hasObjectGroup(12)

try:
    attached.setObject(MFnMatrixData().create())
except RuntimeError:
    pass
else:
    raise AssertionError("accepted matrix data as mesh data")
assert attached.object() == data
print("mesh data passed")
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
            .any(|entry| entry["text"] == "mesh data passed"),
        "{log}"
    );
}
