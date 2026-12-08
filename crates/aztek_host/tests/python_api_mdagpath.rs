//! maya.OpenMaya.MDagPath: the paths below a node, templating, instance count and transform matching.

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

fn paths() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
doc = "getAllPathsBelow hasFn apiType isValid node transform length extendToShape extendToShapeDirectlyBelow numberOfShapesDirectlyBelow push pop childCount child inclusiveMatrix exclusiveMatrix inclusiveMatrixInverse exclusiveMatrixInverse set pathCount getPath fullPathName partialPathName isInstanced instanceNumber isVisible isTemplated getDrawOverrideInfo getAllPathsTo getAPathTo matchTransform className".split()
print(all(hasattr(om.MDagPath, n) for n in doc), [n for n in doc if not hasattr(om.MDagPath, n)])
root = cmds.group(em=True, n="root")
a = cmds.group(em=True, n="a")
b = cmds.group(em=True, n="b")
cmds.parent(a, root)
cmds.parent(b, a)
cmds.polyCube(n="box")
cmds.parent("box", b)

sel = om.MSelectionList(); sel.add("root")
root_path = om.MDagPath(); sel.getDagPath(0, root_path)
print(root_path.pathCount(), om.MDagPath.className())
copied = om.MDagPath()
print(copied.assign(root_path), copied.pathCount(), copied.fullPathName())
below = om.MDagPathArray()
print(root_path.getAllPathsBelow(below), below.length())
print([p.partialPathName() for p in below])
print(root_path.getAllPathsBelow().length())

sel.add("boxShape"); shape_path = om.MDagPath(); sel.getDagPath(1, shape_path)
print(shape_path.pathCount(), shape_path.isTemplated())
cmds.setAttr("boxShape.template", True)
print(shape_path.isTemplated(), root_path.isTemplated(), shape_path.getDisplayStatus())
print(round(shape_path.matchLocalMatrix(om.MMatrix()).getElement(0, 0), 4))
st = om.MScriptUtil(); st.createFromInt(1); sp = st.asIntPtr()
print(shape_path.isTemplated(sp), om.MScriptUtil.getInt(sp))
print(root_path.getDrawOverrideInfo())

# matchTransform: move the source onto the target through a relative object.
src = cmds.group(em=True, n="src")
tgt = cmds.group(em=True, n="tgt")
rel = cmds.group(em=True, n="rel")
cmds.setAttr(tgt + ".t", 5.0, 0.0, 0.0)
sel2 = om.MSelectionList(); sel2.add("src"); sel2.add("tgt"); sel2.add("rel")
spath = om.MDagPath(); sel2.getDagPath(0, spath)
tpath = om.MDagPath(); sel2.getDagPath(1, tpath)
rpath = om.MDagPath(); sel2.getDagPath(2, rpath)
tm = om.MTransformationMatrix()
print(om.MDagPath.matchTransform(spath, tpath, rpath, tm))
v = tm.getTranslation(om.MSpace.kTransform)
print(round(v.x, 4), round(v.y, 4), round(v.z, 4))
"#,
        &[
            "True []",
            "1 MDagPath",
            "None 1 |root",
            "None 4",
            "['a', 'b', 'box', 'boxShape']",
            "4",
            "1 False",
            "True False 2",
            "1.0",
            "True 0",
            "None",
            "None",
            "5.0 0.0 0.0",
        ],
    );
}

#[test]
fn python_api_mdagpath() {
    aztek_init();
    paths();
}
