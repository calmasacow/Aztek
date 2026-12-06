// Tests MDistance's remaining unit conversions and the UI/internal unit bridge through the public kit header.
#include <maya/MDistance.h>

#include <cmath>
#include <cstdio>
#include <cstring>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b, double tol = 1e-9) { return std::fabs(a - b) <= tol; }

int main() {
    MDistance metre(1.0, MDistance::kMeters);
    check(near(metre.asCentimeters(), 100.0), "a metre is a hundred centimeters");
    check(near(metre.asMillimeters(), 1000.0), "a metre is a thousand millimeters");
    check(near(metre.asKilometers(), 0.001), "a metre is a thousandth of a kilometer");
    check(near(metre.asInches(), 100.0 / 2.54), "a metre converts to inches");
    check(near(metre.asFeet(), 100.0 / 30.48), "a metre converts to feet");
    check(near(metre.asYards(), 100.0 / 91.44), "a metre converts to yards");
    check(near(metre.asMiles(), 100.0 / 160934.4), "a metre converts to miles");

    MStatus status = MS::kFailure;
    check(near(metre.as(MDistance::kYards, &status), 100.0 / 91.44) && status == MS::kSuccess,
          "as reports success for a known unit");
    check(near(metre.asUnits(MDistance::kMiles, &status), 100.0 / 160934.4) && status == MS::kSuccess,
          "asUnits reports success for a known unit");
    status = MS::kSuccess;
    check(near(metre.as(MDistance::kInvalid, &status), 0.0) && status == MS::kInvalidParameter,
          "an invalid unit reports kInvalidParameter and no value");

    MDistance yards(2.0, MDistance::kYards);
    check(near(yards.asCentimeters(), 182.88), "the object keeps its own unit");
    check(near(yards.value(), 2.0), "the object reports its value in its unit");

    check(MDistance::uiUnit() == MDistance::kCentimeters, "the default UI unit is the centimeter");
    check(MDistance::setUIUnit(MDistance::kMeters) == MS::kSuccess, "the UI unit can be set");
    check(MDistance::uiUnit() == MDistance::kMeters, "the UI unit is kept");
    check(near(MDistance::internalToUI(100.0), 1.0), "internal centimeters become UI meters");
    check(near(MDistance::uiToInternal(1.0), 100.0), "UI meters become internal centimeters");

    check(MDistance::setInternalUnit(MDistance::kMillimeters) == MS::kSuccess, "the internal unit can be set");
    check(MDistance::internalUnit() == MDistance::kMillimeters, "the internal unit is kept");
    check(near(MDistance::internalToUI(1000.0), 1.0), "internal millimeters become UI meters");
    check(near(MDistance::uiToInternal(1.0), 1000.0), "UI meters become internal millimeters");

    check(MDistance::setUIUnit(MDistance::kInvalid) == MS::kInvalidParameter, "an invalid UI unit is refused");
    check(MDistance::setInternalUnit(MDistance::kLast) == MS::kInvalidParameter, "an invalid internal unit is refused");
    check(MDistance::uiUnit() == MDistance::kMeters && MDistance::internalUnit() == MDistance::kMillimeters,
          "a refused change leaves the units alone");

    check(std::strcmp(MDistance::className(), "MDistance") == 0, "className names the class");

    MDistance::setUIUnit(MDistance::kCentimeters);
    MDistance::setInternalUnit(MDistance::kCentimeters);

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MDistance: all checks passed\n");
    return 0;
}
