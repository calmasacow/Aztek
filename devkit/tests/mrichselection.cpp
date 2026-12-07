// MRichSelection: primary selection, symmetry list, matrix, plane and copy/clear behaviour.

#include <maya/MDagPath.h>
#include <maya/MMatrix.h>
#include <maya/MPlane.h>
#include <maya/MRichSelection.h>
#include <maya/MSelectionList.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MRichSelection::className()) == "MRichSelection");
    MRichSelection rich;
    MStatus status = MS::kFailure;
    CHECK(rich.selection().isEmpty(&status) && status == MS::kSuccess);

    MSelectionList primary;
    primary.azAdd("primary", MObject::kNullObj);
    CHECK(rich.setSelection(primary) == MS::kSuccess);
    CHECK(rich.selection().length() == 1);
    MSelectionList readPrimary;
    CHECK(rich.getSelection(readPrimary) == MS::kSuccess);
    CHECK(readPrimary.length() == 1);

    MSelectionList symmetry;
    symmetry.azAdd("mirror", MObject::kNullObj);
    CHECK(rich.azSetSymmetry(symmetry) == MS::kSuccess);
    MSelectionList readSymmetry;
    CHECK(rich.getSymmetry(readSymmetry) == MS::kSuccess);
    CHECK(readSymmetry.length() == 1);

    MMatrix matrix;
    matrix[0][3] = 2.0;
    matrix[1][3] = -4.0;
    CHECK(rich.azSetSymmetryMatrix(matrix, MSpace::kObject) == MS::kSuccess);
    MMatrix readMatrix;
    MSpace::Space space = MSpace::kWorld;
    CHECK(rich.getSymmetryMatrix(readMatrix, space) == MS::kSuccess);
    CHECK(space == MSpace::kObject);
    CHECK(readMatrix[0][3] == 2.0 && readMatrix[1][3] == -4.0);

    MDagPath noPath;
    CHECK(rich.getSymmetryMatrix(noPath, MSpace::kObject, readMatrix) == MS::kSuccess);
    CHECK(rich.getSymmetryMatrix(noPath, MSpace::kWorld, readMatrix) == MS::kFailure);

    CHECK(rich.azSetSymmetryPlane(0.0, 1.0, 0.0, 2.0) == MS::kSuccess);
    MPlane plane;
    CHECK(rich.getSymmetryPlane(noPath, MSpace::kObject, plane) == MS::kSuccess);
    CHECK(plane.distance(MVector(0.0, 0.0, 0.0)) == 2.0);

    MRichSelection copy(rich);
    MSelectionList copiedSymmetry;
    CHECK(copy.getSymmetry(copiedSymmetry) == MS::kSuccess && copiedSymmetry.length() == 1);
    MMatrix copiedMatrix;
    MSpace::Space copiedSpace = MSpace::kWorld;
    CHECK(copy.getSymmetryMatrix(copiedMatrix, copiedSpace) == MS::kSuccess);
    CHECK(copiedSpace == MSpace::kObject && copiedMatrix[0][3] == 2.0);

    MRichSelection assigned;
    assigned = rich;
    CHECK(assigned.selection().length() == 1);

    CHECK(rich.clear() == MS::kSuccess);
    CHECK(rich.selection().isEmpty());
    CHECK(rich.getSymmetryMatrix(readMatrix, space) == MS::kFailure);
    CHECK(rich.getSymmetryPlane(noPath, MSpace::kObject, plane) == MS::kFailure);
    return 0;
}
