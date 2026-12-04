#include <maya/MPxPolyTrg.h>
#include <maya/MDataBlock.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void triangulate(const float*, const float*, const int*, const int, const int, unsigned short*) {}
void other(const float*, const float*, const int*, const int, const int, unsigned short*) {}
}

int main() {
    MPxPolyTrg node;
    CHECK(node.isAbstractClass());
    node.postConstructor();

    MPlug plug;
    MDataBlock block(0);
    CHECK(node.compute(plug, block) == MS::kNotImplemented);

    CHECK(node.registerTrgFunction("kitTriangulation", triangulate) == MS::kSuccess);
    CHECK(node.registerTrgFunction("kitTriangulation", other) == MS::kFailure);
    CHECK(node.registerTrgFunction(0, triangulate) == MS::kInvalidParameter);
    CHECK(node.registerTrgFunction("kitTriangulation", 0) == MS::kInvalidParameter);
    CHECK(node.unregisterTrgFunction("kitTriangulation") == MS::kSuccess);
    CHECK(node.unregisterTrgFunction("kitTriangulation") == MS::kFailure);
    CHECK(node.unregisterTrgFunction(0) == MS::kInvalidParameter);

    CHECK(node.registerTrgFunction("second", other) == MS::kSuccess);
    CHECK(node.unregisterTrgFunction("second") == MS::kSuccess);
    return 0;
}
