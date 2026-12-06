// MMatrixArray: construction, element access and bulk operations.

#include <maya/MMatrixArray.h>
#include <maya/MMatrix.h>
#include <cassert>

int main() {
    MMatrixArray array(2);
    assert(array.length() == 2);
    MMatrix m; m[0][3] = 5.0;
    assert(array.set(m, 0) == MS::kSuccess);
    assert(array[0][0][3] == 5.0);
    assert(array.append(MMatrix()) == MS::kSuccess);
    assert(array.length() == 3);
    assert(array.remove(1) == MS::kSuccess);
    assert(array.length() == 2);
    return 0;
}
