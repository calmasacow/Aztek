// MItCurveCV and MItSurfaceCV: control-vertex iteration over kit and scene curves and surfaces.

#include "internal.h"

#include <algorithm>

namespace {

std::vector<int> pickedIds(const MObject& component, int count) {
    std::vector<int> out;
    const std::shared_ptr<az::ObjectData>& data = component.azData();
    if (!data || data->complete || data->ids.empty()) return out;
    for (size_t i = 0; i < data->ids.size(); ++i)
        if (data->ids[i] >= 0 && data->ids[i] < count) out.push_back(data->ids[i]);
    return out;
}

MObject componentObject(MFn::Type type, int id, MStatus* status) {
    MFnSingleIndexedComponent component;
    MObject object = component.create(type, status);
    component.addElement(id);
    return object;
}

MStatus setStatus(MStatus* status, bool good) {
    if (status) *status = good ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return good ? MS::kSuccess : MS::kFailure;
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------
// MItCurveCV

MItCurveCV::MItCurveCV(MObject& curve, MStatus* status) : curve_(curve, status), curveObject_(curve), at_(0), valid_(false) {
    azBuild(MObject());
    setStatus(status, valid_);
}
MItCurveCV::MItCurveCV(const MDagPath& curve, const MObject& component, MStatus* status)
    : curveObject_(MObject()), at_(0), valid_(false) {
    MDagPath shape = curve;
    if (!shape.hasFn(MFn::kNurbsCurve)) shape.extendToShape();
    curveObject_ = shape.node();
    curve_ = MFnNurbsCurve(curveObject_, status);
    azBuild(component);
    setStatus(status, valid_);
}
MItCurveCV::~MItCurveCV() {}

void MItCurveCV::azBuild(const MObject& component) {
    ids_.clear();
    at_ = 0;
    MStatus status;
    int count = curve_.numCVs(&status);
    valid_ = status == MS::kSuccess && count >= 0;
    if (!valid_) return;
    std::vector<int> picked = pickedIds(component, count);
    if (!picked.empty()) ids_ = picked;
    else for (int i = 0; i < count; ++i) ids_.push_back(i);
}

bool MItCurveCV::isDone(MStatus* status) const {
    setStatus(status, valid_);
    return !valid_ || at_ >= ids_.size();
}

MStatus MItCurveCV::next() {
    if (!valid_) return MS::kFailure;
    if (at_ < ids_.size()) ++at_;
    return MS::kSuccess;
}

MStatus MItCurveCV::reset() {
    if (!valid_) return MS::kFailure;
    at_ = 0;
    return MS::kSuccess;
}

MStatus MItCurveCV::reset(MObject& curve) {
    curveObject_ = curve;
    MStatus status;
    curve_ = MFnNurbsCurve(curve, &status);
    azBuild(MObject());
    return setStatus(&status, valid_ && status == MS::kSuccess);
}

MStatus MItCurveCV::reset(const MDagPath& curve, const MObject& component) {
    MDagPath shape = curve;
    if (!shape.hasFn(MFn::kNurbsCurve)) shape.extendToShape();
    curveObject_ = shape.node();
    MStatus status;
    curve_ = MFnNurbsCurve(curveObject_, &status);
    azBuild(component);
    return setStatus(&status, valid_ && status == MS::kSuccess);
}

MPoint MItCurveCV::position(MSpace::Space space, MStatus* status) const {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return MPoint();
    }
    MPoint point;
    MStatus result = curve_.getCV(static_cast<unsigned int>(ids_[at_]), point, space);
    setStatus(status, result == MS::kSuccess);
    return result == MS::kSuccess ? point : MPoint();
}

MStatus MItCurveCV::setPosition(const MPoint& point, MSpace::Space space) {
    if (!valid_ || at_ >= ids_.size()) return MS::kFailure;
    return curve_.setCV(static_cast<unsigned int>(ids_[at_]), point, space);
}

MStatus MItCurveCV::translateBy(const MVector& vector, MSpace::Space space) {
    MStatus status;
    MPoint point = position(space, &status);
    if (!status) return status;
    return setPosition(MPoint(point.x + vector.x, point.y + vector.y, point.z + vector.z, point.w), space);
}

int MItCurveCV::index(MStatus* status) const {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return -1;
    }
    setStatus(status, true);
    return ids_[at_];
}

MObject MItCurveCV::cv(MStatus* status) const {
    int at = index(status);
    if (at < 0) return MObject();
    return componentObject(MFn::kCurveCVComponent, at, status);
}

MObject MItCurveCV::currentItem(MStatus* status) const { return cv(status); }

bool MItCurveCV::hasHistoryOnCreate(MStatus* status) const {
    if (!valid_) {
        setStatus(status, false);
        return false;
    }
    return curve_.hasHistoryOnCreate(status);
}

MStatus MItCurveCV::updateCurve() { return valid_ ? curve_.updateCurve() : MS::kFailure; }

// ---------------------------------------------------------------------------------------------------------------------
// MItSurfaceCV

MItSurfaceCV::MItSurfaceCV(const MObject& surface, bool useURows, MStatus* status)
    : surface_(surface, status), surfaceObject_(surface), nu_(0), nv_(0), row_(0), column_(0),
      useURows_(useURows), done_(true), valid_(false) {
    azBuild(MObject());
    setStatus(status, valid_);
}

