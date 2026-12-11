//! Python API 1.0 rewrite, Agent 3: every documented member name of the iterators, data blocks, data handles and array
//! data classes exists on the from-scratch classes in om1_iter_ext.py.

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
fn rewrite_iter_names() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
names = {
    om.MArrayDataBuilder: "addLast addElement addLastArray addElementArray removeElement elementCount growArray setGrowSize className".split(),
    om.MArrayDataHandle: "addElement elementCount elementLogicalIndex elementIndex inputValue isDone jumpToArrayElement jumpToLogicalElement jumpToPhysicalElement next outputValue inputArrayValue outputArrayValue builder set setAllClean setClean className".split(),
    om.MDataBlock: "context inputArrayValue inputValue isClean outputArrayValue outputValue setClean setContext className".split(),
    om.MDataHandle: "asAngle asBool asChar asUChar asDistance asDouble asDouble2 asDouble3 asDouble4 asFloat asFloat2 asFloat3 asFloatMatrix asFloatVector asInt asInt2 asInt3 asInt64 asLong asLong2 asLong3 asMObject asMatrix asMesh asMeshTransformed asPluginData asShort asShort2 asShort3 asString asTime asVector child copy copyWritable data isNumeric set set2Short set2Int set2Float set2Double set3Short set3Int set3Float set3Double set4Double setBool setChar setClean setDouble setFloat setInt setInt64 setMAngle setMDistance setMFloatMatrix setMFloatVector setMMatrix setMObject setMPxData setMTime setMVector setMatrix setShort setString numericType type typeId acceptedTypeIds isGeneric attribute datablock geometryTransformMatrix asNurbsCurve asNurbsSurface asSubdSurface asNurbsCurveTransformed asNurbsSurfaceTransformed asSubdSurfaceTransformed asGenericBool asGenericChar asGenericDouble asGenericFloat asGenericShort asGenericInt asGenericInt64 setGenericBool setGenericChar setGenericDouble setGenericFloat setGenericShort setGenericInt setGenericInt64 assign asFalloffFunction className".split(),
    om.MItCurveCV: "index isDone next position reset setPosition translateBy updateCurve hasHistoryOnCreate cv currentItem className".split(),
    om.MItDag: "currentItem depth fullPathName getAllPaths getPath instanceCount isDone isInstanced item next partialPathName prune reset root traversalType getType traverseUnderWorld willTraverseUnderWorld className".split(),
    om.MItDependencyGraph: "currentFilter currentItem currentNode currentPlug getNodesVisited getPlugsVisited getNodePath getPlugPath isDone next prune reset resetTo rootNode rootPlug thisPlug thisNode previousPlug thisNodeHasUnknownType nodeDepth currentDirection currentTraversal currentLevel currentRelationship setCurrentFilter resetFilter isPruningOnFilter enablePruningOnFilter disablePruningOnFilter setTraversalOverWorldSpaceDependents isTraversingOverWorldSpaceDependents setCurrentRelationship toggleDirection isTraversalDepthFirst toggleTraversal atNodeLevel toggleLevel className".split(),
    om.MItDependencyNodes: "isDone item next reset thisNode className".split(),
    om.MItEdits: "isDone isReverse currentEditString currentEditType removeCurrentEdit reset next edit addRemoveAttrEdit setAttrEdit parentingEdit fcurveEdit connectDisconnectEdit className".split(),
    om.MItGeometry: "allPositions count currentItem exactCount index positionIndex isDone next normal position reset setAllPositions setPosition weight component className".split(),
    om.MItInstancer: "isDone reset next nextParticle nextInstancer instancer instancerPath path matrix instancerId particleId pathId className".split(),
    om.MItMeshEdge: "center connectedEdges connectedFaces connectedToEdge connectedToFace count currentItem getConnectedEdges getConnectedFaces getLength index isDone length next numConnectedEdges numConnectedFaces onBoundary point reset setIndex setPoint updateSurface vertexId edge isSmooth setSmoothing cleanupSmoothing geomChanged className".split(),
    om.MItMeshFaceVertex: "count currentItem faceId faceVertex faceVertexId faceVertId getColor getNormal getUV getUVIndex hasColor hasUVs index isDone next normalId position reset setIndex vertexId vertId tangentId getTangent getBinormal getColorIndex updateSurface geomChanged className".split(),
    om.MItMeshPolygon: "center connectedEdges connectedFaces connectedVertices count currentItem edgeCount getArea getConnectedEdges getConnectedFaces getConnectedVertices getEdges getNormal getNormals getPoints getTriangle getTriangles getUV getUVIndex getUVs getVertices hasUVs index isConvex isDone isPlanar next normalIndex numConnectedEdges numConnectedFaces numTriangles numUVs onBoundary point polygonVertexCount reset setIndex setPoint setPoints updateSurface vertexIndex zeroArea getUVSetNames getUVAtPoint getPointAtUV getAxisAtUV getUVArea zeroUVArea isUVReversed hasValidTriangulation isHoled isLamina isStarlike hasColor getColor getColors numColors getColorIndex getColorIndices setUV setUVs tangentIndex isConnectedToFace isConnectedToEdge isConnectedToVertex polygon geomChanged className".split(),
    om.MItMeshVertex: "connectedEdges connectedFaces connectedToEdge connectedToFace connectedVertices count currentItem getColor getColors getColorIndices getConnectedEdges getConnectedFaces getConnectedVertices getNormal getNormals getNormalIndices getUV getUVs getUVIndices hasColor hasUVs index isDone next numConnectedEdges numConnectedFaces numUVs onBoundary position reset setIndex setPosition translateBy updateSurface getOppositeVertex setUV setUVs vertex geomChanged className".split(),
    om.MItSelectionList: "getComponent getDagPath getDependNode getPlug getStrings hasComponents isDone itemType next reset setFilter className".split(),
    om.MItSubdEdge: "isValid isDone level index reset next setLevel isSharp setSharpness isBoundary className".split(),
    om.MItSubdFace: "isValid isDone level index reset next setLevel className".split(),
    om.MItSubdVertex: "isValid isDone level index reset next setLevel className".split(),
    om.MItSurfaceCV: "index getIndex isDone isRowDone next nextRow reset position setPosition translateBy updateSurface hasHistoryOnCreate cv currentItem className".split(),
    om.MIteratorType: "setFilterType setFilterList setObjectType getFilterType getFilterList getObjectType filterListEnabled className".split(),
}
bad = []
for cls, members in names.items():
    for m in members:
        if not hasattr(cls, m):
            bad.append(cls.__name__ + "." + m)
