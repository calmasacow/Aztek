// MFloatVectorArray: construction, element access, growth, copying and bulk reads.

#include <maya/MFloatVectorArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFloatVectorArray::className()) == "MFloatVectorArray");
    MFloatVectorArray empty;
    CHECK(empty.length() == 0);
    CHECK(empty.setLength(3) == MS::kSuccess);
    CHECK(empty.length() == 3);
    CHECK(empty.set(MFloatVector(1, 2, 3), 1) == MS::kSuccess);
    CHECK(empty[1] == MFloatVector(1, 2, 3));
    float floatElement[3] = {4, 5, 6};
    CHECK(empty.set(floatElement, 2) == MS::kSuccess);
    CHECK(empty[2] == MFloatVector(4, 5, 6));
    double doubleElement[3] = {7, 8, 9};
    CHECK(empty.set(doubleElement, 0) == MS::kSuccess);
    CHECK(empty[0] == MFloatVector(7, 8, 9));
    CHECK(empty.append(MFloatVector(10, 11, 12)) == MS::kSuccess);
    CHECK(empty.length() == 4);
    CHECK(empty.insert(MFloatVector(13, 14, 15), 1) == MS::kSuccess);
    CHECK(empty.length() == 5 && empty[1] == MFloatVector(13, 14, 15));
    CHECK(empty.remove(1) == MS::kSuccess);
    CHECK(empty.length() == 4);
    CHECK(empty.remove(99) == MS::kFailure);

    double doubles[4][3];
    CHECK(empty.get(doubles) == MS::kSuccess);
    CHECK(doubles[0][0] == 7 && doubles[3][2] == 12);
    float floats[4][3];
    CHECK(empty.get(floats) == MS::kSuccess);
    CHECK(floats[0][2] == 9);

    MFloatVectorArray copied(empty);
    CHECK(copied.length() == 4 && copied[0] == empty[0]);
    MFloatVectorArray assigned;
    CHECK(assigned.copy(empty) == MS::kSuccess);
    CHECK(assigned.length() == 4);
    assigned = empty;
    CHECK(assigned.length() == 4);

    const MFloatVector vectors[2] = {MFloatVector(1, 1, 1), MFloatVector(2, 2, 2)};
    MFloatVectorArray fromVectors(vectors, 2);
    CHECK(fromVectors.length() == 2 && fromVectors[1] == MFloatVector(2, 2, 2));
    const float rows[2][3] = {{1, 2, 3}, {4, 5, 6}};
    MFloatVectorArray fromRows(rows, 2);
    CHECK(fromRows.length() == 2 && fromRows[1] == MFloatVector(4, 5, 6));
    const double dRows[2][3] = {{7, 8, 9}, {10, 11, 12}};
    MFloatVectorArray fromDoubleRows(dRows, 2);
    CHECK(fromDoubleRows.length() == 2 && fromDoubleRows[0] == MFloatVector(7, 8, 9));
    MFloatVectorArray sized(2, MFloatVector(3, 3, 3));
    CHECK(sized.length() == 2 && sized[0] == MFloatVector(3, 3, 3));

    sized.setSizeIncrement(8);
    CHECK(sized.sizeIncrement() == 8);
    CHECK(sized.begin() != sized.end());
    CHECK(sized.cbegin() != sized.cend());
    const MFloatVectorArray& view = sized;
    CHECK(view.begin() != view.end());
    CHECK(sized.clear() == MS::kSuccess);
    CHECK(sized.length() == 0);
    return 0;
}
