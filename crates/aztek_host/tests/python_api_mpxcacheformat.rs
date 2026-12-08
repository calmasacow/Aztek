//! maya.OpenMayaMPx.MPxCacheFormat: a cache stream's header, chunks, times, arrays and channel names.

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

#[test]
fn python_api_mpxcacheformat() {
    aztek_init();
    expect(
        r#"
import os
import tempfile
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx
fmt = ompx.MPxCacheFormat()
print(fmt.className(), fmt.kRead, fmt.kWrite, fmt.kReadWrite, fmt.handlesDescription(), repr(fmt.extension()))
print(fmt.isValid().statusCode(), fmt.open("x", 9).statusCode())
path = os.path.join(tempfile.mkdtemp(), "cache.bin")
print(fmt.open(path, fmt.kWrite).statusCode(), fmt.isValid().statusCode())
print(fmt.writeHeader("1.0", om.MTime(1.0), om.MTime(24.0)).statusCode())
fmt.beginWriteChunk()
fmt.writeChannelName("points")
fmt.writeTime(om.MTime(1.0))
fmt.writeTime(om.MTime(2.0))
fmt.writeTime(om.MTime(3.0))
print(fmt.writeDoubleArray(om.MDoubleArray([1.5, 2.5])).statusCode())
print(fmt.writeFloatArray(om.MFloatArray([0.5, 2.5])).statusCode())
print(fmt.writeIntArray(om.MIntArray([7, -9])).statusCode())
print(fmt.writeDoubleVectorArray(om.MVectorArray([om.MVector(1.0, 2.0, 3.0)])).statusCode())
print(fmt.writeFloatVectorArray(om.MFloatVectorArray([om.MFloatVector(4.0, 5.0, 6.0)])).statusCode())
print(fmt.writeInt32(42).statusCode())
fmt.endWriteChunk()
fmt.close()
print(fmt.isValid().statusCode())
read = ompx.MPxCacheFormat()
print(read.open(path, read.kRead).statusCode(), read.readHeader().statusCode(), read.beginReadChunk().statusCode())
name = om.MString()
print(read.readChannelName(name).statusCode(), name)
read.rewind(); read.readHeader()
print(read.findChannelName("points").statusCode(), read.findChannelName("absent").statusCode())
read.rewind(); read.readHeader()
found = om.MTime()
print(read.findTime(om.MTime(2.0), found).statusCode(), found.value())
found2 = om.MTime()
print(read.readNextTime(found2).statusCode(), found2.value())
found3 = om.MTime()
print(read.readNextTime(found3).statusCode(), found3.value())
read.rewind(); read.readHeader(); read.beginReadChunk()
t1 = om.MTime(); t2 = om.MTime(); t3 = om.MTime()
read.readNextTime(t1); read.readNextTime(t2); read.readNextTime(t3)
print(t1.value(), t2.value(), t3.value())
dbl = om.MDoubleArray()
print(read.readDoubleArray(dbl, 2).statusCode(), list(dbl), read.readArraySize())
flt = om.MFloatArray()
print(read.readFloatArray(flt, 2).statusCode(), list(flt))
ints = om.MIntArray()
print(read.readIntArray(ints, 2).statusCode(), list(ints))
vecs = om.MVectorArray()
print(read.readDoubleVectorArray(vecs, 1).statusCode(), vecs.length(), round(vecs[0].x, 1), round(vecs[0].z, 1))
fvecs = om.MFloatVectorArray()
print(read.readFloatVectorArray(fvecs, 1).statusCode(), fvecs.length(), round(fvecs[0].y, 1), round(fvecs[0].z, 1))
print(read.readInt32(), read.endReadChunk().statusCode())
read.close()
print(read.readDescription(om.MCacheFormatDescription(), "", "").statusCode(), read.writeDescription(om.MCacheFormatDescription(), "", "").statusCode())
"#,
        &[
            "MPxCacheFormat 0 1 2 False ''",
            "1 3",
            "0 0",
            "0",
            "0",
            "0",
            "0",
            "0",
            "0",
            "0",
            "1",
            "0 0 0",
            "0 points",
            "0 7",
            "0 2.0",
            "0 2.0",
            "0 3.0",
            "1.0 2.0 3.0",
            "0 [1.5, 2.5] 2",
            "0 [0.5, 2.5]",
            "0 [7, -9]",
            "0 1 1.0 3.0",
            "0 1 5.0 6.0",
            "42 0",
            "6 6",
        ],
    );
}
