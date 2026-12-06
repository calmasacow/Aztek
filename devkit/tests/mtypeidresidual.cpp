#include <maya/MTypeId.h>
#include <cstdio>
#include <cstdlib>
#include <string>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    CHECK(std::string(MTypeId::className()) == "MTypeId");
    MTypeId a(0x1234, 0x78);
    CHECK(a.id() == 0x123478u);
    MTypeId b(a);
    CHECK(b == a);
    b = MTypeId(7);
    CHECK(b.id() == 7u);
    CHECK(b != a);
    return 0;
}
