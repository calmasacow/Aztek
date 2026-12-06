// MFnData: construction and type.

#include "aztek/kit/all.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MFnData empty;
    assert(empty.type() == MFn::kData);
    assert(std::string(MFnData::className()) == "MFnData");
    MStatus status = MS::kFailure;
    MObject object;
    MFnData fn(object, &status);
    assert(status == MS::kInvalidParameter);
    const MObject constObject;
    MFnData constFn(constObject, &status);
    assert(status == MS::kInvalidParameter);
    return 0;
}
