// MAngle: unit conversion, the status-checked accessors and the internal/UI conversions.

#include <maya/MAngle.h>

#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAngle::className()) == "MAngle");
    MAngle angle(180.0, MAngle::kDegrees);
    CHECK(std::fabs(angle.as(MAngle::kRadians) - 3.14159265358979323846) < 1e-9);
    CHECK(std::fabs(angle.asUnits(MAngle::kDegrees) - 180.0) < 1e-9);
    MStatus status = MS::kFailure;
    CHECK(angle.as(MAngle::kInvalid, &status) == 0.0);
    CHECK(status == MS::kInvalidParameter);
    CHECK(angle.asUnits(MAngle::kLast, &status) == 0.0);
    CHECK(status == MS::kInvalidParameter);
    CHECK(angle.as(MAngle::kDegrees, &status) == 180.0);
    CHECK(status == MS::kSuccess);
    CHECK(std::fabs(MAngle::internalToUI(3.14159265358979323846) - 180.0) < 1e-9);
    CHECK(std::fabs(MAngle::uiToInternal(180.0) - 3.14159265358979323846) < 1e-9);
    CHECK(MAngle::setInternalUnit(MAngle::kRadians) == MS::kSuccess);
    CHECK(MAngle::setInternalUnit(MAngle::kDegrees) == MS::kNotImplemented);
    CHECK(MAngle::internalUnit() == MAngle::kRadians);
    CHECK(MAngle::uiUnit() == MAngle::kDegrees);
    return 0;
}
