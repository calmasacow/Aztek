// MCallbackIdArray: the callback id array's constructors, element access, edits, copying and output.

#include <maya/MCallbackIdArray.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MCallbackIdArray::className()) == "MCallbackIdArray");

    MCallbackIdArray empty;
    CHECK(empty.length() == 0);
    const MCallbackId source[3] = {11, 22, 33};
    MCallbackIdArray fromSource(source, 3);
    CHECK(fromSource.length() == 3);
    CHECK(fromSource[0] == 11 && fromSource[2] == 33);

    MCallbackIdArray sized(4, 9);
    CHECK(sized.length() == 4);
    CHECK(sized[3] == 9);

    MCallbackIdArray values;
    CHECK(values.setLength(3) == MS::kSuccess);
    CHECK(values.length() == 3);
    CHECK(values.set(7, 0) == MS::kSuccess);
    CHECK(values.set(8, 1) == MS::kSuccess);
    CHECK(values.set(9, 2) == MS::kSuccess);
    CHECK(values.set(1, 3) == MS::kFailure);
    CHECK(values[0] == 7);
    values[1] = 18;
    CHECK(values[1] == 18);

    MCallbackId copied[3] = {0, 0, 0};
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

    MCallbackIdArray copiedArray(values);
    CHECK(copiedArray.length() == values.length());
    MCallbackIdArray assigned;
    CHECK(assigned.copy(values) == MS::kSuccess);
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[2] == 33);

    unsigned int walked = 0;
    for (MCallbackIdArray::Iterator it = values.begin(); it != values.end(); ++it) ++walked;
    CHECK(walked == values.length());
    const MCallbackIdArray& view = values;
    walked = 0;
    for (MCallbackIdArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == values.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << fromSource;
    CHECK(text.str() == "[11, 22, 33]");

    CHECK(values.clear() == MS::kSuccess);
    CHECK(values.length() == 0);
    return 0;
}
