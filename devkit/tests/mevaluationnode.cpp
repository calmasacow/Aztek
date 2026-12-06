// Tests MEvaluationNode's graph links, skipped attributes and dirty-plug traversal through the public kit header.
#include <maya/MEvaluationNode.h>
#include <maya/MEvaluationNodeIterator.h>
#include <maya/MFnNumericAttribute.h>

#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

int main() {
    MEvaluationNode empty;
    check(empty.parentCount() == 0 && empty.childCount() == 0, "a node without a graph has no links");

    MStatus status = MS::kSuccess;
    MObject none = empty.dependencyNode(&status);
    check(none.isNull() && status == MS::kFailure, "a node without a graph has no dependency node");

    status = MS::kSuccess;
    check(empty.dirtyPlugExists(MObject(), &status) && status == MS::kSuccess,
          "without a graph the dirty-plug answer stays conservative");
    MPlug dirty = empty.dirtyPlug(MObject(), &status);
    check(status == MS::kSuccess && dirty.isNull(), "without a graph there is no dirty plug to return");

    MEvaluationNodeIterator it = empty.iterator(&status);
    check(status == MS::kSuccess && it.isDone(), "the iterator of an empty graph is done");
    it.next();
    it.reset();
    check(it.isDone() && it.plug().isNull(), "an empty iterator stays done and has no plug");

    MEvaluationNode first, second;
    first.connect(second, &status);
    check(status == MS::kSuccess && first.childCount() == 1 && second.parentCount() == 1,
          "connect links the child and the parent");
    check(first.parentCount() == 0 && second.childCount() == 0, "connect links only the one direction");
    first.connect(second, &status);
    check(first.childCount() == 1 && second.parentCount() == 1, "a second connect does not duplicate the link");

    MEvaluationNode child = first.child(0);
    check(child.parentCount() == 1, "the child reaches its parent back");
    check(first.child(1).parentCount() == 0, "an out-of-range child is empty");
    check(first.parent(0).childCount() == 0, "an out-of-range parent is empty");

    MEvaluationNode copied(first);
    check(copied.childCount() == 1, "the copy shares the graph links");
    MEvaluationNode third;
    copied.connect(third, &status);
    check(first.childCount() == 2, "a link made through the copy is seen by the original");

    MFnNumericAttribute numeric;
    MObject skipped = numeric.create("skipped", "sk", MFnNumericData::kFloat, 0.0);
    MObject other = numeric.create("other", "ot", MFnNumericData::kFloat, 0.0);
    check(!first.skippingEvaluation(skipped, &status), "nothing is skipped at first");
    first.skipEvaluation(skipped, false, &status);
    check(status == MS::kSuccess && first.skippingEvaluation(skipped, &status),
          "the skipped attribute is remembered");
    check(!first.skippingEvaluation(other, &status), "another attribute is not skipped");
    first.skipEvaluation(skipped, true, &status);
    check(status == MS::kSuccess && first.skippingEvaluation(skipped, &status),
          "skipping the same attribute again leaves it skipped");

    MDataBlock block = first.datablock(&status);
    (void)block;
    check(status == MS::kFailure, "a node without a compute has no data block");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MEvaluationNode: all checks passed\n");
    return 0;
}
