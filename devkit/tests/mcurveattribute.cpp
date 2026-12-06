// MCurveAttribute: the curve attribute surface over an unattached curve ramp.

#include <maya/MCurveAttribute.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MCurveAttribute::className()) == "MCurveAttribute");

    MStatus status = MS::kFailure;
    MObject attr = MCurveAttribute::createCurveAttr("falloffCurve", "fc", &status);
    CHECK(status == MS::kSuccess && !attr.isNull());

    MObject noNode;
    MCurveAttribute curve(noNode, attr, 0);
    CHECK(curve.getNumEntries(&status) == 0 && status == MS::kSuccess);

    MIntArray indexes;
    indexes.append(3);
    MFloatArray positions, values;
    curve.getEntries(indexes, positions, values, &status);
    CHECK(status == MS::kSuccess && indexes.length() == 0 && positions.length() == 0 && values.length() == 0);

    positions.append(0.25f);
    positions.append(0.75f);
    curve.getValuesAtPositions(positions, values, &status);
    CHECK(status == MS::kSuccess && values.length() == 2);

    float value = -1.0f;
    curve.getValueAtPosition(0.5f, value, &status);
    CHECK(status == MS::kSuccess && value == 0.0f);

    curve.sampleValueCurve(4, values, &status);
    CHECK(status == MS::kSuccess && values.length() == 4);
    curve.sampleValueCurve(0, values, &status);
    CHECK(status == MS::kInvalidParameter && values.length() == 0);

    CHECK(!curve.hasIndex(0, &status) && status == MS::kSuccess);
    curve.setValueAtIndex(0.5f, 0, &status);
    CHECK(status == MS::kInvalidParameter);
    curve.setPositionAtIndex(0.5f, 0, &status);
    CHECK(status == MS::kInvalidParameter);

    MIntArray none;
    curve.deleteEntries(none, &status);
    CHECK(status == MS::kSuccess);
    CHECK(curve.sort(false) == MS::kSuccess);
    CHECK(curve.pack() == MS::kSuccess);

    MFloatArray addedPositions, addedValues;
    addedPositions.append(1.0f);
    addedValues.append(2.0f);
    curve.addEntries(addedPositions, addedValues, &status);
    CHECK(status == MS::kSuccess);

    MFloatArray curvePositions, curveValues;
    curvePositions.append(0.0f);
    curvePositions.append(1.0f);
    curveValues.append(2.0f);
    curveValues.append(4.0f);
    CHECK(curve.setCurve(curveValues, curvePositions) == MS::kSuccess);

    MObject made = MCurveAttribute::createCurve("falloffCurve", "fc", noNode, curveValues, curvePositions, &status);
    CHECK(status == MS::kSuccess && !made.isNull());

    MCurveAttribute copied(curve);
    CHECK(copied.getNumEntries(&status) == curve.getNumEntries(&status));
    MCurveAttribute assigned;
    assigned = curve;
    CHECK(assigned.getNumEntries(&status) == curve.getNumEntries(&status));

    return 0;
}
