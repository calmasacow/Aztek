//! The Python API 1.0 MUint64Array: a list of 64-bit unsigned values, with the reference's set/length/insert/remove
//! calls, its array arithmetic and its pointer fill.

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

#[test]
fn python_api_muint64array_members() {
    aztek_init();
    fresh();
    expect(
        r#"
a = om.MUint64Array()
print(a.className(), isinstance(a, om.MUint64Array), len(a), a.length(), a.sizeIncrement())
print(a.append(2**63), len(a), a[0])
print(a.append(2**64 - 1), len(a), a[1])
print(a.insert(7, 1), len(a), a[1], a[2])
print(a.remove(0), len(a), a[0])
print(a.set(5, 0), a[0])
b = om.MUint64Array([1, 2, 3])
print(len(b), b.length(), b[2])
c = om.MUint64Array(3, 9)
print(len(c), c[0], c[2])
d = om.MUint64Array()
print(d.copy(b), len(d), d[2])
d.assign(c)
print(len(d), d[0])
d.setLength(2)
print(len(d), d[1])
d.setLength(5)
print(len(d), d[4])
x = b + [4]
print(type(x).__name__, len(x), x[3])
y = [0] + b
print(type(y).__name__, len(y), y[0], y[1])
b += [8]
print(len(b), b[3])
p = om.MScriptUtil(); p.createFromList([0, 0, 0, 0], 4)
b.get(p.asIntPtr())
print(om.MScriptUtil.getIntArrayItem(p.asIntPtr(), 0), om.MScriptUtil.getIntArrayItem(p.asIntPtr(), 3))
print(b == om.MUint64Array([1, 2, 3, 8]), b != om.MUint64Array([1, 2, 3]))
print(b, len(b))
names = "assign set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement className".split()
print(len([n for n in names if hasattr(b, n)]), [n for n in names if not hasattr(b, n)])
print(hasattr(b, "__len__"), hasattr(b, "__setitem__"), hasattr(b, "__getitem__"), hasattr(b, "__delitem__"), hasattr(b, "__add__"), hasattr(b, "__radd__"), hasattr(b, "__iadd__"))
"#,
        &[
            "MUint64Array True 0 0 0",
            "None 1 9223372036854775808",
            "None 2 18446744073709551615",
            "None 3 7 18446744073709551615",
            "None 2 7",
            "None 5",
            "3 3 3",
            "3 9 9",
            "None 3 3",
            "3 9",
            "2 9",
            "5 0",
            "MUint64Array 4 4",
            "MUint64Array 4 0 1",
            "4 8",
            "1 8",
            "True True",
            "[1, 2, 3, 8] 4",
            "13 []",
            "True True True True True True True",
        ],
    );
}
