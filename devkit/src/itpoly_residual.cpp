// Aztek plug-in kit: the polygon iterator's component, normal, UV, colour and topology queries.
#include "internal.h"

#include <algorithm>
#include <cmath>

using namespace az;

namespace {

bool contains(const MIntArray& values, int wanted) {
    for (unsigned int i = 0; i < values.length(); ++i)
        if (values[i] == wanted) return true;
    return false;
}

}  // namespace

MObject MItMeshPolygon::polygon(MStatus* st) {
    MStatus status;
    const unsigned int face = index(&status);
    if (!status) { if (st) *st = status; return MObject(); }
    MFnSingleIndexedComponent maker;
    MObject component = maker.create(MFn::kMeshPolygonComponent, &status);
    if (!status) { if (st) *st = status; return MObject(); }
    maker.addElement((int)face);
    if (st) *st = MS::kSuccess;
    return component;
}

MStatus MItMeshPolygon::setPoints(MPointArray& points, MSpace::Space space) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    if (points.length() < corners) return MS::kInvalidParameter;
    for (unsigned int i = 0; i < corners; ++i) {
        MStatus set = setPoint(points[i], i, space);
        if (!set) return set;
    }
    return MS::kSuccess;
}

unsigned int MItMeshPolygon::normalIndex(int vertex, MStatus* st) const {
    MStatus status;
    const unsigned int corners = const_cast<MItMeshPolygon*>(this)->polygonVertexCount(&status);
    if (!status || vertex < 0 || (unsigned int)vertex >= corners) {
        if (st) *st = MS::kInvalidParameter;
        return 0;
    }
    if (st) *st = MS::kSuccess;
    return (unsigned int)vertex;
}

MStatus MItMeshPolygon::getNormals(MVectorArray& out, MSpace::Space space) const {
    MStatus status;
    const unsigned int corners = const_cast<MItMeshPolygon*>(this)->polygonVertexCount(&status);
    if (!status) return status;
    out.clear();
    for (unsigned int i = 0; i < corners; ++i) {
        MVector normal;
        status = getNormal(i, normal, space);
        if (!status) return status;
        out.append(normal);
    }
    return MS::kSuccess;
}

unsigned int MItMeshPolygon::tangentIndex(int vertex, MStatus* st) const {
    return normalIndex(vertex, st);
}

MStatus MItMeshPolygon::setUV(int vertexId, float2& uvPoint, const MString* uvSet) {
    MStatus status;
    int uvId = -1;
    status = mesh_.getPolygonUVid((int)index(), vertexId, uvId, uvSet);
    if (!status) return status;
    return mesh_.setUV(uvId, uvPoint[0], uvPoint[1], uvSet);
}

MStatus MItMeshPolygon::setUVs(MFloatArray& u, MFloatArray& v, const MString* uvSet) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    if (u.length() < corners || v.length() < corners) return MS::kInvalidParameter;
    for (unsigned int i = 0; i < corners; ++i) {
        int uvId = -1;
        status = mesh_.getPolygonUVid((int)index(), i, uvId, uvSet);
        if (!status) return status;
        status = mesh_.setUV(uvId, u[i], v[i], uvSet);
        if (!status) return status;
    }
    return MS::kSuccess;
}

MStatus MItMeshPolygon::getPointAtUV(MPoint& pt, float2& uvPoint, MSpace::Space space, const MString* uvSet, float tolerance) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    int best = -1;
    double bestDistance = 0;
    for (unsigned int i = 0; i < corners; ++i) {
        float u = 0, v = 0;
        if (!mesh_.getPolygonUV((int)index(), i, u, v, uvSet)) continue;
        const double du = u - uvPoint[0], dv = v - uvPoint[1];
        const double d = du * du + dv * dv;
        if (best < 0 || d < bestDistance) { best = (int)i; bestDistance = d; }
    }
    if (best < 0) return MS::kFailure;
    if (tolerance > 0.0f && bestDistance > (double)tolerance * tolerance) return MS::kFailure;
    pt = point(best, space, &status);
    return status;
}

