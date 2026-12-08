//! The Python API 1.0 64-bit integer array: its constructors, indexing and the array operations.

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

fn array_operations() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MInt64Array()
print(type(a).__name__, a.length())
a.append(1); a.append(1099511627776); a.append(-2)
print(a.length(), a[1], a[2])
b = om.MInt64Array([1, 2, 3, 4], 2)
print(b.length(), list(b))
c = om.MInt64Array(3, 7)
print(c.length(), list(c))
d = om.MInt64Array(a)
print(d.length(), list(d))
print(a.set(99, 1) is None, a[1])
print(a.setLength(5), a.length(), a[4])
a[4] = 5
print(a[4])
print(a.insert(8, 0), list(a)[:3])
print(a.remove(0), a.length(), a[0])
print(a.copy(b) is None, list(a))
print(a.sizeIncrement(), a.setSizeIncrement(32), a.sizeIncrement())
ptr = om.MScriptUtil(); ptr.createFromInt(0); p = ptr.asIntPtr()
print(a.get(p) is None, om.MScriptUtil.getIntArrayItem(p, 0), om.MScriptUtil.getIntArrayItem(p, 3))
print(a.clear() is None, a.length())
e = om.MInt64Array()
print(e.assign(b) is e, list(e), e.className(), om.MInt64Array.className())
"#,
        &[
            "MInt64Array 0",
            "3 1099511627776 -2",
            "2 [1, 2]",
            "3 [7, 7, 7]",
            "3 [1, 1099511627776, -2]",
            "True 99",
            "None 5 0",
            "5",
            "None [8, 1, 99]",
            "None 5 1",
            "True [1, 2]",
            "8 None 32",
            "True 1 0",
            "True 0",
            "True [1, 2] MInt64Array MInt64Array",
        ],
    );
}

fn sixty_four_bits() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MInt64Array()
a.append(9223372036854775807)
a.append(-9223372036854775808)
print(a[0], a[1])
a.set(4294967297, 0)
print(a[0])
big = om.MInt64Array([1 << 40, 2 << 40], 2)
print(big[0], big[1], big.length())
"#,
        &[
            "9223372036854775807 -9223372036854775808",
            "4294967297",
            "1099511627776 2199023255552 2",
        ],
    );
}

#[test]
fn int64_array_python1() {
    array_operations();
    sixty_four_bits();
}
