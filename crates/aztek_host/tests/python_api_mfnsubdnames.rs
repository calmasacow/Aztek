//! The Python API 1.0 MFnSubdNames: the five fields of a subdivision-surface component name, packed and unpacked,
//! the base and level-one face names and the four vertices and edges of a face above level zero.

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

fn fresh() {
    expect("import maya.OpenMaya as om", &[]);
}

fn fields_and_faces() {
    fresh();
    expect(
        r#"
n = om.MFnSubdNames()
print(n.className(), isinstance(n, om.MFnSubdNames))
base = om.MFnSubdNames.baseFaceIdFromIndex(7)
print(base, om.MFnSubdNames.base(base), om.MFnSubdNames.baseFaceIndex(base), om.MFnSubdNames.baseFaceIndexFromId(base))
print(om.MFnSubdNames.first(base), om.MFnSubdNames.level(base), om.MFnSubdNames.path(base), om.MFnSubdNames.corner(base))
one = om.MFnSubdNames.levelOneFaceIdFromIndex(0x01020304)
print(one, om.MFnSubdNames.levelOneFaceIndexFromId(one), om.MFnSubdNames.levelOneFaceId(one), om.MFnSubdNames.levelOneFaceAsLong(one))
print(om.MFnSubdNames.levelOneFaceIdFromLong(0x01020304) == one)
face = om.MFnSubdNames.toMUint64(None, 7, 3, 2, 1, 0)
print(face, om.MFnSubdNames.base(face), om.MFnSubdNames.first(face), om.MFnSubdNames.level(face), om.MFnSubdNames.path(face), om.MFnSubdNames.corner(face))
parent = om.MFnSubdNames.parentFaceId(face)
print(parent, om.MFnSubdNames.level(parent), om.MFnSubdNames.first(parent), om.MFnSubdNames.path(parent))
top = om.MFnSubdNames.parentFaceId(parent)
print(top, om.MFnSubdNames.level(top), om.MFnSubdNames.corner(top) == 0)
print(om.MFnSubdNames.baseFaceId(face) == base, om.MFnSubdNames.baseFaceIdFromLong(7) == base)
print(om.MFnSubdNames.fromMUint64(face))
"#,
        &[
            "MFnSubdNames True",
            "7696581394432 7 7 7",
            "0 0 0 0",
            "72623859706101760 16909060 72623859706101760 72623859706101760",
            "True",
            "7709600514052 7 3 2 1 0",
            "7709533405184 1 3 0",
            "7696581394432 0 True",
            "True True",
            "(7, 3, 2, 1, 0)",
        ],
    );
}

fn out_arguments_and_components() {
    fresh();
    expect(
        r#"
face = om.MFnSubdNames.toMUint64(None, 7, 3, 2, 1, 0)
b = [0]; f = [0]; l = [0]; p = [0]; c = [0]
print(om.MFnSubdNames.fromMUint64(face, b, f, l, p, c), b[0], f[0], l[0], p[0], c[0])
back = [0]
print(om.MFnSubdNames.toMUint64(back, 7, 3, 2, 1, 0), back[0] == face)
verts = [[0], [0], [0], [0]]
print(om.MFnSubdNames.nonBaseFaceVertices(face, verts[0], verts[1], verts[2], verts[3]))
print([om.MFnSubdNames.first(v[0]) for v in verts], [om.MFnSubdNames.level(v[0]) for v in verts], [om.MFnSubdNames.path(v[0]) for v in verts])
edges = [[0], [0], [0], [0]]
print(om.MFnSubdNames.nonBaseFaceEdges(face, edges[0], edges[1], edges[2], edges[3]))
print([om.MFnSubdNames.first(e[0]) for e in edges], [om.MFnSubdNames.corner(e[0]) for e in edges])
sel = [0]
print(om.MFnSubdNames.fromSelectionIndices(sel, 5, 9), sel[0])
a = [0]; z = [0]
print(om.MFnSubdNames.toSelectionIndices(sel[0], a, z), a[0], z[0])
zero = om.MFnSubdNames.toMUint64(None, 0, 0, 0, 0, 42)
print(zero, om.MFnSubdNames.corner(zero), om.MFnSubdNames.path(zero))
print(om.MFnSubdNames.fromSelectionIndices(None, 5, 9))
try:
    om.MFnSubdNames.nonBaseFaceVertices(zero, [0], [0], [0], [0])
    print("unexpected")
except RuntimeError:
    print("refused")
"#,
        &[
            "None 7 3 2 1 0",
            "None True",
            "None",
            "[0, 1, 2, 3] [2, 2, 2, 2] [1, 1, 1, 1]",
            "None",
            "[0, 1, 2, 3] [0, 0, 0, 0]",
            "None 21474836489",
            "None 5 9",
            "42 42 0",
            "21474836489",
            "refused",
        ],
    );
}

#[test]
fn python_api_mfnsubdnames_members() {
    aztek_init();
    fresh();
    fields_and_faces();
    fresh();
    out_arguments_and_components();
}
