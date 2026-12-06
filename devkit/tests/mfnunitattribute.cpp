// MFnUnitAttribute: defaults and limits in doubles and in the unit's own value class.

#include <maya/MFnUnitAttribute.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool near(double a, double b) { return std::fabs(a - b) < 1e-9; }

int main() {
    MFnUnitAttribute angle;
    MStatus status;
    MObject attr = angle.create("kitAngle", "ka", MFnUnitAttribute::kAngle, 0.5, &status);
    CHECK(status == MS::kSuccess);
    CHECK(angle.unitType() == MFnUnitAttribute::kAngle);

    double value = 0;
    CHECK(angle.getDefault(value) == MS::kSuccess);
    CHECK(near(value, 0.5));
    MAngle angleDefault;
    CHECK(angle.getDefault(angleDefault) == MS::kSuccess);
    CHECK(near(angleDefault.asRadians(), 0.5));
    CHECK(angle.setDefault(MAngle(30.0, MAngle::kDegrees)) == MS::kSuccess);
    CHECK(angle.getDefault(angleDefault) == MS::kSuccess);
    CHECK(near(angleDefault.asDegrees(), 30.0));

    CHECK(!angle.hasMin());
    CHECK(!angle.hasMax());
    CHECK(!angle.hasSoftMin());
    CHECK(!angle.hasSoftMax());
    CHECK(angle.getMin(value) == MS::kFailure);
    CHECK(angle.getMax(value) == MS::kFailure);
    CHECK(angle.getSoftMin(value) == MS::kFailure);
    CHECK(angle.getSoftMax(value) == MS::kFailure);

    CHECK(angle.setMin(MAngle(-45.0, MAngle::kDegrees)) == MS::kSuccess);
    CHECK(angle.setMax(MAngle(45.0, MAngle::kDegrees)) == MS::kSuccess);
    CHECK(angle.setSoftMin(-0.25) == MS::kSuccess);
    CHECK(angle.setSoftMax(0.25) == MS::kSuccess);
    CHECK(angle.hasMin());
    CHECK(angle.hasMax());
    CHECK(angle.hasSoftMin());
    CHECK(angle.hasSoftMax());

    MAngle minimum, maximum;
    CHECK(angle.getMin(minimum) == MS::kSuccess);
    CHECK(angle.getMax(maximum) == MS::kSuccess);
    CHECK(near(minimum.asDegrees(), -45.0));
    CHECK(near(maximum.asDegrees(), 45.0));
    CHECK(angle.getMin(value) == MS::kSuccess && near(value, -0.7853981633974483));
    CHECK(angle.getSoftMin(value) == MS::kSuccess && near(value, -0.25));
    CHECK(angle.getSoftMax(value) == MS::kSuccess && near(value, 0.25));

    MFnUnitAttribute distance;
    distance.create("kitDistance", "kd", MFnUnitAttribute::kDistance, 2.0);
    MDistance distanceDefault;
    CHECK(distance.getDefault(distanceDefault) == MS::kSuccess);
    CHECK(near(distanceDefault.asCentimeters(), 2.0));
    CHECK(distance.setMin(MDistance(1.0, MDistance::kCentimeters)) == MS::kSuccess);
    CHECK(distance.getMin(distanceDefault) == MS::kSuccess);
    CHECK(near(distanceDefault.asCentimeters(), 1.0));

    MFnUnitAttribute time;
    time.create("kitTime", "kt", MFnUnitAttribute::kTime, 3.0);
    MTime timeDefault;
    CHECK(time.getDefault(timeDefault) == MS::kSuccess);
    CHECK(near(timeDefault.as(MTime::uiUnit()), 3.0));
    CHECK(time.setMax(MTime(4.0, MTime::uiUnit())) == MS::kSuccess);
    CHECK(time.getMax(timeDefault) == MS::kSuccess);
    CHECK(near(timeDefault.as(MTime::uiUnit()), 4.0));
    return 0;
}
