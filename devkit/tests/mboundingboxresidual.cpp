#include <maya/MBoundingBox.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MBoundingBox a(MPoint(0,0,0), MPoint(2,3,4));
    MBoundingBox b(a);
    CHECK(b.width() == 2.0 && b.height() == 3.0 && b.depth() == 4.0);
    MBoundingBox c;
    c = a;
    CHECK(c.min() == a.min() && c.max() == a.max());
    c = c;
    CHECK(c.width() == 2.0);
    return 0;
}
