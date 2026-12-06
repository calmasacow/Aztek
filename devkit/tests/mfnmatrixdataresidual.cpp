#include <maya/MFnMatrixData.h>
#include <maya/MTransformationMatrix.h>
#include <cstdio>
#include <cstdlib>
#include <string>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    CHECK(std::string(MFnMatrixData::className()) == "MFnMatrixData");
    MTransformationMatrix tm;
    tm.setTranslation(MVector(1,2,3), MSpace::kTransform);
    MFnMatrixData maker;
    MStatus status;
    MObject data = maker.create(tm, &status);
    CHECK(status == MS::kSuccess);
    CHECK(maker.isTransformation(&status));
    CHECK(maker.matrix(&status)(3,0) == 1.0);
    MMatrix m;
    m(3,0) = 4.0;
    CHECK(maker.set(m) == MS::kSuccess);
    CHECK(maker.matrix()(3,0) == 4.0);
    return 0;
}
