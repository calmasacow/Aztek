// MDGContextGuard: a scoped current evaluation context, restored on destruction and nested safely.

#include <maya/MDGContext.h>
#include <maya/MDGContextGuard.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MDGContext normal;
    CHECK(normal.isNormal());
    CHECK(normal.isCurrent());

    MTime early(3.0, MTime::kSeconds);
    MTime late(8.0, MTime::kSeconds);
    MDGContext earlyContext(early);
    MDGContext lateContext(late);
    CHECK(!earlyContext.isNormal());
    CHECK(!earlyContext.isCurrent());

    {
        MDGContextGuard outer(earlyContext);
        CHECK(earlyContext.isCurrent());
        CHECK(!normal.isCurrent());
        CHECK(!lateContext.isCurrent());

        {
            MDGContextGuard inner(lateContext);
            CHECK(lateContext.isCurrent());
            CHECK(!earlyContext.isCurrent());
        }

        CHECK(earlyContext.isCurrent());
        CHECK(!lateContext.isCurrent());
    }

    CHECK(normal.isCurrent());
    CHECK(!earlyContext.isCurrent());
    CHECK(!lateContext.isCurrent());

    {
        MDGContextGuard direct(normal);
        CHECK(normal.isCurrent());
    }
    CHECK(normal.isCurrent());
    return 0;
}
