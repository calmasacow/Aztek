// MThreadUtils thread count and cache-line queries, through the public kit header.
#include <maya/MThreadUtils.h>

#include <cstdio>

static int failures = 0;
static void check(bool ok, const char* what) { if (!ok) { std::printf("FAIL %s\n", what); ++failures; } }

int main() {
    MThreadUtils::syncNumOpenMPThreads();
    check(MThreadUtils::getNumThreads() >= 1, "thread count is positive");
    check(MThreadUtils::getCacheLineSize() >= 32, "cache line size is a real line size");
    MThreadUtils::setNumThreads(2);
    check(MThreadUtils::getNumThreads() >= 1, "thread count is still positive");
    if (failures) { std::printf("%d MThreadUtils checks failed\n", failures); return 1; }
    std::printf("MThreadUtils checks passed\n");
    return 0;
}
