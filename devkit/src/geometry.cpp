// MFnNurbsCurve and MFnMesh over what a compute was given.
#include "internal.h"
#include <aztek/kit/geometry.h>
#include <algorithm>
#include <cmath>
#include <cstddef>

using namespace az;

namespace az {

// The host's table reaches as far as its size says: an older Aztek has no curves for plug-ins.
static bool hostHasCurves() {
    return host && host->size >= offsetof(AzHost, block_set_curve) + sizeof(host->block_set_curve);
}

CurveData::~CurveData() {
    if (handle && hostHasCurves()) host->curve_release(handle);
}

MObject curveObject(AzCurve* handle) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kNurbsCurveData;
    d->curve = std::make_shared<CurveData>();
    d->curve->handle = handle;
    return MObject(d);
}

}

MFnSphereData::MFnSphereData() {}
MFnSphereData::MFnSphereData(MObject& o, MStatus* st) : MFnData() {
    obj_ = o;
    if (st) *st = o.azData() && o.azData()->type == MFn::kSphereData ? MStatus(MS::kSuccess)
                                                                    : MStatus(MS::kInvalidParameter);
}
MFnSphereData::MFnSphereData(const MObject& o, MStatus* st) : MFnData() {
    obj_ = o;
    if (st) *st = o.azData() && o.azData()->type == MFn::kSphereData ? MStatus(MS::kSuccess)
                                                                    : MStatus(MS::kInvalidParameter);
}
MFnSphereData::~MFnSphereData() {}
MFn::Type MFnSphereData::type() const { return MFn::kSphereData; }
const char* MFnSphereData::className() { return "MFnSphereData"; }
MObject MFnSphereData::create(double rad, MStatus* st) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kSphereData;
    d->nums.assign(1, rad);
    obj_ = MObject(d);
    if (st) *st = MS::kSuccess;
    return obj_;
}
double MFnSphereData::radius(MStatus* st) const {
    if (!obj_.azData() || obj_.azData()->type != MFn::kSphereData || obj_.azData()->nums.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return 0.0;
    }
    if (st) *st = MS::kSuccess;
    return obj_.azData()->nums[0];
}
MStatus MFnSphereData::setRadius(double rad) {
    if (!obj_.azData() || obj_.azData()->type != MFn::kSphereData) return MS::kInvalidParameter;
    obj_.azData()->nums.assign(1, rad);
    return MS::kSuccess;
}

MFnNurbsCurveData::MFnNurbsCurveData() {}
MFnNurbsCurveData::MFnNurbsCurveData(const MObject& o, MStatus* st) { obj_ = o; if (st) *st = MS::kSuccess; }

MFnNurbsSurfaceData::MFnNurbsSurfaceData() {}
MFnNurbsSurfaceData::MFnNurbsSurfaceData(MObject& o, MStatus* st) : MFnGeometryData(o, st) {}
MFnNurbsSurfaceData::MFnNurbsSurfaceData(const MObject& o, MStatus* st) : MFnGeometryData(o, st) {}
MFnNurbsSurfaceData::~MFnNurbsSurfaceData() {}
MFn::Type MFnNurbsSurfaceData::type() const { return MFn::kNurbsSurfaceData; }
const char* MFnNurbsSurfaceData::className() { return "MFnNurbsSurfaceData"; }
MObject MFnNurbsSurfaceData::create(MStatus* st) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kNurbsSurfaceData;
    obj_ = MObject(d);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MFn::Type MFnNurbsCurveData::type() const { return MFn::kNurbsCurveData; }
MObject MFnNurbsCurveData::create(MStatus* st) {
    obj_ = az::curveObject(0);
    if (st) *st = MS::kSuccess;
    return obj_;
}

static bool localCurveValid(const az::CurveData* d) {
    return d && d->owned && d->degree >= 1 && d->cvs.size() > (size_t)d->degree &&
           d->knots.size() == d->cvs.size() + (size_t)d->degree + 1;
}
static az::CurveData* curveDataOf(const MObject& o) {
    return (o.azData() && o.azData()->curve) ? o.azData()->curve.get() : 0;
}
static MObject makeLocalCurveObject(const std::vector<MPoint>& cvs, const std::vector<double>& knots, int degree, int form) {
    std::shared_ptr<az::ObjectData> d = std::make_shared<az::ObjectData>();
    d->type = MFn::kNurbsCurveData;
    d->curve = std::make_shared<az::CurveData>();
    d->curve->owned = true;
    d->curve->degree = degree;
    d->curve->form = form;
    d->curve->knots = knots;
    d->curve->cvs = cvs;
    return MObject(d);
}

