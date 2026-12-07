// MItInstancer: the empty-scene contract and every accessor at the end of iteration.

#include <maya/MDagPath.h>
#include <maya/MItInstancer.h>
#include <maya/MMatrix.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItInstancer::className()) == "MItInstancer");
    MItInstancer iterator;
    CHECK(iterator.isDone());
    CHECK(iterator.instancer().isNull());
    CHECK(iterator.path().node().isNull());
    CHECK(iterator.instancerPath().node().isNull());
    CHECK(iterator.matrix() == MMatrix::identity);
    CHECK(iterator.instancerId() == 0);
    CHECK(iterator.particleId() == 0);
    CHECK(iterator.pathId() == 0);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.nextParticle() == MS::kSuccess);
    CHECK(iterator.nextInstancer() == MS::kSuccess);
    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.isDone());
    return 0;
}
