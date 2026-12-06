// MDataBlock: the copy, clean-state, context and class-name surface.

#include "aztek/kit/all.h"

#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MDataBlock block(nullptr);
    MDataBlock copy(block);
    (void)copy;
    assert(!block.isClean(MPlug()));
    assert(block.setContext(MDGContext()) == MS::kSuccess);
    MStatus status = MS::kFailure;
    (void)block.context(&status);
    assert(status == MS::kSuccess);
    assert(std::string(MDataBlock::className()) == "MDataBlock");
    return 0;
}