namespace {
int spanOf(const std::vector<double>& knots, int degree, int lastCv, double u) {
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

void basisOf(const std::vector<double>& knots, int degree, int span, double u, std::vector<double>& N) {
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

MPoint homogeneousPoint(const std::vector<MPoint>& cvs, const std::vector<double>& knots, int degree, double u) {
    if (cvs.empty()) return MPoint();
    int lastCv = (int)cvs.size() - 1;
    double a = knots[degree], b = knots[lastCv + 1];
    if (u < a) u = a;
    if (u > b) u = b;
    int span = spanOf(knots, degree, lastCv, u);
    std::vector<double> N;
    basisOf(knots, degree, span, u, N);
    MPoint h(0, 0, 0, 0);
    for (int i = 0; i <= degree; ++i) {
        const MPoint& p = cvs[span - degree + i];
        h.x += N[i] * p.x;
        h.y += N[i] * p.y;
        h.z += N[i] * p.z;
        h.w += N[i] * p.w;
    }
    return h;
}

void derivativeNet(const std::vector<MPoint>& cvs, const std::vector<double>& knots, int degree, int order,
                   std::vector<MPoint>& out, std::vector<double>& outKnots, int& outDegree) {
    std::vector<MPoint> pts = cvs;
    std::vector<double> ks = knots;
    int p = degree;
    for (int k = 0; k < order; ++k) {
        if (p <= 0 || pts.size() < 2) {
            out.clear();
            outKnots.clear();
            outDegree = 0;
            return;
        }
        std::vector<MPoint> next(pts.size() - 1);
        for (size_t i = 0; i + 1 < pts.size(); ++i) {
            double denom = ks[i + p + 1] - ks[i + 1];
            double f = denom != 0.0 ? p / denom : 0.0;
            next[i] = MPoint((pts[i + 1].x - pts[i].x) * f, (pts[i + 1].y - pts[i].y) * f,
                             (pts[i + 1].z - pts[i].z) * f, (pts[i + 1].w - pts[i].w) * f);
        }
        pts.swap(next);
        ks.erase(ks.begin());
        ks.pop_back();
        --p;
    }
    out = pts;
    outKnots = ks;
    outDegree = p;
}

MPoint localPoint(const az::CurveData& d, double u) {
    MPoint h = homogeneousPoint(d.cvs, d.knots, d.degree, u);
    if (std::fabs(h.w) > 1.0e-12) return MPoint(h.x / h.w, h.y / h.w, h.z / h.w, 1.0);
    return MPoint(h.x, h.y, h.z, 1.0);
}

void localDerivatives(const az::CurveData& d, double u, MPoint& pos, MVector& d1, MVector* d2) {
    pos = localPoint(d, u);
    std::vector<MPoint> p1;
    std::vector<double> k1;
    int deg1 = 0;
    derivativeNet(d.cvs, d.knots, d.degree, 1, p1, k1, deg1);
    MPoint h1 = p1.empty() ? MPoint(0, 0, 0, 0) : homogeneousPoint(p1, k1, deg1, u);
    MPoint h0 = homogeneousPoint(d.cvs, d.knots, d.degree, u);
    double w = std::fabs(h0.w) > 1.0e-12 ? h0.w : 1.0;
    d1 = MVector((h1.x - h1.w * pos.x) / w, (h1.y - h1.w * pos.y) / w, (h1.z - h1.w * pos.z) / w);
    if (!d2) return;
    std::vector<MPoint> p2;
    std::vector<double> k2;
    int deg2 = 0;
    derivativeNet(d.cvs, d.knots, d.degree, 2, p2, k2, deg2);
    MPoint h2 = p2.empty() ? MPoint(0, 0, 0, 0) : homogeneousPoint(p2, k2, deg2, u);
    *d2 = MVector((h2.x - 2.0 * h1.w * d1.x - h2.w * pos.x) / w,
                  (h2.y - 2.0 * h1.w * d1.y - h2.w * pos.y) / w,
                  (h2.z - 2.0 * h1.w * d1.z - h2.w * pos.z) / w);
}

double closestParamLocal(const az::CurveData& d, const MPoint& to) {
    double a = d.knots[d.degree], b = d.knots[d.cvs.size()];
    const int steps = 256;
    double best = a, bestDist = 1.0e300;
    for (int i = 0; i <= steps; ++i) {
        double u = a + (b - a) * i / steps;
        double dist = localPoint(d, u).distanceTo(to);
        if (dist < bestDist) {
            bestDist = dist;
            best = u;
        }
    }
    double step = (b - a) / steps;
    double lo = std::max(a, best - step), hi = std::min(b, best + step);
    for (int i = 0; i < 80; ++i) {
        double m1 = lo + (hi - lo) / 3.0, m2 = hi - (hi - lo) / 3.0;
        if (localPoint(d, m1).distanceTo(to) < localPoint(d, m2).distanceTo(to))
            hi = m2;
        else
            lo = m1;
    }
    return (lo + hi) / 2.0;
}

std::vector<double> clampedUniformKnots(int numCvs, int degree, double start, double end) {
    std::vector<double> knots(numCvs + degree + 1, start);
    for (int i = 0; i <= numCvs + degree; ++i) {
        if (i <= degree)
            knots[i] = start;
        else if (i >= numCvs)
            knots[i] = end;
        else
            knots[i] = start + (end - start) * (i - degree) / (numCvs - degree);
    }
    return knots;
}

bool solveLinear(std::vector<std::vector<double> > a, std::vector<MPoint>& b) {
    int n = (int)b.size();
    for (int col = 0; col < n; ++col) {
        int pivot = col;
        for (int row = col + 1; row < n; ++row)
            if (std::fabs(a[row][col]) > std::fabs(a[pivot][col])) pivot = row;
        if (std::fabs(a[pivot][col]) < 1.0e-14) return false;
        if (pivot != col) {
            std::swap(a[pivot], a[col]);
            std::swap(b[pivot], b[col]);
        }
        double d = a[col][col];
        for (int j = col; j < n; ++j) a[col][j] /= d;
        b[col].x /= d;
        b[col].y /= d;
        b[col].z /= d;
        b[col].w /= d;
        for (int row = 0; row < n; ++row) {
            if (row == col || a[row][col] == 0.0) continue;
            double f = a[row][col];
            for (int j = col; j < n; ++j) a[row][j] -= f * a[col][j];
            b[row].x -= f * b[col].x;
            b[row].y -= f * b[col].y;
            b[row].z -= f * b[col].z;
            b[row].w -= f * b[col].w;
        }
    }
    return true;
}
}

MFnNurbsCurve::MFnNurbsCurve() {}
MFnNurbsCurve::MFnNurbsCurve(const MObject& o, MStatus* st) {
    obj_ = o;
    // A kit-owned curve is valid by its data; empty curve data is still curve data, and its curve is written by a compute.
    if (st) *st = (localCurveValid(curveDataOf(o)) || (o.azData() && o.azData()->curve)) ? MS::kSuccess : MS::kInvalidParameter;
}
MFn::Type MFnNurbsCurve::type() const { return MFn::kNurbsCurve; }

AzCurve* MFnNurbsCurve::azCurve(MStatus* st) const {
    AzCurve* c = (obj_.azData() && obj_.azData()->curve && hostHasCurves()) ? obj_.azData()->curve->handle : 0;
    if (st) *st = c ? MS::kSuccess : MS::kFailure;
    return c;
}
az::CurveData* MFnNurbsCurve::azLocal() const {
    az::CurveData* d = curveDataOf(obj_);
    return localCurveValid(d) ? d : 0;
}

struct CurveInfo { int degree = 0, form = 0; size_t cvs = 0, knots = 0; double domain[2] = {0, 0}; };
static CurveInfo info(AzCurve* c) {
    CurveInfo i;
    if (c) host->curve_info(c, &i.degree, &i.form, &i.cvs, &i.knots, i.domain);
    return i;
}

MObject MFnNurbsCurve::create(const MPointArray& controlVertices, const MDoubleArray& knotSequences, unsigned int degree,
                              Form agForm, bool create2D, bool createRational, const MObject&, MStatus* st) {
    if (degree < 1 || controlVertices.length() <= degree || agForm == kInvalid || agForm >= kLast ||
        knotSequences.length() != controlVertices.length() + degree + 1) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    std::vector<MPoint> cvs;
    for (unsigned int i = 0; i < controlVertices.length(); ++i) {
        MPoint p = controlVertices[i];
        if (create2D) p.z = 0.0;
        if (!createRational || p.w == 0.0) p.w = 1.0;
        cvs.push_back(p);
    }
    std::vector<double> knots(knotSequences.begin(), knotSequences.end());
    if (st) *st = MS::kSuccess;
    return makeLocalCurveObject(cvs, knots, (int)degree, (int)agForm);
}

MObject MFnNurbsCurve::createWithEditPoints(const MPointArray& editPoints, unsigned int degree, Form agForm, bool create2D,
                                            bool createRational, bool uniformParam, const MObject&, MStatus* st) {
    unsigned int n = editPoints.length();
    if (degree < 1 || n <= degree || agForm == kInvalid || agForm >= kLast) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    std::vector<double> params(n, 0.0);
    if (uniformParam) {
        for (unsigned int i = 0; i < n; ++i) params[i] = i / double(n - 1);
    } else {
        double total = 0.0;
        for (unsigned int i = 1; i < n; ++i) total += editPoints[i].distanceTo(editPoints[i - 1]);
        if (total < 1.0e-12) {
            for (unsigned int i = 0; i < n; ++i) params[i] = i / double(n - 1);
        } else {
            for (unsigned int i = 1; i < n; ++i)
                params[i] = params[i - 1] + editPoints[i].distanceTo(editPoints[i - 1]) / total;
        }
    }
    int p = (int)degree, numCvs = (int)n;
    std::vector<double> knots(numCvs + p + 1, 0.0);
    for (int i = 0; i <= p; ++i) knots[i] = params[0];
    for (int i = 0; i <= p; ++i) knots[numCvs + i] = params[n - 1];
    for (int j = 1; j <= numCvs - p - 1; ++j) {
        double sum = 0.0;
        for (int i = j; i <= j + p - 1; ++i) sum += params[i];
        knots[j + p] = sum / p;
    }
    std::vector<std::vector<double> > matrix(n, std::vector<double>(n, 0.0));
    std::vector<MPoint> rhs(n);
    for (unsigned int k = 0; k < n; ++k) {
        int span = spanOf(knots, p, numCvs - 1, params[k]);
        std::vector<double> N;
        basisOf(knots, p, span, params[k], N);
        for (int i = 0; i <= p; ++i) matrix[k][span - p + i] = N[i];
        rhs[k] = editPoints[k];
        if (!createRational) rhs[k].w = 1.0;
        if (rhs[k].w == 0.0) rhs[k].w = 1.0;
        if (create2D) rhs[k].z = 0.0;
    }
    if (!solveLinear(matrix, rhs)) {
        if (st) *st = MS::kFailure;
        return MObject();
    }
    for (unsigned int i = 0; i < n; ++i) rhs[i].w = 1.0;
    if (st) *st = MS::kSuccess;
    return makeLocalCurveObject(rhs, knots, p, (int)agForm);
}

MObject MFnNurbsCurve::create(const MObjectArray& sources, const MObject& parentOrOwner, MStatus* st) {
    if (sources.length() == 0) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    MObject source = sources[0];
    return copy(source, parentOrOwner, st);
}

MObject MFnNurbsCurve::copy(const MObject& source, const MObject&, MStatus* st) {
    az::CurveData* d = curveDataOf(source);
    if (localCurveValid(d)) {
        if (st) *st = MS::kSuccess;
        return makeLocalCurveObject(d->cvs, d->knots, d->degree, d->form);
    }
    MFnNurbsCurve from(source);
    MPointArray cvs;
    MStatus s = from.getCVs(cvs);
    int degree = from.degree(&s);
    Form sourceForm = from.form(&s);
    double a = 0.0, b = 1.0;
    if (s) from.getKnotDomain(a, b);
    if (!s || cvs.length() == 0 || degree < 1) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    MDoubleArray storedKnots;
    std::vector<double> knots;
    MStatus knotStatus = from.getKnots(storedKnots);
    if (knotStatus && storedKnots.length() == cvs.length() + degree + 1)
        knots.assign(storedKnots.begin(), storedKnots.end());
    else
        knots = clampedUniformKnots((int)cvs.length(), degree, a, b);
    std::vector<MPoint> points;
    for (unsigned int i = 0; i < cvs.length(); ++i) points.push_back(cvs[i]);
    if (st) *st = MS::kSuccess;
    return makeLocalCurveObject(points, knots, degree, (int)sourceForm);
}

MStatus MFnNurbsCurve::reverse(bool) {
    az::CurveData* d = azLocal();
    if (!d) return MS::kFailure;
    std::vector<MPoint> cvs(d->cvs.rbegin(), d->cvs.rend());
    double a = d->knots[d->degree], b = d->knots[d->cvs.size()];
    std::vector<double> knots(d->knots.size());
    for (size_t i = 0; i < knots.size(); ++i) knots[i] = a + b - d->knots[d->knots.size() - 1 - i];
    d->cvs = cvs;
    d->knots = knots;
    return MS::kSuccess;
}

MStatus MFnNurbsCurve::makeMultipleEndKnots() {
    az::CurveData* d = azLocal();
    if (!d) return MS::kFailure;
    int p = d->degree;
    double a = d->knots[p], b = d->knots[d->cvs.size()];
    for (int i = 0; i <= p; ++i) d->knots[i] = a;
    for (int i = 0; i <= p; ++i) d->knots[d->cvs.size() + i] = b;
    return MS::kSuccess;
}

MObject MFnNurbsCurve::cv(unsigned int index, MStatus* st) const {
    if (index >= (unsigned int)numCVs()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<az::ObjectData> d = std::make_shared<az::ObjectData>();
    d->type = MFn::kCurveCVComponent;
    d->ids.push_back((int)index);
    if (st) *st = MS::kSuccess;
    return MObject(d);
}

MObject MFnNurbsCurve::cvs(unsigned int startIndex, unsigned int endIndex, MStatus* st) const {
    if (startIndex > endIndex || endIndex >= (unsigned int)numCVs()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<az::ObjectData> d = std::make_shared<az::ObjectData>();
    d->type = MFn::kCurveCVComponent;
    for (unsigned int i = startIndex; i <= endIndex; ++i) d->ids.push_back((int)i);
    if (st) *st = MS::kSuccess;
    return MObject(d);
}

int MFnNurbsCurve::numCVs(MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        if (st) *st = MS::kSuccess;
        return (int)d->cvs.size();
    }
    return (int)info(azCurve(st)).cvs;
}
int MFnNurbsCurve::degree(MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        if (st) *st = MS::kSuccess;
        return d->degree;
    }
    return info(azCurve(st)).degree;
}
int MFnNurbsCurve::numKnots(MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        if (st) *st = MS::kSuccess;
        return (int)d->knots.size();
    }
    return (int)info(azCurve(st)).knots;
}
int MFnNurbsCurve::numSpans(MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        if (st) *st = MS::kSuccess;
        return (int)d->cvs.size() - d->degree;
    }
    CurveInfo i = info(azCurve(st));
    return (int)i.cvs - i.degree;
}
MFnNurbsCurve::Form MFnNurbsCurve::form(MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        if (st) *st = MS::kSuccess;
        return (Form)d->form;
    }
    AzCurve* c = azCurve(st);
    if (!c) return kInvalid;
    int f = info(c).form;
    return f == 2 ? kPeriodic : f == 1 ? kClosed : kOpen;
}
MStatus MFnNurbsCurve::getKnotDomain(double& start, double& end) const {
    az::CurveData* d = azLocal();
    if (d) {
        start = d->knots[d->degree];
        end = d->knots[d->cvs.size()];
        return MS::kSuccess;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    CurveInfo i = info(c);
    start = i.domain[0];
    end = i.domain[1];
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::getKnots(MDoubleArray& array) const {
    az::CurveData* d = azLocal();
    if (!d) return MS::kFailure;
    array.clear();
    for (size_t i = 0; i < d->knots.size(); ++i) array.append(d->knots[i]);
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::setKnots(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex) {
    az::CurveData* d = azLocal();
    if (!d || startIndex > endIndex || endIndex >= d->knots.size() || array.length() != endIndex - startIndex + 1)
        return MS::kInvalidParameter;
    for (unsigned int i = startIndex; i <= endIndex; ++i) d->knots[i] = array[i - startIndex];
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::setKnot(unsigned int index, double param) {
    az::CurveData* d = azLocal();
    if (!d || index >= d->knots.size()) return MS::kInvalidParameter;
    d->knots[index] = param;
    return MS::kSuccess;
}
double MFnNurbsCurve::knot(unsigned int index, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (!d || index >= d->knots.size()) {
        if (st) *st = MS::kInvalidParameter;
        return 0.0;
    }
    if (st) *st = MS::kSuccess;
    return d->knots[index];
}
MStatus MFnNurbsCurve::getCVs(MPointArray& out, MSpace::Space) const {
    az::CurveData* d = azLocal();
    out.clear();
    if (d) {
        for (size_t i = 0; i < d->cvs.size(); ++i) out.append(d->cvs[i]);
        return MS::kSuccess;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    std::vector<double> xyz(info(c).cvs * 3);
    if (!xyz.empty()) host->curve_cvs(c, xyz.data());
    for (size_t k = 0; k + 2 < xyz.size(); k += 3) out.append(MPoint(xyz[k], xyz[k + 1], xyz[k + 2]));
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::getCV(unsigned int index, MPoint& out, MSpace::Space space) const {
    MPointArray all;
    MStatus s = getCVs(all, space);
    if (!s || index >= all.length()) return MS::kInvalidParameter;
    out = all[index];
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::setCV(unsigned int index, const MPoint& pt, MSpace::Space space) {
    az::CurveData* d = azLocal();
    if (d) {
        if (index >= d->cvs.size()) return MS::kInvalidParameter;
        d->cvs[index] = pt;
        return MS::kSuccess;
    }
    MPointArray all;
    if (getCVs(all, space) != MS::kSuccess || index >= all.length()) return MS::kInvalidParameter;
    all[index] = pt;
    std::vector<double> xyz(all.length() * 3);
    for (unsigned int i = 0; i < all.length(); ++i) {
        xyz[i * 3] = all[i].x;
        xyz[i * 3 + 1] = all[i].y;
        xyz[i * 3 + 2] = all[i].z;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    AzCurve* next = host->curve_with_cvs(c, xyz.data(), all.length());
    if (!next) return MS::kFailure;
    host->curve_release(c);
    obj_.azData()->curve->handle = next;
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::setCVs(const MPointArray& array, MSpace::Space space) {
    az::CurveData* d = azLocal();
    if (d) {
        if (array.length() != d->cvs.size()) return MS::kInvalidParameter;
        for (unsigned int i = 0; i < array.length(); ++i) d->cvs[i] = array[i];
        return MS::kSuccess;
    }
    MPointArray all;
    if (getCVs(all, space) != MS::kSuccess || array.length() != all.length()) return MS::kInvalidParameter;
    std::vector<double> xyz(array.length() * 3);
    for (unsigned int i = 0; i < array.length(); ++i) {
        xyz[i * 3] = array[i].x;
        xyz[i * 3 + 1] = array[i].y;
        xyz[i * 3 + 2] = array[i].z;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    AzCurve* next = host->curve_with_cvs(c, xyz.data(), array.length());
    if (!next) return MS::kFailure;
    host->curve_release(c);
    obj_.azData()->curve->handle = next;
    return MS::kSuccess;
}
MStatus MFnNurbsCurve::getPointAtParam(double param, MPoint& out, MSpace::Space) const {
    az::CurveData* d = azLocal();
    if (d) {
        out = localPoint(*d, param);
        return MS::kSuccess;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    double p[3], t[3];
    host->curve_eval(c, param, p, t);
    out = MPoint(p[0], p[1], p[2]);
    return MS::kSuccess;
}
MVector MFnNurbsCurve::tangent(double param, MSpace::Space, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        MPoint pos;
        MVector v;
        localDerivatives(*d, param, pos, v, 0);
        v.normalize();
        if (st) *st = MS::kSuccess;
        return v;
    }
    AzCurve* c = azCurve(st);
    if (!c) return MVector();
    double p[3], t[3];
    host->curve_eval(c, param, p, t);
    MVector v(t[0], t[1], t[2]);
    v.normalize();
    return v;
}
MVector MFnNurbsCurve::normal(double param, MSpace::Space space, MStatus* st) const {
    // The way the tangent turns, from two tangents a little apart.
    double a, b;
    if (!getKnotDomain(a, b)) { if (st) *st = MS::kFailure; return MVector(); }
    double h = (b - a) * 1.0e-4;
    MVector d = tangent(std::min(param + h, b), space) - tangent(std::max(param - h, a), space);
    MVector t = tangent(param, space, st);
    d = d - t * (d * t);
    d.normalize();
    return d;
}
MStatus MFnNurbsCurve::getDerivativesAtParm(double param, MPoint& pos, MVector& dU, MSpace::Space, MVector* dUU) const {
    az::CurveData* d = azLocal();
    if (d) {
        localDerivatives(*d, param, pos, dU, dUU);
        return MS::kSuccess;
    }
    AzCurve* c = azCurve();
    if (!c) return MS::kFailure;
    double a, b;
    getKnotDomain(a, b);
    double h = std::max((b - a) * 1.0e-4, 1.0e-7);
    double pa[3], ta[3], pb[3], tb[3], p0[3], t0[3];
    host->curve_eval(c, std::max(a, param - h), pa, ta);
    host->curve_eval(c, std::min(b, param + h), pb, tb);
    host->curve_eval(c, param, p0, t0);
    pos = MPoint(p0[0], p0[1], p0[2]);
    dU = MVector((pb[0] - pa[0]) / (2.0 * h), (pb[1] - pa[1]) / (2.0 * h), (pb[2] - pa[2]) / (2.0 * h));
    if (dUU) *dUU = MVector((pb[0] - 2.0 * p0[0] + pa[0]) / (h * h), (pb[1] - 2.0 * p0[1] + pa[1]) / (h * h),
                            (pb[2] - 2.0 * p0[2] + pa[2]) / (h * h));
    return MS::kSuccess;
}
double MFnNurbsCurve::length(double, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        double a = d->knots[d->degree], b = d->knots[d->cvs.size()];
        const int steps = 512;
        double sum = 0.0;
        MPoint last = localPoint(*d, a);
        for (int i = 1; i <= steps; ++i) {
            MPoint p = localPoint(*d, a + (b - a) * i / steps);
            sum += p.distanceTo(last);
            last = p;
        }
        if (st) *st = MS::kSuccess;
        return sum;
    }
    AzCurve* c = azCurve(st);
    return c ? host->curve_length(c) : 0.0;
}
double MFnNurbsCurve::findParamFromLength(double partLength, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        double a = d->knots[d->degree], b = d->knots[d->cvs.size()];
        const int steps = 1024;
        double sum = 0.0, lastSum = 0.0, lastU = a;
        MPoint last = localPoint(*d, a);
        for (int i = 1; i <= steps; ++i) {
            double u = a + (b - a) * i / steps;
            MPoint p = localPoint(*d, u);
            double seg = p.distanceTo(last);
            if (sum + seg >= partLength) {
                double f = seg > 1.0e-12 ? (partLength - sum) / seg : 0.0;
                if (st) *st = MS::kSuccess;
                return lastU + (u - lastU) * f;
            }
            lastSum = sum;
            sum += seg;
            lastU = u;
            last = p;
        }
        if (st) *st = MS::kSuccess;
        return b;
    }
    AzCurve* c = azCurve(st);
    return c ? host->curve_param_at_length(c, partLength) : 0.0;
}
double MFnNurbsCurve::findParamFromLength(double partLength, double, MStatus* st) const { return findParamFromLength(partLength, st); }
double MFnNurbsCurve::findLengthFromParam(double param, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        double a = d->knots[d->degree], b = d->knots[d->cvs.size()];
        if (param < a) param = a;
        if (param > b) param = b;
        const int steps = 1024;
        double sum = 0.0;
        MPoint last = localPoint(*d, a);
        for (int i = 1; i <= steps; ++i) {
            double u = a + (param - a) * i / steps;
            MPoint p = localPoint(*d, u);
            sum += p.distanceTo(last);
            last = p;
        }
        if (st) *st = MS::kSuccess;
        return sum;
    }
    AzCurve* c = azCurve(st);
    return c ? host->curve_length_at_param(c, param) : 0.0;
}
MPoint MFnNurbsCurve::closestPoint(const MPoint& to, double* param, double tolerance, MSpace::Space space, MStatus* st) const {
    az::CurveData* d = azLocal();
    if (d) {
        double u = closestParamLocal(*d, to);
        if (param) *param = u;
        if (st) *st = MS::kSuccess;
        return localPoint(*d, u);
    }
    AzCurve* c = azCurve(st);
    if (!c) return MPoint();
    double q[3] = {to.x, to.y, to.z};
    double u = host->curve_closest_param(c, q);
    if (param) *param = u;
    MPoint out;
    getPointAtParam(u, out, space);
    return out;
}
MPoint MFnNurbsCurve::closestPoint(const MPoint& to, bool, double* param, double tolerance, MSpace::Space space,
                                   MStatus* st) const {
    return closestPoint(to, param, tolerance, space, st);
}
MStatus MFnNurbsCurve::getParamAtPoint(const MPoint& at, double& param, MSpace::Space space) const {
    MStatus s;
    closestPoint(at, &param, 1.0e-3, space, &s);
    return s;
}
MStatus MFnNurbsCurve::getParamAtPoint(const MPoint& at, double& param, double, MSpace::Space space) const { return getParamAtPoint(at, param, space); }
bool MFnNurbsCurve::isPointOnCurve(const MPoint& point, double tolerance, MSpace::Space space, MStatus* st) const {
    double param = 0.0;
    MStatus s = MS::kSuccess;
    MPoint p = closestPoint(point, &param, tolerance, space, &s);
    if (st) *st = s;
    return s == MS::kSuccess && p.distanceTo(point) <= tolerance;
}
bool MFnNurbsCurve::isParamOnCurve(double param, MStatus* st) const {
    double a = 0.0, b = 1.0;
    MStatus s = getKnotDomain(a, b);
    if (st) *st = s;
    return s && param >= a - 1.0e-12 && param <= b + 1.0e-12;
}
bool MFnNurbsCurve::isPlanar(MVector* planeNormal, MStatus* st) const {
    MPointArray cvs;
    MStatus s = getCVs(cvs);
    if (!s) {
        if (st) *st = s;
        return false;
    }
    MVector normal(0, 0, 1);
    bool have = false;
    for (unsigned int i = 2; i < cvs.length() && !have; ++i) {
        MVector a = cvs[i - 1] - cvs[0];
        MVector b = cvs[i] - cvs[0];
        MVector n = a ^ b;
        if (n.length() > 1.0e-10) {
            normal = n.normal();
            have = true;
        }
    }
    if (planeNormal) *planeNormal = normal;
    for (unsigned int i = 0; i < cvs.length(); ++i) {
        MVector d = cvs[i] - cvs[0];
        if (std::fabs(d * normal) > 1.0e-6) {
            if (st) *st = MS::kSuccess;
            return false;
        }
    }
    if (st) *st = MS::kSuccess;
    return true;
}
double MFnNurbsCurve::distanceToPoint(const MPoint& pt, MSpace::Space space, MStatus* st) const {
    MPoint p = closestPoint(pt, 0, 1.0e-3, space, st);
    if (st && !*st) return 0.0;
    return p.distanceTo(pt);
}
double MFnNurbsCurve::area(double, MStatus* st) const {
    MStatus s;
    Form f = form(&s);
    if (st) *st = s;
    if (s != MS::kSuccess || f == kOpen) return 0.0;
    MVector normal;
    if (!isPlanar(&normal)) return 0.0;
    double a = 0.0, b = 1.0;
    getKnotDomain(a, b);
    const int steps = 512;
    MPoint prev, first;
    double sum = 0.0;
    getPointAtParam(a, first);
    prev = first;
    for (int i = 1; i <= steps; ++i) {
        MPoint p;
        getPointAtParam(a + (b - a) * i / steps, p);
        sum += (MVector(prev) ^ MVector(p)) * normal;
        prev = p;
    }
    sum += (MVector(prev) ^ MVector(first)) * normal;
    return std::fabs(sum) * 0.5;
}
bool MFnNurbsCurve::hasHistoryOnCreate(MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return false;
}
MStatus MFnNurbsCurve::updateCurve() { return azLocal() || azCurve() ? MS::kSuccess : MS::kFailure; }
MStatus MFnNurbsCurve::removeKnot(double atThisParam, bool removeAll) {
    az::CurveData* d = azLocal();
    if (!d) return MS::kFailure;
    if (d->cvs.size() <= (size_t)d->degree + 1) return MS::kFailure;
    int removed = 0;
    for (size_t i = 0; i < d->knots.size();) {
        if (std::fabs(d->knots[i] - atThisParam) <= 1.0e-6) {
            int cvIndex = (int)i - d->degree;
            if (cvIndex < 0) cvIndex = 0;
            if (cvIndex >= (int)d->cvs.size() - 1) cvIndex = (int)d->cvs.size() - 1;
            d->knots.erase(d->knots.begin() + i);
            d->cvs.erase(d->cvs.begin() + cvIndex);
            ++removed;
            if (!removeAll) break;
        } else {
            ++i;
        }
    }
    return removed ? MS::kSuccess : MS::kFailure;
}
MObject MFnNurbsCurve::rebuild(unsigned int spans, unsigned int degree, unsigned int keepRange, unsigned int, bool keepEndPoints,
                               bool, bool, float, MStatus* st) const {
    if (spans < 1 || degree < 1) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    int nCvs = (int)spans + (int)degree;
    if (nCvs < (int)degree + 1) nCvs = (int)degree + 1;
    double a = 0.0, b = 1.0;
    MStatus s = getKnotDomain(a, b);
    if (!s) {
        if (st) *st = s;
        return MObject();
    }
    std::vector<MPoint> cvs(nCvs);
    for (int i = 0; i < nCvs; ++i) {
        MPoint p;
        getPointAtParam(a + (b - a) * i / (nCvs - 1), p);
        cvs[i] = p;
    }
    if (keepEndPoints && nCvs > 1) {
        getPointAtParam(a, cvs[0]);
        getPointAtParam(b, cvs[nCvs - 1]);
    }
    std::vector<double> knots = clampedUniformKnots(nCvs, (int)degree, keepRange ? a : 0.0, keepRange ? b : 1.0);
    if (st) *st = MS::kSuccess;
    return makeLocalCurveObject(cvs, knots, (int)degree, (int)form());
}

// ---------------------------------------------------------------------------------------------------------------------

MMeshSmoothOptions::MMeshSmoothOptions()
    : azDivisions(1), azSmoothness(1.0f), azSmoothUVs(false), azPropEdgeHardness(false), azKeepBorderEdge(false),
      azKeepHardEdge(false), azSmoothTriangles(true), azBoundaryRule(kLegacy), azVertexBoundary(kNone),
      azFaceVaryingBoundary(kNone), azCreaseMethod(kNormal), azSubdivisionType(kCatmullClark) {}
MMeshSmoothOptions::~MMeshSmoothOptions() {}
void MMeshSmoothOptions::setDivisions(int n, MStatus* st) { azDivisions = n; if (st) *st = MS::kSuccess; }
int MMeshSmoothOptions::divisions(MStatus* st) const { if (st) *st = MS::kSuccess; return azDivisions; }
void MMeshSmoothOptions::setSmoothness(float s, MStatus* st) { azSmoothness = s; if (st) *st = MS::kSuccess; }
float MMeshSmoothOptions::smoothness(MStatus* st) const { if (st) *st = MS::kSuccess; return azSmoothness; }
void MMeshSmoothOptions::setSmoothUVs(bool v, MStatus* st) { azSmoothUVs = v; if (st) *st = MS::kSuccess; }
bool MMeshSmoothOptions::smoothUVs(MStatus* st) const { if (st) *st = MS::kSuccess; return azSmoothUVs; }
void MMeshSmoothOptions::setPropEdgeHardness(bool v, MStatus* st) { azPropEdgeHardness = v; if (st) *st = MS::kSuccess; }
bool MMeshSmoothOptions::propEdgeHardness(MStatus* st) const { if (st) *st = MS::kSuccess; return azPropEdgeHardness; }
void MMeshSmoothOptions::setKeepBorderEdge(bool v, MStatus* st) { azKeepBorderEdge = v; if (st) *st = MS::kSuccess; }
bool MMeshSmoothOptions::keepBorderEdge(MStatus* st) const { if (st) *st = MS::kSuccess; return azKeepBorderEdge; }
void MMeshSmoothOptions::setKeepHardEdge(bool v, MStatus* st) { azKeepHardEdge = v; if (st) *st = MS::kSuccess; }
bool MMeshSmoothOptions::keepHardEdge(MStatus* st) const { if (st) *st = MS::kSuccess; return azKeepHardEdge; }
void MMeshSmoothOptions::setBoundaryRule(BoundaryRule r, MStatus* st) { azBoundaryRule = r; if (st) *st = MS::kSuccess; }
MMeshSmoothOptions::BoundaryRule MMeshSmoothOptions::boundaryRule(MStatus* st) const { if (st) *st = MS::kSuccess; return azBoundaryRule; }
void MMeshSmoothOptions::setOpenSubdivVertexBoundary(OpenSubdivVertexBoundary r, MStatus* st) { azVertexBoundary = r; if (st) *st = MS::kSuccess; }
MMeshSmoothOptions::OpenSubdivVertexBoundary MMeshSmoothOptions::openSubdivVertexBoundary(MStatus* st) const { if (st) *st = MS::kSuccess; return azVertexBoundary; }
void MMeshSmoothOptions::setOpenSubdivFaceVaryingBoundary(OpenSubdivVertexBoundary r, MStatus* st) { azFaceVaryingBoundary = r; if (st) *st = MS::kSuccess; }
MMeshSmoothOptions::OpenSubdivVertexBoundary MMeshSmoothOptions::openSubdivFaceVaryingBoundary(MStatus* st) const { if (st) *st = MS::kSuccess; return azFaceVaryingBoundary; }
void MMeshSmoothOptions::setOpenSubdivSmoothTriangles(bool v, MStatus* st) { azSmoothTriangles = v; if (st) *st = MS::kSuccess; }
bool MMeshSmoothOptions::openSubdivSmoothTriangles(MStatus* st) { if (st) *st = MS::kSuccess; return azSmoothTriangles; }
void MMeshSmoothOptions::setOpenSubdivCreaseMethod(OpenSubdivCreaseMethod m, MStatus* st) { azCreaseMethod = m; if (st) *st = MS::kSuccess; }
MMeshSmoothOptions::OpenSubdivCreaseMethod MMeshSmoothOptions::openSubdivCreaseMethod(MStatus* st) const { if (st) *st = MS::kSuccess; return azCreaseMethod; }
void MMeshSmoothOptions::setSubdivisionType(SubdivisionType t, MStatus* st) { azSubdivisionType = t; if (st) *st = MS::kSuccess; }
MMeshSmoothOptions::SubdivisionType MMeshSmoothOptions::subdivisionType(MStatus* st) const { if (st) *st = MS::kSuccess; return azSubdivisionType; }
void MMeshSmoothOptions::copy(const MMeshSmoothOptions& other) { *this = other; }

static MObject localMeshObject(const MeshData& from) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kMeshData;
    d->mesh = std::make_shared<MeshData>();
    MeshData& m = *d->mesh;
    m.owned = true;
    m.pointsEdited = true;
    m.points = from.points;
    m.counts = from.counts;
    m.connects = from.connects;
    m.edges = from.edges;
    m.cornerEdges = from.cornerEdges;
    m.cornerNormals = from.cornerNormals;
    m.pointNormals = from.pointNormals;
    m.normalLocks = from.normalLocks;
    m.hasUVs = from.hasUVs;
    m.cornerMaps = from.cornerMaps;
    m.mapUVs = from.mapUVs;
    m.uvCornerMaps = from.uvCornerMaps;
    m.uvValues = from.uvValues;
    m.currentUVSet = from.currentUVSet;
    m.holes = from.holes;
    m.rebuildEdges();
    return MObject(d);
}
static MObject faceComponent(int index) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kMeshPolygonComponent;
    d->ids.push_back(index);
    return MObject(d);
}

MFnMesh::MFnMesh() {}
MFnMesh::MFnMesh(const MObject& o, MStatus* st) {
    obj_ = o;
    if (o.azData() && o.azData()->mesh) {
        if (st) *st = MS::kSuccess;
        return;
    }
    // A mesh shape in the scene.
    int64_t id = nodeOf(o);
    if (id >= 0 && nodeHasFn(id, MFn::kMesh)) {
        MStatus s;
        nodeMesh_ = meshOfNode(id, &s);
        node_ = id;
        path_ = MDagPath::azOf(id);
        if (st) *st = s;
        return;
    }
    if (st) *st = MS::kInvalidParameter;
}
MFnMesh::MFnMesh(const MDagPath& path, MStatus* st) {
    MDagPath shape = path;
    if (!nodeHasFn(shape.azNode(), MFn::kMesh)) shape.extendToShape();
    *this = MFnMesh(shape.node(), st);
}
bool MFnMesh::azWorld(MMatrix& out) const {
    if (node_ < 0) return false;
    out = MDagPath::azOf(node_).inclusiveMatrix();
    return true;
}
MFn::Type MFnMesh::type() const { return MFn::kMesh; }

std::shared_ptr<MeshData> MFnMesh::azMesh(MStatus* st) const {
    std::shared_ptr<MeshData> m = nodeMesh_ ? nodeMesh_ : obj_.azData() ? obj_.azData()->mesh : std::shared_ptr<MeshData>();
    if (st) *st = m ? MS::kSuccess : MS::kFailure;
    return m;
}

int MFnMesh::numVertices(MStatus* st) const { std::shared_ptr<MeshData> m = azMesh(st); return m ? (int)m->get().point_count : 0; }
int MFnMesh::numPolygons(MStatus* st) const { std::shared_ptr<MeshData> m = azMesh(st); return m ? (int)m->get().face_count : 0; }
int MFnMesh::numEdges(MStatus* st) const { std::shared_ptr<MeshData> m = azMesh(st); return m ? (int)m->get().edge_count : 0; }
int MFnMesh::numFaceVertices(MStatus* st) const { std::shared_ptr<MeshData> m = azMesh(st); return m ? (int)m->get().corner_count : 0; }
int MFnMesh::polygonVertexCount(int polygon, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m || polygon < 0 || (size_t)polygon >= m->get().face_count) return 0;
    return (int)m->get().counts[polygon];
}
MStatus MFnMesh::getVertices(MIntArray& counts, MIntArray& connects) const {
    std::shared_ptr<MeshData> m = azMesh();
    counts.clear();
    connects.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    for (size_t f = 0; f < a.face_count; ++f) counts.append((int)a.counts[f]);
    for (size_t c = 0; c < a.corner_count; ++c) connects.append((int)a.connects[c]);
    return MS::kSuccess;
}
MStatus MFnMesh::getPolygonVertices(int polygon, MIntArray& out) const {
    std::shared_ptr<MeshData> m = azMesh();
    out.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    if (polygon < 0 || (size_t)polygon >= a.face_count) return MS::kInvalidParameter;
    size_t first = 0;
    for (int f = 0; f < polygon; ++f) first += (size_t)a.counts[f];
    for (int64_t k = 0; k < a.counts[polygon]; ++k) out.append((int)a.connects[first + k]);
    return MS::kSuccess;
}
static const double* pointsOf(const std::shared_ptr<MeshData>& m, size_t* count) {
    if (m->pointsEdited) { *count = m->points.size() / 3; return m->points.data(); }
    const AzMeshArrays& a = m->get();
    *count = a.point_count;
    return a.points;
}
// The matrix a space asks for: the shape's world matrix for world space, when the mesh is a shape's.
static bool spaceMatrix(const MFnMesh& fn, MSpace::Space space, MMatrix& m) {
    return (space == MSpace::kWorld || space == MSpace::kPostTransform) && fn.azWorld(m);
}
MStatus MFnMesh::getPoint(int vertex, MPoint& out, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    size_t n;
    const double* p = pointsOf(m, &n);
    if (vertex < 0 || (size_t)vertex >= n) return MS::kInvalidParameter;
    out = MPoint(p[vertex * 3], p[vertex * 3 + 1], p[vertex * 3 + 2]);
    MMatrix w;
    if (spaceMatrix(*this, space, w)) out = out * w;
    return MS::kSuccess;
}
MStatus MFnMesh::getPoints(MPointArray& out, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    out.clear();
    if (!m) return MS::kFailure;
    size_t n;
    const double* p = pointsOf(m, &n);
    MMatrix w;
    bool world = spaceMatrix(*this, space, w);
    for (size_t k = 0; k < n; ++k) {
        MPoint q(p[k * 3], p[k * 3 + 1], p[k * 3 + 2]);
        out.append(world ? q * w : q);
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getPoints(MFloatPointArray& out, MSpace::Space space) const {
    MPointArray pts;
    out.clear();
    MStatus st = getPoints(pts, space);
    for (unsigned int k = 0; k < pts.length(); ++k) out.append(MFloatPoint((float)pts[k].x, (float)pts[k].y, (float)pts[k].z));
    return st;
}
MStatus MFnMesh::setPoint(int vertex, const MPoint& p, MSpace::Space) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->loadPoints();
    if (vertex < 0 || (size_t)vertex * 3 + 2 >= m->points.size()) return MS::kInvalidParameter;
    m->points[vertex * 3] = p.x;
    m->points[vertex * 3 + 1] = p.y;
    m->points[vertex * 3 + 2] = p.z;
    m->pointsEdited = true;
    return MS::kSuccess;
}
MStatus MFnMesh::setPoints(MPointArray& pts, MSpace::Space) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->loadPoints();
    if ((size_t)pts.length() * 3 != m->points.size()) return MS::kInvalidParameter;
    for (unsigned int k = 0; k < pts.length(); ++k) {
        m->points[k * 3] = pts[k].x;
        m->points[k * 3 + 1] = pts[k].y;
        m->points[k * 3 + 2] = pts[k].z;
    }
    m->pointsEdited = true;
    return MS::kSuccess;
}
// A normal into world space: through the inverse transpose, so a scaled shape keeps its normals square to its faces.
static MVector worldNormal(const MVector& n, const MMatrix& w) {
    MMatrix it = w.inverse().transpose();
    MVector r(n.x * it(0, 0) + n.y * it(1, 0) + n.z * it(2, 0), n.x * it(0, 1) + n.y * it(1, 1) + n.z * it(2, 1), n.x * it(0, 2) + n.y * it(1, 2) + n.z * it(2, 2));
    return r.normal();
}
MStatus MFnMesh::getVertexNormal(int vertex, MVector& out, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    if (vertex < 0 || (size_t)vertex >= a.point_count || !a.point_normals) return MS::kInvalidParameter;
    out = MVector(a.point_normals[vertex * 3], a.point_normals[vertex * 3 + 1], a.point_normals[vertex * 3 + 2]);
    MMatrix w;
    if (spaceMatrix(*this, space, w)) out = worldNormal(out, w);
    return MS::kSuccess;
}
MStatus MFnMesh::getVertexNormal(int vertex, bool, MVector& out, MSpace::Space space) const { return getVertexNormal(vertex, out, space); }
MStatus MFnMesh::getVertexNormals(bool, MFloatVectorArray& out, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    out.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    if (!a.point_normals) return MS::kFailure;
    MMatrix w;
    bool world = spaceMatrix(*this, space, w);
    for (size_t k = 0; k < a.point_count; ++k) {
        MVector n(a.point_normals[k * 3], a.point_normals[k * 3 + 1], a.point_normals[k * 3 + 2]);
        if (world) n = worldNormal(n, w);
        out.append(MFloatVector((float)n.x, (float)n.y, (float)n.z));
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getNormals(MFloatVectorArray& out, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    out.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    if (!a.corner_normals) return MS::kFailure;
    MMatrix w;
    bool world = spaceMatrix(*this, space, w);
    for (size_t k = 0; k < a.corner_count; ++k) {
        MVector n(a.corner_normals[k * 3], a.corner_normals[k * 3 + 1], a.corner_normals[k * 3 + 2]);
        if (world) n = worldNormal(n, w);
        out.append(MFloatVector((float)n.x, (float)n.y, (float)n.z));
    }
    return MS::kSuccess;
}
MObject MFnMesh::create(int numVertices, int numPolygons, const MPointArray& vertexArray,
                        const MIntArray& polygonCounts, const MIntArray& polygonConnects, const MObject&, MStatus* st) {
    if (numVertices < 0 || numPolygons < 0 || (int)vertexArray.length() < numVertices ||
        (int)polygonCounts.length() != numPolygons || polygonConnects.length() == 0) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kMeshData;
    d->mesh = std::make_shared<MeshData>();
    MeshData& m = *d->mesh;
    m.owned = true;
    m.pointsEdited = true;
    for (int i = 0; i < numVertices; ++i) {
        m.points.push_back(vertexArray[i].x);
        m.points.push_back(vertexArray[i].y);
        m.points.push_back(vertexArray[i].z);
    }
    for (int i = 0; i < numPolygons; ++i) m.counts.push_back(polygonCounts[i]);
    for (unsigned int i = 0; i < polygonConnects.length(); ++i) m.connects.push_back(polygonConnects[i]);
    m.rebuildEdges();
    if (st) *st = MS::kSuccess;
    return MObject(d);
}
MObject MFnMesh::create(int numVertices, int numPolygons, const MFloatPointArray& vertexArray,
                        const MIntArray& polygonCounts, const MIntArray& polygonConnects, const MObject& parent,
                        MStatus* st) {
    MPointArray points;
    for (unsigned int i = 0; i < vertexArray.length(); ++i)
        points.append(MPoint(vertexArray[i].x, vertexArray[i].y, vertexArray[i].z));
    return create(numVertices, numPolygons, points, polygonCounts, polygonConnects, parent, st);
}
MObject MFnMesh::create(int numVertices, int numPolygons, const MPointArray& vertexArray,
                        const MIntArray& polygonCounts, const MIntArray& polygonConnects, const MFloatArray& uArray,
                        const MFloatArray& vArray, const MObject& parent, MStatus* st) {
    MObject out = create(numVertices, numPolygons, vertexArray, polygonCounts, polygonConnects, parent, st);
    if (!out.azData() || !out.azData()->mesh) return out;
    MeshData& m = *out.azData()->mesh;
    size_t corners = m.connects.size();
    if (uArray.length() == corners && vArray.length() == corners) {
        m.hasUVs = true;
        m.currentUVSet = "map1";
        m.cornerMaps.clear();
        m.mapUVs.clear();
        for (size_t i = 0; i < corners; ++i) {
            m.cornerMaps.push_back((int64_t)i);
            m.mapUVs.push_back(uArray[(unsigned int)i]);
            m.mapUVs.push_back(vArray[(unsigned int)i]);
        }
        m.uvCornerMaps[m.currentUVSet] = m.cornerMaps;
        m.uvValues[m.currentUVSet] = m.mapUVs;
    }
    if (st) *st = MS::kSuccess;
    return out;
}

static MVector faceNormalOf(const MeshData& m, size_t cornerStart, int64_t count) {
    MVector n(0, 0, 0);
    for (int64_t i = 0; i < count; ++i) {
        int64_t a = m.connects[cornerStart + i], b = m.connects[cornerStart + (i + 1) % count];
        const double* p = &m.points[a * 3];
        const double* q = &m.points[b * 3];
        n.x += (p[1] - q[1]) * (p[2] + q[2]);
        n.y += (p[2] - q[2]) * (p[0] + q[0]);
        n.z += (p[0] - q[0]) * (p[1] + q[1]);
    }
    return n.normal();
}
static void ensureNormals(MeshData& m) {
    if (m.cornerNormals.size() == m.connects.size() * 3 && m.pointNormals.size() == m.points.size())
        return;
    m.cornerNormals.assign(m.connects.size() * 3, 0.0);
    m.pointNormals.assign(m.points.size(), 0.0);
    std::vector<int> counts(m.points.size() / 3, 0);
    size_t c = 0;
    for (size_t f = 0; f < m.counts.size(); ++f) {
        MVector n = faceNormalOf(m, c, m.counts[f]);
        for (int64_t k = 0; k < m.counts[f]; ++k) {
            int64_t v = m.connects[c + k];
            m.cornerNormals[(c + k) * 3] = n.x;
            m.cornerNormals[(c + k) * 3 + 1] = n.y;
            m.cornerNormals[(c + k) * 3 + 2] = n.z;
            m.pointNormals[v * 3] += n.x;
            m.pointNormals[v * 3 + 1] += n.y;
            m.pointNormals[v * 3 + 2] += n.z;
            ++counts[v];
        }
        c += (size_t)m.counts[f];
    }
    for (size_t v = 0; v < counts.size(); ++v) {
        if (!counts[v]) continue;
        m.pointNormals[v * 3] /= counts[v];
        m.pointNormals[v * 3 + 1] /= counts[v];
        m.pointNormals[v * 3 + 2] /= counts[v];
    }
    m.normalLocks.assign(m.connects.size(), 0);
}
static int cornerOf(const MeshData& m, int face, int vertex) {
    if (face < 0 || (size_t)face >= m.counts.size() || vertex < 0 || vertex >= m.counts[face]) return -1;
    size_t c = 0;
    for (int f = 0; f < face; ++f) c += (size_t)m.counts[f];
    return (int)(c + (size_t)vertex);
}
static MVector cornerNormalAt(const MeshData& m, int corner) {
    if (corner < 0 || (size_t)corner * 3 + 2 >= m.cornerNormals.size()) return MVector();
    return MVector(m.cornerNormals[corner * 3], m.cornerNormals[corner * 3 + 1], m.cornerNormals[corner * 3 + 2]);
}
static void faceUVs(const MeshData& m, int face, std::vector<float>& u, std::vector<float>& v) {
    u.clear();
    v.clear();
    const std::vector<int64_t>* maps = &m.cornerMaps;
    const std::vector<double>* values = &m.mapUVs;
    std::map<std::string, std::vector<int64_t> >::const_iterator cm = m.uvCornerMaps.find(m.currentUVSet);
    std::map<std::string, std::vector<double> >::const_iterator cv = m.uvValues.find(m.currentUVSet);
    if (cm != m.uvCornerMaps.end()) maps = &cm->second;
    if (cv != m.uvValues.end()) values = &cv->second;
    size_t c = 0;
    for (int f = 0; f < face; ++f) c += (size_t)m.counts[f];
    for (int64_t k = 0; k < m.counts[face]; ++k) {
        int64_t id = (c + k) < maps->size() ? (*maps)[c + k] : -1;
        u.push_back(id >= 0 && (size_t)id * 2 + 1 < values->size() ? (float)(*values)[id * 2] : 0.0f);
        v.push_back(id >= 0 && (size_t)id * 2 + 1 < values->size() ? (float)(*values)[id * 2 + 1] : 0.0f);
    }
}
static bool cornerTangent(const MeshData& m, int corner, MVector& tangent, MVector& binormal) {
    int face = -1;
    size_t c = 0;
    for (size_t f = 0; f < m.counts.size(); ++f) {
        if ((size_t)corner < c + (size_t)m.counts[f]) {
            face = (int)f;
            break;
        }
        c += (size_t)m.counts[f];
    }
    if (face < 0) return false;
    std::vector<float> u, v;
    faceUVs(m, face, u, v);
    int local = corner - (int)c;
    MVector n = cornerNormalAt(m, corner);
    if (u.size() < 3) {
        int64_t a = m.connects[c], b = m.connects[c + (local + 1) % m.counts[face]];
        tangent = (MPoint(m.points[b * 3], m.points[b * 3 + 1], m.points[b * 3 + 2]) -
                   MPoint(m.points[a * 3], m.points[a * 3 + 1], m.points[a * 3 + 2])).normal();
        binormal = n ^ tangent;
        return true;
    }
    int i0 = local, i1 = (local + 1) % (int)u.size(), i2 = (local + 2) % (int)u.size();
    int64_t a = m.connects[c + i0], b = m.connects[c + i1], d = m.connects[c + i2];
    MPoint pa(m.points[a * 3], m.points[a * 3 + 1], m.points[a * 3 + 2]);
    MPoint pb(m.points[b * 3], m.points[b * 3 + 1], m.points[b * 3 + 2]);
    MPoint pd(m.points[d * 3], m.points[d * 3 + 1], m.points[d * 3 + 2]);
    MVector e1 = pb - pa, e2 = pd - pa;
    double du1 = u[i1] - u[i0], dv1 = v[i1] - v[i0];
    double du2 = u[i2] - u[i0], dv2 = v[i2] - v[i0];
    double denom = du1 * dv2 - du2 * dv1;
    if (std::fabs(denom) < 1.0e-12) {
        tangent = e1.normal();
    } else {
        tangent = (e1 * dv2 - e2 * dv1) / denom;
        tangent = tangent - n * (tangent * n);
        tangent.normalize();
    }
    binormal = (n ^ tangent).normal();
    return true;
}

int MFnMesh::numNormals(MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m) return 0;
    m->makeEditable();
    ensureNormals(*m);
    return (int)m->connects.size();
}
const float* MFnMesh::getRawNormals(MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m) return 0;
    m->makeEditable();
    ensureNormals(*m);
    rawNormals_.assign(m->cornerNormals.begin(), m->cornerNormals.end());
    return rawNormals_.empty() ? 0 : rawNormals_.data();
}
MStatus MFnMesh::setNormals(MFloatVectorArray& normals, MSpace::Space) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    if (normals.length() == m->connects.size()) {
        for (unsigned int i = 0; i < normals.length(); ++i) {
            m->cornerNormals[i * 3] = normals[i].x;
            m->cornerNormals[i * 3 + 1] = normals[i].y;
            m->cornerNormals[i * 3 + 2] = normals[i].z;
        }
        return MS::kSuccess;
    }
    if (normals.length() == m->points.size() / 3) {
        for (size_t c = 0; c < m->connects.size(); ++c) {
            int64_t v = m->connects[c];
            m->cornerNormals[c * 3] = normals[(unsigned int)v].x;
            m->cornerNormals[c * 3 + 1] = normals[(unsigned int)v].y;
            m->cornerNormals[c * 3 + 2] = normals[(unsigned int)v].z;
        }
        return MS::kSuccess;
    }
    return MS::kInvalidParameter;
}
MStatus MFnMesh::getFaceVertexNormal(int faceIndex, int vertexIndex, MVector& normal, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    int c = cornerOf(*m, faceIndex, vertexIndex);
    if (c < 0) return MS::kInvalidParameter;
    normal = cornerNormalAt(*m, c);
    MMatrix w;
    if (spaceMatrix(*this, space, w)) normal = worldNormal(normal, w);
    return MS::kSuccess;
}
MStatus MFnMesh::getFaceVertexNormals(int faceIndex, MFloatVectorArray& normals, MSpace::Space space) const {
    std::shared_ptr<MeshData> m = azMesh();
    normals.clear();
    if (!m || faceIndex < 0 || (size_t)faceIndex >= m->counts.size()) return MS::kInvalidParameter;
    m->makeEditable();
    ensureNormals(*m);
    for (int64_t k = 0; k < m->counts[faceIndex]; ++k) {
        MVector n;
        getFaceVertexNormal(faceIndex, (int)k, n, space);
        normals.append(MFloatVector((float)n.x, (float)n.y, (float)n.z));
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getNormalIds(MIntArray& normalIdCounts, MIntArray& normalIds) const {
    std::shared_ptr<MeshData> m = azMesh();
    normalIdCounts.clear();
    normalIds.clear();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (size_t f = 0; f < m->counts.size(); ++f) normalIdCounts.append((int)m->counts[f]);
    for (size_t c = 0; c < m->connects.size(); ++c) normalIds.append((int)c);
    return MS::kSuccess;
}
MStatus MFnMesh::getFaceNormalIds(int faceIndex, MIntArray& normals) const {
    normals.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || faceIndex < 0 || (size_t)faceIndex >= m->counts.size()) return MS::kInvalidParameter;
    size_t c = 0;
    for (int f = 0; f < faceIndex; ++f) c += (size_t)m->counts[f];
    for (int64_t k = 0; k < m->counts[faceIndex]; ++k) normals.append((int)(c + k));
    return MS::kSuccess;
}
MStatus MFnMesh::setFaceVertexNormal(MVector& normal, int faceIndex, int vertexIndex, MSpace::Space, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    int c = cornerOf(*m, faceIndex, vertexIndex);
    if (c < 0) return MS::kInvalidParameter;
    m->cornerNormals[c * 3] = normal.x;
    m->cornerNormals[c * 3 + 1] = normal.y;
    m->cornerNormals[c * 3 + 2] = normal.z;
    return MS::kSuccess;
}
MStatus MFnMesh::setVertexNormal(MVector& normal, int vertexIndex, MSpace::Space, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || vertexIndex < 0 || (size_t)vertexIndex * 3 + 2 >= m->points.size()) return MS::kInvalidParameter;
    m->makeEditable();
    ensureNormals(*m);
    m->pointNormals[vertexIndex * 3] = normal.x;
    m->pointNormals[vertexIndex * 3 + 1] = normal.y;
    m->pointNormals[vertexIndex * 3 + 2] = normal.z;
    for (size_t c = 0; c < m->connects.size(); ++c) {
        if (m->connects[c] != vertexIndex) continue;
        m->cornerNormals[c * 3] = normal.x;
        m->cornerNormals[c * 3 + 1] = normal.y;
        m->cornerNormals[c * 3 + 2] = normal.z;
    }
    return MS::kSuccess;
}
MStatus MFnMesh::setFaceVertexNormals(MVectorArray& normalArray, MIntArray& faceList, MIntArray& vertexList,
                                      MSpace::Space space) {
    if (normalArray.length() != faceList.length() || faceList.length() != vertexList.length())
        return MS::kInvalidParameter;
    for (unsigned int i = 0; i < normalArray.length(); ++i)
        if (setFaceVertexNormal(normalArray[i], faceList[i], vertexList[i], space) != MS::kSuccess)
            return MS::kInvalidParameter;
    return MS::kSuccess;
}
MStatus MFnMesh::setVertexNormals(MVectorArray& normalArray, MIntArray& vertexList, MSpace::Space space) {
    if (normalArray.length() != vertexList.length()) return MS::kInvalidParameter;
    for (unsigned int i = 0; i < normalArray.length(); ++i)
        if (setVertexNormal(normalArray[i], vertexList[i], space) != MS::kSuccess) return MS::kInvalidParameter;
    return MS::kSuccess;
}
bool MFnMesh::isNormalLocked(int normalId, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || normalId < 0 || (size_t)normalId >= m->connects.size()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    m->makeEditable();
    ensureNormals(*m);
    if (st) *st = MS::kSuccess;
    return normalId < (int)m->normalLocks.size() && m->normalLocks[normalId] != 0;
}
static void setLocks(MeshData& m, int corner, bool locked) {
    if (corner < 0) return;
    if (m.normalLocks.size() < m.connects.size()) m.normalLocks.resize(m.connects.size(), 0);
    m.normalLocks[corner] = locked ? 1 : 0;
}
MStatus MFnMesh::lockVertexNormals(MIntArray& vertexList) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (unsigned int i = 0; i < vertexList.length(); ++i)
        for (size_t c = 0; c < m->connects.size(); ++c)
            if (m->connects[c] == vertexList[i]) setLocks(*m, (int)c, true);
    return MS::kSuccess;
}
MStatus MFnMesh::lockFaceVertexNormals(MIntArray& faceList, MIntArray& vertexList) {
    if (faceList.length() != vertexList.length()) return MS::kInvalidParameter;
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (unsigned int i = 0; i < faceList.length(); ++i) setLocks(*m, cornerOf(*m, faceList[i], vertexList[i]), true);
    return MS::kSuccess;
}
MStatus MFnMesh::unlockVertexNormals(MIntArray& vertexList) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (unsigned int i = 0; i < vertexList.length(); ++i)
        for (size_t c = 0; c < m->connects.size(); ++c)
            if (m->connects[c] == vertexList[i]) setLocks(*m, (int)c, false);
    return MS::kSuccess;
}
MStatus MFnMesh::unlockFaceVertexNormals(MIntArray& faceList, MIntArray& vertexList) {
    if (faceList.length() != vertexList.length()) return MS::kInvalidParameter;
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (unsigned int i = 0; i < faceList.length(); ++i) setLocks(*m, cornerOf(*m, faceList[i], vertexList[i]), false);
    return MS::kSuccess;
}
int MFnMesh::getTangentId(int faceIndex, int vertexIndex, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) {
        if (st) *st = MS::kFailure;
        return -1;
    }
    int c = cornerOf(*m, faceIndex, vertexIndex);
    if (st) *st = c < 0 ? MS::kInvalidParameter : MS::kSuccess;
    return c;
}
MStatus MFnMesh::getTangents(MFloatVectorArray& tangents, MSpace::Space, const MString*) const {
    std::shared_ptr<MeshData> m = azMesh();
    tangents.clear();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (size_t c = 0; c < m->connects.size(); ++c) {
        MVector t, b;
        if (!cornerTangent(*m, (int)c, t, b)) return MS::kFailure;
        tangents.append(MFloatVector((float)t.x, (float)t.y, (float)t.z));
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getFaceVertexTangent(int faceIndex, int vertexIndex, MVector& tangent, MSpace::Space,
                                      const MString*) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    int c = cornerOf(*m, faceIndex, vertexIndex);
    MVector b;
    return c >= 0 && cornerTangent(*m, c, tangent, b) ? MS::kSuccess : MS::kInvalidParameter;
}
MStatus MFnMesh::getFaceVertexTangents(int faceIndex, MFloatVectorArray& tangents, MSpace::Space, const MString*) const {
    tangents.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || faceIndex < 0 || (size_t)faceIndex >= m->counts.size()) return MS::kInvalidParameter;
    for (int64_t k = 0; k < m->counts[faceIndex]; ++k) {
        MVector t;
        MStatus s = getFaceVertexTangent(faceIndex, (int)k, t);
        if (!s) return s;
        tangents.append(MFloatVector((float)t.x, (float)t.y, (float)t.z));
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getBinormals(MFloatVectorArray& binormals, MSpace::Space, const MString*) const {
    std::shared_ptr<MeshData> m = azMesh();
    binormals.clear();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    for (size_t c = 0; c < m->connects.size(); ++c) {
        MVector t, b;
        if (!cornerTangent(*m, (int)c, t, b)) return MS::kFailure;
        binormals.append(MFloatVector((float)b.x, (float)b.y, (float)b.z));
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getFaceVertexBinormal(int faceIndex, int vertexIndex, MVector& binormal, MSpace::Space,
                                       const MString*) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    ensureNormals(*m);
    int c = cornerOf(*m, faceIndex, vertexIndex);
    MVector t;
    return c >= 0 && cornerTangent(*m, c, t, binormal) ? MS::kSuccess : MS::kInvalidParameter;
}
MStatus MFnMesh::getFaceVertexBinormals(int faceIndex, MFloatVectorArray& binormals, MSpace::Space,
                                        const MString*) const {
    binormals.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || faceIndex < 0 || (size_t)faceIndex >= m->counts.size()) return MS::kInvalidParameter;
    for (int64_t k = 0; k < m->counts[faceIndex]; ++k) {
        MVector b;
        MStatus s = getFaceVertexBinormal(faceIndex, (int)k, b);
        if (!s) return s;
        binormals.append(MFloatVector((float)b.x, (float)b.y, (float)b.z));
    }
    return MS::kSuccess;
}
bool MFnMesh::isRightHandedTangent(int tangentId, const MString*, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || tangentId < 0 || (size_t)tangentId >= m->connects.size()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    m->makeEditable();
    ensureNormals(*m);
    MVector t, b;
    bool ok = cornerTangent(*m, tangentId, t, b);
    if (st) *st = ok ? MS::kSuccess : MS::kFailure;
    MVector n = cornerNormalAt(*m, tangentId);
    return ok && ((n ^ t) * b) > 0;
}

MStatus MFnMesh::getTriangles(MIntArray& counts, MIntArray& verts) const {
    std::shared_ptr<MeshData> m = azMesh();
    counts.clear();
    verts.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    size_t c = 0;
    for (size_t f = 0; f < a.face_count; ++f) {
        int n = (int)a.counts[f];
        counts.append(n >= 3 ? n - 2 : 0);
        for (int t = 1; t + 1 < n; ++t) {
            verts.append((int)a.connects[c]);
            verts.append((int)a.connects[c + t]);
            verts.append((int)a.connects[c + t + 1]);
        }
        c += (size_t)n;
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getPolygonTriangleVertices(int polygon, int triangle, int v[3]) const {
    MIntArray corners;
    MStatus st = getPolygonVertices(polygon, corners);
    if (!st) return st;
    if (triangle < 0 || triangle + 2 >= (int)corners.length()) return MS::kInvalidParameter;
    v[0] = corners[0];
    v[1] = corners[triangle + 1];
    v[2] = corners[triangle + 2];
    return MS::kSuccess;
}
MMeshIsectAccelParams MFnMesh::uniformGridParams(int, int, int) { return MMeshIsectAccelParams(); }
MMeshIsectAccelParams MFnMesh::autoUniformGridParams() { return MMeshIsectAccelParams(); }

bool MFnMesh::closestIntersection(const MFloatPoint& src, const MFloatVector& dirIn, const MIntArray*, const MIntArray*, bool, MSpace::Space, float maxParam, bool both, MMeshIsectAccelParams*, MFloatPoint& hitPoint, float* hitRayParam, int* hitFace, int* hitTriangle, float* hitBary1, float* hitBary2, float tolerance, MStatus* st) {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m) return false;
    size_t n;
    const double* p = pointsOf(m, &n);
    const AzMeshArrays& a = m->get();
    double len = std::sqrt((double)dirIn.x * dirIn.x + (double)dirIn.y * dirIn.y + (double)dirIn.z * dirIn.z);
    if (len < 1.0e-12) return false;
    const double o[3] = {src.x, src.y, src.z};
    const double d[3] = {dirIn.x / len, dirIn.y / len, dirIn.z / len};
    double best = 1.0e300;
    int bestFace = -1, bestTri = -1;
    double bestU = 0, bestV = 0;
    size_t first = 0;
    for (size_t f = 0; f < a.face_count; ++f) {
        size_t count = (size_t)a.counts[f];
        // A fan from the face's first corner.
        for (size_t k = 1; k + 1 < count; ++k) {
            const int64_t ia = a.connects[first], ib = a.connects[first + k], ic = a.connects[first + k + 1];
            if ((size_t)ia >= n || (size_t)ib >= n || (size_t)ic >= n) continue;
            const double* A = p + ia * 3;
            const double* B = p + ib * 3;
            const double* C = p + ic * 3;
            const double e1[3] = {B[0] - A[0], B[1] - A[1], B[2] - A[2]};
            const double e2[3] = {C[0] - A[0], C[1] - A[1], C[2] - A[2]};
            const double pv[3] = {d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]};
            const double det = e1[0] * pv[0] + e1[1] * pv[1] + e1[2] * pv[2];
            if (std::fabs(det) < 1.0e-14) continue;
            const double inv = 1.0 / det;
            const double tv[3] = {o[0] - A[0], o[1] - A[1], o[2] - A[2]};
            const double u = (tv[0] * pv[0] + tv[1] * pv[1] + tv[2] * pv[2]) * inv;
            if (u < -tolerance || u > 1.0 + tolerance) continue;
            const double qv[3] = {tv[1] * e1[2] - tv[2] * e1[1], tv[2] * e1[0] - tv[0] * e1[2], tv[0] * e1[1] - tv[1] * e1[0]};
            const double v = (d[0] * qv[0] + d[1] * qv[1] + d[2] * qv[2]) * inv;
            if (v < -tolerance || u + v > 1.0 + tolerance) continue;
            const double t = (e2[0] * qv[0] + e2[1] * qv[1] + e2[2] * qv[2]) * inv;
            if (!both && t < 0.0) continue;
            if (std::fabs(t) > maxParam) continue;
            if (std::fabs(t) < std::fabs(best)) {
                best = t;
                bestFace = (int)f;
                bestTri = (int)(k - 1);
                bestU = u;
                bestV = v;
            }
        }
        first += count;
    }
    if (bestFace < 0) return false;
    hitPoint = MFloatPoint((float)(o[0] + d[0] * best), (float)(o[1] + d[1] * best), (float)(o[2] + d[2] * best));
    if (hitRayParam) *hitRayParam = (float)best;
    if (hitFace) *hitFace = bestFace;
    if (hitTriangle) *hitTriangle = bestTri;
    if (hitBary1) *hitBary1 = (float)(1.0 - bestU - bestV);
    if (hitBary2) *hitBary2 = (float)bestU;
    return true;
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnMesh: edges, face normals and UVs

MStatus MFnMesh::getEdgeVertices(int edge, int2& out) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    if (edge < 0 || (size_t)edge >= a.edge_count) return MS::kInvalidParameter;
    out[0] = (int)a.edges[edge * 2];
    out[1] = (int)a.edges[edge * 2 + 1];
    return MS::kSuccess;
}
MStatus MFnMesh::azCornerEdges(MIntArray& out) const {
    std::shared_ptr<MeshData> m = azMesh();
    out.clear();
    if (!m) return MS::kFailure;
    const AzMeshArrays& a = m->get();
    for (size_t c = 0; c < a.corner_count; ++c) out.append(a.corner_edges ? (int)a.corner_edges[c] : -1);
    return MS::kSuccess;
}
// Adds a point unless a point within the tolerance is already there.
static int meshVertex(MeshData& m, const MPoint& p, bool merge, double tolerance) {
    if (merge) {
        for (size_t i = 0; i < m.points.size() / 3; ++i) {
            double dx = m.points[i * 3] - p.x, dy = m.points[i * 3 + 1] - p.y, dz = m.points[i * 3 + 2] - p.z;
            if (dx * dx + dy * dy + dz * dz <= tolerance * tolerance) return (int)i;
        }
    }
    m.points.push_back(p.x);
    m.points.push_back(p.y);
    m.points.push_back(p.z);
    return (int)m.points.size() / 3 - 1;
}
static bool faceListHas(const MIntArray& list, int face) {
    for (unsigned int i = 0; i < list.length(); ++i)
        if (list[i] == face) return true;
    return false;
}
static std::vector<int64_t> faceCorners(const MeshData& m, int face) {
    std::vector<int64_t> out;
    size_t c = 0;
    for (int f = 0; f < face; ++f) c += (size_t)m.counts[f];
    for (int64_t k = 0; k < m.counts[face]; ++k) out.push_back(m.connects[c + k]);
    return out;
}
static void appendFace(MeshData& m, const std::vector<int64_t>& corners) {
    m.counts.push_back((int64_t)corners.size());
    for (size_t i = 0; i < corners.size(); ++i) m.connects.push_back(corners[i]);
}

MObject MFnMesh::addPolygon(const MPointArray& vertexArray, bool mergeVertices, double tolerance, const MObject&,
                            MStatus* st) {
    int faceIndex = -1;
    MObject out = addPolygon(vertexArray, faceIndex, mergeVertices, tolerance, MObject::kNullObj, st);
    return out;
}
MObject MFnMesh::addPolygon(const MPointArray& vertexArray, int& faceIndex, bool mergeVertices, double tolerance,
                            const MObject&, MStatus* st) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || vertexArray.length() < 3) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    m->makeEditable();
    std::vector<int64_t> corners;
    for (unsigned int i = 0; i < vertexArray.length(); ++i)
        corners.push_back(meshVertex(*m, vertexArray[i], mergeVertices, tolerance));
    appendFace(*m, corners);
    m->rebuildEdges();
    faceIndex = (int)m->counts.size() - 1;
    if (st) *st = MS::kSuccess;
    return faceComponent(faceIndex);
}
MObject MFnMesh::addPolygon(const MPointArray& vertexArray, const MIntArray& loopCounts, int& faceIndex,
                            bool mergeVertices, double tolerance, const MObject&, MStatus* st) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || loopCounts.length() == 0 || loopCounts[0] < 3) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    m->makeEditable();
    std::vector<int64_t> all;
    for (unsigned int i = 0; i < vertexArray.length(); ++i)
        all.push_back(meshVertex(*m, vertexArray[i], mergeVertices, tolerance));
    std::vector<int64_t> outer(all.begin(), all.begin() + loopCounts[0]);
    appendFace(*m, outer);
    faceIndex = (int)m->counts.size() - 1;
    size_t at = loopCounts[0];
    std::vector<std::vector<int64_t> > holes;
    for (unsigned int i = 1; i < loopCounts.length() && at + loopCounts[i] <= all.size(); ++i) {
        holes.push_back(std::vector<int64_t>(all.begin() + at, all.begin() + at + loopCounts[i]));
        at += loopCounts[i];
    }
    if (!holes.empty()) m->holes[faceIndex] = holes;
    m->rebuildEdges();
    if (st) *st = MS::kSuccess;
    return faceComponent(faceIndex);
}
MStatus MFnMesh::addHoles(int faceIndex, const MPointArray& vertexArray, const MIntArray& loopCounts, bool mergeVertices,
                          double tolerance) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || faceIndex < 0 || (size_t)faceIndex >= m->counts.size()) return MS::kInvalidParameter;
    m->makeEditable();
    std::vector<int64_t> all;
    for (unsigned int i = 0; i < vertexArray.length(); ++i)
        all.push_back(meshVertex(*m, vertexArray[i], mergeVertices, tolerance));
    size_t at = 0;
    for (unsigned int i = 0; i < loopCounts.length() && at + loopCounts[i] <= all.size(); ++i) {
        m->holes[faceIndex].push_back(std::vector<int64_t>(all.begin() + at, all.begin() + at + loopCounts[i]));
        at += loopCounts[i];
    }
    return MS::kSuccess;
}
MStatus MFnMesh::deleteFace(int index, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || index < 0 || (size_t)index >= m->counts.size()) return MS::kInvalidParameter;
    m->makeEditable();
    size_t first = 0;
    for (int f = 0; f < index; ++f) first += (size_t)m->counts[f];
    m->connects.erase(m->connects.begin() + first, m->connects.begin() + first + (size_t)m->counts[index]);
    m->counts.erase(m->counts.begin() + index);
    m->holes.clear();
    m->rebuildEdges();
    return MS::kSuccess;
}
MStatus MFnMesh::deleteEdge(int index, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || index < 0 || (size_t)index >= m->edges.size() / 2) return MS::kInvalidParameter;
    m->makeEditable();
    std::vector<int> faces;
    size_t c = 0;
    for (size_t f = 0; f < m->counts.size(); ++f) {
        for (int64_t k = 0; k < m->counts[f]; ++k)
            if (m->cornerEdges[c + k] == index) {
                faces.push_back((int)f);
                break;
            }
        c += (size_t)m->counts[f];
    }
    std::sort(faces.begin(), faces.end());
    for (int i = (int)faces.size() - 1; i >= 0; --i) deleteFace(faces[i], 0);
    return MS::kSuccess;
}
MStatus MFnMesh::deleteVertex(int index, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || index < 0 || (size_t)index * 3 + 2 >= m->points.size()) return MS::kInvalidParameter;
    m->makeEditable();
    std::vector<int> faces;
    size_t c = 0;
    for (size_t f = 0; f < m->counts.size(); ++f) {
        for (int64_t k = 0; k < m->counts[f]; ++k)
            if (m->connects[c + k] == index) {
                faces.push_back((int)f);
                break;
            }
        c += (size_t)m->counts[f];
    }
    std::sort(faces.begin(), faces.end());
    for (int i = (int)faces.size() - 1; i >= 0; --i) deleteFace(faces[i], 0);
    m->points.erase(m->points.begin() + index * 3, m->points.begin() + index * 3 + 3);
    for (size_t i = 0; i < m->connects.size(); ++i)
        if (m->connects[i] > index) --m->connects[i];
    m->rebuildEdges();
    return MS::kSuccess;
}
MStatus MFnMesh::split(MIntArray&, MIntArray& edgeList, MFloatArray& edgeFactors, MFloatPointArray&) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    for (unsigned int i = 0; i < edgeList.length(); ++i) {
        int edge = edgeList[i];
        if (edge < 0 || (size_t)edge >= m->edges.size() / 2) continue;
        double t = i < edgeFactors.length() ? (double)edgeFactors[i] : 0.5;
        int64_t a = m->edges[edge * 2], b = m->edges[edge * 2 + 1];
        int64_t n = (int64_t)m->points.size() / 3;
        m->points.push_back(m->points[a * 3] + (m->points[b * 3] - m->points[a * 3]) * t);
        m->points.push_back(m->points[a * 3 + 1] + (m->points[b * 3 + 1] - m->points[a * 3 + 1]) * t);
        m->points.push_back(m->points[a * 3 + 2] + (m->points[b * 3 + 2] - m->points[a * 3 + 2]) * t);
        std::vector<int64_t> counts, connects;
        size_t c = 0;
        for (size_t f = 0; f < m->counts.size(); ++f) {
            int64_t count = m->counts[f];
            int64_t added = 0;
            for (int64_t k = 0; k < count; ++k) {
                int64_t p = m->connects[c + k], q = m->connects[c + (k + 1) % count];
                connects.push_back(p);
                if ((p == a && q == b) || (p == b && q == a)) {
                    connects.push_back(n);
                    ++added;
                }
            }
            counts.push_back(count + added);
            c += (size_t)count;
        }
        m->counts.swap(counts);
        m->connects.swap(connects);
        m->rebuildEdges();
    }
    return MS::kSuccess;
}
MStatus MFnMesh::subdivideFaces(MIntArray& faceList, int divisionCount) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || divisionCount < 2) return MS::kFailure;
    m->makeEditable();
    std::vector<int> faces;
    for (unsigned int i = 0; i < faceList.length(); ++i) faces.push_back(faceList[i]);
    std::sort(faces.begin(), faces.end());
    for (int i = (int)faces.size() - 1; i >= 0; --i) {
        int face = faces[i];
        if (face < 0 || (size_t)face >= m->counts.size()) continue;
        std::vector<int64_t> corners = faceCorners(*m, face);
        MPoint centre;
        for (size_t k = 0; k < corners.size(); ++k)
            centre += MPoint(m->points[corners[k] * 3], m->points[corners[k] * 3 + 1], m->points[corners[k] * 3 + 2]);
        centre = centre / (double)corners.size();
        int64_t c = (int64_t)m->points.size() / 3;
        m->points.push_back(centre.x);
        m->points.push_back(centre.y);
        m->points.push_back(centre.z);
        deleteFace(face, 0);
        for (size_t k = 0; k < corners.size(); ++k) {
            std::vector<int64_t> tri;
            tri.push_back(corners[k]);
            tri.push_back(corners[(k + 1) % corners.size()]);
            tri.push_back(c);
            appendFace(*m, tri);
        }
    }
    m->rebuildEdges();
    return MS::kSuccess;
}
MStatus MFnMesh::subdivideEdges(MIntArray& edgeList, int divisionCount) {
    if (divisionCount < 2) return MS::kFailure;
    MFloatArray factors;
    MFloatPointArray internal;
    MIntArray placements;
    for (unsigned int i = 0; i < edgeList.length(); ++i) {
        factors.append((float)(1.0 / (double)divisionCount));
        placements.append(0);
    }
    return split(placements, edgeList, factors, internal);
}
MStatus MFnMesh::extrudeFaces(MIntArray& faceList, int extrusionCount, MFloatVector* translation, bool,
                              float thickness, float offset) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    double scale = thickness != 0.0f ? thickness : 0.1 + offset;
    for (int pass = 0; pass < std::max(1, extrusionCount); ++pass) {
        std::vector<int64_t> newCounts, newConnects;
        std::vector<double> newPoints = m->points;
        for (size_t f = 0; f < m->counts.size(); ++f) {
            std::vector<int64_t> corners = faceCorners(*m, (int)f);
            if (!faceListHas(faceList, (int)f)) {
                newCounts.push_back((int64_t)corners.size());
                for (size_t k = 0; k < corners.size(); ++k) newConnects.push_back(corners[k]);
                continue;
            }
            MVector off = translation ? MVector(*translation) : MVector(0, 0, scale);
            std::vector<int64_t> top;
            for (size_t k = 0; k < corners.size(); ++k) {
                int64_t n = (int64_t)newPoints.size() / 3;
                newPoints.push_back(newPoints[corners[k] * 3] + off.x);
                newPoints.push_back(newPoints[corners[k] * 3 + 1] + off.y);
                newPoints.push_back(newPoints[corners[k] * 3 + 2] + off.z);
                top.push_back(n);
            }
            newCounts.push_back((int64_t)top.size());
            for (size_t k = 0; k < top.size(); ++k) newConnects.push_back(top[k]);
            for (size_t k = 0; k < corners.size(); ++k) {
                newCounts.push_back(4);
                newConnects.push_back(corners[k]);
                newConnects.push_back(corners[(k + 1) % corners.size()]);
                newConnects.push_back(top[(k + 1) % top.size()]);
                newConnects.push_back(top[k]);
            }
        }
        m->counts.swap(newCounts);
        m->connects.swap(newConnects);
        m->points.swap(newPoints);
        m->rebuildEdges();
    }
    return MS::kSuccess;
}
MStatus MFnMesh::extrudeEdges(MIntArray& edgeList, int extrusionCount, MFloatVector* translation, bool, float thickness,
                              float offset) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    MVector off = translation ? MVector(*translation) : MVector(0, 0, thickness != 0.0f ? thickness : 0.1 + offset);
    for (int pass = 0; pass < std::max(1, extrusionCount); ++pass) {
        for (unsigned int i = 0; i < edgeList.length(); ++i) {
            int e = edgeList[i];
            if (e < 0 || (size_t)e >= m->edges.size() / 2) continue;
            int64_t a = m->edges[e * 2], b = m->edges[e * 2 + 1];
            int64_t na = (int64_t)m->points.size() / 3;
            m->points.push_back(m->points[a * 3] + off.x);
            m->points.push_back(m->points[a * 3 + 1] + off.y);
            m->points.push_back(m->points[a * 3 + 2] + off.z);
            int64_t nb = (int64_t)m->points.size() / 3;
            m->points.push_back(m->points[b * 3] + off.x);
            m->points.push_back(m->points[b * 3 + 1] + off.y);
            m->points.push_back(m->points[b * 3 + 2] + off.z);
            std::vector<int64_t> quad;
            quad.push_back(a);
            quad.push_back(b);
            quad.push_back(nb);
            quad.push_back(na);
            appendFace(*m, quad);
        }
        m->rebuildEdges();
    }
    return MS::kSuccess;
}
MStatus MFnMesh::duplicateFaces(MIntArray& faceList, MFloatVector* translation) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    MVector off = translation ? MVector(*translation) : MVector();
    for (unsigned int i = 0; i < faceList.length(); ++i) {
        int f = faceList[i];
        if (f < 0 || (size_t)f >= m->counts.size()) continue;
        std::vector<int64_t> corners = faceCorners(*m, f), copy;
        for (size_t k = 0; k < corners.size(); ++k) {
            int64_t n = (int64_t)m->points.size() / 3;
            m->points.push_back(m->points[corners[k] * 3] + off.x);
            m->points.push_back(m->points[corners[k] * 3 + 1] + off.y);
            m->points.push_back(m->points[corners[k] * 3 + 2] + off.z);
            copy.push_back(n);
        }
        appendFace(*m, copy);
    }
    m->rebuildEdges();
    return MS::kSuccess;
}
MStatus MFnMesh::extractFaces(MIntArray& faceList, MFloatVector* translation) { return duplicateFaces(faceList, translation); }
MStatus MFnMesh::collapseFaces(MIntArray& faceList) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || faceList.length() == 0) return MS::kFailure;
    m->makeEditable();
    std::vector<int64_t> merged;
    for (unsigned int i = 0; i < faceList.length(); ++i) {
        int f = faceList[i];
        if (f < 0 || (size_t)f >= m->counts.size()) continue;
        std::vector<int64_t> corners = faceCorners(*m, f);
        for (size_t k = 0; k < corners.size(); ++k)
            if (std::find(merged.begin(), merged.end(), corners[k]) == merged.end()) merged.push_back(corners[k]);
    }
    std::vector<int> faces;
    for (unsigned int i = 0; i < faceList.length(); ++i) faces.push_back(faceList[i]);
    std::sort(faces.begin(), faces.end());
    for (int i = (int)faces.size() - 1; i >= 0; --i) deleteFace(faces[i], 0);
    appendFace(*m, merged);
    m->rebuildEdges();
    return MS::kSuccess;
}
MStatus MFnMesh::collapseEdges(MIntArray& edgeList) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    std::vector<int> remove;
    for (unsigned int i = 0; i < edgeList.length(); ++i) {
        int e = edgeList[i];
        if (e < 0 || (size_t)e >= m->edges.size() / 2) continue;
        int64_t a = m->edges[e * 2], b = m->edges[e * 2 + 1];
        for (size_t k = 0; k < m->connects.size(); ++k)
            if (m->connects[k] == b) m->connects[k] = a;
        m->points[b * 3] = m->points[b * 3 + 1] = m->points[b * 3 + 2] = 0.0;
        remove.push_back((int)b);
    }
    // Drop faces with fewer than three distinct corners.
    std::vector<int64_t> counts, connects;
    size_t c = 0;
    for (size_t f = 0; f < m->counts.size(); ++f) {
        std::vector<int64_t> corners(m->connects.begin() + c, m->connects.begin() + c + m->counts[f]);
        std::vector<int64_t> keep;
        for (size_t k = 0; k < corners.size(); ++k)
            if (keep.empty() || keep.back() != corners[k]) keep.push_back(corners[k]);
        if (!keep.empty() && keep.front() == keep.back()) keep.pop_back();
        if (keep.size() >= 3) {
            counts.push_back((int64_t)keep.size());
            connects.insert(connects.end(), keep.begin(), keep.end());
        }
        c += (size_t)m->counts[f];
    }
    m->counts.swap(counts);
    m->connects.swap(connects);
    m->rebuildEdges();
    return MS::kSuccess;
}
MObject MFnMesh::generateSmoothMesh(const MObject&, MMeshSmoothOptions* options, MStatus* st) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) {
        if (st) *st = MS::kFailure;
        return MObject();
    }
    m->makeEditable();
    MObject out = localMeshObject(*m);
    MeshData* smooth = out.azData()->mesh.get();
    int n = options ? options->divisions() : 1;
    for (int pass = 0; pass < std::max(1, n); ++pass) {
        std::vector<double> next = smooth->points;
        for (size_t v = 0; v < smooth->points.size() / 3; ++v) {
            double sum[3] = {0, 0, 0};
            int count = 0;
            for (size_t e = 0; e < smooth->edges.size() / 2; ++e) {
                int64_t a = smooth->edges[e * 2], b = smooth->edges[e * 2 + 1];
                if (a == (int64_t)v || b == (int64_t)v) {
                    int64_t o = a == (int64_t)v ? b : a;
                    sum[0] += smooth->points[o * 3];
                    sum[1] += smooth->points[o * 3 + 1];
                    sum[2] += smooth->points[o * 3 + 2];
                    ++count;
                }
            }
            if (count) {
                next[v * 3] = (smooth->points[v * 3] + sum[0]) / (count + 1);
                next[v * 3 + 1] = (smooth->points[v * 3 + 1] + sum[1]) / (count + 1);
                next[v * 3 + 2] = (smooth->points[v * 3 + 2] + sum[2]) / (count + 1);
            }
        }
        smooth->points.swap(next);
    }
    smooth->rebuildEdges();
    if (st) *st = MS::kSuccess;
    return out;
}
MStatus MFnMesh::getSmoothMeshDisplayOptions(MMeshSmoothOptions& options) const {
    options = smoothOptions_;
    return MS::kSuccess;
}
MStatus MFnMesh::setSmoothMeshDisplayOptions(const MMeshSmoothOptions& options) {
    smoothOptions_ = options;
    return MS::kSuccess;
}

