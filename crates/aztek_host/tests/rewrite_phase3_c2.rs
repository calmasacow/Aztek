//! Phase 3, Agent C2: the 1.0 render state and geometry descriptors written from the C++ reference.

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
fn rewrite_phase3_c2_render_state_descriptors() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

print(mr.MSamplerState.className(), mr.MSamplerState.kMinMagMipPoint, mr.MSamplerState.kAnisotropic, mr.MSamplerState.kTexWrap, mr.MSamplerState.kTexBorder)
s = mr.MSamplerState()
d = s.desc()
print(type(d).__name__, d.filter, d.comparisonFn, d.addressU, d.addressV, d.addressW, d.borderColor, d.mipLODBias, d.minLOD, d.maxLOD, d.maxAnisotropy, d.coordCount, d.elementIndex)
print(s.resourceHandle())

d.filter = mr.MSamplerState.kMinMagMipLinear
d.addressV = mr.MSamplerState.kTexClamp
d.borderColor = [1.0, 0.5, 0.25, 1.0]
d.maxAnisotropy = 8
copy = mr.MSamplerStateDesc(d)
print(copy.filter, copy.addressV, copy.borderColor, copy.maxAnisotropy)
d.maxAnisotropy = 4
print(copy.maxAnisotropy, copy.borderColor is d.borderColor)
copy.setDefaults()
print(copy.filter, copy.addressU, copy.maxLOD, copy.coordCount, copy.maxAnisotropy)

st = mr.MStencilOpDesc()
print(mr.MStencilOpDesc.className(), st.stencilPassOp, st.stencilFailOp, st.stencilDepthFailOp, st.stencilFunc)
st.stencilPassOp = 3
st.stencilFunc = 2
st2 = mr.MStencilOpDesc(st)
print(st2.stencilPassOp, st2.stencilFunc)
st2.setDefaults()
print(st2.stencilPassOp, st2.stencilFunc)

b = mr.MTargetBlendDesc()
print(mr.MTargetBlendDesc.className(), b.blendEnable, b.sourceBlend, b.destinationBlend, b.blendOperation, b.alphaSourceBlend, b.alphaDestinationBlend, b.alphaBlendOperation, b.targetWriteMask)
b.blendEnable = True
b.destinationBlend = 3
b.targetWriteMask = 0x7
b2 = mr.MTargetBlendDesc(b)
print(b2.blendEnable, b2.destinationBlend, b2.targetWriteMask)
b2.setDefaults()
print(b2.blendEnable, b2.destinationBlend, b2.targetWriteMask)
"#,
        &[
            "MSamplerState 0 85 1 4",
            "MSamplerStateDesc 0 8 1 1 1 [0.0, 0.0, 0.0, 0.0] 0.0 0 16 1 2 0",
            "None",
            "21 3 [1.0, 0.5, 0.25, 1.0] 8",
            "8 False",
            "0 1 16 2 1",
            "MStencilOpDesc 1 1 1 8",
            "3 2",
            "1 8",
            "MTargetBlendDesc False 2 1 1 2 1 1 15",
            "True 3 7",
            "False 1 15",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_vertex_buffer_descriptors() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

d = mr.MVertexBufferDescriptor("position", 1, 1, 3)
print(mr.MVertexBufferDescriptor.className(), d.name(), d.semantic(), d.semanticName(), d.dataType(), d.dimension(), d.offset(), d.dataTypeSize(), d.stride())
d.setName("normal")
d.setSemantic(2)
d.setSemanticName("customStream")
d.setDataType(2)
d.setDimension(4)
d.setOffset(2)
print(d.name(), d.semantic(), d.semanticName(), d.dataType(), d.dimension(), d.offset(), d.dataTypeSize(), d.stride())
copy = mr.MVertexBufferDescriptor(d)
d.setDimension(1)
print(copy.dimension(), copy.offset(), copy.stride())
named = mr.MVertexBufferDescriptor("colour", 4, "myColour", 1, 4)
print(named.name(), named.semantic(), named.semanticName(), named.dataType(), named.dimension(), named.dataTypeSize(), named.stride())
print(mr.MVertexBufferDescriptor("c", 4, 4, 1).dataTypeSize(), mr.MVertexBufferDescriptor("c", 4, 7, 1).dataTypeSize(), mr.MVertexBufferDescriptor("c", 4, 8, 1).dataTypeSize())

lst = mr.MVertexBufferDescriptorList()
print(mr.MVertexBufferDescriptorList.className(), lst.length())
print(lst.append(mr.MVertexBufferDescriptor("a", 1, 1, 3)), lst.append(mr.MVertexBufferDescriptor("b", 2, 1, 3)))
print(lst.length())
got = lst.getDescriptor(1)
print(got.name(), got.semantic())
out = mr.MVertexBufferDescriptor()
print(lst.getDescriptor(0, out), out.name(), out.semantic())
print(lst.getDescriptor(5), lst.getDescriptor(5, out))
print(lst.removeAt(0), lst.length(), lst.getDescriptor(0).name())
print(lst.removeAt(4), lst.length())
lst.clear()
print(lst.length(), lst.getDescriptor(0))
"#,
        &[
            "MVertexBufferDescriptor position 1  1 3 0 4 12",
            "normal 2 customStream 2 4 2 8 40",
            "4 2 40",
            "colour 4 myColour 1 4 4 16",
            "1 4 4",
            "MVertexBufferDescriptorList 0",
            "True True",
            "2",
            "b 2",
            "True a 1",
            "None False",
            "True 1 b",
            "False 1",
            "0 None",
        ],
    );
}
