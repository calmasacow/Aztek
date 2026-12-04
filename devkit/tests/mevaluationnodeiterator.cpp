#include <maya/MEvaluationNodeIterator.h>
#include <maya/MEvaluationNode.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MEvaluationNodeIterator::className()) == "MEvaluationNodeIterator");

    MEvaluationNode node;
    MStatus status;
    MEvaluationNodeIterator it(node, &status);
    CHECK(status == MS::kSuccess);
    CHECK(it.isDone());
    CHECK(it.plug().isNull());
    it.next();
    CHECK(it.isDone());
    it.reset();
    CHECK(it.isDone());

    MEvaluationNodeIterator copy(it);
    CHECK(copy.isDone());
    CHECK(copy.plug().isNull());
    MEvaluationNodeIterator assigned(node);
    assigned = copy;
    CHECK(assigned.isDone());
    return 0;
}
