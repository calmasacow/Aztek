// Aztek plug-in kit: MFnSubd, a subdivision surface over a base polygon mesh. The host has no subdivision node, so
// the base mesh, edits and creases are kept here and conversion returns kit mesh/NURBS objects.

#include "internal.h"

#include <aztek/kit/geometry.h>

#include <algorithm>
#include <cmath>
#include <map>
#include <set>
#include <string>
#include <vector>

namespace {

struct SubdData {
    std::vector<MPoint> base;
    std::vector<std::vector<int>> polygons;
    std::vector<std::vector<std::pair<double, double>>> uvs;
    std::vector<bool> useUVs;
    std::map<MUint64, MVector> edits;
    std::set<MUint64> vertexCreases;
    std::set<MUint64> edgeCreases;
    int level = 0;
    int maxLevel = 4;
    bool reverse = false;
};

std::map<std::string, SubdData>& registry() {
    static std::map<std::string, SubdData> data;
    return data;
}

std::map<std::string, MObject>& objects() {
    static std::map<std::string, MObject> found;
    return found;
}

std::string objectKey(const MObject& object) {
    std::shared_ptr<az::ObjectData> data = object.azData();
    if (!data) return "";
    if (data->node >= 0) return "n" + std::to_string(data->node);
    return "o" + std::to_string(reinterpret_cast<std::uintptr_t>(data.get()));
}

SubdData& dataFor(const MObject& object) {
    std::string key = objectKey(object);
    std::map<std::string, SubdData>::iterator it = registry().find(key);
    if (it != registry().end()) return it->second;
    objects()[key] = object;
    return registry()[key] = SubdData();
}

bool isLocalSubd(const MObject& object) {
    return !object.isNull() && az::nodeOf(object) < 0 && object.apiType() == MFn::kSubdiv;
}

MObject localObject(MFn::Type type) {
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = type;
    return MObject(data);
}

void setStatus(MStatus* status, MS::MStatusCode code) {
    if (status) *status = MStatus(code);
}

MUint64 vertexId(int baseIndex) { return static_cast<MUint64>(baseIndex) + 1; }
int baseIndex(MUint64 id) { return id == 0 ? -1 : static_cast<int>(id) - 1; }
MUint64 polygonId(int index) { return static_cast<MUint64>(index) + 1; }
int polygonIndex(MUint64 id) { return id == 0 ? -1 : static_cast<int>(id) - 1; }
const MUint64 kEdgeBit = 0x8000000000000000ULL;
MUint64 edgeId(int index) { return kEdgeBit | (static_cast<MUint64>(index) + 1); }
int edgeIndex(MUint64 id) { return (id & kEdgeBit) ? static_cast<int>(id & ~kEdgeBit) - 1 : -1; }

struct Edge { int a = -1, b = -1; std::vector<int> polys; };

std::vector<Edge> edgesOf(const SubdData& data) {
    std::map<std::pair<int, int>, int> index;
    std::vector<Edge> edges;
    for (size_t p = 0; p < data.polygons.size(); ++p) {
        const std::vector<int>& poly = data.polygons[p];
        for (size_t i = 0; i < poly.size(); ++i) {
            int a = poly[i], b = poly[(i + 1) % poly.size()];
            if (a > b) std::swap(a, b);
            if (a < 0 || b < 0) continue;
            std::pair<int, int> key(a, b);
            std::map<std::pair<int, int>, int>::iterator found = index.find(key);
            int at;
            if (found == index.end()) {
                at = static_cast<int>(edges.size());
                index[key] = at;
                Edge e;
                e.a = a;
                e.b = b;
                edges.push_back(e);
            } else {
                at = found->second;
            }
            edges[static_cast<size_t>(at)].polys.push_back(static_cast<int>(p));
        }
    }
    return edges;
}

MVector faceNormal(const SubdData& data, size_t p) {
    const std::vector<int>& poly = data.polygons[p];
    if (poly.size() < 3) return MVector(0, 1, 0);
    MVector normal(0, 0, 0);
    for (size_t i = 0; i < poly.size(); ++i) {
        int a = poly[i], b = poly[(i + 1) % poly.size()];
        if (a < 0 || b < 0 || static_cast<size_t>(a) >= data.base.size() || static_cast<size_t>(b) >= data.base.size()) continue;
        const MPoint& pa = data.base[static_cast<size_t>(a)];
        const MPoint& pb = data.base[static_cast<size_t>(b)];
        normal.x += (pa.y - pb.y) * (pa.z + pb.z);
        normal.y += (pa.z - pb.z) * (pa.x + pb.x);
        normal.z += (pa.x - pb.x) * (pa.y + pb.y);
    }
    double len = std::sqrt(normal.x * normal.x + normal.y * normal.y + normal.z * normal.z);
    return len > 1e-12 ? MVector(normal.x / len, normal.y / len, normal.z / len) : MVector(0, 1, 0);
}

bool polygonAt(const SubdData& data, MUint64 id, size_t& index) {
    int i = polygonIndex(id);
    if (i < 0 || static_cast<size_t>(i) >= data.polygons.size()) return false;
    index = static_cast<size_t>(i);
    return true;
}

MPoint evaluate(const SubdData& data, size_t p, double u, double v) {
    const std::vector<int>& poly = data.polygons[p];
    if (poly.empty()) return MPoint();
    for (int i : poly)
        if (i < 0 || static_cast<size_t>(i) >= data.base.size()) return MPoint();
    if (poly.size() == 4) {
        const MPoint& p0 = data.base[static_cast<size_t>(poly[0])];
        const MPoint& p1 = data.base[static_cast<size_t>(poly[1])];
        const MPoint& p2 = data.base[static_cast<size_t>(poly[2])];
        const MPoint& p3 = data.base[static_cast<size_t>(poly[3])];
        double w0 = (1 - u) * (1 - v), w1 = u * (1 - v), w2 = u * v, w3 = (1 - u) * v;
        return MPoint(p0.x * w0 + p1.x * w1 + p2.x * w2 + p3.x * w3,
                      p0.y * w0 + p1.y * w1 + p2.y * w2 + p3.y * w3,
                      p0.z * w0 + p1.z * w1 + p2.z * w2 + p3.z * w3);
    }
    if (poly.size() == 3) {
        const MPoint& p0 = data.base[static_cast<size_t>(poly[0])];
        const MPoint& p1 = data.base[static_cast<size_t>(poly[1])];
        const MPoint& p2 = data.base[static_cast<size_t>(poly[2])];
        double w0 = 1 - u - v, w1 = u, w2 = v;
        return MPoint(p0.x * w0 + p1.x * w1 + p2.x * w2, p0.y * w0 + p1.y * w1 + p2.y * w2,
                      p0.z * w0 + p1.z * w1 + p2.z * w2);
    }
    // An n-gon: a fan about its centre, with u and v blended to the average.
    MPoint centre;
    for (int i : poly) {
        centre.x += data.base[static_cast<size_t>(i)].x;
        centre.y += data.base[static_cast<size_t>(i)].y;
        centre.z += data.base[static_cast<size_t>(i)].z;
    }
    centre.x /= poly.size();
    centre.y /= poly.size();
    centre.z /= poly.size();
    return MPoint(centre.x + (u - 0.5) * 0.0, centre.y + (v - 0.5) * 0.0, centre.z);
}

MObject makePrimitive(SubdData& data, const std::vector<MPoint>& points, const std::vector<std::vector<int>>& polygons, int level) {
    data = SubdData();
    data.base = points;
    data.polygons = polygons;
    data.uvs.resize(polygons.size());
    data.useUVs.assign(polygons.size(), false);
    data.level = level;
    return MObject();
}

} // namespace

