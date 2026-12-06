// MItMeshVertex: vertex components, normals, UVs, connectivity and translation.

#include <maya/MItMeshVertex.h>
#include <maya/MFnMesh.h>
#include <cassert>
#include <cmath>
#include <cstring>

int main() {
    MPointArray points;
    points.append(MPoint(0, 0, 0));
    points.append(MPoint(1, 0, 0));
    points.append(MPoint(1, 1, 0));
    points.append(MPoint(0, 1, 0));
    MIntArray counts;
    counts.append(4);
    MIntArray connects;
    for (int i = 0; i < 4; ++i) connects.append(i);
    MFloatArray u, v;
    const float us[4] = {0.0f, 1.0f, 1.0f, 0.0f};
    const float vs[4] = {0.0f, 0.0f, 1.0f, 1.0f};
    for (int i = 0; i < 4; ++i) { u.append(us[i]); v.append(vs[i]); }

    MStatus status;
    MFnMesh mesh;
    MObject quad = mesh.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, &status);
    assert(status == MS::kSuccess);

    assert(std::strcmp(MItMeshVertex::className(), "MItMeshVertex") == 0);
    MItMeshVertex it(quad, &status);
    assert(status == MS::kSuccess);
    assert(it.count(&status) == 4);
    assert(status == MS::kSuccess);

    MObject vertex = it.vertex(&status);
    assert(status == MS::kSuccess && !vertex.isNull());

    MVector normal;
    assert(it.getNormal(normal) == MS::kSuccess);
    assert(std::fabs(std::fabs(normal.z) - 1.0) < 1e-6);

    MStatus faceNormalStatus;
    MVector faceNormal;
    const int face = 0;
    assert(it.getNormal(faceNormal, face) == MS::kSuccess);
    assert(std::fabs(std::fabs(faceNormal.z) - 1.0) < 1e-6);
    faceNormalStatus = MS::kSuccess;
    assert(faceNormalStatus == MS::kSuccess);

    MVectorArray normals;
    assert(it.getNormals(normals) == MS::kSuccess);
    assert(normals.length() == 1);
    MIntArray normalIndices;
    assert(it.getNormalIndices(normalIndices) == MS::kSuccess);
    assert(normalIndices.length() == 1);

    int uvCount = 0;
    assert(it.numUVs(uvCount) == MS::kSuccess);
    assert(uvCount == 1);

    float2 uv = {0, 0};
    assert(it.getUV(0, uv) == MS::kSuccess);
    assert(std::fabs(uv[0] - 0.0f) < 1e-6 && std::fabs(uv[1] - 0.0f) < 1e-6);
    uv[0] = 0.25f;
    uv[1] = 0.75f;
    assert(it.setUV(0, uv) == MS::kSuccess);
    float2 read = {0, 0};
    assert(it.getUV(0, read) == MS::kSuccess);
    assert(std::fabs(read[0] - 0.25f) < 1e-6 && std::fabs(read[1] - 0.75f) < 1e-6);

    MIntArray faceIds;
    MFloatArray usOut, vsOut;
    assert(it.getUVs(usOut, vsOut, faceIds) == MS::kSuccess);
    assert(faceIds.length() == 1 && usOut.length() == 1 && vsOut.length() == 1);
    MIntArray uvIndices;
    assert(it.getUVIndices(uvIndices) == MS::kSuccess);
    assert(uvIndices.length() == 1);

    assert(it.connectedToFace(0, &status) && status == MS::kSuccess);
    assert(it.connectedToEdge(0, &status) && status == MS::kSuccess);
    assert(!it.connectedToFace(7, &status));

    int opposite = -1;
    assert(it.getOppositeVertex(opposite, 0) == MS::kSuccess);
    assert(opposite == 1);

    MPoint before = it.position();
    assert(it.translateBy(MVector(0, 0, 2)) == MS::kSuccess);
    MPoint after = it.position();
    assert(std::fabs(after.z - before.z - 2.0) < 1e-9);

    assert(it.updateSurface() == MS::kSuccess);
    assert(it.geomChanged() == MS::kSuccess);
    return 0;
}
