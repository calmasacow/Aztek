// MItMeshFaceVertex: face-vertex order, ids, geometry, UVs, colours and direct indexing.

#include <maya/MItMeshFaceVertex.h>
#include <maya/MFnMesh.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MObject twoQuads(MFnMesh& mesh) {
    MPointArray points;
    points.append(MPoint(0, 0, 0));
    points.append(MPoint(1, 0, 0));
    points.append(MPoint(1, 1, 0));
    points.append(MPoint(0, 1, 0));
    points.append(MPoint(2, 0, 0));
    points.append(MPoint(2, 1, 0));

    MIntArray counts, connects;
    counts.append(4);
    counts.append(4);
    const int corners[8] = {0, 1, 2, 3, 1, 4, 5, 2};
    for (int i = 0; i < 8; ++i) connects.append(corners[i]);

    MFloatArray u, v;
    for (int i = 0; i < 8; ++i) {
        u.append((float)(i % 2));
        v.append((float)((i / 2) % 2));
    }

    MStatus status;
    MObject object = mesh.create(6, 2, points, counts, connects, u, v, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess);
    return object;
}

int main() {
    CHECK(std::strcmp(MItMeshFaceVertex::className(), "MItMeshFaceVertex") == 0);

    MFnMesh created;
    MObject object = twoQuads(created);
    MFnMesh mesh(object);

    MString colorSet("faceVertexColors");
    CHECK(mesh.createColorSet(colorSet) == MS::kSuccess);
    MColor red(1.0f, 0.0f, 0.0f, 1.0f);
    CHECK(mesh.setFaceVertexColor(red, 1, 2) == MS::kSuccess);

    MStatus status = MS::kFailure;
    MItMeshFaceVertex it(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!it.isDone(&status) && status == MS::kSuccess);

    CHECK(it.faceId() == 0);
    CHECK(it.vertId() == 0);
    CHECK(it.faceVertId() == 0);
    CHECK(it.normalId() >= 0);
    CHECK(it.tangentId() == it.normalId());

    MObject current = it.currentItem(&status);
    CHECK(status == MS::kSuccess && !current.isNull());
    CHECK(current.apiType() == MFn::kMeshVtxFaceComponent);
    CHECK(!it.faceVertex(&status).isNull() && status == MS::kSuccess);

    MPoint p = it.position(MSpace::kObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::fabs(p.x) < 1e-9 && std::fabs(p.y) < 1e-9 && std::fabs(p.z) < 1e-9);

    MVector normal;
    CHECK(it.getNormal(normal, MSpace::kObject) == MS::kSuccess);
    CHECK(std::fabs(std::fabs(normal.z) - 1.0) < 1e-6);

    MVector tangent = it.getTangent(MSpace::kObject, 0, &status);
    CHECK(status == MS::kSuccess);
    MVector binormal = it.getBinormal(MSpace::kObject, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::fabs(tangent.length() - 1.0) < 1e-5);
    CHECK(std::fabs(binormal.length() - 1.0) < 1e-5);

    CHECK(it.hasUVs(&status) && status == MS::kSuccess);
    CHECK(it.hasUVs(MString("map1"), &status) && status == MS::kSuccess);
    float2 uv = {0.0f, 0.0f};
    CHECK(it.getUV(uv, 0) == MS::kSuccess);
    CHECK(std::fabs(uv[0]) < 1e-6 && std::fabs(uv[1]) < 1e-6);

    int uvIndex = -1;
    CHECK(it.getUVIndex(uvIndex, 0) == MS::kSuccess);
    CHECK(uvIndex == 0);
    float u = -1, v = -1;
    CHECK(it.getUVIndex(uvIndex, u, v, 0) == MS::kSuccess);
    CHECK(std::fabs(u) < 1e-6 && std::fabs(v) < 1e-6);

    CHECK(it.hasColor(&status));

    // Advance to the second quad's third corner, where the colour was set.
    int prevFace = -1, prevVert = -1;
    CHECK(it.setIndex(1, 2, prevFace, prevVert) == MS::kSuccess);
    CHECK(prevFace == 0 && prevVert == 0);
    CHECK(it.faceId() == 1 && it.faceVertId() == 2 && it.vertId() == 5);

    CHECK(it.hasColor(&status) && status == MS::kSuccess);
    MColor color;
    CHECK(it.getColor(color, &colorSet) == MS::kSuccess);
    CHECK(std::fabs(color.r - 1.0f) < 1e-6);
    int colorIndex = -1;
    CHECK(it.getColorIndex(colorIndex, &colorSet) == MS::kSuccess);
    CHECK(colorIndex >= 0);

    CHECK(it.setIndex(7, 0, prevFace, prevVert) == MS::kInvalidParameter);
    CHECK(it.faceId() == 1 && it.faceVertId() == 2);

    CHECK(it.next() == MS::kSuccess);
    CHECK(it.faceId() == 1 && it.faceVertId() == 3);
    CHECK(it.next() == MS::kSuccess);
    CHECK(it.isDone(&status));

    int doneFace = 0, doneLocal = 0;
    CHECK(it.faceId() == -1 && it.vertId() == -1 && it.faceVertId() == -1);
    CHECK(it.setIndex(0, 1, doneFace, doneLocal) == MS::kSuccess);
    CHECK(doneFace == -1 && doneLocal == -1);
    CHECK(it.vertId() == 1);

    CHECK(it.reset() == MS::kSuccess);
    CHECK(it.faceId() == 0 && it.faceVertId() == 0);
    CHECK(it.reset(object) == MS::kSuccess);
    CHECK(it.faceId() == 0 && it.faceVertId() == 0);

    CHECK(it.updateSurface() == MS::kSuccess);
    CHECK(it.geomChanged() == MS::kSuccess);
    return 0;
}
