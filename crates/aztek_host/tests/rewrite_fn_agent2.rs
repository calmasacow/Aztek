//! The from-scratch 1.0 function sets of Agent 2: attributes, data, components, nodes, geometry, lights and shaders.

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
    assert!(
        errors.is_empty(),
        "Python failed:\n{}\nrunning:\n{src}",
        errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n")
    );
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

#[test]
fn rewrite_fn_attributes_and_data() {
    aztek_init();
    fresh();
    expect(
        r#"
na = om.MFnNumericAttribute()
a = na.create("amount", "amt", om.MFnNumericData.kLong, 3)
na.setKeyable(True); na.setMin(0); na.setMax(10); na.setSoftMax(8)
fn = om.MFnDependencyNode()
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); node = om.MObject(); sel.getDependNode(0, node)
fn.setObject(node); fn.addAttribute(a)
at = fn.attribute("amount")
fa = om.MFnNumericAttribute(at)
comp_attr = a
print(fa.name(), fa.shortName(), fa.isKeyable(), fa.getMin(), fa.getMax(), fa.hasSoftMax())
print(fa.accepts(om.MFnData.kNumeric), fa.acceptsAttribute(om.MFnNumericAttribute(comp_attr)))

ea = om.MFnEnumAttribute(); e = ea.create("state", "st", 0)
ea.addField("calm", 0); ea.addField("busy", 1); ea.addField("tired", 2)
ea.setDefaultByName("busy")
print(ea.fieldIndex("tired"), ea.getDefault(), ea.defaultValue(), ea.getMin(), ea.getMax())

da = om.MFnDoubleArrayData(); made = da.create([1.5, 2.5]); print(da.length(), list(da.array()))
da.set(9.0, 1); print(da[0], da[1])
out = om.MDoubleArray(); print(da.copyTo(out) is None, list(out))
pa = om.MFnPointArrayData(); p = pa.create(); print(p.apiType() == om.MFn.kPointArrayData, pa.length())
print(om.MFnData(p).type() == om.MFnData.kPointArray)

c = om.MFnSingleIndexedComponent(); comp = c.create(om.MFn.kMeshVertComponent)
c.addElements([0, 1, 5]); print(c.elementCount(), c.elementMax(), list(c.getElements()))
cf = om.MFnComponent(comp)
print(cf.isEmpty(), cf.isComplete()); cf.setComplete(True); print(cf.isComplete())
cf.setWeight(1, (0.25, 0.5)); print(round(cf.weight(1).influence(), 3), round(cf.weight(1).seam(), 3))
"#,
        &[
            "amount amt True 0.0 10.0 True",
            "True True",
            "2 1 busy 0 2",
            "2 [1.5, 2.5]",
            "1.5 9.0",
            "True [1.5, 9.0]",
            "True 0",
            "True",
            "3 6 [0, 1, 5]",
            "False False",
            "True",
            "0.25 0.5",
        ],
    );
}

#[test]
fn rewrite_fn_nodes() {
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
tn = om.MFnTransform(dp)
print(tn.getTranslation() == om.MVector(0, 0, 0))
tn.setTranslation(om.MVector(1, 2, 3)); print(tn.getTranslation() == om.MVector(1, 2, 3))
rp = om.MTransformationMatrix(); rp.setTranslation(om.MVector(7, 8, 9))
print(tn.setRestPosition(rp) is tn, [round(x, 3) for x in tn.restPosition().translation()])
er = om.MEulerRotation(); tn.getRotation(er); print(round(er.x, 3))
qq = om.MQuaternion(); tn.getRotation(qq); print(round(qq.w, 3))
print(tn.limitValue(om.MFnTransform.kScaleMinX), tn.isLimited(om.MFnTransform.kRotateMaxX))
tn.setLimit(om.MFnTransform.kRotateMaxX, 45); tn.enableLimit(om.MFnTransform.kRotateMaxX, True)
print(tn.limitValue(om.MFnTransform.kRotateMaxX), tn.isLimited(om.MFnTransform.kRotateMaxX))

n = om.MFnDagNode(dp); print(n.childCount(), n.parentCount(), n.name())
print(n.objectColorRGB() == om.MColor(), n.isInstanceable())
print(n.getPath().partialPathName(), n.getAllPaths().length())

e = om.MFnExpression(); eo = e.create("box.translateY = 4;", None)
r = om.MDoubleArray(); e.evaluate(r); print(len(r), r[0])
print(e.setAnimated(True) is None, e.isAnimated())

st = om.MFnSet(); sel2 = om.MSelectionList(); sel2.add("box")
so = st.create(sel2); print(om.MFnDependencyNode(so).typeName(), st.isMember("box"))

ct = om.MFnContainerNode()
print(ct.type() == om.MFn.kInvalid)
"#,
        &[
            "True",
            "True",
            "True [7.0, 8.0, 9.0]",
            "0.0",
            "1.0",
            "0.001 False",
            "45.0 True",
            "1 1 box",
            "True True",
            "box 1",
            "1 4.0",
            "True True",
            "objectSet True",
            "True",
        ],
    );
}

