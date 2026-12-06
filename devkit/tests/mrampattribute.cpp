// Tests MRampAttribute's entry editing, sampling and ordering surface through the public kit header.
#include <maya/MRampAttribute.h>

#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

int main() {
    MStatus status = MS::kFailure;
    MObject curveAttr = MRampAttribute::createCurveRamp("blendCurve", "bc", &status);
    check(status == MS::kSuccess && !curveAttr.isNull(), "a curve ramp attribute is created");

    MObject nullNode;
    MRampAttribute curve(nullNode, curveAttr, &status);
    check(status == MS::kInvalidParameter, "an unattached ramp reports its plug as invalid");
    check(curve.isCurveRamp(&status) && status == MS::kSuccess, "the curve ramp identifies itself");
    check(!curve.isColorRamp(&status), "the curve ramp is not a color ramp");
    check(curve.getNumEntries(&status) == 0 && status == MS::kSuccess, "an unattached ramp holds no entries");
    check(!curve.hasIndex(0, &status) && status == MS::kSuccess, "an unattached ramp has no index");

    MIntArray indexes, interps;
    MFloatArray positions, values;
    MColorArray colors;
    curve.getEntries(indexes, positions, values, interps, &status);
    check(status == MS::kSuccess && indexes.length() == 0 && positions.length() == 0,
          "getEntries answers an empty ramp");
    curve.getEntries(indexes, positions, colors, interps, &status);
    check(status == MS::kSuccess && colors.length() == 0, "the color entry form answers an empty ramp");

    curve.sampleValueRamp(4, values, &status);
    check(status == MS::kSuccess, "sampleValueRamp answers");
    check(values.length() == 4, "sampleValueRamp returns the requested number of samples");
    curve.sampleColorRamp(3, colors, &status);
    check(status == MS::kSuccess, "sampleColorRamp answers");
    check(colors.length() == 3, "sampleColorRamp returns the requested number of samples");

    values.clear();
    curve.sampleValueRamp(0, values, &status);
    check(status == MS::kInvalidParameter, "a zero sample count is refused");
    check(values.length() == 0, "a refused sample leaves the array empty");

    MColor red(1, 0, 0);
    curve.setValueAtIndex(0.5f, 0, &status);
    check(status == MS::kInvalidParameter, "setValueAtIndex refuses an index the ramp does not have");
    curve.setPositionAtIndex(0.5f, 0, &status);
    check(status == MS::kInvalidParameter, "setPositionAtIndex refuses an index the ramp does not have");
    curve.setColorAtIndex(red, 0, &status);
    check(status == MS::kInvalidParameter, "setColorAtIndex refuses an index the ramp does not have");
    curve.setInterpolationAtIndex(MRampAttribute::kSmooth, 0, &status);
    check(status == MS::kInvalidParameter, "setInterpolationAtIndex refuses an index the ramp does not have");

    indexes.clear();
    curve.deleteEntries(indexes, &status);
    check(status == MS::kSuccess, "deleting no entries succeeds");
    check(curve.sort(false) == MS::kSuccess, "sort answers an empty ramp");
    check(curve.pack() == MS::kSuccess, "pack answers an empty ramp");

    MFloatArray empty;
    check(curve.setRamp(empty, empty, interps) == MS::kInvalidParameter,
          "setRamp refuses an empty entry list");

    MObject colorAttr = MRampAttribute::createColorRamp("colorRamp", "cr", &status);
    check(status == MS::kSuccess && !colorAttr.isNull(), "a color ramp attribute is created");
    MRampAttribute color(nullNode, colorAttr, &status);
    check(color.isColorRamp(&status) && !color.isCurveRamp(&status), "the color ramp identifies itself");

    MFloatArray oneValue, onePosition;
    MIntArray oneInterp;
    oneValue.append(0.25f);
    onePosition.append(0.5f);
    oneInterp.append(MRampAttribute::kLinear);
    MObject made = MRampAttribute::createRamp("shade", "sh", nullNode, oneValue, onePosition, oneInterp, &status);
    check(status == MS::kSuccess && !made.isNull(), "createRamp with entries answers");

    MObject single = MRampAttribute::createRamp("single", "sg", nullNode, 0.75f, 0.25f, MRampAttribute::kSpline, &status);
    check(status == MS::kSuccess && !single.isNull(), "the single value createRamp answers");
    MObject singleColor = MRampAttribute::createRamp("singleColor", "sc", nullNode, red, 0.5f, MRampAttribute::kLinear, &status);
    check(status == MS::kSuccess && !singleColor.isNull(), "the single color createRamp answers");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MRampAttribute: all checks passed\n");
    return 0;
}