// Newell's normal: right for any face, flat or not.
MStatus MFnMesh::getPolygonNormal(int polygon, MVector& out, MSpace::Space space) const {
    MIntArray vs;
    MStatus st = getPolygonVertices(polygon, vs);
    if (!st) return st;
    if (vs.length() < 3) return MS::kFailure;
    MVector n(0, 0, 0);
    for (unsigned int i = 0; i < vs.length(); ++i) {
        MPoint p, q;
        getPoint(vs[i], p, space);
        getPoint(vs[(i + 1) % vs.length()], q, space);
        n.x += (p.y - q.y) * (p.z + q.z);
        n.y += (p.z - q.z) * (p.x + q.x);
        n.z += (p.x - q.x) * (p.y + q.y);
    }
    out = n.normal();
    return MS::kSuccess;
}
static std::string activeUVName(const MeshData& m, const MString* set) {
    if (set && !set->isEmpty()) return set->str();
    return m.currentUVSet;
}
static void ensureUVSet(MeshData& m, const std::string& name) {
    if (name.empty()) return;
    if (!m.uvCornerMaps.count(name)) m.uvCornerMaps[name].assign(m.connects.size(), -1);
    if (m.currentUVSet.empty()) m.currentUVSet = name;
}
static const std::vector<int64_t>* uvMapsOf(const MeshData& m, const std::string& name) {
    std::map<std::string, std::vector<int64_t> >::const_iterator it = m.uvCornerMaps.find(name);
    return it == m.uvCornerMaps.end() ? (name.empty() && !m.uvCornerMaps.empty() ? &m.uvCornerMaps.begin()->second
                                                                               : 0)
                                      : &it->second;
}
static const std::vector<double>* uvValuesOf(const MeshData& m, const std::string& name) {
    std::map<std::string, std::vector<double> >::const_iterator it = m.uvValues.find(name);
    return it == m.uvValues.end() ? (name.empty() && !m.uvValues.empty() ? &m.uvValues.begin()->second : 0)
                                  : &it->second;
}
static std::vector<int64_t>& uvMapsFor(MeshData& m, const std::string& name) {
    ensureUVSet(m, name);
    return m.uvCornerMaps[name];
}
static std::vector<double>& uvValuesFor(MeshData& m, const std::string& name) {
    ensureUVSet(m, name);
    return m.uvValues[name];
}
static bool uvAtCorner(const MeshData& m, const std::string& name, size_t c, float& u, float& v) {
    const std::vector<int64_t>* maps = uvMapsOf(m, name);
    const std::vector<double>* vals = uvValuesOf(m, name);
    if (!maps || !vals || c >= maps->size()) return false;
    int64_t id = (*maps)[c];
    if (id < 0 || (size_t)id * 2 + 1 >= vals->size()) return false;
    u = (float)(*vals)[id * 2];
    v = (float)(*vals)[id * 2 + 1];
    return true;
}
static int faceStart(const MeshData& m, int face) {
    int c = 0;
    for (int f = 0; f < face; ++f) c += (int)m.counts[f];
    return c;
}
static bool uvInFace(const MeshData& m, int face, const std::string& set, float u, float v, double& w0, double& w1,
                     double& w2, int& tri) {
    std::vector<float> us, vs;
    int start = faceStart(m, face);
    for (int64_t k = 0; k < m.counts[face]; ++k) {
        float a = 0, b = 0;
        if (!uvAtCorner(m, set, start + k, a, b)) return false;
        us.push_back(a);
        vs.push_back(b);
    }
    for (int k = 1; k + 1 < (int)us.size(); ++k) {
        double x0 = us[0], y0 = vs[0], x1 = us[k], y1 = vs[k], x2 = us[k + 1], y2 = vs[k + 1];
        double den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2);
        if (std::fabs(den) < 1.0e-12) continue;
        double a = ((y1 - y2) * (u - x2) + (x2 - x1) * (v - y2)) / den;
        double b = ((y2 - y0) * (u - x2) + (x0 - x2) * (v - y2)) / den;
        double c = 1.0 - a - b;
        if (a >= -1.0e-5 && b >= -1.0e-5 && c >= -1.0e-5) {
            w0 = a; w1 = b; w2 = c; tri = k;
            return true;
        }
    }
    return false;
}
static MPoint pointInFace(const MeshData& m, int face, int tri, double w0, double w1, double w2) {
    int start = faceStart(m, face);
    int64_t a = m.connects[start], b = m.connects[start + tri], c = m.connects[start + tri + 1];
    MPoint pa(m.points[a * 3], m.points[a * 3 + 1], m.points[a * 3 + 2]);
    MPoint pb(m.points[b * 3], m.points[b * 3 + 1], m.points[b * 3 + 2]);
    MPoint pc(m.points[c * 3], m.points[c * 3 + 1], m.points[c * 3 + 2]);
    return pa * w2 + pb * w1 + pc * w0;
}

