// MFnMesh UV sets and UV values, through the public kit header.
#include <maya/MFnMesh.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b, double tol = 1e-4) { return std::fabs(a - b) <= tol; }

static MObject quadMesh(MFnMesh& fn, MStatus* status) {
    MPointArray points;
    points.append(MPoint(0, 0, 0));
    points.append(MPoint(1, 0, 0));
    points.append(MPoint(1, 1, 0));
    points.append(MPoint(0, 1, 0));
    MIntArray counts, connects;
    counts.append(4);
    for (int i = 0; i < 4; ++i) connects.append(i);
    MFloatArray u, v;
    const float uv[4][2] = {{0, 0}, {1, 0}, {1, 1}, {0, 1}};
    for (int i = 0; i < 4; ++i) {
        u.append(uv[i][0]);
        v.append(uv[i][1]);
    }
    return fn.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, status);
}

int main() {
    MFnMesh fn;
    MStatus status = MS::kFailure;
    MObject obj = quadMesh(fn, &status);
    check(status == MS::kSuccess && !obj.isNull(), "the mesh is created with UVs");
    MFnMesh mesh(obj, &status);
    check(status == MS::kSuccess, "the mesh function set takes the object");

    check(mesh.numUVSets(&status) == 1 && status == MS::kSuccess, "the mesh starts with one UV set");
    check(mesh.currentUVSetName(&status) == MString("map1"), "the current UV set is map1");
    MStringArray names;
    check(mesh.getUVSetNames(names) == MS::kSuccess && names.length() == 1 && names[0] == MString("map1"),
          "getUVSetNames names the set");
    check(mesh.numUVs(&status) == 4, "numUVs counts the values");
    MFloatArray u, v;
    check(mesh.getUVs(u, v) == MS::kSuccess && u.length() == 4 && v.length() == 4, "getUVs returns the values");
    check(near(u[2], 1) && near(v[2], 1), "getUVs returns the corner values");

    float uu = 0, vv = 0;
    check(mesh.getUV(0, uu, vv, 0) == MS::kSuccess && near(uu, 0) && near(vv, 0), "getUV reads a UV");
    check(mesh.setUV(0, 0.1f, 0.2f) == MS::kSuccess, "setUV writes a UV");
    check(mesh.getUV(0, uu, vv) == MS::kSuccess && near(uu, 0.1) && near(vv, 0.2), "setUV is read back");

    int uvId = -1;
    check(mesh.getPolygonUVid(0, 1, uvId) == MS::kSuccess && uvId == 1, "getPolygonUVid reads a corner's UV id");
    float cu = 0, cv = 0;
    check(mesh.getPolygonUV(0, 1, cu, cv) == MS::kSuccess && near(cu, 1), "getPolygonUV reads a corner's UV");

    MFloatArray newU, newV;
    for (int i = 0; i < 4; ++i) {
        newU.append((float)i / 10.0f);
        newV.append((float)(3 - i) / 10.0f);
    }
    check(mesh.setUVs(newU, newV) == MS::kSuccess, "setUVs replaces the values");
    check(mesh.getUV(3, uu, vv) == MS::kSuccess && near(uu, 0.3) && near(vv, 0.0), "setUVs is read back");

    MIntArray someIds;
    MFloatArray someU, someV;
    someIds.append(0);
    someU.append(9);
    someV.append(8);
    check(mesh.setSomeUVs(someIds, someU, someV) == MS::kSuccess, "setSomeUVs writes selected ids");
    check(mesh.getUV(0, uu, vv) == MS::kSuccess && near(uu, 9) && near(vv, 8), "setSomeUVs is read back");

    check(mesh.assignUV(0, 1, 2) == MS::kSuccess, "assignUV writes a corner id");
    check(mesh.getPolygonUVid(0, 1, uvId) == MS::kSuccess && uvId == 2, "assignUV is read back");
    MIntArray counts, ids;
    counts.append(4);
    for (int i = 0; i < 4; ++i) ids.append(i);
    check(mesh.assignUVs(counts, ids) == MS::kSuccess, "assignUVs writes the corners");
    MIntArray assignedCounts, assignedIds;
    check(mesh.getAssignedUVs(assignedCounts, assignedIds) == MS::kSuccess && assignedIds.length() == 4 &&
              assignedIds[2] == 2,
          "getAssignedUVs returns the corners");

    check(mesh.setUVs(u, v) == MS::kSuccess, "the original UVs are put back");
    float2 here = {0.5f, 0.5f};
    MPoint point;
    check(mesh.getPointAtUV(0, point, here) == MS::kSuccess && near(point.x, 0.5) && near(point.y, 0.5),
          "getPointAtUV resolves a point");
    float2 there = {0, 0};
    int closest = -1;
    check(mesh.getUVAtPoint(point, there, MSpace::kObject, 0, &closest) == MS::kSuccess && closest == 0 &&
              near(there[0], 0.5) && near(there[1], 0.5),
          "getUVAtPoint resolves the UV");
    MIntArray polygonIds;
    MPointArray points;
    check(mesh.getPointsAtUV(polygonIds, points, here) == MS::kSuccess && polygonIds.length() == 1,
          "getPointsAtUV finds the face");

    MVector normal, uTangent, vTangent;
    check(mesh.getAxisAtPoint(point, normal, uTangent, vTangent, MSpace::kObject, 0, &closest) == MS::kSuccess &&
              near(std::fabs(normal.z), 1, 1e-3),
          "getAxisAtPoint returns the axes");

    check(mesh.createUVSetWithName(MString("uv2"), 0, &status) == MString("uv2") && status == MS::kSuccess,
          "createUVSetWithName makes a set");
    check(mesh.numUVSets(&status) == 2, "the mesh has two UV sets");
    check(mesh.setCurrentUVSetName(MString("uv2")) == MS::kSuccess, "setCurrentUVSetName switches sets");
    check(mesh.currentUVSetName(&status) == MString("uv2"), "the current set is uv2");
    MFloatArray u2, v2;
    for (int i = 0; i < 4; ++i) {
        u2.append((float)i / 4.0f);
        v2.append((float)i / 4.0f);
    }
    check(mesh.setUVs(u2, v2) == MS::kSuccess, "setUVs writes the second set");
    check(mesh.getUV(3, uu, vv) == MS::kSuccess && near(uu, 0.75), "the second set is read back");

    check(mesh.copyUVSetWithName(MString("uv2"), MString("uv3")) == MString("uv3"), "copyUVSetWithName copies");
    check(mesh.numUVSets(&status) == 3, "the copy is a third set");
    check(mesh.renameUVSet(MString("uv3"), MString("uv4")) == MS::kSuccess, "renameUVSet renames");
    names.clear();
    check(mesh.getUVSetNames(names) == MS::kSuccess && names.length() == 3, "the renamed set is listed");
    check(mesh.deleteUVSet(MString("uv4")) == MS::kSuccess && mesh.numUVSets(&status) == 2,
          "deleteUVSet removes the set");
    check(mesh.numPolygons(&status) == 1 && mesh.numVertices(&status) == 4, "deleting a set leaves the mesh");

    MStringArray families;
    check(mesh.getUVSetFamilyNames(families) == MS::kSuccess && families.length() == 1, "getUVSetFamilyNames names map1");
    MStringArray inFamily;
    check(mesh.getUVSetsInFamily(MString("map1"), inFamily) == MS::kSuccess && inFamily.length() == 2,
          "getUVSetsInFamily returns the sets");
    MStringArray faceSets;
    check(mesh.getFaceUVSetNames(0, faceSets) == MS::kSuccess && faceSets.length() == 2,
          "getFaceUVSetNames returns the sets");
    check(mesh.isUVSetPerInstance(MString("map1"), &status) == false, "a set is not per instance");
    MObjectArray textures;
    MIntArray instances;
    check(mesh.getAssociatedUVSetTextures(MString("map1"), textures) == MS::kSuccess, "no textures are associated");
    check(mesh.getAssociatedUVSetInstances(MString("map1"), instances) == MS::kSuccess && instances.length() == 1,
          "the set has one instance");

    MIntArray shells;
    unsigned int shellCount = 0;
    check(mesh.getUvShellsIds(shells, shellCount) == MS::kSuccess && shells.length() == 4 && shellCount > 0,
          "getUvShellsIds returns shell ids");
    MUintArray pins;
    MDoubleArray pinData;
    pins.append(0);
    pinData.append(0.25);
    check(mesh.setPinUVs(pins, pinData) == MS::kSuccess, "setPinUVs succeeds");
    pins.clear();
    pinData.clear();
    check(mesh.getPinUVs(pins, pinData) == MS::kSuccess && pins.length() == 1 && pinData.length() == 1,
          "getPinUVs returns the pins");
    check(mesh.isPolygonUVReversed(0, 0, &status) == false && status == MS::kSuccess,
          "isPolygonUVReversed reports the winding");

    check(mesh.clearUVs() == MS::kSuccess && mesh.numUVs(&status) == 0, "clearUVs empties the set");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFnMesh UVs: all checks passed\n");
    return 0;
}
