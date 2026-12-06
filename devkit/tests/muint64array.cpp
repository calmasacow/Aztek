// MUint64Array: every construction form, growth, indexed writes, iteration and stream output.

#include <maya/MUint64Array.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <sstream>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::strcmp(MUint64Array::className(), "MUint64Array") == 0);

    const MUint64 source[3] = {4ull, 5000000000ull, 6ull};
    MUint64Array fromSource(source, 3);
    CHECK(fromSource.length() == 3 && fromSource[0] == 4ull && fromSource[1] == 5000000000ull);

    MUint64Array copied(fromSource);
    CHECK(copied.length() == 3 && copied[2] == 6ull);

    MUint64Array sized(4, 7ull);
    CHECK(sized.length() == 4 && sized[0] == 7ull && sized[3] == 7ull);

    MUint64Array assigned;
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[1] == 5000000000ull);

    CHECK(assigned.set(9ull, 1) == MS::kSuccess);
    CHECK(assigned[1] == 9ull);
    CHECK(assigned.set(1ull, 99) == MS::kFailure);

    CHECK(assigned.append(10ull) == MS::kSuccess);
    CHECK(assigned.length() == 4 && assigned[3] == 10ull);
    CHECK(assigned.insert(11ull, 0) == MS::kSuccess);
    CHECK(assigned[0] == 11ull && assigned.length() == 5);
    CHECK(assigned.remove(0) == MS::kSuccess);
    CHECK(assigned[0] == 4ull && assigned.length() == 4);
    CHECK(assigned.remove(9) == MS::kFailure);

    CHECK(assigned.setLength(6) == MS::kSuccess);
    CHECK(assigned.length() == 6);

    MUint64 out[6] = {0, 0, 0, 0, 0, 0};
    CHECK(assigned.get(out) == MS::kSuccess);
    CHECK(out[0] == 4ull && out[1] == 9ull && out[2] == 6ull && out[3] == 10ull);

    CHECK(assigned.copy(fromSource) == MS::kSuccess);
    CHECK(assigned.length() == 3 && assigned[2] == 6ull);

    assigned.setSizeIncrement(8);
    CHECK(assigned.sizeIncrement() == 8);

    MUint64 visited = 0;
    for (MUint64Array::Iterator it = assigned.begin(); it != assigned.end(); ++it) visited += *it;
    CHECK(visited == 5000000010ull);

    const MUint64Array& constant = assigned;
    MUint64 constVisited = 0;
    for (MUint64Array::ConstIterator it = constant.begin(); it != constant.end(); ++it) constVisited += *it;
    CHECK(constVisited == 5000000010ull);
    for (MUint64Array::ConstIterator it = constant.cbegin(); it != constant.cend(); ++it) constVisited += 1;
    CHECK(constVisited == 5000000013ull);

    assigned[0] = 42ull;
    CHECK(assigned[0] == 42ull);

    std::ostringstream text;
    text << assigned;
    CHECK(text.str() == "[42, 5000000000, 6]");

    CHECK(assigned.clear() == MS::kSuccess);
    CHECK(assigned.length() == 0);
    return 0;
}