#[test]
fn rewrite_fn_geometry() {
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnMesh(dp)
print(fn.numVertices(), fn.numEdges(), fn.numPolygons(), fn.numFaceVertices())
print(fn.numColorSets(), fn.getColorSetNames())
fn.createColorSetWithName("paint"); fn.setColors([om.MColor(1, 0, 0, 1)] * 4, "paint")
print(fn.numColors("paint"), fn.hasColorChannels("paint"), fn.getColorRepresentation("paint"))
print(fn.getUVSetNames(), fn.getCurrentUVSetName())
fn.setUV(0, 0.25, 0.75); print([round(x, 3) for x in fn.getUV(0)])
print([round(x, 3) for x in fn.getPolygonUV(0, 0)])
print(fn.componentTypeName(om.MFn.kMeshVertComponent), fn.componentTypeFromName("edge"))
print(isinstance(fn.getColors(None, "paint"), om.MColorArray), isinstance(fn.getNormals(), om.MFloatVectorArray), isinstance(fn.getPoints(), om.MPointArray))
print(len(fn.getRawPoints()), len(fn.getRawNormals()))
print(fn.isEdgeSmooth(0))
fn.setEdgeSmoothing(0, False); print(fn.isEdgeSmooth(0))
print(om.MFnMesh.componentTypeFromName("nope"))

circle = cmds.circle(r=2)[0]
sel2 = om.MSelectionList(); sel2.add(circle); cdp = om.MDagPath(); sel2.getDagPath(0, cdp)
cf = om.MFnNurbsCurve(cdp)
print(cf.numCVs(), cf.degree(), cf.form())
print(round(cf.length(), 1) > 0, cf.isParamOnCurve(cf.getKnotDomain()[0]))
lo, hi = cf.getKnotDomain(); mid = (lo + hi) * 0.5
p = om.MPoint(); d = om.MVector(); dd = om.MVector()
print(cf.getDerivativesAtParm(mid, p, d, om.MSpace.kObject, dd), round(dd.length(), 4))

cmds.nurbsPlane(n="srf", w=4, lr=2, d=2, u=4, v=4)
sel3 = om.MSelectionList(); sel3.add("srf"); sdp = om.MDagPath(); sel3.getDagPath(0, sdp); sdp.extendToShape()
sf = om.MFnNurbsSurface(sdp)
print(sf.numCVsInU(), sf.numCVsInV(), sf.numSpansInU(), sf.numSpansInV())
print(sf.isUniform(), sf.isBezier(), sf.numPatches())
u = om.MFloatArray([0.0, 1.0, 0.0]); v = om.MFloatArray([0.0, 0.0, 1.0])
print(sf.setUVs(u, v) is None, sf.numUVs())
print(sf.copy(sdp.node()).hasFn(om.MFn.kNurbsSurface))
"#,
        &[
            "4 4 1 4",
            "0 []",
            "4 True 4",
            "['map1'] map1",
            "[0.25, 0.75]",
            "[0.25, 0.75]",
            "vertex 551",
            "True True True",
            "12 12",
            "True",
            "False",
            "0",
            "11 3 3",
            "True True",
            "None 0.0",
            "6 6 4 4",
            "True False 16",
            "True 3",
            "True",
        ],
    );
}

#[test]
fn rewrite_fn_lights_and_shaders() {
    aztek_init();
    fresh();
    expect(
        r#"
cmds.shadingNode("directionalLight", asLight=True, n="key")
sel = om.MSelectionList(); sel.add("key"); dp = om.MDagPath(); sel.getDagPath(0, dp)
l = om.MFnLight(dp)
print(l.className(), l.typeName(), l.object().hasFn(om.MFn.kLight))
print(round(l.intensity(), 3), l.useRayTraceShadows(), l.lightAmbient(), l.lightDiffuse())
print(l.setIntensity(2.0) is None, round(cmds.getAttr("key.intensity"), 3))

amb = om.MFnAmbientLight(); ao = amb.create()
print(om.MFnDependencyNode(ao).typeName(), round(amb.ambientShade(), 4))
print(amb.setAmbientShade(0.3) is None, round(amb.ambientShade(), 4))

sp = om.MFnSpotLight(); spo = sp.create()
print(sp.type() == om.MFn.kSpotLight, round(sp.coneAngle(), 4))
sp.setConeAngle(0.5); print(round(sp.coneAngle(), 4))
print(sp.useDecayRegions(), sp.setUseDecayRegions(True) is None, sp.useDecayRegions())

vl = om.MFnVolumeLight(); vo = vl.create()
print(vl.type() == om.MFn.kVolumeLight, vl.lightShape())
print(vl.setLightShape(om.MFnVolumeLight.kConeVolume) is None, vl.lightShape())

lam = om.MFnLambertShader(); lo = lam.create()
print(om.MFnDependencyNode(lo).typeName(), lam.type() == om.MFn.kLambert)
print(lam.setColor(om.MColor(1, 0.5, 0.25)) is None, round(lam.color().g, 3))
print(round(lam.diffuseCoeff(), 3), lam.hideSource())

bl = om.MFnBlinnShader(); bo = bl.create(); bl.setEccentricity(0.4)
print(bl.type() == om.MFn.kBlinn, round(bl.eccentricity(), 3))

ss = om.MFnStandardSurfaceShader(); so = ss.create()
print(om.MFnDependencyNode(so).typeName(), round(ss.base(), 3), round(ss.specularRoughness(), 3))
print(ss.setBase(0.25) is ss, round(ss.base(), 3))
print(ss.setBaseColor(om.MColor(0.1, 0.2, 0.3)) is ss, round(ss.baseColor().b, 3))
print(ss.thinWalled(), ss.setThinWalled(True) is ss, ss.thinWalled())
"#,
        &[
            "MFnLight directionalLight True",
            "1.0 True False True",
            "True 2.0",
            "ambientLight 0.45",
            "True 0.3",
            "True 0.6981",
            "0.5",
            "False True True",
            "True 1",
            "True 3",
            "lambert True",
            "True 0.5",
            "0.8 False",
            "True 0.4",
            "standardSurface 1.0 0.2",
            "True 0.25",
            "True 0.3",
            "False True True",
        ],
    );
}
