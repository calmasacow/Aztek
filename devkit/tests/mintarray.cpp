// MIntArray: the integer array's constructors, element access, edits, copying and output.

#include <maya/MIntArray.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MIntArray::className()) == "MIntArray");

    MIntArray empty;
    CHECK(empty.length() == 0);
    const int source[3] = {4, 5, 6};
    MIntArray fromSource(source, 3);
    CHECK(fromSource.length() == 3);
    CHECK(fromSource[0] == 4 && fromSource[2] == 6);

    MIntArray sized(4, 9);
    CHECK(sized.length() == 4);
    CHECK(sized[3] == 9);

    MIntArray values;
    CHECK(values.setLength(3) == MS::kSuccess);
    CHECK(values.length() == 3);
    CHECK(values.set(7, 0) == MS::kSuccess);
    CHECK(values.set(8, 1) == MS::kSuccess);
    CHECK(values.set(9, 2) == MS::kSuccess);
    CHECK(values.set(1, 3) == MS::kFailure);
    CHECK(values[0] == 7);
    values[1] = 18;
    CHECK(values[1] == 18);

    int copied[3] = {0, 0, 0};
    CHECK(values.get(copied) == MS::kSuccess);
    CHECK(copied[1] == 18);

    CHECK(values.append(10) == MS::kSuccess);
    CHECK(values.insert(11, 1) == MS::kSuccess);
    CHECK(values.length() == 5);
    CHECK(values[1] == 11 && values[4] == 10);
    CHECK(values.remove(1) == MS::kSuccess);
    CHECK(values.remove(99) == MS::kFailure);
    CHECK(values.length() == 4);

    values.setSizeIncrement(6);
    CHECK(values.sizeIncrement() == 6);

    MIntArray copiedArray(values);
    CHECK(copiedArray.length() == values.length());
    MIntArray assigned;
    CHECK(assigned.copy(values) == MS::kSuccess);
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[2] == 6);

    unsigned int walked = 0;
    for (MIntArray::Iterator it = values.begin(); it != values.end(); ++it) ++walked;
    CHECK(walked == values.length());
    const MIntArray& view = values;
    walked = 0;
    for (MIntArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == values.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << fromSource;
    CHECK(text.str() == "[4, 5, 6]");

    CHECK(values.clear() == MS::kSuccess);
    CHECK(values.length() == 0);
    return 0;
}
