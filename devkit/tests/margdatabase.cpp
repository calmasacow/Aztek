// MArgDatabase: construction and class identity.

#include "aztek/kit/all.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MSyntax syntax;
    MArgList args;
    MStatus status = MS::kFailure;
    MArgDatabase database(syntax, args, &status);
    assert(status == MS::kSuccess);
    (void)database;
    assert(std::string(MArgDatabase::className()) == "MArgDatabase");
    return 0;
}