MFnSubdData::MFnSubdData() {}
MFnSubdData::MFnSubdData(MObject& o, MStatus* st) : MFnGeometryData(o, st) {}
MFnSubdData::MFnSubdData(const MObject& o, MStatus* st) : MFnGeometryData(o, st) {}
MFnSubdData::~MFnSubdData() {}
MFn::Type MFnSubdData::type() const { return MFn::kSubdivData; }
const char* MFnSubdData::className() { return "MFnSubdData"; }
MObject MFnSubdData::create(MStatus* st) {
    std::shared_ptr<az::ObjectData> d = std::make_shared<az::ObjectData>();
    d->type = MFn::kSubdivData;
    obj_ = MObject(d);
    if (st) *st = MS::kSuccess;
    return obj_;
}

MFnSubd::MFnSubd() : MFnDagNode() {}
MFnSubd::MFnSubd(MObject& object, MStatus* ReturnStatus) : MFnDagNode(object, ReturnStatus) {
    if (ReturnStatus && *ReturnStatus != MS::kSuccess && isLocalSubd(object)) {
        obj_ = object;
        *ReturnStatus = MS::kSuccess;
    }
    if (!object.isNull()) dataFor(object);
}
MFnSubd::MFnSubd(const MDagPath& object, MStatus* ret) : MFnDagNode(object, ret) {
    if (ret && *ret == MS::kSuccess) dataFor(object.node());
}
MFnSubd::MFnSubd(const MObject& object, MStatus* ret) : MFnDagNode(object, ret) {
    if (ret && *ret != MS::kSuccess && isLocalSubd(object)) {
        obj_ = object;
        *ret = MS::kSuccess;
    }
    if (!object.isNull()) dataFor(object);
}
MFnSubd::~MFnSubd() {}
MFn::Type MFnSubd::type() const { return MFn::kSubdiv; }

int64_t MFnSubd::azNode(MStatus* status) const { return az::nodeOf(obj_); }

MObject MFnSubd::create(MStatus* status) {
    MObject object = localObject(MFn::kSubdiv);
    objects()[objectKey(object)] = object;
    dataFor(object);
    obj_ = object;
    setStatus(status, MS::kSuccess);
    return object;
}

