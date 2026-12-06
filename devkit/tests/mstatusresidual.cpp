#include <maya/MStatus.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MStatus s;
    s.set(false, (unsigned char)MS::kFailure, 0);
    CHECK(s == MS::kFailure);
    s.setSuccess();
    CHECK(s == MS::kSuccess);
    s.set(false, (unsigned char)MS::kInvalidParameter, 0);
    CHECK(s.error());
    s.pAPIerror("file", 1);
    CHECK(s == MS::kInvalidParameter);
    return 0;
}
