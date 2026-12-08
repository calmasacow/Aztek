//! maya.OpenMayaMPx.MPxMotionPathNode: the path frame, its vectors, banking, the full path evaluation and the
//! orientation matrix, from a real NURBS curve.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn setup() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx
cmds.newScene()
cmds.curve(n='path', d=3, p=[(0,0,0),(0,0,10),(10,0,10),(10,0,0)])
sel = om.MSelectionList(); sel.add('path')
dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
shape = dp.node()
data = om.MDataBlock({"pathGeometry": shape}, {}, {}, None)
node = ompx.MPxMotionPathNode()
"#,
        &[],
    );
}

#[test]
fn python_api_mpxmotionpathnode() {
    aztek_init();
    setup();
    expect(
        r#"
print(ompx.MPxMotionPathNode.kUpScene, ompx.MPxMotionPathNode.kUpObject, ompx.MPxMotionPathNode.kUpObjectRotation, ompx.MPxMotionPathNode.kUpVector, ompx.MPxMotionPathNode.kUpNormal)
print(node.type() == ompx.MPxNode.kMotionPathNode, node.type())
p0 = node.position(data, 0.0)
p1 = node.position(data, 1.0)
pm = node.position(data, 0.5)
print([round(x, 3) for x in p0], [round(x, 3) for x in p1], [round(x, 3) for x in pm])
front = om.MVector(); side = om.MVector(); up = om.MVector()
print(node.getVectors(data, 0.5, front, side, up) is None)
print(round(front.length(), 6), round(side.length(), 6), round(up.length(), 6))
print(round(front * up, 6), round(front * side, 6), round(side * up, 6))
print([round(x, 3) for x in front], [round(x, 3) for x in up])
world = om.MVector(0, 1, 0)
q = node.banking(data, 0.5, world, 1.0, 0.0)
print(round(q.w, 6), round(q.x, 6), round(q.y, 6), round(q.z, 6))
print(round(node.parametricToFractional(0.25), 6), round(node.fractionalToParametric(0.75), 6))
print(round(node.wraparoundFractionalValue(-0.25), 6), round(node.wraparoundFractionalValue(1.25), 6), node.wraparoundFractionalValue(1.0))
pos = om.MPoint(); mat = om.MMatrix()
print(node.evaluatePath(data, 0.25, 1.0, False, 0.0, 0.0, True, False, False, 1, 2, 0.0, 0.0, 0.0, False, 1.0, 0.0, pos, mat) is None)
print([round(x, 3) for x in pos])
print([round(mat.getElement(i // 4, i % 4), 6) for i in range(16)])
r0 = [round(mat.getElement(0, c), 6) for c in range(3)]
print(r0, round(abs(sum(v * v for v in r0) - 1.0), 6))
m = node.matrix(om.MVector(0, 1, 0), om.MVector(1, 0, 0), om.MVector(0, 0, 1))
print([round(m.getElement(i // 4, i % 4), 6) for i in range(16)])
try:
    node.matrix(om.MVector(0, 1, 0), om.MVector(1, 0, 0), om.MVector(0, 1, 0), 1, 1)
    print("accepted")
except RuntimeError as e:
    print("refused", "axes" in str(e))
names = "uValue frontTwist upTwist sideTwist flowNode pathGeometry positionMarkerTime orientationMarkerTime follow normal inverseUp inverseFront frontAxis upAxis worldUpType worldUpVector worldUpMatrix bank bankScale bankThreshold fractionMode updateOrientationMarkers allCoordinates xCoordinate yCoordinate zCoordinate orientMatrix rotate rotateX rotateY rotateZ rotateOrder".split()
print(len([n for n in names if isinstance(getattr(ompx.MPxMotionPathNode, n), om.MObject) and not getattr(ompx.MPxMotionPathNode, n).isNull()]))
print(ompx.MPxMotionPathNode.rotate.hasFn(om.MFn.kCompoundAttribute), ompx.MPxMotionPathNode.pathGeometry.hasFn(om.MFn.kMessageAttribute))
"#,
        &[
            "0 1 2 3 4",
            "True 19",
            "[0.0, 0.0, 0.0, 1.0] [10.0, 0.0, 0.0, 1.0] [5.0, 0.0, 7.5, 1.0]",
            "True",
            "1.0 1.0 1.0",
            "0.0 0.0 0.0",
            "[1.0, 0.0, 0.0] [0.0, 1.0, 0.0]",
            "1.0 0.0 0.0 0.0",
            "0.25 0.75",
            "0.75 0.25 1.0",
            "True",
            "[1.061, 0.0, 4.838, 1.0]",
            "[-0.879364, 0.0, 0.47615, 0.0, 0.47615, 0.0, 0.879364, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "[-0.879364, 0.0, 0.47615] 0.0",
            "[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "refused True",
            "32",
            "True True",
        ],
    );
}
