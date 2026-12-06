// MUintArray: every construction form, growth, indexed writes, iteration and stream output.

#include <maya/MUintArray.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <sstream>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::strcmp(MUintArray::className(), "MUintArray") == 0);

    const unsigned int source[3] = {4u, 5u, 6u};
    MUintArray fromSource(source, 3);
    CHECK(fromSource.length() == 3 && fromSource[0] == 4u && fromSource[1] == 5u && fromSource[2] == 6u);

    MUintArray copied(fromSource);
    CHECK(copied.length() == 3 && copied[2] == 6u);

    MUintArray sized(4, 7u);
    CHECK(sized.length() == 4 && sized[0] == 7u && sized[3] == 7u);

    MUintArray assigned;
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[1] == 5u);

    CHECK(assigned.set(9u, 1) == MS::kSuccess);
    CHECK(assigned[1] == 9u);
    CHECK(assigned.set(1u, 99) == MS::kFailure);

    CHECK(assigned.append(10u) == MS::kSuccess);
    CHECK(assigned.length() == 4 && assigned[3] == 10u);
    CHECK(assigned.insert(11u, 0) == MS::kSuccess);
    CHECK(assigned[0] == 11u && assigned.length() == 5);
    CHECK(assigned.remove(0) == MS::kSuccess);
    CHECK(assigned[0] == 4u && assigned.length() == 4);
    CHECK(assigned.remove(9) == MS::kFailure);

    CHECK(assigned.setLength(6) == MS::kSuccess);
    CHECK(assigned.length() == 6);

    unsigned int out[6] = {0, 0, 0, 0, 0, 0};
    CHECK(assigned.get(out) == MS::kSuccess);
    CHECK(out[0] == 4u && out[1] == 9u && out[2] == 6u && out[3] == 10u);

    CHECK(assigned.copy(fromSource) == MS::kSuccess);
    CHECK(assigned.length() == 3 && assigned[2] == 6u);

    assigned.setSizeIncrement(8);
    CHECK(assigned.sizeIncrement() == 8);

    unsigned int visited = 0;
    for (MUintArray::Iterator it = assigned.begin(); it != assigned.end(); ++it) visited += *it;
    CHECK(visited == 15u);

    const MUintArray& constant = assigned;
    unsigned int constVisited = 0;
    for (MUintArray::ConstIterator it = constant.begin(); it != constant.end(); ++it) constVisited += *it;
    CHECK(constVisited == 15u);
    for (MUintArray::ConstIterator it = constant.cbegin(); it != constant.cend(); ++it) constVisited += 1;
    CHECK(constVisited == 18u);

    assigned[0] = 42u;
    CHECK(assigned[0] == 42u);

    std::ostringstream text;
    text << assigned;
    CHECK(text.str() == "[42, 5, 6]");

    CHECK(assigned.clear() == MS::kSuccess);
    CHECK(assigned.length() == 0);
    return 0;
}
