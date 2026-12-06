// MVectorArray: packed construction, element edits and bulk access.

#include <maya/MVectorArray.h>
#include <maya/MVector.h>
#include <cassert>
#include <sstream>

int main() {
    const float source[2][3] = {{1.0f, 2.0f, 3.0f}, {4.0f, 5.0f, 6.0f}};
    MVectorArray array(source, 2);
    assert(array.length() == 2);
    assert(array[1].z == 6.0f);

    double element[3] = {7.0, 8.0, 9.0};
    assert(array.set(element, 0) == MS::kSuccess);
    assert(array[0].x == 7.0);

    assert(array.insert(MVector(1.0, 1.0, 1.0), 1) == MS::kSuccess);
    assert(array.length() == 3);
    assert(array[1].y == 1.0);

    assert(array.remove(1) == MS::kSuccess);
    assert(array.length() == 2);

    float packed[2][3];
    assert(array.get(packed) == MS::kSuccess);
    assert(packed[0][2] == 9.0f);

    std::ostringstream text;
    text << array;
    assert(text.str().find("9") != std::string::npos);

    MVectorArray copy(array);
    assert(copy.length() == array.length());
    assert(copy[0] == array[0]);
    return 0;
}
