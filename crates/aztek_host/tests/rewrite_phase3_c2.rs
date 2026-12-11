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

#[test]
fn rewrite_phase3_c2_render_target_and_context() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

t = mr.MRenderTargetDescription()
print(mr.MRenderTargetDescription.className(), t.name(), t.width(), t.height(), t.multiSampleCount(), t.rasterFormat(), t.arraySliceCount(), t.isCubeMap(), t.allowsUnorderedAccess())
t.setName("colour")
t.setWidth(640)
t.setHeight(480)
t.setMultiSampleCount(4)
t.setRasterFormat(12)
t.setArraySliceCount(2)
t.setIsCubeMap(False)
t.setAllowsUnorderedAccess(True)
print(t.name(), t.width(), t.height(), t.multiSampleCount(), t.rasterFormat(), t.arraySliceCount(), t.isCubeMap(), t.allowsUnorderedAccess())
u = mr.MRenderTargetDescription("depth", 640, 480, 4, 12, 6, True)
print(u.name(), u.width(), u.height(), u.multiSampleCount(), u.rasterFormat(), u.arraySliceCount(), u.isCubeMap())
v = mr.MRenderTargetDescription("array", 640, 480, 4, 12, 2, True)
print(v.arraySliceCount(), v.isCubeMap())
print(t.compatibleWithDescription(u), t.compatibleWithDescription(v))
w = mr.MRenderTargetDescription("small", 320, 480, 4, 12, 1, False)
print(t.compatibleWithDescription(w))

s = mr.MSelectionContext()
print(mr.MSelectionContext.className(), s.selectionLevel(), mr.MSelectionContext.kNone, mr.MSelectionContext.kObject, mr.MSelectionContext.kComponent, mr.MSelectionContext.kFace, mr.MSelectionContext.kEdge, mr.MSelectionContext.kVertex)
print(s.setSelectionLevel(mr.MSelectionContext.kVertex) is None, s.selectionLevel())
s.setSelectionLevel(99)
print(s.selectionLevel())

u = mr.MUserData()
print(mr.MUserData.className(), u.deleteAfterUse())
print(u.setDeleteAfterUse(True) is None, u.deleteAfterUse(), mr.MUserData(False).deleteAfterUse())

a = mr.MTextureArguments("C:/Users/runner/AppData/Local/Temp/scene.ma", 3, False, "layer1", 2)
print(a._file_path, a._mipmap_levels, a._use_exposure_control, a._layer_name, a._alpha_channel_idx)
print(a.setContextNodeFullName("|group|texture") is None, a._context_node_full_name)
node = object()
print(a.setFileTextureNode(node) is None, a._file_texture_node is node)
b = mr.MTextureArguments("C:/textures/wood.png")
print(b._file_path, b._mipmap_levels, b._use_exposure_control, b._layer_name, b._alpha_channel_idx)

mr.MSwatchRenderRegister.registerSwatchRender("mySwatch", lambda *a: None)
mr.MSwatchRenderRegister.registerSwatchRender("mySwatch", lambda *a: None)
mr.MSwatchRenderRegister.unregisterSwatchRender("mySwatch")
mr.MSwatchRenderRegister.unregisterSwatchRender("missing")
print("swatch ok")
try:
    mr.MSwatchRenderRegister.registerSwatchRender("bad", 3)
    print("bad accepted")
except RuntimeError:
    print("bad swatch")
