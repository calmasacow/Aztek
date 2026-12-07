// MPluginCallableInfo: the opaque helper type plug-in declarations name.

#include <maya/MPluginCallableInfo.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPluginCallableInfo info;
    MPluginCallableInfo copy(info);
    (void)copy;
    CHECK(sizeof(info) >= 1);
    return 0;
}
