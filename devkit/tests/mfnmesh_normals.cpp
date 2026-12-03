// MFnMesh normals, locks, tangents and binormals, through the public kit header.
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

static bool near(double a, double b, double tol = 1e-5) { return std::fabs(a - b) <= tol; }

int main() {
    MFnMesh fn;
    MStatus status = MS::kFailure;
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
    MObject obj = fn.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, &status);
    check(status == MS::kSuccess && !obj.isNull(), "create returns a mesh with UVs");
    MFnMesh mesh(obj, &status);
    check(status == MS::kSuccess, "the mesh function set takes the created mesh");
    check(mesh.numNormals(&status) == 4 && status == MS::kSuccess, "numNormals counts the face-vertices");

    MVector normal;
    check(mesh.getFaceVertexNormal(0, 0, normal) == MS::kSuccess && near(normal.z, 1),
          "a face-vertex normal is the face normal");
    MVector set(1, 0, 0);
    check(mesh.setFaceVertexNormal(set, 0, 0) == MS::kSuccess, "setFaceVertexNormal succeeds");
    check(mesh.getFaceVertexNormal(0, 0, normal) == MS::kSuccess && near(normal.x, 1),
          "setFaceVertexNormal is read back");

    int tangentId = mesh.getTangentId(0, 0, &status);
    check(status == MS::kSuccess && tangentId >= 0, "getTangentId names the face-vertex");
    check(mesh.isNormalLocked(tangentId, &status) == false, "a normal starts unlocked");
    MIntArray faces, vertices;
    faces.append(0);
    vertices.append(0);
    check(mesh.lockFaceVertexNormals(faces, vertices) == MS::kSuccess, "lockFaceVertexNormals succeeds");
    check(mesh.isNormalLocked(tangentId, &status) == true, "the normal is locked");
    check(mesh.unlockFaceVertexNormals(faces, vertices) == MS::kSuccess, "unlockFaceVertexNormals succeeds");
    check(mesh.isNormalLocked(tangentId, &status) == false, "the normal is unlocked");

    MIntArray vertexList;
    vertexList.append(1);
    MVector vertexNormal(0, 1, 0);
    check(mesh.setVertexNormal(vertexNormal, 1) == MS::kSuccess, "setVertexNormal succeeds");
    check(mesh.getFaceVertexNormal(0, 1, normal) == MS::kSuccess && near(normal.y, 1),
          "the vertex normal reaches its face-vertex");
    check(mesh.lockVertexNormals(vertexList) == MS::kSuccess, "lockVertexNormals succeeds");
    check(mesh.isNormalLocked(tangentId + 1, &status) == true, "the vertex normal is locked");
    check(mesh.unlockVertexNormals(vertexList) == MS::kSuccess, "unlockVertexNormals succeeds");

    MVectorArray normals;
    MIntArray vlist;
    vlist.append(2);
    normals.append(MVector(0, 0, -1));
    check(mesh.setVertexNormals(normals, vlist) == MS::kSuccess, "setVertexNormals succeeds");
    check(mesh.getFaceVertexNormal(0, 2, normal) == MS::kSuccess && near(normal.z, -1),
          "setVertexNormals reaches the face-vertex");

    MFloatVectorArray faceNormals;
    check(mesh.getFaceVertexNormals(0, faceNormals) == MS::kSuccess && faceNormals.length() == 4,
          "getFaceVertexNormals returns every corner");
    MIntArray idCounts, ids;
    check(mesh.getNormalIds(idCounts, ids) == MS::kSuccess && idCounts.length() == 1 && ids.length() == 4,
          "getNormalIds gives one count per face and one id per corner");
    MIntArray faceIds;
    check(mesh.getFaceNormalIds(0, faceIds) == MS::kSuccess && faceIds.length() == 4,
          "getFaceNormalIds gives the face's normal ids");
    MStatus rawStatus = MS::kFailure;
    check(mesh.getRawNormals(&rawStatus) != 0 && rawStatus == MS::kSuccess, "getRawNormals returns the normals");

    MFloatVectorArray allNormals;
    check(mesh.getNormals(allNormals) == MS::kSuccess && allNormals.length() == 4, "getNormals returns the corners");

    MFnMesh tangentFn;
    MObject tangentObj = tangentFn.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, &status);
    MFnMesh tangentMesh(tangentObj, &status);
    int tid = tangentMesh.getTangentId(0, 0, &status);
    MVector tangent, binormal;
    check(tangentMesh.getFaceVertexTangent(0, 0, tangent) == MS::kSuccess && tangent.length() > 0.9,
          "getFaceVertexTangent returns a unit tangent");
    check(tangentMesh.getFaceVertexBinormal(0, 0, binormal) == MS::kSuccess && binormal.length() > 0.9,
          "getFaceVertexBinormal returns a unit binormal");
    check(near(tangent.x, 1, 1e-3), "the tangent follows the U direction");
    check(near(std::fabs(binormal.y), 1, 1e-3), "the binormal follows the V direction");
    check(tangentMesh.isRightHandedTangent(tid, 0, &status) == true, "the tangent is right-handed");

    MFloatVectorArray tangents, binormals;
    check(tangentMesh.getTangents(tangents) == MS::kSuccess && tangents.length() == 4, "getTangents returns every corner");
    check(tangentMesh.getBinormals(binormals) == MS::kSuccess && binormals.length() == 4, "getBinormals returns every corner");
    MFloatVectorArray faceTangents, faceBinormals;
    check(tangentMesh.getFaceVertexTangents(0, faceTangents) == MS::kSuccess && faceTangents.length() == 4,
          "getFaceVertexTangents returns the face");
    check(tangentMesh.getFaceVertexBinormals(0, faceBinormals) == MS::kSuccess && faceBinormals.length() == 4,
          "getFaceVertexBinormals returns the face");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFnMesh normals: all checks passed\n");
    return 0;
}