"#,
        &[
            "MRenderTargetDescription  0 0 1 0 1 False False",
            "colour 640 480 4 12 2 False True",
            "depth 640 480 4 12 6 True",
            "2 False",
            "True True",
            "False",
            "MSelectionContext 0 0 1 2 3 4 5",
            "True 5",
            "99",
            "MUserData False",
            "True True False",
            "C:/Users/runner/AppData/Local/Temp/scene.ma 3 False layer1 2",
            "True |group|texture",
            "True True",
            "C:/textures/wood.png 0 True  -1",
            "swatch ok",
            "bad swatch",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_varying_parameters() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

print(mr.MVaryingParameter.kInvalidParameter, mr.MVaryingParameter.kStructure, mr.MVaryingParameter.kFloat, mr.MVaryingParameter.kDouble, mr.MVaryingParameter.kInt32, mr.MVaryingParameter.kUnsignedInt32)
print(mr.MVaryingParameter.kNoSemantic, mr.MVaryingParameter.kPosition, mr.MVaryingParameter.kNormal, mr.MVaryingParameter.kTexCoord, mr.MVaryingParameter.kTangent, mr.MVaryingParameter.kBinormal)
p = mr.MVaryingParameter("POSITION", mr.MVaryingParameter.kFloat, 1, 3, 3, mr.MVaryingParameter.kPosition, "", False, "POSITION0")
print(mr.MVaryingParameter.className(), p.name(), p.type(), p.semantic(), p.semanticName(), p.destinationSet(), p.dimension(), p.getElementSize(), p.getMaximumStride())
print(p.getSourceType(), repr(p.getSourceSetName()), p.getUpdateId())
print(p.setSource(mr.MVaryingParameter.kNormal, "NORMAL0") is None, p.getSourceType(), p.getSourceSetName(), p.getUpdateId())
print(p.getBuffer(None))
d = mr.MVaryingParameter("TEXCOORD", mr.MVaryingParameter.kDouble, 1, 4, 4, mr.MVaryingParameter.kTexCoord, "diffuse", True, "TEXCOORD0")
print(d.name(), d.type(), d.semantic(), d.destinationSet(), d.dimension(), d.getElementSize(), d.getMaximumStride())
copy = mr.MVaryingParameter(d)
d.setSource(mr.MVaryingParameter.kColor, "x")
print(copy.getSourceType(), copy.getSourceSetName(), copy.semanticName())
s = mr.MVaryingParameter("STRUCT", mr.MVaryingParameter.kStructure)
a = mr.MVaryingParameter("A", mr.MVaryingParameter.kFloat, 1, 3, 3)
b = mr.MVaryingParameter("B", mr.MVaryingParameter.kDouble, 1, 2, 2)
print(s.addElement(a) is None, s.addElement(b) is None, s.numElements(), s.getElementSize(), s.getMaximumStride())
e = s.getElement(1)
print(e.name(), e.type(), e.dimension())
before = s.getUpdateId()
print(s.removeElements() is None, s.numElements(), s.getUpdateId() > before)
try:
    a.addElement(b)
    print("structure accepted")
except RuntimeError:
    print("not a structure")

lst = mr.MVaryingParameterList()
print(lst.length(), lst.getElement(0).name())
lst.append(a)
lst.append(b)
print(lst.length(), lst.getElement(0).name(), lst.getElement(1).name())
lst.setLength(4)
print(lst.length(), lst.getElement(3).name(), lst.getElement(3).type())
lst.setLength(1)
print(lst.length())
c = mr.MVaryingParameter("C", mr.MVaryingParameter.kInt32)
lst.setElement(0, c)
print(lst.getElement(0).name(), lst.getElement(0).type())
lst.setElement(3, c)
print(lst.length(), lst.getElement(3).name())
other = mr.MVaryingParameterList(lst)
lst.setElement(0, a)
print(other.getElement(0).name(), lst.getElement(0).name())
"#,
        &[
            "-1 0 1 2 7 8",
            "0 1 2 3 7 8",
            "MVaryingParameter POSITION 1 1 POSITION0  3 4 12",
            "0 '' 0",
            "True 2 NORMAL0 1",
            "None",
            "TEXCOORD 2 3 diffuse 4 8 32",
            "0  TEXCOORD0",
            "True True 2 12 28",
            "B 2 2",
            "True 0 True",
            "not a structure",
            "0 ",
            "2 A B",
            "4  1",
            "1",
            "C 7",
            "4 C",
            "C A",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_uniform_parameters() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

print(mr.MUniformParameter.className(), mr.MUniformParameter.kTypeFloat, mr.MUniformParameter.kTypeEnvTexture, mr.MUniformParameter.kTypeEnum)
print(mr.MUniformParameter.kSemanticUnknown, mr.MUniformParameter.kSemanticColor, mr.MUniformParameter.kSemanticWorldViewProjectionMatrix, mr.MUniformParameter.kSemanticTime, mr.MUniformParameter.kSemanticHWSHighlighting)
data = object()
u = mr.MUniformParameter("time", mr.MUniformParameter.kTypeFloat, mr.MUniformParameter.kSemanticTime, 2, 3, data)
print(u.name(), u.type(), u.semantic(), u.numRows(), u.numColumns(), u.numElements(), u.userData() is data)
print(u.isATexture(), u.keyable(), u.UIHidden(), u.getAsFloatArray(None), u.getAsFloat(None), repr(u.getAsString(None)), u.getAsBool(None), u.getAsInt(None))
print(u.hasChanged(None), u.hasChanged(None))
u.setAsFloatArray([1, 2, 3, 4], 3)
print(u.getAsFloatArray(None), u.getAsFloat(None), u.hasChanged(None), u.hasChanged(None))
u.setAsFloat(9.5)
print(u.getAsFloat(None))
u.setAsString("shader")
u.setAsBool(True)
u.setAsInt(12)
print(u.getAsString(None), u.getAsBool(None), u.getAsInt(None))
u.setKeyable(True)
u.setUIHidden(True)
u.setEnumFieldNames("a=b:c=d")
u.setRangeMin(0.0); u.setRangeMax(2.0); u.setSoftRangeMin(0.1); u.setSoftRangeMax(1.9)
u.setUINiceName("Time")
print(u.keyable(), u.UIHidden())
copy = mr.MUniformParameter(u)
u.setAsFloat(1.0)
print(copy.getAsFloat(None), u.getAsFloat(None), copy.keyable(), copy.UIHidden())
copy.setDirty()
print(copy.hasChanged(None), copy.hasChanged(None))
t = mr.MUniformParameter("tex", mr.MUniformParameter.kType2DTexture, mr.MUniformParameter.kSemanticColorTexture)
print(t.isATexture(), t.numElements())
print(type(u.getPlug()).__name__, type(u.getSource()).__name__)

lst = mr.MUniformParameterList()
print(lst.length(), lst.getElement(0).name())
lst.append(u)
lst.append(t)
print(lst.length(), lst.getElement(0).name(), lst.getElement(1).name())
lst.setLength(4)
print(lst.length(), lst.getElement(3).type())
lst.setElement(0, t)
print(lst.getElement(0).name(), lst.getElement(0).type())
other = mr.MUniformParameterList(lst)
lst.setElement(0, u)
print(other.getElement(0).name(), lst.getElement(0).name())

bufs = mr.MVertexBufferArray()
a = object(); b = object()
print(mr.MVertexBufferArray.className(), bufs.count(), bufs.getBuffer("a"), bufs.getName(0))
print(bufs.addBuffer("a", a) is None, bufs.addBuffer("b", b) is None)
print(bufs.count(), bufs.getBuffer("a") is a, bufs.getBuffer(1) is b, bufs.getName(0), bufs.getName(1), bufs.getBuffer("missing"), bufs.getName(9))
print(bufs.clear() is None, bufs.count())
"#,
        &[
            "MUniformParameter 3 8 10",
            "0 9 25 34 59",
            "time 3 34 2 3 6 True",
            "False False False [0.0, 0.0, 0.0, 0.0, 0.0, 0.0] 0.0 '' False 0",
            "True False",
            "[1.0, 2.0, 3.0] 1.0 True False",
            "9.5",
            "shader True 12",
            "True True",
            "9.5 1.0 True True",
            "True False",
            "True 1",
            "MPlug MPlug",
            "0 ",
            "2 time tex",
            "4 0",
            "tex 5",
            "tex time",
            "MVertexBufferArray 0 None ",
            "True True",
            "2 True True a b None ",
            "True 0",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_render_view() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaRender as mr

print(mr.MRenderView.className(), mr.MRenderView.doesRenderEditorExist())
print(mr.MRenderView.getRenderRegion())
print(mr.MRenderView.startRender(64, 32, False, True), mr.MRenderView.getRenderRegion())
left = [0]; right = [0]; bottom = [0]; top = [0]
print(mr.MRenderView.getRenderRegion(left, right, bottom, top), left[0], right[0], bottom[0], top[0])
print(mr.MRenderView.startRegionRender(100, 50, 10, 90, 5, 45, True, False), mr.MRenderView.getRenderRegion())
print(mr.MRenderView.updatePixels(10, 90, 5, 45, [0.0] * 4, False), mr.MRenderView._updates, mr.MRenderView._active)
print(mr.MRenderView.refresh(10, 90, 5, 45))
print(mr.MRenderView.endRender(), mr.MRenderView._active)
p = om.MDagPath()
print(mr.MRenderView.setCurrentCamera(p) is None, mr.MRenderView._camera is p)
"#,
        &[
            "MRenderView True",
            "(0, 0, 0, 0)",
            "None (0, 64, 0, 32)",
            "None 0 64 0 32",
            "None (10, 90, 5, 45)",
            "None 1 True",
            "None",
            "None False",
            "True True",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_render_target_and_selection_info() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaRender as mr

t = mr.MRenderTargetLegacy(100, 50)
print(t.width(), t.height(), t.makeTargetCurrent(), mr.MRenderTargetLegacy._current is t)
img = om.MImage()
print(t.writeColorBuffer(img, 0, 0, False))
try:
    t.writeColorBuffer(None)
    print("no image accepted")
except RuntimeError:
    print("no image")
info = mr.MRenderingInfo(640, 480)
print(info.originX(), info.originY(), info.width(), info.height(), info.renderingAPI(), info.renderingVersion())
print(type(info.cameraPath()).__name__, type(info.renderTarget()).__name__, info.renderTarget().width(), info.renderTarget().height())
print(info.viewMatrix() == om.MMatrix(), info.projectionMatrix() == om.MMatrix())
s = mr.MSelectionInfo()
print(mr.MSelectionInfo.className(), s.singleSelection(), s.selectClosest(), s.selectable(1), s.selectableComponent(True, 1), s.isRay(), s.selectForHilite(1), s.selectOnHilitedOnly(), s.pointSnapping(), s.snapToActive())
x = [9]; y = [9]; w = [9]; h = [9]
print(s.selectRect(x, y, w, h), x[0], y[0], w[0], h[0])
cx = [9]; cy = [9]
print(s.cursorPoint(cx, cy), cx[0], cy[0])
print(s.getAlignmentMatrix() == om.MMatrix())
p = om.MPoint(); v = om.MVector()
print(s.getLocalRay(p, v), p.x, p.y, p.z, v.x, v.y, v.z)
mgr = mr.MRenderTargetManager()
d = mr.MRenderTargetDescription("t", 320, 240, 1, 0, 1, False)
a = mgr.acquireRenderTarget(d)
b = mgr.acquireRenderTargetFromScreen("screen")
print(type(a).__name__, a.width(), a.height(), type(b).__name__, b.width(), b.height())
print(mgr.formatSupportsSRGBWrite(0), mgr.formatSupportsSRGBWrite(1))
print(mgr.releaseRenderTarget(a), mgr.releaseRenderTarget(None))
"#,
        &[
            "100 50 None True",
            "None",
            "no image",
            "0 0 640 480 0 1.0",
            "MDagPath MRenderTargetLegacy 640 480",
            "True True",
            "MSelectionInfo False False True True False False False False False",
            "None 0 0 0 0",
            "None 0 0",
            "True",
            "None 0.0 0.0 0.0 0.0 0.0 -1.0",
            "MRenderTargetLegacy 320 240 MRenderTargetLegacy 0 0",
            "False True",
            "None None",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_viewport_and_swatch_base() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

print(mr.MViewportRenderer.kOpenGL, mr.MViewportRenderer.kDirect3D, mr.MViewportRenderer.kSoftware)
print(mr.MViewportRenderer.kNoOverride, mr.MViewportRenderer.kOverrideAllDrawing, mr.MViewportRenderer.kOverrideThenStandard, mr.MViewportRenderer.kOverrideThenUI)
v = mr.MViewportRenderer("myViewport")
print(v.name(), v.UIname(), v.renderingOverride(), v.nativelySupports(mr.MViewportRenderer.kOpenGL, 4.0), v.override(1), v.overrideThenStandardExclusion())
print(v.setUIName("My Viewport") is None, v.UIname())
print(v.setRenderingOverride(mr.MViewportRenderer.kOverrideThenStandard) is None, v.renderingOverride())
print(v.registerRenderer() is None, mr._viewport_renderers["myViewport"] is v)
print(v.deregisterRenderer() is None, "myViewport" in mr._viewport_renderers)
for call in (lambda: v.initialize(), lambda: v.uninitialize(), lambda: v.render(None)):
    try:
        call()
        print("accepted")
    except RuntimeError:
        print("not implemented")
op = mr.MUserRenderOperation("op")
print(op.cameraOverride(), op.hasUIDrawables(), op.requiresLightData(), op.addUIDrawables(None, None))
try:
    op.execute(None)
    print("accepted")
except RuntimeError:
    print("not implemented")
sw = mr.MSwatchRenderBase(None, None, 64)
print(sw.swatchNode(), sw.node(), sw.resolution(), sw.doIteration(), sw.renderParallel(), sw.renderQuality())
print(sw.setRenderQuality(3) is None, sw.renderQuality())
print(sw.image() is sw.image(), sw.image().getSize())
print(sw.cancelParallelRendering() is None, mr.MSwatchRenderBase.cancelCurrentSwatchRender() is None, mr.MSwatchRenderBase.enableSwatchRender(False) is None)
print(sw.finishParallelRender() is None)
"#,
        &[
            "0 1 2",
            "0 1 2 3",
            "myViewport myViewport 0 False False 0",
            "True My Viewport",
            "True 2",
            "True True",
            "True False",
            "not implemented",
            "not implemented",
            "not implemented",
            "None False False None",
            "not implemented",
            "None None 64 False False 0",
            "True 3",
            "True (64, 64)",
            "True True True",
            "True",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_state_and_scene_render() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

print(mr.MStateManager.className(), mr.MStateManager.kCompareNever, mr.MStateManager.kCompareAlways, mr.MStateManager.kNoShader, mr.MStateManager.kDomainShader)
sm = mr.MStateManager()
print(sm.getMaxSamplerCount(), sm.getBlendState(), sm.getRasterizerState(), sm.getDepthStencilState(), sm.getSamplerState(1, 0))
print(sm.acquireBlendState(mr.MTargetBlendDesc()), sm.acquireRasterizerState(None), sm.acquireDepthStencilState(None))
d = mr.MSamplerStateDesc()
d.filter = mr.MSamplerState.kMinMagMipLinear
st = sm.acquireSamplerState(d)
print(type(st).__name__, st.desc().filter)
print(sm.setSamplerState(mr.MStateManager.kPixelShader, 2, st) is None, sm.getSamplerState(mr.MStateManager.kPixelShader, 2) is st)
print(sm.setBlendState(None) is None, sm.getBlendState())
print(sm.releaseSamplerState(st) is None, sm.releaseSamplerState(None))
scene = mr.MSceneRender("scene", "fragment")
print(scene.fragmentName(), scene.renderFilterOverride() == mr.MSceneRender.kRenderAllItems, scene.getObjectTypeExclusions(), scene.objectTypeExclusions(), scene.displayModeOverride(), scene.lightModeOverride(), scene.shadowEnableOverride(), scene.postEffectsOverride(), scene.cullingOverride(), scene.hasUIDrawables())
c = scene.clearOperation()
print(c.mask(), c.clearColor(), c.clearColor2(), c.clearGradient(), c.clearDepth(), c.clearStencil())
c.setMask(1); c.setClearColor([1, 2, 3, 4]); c.setClearDepth(0.5); c.setClearStencil(2); c.setClearGradient(True); c.setClearColor2([4, 3, 2, 1])
print(c.mask(), c.clearColor(), c.clearColor2(), c.clearGradient(), c.clearDepth(), c.clearStencil())
print(scene.preRender(), scene.postRender(), scene.preSceneRender(None), scene.postSceneRender(None), scene.getParameters())
print(mr.MSceneRender.kExcludeNone, mr.MSceneRender.kExcludeMeshes, mr.MSceneRender.kExcludeHoldOuts, mr.MSceneRender.kExcludeAll)
cont = mr.MSubSceneContainer()
class Item:
    def __init__(self, n):
        self._n = n
    def name(self):
        return self._n
a = Item("a"); b = Item("b")
print(mr.MSubSceneContainer.className(), cont.count(), cont.find("a"))
print(cont.add(a), cont.add(b), cont.add(Item("a")), cont.count(), cont.find("a").name())
print(cont.remove("a"), cont.count(), cont.remove("x"))
it = cont.getIterator()
print(it.isDone(), it.item().name(), it.next(), it.isDone())
print(cont.clear() is None, cont.count())
"#,
        &[
            "MStateManager 1 8 0 5",
            "16 None None None None",
            "None None None",
            "MSamplerState 21",
            "True True",
            "True None",
            "True None",
            "fragment True 0 0 0 0 None 0 0 False",
            "3 [0.0, 0.0, 0.0, 1.0] [0.0, 0.0, 0.0, 1.0] False 1.0 0",
            "1 [1.0, 2.0, 3.0, 4.0] [4.0, 3.0, 2.0, 1.0] True 0.5 2",
            "None None None None None",
            "0 4 2147483648 -1",
            "MSubSceneContainer 0 None",
            "True True True 2 a",
            "True 1 False",
            "False b None True",
            "True 0",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_textures() {
    aztek_init();
    expect(
        r#"
import os
import maya.OpenMaya as om
import maya.OpenMayaRender as mr

t = mr.MTexture("wood", 2, 2, 7, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16])
print(mr.MTexture.className(), t.name(), t.resourceHandle(), t.bytesPerPixel(), len(t.rawData()))
print(t.hasAlpha(), t.hasZeroAlpha(), t.hasTransparentAlpha())
print(t.setHasAlpha(True) is None, t.setHasZeroAlpha(True) is None, t.setHasTransparentAlpha(True) is None)
print(t.hasAlpha(), t.hasZeroAlpha(), t.hasTransparentAlpha())
rp = [0]; sp = [0]
print(len(t.rawData(rp, sp)), rp[0], sp[0])
class Desc:
    pass
d = Desc()
print(t.textureDescription(d), d.name, d.width, d.height, d.depth, d.format, d.bytesPerPixel)
t.update([0] * 16, False)
print(len(t.rawData()))
mgr = mr.MTextureManager()
print(mr.MTextureManager.className())
print(mgr.addImagePath("/tmp/one") is None, mgr.addImagePath("/tmp/two") is None)
paths = []
print(mgr.imagePaths(paths), paths)
a = mgr.acquireTexture("C:/textures/wood.png")
print(type(a).__name__, a.name())
args = mr.MTextureArguments("C:/textures/stone.png", 2)
b = mgr.acquireTexture(args)
print(type(b).__name__, b.name())
c = mgr.acquireTexture("generated", 8, 4)
print(type(c).__name__, c.name())
print(mgr.findTexture("generated") is c, mgr.findTexture("missing"))
print(mgr.acquireTiledTexture("tiles", [], [], None, 4, 4, [], []) .name())
print(mgr.acquireDepthTexture("depth", om.MImage()).name())
print(mgr.releaseTexture(c) is None, mgr.findTexture("generated"))
import tempfile
path = tempfile.gettempdir().replace("\\", "/") + "/c2_texture_test.png"
print(mgr.saveTexture(t, path) is None, os.path.exists(path))
os.remove(path)
"#,
        &[
            "MTexture wood None 4 16",
            "False False False",
            "True True True",
            "True True True",
            "16 8 16",
            "None wood 2 2 1 7 4",
            "16",
            "MTextureManager",
            "True True",
            "None ['/tmp/one', '/tmp/two']",
            "MTexture C:/textures/wood.png",
            "MTexture C:/textures/stone.png",
            "MTexture generated",
            "True None",
            "tiles",
            "depth",
            "True None",
            "True True",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_shaders() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaRender as mr

print(mr.MShaderInstance.className(), mr.MShaderInstance.kInvalid, mr.MShaderInstance.kFloat3, mr.MShaderInstance.kSampler, mr.MShaderInstance.kDisplacementPosShader)
s = mr.MShaderInstance("mine")
names = []
s.parameterList(names)
print(len(names))
print(s.parameterType("width"), s.isArrayParameter("width"), s.getArraySize("width"), repr(s.semantic("width")), s.isVaryingParameter("width"))
s.setParameter("flag", True)
s.setParameter("count", 4)
s.setParameter("width", 1.5)
s.setParameter("vector", om.MVector(1, 2, 3))
s.setParameter("colour", [1.0, 0.5, 0.25, 1.0])
s.setParameter("matrix", om.MMatrix())
s.setParameter("sampler", mr.MSamplerState())
names = []
s.parameterList(names)
print(names)
print(s.parameterType("flag"), s.parameterType("count"), s.parameterType("width"), s.parameterType("vector"), s.parameterType("colour"), s.parameterType("matrix"), s.parameterType("sampler"))
s.setArrayParameter("weights", [1.0, 2.0, 3.0, 4.0], 3)
print(s.isArrayParameter("weights"), s.getArraySize("weights"), s.parameterType("weights"))
s.setSemantic("width", "kSemanticFloat")
s.setAsVarying("vector", True)
print(s.parameterSemantic("width"), s.semantic("width"), s.isVaryingParameter("vector"))
print(repr(s.resourceName("width")), repr(s.uiWidget("width")), repr(s.uiName("width")), s.parameterDefaultValue("width"))
print(s.annotationAsInt("width", "min", None), s.annotationAsFloat("width", "min", None), repr(s.annotationAsString("width", "min", None)))
print(s.renameParameter("count", "total") is None, s.parameterType("total"), s.parameterType("count"))
clone = s.clone()
clone.setParameter("width", 9.0)
print(s.parameterDefaultValue("width"), clone.parameterDefaultValue("width"))
cm = s.createShaderInstanceWithColorManagementFragment("sRGB")
print(cm.parameterType("inputColorSpace"))
buffers = [1, 2]
print(s.requiredVertexBuffers(buffers), buffers)
print(s.isTransparent(), s.setIsTransparent(True) is None, s.isTransparent())
print(s.bind(None), s.getPassCount(None), s.activatePass(None, 0), s.unbind(None), s.updateParameters(None))
print(s.preDrawCallback(), s.postDrawCallback())
try:
    s.writeEffectSourceToFile("x")
    print("written")
except RuntimeError:
    print("not implemented")

mgr = mr.MShaderManager()
print(mr.MShaderManager.className(), mr.MShaderManager.k3dSolidShader, mr.MShaderManager.k3dStandardSurfaceShader)
print(mgr.addShaderPath("/shaders") is None, mgr.addShaderIncludePath("/includes") is None)
sp = []; ip = []
mgr.shaderPaths(sp); mgr.shaderIncludePaths(ip)
print(sp, ip)
stock = mgr.getStockShader(mr.MShaderManager.k3dStandardSurfaceShader)
print(type(stock).__name__, stock.parameterType("missing"))
eff = mgr.getEffectsFileShader("file.fx", "tech")
techs = []
eff.techniqueNames(techs)
print(eff is not None, techs)
frag = mgr.getFragmentShader("frag", "out", True)
print(frag is not None)
node = om.MObject()
fromnode = mgr.getShaderFromNode(node, om.MDagPath())
print(fromnode is not None)
print(mgr.isSupportedShaderSemantic("kSemanticWorld"), mgr.isSupportedShaderSemantic("nonsense"))
print(repr(mgr.getLastError()), repr(mgr.getLastErrorSource()))
print(mgr.clearEffectCache(), mgr.removeEffectFromCache("file.fx", "tech"), mgr.releaseShader(stock))
"#,
        &[
            "MShaderInstance 0 5 13 15",
            "0",
            "0 False 0 '' False",
            "['flag', 'count', 'width', 'vector', 'colour', 'matrix', 'sampler']",
            "1 2 3 5 6 7 13",
            "True 3 3",
            "kSemanticFloat kSemanticFloat True",
            "'' '' '' 1.5",
            "0 0.0 ''",
            "True 2 0",
            "1.5 9.0",
            "0",
            "None []",
            "False True True",
            "None 1 None None None",
            "None None",
            "not implemented",
            "MShaderManager 0 25",
            "True True",
            "['/shaders'] ['/includes']",
            "MShaderInstance 0",
            "True ['tech']",
            "True",
            "True",
            "True False",
            "'' ''",
            "None None None",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_render_util_and_utilities() {
    aztek_init();
    expect(
        r#"
import os, tempfile
import maya.OpenMayaRender as mr

print(mr.MRenderUtil.kNotRendering, mr.MRenderUtil.kBatchRender, mr.MRenderUtil.kInteractiveRender, mr.MRenderUtil.kIprRender, mr.MRenderUtil.kHardwareRender)
print(mr.MRenderUtil.kAll, mr.MRenderUtil.kColorOnly, mr.MRenderUtil.kShadowOnly, mr.MRenderUtil.kAmbientOnly, mr.MRenderUtil.kDiffuseOnly, mr.MRenderUtil.kSpecularOnly)
print(mr.MRenderUtil.mayaRenderState(), mr.MRenderUtil.renderPass(), mr.MRenderUtil.generatingIprFile(), mr.MRenderUtil.inCurrentRenderLayer(None))
print(mr.MRenderUtil.relativeFileName(os.path.join(os.getcwd(), "crates", "x.ma")))
print(mr.MRenderUtil.noiseTableSize(), mr.MRenderUtil.noiseTableCubeSide(), round(mr.MRenderUtil.valueInNoiseTable(0), 6), round(mr.MRenderUtil.valueInNoiseTable(256), 6))
print(round(mr.MRenderUtil.noise1(0.5), 6), round(mr.MRenderUtil.noise2(0.5, 0.5), 6), round(mr.MRenderUtil.noise3(0.5, 0.5, 0.5), 6), round(mr.MRenderUtil.noise4(0.5, 0.5, 0.5, 0.5, 4), 6))
print(mr.MRenderUtil.noise1(0.5) == mr.MRenderUtil.noise1(0.5), 0.0 <= mr.MRenderUtil.noise1(0.25) <= 1.0)
path = tempfile.gettempdir().replace("\\", "/") + "/c2_tex.ma"
open(path, "w").write("x")
print(mr.MRenderUtil.exactFileTextureName(path) == path)
out = []
print(mr.MRenderUtil.exactFileTextureName(path, False, "", out) == path, out == [path])
os.remove(path)
print(mr.MRenderUtil.mainBeautyPassName(), mr.MRenderUtil.mainBeautyPassCustomTokenString())
try:
    mr.MRenderUtil.raytrace(None, None, None, None, 0, None, None)
    print("raytraced")
except RuntimeError:
    print("no raytrace")
print(mr.MRenderUtil.renderObjectItem(None, None), mr.MRenderUtil.getCommonRenderSettings(None), mr.MRenderUtil.sendRenderProgressInfo("x", 10))
print(mr.MRenderUtilities.kPerspectiveCamera, mr.MRenderUtilities.kOrthogonalCameraWithMargin, mr.MRenderUtilities.kOrthogonalCameraCloseUp, mr.MRenderUtilities.kDefaultLights, mr.MRenderUtilities.kSwatchLight, mr.MRenderUtilities.kAmbientLight)
r = [0]; g = [0]; b = [0]; a = [0]
print(mr.MRenderUtilities.swatchBackgroundColor(r, g, b, a), r[0], g[0], b[0], a[0])
print(mr.MRenderUtilities.acquireSwatchDrawContext(), mr.MRenderUtilities.acquireUVTextureDrawContext(), mr.MRenderUtilities.releaseDrawContext(None))
try:
    mr.MRenderUtilities.blitTargetToImage(None, None)
    print("blitted")
except RuntimeError:
    print("no blit")
"#,
        &[
            "0 1 2 3 4",
            "0 1 2 3 4 5",
            "0 0 False True",
            "crates/x.ma",
            "256 16 0.678286 0.678286",
            "0.817897 0.671984 0.553704 0.575156",
            "True True",
            "True",
            "True True",
            "beauty %mainBeautyPass",
            "no raytrace",
            "None None None",
            "0 1 2 0 1 2",
            "None 0.2 0.2 0.2 1.0",
            "None None None",
            "no blit",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_renderer() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

r = mr.MRenderer.theRenderer()
print(r is mr.MRenderer.theRenderer(), r.drawAPI(), r.drawAPIIsOpenGL(), r.drawAPIVersion())
w = [0]; h = [0]
r.GPUmaximumOutputTargetSize(w, h)
print(w[0], h[0])
print(r.GPUDeviceHandle(), r.GPUmaximumVertexBufferSize(), r.GPUmaximumPrimitiveCount(), r.GPUtotalMemorySize(), r.GPUUsedMemorySize(0))
print(type(r.getShaderManager()).__name__, type(r.getTextureManager()).__name__, type(r.getRenderTargetManager()).__name__, r.getFragmentManager())
class Override:
    def name(self):
        return "ov"
o = Override()
print(r.registerOverride(o) is None, r.findRenderOverride("ov") is o, r.renderOverrideCount())
print(r.setRenderOverrideName("ov") is None, r.activeRenderOverride(), r.renderOverrideName())
print(r.deregisterOverride(o) is None, r.renderOverrideCount(), r.activeRenderOverride())
print(r.copyTargetToScreen(None), r.render("x", None, 0))
w = [0]; h = [0]
r.setOutputTargetOverrideSize(1024, 768)
r.getOutputTargetOverrideSize(w, h)
print(w[0], h[0])
r.unsetOutputTargetOverrideSize()
w = [0]; h = [0]
r.outputTargetSize(w, h)
print(w[0], h[0])
print(r.setLightRequiresShadows(None, True))
print(r.addNotification(None, "n", "post", None) is None, r.notificationCount("post"), r.removeNotification("n", "post") is None, r.notificationCount("post"))
print(r.presentOnScreen(), r.setPresentOnScreen(False) is None, r.presentOnScreen(), r.useGradient())
print(r.clearColor().r, r.clearColor2().g)
print(r.holdGPUMemory(10, None), r.releaseGPUMemory(10))
print(r.getStandardViewportOperations([]))
print(r.disableChangeManagementUntilNextRefresh(), r.setGeometryDrawDirty(None), r.needEvaluateAllLights(), r.setLightsAndShadowsDirty())
"#,
        &[
            "True 0 False 1",
            "16384 16384",
            "None 1048576 1048576 0 0",
            "MShaderManager MTextureManager MRenderTargetManager None",
            "True True 1",
            "True ov ov",
            "True 0 ",
            "False False",
            "1024 768",
            "0 0",
            "True",
            "True 1 True 0",
            "True True False False",
            "0.0 0.0",
            "None None",
            "None",
            "None None None None",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_ui_draw_manager() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaRender as mr

d = mr.MUIDrawManager()
print(d.kDefaultFontSize, d.kSmallFontSize, d.kLeft, d.kCenter, d.kRight, d.kWeightBold, d.kStretchUnstretched, d.kLineUnderline, d.kDotted, d.kShaded, d.kTriStrip, d.kAutomatic)
print(d.depthPriority(), d.setDepthPriority(5) is None, d.depthPriority())
print(d.beginDrawable() is None, d.beginDrawInXray() is None, d.endDrawInXray() is None, d.endDrawable() is None)
d.setColor(om.MColor(1, 1, 1)); d.setColorIndex(2); d.setPointSize(3); d.setLineWidth(2)
d.setLineStyle(d.kDashed); d.setLineStyle(2, 0xF0F0); d.setPaintStyle(d.kShaded)
p = om.MPoint(); q = om.MPoint(1, 0, 0); v = om.MVector(0, 1, 0)
d.line(p, q); d.line2d(p, q); d.lineList([p, q], False); d.lineStrip([p, q], True)
d.point(p); d.point2d(p); d.points([p, q], False)
d.rect(p, v, v, 1, 2); d.rect2d(p, v, 3, 4, True)
d.sphere(p, 1); d.sphere(p, 1, 8, 6, True)
d.circle(p, v, 1); d.circle2d(p, 2); d.circle(p, v, 1, 8, True); d.circle2d(p, 2, 8, True)
d.arc(p, v, v, v, 1); d.arc2d(p, v, v, 2); d.arc(p, v, v, v, 1, 8, True); d.arc2d(p, v, v, 2, 8, True)
d.mesh(d.kTriangles, [p, q, p]); d.mesh2d(d.kLines, [p, q])
d.cone(p, v, 1, 2); d.cone(p, v, 1, 2, 8, True); d.cylinder(p, v, 1, 2, 8)
d.capsule(p, v, 1, 2, 8, 4); d.box(p, v, v, 1, 2, 3, True)
print(len(d._calls))
print([c[0] for c in d._calls])
d.setFontIncline(d.kInclineItalic); d.setFontWeight(d.kWeightBold); d.setFontStretch(d.kStretchExpanded)
d.setFontLine(d.kLineUnderline); d.setFontSize(d.kSmallFontSize); d.setFontName("Arial")
d.text(p, "hello"); d.text2d(p, "bye", d.kCenter)
d.setTexture(None); d.setTextureSampler(mr.MSamplerState.kMinMagMipPoint, mr.MSamplerState.kTexWrap); d.setTextureMask(0xF); d.icon(p, "pick", 1.5)
print(d._font, d._texture_sampler, d._texture_mask, d._calls[-1][1:])
names = []
print(d.getFontList(names), names, d.getIconNames(names), names)
"#,
        &[
            "12 9 0 1 2 75 100 2 4 2 5 2",
            "0 True 5",
            "True True True True",
            "26",
            "['line', 'line', 'lineList', 'lineStrip', 'point', 'point', 'points', 'rect', 'rect2d', 'sphere', 'sphere', 'circle', 'circle2d', 'circle', 'circle2d', 'arc', 'arc2d', 'arc', 'arc2d', 'mesh', 'mesh2d', 'cone', 'cone', 'cylinder', 'capsule', 'box']",
            "{'incline': 1, 'weight': 75, 'stretch': 125, 'line': 2, 'size': 9, 'name': 'Arial'} (0, 1) 15 (aztek.OpenAztek.MPoint(0, 0, 0, 0), 'pick', 1.5)",
            "0 [] 0 []",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_vertex_buffer() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr

d = mr.MVertexBufferDescriptor("position", 1, 1, 3)
b = mr.MVertexBuffer(d)
print(mr.MVertexBuffer.className(), b.descriptor().name(), b.resourceHandle(), b.hasCustomResourceHandle(), b.vertexCount(), b.getVertexBuffer())
print(len(b.acquire(24)))
b.commit([1] * 24)
print(b.vertexCount(), len(b.getVertexBuffer()))
b.update([9] * 12, 1, 1, False)
print(b.vertexCount(), len(b.getVertexBuffer()), b.getVertexBuffer()[12])
print(b.map() is b.getVertexBuffer(), b.unmap(), b.lockResourceHandle(), b.unlockResourceHandle())
b.unload()
print(b.vertexCount(), b.getVertexBuffer())
handle = object()
print(b.resourceHandle(handle, 128), b.hasCustomResourceHandle(), b.resourceHandle() is handle)
copy = mr.MVertexBuffer(b)
print(copy.descriptor().name(), copy.getVertexBuffer())
"#,
        &[
            "MVertexBuffer position None False 0 None",
            "24",
            "2 24",
            "2 24 9",
            "True None None None",
            "0 None",
            "None True True",
            "position None",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_field_function_sets() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaFX as fx

cmds.newScene()
def obj(name):
    sel = om.MSelectionList(); sel.add(name); node = om.MObject(); sel.getDependNode(0, node); return node

cmds.gravity(n="grav")
g = fx.MFnGravityField(obj("grav"))
print(fx.MFnGravityField.className(), g.type())
d = g.direction()
print(d.x, d.y, d.z)
g.setDirection(om.MVector(1, 0, 0))
d = g.direction()
print(d.x, d.y, d.z)
f = fx.MFnField(obj("grav"))
print(f.magnitude(), f.attenuation(), f.maxDistance(), f.useMaxDistance(), f.perVertex(), f.isFalloffCurveConstantOne(), f.falloffCurve(0.5))
f.setMagnitude(12.0); f.setAttenuation(0.5); f.setMaxDistance(8.0); f.setUseMaxDistance(True)
print(f.magnitude(), f.attenuation(), f.maxDistance(), f.useMaxDistance())
try:
    f.getForceAtPoint([], [], [], [], 0.04)
    print("forced")
except RuntimeError:
    print("no force")

cmds.uniform(n="uni")
u = fx.MFnUniformField(obj("uni"))
u.setDirection(om.MVector(0, 1, 0))
d = u.direction()
print(d.x, d.y, d.z)

cmds.vortex(n="vor")
v = fx.MFnVortexField(obj("vor"))
v.setAxis(om.MVector(0, 0, 1))
a = v.axis()
print(a.x, a.y, a.z)

cmds.drag(n="drg")
r = fx.MFnDragField(obj("drg"))
print(r.useDirection())
r.setUseDirection(True)
print(r.useDirection())
r.setDirection(om.MVector(1, 1, 0))
d = r.direction()
print(d.x, d.y, d.z)

cmds.newton(n="new")
n = fx.MFnNewtonField(obj("new"))
print(n.minDistance())
n.setMinDistance(2.5)
print(n.minDistance())

cmds.turbulence(n="tur")
t = fx.MFnTurbulenceField(obj("tur"))
print(t.frequency(), t.phase())
t.setFrequency(3.0); t.setPhase(2.5)
print(t.frequency(), t.phase())

cmds.air(n="air")
a = fx.MFnAirField(obj("air"))
print(a.speed(), a.inheritVelocity())
a.setSpeed(7.0); a.setInheritVelocity(0.25)
print(a.speed(), a.inheritVelocity())
for call in (a.inheritRotation, a.componentOnly, a.spread, a.enableSpread):
    try:
        call()
        print("read")
    except RuntimeError:
        print("not implemented")

cmds.volumeAxis(n="vol")
vol = fx.MFnVolumeAxisField(obj("vol"))
print(vol.speedAlongAxis(), vol.speedAroundAxis(), vol.speedAwayFromAxis())
vol.setSpeedAlongAxis(1.5); vol.setSpeedAroundAxis(2.5); vol.setSpeedAwayFromAxis(3.5)
print(vol.speedAlongAxis(), vol.speedAroundAxis(), vol.speedAwayFromAxis())
vol.setDirection(om.MVector(0, 0, 1))
d = vol.direction()
print(d.x, d.y, d.z)

cmds.radial(n="rad")
rad = fx.MFnRadialField(obj("rad"))
try:
    rad.radialType()
    print("radial type")
except RuntimeError:
    print("not implemented")
"#,
        &[
            "MFnGravityField 256",
            "0.0 -1.0 0.0",
            "1.0 0.0 0.0",
            "9.8 0.0 20.0 False False True 1.0",
            "12.0 0.5 8.0 True",
            "no force",
            "0.0 1.0 0.0",
            "0.0 0.0 1.0",
            "False",
            "True",
            "1.0 1.0 0.0",
            "0.2",
            "2.5",
            "1.0 0.0",
            "3.0 2.5",
            "5.0 0.0",
            "7.0 0.25",
            "not implemented",
            "not implemented",
            "not implemented",
            "not implemented",
            "0.0 0.0 1.0",
            "1.5 2.5 3.5",
            "0.0 0.0 1.0",
            "not implemented",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_swept_and_render_line_data() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaFX as fx

line = fx.MDynSweptLine()
v = line.vertex(0)
print(fx.MDynSweptLine.className(), v.x, v.y, v.z, line.length(), line.tangent().x)
line._set(om.MPoint(0, 0, 0), om.MPoint(3, 4, 0), om.MPoint(0, 0, 0), om.MPoint(0, 0, 0))
print(line.vertex(1).x, line.vertex(1).y, line.length(), line.tangent().x, line.tangent().y)
n = line.normal(3, 0, 4)
print(round(n.x, 6), round(n.y, 6), round(n.z, 6))

tri = fx.MDynSweptTriangle()
print(fx.MDynSweptTriangle.className(), tri.area(), tri.normal().length())
tri._set([om.MPoint(0, 0, 0), om.MPoint(1, 0, 0), om.MPoint(0, 1, 0)])
print(tri.area(), tri.normal().x, tri.normal().y, tri.normal().z, tri.vertex(1).x, tri.normalToPoint(0, 0, 0).z)
tri._uv = [om.MVector(0, 0, 0), om.MVector(1, 0, 0), om.MVector(0, 1, 0)]
u = tri.uvPoint(1)
print(u.x, u.y, u.z)

print(fx.MDynamicsUtil.inRunup(), fx.MDynamicsUtil.runupIfRequired(), fx.MDynamicsUtil.inRunup())
print(fx.MDynamicsUtil.addNodeTypeToRunup("nCloth"), fx.MDynamicsUtil.addNodeTypeToRunup("nCloth"), fx.MDynamicsUtil.removeNodeTypeFromRunup("nCloth"), fx.MDynamicsUtil.removeNodeTypeFromRunup("nCloth"))
print(fx.MDynamicsUtil.hasValidDynamics2dTexture(None, None))

data = fx.MFnDynSweptGeometryData()
print(fx.MFnDynSweptGeometryData.className(), data.type(), data.lineCount(), data.triangleCount())
data._lines = [line]
data._triangles = [tri]
print(data.lineCount(), data.triangleCount())
l = data.sweptLine(0)
print(l.length(), l.vertex(1).x)
t = data.sweptTriangle(0)
print(t.area())
print(type(data.create()).__name__)

nid = fx.MFnNIdData()
print(fx.MFnNIdData.className(), nid.type(), type(nid.create()).__name__, nid.getObjectPtr())
nobj = fx.MFnNObjectData()
print(fx.MFnNObjectData.className(), nobj.type(), type(nobj.create()).__name__)
marker = object()
print(nobj.setObjectPtr(marker), nobj.getObjectPtr() is marker, nobj.getClothObjectPtr(), nobj.getRigidObjectPtr(), nobj.getParticleObjectPtr())
out = [True]
print(nobj.getCollide(out), out[0], nobj.getCached(out), out[0], nobj.isCached())
print(nobj.setCached(True), nobj.isCached())
nobj.getCached(out)
print(out[0])

rl = fx.MRenderLine()
rl._set(line=[om.MVector(1, 2, 3), om.MVector(4, 5, 6)], twist=[om.MVector(0, 0, 1)],
        width=[0.5, 1.0], flatness=[0.1], parameter=[0.0, 1.0], color=[om.MVector(1, 1, 1)],
        incandescence=[om.MVector(0.5, 0.5, 0.5)], transparency=[om.MVector(0, 0, 0)])
print(fx.MRenderLine.className(), len(rl.getLine()), rl.getLine()[1].x, len(rl.getTwist()), list(rl.getWidth()), list(rl.getFlatness()), list(rl.getParameter()), len(rl.getColor()), len(rl.getIncandescence()), len(rl.getTransparency()))
arr = fx.MRenderLineArray()
print(fx.MRenderLineArray.className(), arr.length(), arr.renderLine(0).getWidth())
arr._add(rl)
print(arr.length(), len(arr.renderLine(0).getWidth()))
print(arr.deleteArray(), arr.length())
"#,
        &[
            "MDynSweptLine 0.0 0.0 0.0 0.0 0.0",
            "3.0 4.0 5.0 0.6 0.8",
            "0.411597 -0.308697 0.857493",
            "MDynSweptTriangle 0.0 0.0",
            "0.5 0.0 0.0 1.0 1.0 1.0",
            "1.0 0.0 0.0",
            "False True True",
            "True False True False",
            "False",
            "MFnDynSweptGeometryData 742 0 0",
            "1 1",
            "5.0 3.0",
            "0.5",
            "MObject",
            "MFnNIdData 1033 MObject None",
            "MFnNObjectData 1013 MObject",
            "None True None None None",
            "None False None False False",
            "None True",
            "True",
            "MRenderLine 2 4.0 1 [0.5, 1.0] [0.1] [0.0, 1.0] 1 1 1",
            "MRenderLineArray 0 []",
            "1 2",
            "None 0",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_instancer_pfx_fluid_particles() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaFX as fx

inst = fx.MFnInstancer()
print(fx.MFnInstancer.className(), inst.particleCount())
paths = []; matrix = om.MMatrix()
print(inst.instancesForParticle(0, paths, matrix), len(paths), matrix == om.MMatrix())
p = []; m = []; starts = []; indices = []
print(inst.allInstances(p, m, starts, indices), len(p), len(m), len(starts), len(indices))

pfx = fx.MFnPfxGeometry()
print(fx.MFnPfxGeometry.className(), pfx.type())
mn = [0.0, 0.0, 0.0]; mx = [0.0, 0.0, 0.0]
print(pfx.getBoundingBox(mn, mx), mn, mx)
try:
    pfx.getLineData(fx.MRenderLineArray(), fx.MRenderLineArray(), fx.MRenderLineArray(), True, True, True, True, True, True, True, True, True)
    print("lines")
except RuntimeError:
    print("no lines")

print(fx.MHairSystem.className(), fx.MHairSystem.registeringCallableScript())
print(fx.MHairSystem.registerCollisionSolverCollide(lambda *a: None), fx.MHairSystem.registerCollisionSolverPreFrame(lambda *a: None), fx.MHairSystem.unregisterCollisionSolverCollide(), fx.MHairSystem.unregisterCollisionSolverPreFrame())
objs = [1]; ids = [1]
print(fx.MHairSystem.getCollisionObject(None, 0, None), len(objs))
print(fx.MHairSystem.getCollisionObject(None, None, None, objs, ids), len(objs), len(ids))
print(fx.MHairSystem.setRegisteringCallableScript(), fx.MHairSystem.registeringCallableScript())

print(fx.MFnFluid.kZero, fx.MFnFluid.kDynamicGrid, fx.MFnFluid.kCenterGradient, fx.MFnFluid.kStaticFalloffGrid, fx.MFnFluid.kUseShadingColor, fx.MFnFluid.kGrid)
fluid = fx.MFnFluid()
print(fx.MFnFluid.className(), type(fluid.create3D(2, 2, 2, 2.0, 2.0, 2.0)).__name__)
x = [0]; y = [0]; z = [0]
fluid.getResolution(x, y, z)
dx = [0.0]; dy = [0.0]; dz = [0.0]
fluid.getDimensions(dx, dy, dz)
print(x[0], y[0], z[0], dx[0], dy[0], dz[0], fluid.gridSize(), len(fluid.density()), len(fluid.falloff()), len(fluid.pressure()), len(fluid.temperature()), len(fluid.fuel()))
velx = []; vely = []; velz = []
fluid.getVelocity(velx, vely, velz)
print(len(velx), len(vely), len(velz))
fluid.setSize(3, 2, 1, 3.0, 2.0, 1.0, False)
fluid.getResolution(x, y, z)
print(x[0], y[0], z[0], fluid.gridSize())
fluid.setDensityMode(fx.MFnFluid.kDynamicGrid, fx.MFnFluid.kConstant)
mode = [0]; grad = [0]
fluid.getDensityMode(mode, grad)
print(mode[0], grad[0])
print(fluid.index(1, 0), fluid.index(1, 1, 0), fluid.index(1, 1, 0, 3, 2, 1))
ai = [0]; bi = [0]; ci = [0]
print(fluid.index(1, ai, bi, ci), ai[0], bi[0], ci[0])
print(fluid.index(1, 3, 2, 1, ai, bi, ci), ai[0], bi[0], ci[0])
gc = [0, 0, 0]
print(fluid.toGridIndex(om.MPoint(0, 0, 0), gc), gc)
center = om.MPoint()
print(fluid.voxelCenterPosition(0, 0, 0, center), center.x, center.y, center.z)
print(fluid.isAutoResize(), fluid.isResizeToEmitter(), fluid.updateGrid())
try:
    fluid.getForceAtPoint([], [], [], [], 0.04)
    print("forced")
except RuntimeError:
    print("no force")

ps = fx.MFnParticleSystem()
print(fx.MFnParticleSystem.className(), type(ps.create()).__name__, ps.isValid())
ps.emit(om.MPoint(0, 0, 0))
ps.emit([om.MPoint(1, 0, 0), om.MPoint(0, 1, 0)], [om.MVector(0, 0, 1), om.MVector(0, 0, 2)])
print(ps.count(), ps.particleName(), ps.renderType())
positions = []; velocities = []; radii = []
ps.position(positions); ps.velocity(velocities); ps.radius(radii)
print(len(positions), positions[1].x, len(velocities), velocities[2].z, len(radii), radii[2])
ages = []; ids = []
ps.age(ages); ps.particleIds(ids)
print(len(ages), ids)
print(ps.hasLifespan(), ps.hasRgb(), ps.hasOpacity(), ps.hasEmission())
ps.setPerParticleAttribute("custom", [1.0, 2.0, 3.0])
out = []
print(ps.getPerParticleAttribute("custom", out), list(out), ps.isPerParticleDoubleAttribute("custom"))
ps.setCount(1)
print(ps.count())
print(fx.MFnParticleSystem.kCloud, fx.MFnParticleSystem.kTube, fx.MFnParticleSystem.kStreak)

print(fx.MPxEmitterNode.kDirectional, fx.MPxEmitterNode.kOmni, fx.MPxEmitterNode.kSurface, fx.MPxEmitterNode.kCurve, fx.MPxEmitterNode.kVolume)
em = fx.MPxEmitterNode()
print(fx.MPxEmitterNode.className(), em.getEmitterType({}), em.getRate({"rate": 3.0}), em.getMinDistance({}), em.getMaxDistance({}))
r = em.randgen()
print(0.0 <= r <= 1.0)
box = om.MBoundingBox()
print(em.volumePrimitiveBoundingBox(box), em.volumePrimitivePointInside(om.MPoint(0, 0, 0), om.MMatrix()), round(em.volumePrimitiveDistanceFromAxis(om.MPoint(1, 0, 0), om.MMatrix()), 6))
print(em.hasValidEmission2dTexture(None), em.getRandomState(0, {}))
print(em.setRandomState(0, {}), em.getRandomState(0, {}), em.resetRandomState(0, {}), em.getRandomState(0, {}))

field = fx.MPxFieldNode()
print(fx.MPxFieldNode.className(), field.falloffCurve(0.5), field.isFalloffCurveConstantOne(), field.compute(None, None))
w = [9]; h = [9]; xb = [9]; yb = [9]
print(field.iconSizeAndOrigin(w, h, xb, yb), w[0], h[0], xb[0], yb[0])
try:
    field.getForceAtPoint([], [], [], [], 0.04)
    print("forced")
except RuntimeError:
    print("no force")

fluidEmitter = fx.MPxFluidEmitterNode()
print(fx.MPxFluidEmitterNode.className(), fluidEmitter.fluidDensityEmission({}), fluidEmitter.fluidHeatEmission({}), fluidEmitter.fluidFuelEmission({}), fluidEmitter.fluidEmitColor({}), fluidEmitter.fluidDropoff({}), fluidEmitter.turbulence({}), fluidEmitter.fluidJitter({}))
color = fluidEmitter.fluidColor({})
print(color.r, color.g, color.b)

mapper = fx.MPxParticleAttributeMapperNode()
print(fx.MPxParticleAttributeMapperNode.className(), mapper.compute(None, None), mapper.computeNode is not None)

spring = fx.MPxSpringNode()
f1 = om.MVector(); f2 = om.MVector()
print(fx.MPxSpringNode.className(), spring.applySpringLaw(10.0, 1.0, 1.0, 1.0, 1.0, om.MVector(0, 0, 0), om.MVector(2, 0, 0), om.MVector(), om.MVector(), f1, f2), f1.x, f2.x)
"#,
        &[
            "MFnInstancer 0",
            "0 0 True",
            "None 0 0 0 0",
            "MFnPfxGeometry 943",
            "None [0.0, 0.0, 0.0] [0.0, 0.0, 0.0]",
            "no lines",
            "MHairSystem False",
            "None None None None",
            "None 1",
            "None 0 0",
            "None True",
            "0 2 7 1 0 1",
            "MFnFluid MObject",
            "2 2 2 2.0 2.0 2.0 8 8 8 8 8 8",
            "8 8 8",
            "3 2 1 6",
            "2 0",
            "1 4 4",
            "None 1 0 0",
            "None 1 0 0",
            "True [1, 1, 0]",
            "None -1.0 -0.5 0.0",
            "False False None",
            "no force",
            "MFnParticleSystem MObject False",
            "3  6",
            "3 1.0 3 2.0 3 0.1",
            "3 [0, 1, 2]",
            "True True True False",
            "3 [1.0, 2.0, 3.0] True",
            "1",
            "0 1 9",
            "0 1 2 3 4",
            "MPxEmitterNode 0 3.0 0.0 0.0",
            "True",
            "True True 1.0",
            "False 0",
            "None 0 None 0",
            "MPxFieldNode 1.0 True None",
            "None 0 0 0 0",
            "no force",
            "MPxFluidEmitterNode 0.0 0.0 0.0 False 0.0 0.0 False",
            "0.0 0.0 0.0",
            "MPxParticleAttributeMapperNode None True",
            "MPxSpringNode None 10.0 -10.0",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_all_classes_present() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaRender as mr
import maya.OpenMayaFX as fx

render = """MRenderTargetDescription MRenderTargetLegacy MRenderTargetManager MRenderUtil MRenderUtilities MRenderView
MRenderer MRenderingInfo MSamplerState MSamplerStateDesc MSceneRender MSelectionContext MSelectionInfo MShaderInstance
MShaderManager MStateManager MStencilOpDesc MSubSceneContainer MSwatchRenderBase MSwatchRenderRegister MTargetBlendDesc
MTexture MTextureArguments MTextureManager MUIDrawManager MUniformParameter MUniformParameterList MUserData
MUserRenderOperation MVaryingParameter MVaryingParameterList MVertexBuffer MVertexBufferArray MVertexBufferDescriptor
MVertexBufferDescriptorList MViewportRenderer""".split()
effects = """MDynSweptLine MDynSweptTriangle MDynamicsUtil MFnAirField MFnDragField MFnDynSweptGeometryData MFnField
MFnFluid MFnGravityField MFnInstancer MFnNIdData MFnNObjectData MFnNewtonField MFnParticleSystem MFnPfxGeometry
MFnRadialField MFnTurbulenceField MFnUniformField MFnVolumeAxisField MFnVortexField MHairSystem MPxEmitterNode
MPxFieldNode MPxFluidEmitterNode MPxParticleAttributeMapperNode MPxSpringNode MRenderLine MRenderLineArray MnCloth
MnObject MnParticle MnRigid MnSolver""".split()
print(len(render), len(effects))
print([n for n in render if not hasattr(mr, n)])
print([n for n in effects if not hasattr(fx, n)])
print(all(getattr(getattr(mr, n), "__module__", "") == "aztek.OpenAztekRender" for n in render))
print(all(getattr(getattr(fx, n), "__module__", "") == "aztek.OpenAztekFX" for n in effects))
print(hasattr(mr.MShaderInstance, "setParameter"), hasattr(mr.MUIDrawManager, "sphere"), hasattr(fx.MFnFluid, "create3D"), hasattr(fx.MPxEmitterNode, "mRate"))
print(len([n for n in dir(mr.MUniformParameter) if n.startswith("kSemantic")]), len([n for n in dir(fx.MFnFluid) if n.startswith("k")]))
"#,
        &[
            "36 33",
            "[]",
            "[]",
            "True",
            "True",
            "True True True True",
            "60 19",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_reference_audit() {
    aztek_init();
    expect(
        r#"
import os
import re
import maya.OpenMayaRender as mr
import maya.OpenMayaFX as ffx

root = os.getcwd()
while not os.path.exists(os.path.join(root, "docs", "openmaya_work", "reference", "OpenMayaRender.md")):
    parent = os.path.dirname(root)
    if parent == root:
        break
    root = parent
text = open(os.path.join(root, "docs", "openmaya_work", "reference", "OpenMayaRender.md")).read()
text += open(os.path.join(root, "docs", "openmaya_work", "reference", "OpenMayaFX.md")).read()
classes = [line.split("\t")[1] for line in open(os.path.join(root, "docs", "openmaya_1_0", "batches3", "agent2.tsv")).read().splitlines()[1:] if line.strip()]

def section(name):
    m = re.search(r"^### " + re.escape(name) + r"\s*$(.*?)(?=^### |\Z)", text, re.S | re.M)
    return m.group(1) if m else ""

missing = []
wrong = []
total_methods = 0
total_constants = 0
for name in classes:
    body = section(name)
    module = mr if hasattr(mr, name) else ffx
    cls = getattr(module, name)
    methods = set()
    constants = {}
    for line in body.splitlines():
        if not line.startswith("- `"):
            continue
        content = line[3:-1]
        if content.startswith("enum "):
            m = re.search(r"enum\s+\w+\s*\{(.*)\}", content)
            if not m:
                continue
            values = {}
            previous = -1
            for part in m.group(1).split(","):
                part = part.strip()
                if not part:
                    continue
                mm = re.match(r"^(k\w+)\s*(?:=\s*(.*))?$", part)
                if not mm:
                    continue
                key, expr = mm.group(1), mm.group(2)
                if expr is None:
                    previous += 1
                    values[key] = previous
                else:
                    try:
                        value = eval(expr, {"__builtins__": {}}, dict(values))
                    except Exception:
                        value = None
                    values[key] = value
                    previous = value if isinstance(value, int) else previous + 1
            constants.update(values)
            continue
        if content.startswith("typedef ") or "operator" in content or "~" in content:
            continue
        if content.lstrip().startswith("static") and "(" not in content:
            m = re.search(r"\b([A-Za-z_]\w*)\s*(?:=.*)?$", content)
            if m:
                constants.setdefault(m.group(1), None)
            continue
        m = re.search(r"([A-Za-z_]\w*)\s*\(", content)
        if m:
            method = m.group(1)
            if method == name:
                continue
            methods.add(method)
    total_methods += len(methods)
    total_constants += len(constants)
    for method in sorted(methods):
        if not hasattr(cls, method):
            missing.append(name + "." + method)
    for constant, expected in constants.items():
        if not hasattr(cls, constant):
            missing.append(name + "." + constant)
        elif expected is not None and isinstance(expected, (int, bool)):
            actual = getattr(cls, constant)
            if isinstance(actual, (int, bool)) and actual != expected:
                wrong.append("%s.%s=%r(%r)" % (name, constant, actual, expected))

attribute_missing = []
instances = {
    "MSamplerStateDesc": mr.MSamplerStateDesc(),
    "MStencilOpDesc": mr.MStencilOpDesc(),
    "MTargetBlendDesc": mr.MTargetBlendDesc(),
    "MSceneRender": mr.MSceneRender("audit"),
}
attributes = {
    "MSamplerStateDesc": ["filter", "comparisonFn", "addressU", "addressV", "addressW", "borderColor", "mipLODBias", "minLOD", "maxLOD", "maxAnisotropy", "coordCount", "elementIndex"],
    "MStencilOpDesc": ["stencilPassOp", "stencilFailOp", "stencilDepthFailOp", "stencilFunc"],
    "MTargetBlendDesc": ["blendEnable", "sourceBlend", "destinationBlend", "blendOperation", "alphaSourceBlend", "alphaDestinationBlend", "alphaBlendOperation", "targetWriteMask"],
    "MSceneRender": ["mClearOperation"],
}
for class_name, names in attributes.items():
    instance = instances[class_name]
    for attribute in names:
        if not hasattr(instance, attribute):
            attribute_missing.append(class_name + "." + attribute)
print("audited", len(classes), total_methods, total_constants)
print("missing: " + ",".join(missing))
print("wrong: " + ",".join(wrong))
print("attributes: " + ",".join(attribute_missing))
"#,
        &[
            "audited 69 882 417",
            "missing: ",
            "wrong: ",
            "attributes: ",
        ],
    );
}

#[test]
fn rewrite_phase3_c2_function_set_regressions() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
m = om.MMatrix()
m[5] = 9.0
print(m[1][1])
m[0] = [1.0, 2.0, 3.0, 4.0]
print(m[0][0], m[0][3], m[1][1])
try:
    m[16] = 1.0
    print("range accepted")
except IndexError:
    print("range refused")

tm = om.MTransformationMatrix()
tm.setTranslation(om.MVector(1, 2, 3), om.MSpace.kTransform)
fn = om.MFnMatrixData()
obj = fn.create(tm)
print(om.MFnMatrixData(obj).isTransformation(), om.MFnMatrixData(obj).transformation().translation(om.MSpace.kTransform).y)

a = om.MFnAnisotropyShader()
ao = a.create()
print(om.MFnAnisotropyShader(ao).type() == om.MFn.kAnisotropy, om.MFnAnisotropyShader(ao).roughness())
p = om.MFnPhongEShader()
po = p.create()
print(om.MFnPhongEShader(po).type() == om.MFn.kPhongExplorer)

v = om.MFnVolumeLight()
vo = v.create()
cr = v.colorRamp()
pr = v.penumbraRamp()
print(cr.isColorRamp(), pr.isCurveRamp(), cr.numEntries(), pr.numEntries(), round(cr.getColorAtPosition(0.0).r, 4))
cr.addEntries(om.MFloatArray([0.25]), om.MColorArray([om.MColor(1, 0, 0)]), om.MIntArray([1]))
pr.addEntries(om.MFloatArray([0.5]), om.MFloatArray([0.25]), om.MIntArray([1]))
print(cr.numEntries(), round(cr.getColorAtPosition(0.25).r, 4), pr.numEntries(), round(pr.getValueAtPosition(0.5), 4))

big = 2 ** 64 - 1
arr = om.MUint64Array()
arr.append(-1)
print(arr[0] == big)

comp = om.MFnSingleIndexedComponent()
comp.create(om.MFn.kMeshVertComponent)
comp.addElement(0)
comp.setWeight(0, om.MWeight(0.4, 0.1))
w = comp.weight(0)
print(type(w).__name__, round(w.influence(), 4), round(w.seam(), 4))

node = cmds.createNode("transform", n="curveNode")
sel = om.MSelectionList(); sel.add(node); curveObj = om.MObject(); sel.getDependNode(0, curveObj)
attr = om.MCurveAttribute.createCurve("curveC", "cc", curveObj, om.MFloatArray([10.0, 20.0]), om.MFloatArray([0.0, 1.0]))
curve = om.MCurveAttribute(curveObj, attr)
ptr = om.MScriptUtil(); valuePtr = ptr.asFloatPtr()
curve.getValueAtPosition(0.5, valuePtr)
print(round(om.MScriptUtil.getFloat(valuePtr), 4), curve.getNumEntries())
"#,
        &[
            "9.0",
            "1.0 4.0 9.0",
            "range refused",
            "True 2.0",
            "True 0.7",
            "True",
            "True True 1 1 1.0",
            "2 1.0 2 0.25",
            "True",
            "MWeight 0.4 0.1",
            "15.0 2",
        ],
    );
}
