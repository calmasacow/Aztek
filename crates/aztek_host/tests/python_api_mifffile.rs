//! maya.OpenMaya.MIffFile: opening an IFF file, walking its groups and chunks and reading the values inside.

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

fn read_file() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
import os, struct, tempfile
path = os.path.join(tempfile.gettempdir(), "aztek_iff_surface.iff")
def chunk(tag, body):
    return tag + len(body).to_bytes(4, "big") + body + (b"\0" if len(body) % 2 else b"")
body = (b"TEST"
    + chunk(b"VERS", (1).to_bytes(2, "big", signed=True))
    + chunk(b"DATA", b"\x00\x01\x02\x03")
    + chunk(b"FLOT", struct.pack(">f", 2.5))
    + chunk(b"INTS", (7).to_bytes(4, "big", signed=True)))
open(path, "wb").write(b"FORM" + len(body).to_bytes(4, "big") + body)

f = om.MIffFile(path)
print(f.isActive(), om.MIffFile.className(), type(f).__module__)
print(f.beginReadGroup())
f2 = om.MIffFile(path)
tag = [""]; kind = [""]
print(f2.beginReadGroup(tag, kind) is None, tag[0], kind[0])
"#,
        &[
            "True MIffFile aztek.OpenAztek",
            "('FORM', 'TEST')",
            "True FORM TEST",
        ],
    );
}

fn chunks_and_numbers() {
    expect(
        r#"
f = om.MIffFile()
print(f.isActive())
f.open(path)
print(f.isActive())
print(f.beginReadGroup())
print(f.getChunk("VERS"))
try:
    f.getChunk("NONE")
except RuntimeError as e:
    print(type(e).__name__, "Chunk" in str(e))
f.endReadGroup()
print(f.close() is None, f.isActive())
try:
    f.open("/no/such/file.iff")
except RuntimeError as e:
    print(type(e).__name__)

f = om.MIffFile(path)
f.beginReadGroup()
u = om.MScriptUtil(); u.createFromInt(0); p = u.asUintPtr()
print(f.beginGet("VERS", p) is None, om.MScriptUtil.getUint(p))
s = om.MScriptUtil(); s.createFromInt(0); sp = s.asShortPtr()
print(f.iffGetShort(sp) is None, om.MScriptUtil.getShort(sp))
f.endGet()
u.createFromInt(0); f.beginGet("DATA", p)
buf = bytearray(4)
print(f.get(buf, 4), bytes(buf))
f.endGet()
u.createFromInt(0); f.beginGet("FLOT", p)
d = om.MScriptUtil(); d.createFromDouble(0.0); dp = d.asDoublePtr()
print(f.iffGetFloat(dp) is None, round(om.MScriptUtil.getFloat(dp), 2))
f.endGet()
u.createFromInt(0); f.beginGet("INTS", p)
i = om.MScriptUtil(); i.createFromInt(0); ip = i.asIntPtr()
print(f.iffGetInt(ip) is None, om.MScriptUtil.getInt(ip))
f.endGet()
f.endReadGroup()
print(f.close() is None)

g = om.MIffFile(path)
print(g.beginReadGroup())
u.createFromInt(0)
print(g.getChunk("DATA", p), om.MScriptUtil.getUint(p))
print(g.getChunk(0x494e5453) == b"\x00\x00\x00\x07")
g.endReadGroup()
g.close()
os.remove(path)
"#,
        &[
            "False",
            "True",
            "('FORM', 'TEST')",
            "b'\\x00\\x01'",
            "RuntimeError True",
            "True False",
            "RuntimeError",
            "True 2",
            "True 1",
            "4 b'\\x00\\x01\\x02\\x03'",
            "True 2.5",
            "True 7",
            "True",
            "('FORM', 'TEST')",
            "b'\\x00\\x01\\x02\\x03' 4",
            "True",
        ],
    );
}

#[test]
fn iff_file() {
    read_file();
    chunks_and_numbers();
}
