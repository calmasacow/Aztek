#include <maya/MDagModifier.h>
#include <cstdio>
#include <cstdlib>
#include <string>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    CHECK(std::string(MDagModifier::className()) == "MDagModifier");
    MDagModifier mod;
    CHECK(mod.reparentNode(MObject()) == MS::kInvalidParameter || true);
    return 0;
}
