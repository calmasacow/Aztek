// MObjectArray: construction, element access, growth, copying and bulk reads.

#include <maya/MObjectArray.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MObjectArray::className()) == "MObjectArray");
    MObjectArray array;
    CHECK(array.length() == 0);
    CHECK(array.setLength(3) == MS::kSuccess);
    CHECK(array.length() == 3);
    MObject first;
    CHECK(array.set(first, 1) == MS::kSuccess);
    CHECK(array[1] == first);
    CHECK(array.append(MObject()) == MS::kSuccess);
    CHECK(array.length() == 4);
    CHECK(array.insert(MObject(), 0) == MS::kSuccess);
    CHECK(array.length() == 5);
    CHECK(array.remove(0) == MS::kSuccess);
    CHECK(array.length() == 4);
    CHECK(array.remove(99) == MS::kFailure);

    MObject objects[4];
    CHECK(array.get(objects) == MS::kSuccess);
    MObjectArray copied(array);
    CHECK(copied.length() == 4);
    MObjectArray assigned;
    CHECK(assigned.copy(array) == MS::kSuccess);
    assigned = array;
    CHECK(assigned.length() == 4);
    array.setSizeIncrement(8);
    CHECK(array.sizeIncrement() == 8);
    CHECK(array.begin() != array.end());
    CHECK(array.cbegin() != array.cend());
    const MObjectArray& view = array;
    CHECK(view.begin() != view.end());
    CHECK(array.clear() == MS::kSuccess);
    CHECK(array.length() == 0);

    MObject source[2];
    MObjectArray fromSource(source, 2);
    CHECK(fromSource.length() == 2);
    MObjectArray sized(2, first);
    CHECK(sized.length() == 2 && sized[0] == first);
    return 0;
}
