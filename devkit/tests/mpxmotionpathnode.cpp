// MPxMotionPathNode: parameter/fraction conversion, path evaluation, vectors, banking and orientation.

#include <maya/MDataBlock.h>
#include <maya/MDoubleArray.h>
#include <maya/MFnNurbsCurve.h>
#include <maya/MMatrix.h>
#include <maya/MPointArray.h>
#include <maya/MPxMotionPathNode.h>
#include <maya/MQuaternion.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
#define CHECK_ATTR(name) CHECK(!MPxMotionPathNode::name.isNull())

int main() {
    CHECK(std::string(MPxMotionPathNode::className()) == "MPxMotionPathNode");
    CHECK(MPxMotionPathNode::kUpScene == 0);
    CHECK(MPxMotionPathNode::kUpNormal == 4);
    CHECK_ATTR(uValue);
    CHECK_ATTR(frontTwist);
    CHECK_ATTR(upTwist);
    CHECK_ATTR(sideTwist);
    CHECK_ATTR(flowNode);
    CHECK_ATTR(pathGeometry);
    CHECK_ATTR(positionMarkerTime);
    CHECK_ATTR(orientationMarkerTime);
    CHECK_ATTR(follow);
    CHECK_ATTR(normal);
    CHECK_ATTR(inverseUp);
    CHECK_ATTR(inverseFront);
    CHECK_ATTR(frontAxis);
    CHECK_ATTR(upAxis);
    CHECK_ATTR(worldUpType);
    CHECK_ATTR(worldUpVector);
    CHECK_ATTR(worldUpMatrix);
    CHECK_ATTR(bank);
    CHECK_ATTR(bankScale);
    CHECK_ATTR(bankThreshold);
    CHECK_ATTR(fractionMode);
    CHECK_ATTR(updateOrientationMarkers);
    CHECK_ATTR(allCoordinates);
    CHECK_ATTR(xCoordinate);
    CHECK_ATTR(yCoordinate);
    CHECK_ATTR(zCoordinate);
    CHECK_ATTR(orientMatrix);
    CHECK_ATTR(rotate);
    CHECK_ATTR(rotateX);
    CHECK_ATTR(rotateY);
    CHECK_ATTR(rotateZ);
    CHECK_ATTR(rotateOrder);

    MPointArray cvs;
    cvs.append(MPoint(0.0, 0.0, 0.0));
    cvs.append(MPoint(10.0, 0.0, 0.0));
    MDoubleArray knots;
    knots.append(0.0);
    knots.append(0.0);
    knots.append(1.0);
    knots.append(1.0);
    MFnNurbsCurve curveMaker;
    MStatus status = MS::kFailure;
    MObject curve = curveMaker.create(cvs, knots, 1, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !curve.isNull());

    MPxMotionPathNode node;
    CHECK(node.type() == MPxNode::kMotionPathNode);
    CHECK(node.azPathCurve().isNull());
    node.azSetPathCurve(curve);
    CHECK(node.azPathCurve() == curve);

    MDataBlock data = node._forceCache();
    MPoint at = node.position(data, 0.5, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::fabs(at.x - 5.0) < 1.0e-9 && std::fabs(at.y) < 1.0e-9);

    MVector front, side, up;
    CHECK(node.getVectors(data, 0.5, front, side, up) == MS::kSuccess);
    CHECK(std::fabs(front.x - 1.0) < 1.0e-9);
    CHECK(std::fabs(std::fabs(side.z) - 1.0) < 1.0e-9);
    CHECK(std::fabs(std::fabs(up.y) - 1.0) < 1.0e-9);

    CHECK(std::fabs(node.parametricToFractional(0.25, &status) - 0.25) < 1.0e-12 && status == MS::kSuccess);
    CHECK(node.parametricToFractional(2.0, &status) == 0.0 && status == MS::kInvalidParameter);
    CHECK(std::fabs(node.fractionalToParametric(0.75, &status) - 0.75) < 1.0e-12 && status == MS::kSuccess);
    CHECK(std::fabs(node.wraparoundFractionalValue(1.25) - 0.25) < 1.0e-12);
    CHECK(std::fabs(node.wraparoundFractionalValue(-0.25) - 0.75) < 1.0e-12);
    CHECK(std::fabs(node.wraparoundFractionalValue(0.75) - 0.75) < 1.0e-12);

    MMatrix axes = node.matrix(MVector(0.0, 1.0, 0.0), MVector(1.0, 0.0, 0.0), MVector(0.0, 0.0, 1.0), 1, 2, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::fabs(axes[1][1] - 1.0) < 1.0e-9 && std::fabs(axes[2][2] - 1.0) < 1.0e-9);
    CHECK(node.matrix(front, side, up, 1, 1, &status).isEquivalent(MMatrix()) && status == MS::kInvalidParameter);

    MPoint result;
    MMatrix orientation;
    CHECK(node.evaluatePath(data, 0.5, 1.0, false, 1.0, 2.0, true, false, false, 1, 2, 0.0, 0.0, 0.0, false,
                            1.0, 30.0, result, orientation) == MS::kSuccess);
    CHECK(std::fabs(result.x - 5.0) < 1.0e-9);
    CHECK(std::fabs(result.y - 2.0) < 1.0e-9);
    CHECK(std::fabs(result.z - 1.0) < 1.0e-9);
    CHECK(std::fabs(orientation[3][3] - 1.0) < 1.0e-9);

    CHECK(node.evaluatePath(data, 1.25, 1.0, true, 0.0, 0.0, false, false, false, 1, 2, 0.0, 0.0, 0.0, false,
                            1.0, 30.0, result, orientation) == MS::kSuccess);
    CHECK(std::fabs(result.x - 2.5) < 1.0e-9);

    MQuaternion banked = node.banking(data, 0.5, MVector(0.0, 1.0, 0.0), 1.0, 0.25, &status);
    CHECK(status == MS::kSuccess);
    CHECK(banked.isEquivalent(MQuaternion()));

    MPointArray arcCvs;
    arcCvs.append(MPoint(0.0, 0.0, 0.0));
    arcCvs.append(MPoint(5.0, 5.0, 0.0));
    arcCvs.append(MPoint(10.0, 0.0, 0.0));
    MDoubleArray arcKnots;
    arcKnots.append(0.0);
    arcKnots.append(0.0);
    arcKnots.append(0.0);
    arcKnots.append(1.0);
    arcKnots.append(1.0);
    arcKnots.append(1.0);
    MObject arc = curveMaker.create(arcCvs, arcKnots, 2, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !arc.isNull());
    MPxMotionPathNode curved;
    curved.azSetPathCurve(arc);
    MQuaternion arcBank = curved.banking(data, 0.5, MVector(0.0, 1.0, 0.0), 10.0, 0.25, &status);
    CHECK(status == MS::kSuccess);
    MVector axis;
    double angle = 0.0;
    CHECK(arcBank.getAxisAngle(axis, angle));
    CHECK(std::fabs(angle) <= 0.2500001);
    CHECK(std::fabs(angle) > 1.0e-6);

    MVector twistFront = front;
    CHECK(node.evaluatePath(data, 0.5, 1.0, false, 0.0, 0.0, true, true, true, 1, 2, 0.1, 0.1, 0.1, true,
                            1.0, 30.0, result, orientation) == MS::kSuccess);
    CHECK(std::fabs(orientation[3][3] - 1.0) < 1.0e-9);
    CHECK(twistFront.x == 1.0);
    return 0;
}
