// MDoubleArray: the double array's constructors, float conversions, element access, edits, copying and output.

#include <maya/MDoubleArray.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MDoubleArray::className()) == "MDoubleArray");

    MDoubleArray empty;
    CHECK(empty.length() == 0);
    const double source[3] = {4.5, 5.5, 6.5};
    MDoubleArray fromSource(source, 3);
    CHECK(fromSource.length() == 3);
    CHECK(fromSource[0] == 4.5 && fromSource[2] == 6.5);
    const float narrow[2] = {1.25f, 2.5f};
    MDoubleArray fromNarrow(narrow, 2);
    CHECK(fromNarrow.length() == 2);
    CHECK(fromNarrow[1] == 2.5);

    MDoubleArray sized(4, 9.5);
    CHECK(sized.length() == 4);
    CHECK(sized[3] == 9.5);

    MDoubleArray values;
    CHECK(values.setLength(3) == MS::kSuccess);
    CHECK(values.length() == 3);
    CHECK(values.set(7.5, 0) == MS::kSuccess);
    CHECK(values.set(8.25f, 1) == MS::kSuccess);
    CHECK(values.set(9.0, 2) == MS::kSuccess);
    CHECK(values.set(1.0, 3) == MS::kFailure);
    CHECK(values[0] == 7.5);
    values[1] = 18.5;
    CHECK(values[1] == 18.5);

    double copied[3] = {0, 0, 0};
    CHECK(values.get(copied) == MS::kSuccess);
    CHECK(copied[1] == 18.5);
    float narrowed[3] = {0, 0, 0};
    CHECK(values.get(narrowed) == MS::kSuccess);
    CHECK(narrowed[2] == 9.0f);

    CHECK(values.append(10.0) == MS::kSuccess);
    CHECK(values.insert(11.0, 1) == MS::kSuccess);
    CHECK(values.length() == 5);
    CHECK(values[1] == 11.0 && values[4] == 10.0);
    CHECK(values.remove(1) == MS::kSuccess);
    CHECK(values.remove(99) == MS::kFailure);
    CHECK(values.length() == 4);

    values.setSizeIncrement(6);
    CHECK(values.sizeIncrement() == 6);

    MDoubleArray copiedArray(values);
    CHECK(copiedArray.length() == values.length());
    MDoubleArray assigned;
    CHECK(assigned.copy(values) == MS::kSuccess);
    assigned = fromSource;
    CHECK(assigned.length() == 3 && assigned[2] == 6.5);

    unsigned int walked = 0;
    for (MDoubleArray::Iterator it = values.begin(); it != values.end(); ++it) ++walked;
    CHECK(walked == values.length());
    const MDoubleArray& view = values;
    walked = 0;
    for (MDoubleArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == values.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << fromSource;
    CHECK(text.str() == "[4.5, 5.5, 6.5]");

    CHECK(values.clear() == MS::kSuccess);
    CHECK(values.length() == 0);
    return 0;
}