MItSurfaceCV::MItSurfaceCV(const MDagPath& surface, const MObject& component, bool useURows, MStatus* status)
    : surfaceObject_(MObject()), nu_(0), nv_(0), row_(0), column_(0), useURows_(useURows), done_(true),
      valid_(false) {
    MDagPath shape = surface;
    if (!shape.hasFn(MFn::kNurbsSurface)) shape.extendToShape();
    surfaceObject_ = shape.node();
    surface_ = MFnNurbsSurface(shape, status);
    azBuild(component);
    setStatus(status, valid_);
}

MItSurfaceCV::~MItSurfaceCV() {}

void MItSurfaceCV::azBuild(const MObject&) {
    row_ = column_ = 0;
    MStatus status;
    nu_ = surface_.numCVsInU(&status);
    nv_ = status ? surface_.numCVsInV(&status) : 0;
    valid_ = status == MS::kSuccess && nu_ > 0 && nv_ > 0;
    done_ = !valid_;
}

bool MItSurfaceCV::isDone(MStatus* status) const {
    setStatus(status, valid_);
    return !valid_ || done_;
}

bool MItSurfaceCV::isRowDone(MStatus* status) const {
    setStatus(status, valid_);
    if (!valid_) return true;
    int columns = useURows_ ? nu_ : nv_;
    return column_ >= columns;
}

MStatus MItSurfaceCV::next() {
    if (!valid_ || done_) return MS::kFailure;
    int columns = useURows_ ? nu_ : nv_;
    if (column_ < columns) ++column_;
    return MS::kSuccess;
}

MStatus MItSurfaceCV::nextRow() {
    if (!valid_ || done_) return MS::kFailure;
    int rows = useURows_ ? nv_ : nu_;
    ++row_;
    column_ = 0;
    if (row_ >= rows) done_ = true;
    return MS::kSuccess;
}

MStatus MItSurfaceCV::reset() {
    if (!valid_) return MS::kFailure;
    row_ = column_ = 0;
    done_ = false;
    return MS::kSuccess;
}

MStatus MItSurfaceCV::reset(const MObject& surface, bool useURows) {
    surfaceObject_ = surface;
    useURows_ = useURows;
    MStatus status;
    surface_ = MFnNurbsSurface(surface, &status);
    azBuild(MObject());
    return setStatus(&status, valid_ && status == MS::kSuccess);
}

MStatus MItSurfaceCV::reset(const MDagPath& surface, const MObject& component, bool useURows) {
    MDagPath shape = surface;
    if (!shape.hasFn(MFn::kNurbsSurface)) shape.extendToShape();
    surfaceObject_ = shape.node();
    useURows_ = useURows;
    MStatus status;
    surface_ = MFnNurbsSurface(shape, &status);
    azBuild(component);
    return setStatus(&status, valid_ && status == MS::kSuccess);
}

MStatus MItSurfaceCV::getIndex(int& indexU, int& indexV) const {
    if (!valid_ || done_ || isRowDone(0)) return MS::kFailure;
    if (useURows_) {
        indexU = column_;
        indexV = row_;
    } else {
        indexU = row_;
        indexV = column_;
    }
    return MS::kSuccess;
}

int MItSurfaceCV::index(MStatus* status) const {
    int u = 0, v = 0;
    if (getIndex(u, v) != MS::kSuccess) {
        setStatus(status, false);
        return -1;
    }
    setStatus(status, true);
    return u * nv_ + v;
}

MPoint MItSurfaceCV::position(MSpace::Space space, MStatus* status) const {
    int u = 0, v = 0;
    if (getIndex(u, v) != MS::kSuccess) {
        setStatus(status, false);
        return MPoint();
    }
    MPoint point;
    MStatus result = surface_.getCV(static_cast<unsigned int>(u), static_cast<unsigned int>(v), point, space);
    setStatus(status, result == MS::kSuccess);
    return result == MS::kSuccess ? point : MPoint();
}

MStatus MItSurfaceCV::setPosition(const MPoint& point, MSpace::Space) {
    int u = 0, v = 0;
    if (getIndex(u, v) != MS::kSuccess) return MS::kFailure;
    if (az::nodeOf(surfaceObject_) < 0) return MS::kFailure;
    MFnDependencyNode node(surfaceObject_);
    MStatus status;
    MPlug points = node.findPlug("controlPoints", true, &status);
    if (!status) return status;
    MPlug element = points.elementByLogicalIndex(static_cast<unsigned int>(index()), &status);
    if (!status) return status;
    if (element.numChildren(&status) < 3 || !status) return MS::kFailure;
    if (element.child(0).setValue(point.x) != MS::kSuccess) return MS::kFailure;
    if (element.child(1).setValue(point.y) != MS::kSuccess) return MS::kFailure;
    if (element.child(2).setValue(point.z) != MS::kSuccess) return MS::kFailure;
    return MS::kSuccess;
}

MStatus MItSurfaceCV::translateBy(const MVector& vector, MSpace::Space space) {
    MStatus status;
    MPoint point = position(space, &status);
    if (!status) return status;
    return setPosition(MPoint(point.x + vector.x, point.y + vector.y, point.z + vector.z, point.w), space);
}

MObject MItSurfaceCV::cv(MStatus* status) const {
    int at = index(status);
    if (at < 0) return MObject();
    return componentObject(MFn::kSurfaceCVComponent, at, status);
}

MObject MItSurfaceCV::currentItem(MStatus* status) const { return cv(status); }

bool MItSurfaceCV::hasHistoryOnCreate(MStatus* status) const {
    if (!valid_) {
        setStatus(status, false);
        return false;
    }
    setStatus(status, true);
    return false;
}

MStatus MItSurfaceCV::updateSurface() {
    if (!valid_) return MS::kFailure;
    return MS::kSuccess;
}
