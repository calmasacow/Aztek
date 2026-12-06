// MFnDoubleArrayData: element access, element update and class name.

#include "aztek/kit/all.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MFnDoubleArrayData fn;
    MStatus status = MS::kFailure;
    MDoubleArray values; values.append(1.5); values.append(2.5);
    MObject data = fn.create(values, &status);
    assert(status == MS::kSuccess && !data.isNull());
    assert(fn.length() == 2);
    assert(fn[1] == 2.5);
    assert(fn.set(4.5, 0) == MS::kSuccess);
    assert(fn[0] == 4.5);
    assert(std::string(MFnDoubleArrayData::className()) == "MFnDoubleArrayData");
    return 0;
}
