// MFnNumericAttribute: every default, bound and child form.

#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnNumericAttribute::className()) == "MFnNumericAttribute");
    MStatus status = MS::kFailure;

    MFnNumericAttribute maker;
    MObject scalar = maker.create("azScalar", "azs", MFnNumericData::kDouble, 2.5, &status);
    CHECK(status == MS::kSuccess && !scalar.isNull());
    CHECK(maker.unitType(&status) == MFnNumericData::kDouble && status == MS::kSuccess);
    double d = 0;
    CHECK(maker.getDefault(d) == MS::kSuccess && d == 2.5);
    CHECK(maker.setDefault(7.25) == MS::kSuccess && maker.getDefault(d) == MS::kSuccess && d == 7.25);
    CHECK(maker.setDefault(static_cast<char>(3)) == MS::kSuccess);
    char c = 0;
    CHECK(maker.getDefault(c) == MS::kSuccess && c == 3);
    CHECK(maker.setDefault(static_cast<MInt64>(9000000000LL)) == MS::kSuccess);
    MInt64 wide = 0;
    CHECK(maker.getDefault(wide) == MS::kSuccess && wide == 9000000000LL);
    CHECK(maker.setDefault(true) == MS::kSuccess);
    bool flag = false;
    CHECK(maker.getDefault(flag) == MS::kSuccess && flag);

    int pointerValue = 4;
    MFnNumericAttribute addrMaker;
    MObject addr = addrMaker.createAddr("azAddr", "aza", &pointerValue, &status);
    CHECK(status == MS::kSuccess && !addr.isNull());
    void* readPointer = 0;
    CHECK(addrMaker.getDefault(readPointer) == MS::kSuccess && readPointer == &pointerValue);
    CHECK(addrMaker.setDefault(static_cast<void*>(0)) == MS::kSuccess);
    CHECK(addrMaker.getDefault(readPointer) == MS::kSuccess && readPointer == 0);

    MFnNumericAttribute childMaker;
    MObject x = childMaker.create("azX", "azx", MFnNumericData::kDouble, 1.0, &status);
    MObject y = childMaker.create("azY", "azy", MFnNumericData::kDouble, 2.0, &status);
    MObject z = childMaker.create("azZ", "azz", MFnNumericData::kDouble, 3.0, &status);
    MObject w = childMaker.create("azW", "azw", MFnNumericData::kDouble, 4.0, &status);
    CHECK(!x.isNull() && !y.isNull() && !z.isNull() && !w.isNull());

    MFnNumericAttribute tripleMaker;
    MObject triple = tripleMaker.create("azTriple", "azt", x, y, z, &status);
    CHECK(status == MS::kSuccess && !triple.isNull());
    CHECK(tripleMaker.unitType(&status) == MFnNumericData::k3Double);
    CHECK(!tripleMaker.child(0, &status).isNull() && status == MS::kSuccess);
    CHECK(tripleMaker.child(3, &status).isNull() && status == MStatus::kInvalidParameter);
    double a = 0, b = 0, cc = 0;
    CHECK(tripleMaker.getDefault(a, b, cc) == MS::kSuccess && a == 1.0 && b == 2.0 && cc == 3.0);
    int ia = 0, ib = 0, ic = 0;
    CHECK(tripleMaker.getDefault(ia, ib, ic) == MS::kSuccess && ia == 1 && ib == 2 && ic == 3);
    float fa = 0, fb = 0, fc = 0;
    CHECK(tripleMaker.getDefault(fa, fb, fc) == MS::kSuccess && fa == 1.0f && fb == 2.0f && fc == 3.0f);
    CHECK(tripleMaker.setDefault(5.0, 6.0, 7.0) == MS::kSuccess);
    CHECK(tripleMaker.getDefault(a, b, cc) == MS::kSuccess && a == 5.0 && b == 6.0 && cc == 7.0);
    CHECK(tripleMaker.setDefault(8.0) == MS::kSuccess);
    CHECK(tripleMaker.getDefault(a, b, cc) == MS::kSuccess && a == 8.0 && b == 8.0 && cc == 8.0);

    MFnNumericAttribute quadMaker;
    MObject quad = quadMaker.create("azQuad", "azq", x, y, z, w, &status);
    CHECK(status == MS::kSuccess && !quad.isNull());
    CHECK(quadMaker.unitType(&status) == MFnNumericData::k4Double);
    CHECK(!quadMaker.child(3, &status).isNull() && status == MS::kSuccess);
    double q1 = 0, q2 = 0, q3 = 0, q4 = 0;
    CHECK(quadMaker.getDefault(q1, q2, q3, q4) == MS::kSuccess && q1 == 1.0 && q4 == 4.0);
    CHECK(quadMaker.setDefault(9.0, 10.0, 11.0, 12.0) == MS::kSuccess);
    CHECK(quadMaker.getDefault(q1, q2, q3, q4) == MS::kSuccess && q1 == 9.0 && q4 == 12.0);

    CHECK(quadMaker.hasMin(&status) == false);
    CHECK(quadMaker.getMin(q1, q2, q3, q4) == MS::kFailure);
    CHECK(quadMaker.setMin(1.0, 2.0, 3.0, 4.0) == MS::kSuccess);
    CHECK(quadMaker.hasMin(&status) == true && status == MS::kSuccess);
    CHECK(quadMaker.getMin(q1, q2, q3, q4) == MS::kSuccess && q1 == 1.0 && q2 == 2.0 && q3 == 3.0 && q4 == 4.0);
    CHECK(quadMaker.getMin(q1, q2) == MS::kSuccess && q1 == 1.0 && q2 == 2.0);
    CHECK(quadMaker.getMin(q1) == MS::kSuccess && q1 == 1.0);
    CHECK(quadMaker.setMax(5.0, 6.0, 7.0, 8.0) == MS::kSuccess);
    CHECK(quadMaker.hasMax(&status) == true);
    CHECK(quadMaker.getMax(q1, q2, q3, q4) == MS::kSuccess && q1 == 5.0 && q4 == 8.0);
    CHECK(quadMaker.getMax(q1, q2, q3) == MS::kSuccess && q3 == 7.0);
    CHECK(quadMaker.setMin(0.5) == MS::kSuccess && quadMaker.getMin(q1) == MS::kSuccess && q1 == 0.5);
    CHECK(quadMaker.setMax(10.5) == MS::kSuccess && quadMaker.getMax(q1) == MS::kSuccess && q1 == 10.5);
    CHECK(quadMaker.setSoftMin(-1.0) == MS::kSuccess && quadMaker.hasSoftMin(&status) && quadMaker.getSoftMin(q1) == MS::kSuccess && q1 == -1.0);
    CHECK(quadMaker.setSoftMax(21.0) == MS::kSuccess && quadMaker.hasSoftMax(&status) && quadMaker.getSoftMax(q1) == MS::kSuccess && q1 == 21.0);

    MFnNumericAttribute pairMaker;
    MObject pair = pairMaker.create("azPair", "azp", x, y, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !pair.isNull());
    CHECK(pairMaker.unitType(&status) == MFnNumericData::k2Double);
    CHECK(pairMaker.setDefault(15, 16) == MS::kSuccess);
    int p1 = 0, p2 = 0;
    CHECK(pairMaker.getDefault(p1, p2) == MS::kSuccess && p1 == 15 && p2 == 16);
    CHECK(pairMaker.setDefault(17.0f, 18.0f) == MS::kSuccess);
    float f1 = 0, f2 = 0;
    CHECK(pairMaker.getDefault(f1, f2) == MS::kSuccess && f1 == 17.0f && f2 == 18.0f);
    return 0;
}