int MFnMesh::numUVs(MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m) return 0;
    const std::vector<double>* vals = uvValuesOf(*m, m->currentUVSet);
    return vals ? (int)vals->size() / 2 : 0;
}
int MFnMesh::numUVs(const MString& set, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    if (!m) return 0;
    const std::vector<double>* vals = uvValuesOf(*m, set.str());
    return vals ? (int)vals->size() / 2 : 0;
}
MStatus MFnMesh::getUVs(MFloatArray& u, MFloatArray& v, const MString* set) const {
    std::shared_ptr<MeshData> m = azMesh();
    u.clear();
    v.clear();
    if (!m) return MS::kFailure;
    const std::vector<double>* vals = uvValuesOf(*m, activeUVName(*m, set));
    if (!vals) return MS::kSuccess;
    for (size_t k = 0; k + 1 < vals->size(); k += 2) {
        u.append((float)(*vals)[k]);
        v.append((float)(*vals)[k + 1]);
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getPolygonUVid(int polygon, int corner, int& uvId, const MString* set) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || polygon < 0 || (size_t)polygon >= m->counts.size()) return MS::kFailure;
    if (corner < 0 || corner >= (int)m->counts[polygon]) return MS::kInvalidParameter;
    const std::vector<int64_t>* maps = uvMapsOf(*m, activeUVName(*m, set));
    int c = faceStart(*m, polygon) + corner;
    if (!maps || (size_t)c >= maps->size()) return MS::kFailure;
    uvId = (int)(*maps)[c];
    return uvId >= 0 ? MS::kSuccess : MS::kFailure;
}
MStatus MFnMesh::getPolygonUV(int polygon, int corner, float& u, float& v, const MString* set) const {
    int id = -1;
    MStatus s = getPolygonUVid(polygon, corner, id, set);
    if (!s) return s;
    return getUV(id, u, v, set);
}
int MFnMesh::numUVSets(MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    return m ? (int)m->uvCornerMaps.size() : 0;
}
MString MFnMesh::createUVSetWithName(const MString& name, MDGModifier*, MStatus* st, const MUintArray*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || name.isEmpty()) {
        if (st) *st = MS::kInvalidParameter;
        return MString();
    }
    m->makeEditable();
    if (!m->uvCornerMaps.count(name.str())) {
        m->uvCornerMaps[name.str()].assign(m->connects.size(), -1);
        m->uvValues[name.str()].clear();
    }
    if (m->currentUVSet.empty()) m->currentUVSet = name.str();
    if (st) *st = MS::kSuccess;
    return name;
}
MString MFnMesh::copyUVSetWithName(const MString& from, const MString& to, MDGModifier*, MStatus* st) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || !m->uvCornerMaps.count(from.str()) || to.isEmpty()) {
        if (st) *st = MS::kInvalidParameter;
        return MString();
    }
    m->makeEditable();
    m->uvCornerMaps[to.str()] = m->uvCornerMaps[from.str()];
    m->uvValues[to.str()] = m->uvValues[from.str()];
    if (st) *st = MS::kSuccess;
    return to;
}
MStatus MFnMesh::renameUVSet(const MString& orig, const MString& name, MDGModifier*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || !m->uvCornerMaps.count(orig.str()) || name.isEmpty()) return MS::kInvalidParameter;
    m->makeEditable();
    m->uvCornerMaps[name.str()] = m->uvCornerMaps[orig.str()];
    m->uvValues[name.str()] = m->uvValues[orig.str()];
    m->uvCornerMaps.erase(orig.str());
    m->uvValues.erase(orig.str());
    if (m->currentUVSet == orig.str()) m->currentUVSet = name.str();
    return MS::kSuccess;
}
MStatus MFnMesh::deleteUVSet(const MString& name, MDGModifier*, MSelectionList*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    m->uvCornerMaps.erase(name.str());
    m->uvValues.erase(name.str());
    if (m->currentUVSet == name.str()) m->currentUVSet = m->uvCornerMaps.empty() ? std::string() : m->uvCornerMaps.begin()->first;
    return MS::kSuccess;
}
MStatus MFnMesh::setCurrentUVSetName(const MString& name, MDGModifier*, MSelectionList*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    if (!m->uvCornerMaps.count(name.str())) return MS::kInvalidParameter;
    m->currentUVSet = name.str();
    return MS::kSuccess;
}
MString MFnMesh::currentUVSetName(MStatus* st, int) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    return m ? MString(m->currentUVSet.c_str()) : MString();
}
MStatus MFnMesh::getUVSetNames(MStringArray& names) const {
    names.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    for (std::map<std::string, std::vector<int64_t> >::const_iterator it = m->uvCornerMaps.begin();
         it != m->uvCornerMaps.end(); ++it)
        names.append(MString(it->first.c_str()));
    return MS::kSuccess;
}
MStatus MFnMesh::getUVSetFamilyNames(MStringArray& names) const {
    names.clear();
    if (numUVSets() > 0) names.append(MString("map1"));
    return MS::kSuccess;
}
MStatus MFnMesh::getUVSetsInFamily(const MString& family, MStringArray& names) const {
    names.clear();
    if (family != MString("map1")) return MS::kSuccess;
    return getUVSetNames(names);
}
bool MFnMesh::isUVSetPerInstance(const MString&, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh(st);
    return m ? false : false;
}
MStatus MFnMesh::getFaceUVSetNames(int, MStringArray& names) const { return getUVSetNames(names); }
MStatus MFnMesh::getAssociatedUVSetTextures(const MString, MObjectArray& textures) const {
    textures.clear();
    return MS::kSuccess;
}
MStatus MFnMesh::getAssociatedUVSetInstances(const MString&, MIntArray& instances) const {
    instances.clear();
    instances.append(0);
    return MS::kSuccess;
}
MStatus MFnMesh::setUVs(const MFloatArray& u, const MFloatArray& v, const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || u.length() != v.length()) return MS::kInvalidParameter;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    std::vector<int64_t>& maps = uvMapsFor(*m, name);
    std::vector<double>& vals = uvValuesFor(*m, name);
    if (u.length() == m->connects.size()) {
        maps.assign(m->connects.size(), -1);
        vals.clear();
        for (unsigned int i = 0; i < u.length(); ++i) {
            maps[i] = (int64_t)i;
            vals.push_back(u[i]);
            vals.push_back(v[i]);
        }
    } else {
        vals.clear();
        for (unsigned int i = 0; i < u.length(); ++i) {
            vals.push_back(u[i]);
            vals.push_back(v[i]);
        }
    }
    m->currentUVSet = name;
    m->hasUVs = !vals.empty();
    m->cornerMaps = maps;
    m->mapUVs = vals;
    return MS::kSuccess;
}
MStatus MFnMesh::setSomeUVs(const MIntArray& ids, const MFloatArray& u, const MFloatArray& v, const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || ids.length() != u.length() || ids.length() != v.length()) return MS::kInvalidParameter;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    std::vector<double>& vals = uvValuesFor(*m, name);
    for (unsigned int i = 0; i < ids.length(); ++i) {
        if (ids[i] < 0) return MS::kInvalidParameter;
        size_t at = (size_t)ids[i] * 2;
        if (vals.size() < at + 2) vals.resize(at + 2, 0.0);
        vals[at] = u[i];
        vals[at + 1] = v[i];
    }
    m->mapUVs = vals;
    m->hasUVs = !vals.empty();
    return MS::kSuccess;
}
MStatus MFnMesh::setUV(int id, float u, float v, const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || id < 0) return MS::kInvalidParameter;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    std::vector<double>& vals = uvValuesFor(*m, name);
    size_t at = (size_t)id * 2;
    if (vals.size() < at + 2) vals.resize(at + 2, 0.0);
    vals[at] = u;
    vals[at + 1] = v;
    m->mapUVs = vals;
    m->hasUVs = true;
    return MS::kSuccess;
}
MStatus MFnMesh::getUV(int id, float& u, float& v, const MString* set) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || id < 0) return MS::kInvalidParameter;
    const std::vector<double>* vals = uvValuesOf(*m, activeUVName(*m, set));
    if (!vals || (size_t)id * 2 + 1 >= vals->size()) return MS::kInvalidParameter;
    u = (float)(*vals)[id * 2];
    v = (float)(*vals)[id * 2 + 1];
    return MS::kSuccess;
}
MStatus MFnMesh::getPointAtUV(int polygon, MPoint& point, float2& uvPoint, MSpace::Space, const MString* set, float) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || polygon < 0 || (size_t)polygon >= m->counts.size()) return MS::kInvalidParameter;
    double a, b, c;
    int tri;
    if (!uvInFace(*m, polygon, activeUVName(*m, set), uvPoint[0], uvPoint[1], a, b, c, tri)) return MS::kFailure;
    point = pointInFace(*m, polygon, tri, a, b, c);
    return MS::kSuccess;
}
MStatus MFnMesh::getPointsAtUV(MIntArray& polygonIds, MPointArray& points, const float2& uvPoint,
                               MSpace::Space space, const MString* set, float tolerance) const {
    polygonIds.clear();
    points.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    for (size_t f = 0; f < m->counts.size(); ++f) {
        float2 p = {uvPoint[0], uvPoint[1]};
        MPoint point;
        MStatus s = const_cast<MFnMesh*>(this)->getPointAtUV((int)f, point, p, space, set, tolerance);
        if (s) {
            polygonIds.append((int)f);
            points.append(point);
        }
    }
    return MS::kSuccess;
}
MStatus MFnMesh::getUVAtPoint(MPoint& pt, float2& uvPoint, MSpace::Space, const MString* set, int* closestPolygon) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    double best = 1.0e300;
    int bestFace = -1, bestTri = -1;
    double bw0 = 0, bw1 = 0, bw2 = 0;
    for (size_t f = 0; f < m->counts.size(); ++f) {
        int start = faceStart(*m, (int)f);
        for (int64_t k = 1; k + 1 < m->counts[f]; ++k) {
            int64_t ia = m->connects[start], ib = m->connects[start + k], ic = m->connects[start + k + 1];
            MPoint a(m->points[ia * 3], m->points[ia * 3 + 1], m->points[ia * 3 + 2]);
            MPoint b(m->points[ib * 3], m->points[ib * 3 + 1], m->points[ib * 3 + 2]);
            MPoint c(m->points[ic * 3], m->points[ic * 3 + 1], m->points[ic * 3 + 2]);
            MVector ab = b - a, ac = c - a, ap = pt - a;
            double d00 = ab * ab, d01 = ab * ac, d11 = ac * ac, d20 = ap * ab, d21 = ap * ac;
            double den = d00 * d11 - d01 * d01;
            if (std::fabs(den) < 1.0e-14) continue;
            double v = (d11 * d20 - d01 * d21) / den, w = (d00 * d21 - d01 * d20) / den, u = 1.0 - v - w;
            if (u < 0 || v < 0 || w < 0) continue;
            MPoint q = a * u + b * v + c * w;
            double dist = q.distanceTo(pt);
            if (dist < best) {
                best = dist;
                bestFace = (int)f;
                bestTri = (int)k;
                bw0 = u; bw1 = v; bw2 = w;
            }
        }
    }
    if (bestFace < 0) return MS::kFailure;
    int start = faceStart(*m, bestFace);
    int ids[3] = {0, bestTri, bestTri + 1};
    double weights[3] = {bw0, bw1, bw2};
    float2 uv = {0, 0};
    for (int i = 0; i < 3; ++i) {
        float u = 0, v = 0;
        if (!uvAtCorner(*m, activeUVName(*m, set), start + ids[i], u, v)) return MS::kFailure;
        uv[0] += (float)(u * weights[i]);
        uv[1] += (float)(v * weights[i]);
    }
    uvPoint[0] = uv[0];
    uvPoint[1] = uv[1];
    if (closestPolygon) *closestPolygon = bestFace;
    return MS::kSuccess;
}
MStatus MFnMesh::getAxisAtPoint(MPoint& pt, MVector& normal, MVector& uTangent, MVector& vTangent, MSpace::Space space,
                                const MString* set, int* closestPolygon) {
    float2 uv = {0, 0};
    MStatus s = getUVAtPoint(pt, uv, space, set, closestPolygon);
    if (!s) return s;
    normal = MVector(0, 0, 0);
    if (closestPolygon) getFaceVertexNormal(*closestPolygon, 0, normal, space);
    if (normal.length() < 1.0e-12) normal = MVector(0, 0, 1);
    if (closestPolygon) {
        getFaceVertexTangent(*closestPolygon, 0, uTangent, space, set);
        getFaceVertexBinormal(*closestPolygon, 0, vTangent, space, set);
    }
    return MS::kSuccess;
}
MStatus MFnMesh::assignUV(int polygon, int corner, int uvId, const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || polygon < 0 || (size_t)polygon >= m->counts.size() || corner < 0 || corner >= (int)m->counts[polygon])
        return MS::kInvalidParameter;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    std::vector<int64_t>& maps = uvMapsFor(*m, name);
    if (maps.size() < m->connects.size()) maps.resize(m->connects.size(), -1);
    maps[faceStart(*m, polygon) + corner] = uvId;
    m->cornerMaps = maps;
    return MS::kSuccess;
}
MStatus MFnMesh::assignUVs(const MIntArray& counts, const MIntArray& ids, const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || counts.length() != m->counts.size()) return MS::kInvalidParameter;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    std::vector<int64_t>& maps = uvMapsFor(*m, name);
    maps.assign(m->connects.size(), -1);
    unsigned int at = 0;
    for (unsigned int f = 0; f < counts.length(); ++f) {
        int start = faceStart(*m, (int)f);
        for (int k = 0; k < counts[f] && at < ids.length(); ++k) maps[start + k] = ids[at++];
    }
    m->cornerMaps = maps;
    return MS::kSuccess;
}
MStatus MFnMesh::clearUVs(const MString* set) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    std::string name = activeUVName(*m, set);
    if (name.empty()) name = "map1";
    uvMapsFor(*m, name).assign(m->connects.size(), -1);
    uvValuesFor(*m, name).clear();
    m->cornerMaps.assign(m->connects.size(), -1);
    m->mapUVs.clear();
    m->hasUVs = false;
    return MS::kSuccess;
}
MStatus MFnMesh::getAssignedUVs(MIntArray& counts, MIntArray& ids, const MString* set) const {
    counts.clear();
    ids.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    const std::vector<int64_t>* maps = uvMapsOf(*m, activeUVName(*m, set));
    for (size_t f = 0; f < m->counts.size(); ++f) counts.append((int)m->counts[f]);
    if (maps)
        for (size_t c = 0; c < maps->size(); ++c) ids.append((int)(*maps)[c]);
    return MS::kSuccess;
}
MStatus MFnMesh::getUvShellsIds(MIntArray& shellIds, unsigned int& count, const MString* set) const {
    shellIds.clear();
    count = 0;
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    const std::vector<int64_t>* maps = uvMapsOf(*m, activeUVName(*m, set));
    std::vector<int> parent(m->connects.size());
    for (size_t i = 0; i < parent.size(); ++i) parent[i] = (int)i;
    for (size_t i = 0; i < parent.size(); ++i)
        for (size_t j = i + 1; maps && j < parent.size(); ++j)
            if ((*maps)[i] >= 0 && (*maps)[i] == (*maps)[j]) parent[j] = parent[i];
    std::map<int, int> ids;
    for (size_t i = 0; i < parent.size(); ++i) {
        int root = (int)i;
        while (parent[root] != root) root = parent[root];
        if (!ids.count(root)) ids[root] = (int)ids.size();
        shellIds.append(ids[root]);
    }
    count = (unsigned int)ids.size();
    return MS::kSuccess;
}
MStatus MFnMesh::getPinUVs(MUintArray& ids, MDoubleArray& data, const MString*) const {
    ids.clear();
    data.clear();
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    for (size_t i = 0; i < m->pinIds.size(); ++i) ids.append(m->pinIds[i]);
    for (size_t i = 0; i < m->pinData.size(); ++i) data.append(m->pinData[i]);
    return MS::kSuccess;
}
MStatus MFnMesh::setPinUVs(const MUintArray& ids, const MDoubleArray& data, const MString*) {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m) return MS::kFailure;
    m->makeEditable();
    m->pinIds.assign(ids.begin(), ids.end());
    m->pinData.assign(data.begin(), data.end());
    return MS::kSuccess;
}
bool MFnMesh::isPolygonUVReversed(int polygon, const MString* set, MStatus* st) const {
    std::shared_ptr<MeshData> m = azMesh();
    if (!m || polygon < 0 || (size_t)polygon >= m->counts.size()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    double area = 0.0;
    int start = faceStart(*m, polygon);
    for (int64_t k = 0; k < m->counts[polygon]; ++k) {
        float u0, v0, u1, v1;
        if (!uvAtCorner(*m, activeUVName(*m, set), start + k, u0, v0) ||
            !uvAtCorner(*m, activeUVName(*m, set), start + (k + 1) % m->counts[polygon], u1, v1)) {
            if (st) *st = MS::kFailure;
            return false;
        }
        area += (double)u0 * v1 - (double)u1 * v0;
    }
    if (st) *st = MS::kSuccess;
    return area < 0.0;
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnNurbsSurface: a shape in the scene, through the host's surface queries

namespace {
Json surfaceData(int64_t shape, MStatus* st) {
    Json a = Json::object();
    a.set("id", shape);
    return query("surface.data", a, st);
}
Json surfaceEval(int64_t shape, const char* what, double u, double v, MStatus* st) {
    Json a = Json::object();
    a.set("id", shape);
    a.set("what", what);
    a.set("u", u);
    a.set("v", v);
    return query("surface.eval", a, st);
}
MPoint pointOf(const Json& j) { return MPoint(j[(size_t)0].num(), j[(size_t)1].num(), j[(size_t)2].num()); }
MVector vectorOf(const Json& j) { return MVector(j[(size_t)0].num(), j[(size_t)1].num(), j[(size_t)2].num()); }
MFnNurbsSurface::Form formOf(int64_t f) { return f == 2 ? MFnNurbsSurface::kPeriodic : f == 1 ? MFnNurbsSurface::kClosed : MFnNurbsSurface::kOpen; }
}  // namespace

MFnNurbsSurface::MFnNurbsSurface() {}
MFnNurbsSurface::MFnNurbsSurface(const MObject& o, MStatus* st) : MFnDagNode(o, st) {
    if (st && *st && !o.hasFn(MFn::kNurbsSurface)) *st = MS::kInvalidParameter;
}
MFnNurbsSurface::MFnNurbsSurface(const MDagPath& path, MStatus* st) {
    MDagPath shape = path;
    if (!shape.hasFn(MFn::kNurbsSurface)) shape.extendToShape();
    *this = MFnNurbsSurface(shape.node(), st);
}
MFn::Type MFnNurbsSurface::type() const { return MFn::kNurbsSurface; }

int64_t MFnNurbsSurface::azShape(MStatus* st) const {
    int64_t id = nodeOf(obj_);
    if (st) *st = id >= 0 ? MS::kSuccess : MS::kInvalidParameter;
    return id;
}

namespace {
// The matrix world space adds.
bool surfaceWorld(int64_t shape, MSpace::Space space, MMatrix& w) {
    if (space != MSpace::kWorld) return false;
    w = MDagPath::azOf(shape).inclusiveMatrix();
    return true;
}
}  // namespace

int MFnNurbsSurface::numCVsInU(MStatus* st) const { return (int)surfaceData(azShape(st), st)["numU"].integer(); }
int MFnNurbsSurface::numCVsInV(MStatus* st) const { return (int)surfaceData(azShape(st), st)["numV"].integer(); }
int MFnNurbsSurface::numSpansInU(MStatus* st) const { return (int)surfaceData(azShape(st), st)["spansU"].integer(); }
int MFnNurbsSurface::numSpansInV(MStatus* st) const { return (int)surfaceData(azShape(st), st)["spansV"].integer(); }
int MFnNurbsSurface::degreeU(MStatus* st) const { return (int)surfaceData(azShape(st), st)["degreeU"].integer(); }
int MFnNurbsSurface::degreeV(MStatus* st) const { return (int)surfaceData(azShape(st), st)["degreeV"].integer(); }
MFnNurbsSurface::Form MFnNurbsSurface::formInU(MStatus* st) const { return formOf(surfaceData(azShape(st), st)["formU"].integer()); }
MFnNurbsSurface::Form MFnNurbsSurface::formInV(MStatus* st) const { return formOf(surfaceData(azShape(st), st)["formV"].integer()); }
int MFnNurbsSurface::numKnotsInU(MStatus* st) const { return (int)surfaceData(azShape(st), st)["knotsU"].size(); }
int MFnNurbsSurface::numKnotsInV(MStatus* st) const { return (int)surfaceData(azShape(st), st)["knotsV"].size(); }
MStatus MFnNurbsSurface::getKnotsInU(MDoubleArray& out) const {
    MStatus st;
    std::vector<double> k = numbers(surfaceData(azShape(&st), &st)["knotsU"]);
    out.clear();
    for (size_t i = 0; i < k.size(); ++i) out.append(k[i]);
    return st;
}
MStatus MFnNurbsSurface::getKnotsInV(MDoubleArray& out) const {
    MStatus st;
    std::vector<double> k = numbers(surfaceData(azShape(&st), &st)["knotsV"]);
    out.clear();
    for (size_t i = 0; i < k.size(); ++i) out.append(k[i]);
    return st;
}
namespace {
double surfaceKnot(int64_t shape, const char* axis, unsigned int index, MStatus* status) {
    MStatus result;
    Json data = surfaceData(shape, &result);
    const Json& knots = data[axis];
    if (result && index >= knots.size()) result = MS::kInvalidParameter;
    if (status) *status = result;
    return result ? knots[static_cast<size_t>(index)].num() : 0.0;
}

bool surfaceIsKnot(int64_t shape, const char* axis, size_t domainOffset, double param, MStatus* status) {
    MStatus result;
    Json data = surfaceData(shape, &result);
    const Json& domain = data["domain"];
    if (result && !(param >= domain[domainOffset].num() && param <= domain[domainOffset + 1].num()))
        result = MS::kInvalidParameter;
    if (status) *status = result;
    if (!result) return false;
    for (const Json& knot : data[axis].items()) {
        const double tolerance = 1.0e-10;
        const double value = knot.num();
        if (param >= value - tolerance && param <= value + tolerance) return true;
    }
    return false;
}
}  // namespace

double MFnNurbsSurface::knotInU(unsigned int index, MStatus* st) const {
    return surfaceKnot(azShape(nullptr), "knotsU", index, st);
}
double MFnNurbsSurface::knotInV(unsigned int index, MStatus* st) const {
    return surfaceKnot(azShape(nullptr), "knotsV", index, st);
}
bool MFnNurbsSurface::isKnotU(double param, MStatus* st) const {
    return surfaceIsKnot(azShape(nullptr), "knotsU", 0, param, st);
}
bool MFnNurbsSurface::isKnotV(double param, MStatus* st) const {
    return surfaceIsKnot(azShape(nullptr), "knotsV", 2, param, st);
}
MStatus MFnNurbsSurface::getKnotDomain(double& u0, double& u1, double& v0, double& v1) const {
    MStatus st;
    std::vector<double> d = numbers(surfaceData(azShape(&st), &st)["domain"]);
    if (!st || d.size() < 4) return st ? MStatus(MS::kFailure) : st;
    u0 = d[0];
    u1 = d[1];
    v0 = d[2];
    v1 = d[3];
    return MS::kSuccess;
}
bool MFnNurbsSurface::isTrimmedSurface(MStatus* st) const { return surfaceData(azShape(st), st)["trimmed"].truth(); }
MStatus MFnNurbsSurface::getCVs(MPointArray& out, MSpace::Space space) const {
    MStatus st;
    int64_t shape = azShape(&st);
    std::vector<double> c = numbers(surfaceData(shape, &st)["cvs"]);
    out.clear();
    if (!st) return st;
    MMatrix w;
    bool world = surfaceWorld(shape, space, w);
    for (size_t i = 0; i + 2 < c.size(); i += 3) {
        MPoint p(c[i], c[i + 1], c[i + 2]);
        out.append(world ? p * w : p);
    }
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getCV(unsigned int u, unsigned int v, MPoint& out, MSpace::Space space) const {
    MStatus st;
    int64_t shape = azShape(&st);
    Json d = surfaceData(shape, &st);
    if (!st) return st;
    unsigned int nu = (unsigned int)d["numU"].integer(), nv = (unsigned int)d["numV"].integer();
    if (u >= nu || v >= nv) return MS::kInvalidParameter;
    const Json& c = d["cvs"];
    size_t k = ((size_t)u * nv + v) * 3;
    out = MPoint(c[k].num(), c[k + 1].num(), c[k + 2].num());
    MMatrix w;
    if (surfaceWorld(shape, space, w)) out = out * w;
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getPointAtParam(double u, double v, MPoint& out, MSpace::Space space) const {
    MStatus st;
    int64_t shape = azShape(&st);
    Json p = surfaceEval(shape, "point", u, v, &st);
    if (!st) return st;
    out = pointOf(p);
    MMatrix w;
    if (surfaceWorld(shape, space, w)) out = out * w;
    return MS::kSuccess;
}
MVector MFnNurbsSurface::normal(double u, double v, MSpace::Space space, MStatus* st) const {
    int64_t shape = azShape(st);
    MVector n = vectorOf(surfaceEval(shape, "normal", u, v, st));
    MMatrix w;
    if (surfaceWorld(shape, space, w)) n = (n * w.inverse().transpose()).normal();
    return n;
}
MStatus MFnNurbsSurface::getDerivativesAtParm(double u, double v, MPoint& point, MVector& du, MVector& dv, MSpace::Space space, MVector* duu, MVector* dvv, MVector* duv) const {
    MStatus st;
    int64_t shape = azShape(&st);
    Json d = surfaceEval(shape, "derivatives", u, v, &st);
    if (!st) return st;
    point = pointOf(d["point"]);
    du = vectorOf(d["du"]);
    dv = vectorOf(d["dv"]);
    MMatrix w;
    if (surfaceWorld(shape, space, w)) {
        point = point * w;
        du = du * w;
        dv = dv * w;
    }
    // Second derivatives aren't given here.
    if (duu) *duu = MVector(0, 0, 0);
    if (dvv) *dvv = MVector(0, 0, 0);
    if (duv) *duv = MVector(0, 0, 0);
    return MS::kSuccess;
}
MStatus MFnNurbsSurface::getTangents(double u, double v, MVector& tu, MVector& tv, MSpace::Space space) const {
    MPoint p;
    MStatus st = getDerivativesAtParm(u, v, p, tu, tv, space);
    if (!st) return st;
    tu = tu.normal();
    tv = tv.normal();
    return MS::kSuccess;
}
MPoint MFnNurbsSurface::closestPoint(const MPoint& to, double* u, double* v, bool, double, MSpace::Space space, MStatus* st) const {
    int64_t shape = azShape(st);
    MMatrix w;
    bool world = surfaceWorld(shape, space, w);
    MPoint local = world ? to * w.inverse() : to;
    Json a = Json::object();
    a.set("id", shape);
    a.set("what", "closest");
    Json p = Json::array();
    p.push(local.x);
    p.push(local.y);
    p.push(local.z);
    a.set("point", p);
    Json r = query("surface.eval", a, st);
    if (u) *u = r["u"].num();
    if (v) *v = r["v"].num();
    MPoint out = pointOf(r["point"]);
    return world ? out * w : out;
}
MStatus MFnNurbsSurface::getParamAtPoint(const MPoint& at, double& u, double& v, MSpace::Space space) {
    return getParamAtPoint(at, u, v, false, space);
}
MStatus MFnNurbsSurface::getParamAtPoint(const MPoint& at, double& u, double& v, bool ignoreTrim, MSpace::Space space, double tolerance) {
    MStatus st;
    MPoint p = closestPoint(at, &u, &v, ignoreTrim, tolerance, space, &st);
    if (!st) return st;
    return p.distanceTo(at) <= std::max(tolerance, 1.0e-6) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
bool MFnNurbsSurface::isPointOnSurface(const MPoint& at, double tolerance, MSpace::Space space, MStatus* st) {
    double u, v;
    MPoint p = closestPoint(at, &u, &v, false, tolerance, space, st);
    return p.distanceTo(at) <= tolerance;
}
// In the surface's own space, from a tessellation: close, not exact.
double MFnNurbsSurface::area(MSpace::Space, double, MStatus* st) const {
    return surfaceEval(azShape(st), "area", 0, 0, st).num();
}

// ---------------------------------------------------------------------------------------------------------------------
// MPlane

MPlane::MPlane() : a_(0.0), b_(0.0), c_(0.0), d_(1.0) {}
MPlane::MPlane(const MPlane& other) : a_(other.a_), b_(other.b_), c_(other.c_), d_(other.d_) {}
MVector MPlane::normal() const { return MVector(a_, b_, c_); }
double MPlane::distance() const { return d_; }
void MPlane::setPlane(double a, double b, double c, double d) {
    a_ = a;
    b_ = b;
    c_ = c;
    d_ = d;
}
void MPlane::setPlane(const MVector& normal, double d) {
    a_ = normal.x;
    b_ = normal.y;
    c_ = normal.z;
    d_ = d;
}
double MPlane::directedDistance(const MVector& point) const {
    return a_ * point.x + b_ * point.y + c_ * point.z + d_;
}
double MPlane::distance(const MVector& point) const { return std::fabs(directedDistance(point)); }
const char* MPlane::className() { return "MPlane"; }

// ---------------------------------------------------------------------------------------------------------------------
// MPointOnNurbs and MNurbsIntersector

MPointOnNurbs::MPointOnNurbs() {}
MPointOnNurbs::MPointOnNurbs(const MPointOnNurbs& other) : point_(other.point_), uv_(other.uv_) {}
MPointOnNurbs& MPointOnNurbs::operator=(const MPointOnNurbs& other) {
    if (this != &other) {
        point_ = other.point_;
        uv_ = other.uv_;
    }
    return *this;
}
MPoint& MPointOnNurbs::getPoint() { return point_; }
MPoint& MPointOnNurbs::getUV() { return uv_; }

namespace {
bool rayTriangle(const MPoint& origin, const MVector& direction, const MPoint& a, const MPoint& b, const MPoint& c,
                 double& t, double& u, double& v) {
    MVector e1 = b - a, e2 = c - a;
    MVector p = direction ^ e2;
    double det = e1 * p;
    if (std::fabs(det) < 1.0e-14) return false;
    double inv = 1.0 / det;
    MVector s = origin - a;
    u = (s * p) * inv;
    if (u < 0.0 || u > 1.0) return false;
    MVector q = s ^ e1;
    v = (direction * q) * inv;
    if (v < 0.0 || u + v > 1.0) return false;
    t = (e2 * q) * inv;
    return t >= 0.0;
}
}

MNurbsIntersector::MNurbsIntersector() : created_(false) {}
MNurbsIntersector::~MNurbsIntersector() {}
MStatus MNurbsIntersector::create(MObject& nurbsObject, const MMatrix& matrix) {
    if (nurbsObject.isNull() || !nurbsObject.hasFn(MFn::kNurbsSurface)) {
        created_ = false;
        return MS::kInvalidParameter;
    }
    surface_ = nurbsObject;
    matrix_ = matrix;
    created_ = true;
    return MS::kSuccess;
}
bool MNurbsIntersector::isCreated() const { return created_; }
const char* MNurbsIntersector::className() { return "MNurbsIntersector"; }

MStatus MNurbsIntersector::getClosestPoint(const MPoint& point, MPointOnNurbs& nurbsPoint, double maxDistance) const {
    if (!created_) return MS::kFailure;
    MStatus status;
    MFnNurbsSurface surface(surface_, &status);
    if (!status) return status;
    MPoint local = point * matrix_.inverse();
    double u = 0.0, v = 0.0;
    MPoint found = surface.closestPoint(local, &u, &v, false, 1.0e-3, MSpace::kObject, &status);
    if (!status) return status;
    MPoint world = found * matrix_;
    if ((world - point).length() > maxDistance) return MS::kFailure;
    nurbsPoint.point_ = world;
    nurbsPoint.uv_ = MPoint(u, v, 0.0);
    return MS::kSuccess;
}

MStatus MNurbsIntersector::getIntersects(const MPoint& rayStartingPoint, const MVector& alongThisDirection,
                                         MDoubleArray& uArray, MDoubleArray& vArray, MPointArray& points,
                                         double tolerance) const {
    if (!created_) return MS::kFailure;
    MStatus status;
    MFnNurbsSurface surface(surface_, &status);
    if (!status) return status;
    double u0 = 0.0, u1 = 1.0, v0 = 0.0, v1 = 1.0;
    status = surface.getKnotDomain(u0, u1, v0, v1);
    if (!status) return status;
    MPoint origin = rayStartingPoint * matrix_.inverse();
    MVector direction = alongThisDirection * matrix_.inverse();
    const int steps = 32;
    std::vector<MPoint> grid((size_t)(steps + 1) * (steps + 1));
    for (int j = 0; j <= steps; ++j) {
        double v = v0 + (v1 - v0) * (double)j / steps;
        for (int i = 0; i <= steps; ++i) {
            double u = u0 + (u1 - u0) * (double)i / steps;
            MPoint p;
            MStatus pointStatus;
            surface.getPointAtParam(u, v, p, MSpace::kObject);
            if (!pointStatus) {
                surface.getPointAtParam(u, v, p, MSpace::kObject);
            }
            grid[(size_t)j * (steps + 1) + i] = p;
        }
    }
    for (int j = 0; j < steps; ++j) {
        for (int i = 0; i < steps; ++i) {
            MPoint a = grid[(size_t)j * (steps + 1) + i];
            MPoint b = grid[(size_t)j * (steps + 1) + i + 1];
            MPoint c = grid[(size_t)(j + 1) * (steps + 1) + i];
            MPoint d = grid[(size_t)(j + 1) * (steps + 1) + i + 1];
            const MPoint* tris[2][3] = { { &a, &b, &c }, { &b, &d, &c } };
            for (int k = 0; k < 2; ++k) {
                double t = 0.0, bu = 0.0, bv = 0.0;
                if (!rayTriangle(origin, direction, *tris[k][0], *tris[k][1], *tris[k][2], t, bu, bv)) continue;
                MPoint hit = origin + direction * t;
                bool duplicate = false;
                for (unsigned int n = 0; n < points.length() && !duplicate; ++n)
                    duplicate = (points[n] - hit).length() <= tolerance;
                if (duplicate) continue;
                double hu = u0 + (u1 - u0) * ((double)i + (k == 0 ? bu : 1.0 - bv)) / steps;
                double hv = v0 + (v1 - v0) * ((double)j + (k == 0 ? bv : bv)) / steps;
                uArray.append(hu);
                vArray.append(hv);
                points.append(hit * matrix_);
            }
        }
    }
    return points.length() ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MNurbsIntersector::getIntersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, double& u,
                                        double& v, MPoint& pointOfIntersection, double tolerance) const {
    MDoubleArray us, vs;
    MPointArray points;
    MStatus status = getIntersects(rayStartingPoint, alongThisDirection, us, vs, points, tolerance);
    if (!status) return status;
    u = us[0];
    v = vs[0];
    pointOfIntersection = points[0];
    return MS::kSuccess;
}