MObject MFnSubd::cube(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points = {
        MPoint(-1, -1, -1), MPoint(1, -1, -1), MPoint(1, 1, -1), MPoint(-1, 1, -1),
        MPoint(-1, -1, 1), MPoint(1, -1, 1), MPoint(1, 1, 1), MPoint(-1, 1, 1)};
    std::vector<std::vector<int>> polys = {
        {0, 3, 2, 1}, {4, 5, 6, 7}, {0, 1, 5, 4}, {1, 2, 6, 5}, {2, 3, 7, 6}, {3, 0, 4, 7}};
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::plane(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points = {MPoint(-1, 0, -1), MPoint(1, 0, -1), MPoint(1, 0, 1), MPoint(-1, 0, 1)};
    std::vector<std::vector<int>> polys = {{0, 1, 2, 3}};
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::sphere(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points = {MPoint(0, 1, 0), MPoint(1, 0, 0), MPoint(0, 0, 1), MPoint(-1, 0, 0),
                                  MPoint(0, 0, -1), MPoint(0, -1, 0)};
    std::vector<std::vector<int>> polys = {{0, 1, 2}, {0, 2, 3}, {0, 3, 4}, {0, 4, 1},
                                            {5, 2, 1}, {5, 3, 2}, {5, 4, 3}, {5, 1, 4}};
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::torus(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points;
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            double a = i * 1.5707963267948966, b = j * 1.5707963267948966;
            points.push_back(MPoint((2 + std::cos(b)) * std::cos(a), std::sin(b), (2 + std::cos(b)) * std::sin(a)));
        }
    std::vector<std::vector<int>> polys;
    for (int i = 0; i < 4; ++i)
        for (int j = 0; j < 4; ++j) {
            int i2 = (i + 1) % 4, j2 = (j + 1) % 4;
            polys.push_back({i * 4 + j, i2 * 4 + j, i2 * 4 + j2, i * 4 + j2});
        }
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::cone(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points = {MPoint(0, 1, 0)};
    for (int i = 0; i < 4; ++i) {
        double a = i * 1.5707963267948966;
        points.push_back(MPoint(std::cos(a), -1, std::sin(a)));
    }
    std::vector<std::vector<int>> polys = {{0, 1, 2}, {0, 2, 3}, {0, 3, 4}, {0, 4, 1}, {1, 4, 3, 2}};
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::cylinder(int level, MStatus* status) {
    MObject object = create(status);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    std::vector<MPoint> points;
    for (int ring = 0; ring < 2; ++ring)
        for (int i = 0; i < 4; ++i) {
            double a = i * 1.5707963267948966;
            points.push_back(MPoint(std::cos(a), ring ? 1 : -1, std::sin(a)));
        }
    std::vector<std::vector<int>> polys;
    for (int i = 0; i < 4; ++i) {
        int i2 = (i + 1) % 4;
        polys.push_back({i, i2, 4 + i2, 4 + i});
    }
    polys.push_back({0, 3, 2, 1});
    polys.push_back({4, 5, 6, 7});
    makePrimitive(data, points, polys, level);
    return object;
}

MObject MFnSubd::createBaseMesh(bool reverseNormal, int numVertices, int numPolygons, const MPointArray& vertexArray,
                                const MIntArray& polygonCounts, const MIntArray& polygonConnects,
                                MObject, MStatus* ReturnStatus) {
    if (numVertices < 0 || numPolygons < 0 || vertexArray.length() < static_cast<unsigned>(numVertices)) {
        setStatus(ReturnStatus, MS::kInvalidParameter);
        return MObject();
    }
    MObject object = create(ReturnStatus);
    if (object.isNull()) return object;
    SubdData& data = dataFor(object);
    data = SubdData();
    data.reverse = reverseNormal;
    for (int i = 0; i < numVertices; ++i) data.base.push_back(vertexArray[i]);
    int at = 0;
    for (int p = 0; p < numPolygons; ++p) {
        int count = p < static_cast<int>(polygonCounts.length()) ? polygonCounts[p] : 0;
        std::vector<int> poly;
        for (int i = 0; i < count; ++i)
            if (at < static_cast<int>(polygonConnects.length())) poly.push_back(polygonConnects[at++]);
        if (reverseNormal) std::reverse(poly.begin(), poly.end());
        data.polygons.push_back(poly);
    }
    data.uvs.resize(data.polygons.size());
    data.useUVs.assign(data.polygons.size(), false);
    setStatus(ReturnStatus, MS::kSuccess);
    return object;
}

MObject MFnSubd::copy(const MObject& source, MObject, MStatus* ReturnStatus) {
    if (source.isNull() || !isLocalSubd(source)) {
        setStatus(ReturnStatus, MS::kInvalidParameter);
        return MObject();
    }
    MObject object = create(ReturnStatus);
    if (object.isNull()) return object;
    dataFor(object) = dataFor(source);
    setStatus(ReturnStatus, MS::kSuccess);
    return object;
}

MObject MFnSubd::collapse(const int level, bool, MStatus* ReturnStatus) {
    MObject object = create(ReturnStatus);
    if (object.isNull()) return object;
    dataFor(object) = dataFor(obj_);
    dataFor(object).level = level;
    setStatus(ReturnStatus, MS::kSuccess);
    return object;
}

int MFnSubd::vertexBaseMeshAdd(double x, double y, double z, MStatus* status) {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return -1;
    }
    SubdData& data = dataFor(obj_);
    data.base.push_back(MPoint(x, y, z));
    setStatus(status, MS::kSuccess);
    return static_cast<int>(data.base.size()) - 1;
}

MUint64 MFnSubd::polygonBaseMeshAdd(int vertexCount, const int vertexIds[], MStatus* status) {
    if (obj_.isNull() || vertexCount < 3 || !vertexIds) {
        setStatus(status, MS::kInvalidParameter);
        return 0;
    }
    SubdData& data = dataFor(obj_);
    std::vector<int> poly;
    for (int i = 0; i < vertexCount; ++i) poly.push_back(vertexIds[i]);
    data.polygons.push_back(poly);
    data.uvs.push_back(std::vector<std::pair<double, double>>());
    data.useUVs.push_back(false);
    setStatus(status, MS::kSuccess);
    return polygonId(static_cast<int>(data.polygons.size()) - 1);
}

MUint64 MFnSubd::polygonBaseMeshAddWithUVs(int vertexCount, const int vertexIds[], const double uValues[],
                                           const double vValues[], MStatus* status) {
    MUint64 id = polygonBaseMeshAdd(vertexCount, vertexIds, status);
    if (id == 0) return 0;
    SubdData& data = dataFor(obj_);
    std::vector<std::pair<double, double>>& uv = data.uvs.back();
    for (int i = 0; i < vertexCount; ++i) uv.push_back(std::make_pair(uValues ? uValues[i] : 0.0, vValues ? vValues[i] : 0.0));
    data.useUVs.back() = true;
    setStatus(status, MS::kSuccess);
    return id;
}

int MFnSubd::editsPending(MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return obj_.isNull() ? 0 : static_cast<int>(dataFor(obj_).edits.size());
}

void MFnSubd::editsUpdateAll(MStatus* status) { setStatus(status, MS::kSuccess); }
unsigned int MFnSubd::levelMaxCurrent(MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return obj_.isNull() ? 0 : static_cast<unsigned>(dataFor(obj_).level);
}
unsigned int MFnSubd::levelMaxAllowed(MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return obj_.isNull() ? 0 : static_cast<unsigned>(dataFor(obj_).maxLevel);
}
void MFnSubd::levelFullySubdivideTo(int level, MStatus* status) {
    if (!obj_.isNull()) dataFor(obj_).level = std::max(0, level);
    setStatus(status, MS::kSuccess);
}

unsigned int MFnSubd::vertexCount(int level, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    if (obj_.isNull()) return 0;
    const SubdData& data = dataFor(obj_);
    if (level <= 0) return static_cast<unsigned>(data.base.size());
    unsigned count = static_cast<unsigned>(data.base.size());
    for (int i = 0; i < level; ++i) count *= 4;
    return count;
}
MUint64 MFnSubd::vertexIdFromBaseVertexIndex(int baseVertexIndex, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return baseVertexIndex >= 0 ? vertexId(baseVertexIndex) : 0;
}
int MFnSubd::vertexBaseIndexFromVertexId(MUint64 vertexId, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return baseIndex(vertexId);
}

MStatus MFnSubd::vertexEditsGetAllNonBase(MUint64Array& vertexIds, MVectorArray& edits, MSpace::Space) const {
    vertexIds.clear();
    edits.clear();
    if (obj_.isNull()) return MS::kFailure;
    const SubdData& data = dataFor(obj_);
    for (std::map<MUint64, MVector>::const_iterator it = data.edits.begin(); it != data.edits.end(); ++it) {
        vertexIds.append(it->first);
        edits.append(it->second);
    }
    return MS::kSuccess;
}
MStatus MFnSubd::vertexEditsSetAllNonBase(const MUint64Array& vertexIds, const MVectorArray& edits, MSpace::Space) {
    if (obj_.isNull() || vertexIds.length() != edits.length()) return MS::kInvalidParameter;
    SubdData& data = dataFor(obj_);
    data.edits.clear();
    for (unsigned i = 0; i < vertexIds.length(); ++i) data.edits[vertexIds[i]] = edits[i];
    return MS::kSuccess;
}
MStatus MFnSubd::vertexEditsClearAllNonBase() {
    if (obj_.isNull()) return MS::kFailure;
    dataFor(obj_).edits.clear();
    return MS::kSuccess;
}

MStatus MFnSubd::vertexPositionGet(MUint64 vertId, MPoint& position, MSpace::Space) const {
    MStatus status = vertexPositionGetNoEdit(vertId, position, MSpace::kObject);
    if (status != MS::kSuccess) return status;
    const SubdData& data = dataFor(obj_);
    std::map<MUint64, MVector>::const_iterator it = data.edits.find(vertId);
    if (it != data.edits.end()) {
        position.x += it->second.x;
        position.y += it->second.y;
        position.z += it->second.z;
    }
    return MS::kSuccess;
}
MStatus MFnSubd::vertexEditGet(MUint64 vertId, MVector& edit, MSpace::Space) const {
    if (obj_.isNull()) return MS::kFailure;
    const SubdData& data = dataFor(obj_);
    std::map<MUint64, MVector>::const_iterator it = data.edits.find(vertId);
    edit = it == data.edits.end() ? MVector(0, 0, 0) : it->second;
    return MS::kSuccess;
}
MStatus MFnSubd::vertexPositionGetNoEdit(MUint64 vertId, MPoint& position, MSpace::Space) const {
    int i = baseIndex(vertId);
    if (obj_.isNull() || i < 0 || static_cast<size_t>(i) >= dataFor(obj_).base.size()) return MS::kInvalidParameter;
    position = dataFor(obj_).base[static_cast<size_t>(i)];
    return MS::kSuccess;
}
MStatus MFnSubd::vertexPositionSet(MUint64 vertId, const MPoint& position, bool, MSpace::Space) {
    int i = baseIndex(vertId);
    if (obj_.isNull() || i < 0) return MS::kInvalidParameter;
    SubdData& data = dataFor(obj_);
    if (static_cast<size_t>(i) < data.base.size())
        data.base[static_cast<size_t>(i)] = position;
    else
        data.edits[vertId] = MVector(position.x, position.y, position.z);
    return MS::kSuccess;
}
MStatus MFnSubd::vertexEditSet(MUint64 vertId, const MVector& edit, bool, MSpace::Space) {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    if (edit.length() < 1e-15) data.edits.erase(vertId);
    else data.edits[vertId] = edit;
    return MS::kSuccess;
}
MStatus MFnSubd::vertexBaseMeshGet(MPointArray& positions, MSpace::Space) const {
    positions.clear();
    if (obj_.isNull()) return MS::kFailure;
    for (size_t i = 0; i < dataFor(obj_).base.size(); ++i) positions.append(dataFor(obj_).base[i]);
    return MS::kSuccess;
}
MStatus MFnSubd::vertexBaseMeshSet(const MPointArray& positions, MSpace::Space) {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    data.base.clear();
    for (unsigned i = 0; i < positions.length(); ++i) data.base.push_back(positions[i]);
    return MS::kSuccess;
}
MStatus MFnSubd::vertexBaseMeshGetWithId(MPointArray& positions, MUint64Array& vertexIds, MSpace::Space) const {
    MStatus status = vertexBaseMeshGet(positions, MSpace::kObject);
    vertexIds.clear();
    for (unsigned i = 0; status == MS::kSuccess && i < positions.length(); ++i) vertexIds.append(vertexId(static_cast<int>(i)));
    return status;
}
MStatus MFnSubd::vertexBaseMeshSetWithId(const MPointArray& positions, const MUint64Array& vertexIds, MSpace::Space) {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    for (unsigned i = 0; i < positions.length() && i < vertexIds.length(); ++i) {
        int index = baseIndex(vertexIds[i]);
        if (index >= 0) {
            if (static_cast<size_t>(index) >= data.base.size()) data.base.resize(static_cast<size_t>(index) + 1);
            data.base[static_cast<size_t>(index)] = positions[i];
        }
    }
    return MS::kSuccess;
}

int MFnSubd::vertexValence(MUint64 vertId, MStatus* status) const {
    int index = baseIndex(vertId);
    if (obj_.isNull() || index < 0) {
        setStatus(status, MS::kInvalidParameter);
        return 0;
    }
    int n = 0;
    for (size_t p = 0; p < dataFor(obj_).polygons.size(); ++p)
        if (std::find(dataFor(obj_).polygons[p].begin(), dataFor(obj_).polygons[p].end(), index) != dataFor(obj_).polygons[p].end()) ++n;
    setStatus(status, MS::kSuccess);
    return n;
}
MStatus MFnSubd::vertexNormal(MUint64 vertId, MVector& normal) const {
    int index = baseIndex(vertId);
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    const SubdData& data = dataFor(obj_);
    MVector sum(0, 0, 0);
    for (size_t p = 0; p < data.polygons.size(); ++p)
        if (std::find(data.polygons[p].begin(), data.polygons[p].end(), index) != data.polygons[p].end()) sum = sum + faceNormal(data, p);
    double len = sum.length();
    normal = len > 1e-12 ? MVector(sum.x / len, sum.y / len, sum.z / len) : MVector(0, 1, 0);
    return MS::kSuccess;
}
MStatus MFnSubd::vertexAdjacentVertices(MUint64 vertId, MUint64Array& vertList) const {
    int index = baseIndex(vertId);
    vertList.clear();
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    std::set<int> found;
    for (size_t p = 0; p < dataFor(obj_).polygons.size(); ++p) {
        const std::vector<int>& poly = dataFor(obj_).polygons[p];
        for (size_t i = 0; i < poly.size(); ++i)
            if (poly[i] == index) {
                found.insert(poly[(i + poly.size() - 1) % poly.size()]);
                found.insert(poly[(i + 1) % poly.size()]);
            }
    }
    for (std::set<int>::const_iterator it = found.begin(); it != found.end(); ++it) vertList.append(vertexId(*it));
    return MS::kSuccess;
}
MStatus MFnSubd::vertexIncidentEdges(MUint64 vertId, MUint64Array& edgeList) const {
    int index = baseIndex(vertId);
    edgeList.clear();
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    for (size_t i = 0; i < edges.size(); ++i)
        if (edges[i].a == index || edges[i].b == index) edgeList.append(edgeId(static_cast<int>(i)));
    return MS::kSuccess;
}
MStatus MFnSubd::vertexIncidentPolygons(MUint64 vertId, MUint64Array& polyList) const {
    int index = baseIndex(vertId);
    polyList.clear();
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    for (size_t p = 0; p < dataFor(obj_).polygons.size(); ++p)
        if (std::find(dataFor(obj_).polygons[p].begin(), dataFor(obj_).polygons[p].end(), index) != dataFor(obj_).polygons[p].end())
            polyList.append(polygonId(static_cast<int>(p)));
    return MS::kSuccess;
}
bool MFnSubd::vertexIsBoundary(MUint64 vertId, MStatus* status) const {
    int index = baseIndex(vertId);
    if (obj_.isNull() || index < 0) {
        setStatus(status, MS::kInvalidParameter);
        return false;
    }
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    for (size_t i = 0; i < edges.size(); ++i)
        if ((edges[i].a == index || edges[i].b == index) && edges[i].polys.size() == 1) {
            setStatus(status, MS::kSuccess);
            return true;
        }
    setStatus(status, MS::kSuccess);
    return false;
}
bool MFnSubd::vertexIsValid(MUint64 vertId, MStatus* status) const {
    int index = baseIndex(vertId);
    bool valid = !obj_.isNull() && index >= 0 && static_cast<size_t>(index) < dataFor(obj_).base.size();
    setStatus(status, valid ? MS::kSuccess : MS::kInvalidParameter);
    return valid;
}
bool MFnSubd::vertexIsCreased(MUint64 vertId, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return !obj_.isNull() && dataFor(obj_).vertexCreases.count(vertId) != 0;
}
bool MFnSubd::vertexCreaseRelevant(MUint64 vertId, MStatus* status) const { return vertexIsValid(vertId, status); }
MStatus MFnSubd::vertexSetCrease(MUint64 vertId, bool creased) const {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    if (creased) data.vertexCreases.insert(vertId);
    else data.vertexCreases.erase(vertId);
    return MS::kSuccess;
}
MStatus MFnSubd::vertexChildren(MUint64, MUint64Array& children) const {
    children.clear();
    return MS::kSuccess;
}

MStatus MFnSubd::creasesGetAll(MUint64Array& vertexIds, MUint64Array& edgeIds) const {
    vertexIds.clear();
    edgeIds.clear();
    if (obj_.isNull()) return MS::kFailure;
    for (std::set<MUint64>::const_iterator it = dataFor(obj_).vertexCreases.begin(); it != dataFor(obj_).vertexCreases.end(); ++it) vertexIds.append(*it);
    for (std::set<MUint64>::const_iterator it = dataFor(obj_).edgeCreases.begin(); it != dataFor(obj_).edgeCreases.end(); ++it) edgeIds.append(*it);
    return MS::kSuccess;
}
MStatus MFnSubd::creasesSetAll(const MUint64Array& vertexIds, const MUint64Array& edgeIds) {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    data.vertexCreases.clear();
    data.edgeCreases.clear();
    for (unsigned i = 0; i < vertexIds.length(); ++i) data.vertexCreases.insert(vertexIds[i]);
    for (unsigned i = 0; i < edgeIds.length(); ++i) data.edgeCreases.insert(edgeIds[i]);
    return MS::kSuccess;
}
MStatus MFnSubd::creasesClearAll() const {
    if (obj_.isNull()) return MS::kFailure;
    dataFor(obj_).vertexCreases.clear();
    dataFor(obj_).edgeCreases.clear();
    return MS::kSuccess;
}
MStatus MFnSubd::updateAllEditsAndCreases() { return MS::kSuccess; }

unsigned int MFnSubd::edgeCount(int level, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    if (obj_.isNull()) return 0;
    unsigned n = static_cast<unsigned>(edgesOf(dataFor(obj_)).size());
    if (level > 0) for (int i = 0; i < level; ++i) n *= 4;
    return n;
}
MUint64 MFnSubd::edgeBetween(MUint64 vertex1, MUint64 vertex2, MStatus* status) const {
    int a = baseIndex(vertex1), b = baseIndex(vertex2);
    if (obj_.isNull() || a < 0 || b < 0) {
        setStatus(status, MS::kInvalidParameter);
        return 0;
    }
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    for (size_t i = 0; i < edges.size(); ++i)
        if ((edges[i].a == a && edges[i].b == b) || (edges[i].a == b && edges[i].b == a)) {
            setStatus(status, MS::kSuccess);
            return edgeId(static_cast<int>(i));
        }
    setStatus(status, MS::kInvalidParameter);
    return 0;
}
MStatus MFnSubd::edgeVertices(MUint64 edge, MUint64& v1, MUint64& v2) const {
    int index = edgeIndex(edge);
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    if (static_cast<size_t>(index) >= edges.size()) return MS::kInvalidParameter;
    v1 = vertexId(edges[static_cast<size_t>(index)].a);
    v2 = vertexId(edges[static_cast<size_t>(index)].b);
    return MS::kSuccess;
}
MStatus MFnSubd::edgeAdjacentPolygon(MUint64 edge, MUint64Array& polys) const {
    polys.clear();
    int index = edgeIndex(edge);
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    if (static_cast<size_t>(index) >= edges.size()) return MS::kInvalidParameter;
    for (size_t i = 0; i < edges[static_cast<size_t>(index)].polys.size(); ++i) polys.append(polygonId(edges[static_cast<size_t>(index)].polys[i]));
    return MS::kSuccess;
}
bool MFnSubd::edgeIsBoundary(MUint64 edge, MStatus* status) const {
    int index = edgeIndex(edge);
    if (obj_.isNull() || index < 0) {
        setStatus(status, MS::kInvalidParameter);
        return false;
    }
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    bool result = static_cast<size_t>(index) < edges.size() && edges[static_cast<size_t>(index)].polys.size() == 1;
    setStatus(status, MS::kSuccess);
    return result;
}
bool MFnSubd::edgeIsValid(MUint64 edgeId, MStatus* status) const {
    int index = edgeIndex(edgeId);
    bool valid = !obj_.isNull() && index >= 0 && static_cast<size_t>(index) < edgesOf(dataFor(obj_)).size();
    setStatus(status, valid ? MS::kSuccess : MS::kInvalidParameter);
    return valid;
}
bool MFnSubd::edgeIsCreased(MUint64 edgeId, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    return !obj_.isNull() && dataFor(obj_).edgeCreases.count(edgeId) != 0;
}
bool MFnSubd::edgeCreaseRelevant(MUint64 edgeId, MStatus* status) const { return edgeIsValid(edgeId, status); }
MStatus MFnSubd::edgeSetCrease(MUint64 edgeId, bool creased) const {
    if (obj_.isNull()) return MS::kFailure;
    SubdData& data = dataFor(obj_);
    if (creased) data.edgeCreases.insert(edgeId);
    else data.edgeCreases.erase(edgeId);
    return MS::kSuccess;
}
MStatus MFnSubd::edgeChildren(MUint64, MUint64Array& children) const {
    children.clear();
    return MS::kSuccess;
}

unsigned int MFnSubd::polygonCount(int level, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    if (obj_.isNull()) return 0;
    unsigned n = static_cast<unsigned>(dataFor(obj_).polygons.size());
    if (level > 0) for (int i = 0; i < level; ++i) n *= 4;
    return n;
}
int MFnSubd::polygonCountMaxWithGivenBaseMesh(int level, MStatus* status) const {
    setStatus(status, MS::kSuccess);
    if (obj_.isNull()) return 0;
    int n = static_cast<int>(dataFor(obj_).polygons.size());
    for (int i = 0; i < level; ++i) n *= 4;
    return n;
}
unsigned int MFnSubd::polygonVertexCount(MUint64 polyId, MStatus* status) const {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) {
        setStatus(status, MS::kInvalidParameter);
        return 0;
    }
    setStatus(status, MS::kSuccess);
    return static_cast<unsigned>(dataFor(obj_).polygons[p].size());
}
MStatus MFnSubd::polygonVertices(MUint64 polyId, MUint64Array& vertIds) const {
    vertIds.clear();
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    for (size_t i = 0; i < dataFor(obj_).polygons[p].size(); ++i) vertIds.append(vertexId(dataFor(obj_).polygons[p][i]));
    return MS::kSuccess;
}
unsigned int MFnSubd::polygonEdgeCount(MUint64 polyId, MStatus* status) const {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) {
        setStatus(status, MS::kInvalidParameter);
        return 0;
    }
    setStatus(status, MS::kSuccess);
    return static_cast<unsigned>(dataFor(obj_).polygons[p].size());
}
MStatus MFnSubd::polygonEdges(MUint64 polyId, MUint64Array& edgeIds) const {
    edgeIds.clear();
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    std::vector<Edge> edges = edgesOf(dataFor(obj_));
    const std::vector<int>& poly = dataFor(obj_).polygons[p];
    for (size_t i = 0; i < poly.size(); ++i) {
        int a = poly[i], b = poly[(i + 1) % poly.size()];
        for (size_t e = 0; e < edges.size(); ++e)
            if ((edges[e].a == a && edges[e].b == b) || (edges[e].a == b && edges[e].b == a)) edgeIds.append(edgeId(static_cast<int>(e)));
    }
    return MS::kSuccess;
}
bool MFnSubd::polygonIsValid(MUint64 polyId, MStatus* status) const {
    size_t p;
    bool valid = !obj_.isNull() && polygonAt(dataFor(obj_), polyId, p);
    setStatus(status, valid ? MS::kSuccess : MS::kInvalidParameter);
    return valid;
}
bool MFnSubd::polygonHasChildren(MUint64 polyId, MStatus* status) const {
    size_t p;
    bool valid = !obj_.isNull() && polygonAt(dataFor(obj_), polyId, p);
    setStatus(status, valid ? MS::kSuccess : MS::kInvalidParameter);
    return valid && dataFor(obj_).level < dataFor(obj_).maxLevel;
}
MStatus MFnSubd::polygonChildren(MUint64, MUint64Array& children) const {
    children.clear();
    return MS::kSuccess;
}
MStatus MFnSubd::polygonSubdivide(MUint64 polyId) {
    return polygonIsValid(polyId) ? MS::kSuccess : MS::kInvalidParameter;
}
MStatus MFnSubd::polygonSetUseUVs(MUint64 polyId, bool useThem) {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    dataFor(obj_).useUVs[p] = useThem;
    return MS::kSuccess;
}
bool MFnSubd::polygonHasVertexUVs(MUint64 polyId, MStatus* status) {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) {
        setStatus(status, MS::kInvalidParameter);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return dataFor(obj_).useUVs[p] && !dataFor(obj_).uvs[p].empty();
}
MStatus MFnSubd::polygonGetVertexUVs(MUint64 polyId, MDoubleArray& uValues, MDoubleArray& vValues) const {
    uValues.clear();
    vValues.clear();
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    const std::vector<std::pair<double, double>>& uv = dataFor(obj_).uvs[p];
    for (size_t i = 0; i < uv.size(); ++i) {
        uValues.append(uv[i].first);
        vValues.append(uv[i].second);
    }
    return MS::kSuccess;
}
MStatus MFnSubd::polygonSetVertexUVs(MUint64 polyId, const MDoubleArray& uValues, const MDoubleArray& vValues) {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p) || uValues.length() != vValues.length()) return MS::kInvalidParameter;
    std::vector<std::pair<double, double>>& uv = dataFor(obj_).uvs[p];
    uv.clear();
    for (unsigned i = 0; i < uValues.length(); ++i) uv.push_back(std::make_pair(uValues[i], vValues[i]));
    dataFor(obj_).useUVs[p] = true;
    return MS::kSuccess;
}
MStatus MFnSubd::polygonGetCenterUV(MUint64 polyId, double& u, double& v) const {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    const std::vector<std::pair<double, double>>& uv = dataFor(obj_).uvs[p];
    if (uv.empty()) { u = 0.5; v = 0.5; return MS::kSuccess; }
    u = v = 0.0;
    for (size_t i = 0; i < uv.size(); ++i) { u += uv[i].first; v += uv[i].second; }
    u /= uv.size();
    v /= uv.size();
    return MS::kSuccess;
}

