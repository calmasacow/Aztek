// MPointArray: construction from packed arrays, element edits and bulk access.

#include <maya/MPointArray.h>
#include <maya/MPoint.h>
#include <cassert>
#include <sstream>

int main() {
    const double source[2][4] = {{1.0, 2.0, 3.0, 1.0}, {4.0, 5.0, 6.0, 1.0}};
    MPointArray array(source, 2);
    assert(array.length() == 2);
    assert(array[1].y == 5.0);

    assert(array.set(0, 7.0, 8.0, 9.0) == MS::kSuccess);
    assert(array[0].w == 1.0);
    double element[4] = {0.0, 0.0, 0.0, 2.0};
    assert(array.set(element, 0) == MS::kSuccess);
    assert(array[0].w == 2.0);

    assert(array.append(10.0, 11.0, 12.0, 1.0) == MS::kSuccess);
    assert(array.length() == 3);

    double packed[3][4];
    assert(array.get(packed) == MS::kSuccess);
    assert(packed[2][2] == 12.0);

    std::ostringstream text;
    text << array;
    assert(text.str().find("12") != std::string::npos);

    MPointArray copy;
    assert(copy.copy(array) == MS::kSuccess);
    assert(copy.length() == array.length());
    return 0;
}
