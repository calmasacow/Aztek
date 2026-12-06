// MInt64Array: the 64-bit integer array's constructors, element access, edits, copying and output.

#include <maya/MInt64Array.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MInt64Array::className()) == "MInt64Array");

    MInt64Array empty;
    CHECK(empty.length() == 0);
    const MInt64 source[3] = {4000000000LL, 5, 6000000000LL};
    MInt64Array fromSource(source, 3);
    CHECK(fromSource.length() == 3);
    CHECK(fromSource[0] == 4000000000LL && fromSource[2] == 6000000000LL);

    MInt64Array sized(4, 9000000000LL);
    CHECK(sized.length() == 4);
    CHECK(sized[3] == 9000000000LL);

    MInt64Array values;
    CHECK(values.setLength(3) == MS::kSuccess);
    CHECK(values.length() == 3);
    CHECK(values.set(7, 0) == MS::kSuccess);
    CHECK(values.set(8, 1) == MS::kSuccess);
    CHECK(values.set(9, 2) == MS::kSuccess);
    CHECK(values.set(1, 3) == MS::kFailure);
    CHECK(values[0] == 7);
    values[1] = 18;
    CHECK(values[1] == 18);

    MInt64 copied[3] = {0, 0, 0};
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

    MInt64Array copiedArray(values);
    CHECK(copiedArray.length() == values.length());
    MInt64Array assigned;
    CHECK(assigned.copy(values) == MS::kSuccess);
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[2] == 6000000000LL);

    unsigned int walked = 0;
    for (MInt64Array::Iterator it = values.begin(); it != values.end(); ++it) ++walked;
    CHECK(walked == values.length());
    const MInt64Array& view = values;
    walked = 0;
    for (MInt64Array::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == values.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << fromSource;
    CHECK(text.str() == "[4000000000, 5, 6000000000]");

    CHECK(values.clear() == MS::kSuccess);
    CHECK(values.length() == 0);
    return 0;
}