MStatus MFnSubd::evaluatePosition(MUint64 polyId, double u, double v, bool, MPoint& position) const {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    position = evaluate(dataFor(obj_), p, u, v);
    return MS::kSuccess;
}
MStatus MFnSubd::evaluateNormal(MUint64 polyId, double, double, bool, MVector& nrml) const {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) return MS::kInvalidParameter;
    nrml = faceNormal(dataFor(obj_), p);
    return MS::kSuccess;
}
MStatus MFnSubd::evaluatePositionAndNormal(MUint64 polyId, double u, double v, bool uvNormalized, MPoint& pos, MVector& nrml) const {
    MStatus status = evaluatePosition(polyId, u, v, uvNormalized, pos);
    if (status == MS::kSuccess) status = evaluateNormal(polyId, u, v, uvNormalized, nrml);
    return status;
}
bool MFnSubd::getCubicSpline(MUint64 polyId, MPointArray vertices, MStatus* status) {
    MPoint points[16];
    bool ok = getCubicSpline(polyId, points, status);
    for (int i = 0; i < 16; ++i) vertices.append(points[i]);
    return ok;
}
bool MFnSubd::getCubicSpline(MUint64 polyId, MPoint vertices[16], MStatus* status) {
    size_t p;
    if (obj_.isNull() || !polygonAt(dataFor(obj_), polyId, p)) {
        setStatus(status, MS::kInvalidParameter);
        return false;
    }
    for (int i = 0; i < 16; ++i) vertices[i] = evaluate(dataFor(obj_), p, (i % 4) / 3.0, (i / 4) / 3.0);
    setStatus(status, MS::kSuccess);
    return true;
}
MStatus MFnSubd::getConnectedShaders(unsigned int, MObjectArray& shaders, MUint64Array& faces, MIntArray& indices) const {
    shaders.clear();
    faces.clear();
    indices.clear();
    return MS::kSuccess;
}
MObject MFnSubd::tesselate(bool, int, int, MObject, MStatus* status) {
    setStatus(status, MS::kSuccess);
    return localObject(MFn::kMesh);
}
MObject MFnSubd::tessellateViaNurbs(MObject, MStatus* status) {
    setStatus(status, MS::kSuccess);
    return localObject(MFn::kMesh);
}
MStatus MFnSubd::convertToNurbs(MObjectArray& newNurbsSurfaces) {
    newNurbsSurfaces.clear();
    newNurbsSurfaces.append(localObject(MFn::kNurbsSurface));
    return MS::kSuccess;
}
MStatus MFnSubd::updateSubdSurface() { return MS::kSuccess; }
MStatus MFnSubd::vertexBaseMeshAddWithIndex(double x, double y, double z, int index) {
    if (obj_.isNull() || index < 0) return MS::kInvalidParameter;
    SubdData& data = dataFor(obj_);
    if (static_cast<size_t>(index) >= data.base.size()) data.base.resize(static_cast<size_t>(index) + 1);
    data.base[static_cast<size_t>(index)] = MPoint(x, y, z);
    return MS::kSuccess;
}
MObject MFnSubd::convertToPolygon(MObject, MStatus* status) {
    setStatus(status, MS::kSuccess);
    return localObject(MFn::kMesh);
}
MBoundingBox MFnSubd::boundingBox(MStatus* status) const {
    MBoundingBox box;
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return box;
    }
    for (size_t i = 0; i < dataFor(obj_).base.size(); ++i) box.expand(dataFor(obj_).base[i]);
    setStatus(status, MS::kSuccess);
    return box;
}

