// MFnVectorArrayData: element access and update.

#include "aztek/kit/all.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MFnVectorArrayData fn;
    MStatus status = MS::kFailure;
    MVectorArray values;
    values.append(MVector(1, 2, 3));
    values.append(MVector(4, 5, 6));
    MObject data = fn.create(values, &status);
    assert(status == MS::kSuccess && !data.isNull());
    assert(fn.length() == 2);
    assert(fn[1] == MVector(4, 5, 6));
    assert(fn.set(MVector(7, 8, 9), 0) == MS::kSuccess);
    assert(fn[0] == MVector(7, 8, 9));
    assert(std::string(MFnVectorArrayData::className()) == "MFnVectorArrayData");
    return 0;
}