MStatus MItMeshPolygon::getAxisAtUV(MVector& normal, MVector& uTangent, MVector& vTangent, float2& uvPoint, MSpace::Space space,
                                    const MString* uvSet, float tolerance) {
    MStatus status;
    MPoint pt;
    status = getPointAtUV(pt, uvPoint, space, uvSet, tolerance);
    if (!status) return status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    int best = -1;
    double bestDistance = 0;
    for (unsigned int i = 0; i < corners; ++i) {
        float u = 0, v = 0;
        if (!mesh_.getPolygonUV((int)index(), i, u, v, uvSet)) continue;
        const double du = u - uvPoint[0], dv = v - uvPoint[1];
        const double d = du * du + dv * dv;
        if (best < 0 || d < bestDistance) { best = (int)i; bestDistance = d; }
    }
    if (best < 0) return MS::kFailure;
    status = getNormal((unsigned int)best, normal, space);
    if (!status) return status;
    const MPoint here = point(best, space, &status);
    if (!status) return status;
    const MPoint next = point((best + 1) % (int)corners, space, &status);
    if (!status) return status;
    uTangent = next - here;
    if (uTangent.length() > 0) uTangent.normalize();
    vTangent = normal ^ uTangent;
    if (vTangent.length() > 0) vTangent.normalize();
    return MS::kSuccess;
}

MStatus MItMeshPolygon::getUVAtPoint(MPoint& pt, float2& uvPoint, MSpace::Space space, const MString* uvSet) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    int best = -1;
    double bestDistance = 0;
    for (unsigned int i = 0; i < corners; ++i) {
        const MPoint corner = point(i, space, &status);
        if (!status) return status;
        const MVector d = corner - pt;
        const double distance = d.lengthSquared();
        if (best < 0 || distance < bestDistance) { best = (int)i; bestDistance = distance; }
    }
    if (best < 0) return MS::kFailure;
    float u = 0, v = 0;
    status = mesh_.getPolygonUV((int)index(), best, u, v, uvSet);
    if (!status) return status;
    uvPoint[0] = u;
    uvPoint[1] = v;
    return MS::kSuccess;
}

MStatus MItMeshPolygon::getUVSetNames(MStringArray& setNames) const { return mesh_.getUVSetNames(setNames); }

MStatus MItMeshPolygon::getUVIndex(int corner, int& indexOut, float& u, float& v, const MString* uvSet) {
    u = 0;
    v = 0;
    MStatus status = mesh_.getPolygonUV((int)index(), corner, u, v, uvSet);
    if (!status) return status;
    return mesh_.getPolygonUVid((int)index(), corner, indexOut, uvSet);
}

bool MItMeshPolygon::hasUVs(const MString& uvSet, MStatus* st) const {
    const bool present = mesh_.numUVs(uvSet, st) > 0;
    return present;
}

bool MItMeshPolygon::hasColor(MStatus* st) const { return mesh_.numColors(st) > 0; }

bool MItMeshPolygon::hasColor(int localVertexIndex, MStatus* st) {
    int colorIndex = -1;
    MStatus status = mesh_.getColorIndex((int)index(), localVertexIndex, colorIndex, 0);
    if (st) *st = status;
    return status && colorIndex >= 0;
}

MStatus MItMeshPolygon::getColor(MColor& color, const MString* colorSetName) {
    MColorArray colors;
    MStatus status = mesh_.getColors(colors, colorSetName);
    if (!status) return status;
    if (colors.length() == 0) return MS::kFailure;
    color = colors[0];
    return MS::kSuccess;
}

MStatus MItMeshPolygon::getColor(MColor& color, int vertexIndex) {
    int colorIndex = -1;
    MStatus status = mesh_.getColorIndex((int)index(), vertexIndex, colorIndex, 0);
    if (!status) return status;
    return mesh_.getColor(colorIndex, color, 0);
}

MStatus MItMeshPolygon::getColors(MColorArray& colors, const MString* colorSetName) { return mesh_.getColors(colors, colorSetName); }

