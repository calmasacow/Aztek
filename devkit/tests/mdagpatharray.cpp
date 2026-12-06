// MDagPathArray: construction, element access, growth, copying and iteration.

#include <maya/MDagPathArray.h>
#include <maya/MDagPath.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MDagPathArray::className()) == "MDagPathArray");
    MDagPathArray array;
    CHECK(array.length() == 0);
    CHECK(array.setLength(2) == MS::kSuccess);
    CHECK(array.length() == 2);
    MDagPath path;
    CHECK(array.set(path, 0) == MS::kSuccess);
    CHECK(array[0].isValid() == path.isValid());
    CHECK(array.append(path) == MS::kSuccess);
    CHECK(array.length() == 3);
    CHECK(array.insert(path, 1) == MS::kSuccess);
    CHECK(array.length() == 4);
    CHECK(array.remove(1) == MS::kSuccess);
    CHECK(array.length() == 3);
    CHECK(array.remove(99) == MS::kFailure);
    MDagPathArray copied(array);
    CHECK(copied.length() == 3);
    MDagPathArray assigned;
    CHECK(assigned.copy(array) == MS::kSuccess);
    assigned = array;
    CHECK(assigned.length() == 3);
    array.setSizeIncrement(4);
    CHECK(array.sizeIncrement() == 4);
    CHECK(array.begin() != array.end());
    CHECK(array.cbegin() != array.cend());
    const MDagPathArray& view = array;
    CHECK(view.begin() != view.end());
    CHECK(array.clear() == MS::kSuccess);
    CHECK(array.length() == 0);
    MDagPathArray sized(2, path);
    CHECK(sized.length() == 2);
    return 0;
}
