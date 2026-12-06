// MPlugArray: sizing, insertion, removal, copying and iteration.

#include <maya/MPlugArray.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MPlugArray::className()) == "MPlugArray");

    MPlugArray array;
    CHECK(array.length() == 0);
    CHECK(array.append(MPlug()) == MS::kSuccess);
    CHECK(array.length() == 1);
    CHECK(array.insert(MPlug(), 0) == MS::kSuccess);
    CHECK(array.length() == 2);
    CHECK(array.set(MPlug(), 1) == MS::kSuccess);
    CHECK(array.set(MPlug(), 9) == MS::kFailure);
    CHECK(array.setLength(4) == MS::kSuccess);
    CHECK(array.length() == 4);
    CHECK(array.remove(0) == MS::kSuccess);
    CHECK(array.length() == 3);
    CHECK(array.remove(9) == MS::kFailure);

    array.setSizeIncrement(8);
    CHECK(array.sizeIncrement() == 8);

    MPlug storage[3];
    CHECK(array.get(storage) == MS::kSuccess);

    MPlugArray copy;
    CHECK(copy.copy(array) == MS::kSuccess);
    CHECK(copy.length() == array.length());
    copy = array;
    CHECK(copy.length() == array.length());

    MPlugArray sized(2, MPlug());
    CHECK(sized.length() == 2);

    unsigned int visited = 0;
    for (MPlugArray::iterator it = copy.begin(); it != copy.end(); ++it) ++visited;
    CHECK(visited == copy.length());
    visited = 0;
    for (MPlugArray::const_iterator it = copy.cbegin(); it != copy.cend(); ++it) ++visited;
    CHECK(visited == copy.length());

    CHECK(copy.clear() == MS::kSuccess);
    CHECK(copy.length() == 0);
    return 0;
}