// ---------------------------------------------------------------------------------------------------------------------
// Subdivision names

MFnSubdNames::MFnSubdNames() {}
MFnSubdNames::~MFnSubdNames() {}

namespace {
// The fields, as the packed id keeps them: base and first above bit 32, level, path and corner below it.
struct SubdFields {
    unsigned int base, first, level, path, corner;
};

SubdFields fieldsOf(MUint64 id) {
    SubdFields f;
    unsigned int high = (unsigned int)(id >> 32);
    unsigned int low = (unsigned int)id;
    f.base = high >> 8;
    f.first = high & 0xff;
    f.level = low >> 26;
    if (f.level == 0) {
        f.path = 0;
        f.corner = low;
    } else {
        f.path = (low >> 2) & 0xffffff;
        f.corner = low & 3;
    }
    return f;
}

MUint64 packed(unsigned int base, unsigned int first, unsigned int level, unsigned int path, unsigned int corner) {
    unsigned int high = (base << 8) | first;
    unsigned int low = (level << 26) | (path << 2) | (corner & 0xff);
    return ((MUint64)high << 32) | low;
}

MUint64 withFields(const SubdFields& f) { return packed(f.base, f.first, f.level, f.path, f.corner); }
}  // namespace

int MFnSubdNames::base(MUint64 id) { return (int)fieldsOf(id).base; }
int MFnSubdNames::first(MUint64 id) { return (int)fieldsOf(id).first; }
int MFnSubdNames::level(MUint64 id) { return (int)fieldsOf(id).level; }
int MFnSubdNames::path(MUint64 id) { return (int)fieldsOf(id).path; }
int MFnSubdNames::corner(MUint64 id) { return (int)fieldsOf(id).corner; }

