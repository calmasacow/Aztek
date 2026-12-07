// MFnCameraSet: creation forms, layer insertion and deletion, camera and set slots, active flags and sorting.

#include <maya/MFnCameraSet.h>
#include <maya/MFnSingleIndexedComponent.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MObject marker(int id) {
    MFnSingleIndexedComponent fn;
    MObject component = fn.create(MFn::kMeshVertComponent);
    fn.addElement(id);
    return component;
}

int main() {
    CHECK(std::strcmp(MFnCameraSet::className(), "MFnCameraSet") == 0);

    MFnCameraSet empty;
    CHECK(empty.type() == MFn::kCameraSet);

    MDagPath cameraA, cameraB;
    MDagPathArray cameras;
    cameras.append(cameraA);
    cameras.append(cameraB);
    MObjectArray sets;
    sets.append(marker(1));
    sets.append(marker(2));

    MStatus status = MS::kFailure;
    MObject plain = empty.create(&status);
    CHECK(status == MS::kSuccess && plain.apiType() == MFn::kCameraSet);

    MFnCameraSet plainFn(plain, &status);
    CHECK(status == MS::kSuccess);
    CHECK(plainFn.getNumLayers(&status) == 0 && status == MS::kSuccess);

    MStatus listStatus = MS::kFailure;
    MObject listed = empty.create(cameras, &listStatus);
    CHECK(listStatus == MS::kSuccess);
    MFnCameraSet listedFn(listed, &status);
    CHECK(listedFn.getNumLayers(&status) == 2 && status == MS::kSuccess);

    MStatus namedStatus = MS::kFailure;
    MObject named = empty.create(MString("setName"), &namedStatus);
    CHECK(namedStatus == MS::kSuccess);
    CHECK(named.apiType() == MFn::kCameraSet);
    MFnCameraSet namedFn(named, &status);

    MStatus withSetsStatus = MS::kFailure;
    MObject withSets = empty.create(cameras, sets, &withSetsStatus);
    CHECK(withSetsStatus == MS::kSuccess);
    MFnCameraSet withSetsFn(withSets, &status);
    CHECK(withSetsFn.getNumLayers(&status) == 2);

    MStatus fullStatus = MS::kFailure;
    MObject full = empty.create(MString("fullSet"), cameras, sets, &fullStatus);
    CHECK(fullStatus == MS::kSuccess);
    MFnCameraSet fullFn(full, &status);
    CHECK(fullFn.getNumLayers(&status) == 2);

    const MObject constFull = full;
    MStatus constStatus = MS::kFailure;
    MFnCameraSet constFn(constFull, &constStatus);
    CHECK(constStatus == MS::kSuccess);

    MStatus badStatus = MS::kSuccess;
    MFnCameraSet bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    MDagPath gotCamera;
    CHECK(fullFn.getLayerCamera(0, gotCamera) == MS::kSuccess);
    CHECK(gotCamera == cameraA);
    CHECK(fullFn.setLayerCamera(0, cameraB) == MS::kSuccess);
    CHECK(fullFn.getLayerCamera(0, gotCamera) == MS::kSuccess && gotCamera == cameraB);

    MObject gotSet;
    CHECK(fullFn.getLayerSceneData(1, gotSet) == MS::kSuccess);
    CHECK(!gotSet.isNull());
    CHECK(fullFn.setLayerSceneData(1, marker(9)) == MS::kSuccess);
    CHECK(fullFn.getLayerSceneData(1, gotSet) == MS::kSuccess && !gotSet.isNull());

    CHECK(fullFn.setLayerActive(0, false) == MS::kSuccess);
    CHECK(!fullFn.isLayerActive(0, &status) && status == MS::kSuccess);
    CHECK(fullFn.isLayerActive(1, &status) && status == MS::kSuccess);

    CHECK(fullFn.setLayerOrder(0, 5) == MS::kSuccess);
    CHECK(fullFn.setLayerOrder(1, 1) == MS::kSuccess);
    CHECK(fullFn.appendLayer(cameraA) == MS::kSuccess);
    CHECK(fullFn.setLayerOrder(2, 3) == MS::kSuccess);
    int order = -1;
    CHECK(fullFn.getLayerOrder(0, order) == MS::kSuccess && order == 5);

    MUintArray sorted;
    CHECK(fullFn.getSortedIndices(sorted) == MS::kSuccess);
    CHECK(sorted.length() == 3);
    CHECK(sorted[0] == 1 && sorted[1] == 2 && sorted[2] == 0);

    CHECK(fullFn.setLayerClearDepthValue(0, false) == MS::kSuccess);
    bool depth = true;
    CHECK(fullFn.getLayerClearDepthValue(0, depth) == MS::kSuccess && !depth);
    CHECK(fullFn.setLayerClearDepthValue(1, true) == MS::kSuccess);
    CHECK(fullFn.getLayerClearDepthValue(1, depth) == MS::kSuccess && depth);

    CHECK(fullFn.insertLayer(1, cameraA, marker(4)) == MS::kSuccess);
    CHECK(fullFn.getNumLayers(&status) == 4);
    CHECK(fullFn.insertLayer(0, cameraB) == MS::kSuccess);
    CHECK(fullFn.getNumLayers(&status) == 5);
    CHECK(fullFn.deleteLayer(0) == MS::kSuccess);
    CHECK(fullFn.getNumLayers(&status) == 4);
    CHECK(fullFn.deleteLayer(9) == MS::kInvalidParameter);
    CHECK(fullFn.insertLayer(99, cameraA) == MS::kInvalidParameter);

    CHECK(fullFn.clear() == MS::kSuccess);
    CHECK(fullFn.getNumLayers(&status) == 0);
    CHECK(fullFn.getLayerCamera(0, gotCamera) == MS::kInvalidParameter);
    CHECK(fullFn.setLayerActive(0, true) == MS::kInvalidParameter);
    return 0;
}
