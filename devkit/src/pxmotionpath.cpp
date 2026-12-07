// MPxMotionPathNode: path evaluation, orientation, banking and the motion path attributes.

#include "internal.h"

#include <cmath>
#include <cstddef>

namespace {

const double kPi = 3.14159265358979323846;

MObject numberAttr(const char* name, const char* shortName, MFnNumericData::Type type, double value) {
    MFnNumericAttribute attr;
    return attr.create(MString(name), MString(shortName), type, value);
}

MObject gWorldUpVectorX, gWorldUpVectorY, gWorldUpVectorZ;

MObject matrixAttr(const char* name, const char* shortName) {
    MFnMatrixAttribute attr;
    return attr.create(MString(name), MString(shortName), MFnMatrixAttribute::kDouble);
}

MObject compoundAttr(const char* name, const char* shortName, const MObject* children, unsigned int count) {
    MFnCompoundAttribute compound;
    MObject made = compound.create(MString(name), MString(shortName));
    for (unsigned int i = 0; i < count; ++i) compound.addChild(children[i]);
    return made;
}

struct MotionPathInit {
    MotionPathInit() {
        MPxMotionPathNode::uValue = numberAttr("uValue", "u", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::frontTwist = numberAttr("frontTwist", "ft", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::upTwist = numberAttr("upTwist", "ut", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::sideTwist = numberAttr("sideTwist", "st", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::flowNode = numberAttr("flowNode", "fn", MFnNumericData::kLong, 0.0);
        MPxMotionPathNode::pathGeometry = numberAttr("pathGeometry", "pg", MFnNumericData::kLong, 0.0);
        MPxMotionPathNode::positionMarkerTime = numberAttr("positionMarkerTime", "pmt", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::orientationMarkerTime = numberAttr("orientationMarkerTime", "omt", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::follow = numberAttr("follow", "fol", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::normal = numberAttr("normal", "n", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::inverseUp = numberAttr("inverseUp", "iu", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::inverseFront = numberAttr("inverseFront", "if", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::frontAxis = numberAttr("frontAxis", "fa", MFnNumericData::kLong, 1.0);
        MPxMotionPathNode::upAxis = numberAttr("upAxis", "ua", MFnNumericData::kLong, 2.0);
        MPxMotionPathNode::worldUpType = numberAttr("worldUpType", "wut", MFnNumericData::kLong, 0.0);
        gWorldUpVectorX = numberAttr("worldUpVectorX", "wvx", MFnNumericData::kDouble, 0.0);
        gWorldUpVectorY = numberAttr("worldUpVectorY", "wvy", MFnNumericData::kDouble, 1.0);
        gWorldUpVectorZ = numberAttr("worldUpVectorZ", "wvz", MFnNumericData::kDouble, 0.0);
        MObject upChildren[3] = {gWorldUpVectorX, gWorldUpVectorY, gWorldUpVectorZ};
        MPxMotionPathNode::worldUpVector = compoundAttr("worldUpVector", "wuv", upChildren, 3);
        MPxMotionPathNode::worldUpMatrix = matrixAttr("worldUpMatrix", "wum");
        MPxMotionPathNode::bank = numberAttr("bank", "b", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::bankScale = numberAttr("bankScale", "bs", MFnNumericData::kDouble, 1.0);
        MPxMotionPathNode::bankThreshold = numberAttr("bankThreshold", "bt", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::fractionMode = numberAttr("fractionMode", "fm", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::updateOrientationMarkers = numberAttr("updateOrientationMarkers", "uom", MFnNumericData::kBoolean, 0.0);
        MPxMotionPathNode::xCoordinate = numberAttr("xCoordinate", "xc", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::yCoordinate = numberAttr("yCoordinate", "yc", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::zCoordinate = numberAttr("zCoordinate", "zc", MFnNumericData::kDouble, 0.0);
        MObject coordChildren[3] = {MPxMotionPathNode::xCoordinate, MPxMotionPathNode::yCoordinate,
                                    MPxMotionPathNode::zCoordinate};
        MPxMotionPathNode::allCoordinates = compoundAttr("allCoordinates", "ac", coordChildren, 3);
        MPxMotionPathNode::orientMatrix = matrixAttr("orientMatrix", "om");
        MPxMotionPathNode::rotateX = numberAttr("rotateX", "rx", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::rotateY = numberAttr("rotateY", "ry", MFnNumericData::kDouble, 0.0);
        MPxMotionPathNode::rotateZ = numberAttr("rotateZ", "rz", MFnNumericData::kDouble, 0.0);
        MObject rotateChildren[3] = {MPxMotionPathNode::rotateX, MPxMotionPathNode::rotateY, MPxMotionPathNode::rotateZ};
        MPxMotionPathNode::rotate = compoundAttr("rotate", "ro", rotateChildren, 3);
        MPxMotionPathNode::rotateOrder = numberAttr("rotateOrder", "rord", MFnNumericData::kLong, 0.0);
    }
};


struct Domain {
    double start;
    double end;
    bool valid;
};

Domain curveDomain(const MObject& path) {
    Domain d = {0.0, 1.0, false};
    if (path.isNull()) return d;
    MFnNurbsCurve curve(path);
    double start = 0.0, end = 1.0;
    MStatus status = curve.getKnotDomain(start, end);
    if (!status) return d;
    d.start = start;
    d.end = end;
    d.valid = true;
    return d;
}

MPoint pointOn(const MObject& path, double param, MStatus* status) {
    if (path.isNull()) {
        if (status) *status = MS::kFailure;
        return MPoint();
    }
    MFnNurbsCurve curve(path);
    MPoint out;
    MStatus local = curve.getPointAtParam(param, out, MSpace::kObject);
    if (status) *status = local;
    return out;
}

MVector tangentOn(const MObject& path, double param, MStatus* status) {
    if (path.isNull()) {
        if (status) *status = MS::kFailure;
        return MVector();
    }
    MFnNurbsCurve curve(path);
    MStatus local;
    MVector out = curve.tangent(param, MSpace::kObject, &local);
    if (status) *status = local;
    return out;
}

MVector perpendicular(const MVector& v, const MVector& axis) {
    MVector unit = axis.normal();
    return (v - unit * (v * unit)).normal();
}

}  // namespace

MObject MPxMotionPathNode::uValue;
MObject MPxMotionPathNode::frontTwist;
MObject MPxMotionPathNode::upTwist;
MObject MPxMotionPathNode::sideTwist;
MObject MPxMotionPathNode::flowNode;
MObject MPxMotionPathNode::pathGeometry;
MObject MPxMotionPathNode::positionMarkerTime;
MObject MPxMotionPathNode::orientationMarkerTime;
MObject MPxMotionPathNode::follow;
MObject MPxMotionPathNode::normal;
MObject MPxMotionPathNode::inverseUp;
MObject MPxMotionPathNode::inverseFront;
MObject MPxMotionPathNode::frontAxis;
MObject MPxMotionPathNode::upAxis;
MObject MPxMotionPathNode::worldUpType;
MObject MPxMotionPathNode::worldUpVector;
MObject MPxMotionPathNode::worldUpMatrix;
MObject MPxMotionPathNode::bank;
MObject MPxMotionPathNode::bankScale;
MObject MPxMotionPathNode::bankThreshold;
MObject MPxMotionPathNode::fractionMode;
MObject MPxMotionPathNode::updateOrientationMarkers;
MObject MPxMotionPathNode::allCoordinates;
MObject MPxMotionPathNode::xCoordinate;
MObject MPxMotionPathNode::yCoordinate;
MObject MPxMotionPathNode::zCoordinate;
MObject MPxMotionPathNode::orientMatrix;
MObject MPxMotionPathNode::rotate;
MObject MPxMotionPathNode::rotateX;
MObject MPxMotionPathNode::rotateY;
MObject MPxMotionPathNode::rotateZ;
MObject MPxMotionPathNode::rotateOrder;

MotionPathInit motionPathInit;

MPxMotionPathNode::MPxMotionPathNode() {}
MPxMotionPathNode::~MPxMotionPathNode() {}
MPxNode::Type MPxMotionPathNode::type() const { return kMotionPathNode; }
const char* MPxMotionPathNode::className() { return "MPxMotionPathNode"; }
void MPxMotionPathNode::azSetPathCurve(const MObject& curve) { path_ = curve; }
MObject MPxMotionPathNode::azPathCurve() const { return path_; }

double MPxMotionPathNode::parametricToFractional(double u, MStatus* status) const {
    Domain d = curveDomain(path_);
    if (!d.valid || d.end == d.start || u < d.start || u > d.end) {
        if (status) *status = MS::kInvalidParameter;
        return 0.0;
    }
    if (status) *status = MS::kSuccess;
    return (u - d.start) / (d.end - d.start);
}
double MPxMotionPathNode::fractionalToParametric(double f, MStatus* status) const {
    Domain d = curveDomain(path_);
    if (!d.valid) {
        if (status) *status = MS::kInvalidParameter;
        return 0.0;
    }
    if (status) *status = MS::kSuccess;
    return d.start + f * (d.end - d.start);
}
double MPxMotionPathNode::wraparoundFractionalValue(double f, MStatus* status) const {
    if (status) *status = MS::kSuccess;
    if (f >= 0.0 && f < 1.0) return f;
    double wrapped = f - std::floor(f);
    if (wrapped >= 1.0) wrapped = 0.0;
    return wrapped;
}
MPoint MPxMotionPathNode::position(MDataBlock&, double f, MStatus* status) const {
    Domain d = curveDomain(path_);
    if (!d.valid) {
        if (status) *status = MS::kFailure;
        return MPoint();
    }
    double param = d.start + wraparoundFractionalValue(f) * (d.end - d.start);
    return pointOn(path_, param, status);
}
MStatus MPxMotionPathNode::getVectors(MDataBlock&, double f, MVector& front, MVector& side, MVector& up,
                                      const MVector* worldUp) const {
    Domain d = curveDomain(path_);
    double param = d.valid ? d.start + wraparoundFractionalValue(f) * (d.end - d.start) : 0.0;
    MStatus status;
    front = tangentOn(path_, param, &status);
    if (!status || front.length() < 1.0e-12) front = MVector(1.0, 0.0, 0.0);
    front = front.normal();
    MVector reference = worldUp ? *worldUp : MVector(0.0, 1.0, 0.0);
    up = perpendicular(reference, front);
    if (up.length() < 1.0e-12) up = perpendicular(MVector(0.0, 0.0, 1.0), front);
    if (up.length() < 1.0e-12) up = perpendicular(MVector(0.0, 1.0, 0.0), front);
    side = (front ^ up).normal();
    up = (side ^ front).normal();
    return MS::kSuccess;
}
MQuaternion MPxMotionPathNode::banking(MDataBlock& data, double f, const MVector& worldUp, double bankScale,
                                       double bankLimit, MStatus* status) const {
    MVector front, side, up;
    MStatus local = getVectors(data, f, front, side, up, &worldUp);
    if (!local) {
        if (status) *status = local;
        return MQuaternion();
    }
    Domain d = curveDomain(path_);
    double step = d.valid ? (d.end - d.start) * 1.0e-4 : 1.0e-4;
    double param = d.valid ? d.start + wraparoundFractionalValue(f) * (d.end - d.start) : 0.0;
    MVector before = tangentOn(path_, param - step, &local).normal();
    MVector after = tangentOn(path_, param + step, &local).normal();
    MVector change = after - before;
    double angle = bankScale * (change * up);
    double limit = std::fabs(bankLimit);
    if (angle > limit) angle = limit;
    if (angle < -limit) angle = -limit;
    if (status) *status = MS::kSuccess;
    return MQuaternion(angle, front);
}
MMatrix MPxMotionPathNode::matrix(const MVector& front, const MVector& side, const MVector& up, int frontAxisIdx,
                                  int upAxisIdx, MStatus* status) const {
    if (frontAxisIdx < 0 || frontAxisIdx > 2 || upAxisIdx < 0 || upAxisIdx > 2 || frontAxisIdx == upAxisIdx) {
        if (status) *status = MS::kInvalidParameter;
        return MMatrix();
    }
    MVector f = front.normal();
    MVector u = perpendicular(up, f);
    if (u.length() < 1.0e-12) u = perpendicular(MVector(0.0, 0.0, 1.0), f);
    MVector s = side;
    s = perpendicular(s, f);
    if (s.length() < 1.0e-12) s = (f ^ u).normal();
    u = (s ^ f).normal();
    MMatrix out;
    out.setToIdentity();
    MVector rows[3];
    rows[frontAxisIdx] = f;
    rows[upAxisIdx] = u;
    int sideAxis = 3 - frontAxisIdx - upAxisIdx;
    rows[sideAxis] = s;
    for (int r = 0; r < 3; ++r)
        for (int c = 0; c < 3; ++c) out[r][c] = rows[r][c];
    if (status) *status = MS::kSuccess;
    return out;
}
MStatus MPxMotionPathNode::evaluatePath(MDataBlock& data, double u, double uRange, bool wraparound, double sideOffset,
                                        double upOffset, bool follow, bool inverseFront, bool inverseUp, int frontAxis,
                                        int upAxis, double frontTwist, double upTwist, double sideTwist, bool bankOn,
                                        double bankScale, double bankLimit, MPoint& resultPosition,
                                        MMatrix& resultOrientation) const {
    Domain d = curveDomain(path_);
    if (!d.valid) return MS::kFailure;
    double start = d.start, end = d.end;
    double param = u;
    if (wraparound) {
        double span = end - start;
        if (span > 0.0) {
            double base = std::floor((param - start) / span);
            param -= base * span;
            if (uRange > 0.0) {
                double extra = std::floor((param - start) / uRange);
                param -= extra * uRange;
            }
        }
        while (param < start) param += span;
        while (param >= end) param -= span;
    }
    MStatus status;
    resultPosition = pointOn(path_, param, &status);
    if (!status) return status;
    double f = (end != start) ? (param - start) / (end - start) : 0.0;
    MVector front, side, up;
    if (!(status = getVectors(data, f, front, side, up, 0))) return status;
    if (inverseFront) front = -front;
    if (inverseUp) up = -up;
    side = (front ^ up).normal();
    up = (side ^ front).normal();
    resultPosition += side * sideOffset + up * upOffset;
    if (frontTwist != 0.0) {
        MQuaternion q(frontTwist, front);
        front = front.rotateBy(q);
        up = up.rotateBy(q);
        side = side.rotateBy(q);
    }
    if (upTwist != 0.0) {
        MQuaternion q(upTwist, up);
        front = front.rotateBy(q);
        side = side.rotateBy(q);
    }
    if (sideTwist != 0.0) {
        MQuaternion q(sideTwist, side);
        front = front.rotateBy(q);
        up = up.rotateBy(q);
    }
    if (bankOn) {
        MQuaternion q = banking(data, f, up, bankScale * kPi / 180.0, bankLimit * kPi / 180.0, &status);
        front = front.rotateBy(q);
        side = side.rotateBy(q);
        up = up.rotateBy(q);
    }
    if (follow) {
        resultOrientation = matrix(front, side, up, frontAxis, upAxis, &status);
        return status;
    }
    resultOrientation.setToIdentity();
    return MS::kSuccess;
}
