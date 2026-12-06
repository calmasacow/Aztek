// Tests MItGeometry's empty traversal, its position index and its component view through the public kit header.
#include <maya/MItGeometry.h>
#include <maya/MObject.h>

#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

int main() {
    MItGeometry empty;
    MStatus status = MS::kFailure;
    check(empty.isDone(&status) && status == MS::kSuccess, "a default iterator starts done");
    check(empty.count(&status) == 0, "a default iterator counts no points");
    check(empty.exactCount(&status) == 0, "a default iterator's exact count is zero");
    check(empty.index(&status) == -1 && status == MS::kSuccess, "a default iterator has no index");
    check(empty.positionIndex(&status) == -1 && status == MS::kFailure,
          "a default iterator has no position index");

    MObject current = empty.component(&status);
    check(status == MS::kSuccess && !current.isNull(), "component returns the current component object");
    check(empty.currentItem(&status).isNull(), "no current item remains empty");

    check(empty.reset() == MS::kSuccess && empty.isDone(&status), "reset leaves the empty traversal done");
    check(empty.next() == MS::kSuccess, "next on a finished traversal is harmless");

    // The const component view and the deprecated output form both answer.
    MObject out;
    check(empty.component(out) == MS::kSuccess && !out.isNull(), "the output component form answers");
    check(!empty.component(&status).isNull(), "the const component form answers");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MItGeometry: all checks passed\n");
    return 0;
}
