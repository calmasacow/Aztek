// MItDag: traversal settings, the empty iterator and the under-world flag.

#include <maya/MItDag.h>
#include <cassert>
#include <cstring>

int main() {
    assert(std::strcmp(MItDag::className(), "MItDag") == 0);

    MStatus status = MS::kFailure;
    MItDag empty(MItDag::kDepthFirst, MFn::kInvalid, &status);
    assert(status == MS::kSuccess);
    assert(empty.getType(&status) == MItDag::kDepthFirst);
    assert(status == MS::kSuccess);
    assert(empty.isDone(&status));
    assert(status == MS::kSuccess);

    assert(empty.traverseUnderWorld(true) == MS::kSuccess);
    assert(empty.willTraverseUnderWorld(&status));
    assert(status == MS::kSuccess);
    assert(empty.traverseUnderWorld(false) == MS::kSuccess);
    assert(!empty.willTraverseUnderWorld(&status));

    MDagPathArray paths;
    paths.append(MDagPath());
    assert(empty.getAllPaths(paths) == MS::kFailure);
    assert(paths.length() == 0);

    status = MS::kSuccess;
    assert(empty.instanceCount(false, &status) == 0);
    assert(status == MS::kFailure);

    MItDag breadth(MItDag::kBreadthFirst, MFn::kTransform, &status);
    assert(status == MS::kSuccess);
    assert(breadth.getType(&status) == MItDag::kBreadthFirst);
    assert(breadth.setTraversalType(MItDag::kDepthFirst) == MS::kSuccess);
    assert(breadth.getType(&status) == MItDag::kDepthFirst);
    assert(breadth.setTraversalType(MItDag::kInvalidType) == MS::kInvalidParameter);
    return 0;
}
