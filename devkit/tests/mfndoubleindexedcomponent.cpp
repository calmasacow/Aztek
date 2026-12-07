// MFnDoubleIndexedComponent: elements as (u, v) pairs, sparse or complete.

#include <maya/MFnDoubleIndexedComponent.h>
#include <maya/MIntArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnDoubleIndexedComponent::className()) == "MFnDoubleIndexedComponent");
    MFnDoubleIndexedComponent component;
    MStatus status = MS::kFailure;
    MObject object = component.create(MFn::kMeshVtxFaceComponent, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(component.type() == MFn::kDoubleIndexedComponent);
    CHECK(component.componentType(&status) == MFn::kMeshVtxFaceComponent && status == MS::kSuccess);

    CHECK(component.addElement(2, 5) == MS::kSuccess);
    MIntArray u, v;
    u.append(7); u.append(9);
    v.append(1); v.append(3);
    CHECK(component.addElements(u, v) == MS::kSuccess);
    CHECK(component.elementCount() == 3);

    int firstU = -1, firstV = -1;
    CHECK(component.getElement(0, firstU, firstV) == MS::kSuccess);
    CHECK(firstU == 2 && firstV == 5);
    CHECK(component.getElement(2, firstU, firstV) == MS::kSuccess);
    CHECK(firstU == 9 && firstV == 3);
    CHECK(component.getElement(3, firstU, firstV) == MS::kInvalidParameter);

    MIntArray readU, readV;
    CHECK(component.getElements(readU, readV) == MS::kSuccess);
    CHECK(readU.length() == 3 && readV.length() == 3);
    CHECK(readU[0] == 2 && readV[0] == 5 && readU[2] == 9 && readV[2] == 3);

    MIntArray mismatched;
    mismatched.append(1);
    CHECK(component.addElements(u, mismatched) == MS::kInvalidParameter);

    CHECK(component.setCompleteData(3, 2) == MS::kSuccess);
    CHECK(component.isComplete());
    int maxU = 0, maxV = 0;
    CHECK(component.getCompleteData(maxU, maxV) == MS::kSuccess);
    CHECK(maxU == 3 && maxV == 2);
    CHECK(component.elementCount() == 6);
    CHECK(component.getElements(readU, readV) == MS::kSuccess);
    CHECK(readU.length() == 6 && readV.length() == 6);
    CHECK(readU[0] == 0 && readV[0] == 0 && readU[3] == 1 && readV[3] == 1);

    CHECK(component.addElement(1, 1) == MS::kSuccess);
    CHECK(!component.isComplete());
    CHECK(component.getElements(readU, readV) == MS::kSuccess);
    CHECK(readU.length() == 1 && readU[0] == 1 && readV[0] == 1);

    MFnDoubleIndexedComponent fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    MIntArray copiedU, copiedV;
    CHECK(fromObject.getElements(copiedU, copiedV) == MS::kSuccess);
    CHECK(copiedU.length() == 1);
    return 0;
}
