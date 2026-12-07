// MFnNurbsSurface and the trim boundary array: a surface the kit owns, its parameter-space queries and the host's
// surface data made readable through the same code.

#include "internal.h"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <map>

using namespace az;

namespace az {

struct SurfaceTrim {
    bool flip = false;
    std::vector<MObject> edges;
    std::vector<std::vector<std::pair<double, double> > > loops;
};

struct SurfaceData {
    bool owned = true;
    int degreeU = 3;
    int degreeV = 3;
    int formU = 1;  // kOpen
    int formV = 1;
    int nu = 0;
    int nv = 0;
    std::vector<MPoint> cvs;  // u-major: all v for the first u, then the next
    std::vector<double> knotsU;
    std::vector<double> knotsV;
    std::vector<SurfaceTrim> trims;
    std::vector<std::pair<double, double> > projected;
    std::vector<std::pair<float, float> > uvs;
    std::vector<int> patchUVCounts;
    std::vector<int> patchUVs;
    bool uvInitialized = false;
};

}  // namespace az

namespace {

int findSpan(const std::vector<double>& knots, int degree, int lastCv, double u) {
    if (u <= knots[degree]) return degree;
    if (u >= knots[lastCv + 1]) return lastCv;
    int low = degree, high = lastCv + 1, mid = (low + high) / 2;
    while (u < knots[mid] || u >= knots[mid + 1]) {
        if (u < knots[mid])
            high = mid;
        else
            low = mid;
        mid = (low + high) / 2;
    }
    return mid;
}

void basis(const std::vector<double>& knots, int degree, int span, double u, std::vector<double>& N) {
    N.assign(degree + 1, 0.0);
    std::vector<double> left(degree + 1, 0.0), right(degree + 1, 0.0);
    N[0] = 1.0;
    for (int j = 1; j <= degree; ++j) {
        left[j] = u - knots[span + 1 - j];
        right[j] = knots[span + j] - u;
        double saved = 0.0;
        for (int r = 0; r < j; ++r) {
            double denom = right[r + 1] + left[j - r];
            double temp = denom != 0.0 ? N[r] / denom : 0.0;
            N[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        N[j] = saved;
    }
}

void basisDerivatives(const std::vector<double>& knots, int degree, int span, double u, std::vector<double>& N,
                      std::vector<double>& dN) {
    N.assign(degree + 1, 0.0);
    dN.assign(degree + 1, 0.0);
    std::vector<double> left(degree + 1, 0.0), right(degree + 1, 0.0);
    N[0] = 1.0;
    for (int j = 1; j <= degree; ++j) {
        left[j] = u - knots[span + 1 - j];
        right[j] = knots[span + j] - u;
        double saved = 0.0;
        for (int r = 0; r < j; ++r) {
            double denom = right[r + 1] + left[j - r];
            double temp = denom != 0.0 ? N[r] / denom : 0.0;
            N[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        N[j] = saved;
    }
    for (int r = 0; r <= degree; ++r) {
        double sum = 0.0;
        if (r < degree) {
            double denom = knots[span + r + 1] - knots[span - degree + r + 1];
            if (denom != 0.0) sum += N[r + 1] * degree / denom;
        }
        if (r > 0) {
            double denom = knots[span + r] - knots[span - degree + r];
            if (denom != 0.0) sum -= N[r - 1] * degree / denom;
        }
        dN[r] = sum;
    }
}

double spanStart(const SurfaceData& d, int axis) {
    const std::vector<double>& k = axis == 0 ? d.knotsU : d.knotsV;
    int degree = axis == 0 ? d.degreeU : d.degreeV;
    if (k.empty() || degree <= 0 || (size_t)degree >= k.size()) return 0.0;
    return k[degree];
}

double spanEnd(const SurfaceData& d, int axis) {
    const std::vector<double>& k = axis == 0 ? d.knotsU : d.knotsV;
    int n = axis == 0 ? d.nu : d.nv;
    return k.empty() || (size_t)n >= k.size() ? 1.0 : k[n];
}

int spanCount(const SurfaceData& d, int axis) {
    const std::vector<double>& k = axis == 0 ? d.knotsU : d.knotsV;
    double start = spanStart(d, axis), end = spanEnd(d, axis);
    int count = 0;
    for (size_t i = 0; i + 1 < k.size(); ++i)
        if (k[i] >= start - 1.0e-12 && k[i + 1] <= end + 1.0e-12 && k[i + 1] - k[i] > 1.0e-12) ++count;
    return count > 0 ? count : 1;
}

int patchesIn(const SurfaceData& d, int axis) { return spanCount(d, axis); }

void evalHomogeneous(const SurfaceData& d, double u, double v, MPoint& out) {
    if (d.cvs.empty() || d.nu < 1 || d.nv < 1) {
        out = MPoint();
        return;
    }
    u = std::min(std::max(u, spanStart(d, 0)), spanEnd(d, 0));
    v = std::min(std::max(v, spanStart(d, 1)), spanEnd(d, 1));
    int su = findSpan(d.knotsU, d.degreeU, d.nu - 1, u);
    int sv = findSpan(d.knotsV, d.degreeV, d.nv - 1, v);
    std::vector<double> Nu, Nv;
    basis(d.knotsU, d.degreeU, su, u, Nu);
    basis(d.knotsV, d.degreeV, sv, v, Nv);
    MPoint total(0, 0, 0, 0);
    for (int i = 0; i <= d.degreeU; ++i) {
        int ui = su - d.degreeU + i;
        if (ui < 0 || ui >= d.nu) continue;
        for (int j = 0; j <= d.degreeV; ++j) {
            int vj = sv - d.degreeV + j;
            if (vj < 0 || vj >= d.nv) continue;
            const MPoint& p = d.cvs[(size_t)ui * d.nv + vj];
            double w = Nu[i] * Nv[j] * p.w;
            total.x += w * p.x;
            total.y += w * p.y;
            total.z += w * p.z;
            total.w += Nu[i] * Nv[j] * p.w;
        }
    }
    out = total;
}

MPoint evalPoint(const SurfaceData& d, double u, double v) {
    MPoint h;
    evalHomogeneous(d, u, v, h);
    if (std::fabs(h.w) > 1.0e-12) return MPoint(h.x / h.w, h.y / h.w, h.z / h.w, 1.0);
    return MPoint(h.x, h.y, h.z, 1.0);
}

void evalDerivatives(const SurfaceData& d, double u, double v, MPoint& point, MVector& du, MVector& dv) {
    point = evalPoint(d, u, v);
    if (d.cvs.empty()) {
        du = MVector();
        dv = MVector();
        return;
    }
    u = std::min(std::max(u, spanStart(d, 0)), spanEnd(d, 0));
    v = std::min(std::max(v, spanStart(d, 1)), spanEnd(d, 1));
    int su = findSpan(d.knotsU, d.degreeU, d.nu - 1, u);
    int sv = findSpan(d.knotsV, d.degreeV, d.nv - 1, v);
    std::vector<double> Nu, dNu, Nv, dNv;
    basisDerivatives(d.knotsU, d.degreeU, su, u, Nu, dNu);
    basisDerivatives(d.knotsV, d.degreeV, sv, v, Nv, dNv);
    MPoint S(0, 0, 0, 0), dU(0, 0, 0, 0), dV(0, 0, 0, 0);
    double w = 0.0, dwU = 0.0, dwV = 0.0;
    for (int i = 0; i <= d.degreeU; ++i) {
        int ui = su - d.degreeU + i;
        if (ui < 0 || ui >= d.nu) continue;
        for (int j = 0; j <= d.degreeV; ++j) {
            int vj = sv - d.degreeV + j;
            if (vj < 0 || vj >= d.nv) continue;
            const MPoint& p = d.cvs[(size_t)ui * d.nv + vj];
            double b = Nu[i] * Nv[j];
            double bu = dNu[i] * Nv[j];
            double bv = Nu[i] * dNv[j];
            S.x += b * p.w * p.x;
            S.y += b * p.w * p.y;
            S.z += b * p.w * p.z;
            w += b * p.w;
            dU.x += bu * p.w * p.x;
            dU.y += bu * p.w * p.y;
            dU.z += bu * p.w * p.z;
            dV.x += bv * p.w * p.x;
            dV.y += bv * p.w * p.y;
            dV.z += bv * p.w * p.z;
            dwU += bu * p.w;
            dwV += bv * p.w;
        }
    }
    if (std::fabs(w) < 1.0e-12) {
        du = MVector();
        dv = MVector();
        return;
    }
    point = MPoint(S.x / w, S.y / w, S.z / w, 1.0);
    du = MVector((dU.x - dwU * point.x) / w, (dU.y - dwU * point.y) / w, (dU.z - dwU * point.z) / w);
    dv = MVector((dV.x - dwV * point.x) / w, (dV.y - dwV * point.y) / w, (dV.z - dwV * point.z) / w);
}

MObject makeSurfaceObject(const SurfaceData& data, MFn::Type type = MFn::kNurbsSurfaceData) {
    std::shared_ptr<ObjectData> o = std::make_shared<ObjectData>();
    o->type = type;
    o->surface = std::make_shared<SurfaceData>(data);
    return MObject(o);
}

bool readHostSurface(const MObject& object, SurfaceData& out, MStatus* status) {
    int64_t shape = nodeOf(object);
    if (shape < 0) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    Json args = Json::object();
    args.set("id", shape);
    MStatus local;
    Json data = query("surface.data", args, &local);
    if (!local) {
        if (status) *status = local;
        return false;
    }
    out.owned = false;
    out.degreeU = (int)data["degreeU"].integer();
    out.degreeV = (int)data["degreeV"].integer();
    out.formU = (int)data["formU"].integer();
    out.formV = (int)data["formV"].integer();
    out.nu = (int)data["numU"].integer();
    out.nv = (int)data["numV"].integer();
    std::vector<double> cvs = numbers(data["cvs"]);
    out.cvs.clear();
    for (size_t i = 0; i + 2 < cvs.size(); i += 3) out.cvs.push_back(MPoint(cvs[i], cvs[i + 1], cvs[i + 2], 1.0));
    out.knotsU = numbers(data["knotsU"]);
    out.knotsV = numbers(data["knotsV"]);
    // The host stores a clamped knot vector one short at each end; the evaluator below uses the
    // standard full length, so duplicate the end knots when the short form arrives.
    if ((int)out.knotsU.size() == out.nu + out.degreeU - 1 && !out.knotsU.empty()) {
        out.knotsU.insert(out.knotsU.begin(), out.knotsU.front());
        out.knotsU.push_back(out.knotsU.back());
    }
    if ((int)out.knotsV.size() == out.nv + out.degreeV - 1 && !out.knotsV.empty()) {
        out.knotsV.insert(out.knotsV.begin(), out.knotsV.front());
        out.knotsV.push_back(out.knotsV.back());
    }
    out.trims.clear();
    if (data["trimmed"].truth()) {
        // The host reports that a surface is trimmed but not the boundary curves; the kit keeps that fact only.
        SurfaceTrim trim;
        trim.flip = false;
        out.trims.push_back(trim);
    }
    if (status) *status = MS::kSuccess;
    return true;
}

bool worldMatrix(const MObject& object, MSpace::Space space, MMatrix& out) {
    if (space != MSpace::kWorld) return false;
    int64_t shape = nodeOf(object);
    if (shape < 0) return false;
    out = MDagPath::azOf(shape).inclusiveMatrix();
    return true;
}

std::vector<std::pair<double, double> > sampleBoundary(const MObject& edge, int samples) {
    std::vector<std::pair<double, double> > loop;
    if (edge.isNull() || samples < 2) return loop;
    MFnNurbsCurve curve(edge);
    MStatus status;
    double start = 0.0, end = 1.0;
    if (!curve.getKnotDomain(start, end)) return loop;
    for (int i = 0; i < samples; ++i) {
        double t = start + (end - start) * i / (samples - 1);
        MPoint p;
        if (curve.getPointAtParam(t, p, MSpace::kObject)) loop.push_back(std::make_pair(p.x, p.y));
    }
    return loop;
}

bool pointInLoop(double u, double v, const std::vector<std::pair<double, double> >& loop) {
    bool inside = false;
    if (loop.size() < 3) return false;
    for (size_t i = 0, j = loop.size() - 1; i < loop.size(); j = i++) {
        double ui = loop[i].first, vi = loop[i].second;
        double uj = loop[j].first, vj = loop[j].second;
        bool crosses = ((vi > v) != (vj > v)) && (u < (uj - ui) * (v - vi) / (vj - vi) + ui);
        if (crosses) inside = !inside;
    }
    return inside;
}

bool inTrimmedRegion(const SurfaceData& d, double u, double v) {
    if (d.trims.empty()) return true;
    for (size_t r = 0; r < d.trims.size(); ++r) {
        const SurfaceTrim& trim = d.trims[r];
        if (trim.loops.empty()) continue;
        bool inside = pointInLoop(u, v, trim.loops[0]);
        for (size_t i = 1; i < trim.loops.size(); ++i)
            if (pointInLoop(u, v, trim.loops[i])) inside = false;
        if (inside) return true;
    }
    return false;
}

void initUVs(SurfaceData& d) {
    if (d.uvInitialized) return;
    d.uvInitialized = true;
    int su = patchesIn(d, 0), sv = patchesIn(d, 1);
    for (int j = 0; j <= sv; ++j)
        for (int i = 0; i <= su; ++i) d.uvs.push_back(std::make_pair((float)i / su, (float)j / sv));
    d.patchUVCounts.assign((size_t)su * sv, 4);
    d.patchUVs.clear();
    for (int j = 0; j < sv; ++j)
        for (int i = 0; i < su; ++i) {
            d.patchUVs.push_back(i + j * (su + 1));
            d.patchUVs.push_back(i + 1 + j * (su + 1));
            d.patchUVs.push_back(i + 1 + (j + 1) * (su + 1));
            d.patchUVs.push_back(i + (j + 1) * (su + 1));
        }
}

size_t patchOffset(const SurfaceData& d, int patch) {
    size_t offset = 0;
    for (int i = 0; i < patch && i < (int)d.patchUVCounts.size(); ++i) offset += d.patchUVCounts[i];
    return offset;
}

bool localOnly(const az::SurfaceData* local, MStatus* status) {
    if (local) return true;
    if (status) *status = MS::kFailure;
    return false;
}

struct Hit {
    double t;
    double u;
    double v;
    MPoint point;
};

bool rayTriangle(const MPoint& origin, const MVector& direction, const MPoint& a, const MPoint& b, const MPoint& c,
                 double& t, double& bu, double& bv) {
    MVector e1(b - a), e2(c - a);
    MVector p = direction ^ e2;
    double det = e1 * p;
    if (std::fabs(det) < 1.0e-14) return false;
    double inv = 1.0 / det;
    MVector s(origin - a);
    bu = (s * p) * inv;
    if (bu < -1.0e-9 || bu > 1.0 + 1.0e-9) return false;
    MVector q = s ^ e1;
    bv = (direction * q) * inv;
    if (bv < -1.0e-9 || bu + bv > 1.0 + 1.0e-9) return false;
    t = (e2 * q) * inv;
    return true;
}

int sampleSteps(const SurfaceData& d, int axis) {
    int count = spanCount(d, axis) * 6;
    return std::max(6, std::min(120, count));
}

}  // namespace

// ---------------------------------------------------------------------------------------------------------------------
// MTrimBoundaryArray

MTrimBoundaryArray::MTrimBoundaryArray() {}
MTrimBoundaryArray::MTrimBoundaryArray(const MTrimBoundaryArray& other) : boundaries_(other.boundaries_) {}
MTrimBoundaryArray::~MTrimBoundaryArray() {}
MStatus MTrimBoundaryArray::reserve(unsigned int length) {
    boundaries_.reserve(length);
    return MS::kSuccess;
}
unsigned int MTrimBoundaryArray::length() const { return (unsigned int)boundaries_.size(); }
unsigned int MTrimBoundaryArray::size() const { return length(); }
const MObjectArray& MTrimBoundaryArray::operator[](unsigned int index) const { return boundaries_[index]; }
const MObjectArray& MTrimBoundaryArray::get(unsigned int index) const { return boundaries_[index]; }
MStatus MTrimBoundaryArray::set(const MObjectArray& boundary, unsigned int index) {
    if (index >= boundaries_.size()) return MS::kInvalidParameter;
    boundaries_[index] = boundary;
    return MS::kSuccess;
}
MStatus MTrimBoundaryArray::insert(const MObjectArray& boundary, unsigned int index) {
    if (index > boundaries_.size()) return MS::kInvalidParameter;
    boundaries_.insert(boundaries_.begin() + index, boundary);
    return MS::kSuccess;
}
MStatus MTrimBoundaryArray::append(const MObjectArray& boundary) {
    boundaries_.push_back(boundary);
    return MS::kSuccess;
}
MStatus MTrimBoundaryArray::remove(unsigned int index) {
    if (index >= boundaries_.size()) return MS::kInvalidParameter;
    boundaries_.erase(boundaries_.begin() + index);
    return MS::kSuccess;
}
MStatus MTrimBoundaryArray::clear() {
    boundaries_.clear();
    return MS::kSuccess;
}
MObject MTrimBoundaryArray::getMergedBoundary(unsigned int index, MStatus* status) const {
    if (index >= boundaries_.size()) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    const MObjectArray& boundary = boundaries_[index];
    if (boundary.length() == 0) {
        if (status) *status = MS::kFailure;
        return MObject();
    }
    if (boundary.length() == 1) {
        if (status) *status = MS::kSuccess;
        return boundary[0];
    }
    MPointArray points;
    for (unsigned int e = 0; e < boundary.length(); ++e) {
        MFnNurbsCurve curve(boundary[e]);
        MPointArray cvs;
        if (!curve.getCVs(cvs)) continue;
        for (unsigned int i = 0; i < cvs.length(); ++i) {
            if (points.length() > 0 && points[points.length() - 1].distanceTo(cvs[i]) < 1.0e-9) continue;
            points.append(cvs[i]);
        }
    }
    if (points.length() < 2) {
        if (status) *status = MS::kFailure;
        return MObject();
    }
    MDoubleArray knots;
    for (unsigned int i = 0; i < points.length() + 2; ++i) knots.append((double)i / (points.length() + 1));
    MFnNurbsCurve maker;
    MObject merged = maker.create(points, knots, 1, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, status);
    return merged;
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnNurbsSurface

MFnNurbsSurface::MFnNurbsSurface() {}
MFnNurbsSurface::MFnNurbsSurface(MObject& object, MStatus* status) : MFnNurbsSurface(static_cast<const MObject&>(object), status) {}
MFnNurbsSurface::MFnNurbsSurface(const MObject& object, MStatus* status) {
    obj_ = object;
    bool local = object.azData() && object.azData()->surface;
    int64_t id = nodeOf(object);
    bool shape = id >= 0 && nodeHasFn(id, MFn::kNurbsSurface);
    if (status) *status = local || shape ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnNurbsSurface::MFnNurbsSurface(const MDagPath& path, MStatus* status) {
    MDagPath shape = path;
    if (!shape.hasFn(MFn::kNurbsSurface)) shape.extendToShape();
    *this = MFnNurbsSurface(shape.node(), status);
}
MFnNurbsSurface::~MFnNurbsSurface() {}
MFn::Type MFnNurbsSurface::type() const { return MFn::kNurbsSurface; }
az::SurfaceData* MFnNurbsSurface::azLocal() const {
    return (obj_.azData() && obj_.azData()->surface) ? obj_.azData()->surface.get() : 0;
}
bool MFnNurbsSurface::azRead(az::SurfaceData& out, MStatus* status) const {
    if (const az::SurfaceData* local = azLocal()) {
        out = *local;
        if (status) *status = MS::kSuccess;
        return true;
    }
    return readHostSurface(obj_, out, status);
}

MObject MFnNurbsSurface::create(const MPointArray& controlVertices, const MDoubleArray& uKnotSequences,
                                const MDoubleArray& vKnotSequences, unsigned int degreeInU, unsigned int degreeInV,
                                Form formU, Form formV, bool createRational, MObject, MStatus* status) {
    if (degreeInU < 1 || degreeInV < 1 || formU == kInvalid || formU >= kLast || formV == kInvalid || formV >= kLast) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    int nu = (int)uKnotSequences.length() - (int)degreeInU - 1;
    int nv = (int)vKnotSequences.length() - (int)degreeInV - 1;
    if (nu <= (int)degreeInU || nv <= (int)degreeInV || controlVertices.length() != (unsigned int)(nu * nv)) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    az::SurfaceData data;
    data.degreeU = (int)degreeInU;
    data.degreeV = (int)degreeInV;
    data.formU = (int)formU - (int)kOpen;
    data.formV = (int)formV - (int)kOpen;
    data.nu = nu;
    data.nv = nv;
    for (unsigned int i = 0; i < uKnotSequences.length(); ++i) data.knotsU.push_back(uKnotSequences[i]);
    for (unsigned int i = 0; i < vKnotSequences.length(); ++i) data.knotsV.push_back(vKnotSequences[i]);
    for (unsigned int i = 0; i < controlVertices.length(); ++i) {
        MPoint p = controlVertices[i];
        if (!createRational || p.w == 0.0) p.w = 1.0;
        data.cvs.push_back(p);
    }
    if (status) *status = MS::kSuccess;
    return makeSurfaceObject(data);
}
MObject MFnNurbsSurface::copy(const MObject& source, MObject, MStatus* status) {
    MFnNurbsSurface other(source, status);
    if (status && !*status) return MObject();
    az::SurfaceData data;
    if (!other.azRead(data, status)) return MObject();
    data.owned = true;
    return makeSurfaceObject(data);
}
MObject MFnNurbsSurface::getDataObject() const {
    MStatus status;
    az::SurfaceData data;
    if (!azRead(data, &status)) return MObject();
    data.owned = true;
    return makeSurfaceObject(data);
}
MObject MFnNurbsSurface::cv(unsigned int indexU, unsigned int indexV, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return MObject();
    if (indexU >= (unsigned int)data.nu || indexV >= (unsigned int)data.nv) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kSurfaceCVComponent;
    d->ids.push_back((int)(indexU * data.nv + indexV));
    if (status) *status = MS::kSuccess;
    return MObject(d);
}
MObject MFnNurbsSurface::cvsInU(unsigned int startIndex, unsigned int endIndex, unsigned int rowIndex, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return MObject();
    if (startIndex > endIndex || endIndex >= (unsigned int)data.nu || rowIndex >= (unsigned int)data.nv) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kSurfaceCVComponent;
    for (unsigned int u = startIndex; u <= endIndex; ++u) d->ids.push_back((int)(u * data.nv + rowIndex));
    if (status) *status = MS::kSuccess;
    return MObject(d);
}
MObject MFnNurbsSurface::cvsInV(unsigned int startIndex, unsigned int endIndex, unsigned int rowIndex, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return MObject();
    if (startIndex > endIndex || endIndex >= (unsigned int)data.nv || rowIndex >= (unsigned int)data.nu) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kSurfaceCVComponent;
    for (unsigned int v = startIndex; v <= endIndex; ++v) d->ids.push_back((int)(rowIndex * data.nv + v));
    if (status) *status = MS::kSuccess;
    return MObject(d);
}
MStatus MFnNurbsSurface::getCVs(MPointArray& array, MSpace::Space space) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    MMatrix world;
    bool toWorld = worldMatrix(obj_, space, world);
    array.clear();
    for (size_t i = 0; i < data.cvs.size(); ++i) array.append(toWorld ? data.cvs[i] * world : data.cvs[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setCVs(const MPointArray& array, MSpace::Space space) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (array.length() != (unsigned int)(data->nu * data->nv)) return MS::kInvalidParameter;
    MMatrix world;
    bool fromWorld = worldMatrix(obj_, space, world);
    MMatrix inverse;
    if (fromWorld) inverse = world.inverse();
    for (unsigned int i = 0; i < array.length(); ++i) data->cvs[i] = fromWorld ? array[i] * inverse : array[i];
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getCV(unsigned int indexU, unsigned int indexV, MPoint& pnt, MSpace::Space space) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    if (indexU >= (unsigned int)data.nu || indexV >= (unsigned int)data.nv) return MS::kInvalidParameter;
    pnt = data.cvs[(size_t)indexU * data.nv + indexV];
    MMatrix world;
    if (worldMatrix(obj_, space, world)) pnt = pnt * world;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setCV(unsigned int indexU, unsigned int indexV, MPoint& pnt, MSpace::Space space) const {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (indexU >= (unsigned int)data->nu || indexV >= (unsigned int)data->nv) return MS::kInvalidParameter;
    MMatrix world;
    MPoint local = pnt;
    if (worldMatrix(obj_, space, world)) local = pnt * world.inverse();
    data->cvs[(size_t)indexU * data->nv + indexV] = local;
    return MS::kSuccess;
}
MFnNurbsSurface::Form MFnNurbsSurface::formInU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return kInvalid;
    if (status) *status = MS::kSuccess;
    return data.formU == 2 ? kPeriodic : data.formU == 1 ? kClosed : kOpen;
}
MFnNurbsSurface::Form MFnNurbsSurface::formInV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return kInvalid;
    if (status) *status = MS::kSuccess;
    return data.formV == 2 ? kPeriodic : data.formV == 1 ? kClosed : kOpen;
}
bool MFnNurbsSurface::isBezier(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    if (status) *status = MS::kSuccess;
    return spanCount(data, 0) == 1 && spanCount(data, 1) == 1;
}
bool MFnNurbsSurface::isUniform(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    if (status) *status = MS::kSuccess;
    for (int axis = 0; axis < 2; ++axis) {
        const std::vector<double>& k = axis == 0 ? data.knotsU : data.knotsV;
        int degree = axis == 0 ? data.degreeU : data.degreeV;
        double start = spanStart(data, axis), end = spanEnd(data, axis);
        double step = -1.0;
        for (size_t i = degree; i + 1 < k.size(); ++i) {
            if (k[i] < start - 1.0e-12 || k[i + 1] > end + 1.0e-12) continue;
            double delta = k[i + 1] - k[i];
            if (delta <= 1.0e-12) continue;
            if (step < 0.0) step = delta;
            else if (std::fabs(delta - step) > 1.0e-9) return false;
        }
    }
    return true;
}
bool MFnNurbsSurface::isKnotU(double param, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    double start = spanStart(data, 0), end = spanEnd(data, 0);
    if (param < start || param > end) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    for (size_t i = 0; i < data.knotsU.size(); ++i)
        if (std::fabs(data.knotsU[i] - param) < 1.0e-10) return true;
    return false;
}
bool MFnNurbsSurface::isKnotV(double param, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    double start = spanStart(data, 1), end = spanEnd(data, 1);
    if (param < start || param > end) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    for (size_t i = 0; i < data.knotsV.size(); ++i)
        if (std::fabs(data.knotsV[i] - param) < 1.0e-10) return true;
    return false;
}
bool MFnNurbsSurface::isParamOnSurface(double paramU, double paramV, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    bool on = paramU >= spanStart(data, 0) && paramU <= spanEnd(data, 0) && paramV >= spanStart(data, 1) &&
              paramV <= spanEnd(data, 1);
    if (status) *status = on ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return on;
}
MStatus MFnNurbsSurface::getKnotDomain(double& startU, double& endU, double& startV, double& endV) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    startU = spanStart(data, 0);
    endU = spanEnd(data, 0);
    startV = spanStart(data, 1);
    endV = spanEnd(data, 1);
    return MS::kSuccess;
}
int MFnNurbsSurface::degreeU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return data.degreeU;
}
int MFnNurbsSurface::degreeV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return data.degreeV;
}
int MFnNurbsSurface::numSpansInU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return spanCount(data, 0);
}
int MFnNurbsSurface::numSpansInV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return spanCount(data, 1);
}
int MFnNurbsSurface::numNonZeroSpansInU(MStatus* status) const { return numSpansInU(status); }
int MFnNurbsSurface::numNonZeroSpansInV(MStatus* status) const { return numSpansInV(status); }
int MFnNurbsSurface::numCVsInU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return data.nu;
}
int MFnNurbsSurface::numCVsInV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return data.nv;
}
int MFnNurbsSurface::numKnotsInU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (int)data.knotsU.size();
}
int MFnNurbsSurface::numKnotsInV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (int)data.knotsV.size();
}
MStatus MFnNurbsSurface::getKnotsInU(MDoubleArray& array) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    array.clear();
    for (size_t i = 0; i < data.knotsU.size(); ++i) array.append(data.knotsU[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getKnotsInV(MDoubleArray& array) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    array.clear();
    for (size_t i = 0; i < data.knotsV.size(); ++i) array.append(data.knotsV[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setKnotsInU(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (startIndex > endIndex || endIndex >= data->knotsU.size() || array.length() != endIndex - startIndex + 1)
        return MS::kInvalidParameter;
    for (unsigned int i = startIndex; i <= endIndex; ++i) data->knotsU[i] = array[i - startIndex];
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setKnotsInV(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (startIndex > endIndex || endIndex >= data->knotsV.size() || array.length() != endIndex - startIndex + 1)
        return MS::kInvalidParameter;
    for (unsigned int i = startIndex; i <= endIndex; ++i) data->knotsV[i] = array[i - startIndex];
    return MS::kSuccess;
}
double MFnNurbsSurface::knotInU(unsigned int index, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0.0;
    if (index >= data.knotsU.size()) {
        if (status) *status = MS::kInvalidParameter;
        return 0.0;
    }
    if (status) *status = MS::kSuccess;
    return data.knotsU[index];
}
double MFnNurbsSurface::knotInV(unsigned int index, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0.0;
    if (index >= data.knotsV.size()) {
        if (status) *status = MS::kInvalidParameter;
        return 0.0;
    }
    if (status) *status = MS::kSuccess;
    return data.knotsV[index];
}
MStatus MFnNurbsSurface::setKnotInU(unsigned int index, double param) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (index >= data->knotsU.size()) return MS::kInvalidParameter;
    data->knotsU[index] = param;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setKnotInV(unsigned int index, double param) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (index >= data->knotsV.size()) return MS::kInvalidParameter;
    data->knotsV[index] = param;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::removeOneKnotInU(double atThisParam) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    for (size_t i = 0; i < data->knotsU.size(); ++i) {
        if (std::fabs(data->knotsU[i] - atThisParam) > 1.0e-10) continue;
        if (data->nu <= data->degreeU + 1) return MS::kFailure;
        data->knotsU.erase(data->knotsU.begin() + i);
        int row = std::min(data->nu - 1, (int)i);
        data->cvs.erase(data->cvs.begin() + (size_t)row * data->nv, data->cvs.begin() + (size_t)(row + 1) * data->nv);
        --data->nu;
        return MS::kSuccess;
    }
    return MS::kFailure;
}
MStatus MFnNurbsSurface::removeOneKnotInV(double atThisParam) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    for (size_t i = 0; i < data->knotsV.size(); ++i) {
        if (std::fabs(data->knotsV[i] - atThisParam) > 1.0e-10) continue;
        if (data->nv <= data->degreeV + 1) return MS::kFailure;
        data->knotsV.erase(data->knotsV.begin() + i);
        int column = std::min(data->nv - 1, (int)i);
        for (int u = 0; u < data->nu; ++u)
            data->cvs.erase(data->cvs.begin() + (size_t)u * data->nv + column);
        --data->nv;
        return MS::kSuccess;
    }
    return MS::kFailure;
}
MStatus MFnNurbsSurface::removeKnotInU(double atThisParam, bool removeAll) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    bool any = false;
    for (;;) {
        bool present = false;
        for (size_t i = 0; i < data->knotsU.size(); ++i)
            if (std::fabs(data->knotsU[i] - atThisParam) < 1.0e-10) present = true;
        if (!present) break;
        if (!removeOneKnotInU(atThisParam)) break;
        any = true;
        if (!removeAll) break;
    }
    return any ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MFnNurbsSurface::removeKnotInV(double atThisParam, bool removeAll) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    bool any = false;
    for (;;) {
        bool present = false;
        for (size_t i = 0; i < data->knotsV.size(); ++i)
            if (std::fabs(data->knotsV[i] - atThisParam) < 1.0e-10) present = true;
        if (!present) break;
        if (!removeOneKnotInV(atThisParam)) break;
        any = true;
        if (!removeAll) break;
    }
    return any ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MFnNurbsSurface::getPointAtParam(double paramU, double paramV, MPoint& point, MSpace::Space space) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    if (!isParamOnSurface(paramU, paramV, &status)) return status;
    point = evalPoint(data, paramU, paramV);
    MMatrix world;
    if (worldMatrix(obj_, space, world)) point = point * world;
    return MS::kSuccess;
}
MVector MFnNurbsSurface::normal(double paramU, double paramV, MSpace::Space space, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return MVector();
    MPoint p;
    MVector du, dv;
    evalDerivatives(data, paramU, paramV, p, du, dv);
    MVector normal = (du ^ dv).normal();
    MMatrix world;
    if (worldMatrix(obj_, space, world)) normal = (normal * world.inverse().transpose()).normal();
    if (status) *status = MS::kSuccess;
    return normal;
}
MStatus MFnNurbsSurface::getTangents(double paramU, double paramV, MVector& vectorInU, MVector& vectorInV,
                                     MSpace::Space space) const {
    MPoint p;
    MStatus status = getDerivativesAtParm(paramU, paramV, p, vectorInU, vectorInV, space, 0, 0, 0);
    if (!status) return status;
    vectorInU = vectorInU.normal();
    vectorInV = vectorInV.normal();
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getDerivativesAtParm(double paramU, double paramV, MPoint& pos, MVector& dU, MVector& dV,
                                              MSpace::Space space, MVector* dUU, MVector* dVV, MVector* dUV) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    evalDerivatives(data, paramU, paramV, pos, dU, dV);
    MMatrix world;
    bool toWorld = worldMatrix(obj_, space, world);
    if (toWorld) {
        pos = pos * world;
        dU = dU * world;
        dV = dV * world;
    }
    double h = 1.0e-4;
    MPoint p0;
    MVector u0, v0, u1, v1;
    if (dUU) {
        evalDerivatives(data, paramU + h, paramV, p0, u1, v0);
        evalDerivatives(data, paramU - h, paramV, p0, u0, v1);
        *dUU = (u1 - u0) / (2.0 * h);
        if (toWorld) *dUU = *dUU * world;
    }
    if (dVV) {
        evalDerivatives(data, paramU, paramV + h, p0, u0, v1);
        evalDerivatives(data, paramU, paramV - h, p0, u1, v0);
        *dVV = (v1 - v0) / (2.0 * h);
        if (toWorld) *dVV = *dVV * world;
    }
    if (dUV) {
        evalDerivatives(data, paramU, paramV + h, p0, u0, v0);
        evalDerivatives(data, paramU, paramV - h, p0, u1, v1);
        *dUV = (u0 - u1) / (2.0 * h);
        if (toWorld) *dUV = *dUV * world;
    }
    return MS::kSuccess;
}
bool MFnNurbsSurface::isFoldedOnBispan() const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return false;
    double u0 = spanStart(data, 0), u1 = spanEnd(data, 0), v0 = spanStart(data, 1), v1 = spanEnd(data, 1);
    int su = spanCount(data, 0), sv = spanCount(data, 1);
    MVector previous;
    for (int j = 0; j < sv; ++j) {
        for (int i = 0; i < su; ++i) {
            double u = u0 + (u1 - u0) * (i + 0.5) / su;
            double v = v0 + (v1 - v0) * (j + 0.5) / sv;
            MVector n = normal(u, v, MSpace::kObject, &status);
            if (previous.length() > 0.0 && n * previous < -0.01) return true;
            previous = n;
        }
    }
    return false;
}
double MFnNurbsSurface::area(double tolerance, MStatus* status) const {
    return area(MSpace::kObject, tolerance, status);
}
double MFnNurbsSurface::area(MSpace::Space space, double, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0.0;
    int su = sampleSteps(data, 0), sv = sampleSteps(data, 1);
    double u0 = spanStart(data, 0), u1 = spanEnd(data, 0), v0 = spanStart(data, 1), v1 = spanEnd(data, 1);
    MMatrix world;
    bool toWorld = worldMatrix(obj_, space, world);
    double total = 0.0;
    for (int i = 0; i < su; ++i) {
        for (int j = 0; j < sv; ++j) {
            double ua = u0 + (u1 - u0) * i / su, ub = u0 + (u1 - u0) * (i + 1) / su;
            double va = v0 + (v1 - v0) * j / sv, vb = v0 + (v1 - v0) * (j + 1) / sv;
            MPoint p00 = evalPoint(data, ua, va), p10 = evalPoint(data, ub, va), p11 = evalPoint(data, ub, vb),
                   p01 = evalPoint(data, ua, vb);
            if (toWorld) {
                p00 = p00 * world;
                p10 = p10 * world;
                p11 = p11 * world;
                p01 = p01 * world;
            }
            total += ((p10 - p00) ^ (p11 - p00)).length() * 0.5;
            total += ((p11 - p00) ^ (p01 - p00)).length() * 0.5;
        }
    }
    if (status) *status = MS::kSuccess;
    return total;
}
MPoint MFnNurbsSurface::closestPoint(const MPoint& toThisPoint, double* paramU, double* paramV,
                                     bool ignoreTrimBoundaries, double tolerance, MSpace::Space space,
                                     MStatus* status) const {
    return closestPoint(toThisPoint, false, paramU, paramV, ignoreTrimBoundaries, tolerance, space, status);
}
MPoint MFnNurbsSurface::closestPoint(const MPoint& toThisPoint, bool paramAsStart, double* paramU, double* paramV,
                                     bool ignoreTrimBoundaries, double, MSpace::Space space, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return MPoint();
    MMatrix world;
    bool fromWorld = worldMatrix(obj_, space, world);
    MPoint target = fromWorld ? toThisPoint * world.inverse() : toThisPoint;
    double u0 = spanStart(data, 0), u1 = spanEnd(data, 0), v0 = spanStart(data, 1), v1 = spanEnd(data, 1);
    double bestU = paramAsStart && paramU ? *paramU : (u0 + u1) * 0.5;
    double bestV = paramAsStart && paramV ? *paramV : (v0 + v1) * 0.5;
    double bestDistance = 1.0e300;
    // Start with the whole domain, then search a smaller box around the best parameter pair until the box is tiny.
    double halfU = (u1 - u0), halfV = (v1 - v0);
    for (int level = 0; level < 7; ++level) {
        double lowU = std::max(u0, bestU - halfU), highU = std::min(u1, bestU + halfU);
        double lowV = std::max(v0, bestV - halfV), highV = std::min(v1, bestV + halfV);
        bestDistance = 1.0e300;
        for (int i = 0; i <= 12; ++i) {
            double u = lowU + (highU - lowU) * i / 12.0;
            for (int j = 0; j <= 12; ++j) {
                double v = lowV + (highV - lowV) * j / 12.0;
                if (!ignoreTrimBoundaries && !inTrimmedRegion(data, u, v)) continue;
                double distance = evalPoint(data, u, v).distanceTo(target);
                if (distance < bestDistance) {
                    bestDistance = distance;
                    bestU = u;
                    bestV = v;
                }
            }
        }
        halfU = (highU - lowU) / 6.0;
        halfV = (highV - lowV) / 6.0;
    }
    if (paramU) *paramU = bestU;
    if (paramV) *paramV = bestV;
    MPoint out = evalPoint(data, bestU, bestV);
    if (fromWorld) out = out * world;
    if (status) *status = MS::kSuccess;
    return out;
}
bool MFnNurbsSurface::isPointOnSurface(const MPoint& point, double tolerance, MSpace::Space space, MStatus* status) const {
    double u = 0.0, v = 0.0;
    MPoint closest = closestPoint(point, &u, &v, false, tolerance, space, status);
    return closest.distanceTo(point) <= std::max(tolerance, 1.0e-7);
}
MStatus MFnNurbsSurface::getParamAtPoint(const MPoint& atThisPoint, double& paramU, double& paramV,
                                         bool ignoreTrimBoundaries, MSpace::Space space, double tolerance) const {
    MStatus status;
    MPoint closest = closestPoint(atThisPoint, &paramU, &paramV, ignoreTrimBoundaries, tolerance, space, &status);
    if (!status) return status;
    return closest.distanceTo(atThisPoint) <= std::max(tolerance, 1.0e-6) ? MStatus(MS::kSuccess)
                                                                           : MStatus(MS::kFailure);
}
MStatus MFnNurbsSurface::getParamAtPoint(const MPoint& atThisPoint, double& paramU, double& paramV,
                                         MSpace::Space space) const {
    return getParamAtPoint(atThisPoint, paramU, paramV, false, space, 1.0e-3);
}
double MFnNurbsSurface::distanceToPoint(const MPoint& pt, MSpace::Space space, MStatus* status) const {
    double u = 0.0, v = 0.0;
    MPoint closest = closestPoint(pt, &u, &v, false, 1.0e-3, space, status);
    return closest.distanceTo(pt);
}
MObject MFnNurbsSurface::tesselate(MTesselationParams& parms, MObject, MStatus* status) {
    return tesselate(parms, status);
}
MObject MFnNurbsSurface::tesselate(MTesselationParams& parms, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return MObject();
    int su = sampleSteps(data, 0), sv = sampleSteps(data, 1);
    double u0 = spanStart(data, 0), u1 = spanEnd(data, 0), v0 = spanStart(data, 1), v1 = spanEnd(data, 1);
    MeshData mesh;
    mesh.owned = true;
    mesh.pointsEdited = true;
    for (int j = 0; j <= sv; ++j) {
        for (int i = 0; i <= su; ++i) {
            double u = u0 + (u1 - u0) * i / su;
            double v = v0 + (v1 - v0) * j / sv;
            MPoint p = evalPoint(data, u, v);
            mesh.points.push_back(p.x);
            mesh.points.push_back(p.y);
            mesh.points.push_back(p.z);
        }
    }
    bool quads = parms.outputType() == MTesselationParams::kQuads;
    for (int j = 0; j < sv; ++j) {
        for (int i = 0; i < su; ++i) {
            double uc = u0 + (u1 - u0) * (i + 0.5) / su;
            double vc = v0 + (v1 - v0) * (j + 0.5) / sv;
            if (!inTrimmedRegion(data, uc, vc)) continue;
            int a = i + j * (su + 1);
            int b = a + 1;
            int c = a + su + 2;
            int d = a + su + 1;
            if (quads) {
                mesh.counts.push_back(4);
                mesh.connects.push_back(a);
                mesh.connects.push_back(b);
                mesh.connects.push_back(c);
                mesh.connects.push_back(d);
            } else {
                mesh.counts.push_back(3);
                mesh.connects.push_back(a);
                mesh.connects.push_back(b);
                mesh.connects.push_back(c);
                mesh.counts.push_back(3);
                mesh.connects.push_back(a);
                mesh.connects.push_back(c);
                mesh.connects.push_back(d);
            }
        }
    }
    mesh.rebuildEdges();
    std::shared_ptr<ObjectData> object = std::make_shared<ObjectData>();
    object->type = MFn::kMeshData;
    object->mesh = std::make_shared<MeshData>(mesh);
    if (status) *status = MS::kSuccess;
    return MObject(object);
}
bool MFnNurbsSurface::intersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, double& u, double& v,
                                MPoint& intersectionData, double tolerance, MSpace::Space space, bool calculateDistance,
                                double* distance, bool calculateExactHit, bool* wasExactHit,
                                MStatus* status) const {
    MDoubleArray us, vs;
    MPointArray points;
    MDoubleArray distances;
    bool hit = intersect(rayStartingPoint, alongThisDirection, us, vs, points, tolerance, space, calculateDistance,
                         &distances, calculateExactHit, wasExactHit, status);
    if (!hit) return false;
    u = us[0];
    v = vs[0];
    intersectionData = points[0];
    if (calculateDistance && distance) *distance = distances.length() > 0 ? distances[0] : 0.0;
    return true;
}
bool MFnNurbsSurface::intersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, MDoubleArray& u,
                                MDoubleArray& v, MPointArray& intersectionData, double tolerance, MSpace::Space space,
                                bool calculateDistance, MDoubleArray* distances, bool calculateExactHit,
                                bool* wasExactHit, MStatus* status) const {
    u.clear();
    v.clear();
    intersectionData.clear();
    if (distances) distances->clear();
    if (wasExactHit) *wasExactHit = false;
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    MMatrix world, inverse;
    bool fromWorld = worldMatrix(obj_, space, world);
    if (fromWorld) inverse = world.inverse();
    MPoint origin = fromWorld ? rayStartingPoint * inverse : rayStartingPoint;
    MVector direction = fromWorld ? alongThisDirection * inverse : alongThisDirection;
    int su = sampleSteps(data, 0) * 2, sv = sampleSteps(data, 1) * 2;
    double u0 = spanStart(data, 0), u1 = spanEnd(data, 0), v0 = spanStart(data, 1), v1 = spanEnd(data, 1);
    std::vector<Hit> hits;
    for (int j = 0; j < sv; ++j) {
        double va = v0 + (v1 - v0) * j / sv, vb = v0 + (v1 - v0) * (j + 1) / sv;
        for (int i = 0; i < su; ++i) {
            double ua = u0 + (u1 - u0) * i / su, ub = u0 + (u1 - u0) * (i + 1) / su;
            MPoint p00 = evalPoint(data, ua, va), p10 = evalPoint(data, ub, va), p11 = evalPoint(data, ub, vb),
                   p01 = evalPoint(data, ua, vb);
            MPoint corners[4] = {p00, p10, p11, p01};
            double params[4][2] = {{ua, va}, {ub, va}, {ub, vb}, {ua, vb}};
            int triangles[2][3] = {{0, 1, 2}, {0, 2, 3}};
            for (int tIndex = 0; tIndex < 2; ++tIndex) {
                double t = 0.0, bu = 0.0, bv = 0.0;
                const int* tri = triangles[tIndex];
                if (!rayTriangle(origin, direction, corners[tri[0]], corners[tri[1]], corners[tri[2]], t, bu, bv)) continue;
                Hit hit;
                hit.t = t;
                hit.u = params[tri[0]][0] + bu * (params[tri[1]][0] - params[tri[0]][0]) +
                        bv * (params[tri[2]][0] - params[tri[0]][0]);
                hit.v = params[tri[0]][1] + bu * (params[tri[1]][1] - params[tri[0]][1]) +
                        bv * (params[tri[2]][1] - params[tri[0]][1]);
                hit.point = origin + direction * t;
                hits.push_back(hit);
            }
        }
    }
    std::sort(hits.begin(), hits.end(), [](const Hit& a, const Hit& b) { return a.t < b.t; });
    for (size_t i = 0; i < hits.size(); ++i) {
        u.append(hits[i].u);
        v.append(hits[i].v);
        intersectionData.append(fromWorld ? hits[i].point * world : hits[i].point);
        if (distances) distances->append(hits[i].t);
    }
    if (wasExactHit) *wasExactHit = !hits.empty();
    if (calculateExactHit && wasExactHit) *wasExactHit = !hits.empty();
    (void)tolerance;
    if (status) *status = MS::kSuccess;
    return !hits.empty();
}
bool MFnNurbsSurface::hasHistoryOnCreate(MStatus* status) const {
    if (status) *status = MS::kSuccess;
    return false;
}
MStatus MFnNurbsSurface::updateSurface() { return MS::kSuccess; }
bool MFnNurbsSurface::isTrimmedSurface(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    if (status) *status = MS::kSuccess;
    return !data.trims.empty();
}
unsigned int MFnNurbsSurface::numRegions(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (unsigned int)data.trims.size();
}
bool MFnNurbsSurface::isFlipNorm(unsigned int region, MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    if (region >= data.trims.size()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    return data.trims[region].flip;
}
unsigned int MFnNurbsSurface::numBoundaries(unsigned int region, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (region >= data.trims.size()) {
        if (status) *status = MS::kInvalidParameter;
        return 0;
    }
    if (status) *status = MS::kSuccess;
    return (unsigned int)data.trims[region].edges.size();
}
MFnNurbsSurface::BoundaryType MFnNurbsSurface::boundaryType(unsigned int region, unsigned int boundary,
                                                            MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return kInvalidBoundary;
    if (region >= data.trims.size() || boundary >= data.trims[region].edges.size()) {
        if (status) *status = MS::kInvalidParameter;
        return kInvalidBoundary;
    }
    if (status) *status = MS::kSuccess;
    return boundary == 0 ? kOuter : kInner;
}
unsigned int MFnNurbsSurface::numEdges(unsigned int region, unsigned int boundary, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (region >= data.trims.size() || boundary >= data.trims[region].edges.size()) {
        if (status) *status = MS::kInvalidParameter;
        return 0;
    }
    if (status) *status = MS::kSuccess;
    return 1;
}
MObjectArray MFnNurbsSurface::edge(unsigned int region, unsigned int boundary, unsigned int edgeIndex, bool,
                                   MStatus* status) {
    MObjectArray out;
    az::SurfaceData data;
    if (!azRead(data, status)) return out;
    if (region >= data.trims.size() || boundary >= data.trims[region].edges.size() || edgeIndex != 0) {
        if (status) *status = MS::kInvalidParameter;
        return out;
    }
    out.append(data.trims[region].edges[boundary]);
    if (status) *status = MS::kSuccess;
    return out;
}
bool MFnNurbsSurface::isPointInTrimmedRegion(double u, double v, MStatus* status) {
    az::SurfaceData data;
    if (!azRead(data, status)) return false;
    if (status) *status = MS::kSuccess;
    return inTrimmedRegion(data, u, v);
}
MStatus MFnNurbsSurface::getTrimBoundaries(MTrimBoundaryArray& result, unsigned int region, bool) {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    if (region >= data.trims.size()) return MS::kInvalidParameter;
    result.clear();
    const SurfaceTrim& trim = data.trims[region];
    for (size_t i = 0; i < trim.edges.size(); ++i) {
        MObjectArray boundary;
        if (!trim.edges[i].isNull()) boundary.append(trim.edges[i]);
        result.append(boundary);
    }
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::trimWithBoundaries(const MTrimBoundaryArray& boundaries, bool flipNormal, double, double,
                                            bool createNewRegion) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (boundaries.length() == 0) return MS::kInvalidParameter;
    if (!createNewRegion) data->trims.clear();
    SurfaceTrim trim;
    trim.flip = flipNormal;
    for (unsigned int b = 0; b < boundaries.length(); ++b) {
        const MObjectArray& boundary = boundaries[b];
        if (boundary.length() == 0) continue;
        for (unsigned int e = 0; e < boundary.length(); ++e) {
            trim.edges.push_back(boundary[e]);
            std::vector<std::pair<double, double> > loop = sampleBoundary(boundary[e], 64);
            if (!loop.empty()) trim.loops.push_back(loop);
        }
    }
    if (trim.edges.empty()) return MS::kInvalidParameter;
    data->trims.push_back(trim);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::projectCurve(const MDagPath& curvePath, const MVector* direction, bool) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    MObject curveObject = curvePath.node(&status);
    if (!status) return status;
    MFnNurbsCurve curve(curveObject);
    double start = 0.0, end = 1.0;
    if (!curve.getKnotDomain(start, end)) return MS::kInvalidParameter;
    data->projected.clear();
    for (int i = 0; i < 48; ++i) {
        double t = start + (end - start) * i / 47.0;
        MPoint p;
        if (!curve.getPointAtParam(t, p, MSpace::kObject)) continue;
        if (direction) p += *direction;
        double u = 0.0, v = 0.0;
        closestPoint(p, &u, &v, false, 1.0e-3, MSpace::kObject, &status);
        if (status) data->projected.push_back(std::make_pair(u, v));
    }
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::trim(const MDoubleArray& locatorU, const MDoubleArray& locatorV, bool) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (locatorU.length() != locatorV.length() || locatorU.length() < 3) return MS::kInvalidParameter;
    SurfaceTrim trim;
    std::vector<std::pair<double, double> > loop;
    MPointArray points;
    for (unsigned int i = 0; i < locatorU.length(); ++i) {
        loop.push_back(std::make_pair(locatorU[i], locatorV[i]));
        points.append(MPoint(locatorU[i], locatorV[i], 0.0));
    }
    points.append(points[0]);
    MDoubleArray knots;
    for (unsigned int i = 0; i < points.length() + 2; ++i) knots.append((double)i / (points.length() + 1));
    MFnNurbsCurve maker;
    MObject edge = maker.create(points, knots, 1, MFnNurbsCurve::kOpen, true, false, MObject::kNullObj, &status);
    if (!status) return status;
    trim.edges.push_back(edge);
    trim.loops.push_back(loop);
    data->trims.push_back(trim);
    return MS::kSuccess;
}
unsigned int MFnNurbsSurface::numPatches(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (unsigned int)(patchesIn(data, 0) * patchesIn(data, 1));
}
unsigned int MFnNurbsSurface::numPatchesInU(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (unsigned int)patchesIn(data, 0);
}
unsigned int MFnNurbsSurface::numPatchesInV(MStatus* status) const {
    az::SurfaceData data;
    if (!azRead(data, status)) return 0;
    if (status) *status = MS::kSuccess;
    return (unsigned int)patchesIn(data, 1);
}
int MFnNurbsSurface::numUVs(MStatus* status) const {
    az::SurfaceData* data = azLocal();
    if (data) {
        initUVs(*data);
        if (status) *status = MS::kSuccess;
        return (int)data->uvs.size();
    }
    az::SurfaceData copy;
    if (!azRead(copy, status)) return 0;
    initUVs(copy);
    if (status) *status = MS::kSuccess;
    return (int)copy.uvs.size();
}
MStatus MFnNurbsSurface::setUVs(const MFloatArray& uArray, const MFloatArray& vArray) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    if (uArray.length() != vArray.length()) return MS::kInvalidParameter;
    initUVs(*data);
    data->uvs.clear();
    for (unsigned int i = 0; i < uArray.length(); ++i) data->uvs.push_back(std::make_pair(uArray[i], vArray[i]));
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getUVs(MFloatArray& uArray, MFloatArray& vArray) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    initUVs(data);
    uArray.clear();
    vArray.clear();
    for (size_t i = 0; i < data.uvs.size(); ++i) {
        uArray.append(data.uvs[i].first);
        vArray.append(data.uvs[i].second);
    }
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::setUV(int uvId, float u, float v) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    initUVs(*data);
    if (uvId < 0 || (size_t)uvId >= data->uvs.size()) return MS::kInvalidParameter;
    data->uvs[uvId] = std::make_pair(u, v);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getUV(int uvId, float& u, float& v) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    initUVs(data);
    if (uvId < 0 || (size_t)uvId >= data.uvs.size()) return MS::kInvalidParameter;
    u = data.uvs[uvId].first;
    v = data.uvs[uvId].second;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getPatchUVid(int patchId, int cornerIndex, int& uvId) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    initUVs(data);
    if (patchId < 0 || cornerIndex < 0 || patchId >= (int)data.patchUVCounts.size() ||
        cornerIndex >= data.patchUVCounts[patchId])
        return MS::kInvalidParameter;
    uvId = data.patchUVs[patchOffset(data, patchId) + cornerIndex];
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getPatchUV(int patchId, int cornerIndex, float& u, float& v) const {
    int uvId = -1;
    MStatus status = getPatchUVid(patchId, cornerIndex, uvId);
    if (!status) return status;
    return getUV(uvId, u, v);
}
MStatus MFnNurbsSurface::getPatchUVs(int patchId, MFloatArray& uArray, MFloatArray& vArray) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    initUVs(data);
    if (patchId < 0 || patchId >= (int)data.patchUVCounts.size()) return MS::kInvalidParameter;
    uArray.clear();
    vArray.clear();
    size_t offset = patchOffset(data, patchId);
    for (int corner = 0; corner < data.patchUVCounts[patchId]; ++corner) {
        int uvId = data.patchUVs[offset + corner];
        if (uvId < 0 || (size_t)uvId >= data.uvs.size()) return MS::kFailure;
        uArray.append(data.uvs[uvId].first);
        vArray.append(data.uvs[uvId].second);
    }
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::assignUV(int patchId, int cornerIndex, int uvId) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    initUVs(*data);
    if (patchId < 0 || cornerIndex < 0 || patchId >= (int)data->patchUVCounts.size() ||
        cornerIndex >= data->patchUVCounts[patchId] || uvId < 0 || (size_t)uvId >= data->uvs.size())
        return MS::kInvalidParameter;
    data->patchUVs[patchOffset(*data, patchId) + cornerIndex] = uvId;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::assignUVs(const MIntArray& uvCounts, const MIntArray& uvIds) {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    initUVs(*data);
    unsigned int total = 0;
    for (unsigned int i = 0; i < uvCounts.length(); ++i) total += uvCounts[i];
    if (total != uvIds.length() || uvCounts.length() != (unsigned int)patchesIn(*data, 0) * patchesIn(*data, 1))
        return MS::kInvalidParameter;
    for (unsigned int i = 0; i < uvIds.length(); ++i)
        if (uvIds[i] < 0 || (size_t)uvIds[i] >= data->uvs.size()) return MS::kInvalidParameter;
    data->patchUVCounts.clear();
    data->patchUVs.clear();
    for (unsigned int i = 0; i < uvCounts.length(); ++i) data->patchUVCounts.push_back(uvCounts[i]);
    for (unsigned int i = 0; i < uvIds.length(); ++i) data->patchUVs.push_back(uvIds[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::clearUVs() {
    az::SurfaceData* data = azLocal();
    MStatus status;
    if (!localOnly(data, &status)) return status;
    data->uvs.clear();
    data->patchUVs.clear();
    data->patchUVCounts.clear();
    data->uvInitialized = true;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getAssignedUVs(MIntArray& uvCounts, MIntArray& uvIds) const {
    az::SurfaceData data;
    MStatus status;
    if (!azRead(data, &status)) return status;
    initUVs(data);
    uvCounts.clear();
    uvIds.clear();
    for (size_t i = 0; i < data.patchUVCounts.size(); ++i) uvCounts.append(data.patchUVCounts[i]);
    for (size_t i = 0; i < data.patchUVs.size(); ++i) uvIds.append(data.patchUVs[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getConnectedShaders(unsigned int, MObjectArray& shaders, MIntArray& indices) const {
    shaders.clear();
    indices.clear();
    return MS::kSuccess;
}