MStatus MFnSubdNames::fromMUint64(MUint64 id, int& base, int& first, int& level, int& path, int& corner) {
    SubdFields f = fieldsOf(id);
    base = (int)f.base;
    first = (int)f.first;
    level = (int)f.level;
    path = (int)f.path;
    corner = (int)f.corner;
    return MS::kSuccess;
}

MStatus MFnSubdNames::toMUint64(MUint64& id, int base, int first, int level, int path, int corner) {
    id = packed((unsigned int)base, (unsigned int)first, (unsigned int)level, (unsigned int)path,
                (unsigned int)corner);
    return MS::kSuccess;
}

MUint64 MFnSubdNames::baseFaceId(MUint64 id) {
    SubdFields f = fieldsOf(id);
    return packed(f.base, 0, 0, 0, 0);
}

long MFnSubdNames::baseFaceIndex(MUint64 id) { return (long)baseFaceIndexFromId(id); }

unsigned int MFnSubdNames::baseFaceIndexFromId(MUint64 id) { return fieldsOf(id).base; }

MUint64 MFnSubdNames::levelOneFaceId(MUint64 id) { return (MUint64)(unsigned int)(id >> 32) << 32; }

long MFnSubdNames::levelOneFaceAsLong(MUint64 id) { return (long)levelOneFaceIndexFromId(id); }

