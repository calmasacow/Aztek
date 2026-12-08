//! Python 1.0 point light creation, parenting, and attachment.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn point_light() {
    let script = CString::new(
        r#"
from maya import cmds
from maya.OpenMaya import MFn, MFnDagNode, MFnPointLight, MDagPath, MObject, MStatus

fn = MFnPointLight()
assert fn.className() == "MFnPointLight"
assert fn.type() == MFn.kPointLight
status = MStatus(MStatus.kFailure)
light = fn.create(True, status)
assert status == MStatus.kSuccess
assert light.hasFn(MFn.kPointLight)
assert fn.object() == light
assert fn.parent(0).hasFn(MFn.kTransform)
assert MFnPointLight(MDagPath.getAPathTo(light)).object() == light

parent = MFnDagNode().create("transform", "testLightParent")
child = fn.create(parent)
assert child.hasFn(MFn.kPointLight)
assert fn.parent(0) == parent
fn.setShadowRadius(2.5)
assert fn.shadowRadius() == 2.5

with_transform = fn.create(parent, wantTransform=True)
assert with_transform.hasFn(MFn.kPointLight)
new_parent = fn.parent(0)
assert new_parent != parent
assert MFnDagNode(new_parent).parent(0) == parent

invalid = MFnPointLight()
assert invalid.create(MObject.kNullObj, ReturnStatus=status).isNull()
assert status == MStatus.kFailure
try:
    MFnPointLight(parent)
except RuntimeError:
    pass
else:
    raise AssertionError("accepted a transform as a point light")
assert len(cmds.ls(type="pointLight")) == 3
print("point light passed")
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
            .any(|entry| entry["text"] == "point light passed"),
        "{log}"
    );
}
