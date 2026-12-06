// MColorArray: creation, element access and bulk colour access.

#include <maya/MColorArray.h>
#include <maya/MColor.h>
#include <cassert>

int main() {
    MColorArray array(2, MColor(0.1f, 0.2f, 0.3f, 0.4f));
    assert(array.length() == 2);
    assert(array[0] == MColor(0.1f, 0.2f, 0.3f, 0.4f));
    assert(array.set(0, 0.5f, 0.6f, 0.7f, 0.8f) == MS::kSuccess);
    float values[1][4] = {{0.0f, 0.0f, 0.0f, 1.0f}};
    array.get(values);
    assert(values[0][0] == 0.5f && values[0][3] == 0.8f);
    assert(array.append(1.0f, 0.0f, 0.0f) == MS::kSuccess);
    assert(array.length() == 3);
    return 0;
}