print(sorted(bad))
print(om.MItDag.kInvalidType, om.MItDag.kDepthFirst, om.MItDag.kBreadthFirst)
print(om.MItDependencyGraph.kDownstream, om.MItDependencyGraph.kUpstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kBreadthFirst)
print(om.MItDependencyGraph.kNodeLevel, om.MItDependencyGraph.kPlugLevel, om.MItDependencyGraph.kDependsOn, om.MItDependencyGraph.kConnectedTo, om.MItDependencyGraph.kEvaluationGraph)
print(om.MItSelectionList.kUnknownItem, om.MItSelectionList.kDagSelectionItem, om.MItSelectionList.kAnimSelectionItem, om.MItSelectionList.kDNselectionItem, om.MItSelectionList.kPlugSelectionItem)
print(om.MIteratorType.kMObject, om.MIteratorType.kMDagPathObject, om.MIteratorType.kMPlugObject)
print(om.MItEdits.SUCCESSFUL_EDITS, om.MItEdits.ALL_EDITS, om.MItEdits.kForward, om.MItEdits.kReverse)
"#,
        &[
            "[]",
            "0 1 2",
            "0 1 0 1",
            "0 1 0 1 2",
            "-1 0 1 2 3",
            "0 1 2",
            "0 1 0 1",
        ],
    );
}
