// MDGContext: assignment, the current context and makeCurrent.

#include <maya/MDGContext.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MDGContext::className()) == "MDGContext");
    MDGContext normal;
    CHECK(normal.isCurrent());
    CHECK(MDGContext::current().isNormal());

    MTime when(2.0, MTime::kSeconds);
    MDGContext timed(when);
    MStatus status = MS::kFailure;
    MDGContext previous = timed.makeCurrent(&status);
    CHECK(status == MS::kSuccess);
    CHECK(previous.isNormal());
    CHECK(timed.isCurrent());
    CHECK(MDGContext::current().getTime() == when);

    MDGContext copied;
    copied = timed;
    CHECK(copied.isCurrent());
    CHECK(copied.getTime() == when);

    previous.makeCurrent(&status);
    CHECK(status == MS::kSuccess);
    CHECK(normal.isCurrent());
    CHECK(!timed.isCurrent());
    return 0;
}