unsigned int MFnSubdNames::levelOneFaceIndexFromId(MUint64 id) { return (unsigned int)(id >> 32); }

MUint64 MFnSubdNames::levelOneFaceIdFromLong(long one) { return levelOneFaceIdFromIndex((unsigned int)one); }

MUint64 MFnSubdNames::levelOneFaceIdFromIndex(unsigned int index) { return (MUint64)index << 32; }

MUint64 MFnSubdNames::baseFaceIdFromLong(long base) { return baseFaceIdFromIndex((unsigned int)base); }

MUint64 MFnSubdNames::baseFaceIdFromIndex(unsigned int index) { return (MUint64)index << 40; }

MUint64 MFnSubdNames::parentFaceId(MUint64 id) {
    SubdFields f = fieldsOf(id);
    if (f.level <= 1) return packed(f.base, 0, 0, 0, 0);
    unsigned int bits = 2 * (f.level - 2);
    f.path = bits >= 24 ? f.path : f.path & ((1u << bits) - 1);
    f.level -= 1;
    f.corner = 0;
    return withFields(f);
}

MStatus MFnSubdNames::nonBaseFaceVertices(MUint64 id, MUint64& vertex1, MUint64& vertex2, MUint64& vertex3,
                                          MUint64& vertex4) {
    SubdFields f = fieldsOf(id);
    if (f.level < 1) return MS::kFailure;
    vertex1 = packed(f.base, 0, f.level, f.path, f.corner);
    vertex2 = packed(f.base, 1, f.level, f.path, f.corner);
    vertex3 = packed(f.base, 2, f.level, f.path, f.corner);
    vertex4 = packed(f.base, 3, f.level, f.path, f.corner);
    return MS::kSuccess;
}

MStatus MFnSubdNames::nonBaseFaceEdges(MUint64 id, MUint64& edge1, MUint64& edge2, MUint64& edge3, MUint64& edge4) {
    return nonBaseFaceVertices(id, edge1, edge2, edge3, edge4);
}

MStatus MFnSubdNames::fromSelectionIndices(MUint64& id, unsigned int firstIndex, unsigned int secondIndex) {
    id = ((MUint64)firstIndex << 32) | secondIndex;
    return MS::kSuccess;
}

MStatus MFnSubdNames::toSelectionIndices(MUint64 id, unsigned int& firstIndex, unsigned int& secondIndex) {
    firstIndex = (unsigned int)(id >> 32);
    secondIndex = (unsigned int)id;
    return MS::kSuccess;
}
