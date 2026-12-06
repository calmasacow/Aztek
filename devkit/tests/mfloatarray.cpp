// MFloatArray: the float array's constructors, double conversions, element access, edits, copying and output.

#include <maya/MFloatArray.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFloatArray::className()) == "MFloatArray");

    MFloatArray empty;
    CHECK(empty.length() == 0);
    const float source[3] = {4.5f, 5.5f, 6.5f};
    MFloatArray fromSource(source, 3);
    CHECK(fromSource.length() == 3);
    CHECK(fromSource[0] == 4.5f && fromSource[2] == 6.5f);
    const double wide[2] = {1.25, 2.5};
    MFloatArray fromWide(wide, 2);
    CHECK(fromWide.length() == 2);
    CHECK(fromWide[1] == 2.5f);

    MFloatArray sized(4, 9.5f);
    CHECK(sized.length() == 4);
    CHECK(sized[3] == 9.5f);

    MFloatArray values;
    CHECK(values.setLength(3) == MS::kSuccess);
    CHECK(values.length() == 3);
    CHECK(values.set(7.5f, 0) == MS::kSuccess);
    CHECK(values.set(8.25, 1) == MS::kSuccess);
    CHECK(values.set(9.0f, 2) == MS::kSuccess);
    CHECK(values.set(1.0f, 3) == MS::kFailure);
    CHECK(values[0] == 7.5f);
    values[1] = 18.5f;
    CHECK(values[1] == 18.5f);

    float copied[3] = {0, 0, 0};
    CHECK(values.get(copied) == MS::kSuccess);
    CHECK(copied[1] == 18.5f);
    double widened[3] = {0, 0, 0};
    CHECK(values.get(widened) == MS::kSuccess);
    CHECK(widened[2] == 9.0);

    CHECK(values.append(10.0f) == MS::kSuccess);
    CHECK(values.insert(11.0f, 1) == MS::kSuccess);
    CHECK(values.length() == 5);
    CHECK(values[1] == 11.0f && values[4] == 10.0f);
    CHECK(values.remove(1) == MS::kSuccess);
    CHECK(values.remove(99) == MS::kFailure);
    CHECK(values.length() == 4);

    values.setSizeIncrement(6);
    CHECK(values.sizeIncrement() == 6);

    MFloatArray copiedArray(values);
    CHECK(copiedArray.length() == values.length());
    MFloatArray assigned;
    CHECK(assigned.copy(values) == MS::kSuccess);
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[2] == 6.5f);

    unsigned int walked = 0;
    for (MFloatArray::Iterator it = values.begin(); it != values.end(); ++it) ++walked;
    CHECK(walked == values.length());
    const MFloatArray& view = values;
    walked = 0;
    for (MFloatArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == values.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << fromSource;
    CHECK(text.str() == "[4.5, 5.5, 6.5]");

    CHECK(values.clear() == MS::kSuccess);
    CHECK(values.length() == 0);
    return 0;
}