MStatus MItMeshPolygon::numColors(int& out, const MString* colorSetName) {
    MStatus status;
    out = colorSetName ? mesh_.numColors(*colorSetName, &status) : mesh_.numColors(&status);
    return status;
}

MStatus MItMeshPolygon::getColorIndex(int vertexIndex, int& colorIndex, const MString* colorSetName) {
    return mesh_.getColorIndex((int)index(), vertexIndex, colorIndex, colorSetName);
}

MStatus MItMeshPolygon::getColorIndices(MIntArray& colorIndices, const MString* colorSetName) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    colorIndices.clear();
    for (unsigned int i = 0; i < corners; ++i) {
        int id = -1;
        status = mesh_.getColorIndex((int)index(), (int)i, id, colorSetName);
        if (!status) return status;
        colorIndices.append(id);
    }
    return MS::kSuccess;
}

MStatus MItMeshPolygon::updateSurface() { return MS::kSuccess; }
MStatus MItMeshPolygon::geomChanged() { return MS::kSuccess; }

bool MItMeshPolygon::isConnectedToFace(int face, MStatus* st) {
    MIntArray faces;
    MStatus status = getConnectedFaces(faces);
    if (st) *st = status;
    return status && contains(faces, face);
}

bool MItMeshPolygon::isConnectedToEdge(int edge, MStatus* st) {
    MIntArray edges;
    MStatus status = getConnectedEdges(edges);
    if (st) *st = status;
    return status && contains(edges, edge);
}

bool MItMeshPolygon::isConnectedToVertex(int vertex, MStatus* st) {
    MIntArray vertices;
    MStatus status = getConnectedVertices(vertices);
    if (st) *st = status;
    return status && contains(vertices, vertex);
}

MStatus MItMeshPolygon::getUVArea(double& area, const MString* uvSet) {
    MStatus status;
    const unsigned int corners = polygonVertexCount(&status);
    if (!status) return status;
    double sum = 0;
    for (unsigned int i = 0; i < corners; ++i) {
        float u0 = 0, v0 = 0, u1 = 0, v1 = 0;
        status = mesh_.getPolygonUV((int)index(), i, u0, v0, uvSet);
        if (!status) return status;
        status = mesh_.getPolygonUV((int)index(), (int)((i + 1) % corners), u1, v1, uvSet);
        if (!status) return status;
        sum += (double)u0 * v1 - (double)u1 * v0;
    }
    area = std::fabs(sum) * 0.5;
    return MS::kSuccess;
}

bool MItMeshPolygon::zeroUVArea(MStatus* st) {
    double area = 0;
    MStatus status = getUVArea(area);
    if (st) *st = status;
    return status && area <= 1e-12;
}

bool MItMeshPolygon::zeroUVArea(const MString& uvSet, MStatus* st) {
    double area = 0;
    MStatus status = getUVArea(area, &uvSet);
    if (st) *st = status;
    return status && area <= 1e-12;
}

bool MItMeshPolygon::isStarlike(MStatus* st) { return isConvex(st); }
bool MItMeshPolygon::isLamina(MStatus* st) { if (st) *st = MS::kSuccess; return false; }
bool MItMeshPolygon::isHoled(MStatus* st) { if (st) *st = MS::kSuccess; return false; }

bool MItMeshPolygon::isPlanar(MStatus* st) {
    MStatus status;
    MPointArray points;
    status = getPoints(points);
    if (!status) { if (st) *st = status; return false; }
    if (points.length() < 4) { if (st) *st = MS::kSuccess; return true; }
    MVector normal;
    status = getNormal(normal);
    if (!status) { if (st) *st = status; return true; }
    const MPoint origin = points[0];
    for (unsigned int i = 1; i < points.length(); ++i) {
        if (std::fabs((points[i] - origin) * normal) > 1e-9) {
            if (st) *st = MS::kSuccess;
            return false;
        }
    }
    if (st) *st = MS::kSuccess;
    return true;
}

bool MItMeshPolygon::isUVReversed(const MString* uvSet, MStatus* st) {
    MStatus status;
    double area = 0;
    status = getUVArea(area, uvSet);
    if (st) *st = status;
    return status && area < 0;
}
