// MPxAnimCurveInterpolator: initialize, evaluate, type information and flags.

#include <maya/MPxAnimCurveInterpolator.h>
#include <maya/MFnAnimCurve.h>
#include <maya/MObject.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class TestInterpolator : public MPxAnimCurveInterpolator {
public:
    void initialize(const MObject&, unsigned int index) override { keyIndex = index; }
    double evaluate(const MTime& time) override { return time.value() * 2.0; }
    unsigned int keyIndex = 0;
};

int main() {
    TestInterpolator interpolator;
    MObject curve;
    interpolator.initialize(curve, 4);
    CHECK(interpolator.keyIndex == 4);
    CHECK(interpolator.evaluate(MTime(3.0, MTime::kSeconds)) == 6.0);
    CHECK(interpolator.typeId() == MFnAnimCurve::kTangentGlobal);
    CHECK(interpolator.typeName().length() == 0);
    interpolator.setTypeInfo(MFnAnimCurve::kTangentAutoCustom, MString("customTangent"));
    CHECK(interpolator.typeId() == MFnAnimCurve::kTangentAutoCustom);
    CHECK(interpolator.typeName() == MString("customTangent"));
    CHECK(MPxAnimCurveInterpolator::kEvaluateAtKey == 0x001);
    CHECK(MPxAnimCurveInterpolator::kLockType == 0x002);
    MPxAnimCurveInterpolator* base = &interpolator;
    CHECK(base->typeId() == MFnAnimCurve::kTangentAutoCustom);
    CHECK(base->typeName() == MString("customTangent"));
    return 0;
}
