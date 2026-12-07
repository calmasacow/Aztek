// MFnTripleIndexedComponent: elements as (s, t, u) triples, sparse or complete.

#include <maya/MFnTripleIndexedComponent.h>
#include <maya/MIntArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnTripleIndexedComponent::className()) == "MFnTripleIndexedComponent");
    MFnTripleIndexedComponent component;
    MStatus status = MS::kFailure;
    MObject object = component.create(MFn::kSubdivCVComponent, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(component.type() == MFn::kTripleIndexedComponent);
    CHECK(component.componentType(&status) == MFn::kSubdivCVComponent && status == MS::kSuccess);

    CHECK(component.addElement(1, 2, 3) == MS::kSuccess);
    MIntArray s, t, u;
    s.append(4); s.append(5);
    t.append(6); t.append(7);
    u.append(8); u.append(9);
    CHECK(component.addElements(s, t, u) == MS::kSuccess);
    CHECK(component.elementCount() == 3);

    int rs = -1, rt = -1, ru = -1;
    CHECK(component.getElement(0, rs, rt, ru) == MS::kSuccess);
    CHECK(rs == 1 && rt == 2 && ru == 3);
    CHECK(component.getElement(2, rs, rt, ru) == MS::kSuccess);
    CHECK(rs == 5 && rt == 7 && ru == 9);
    CHECK(component.getElement(4, rs, rt, ru) == MS::kInvalidParameter);

    MIntArray readS, readT, readU;
    CHECK(component.getElements(readS, readT, readU) == MS::kSuccess);
    CHECK(readS.length() == 3 && readT.length() == 3 && readU.length() == 3);
    CHECK(readS[1] == 4 && readT[1] == 6 && readU[1] == 8);

    MIntArray shortArray;
    shortArray.append(1);
    CHECK(component.addElements(s, t, shortArray) == MS::kInvalidParameter);

    CHECK(component.setCompleteData(2, 2, 2) == MS::kSuccess);
    CHECK(component.isComplete());
    int maxS = 0, maxT = 0, maxU = 0;
    CHECK(component.getCompleteData(maxS, maxT, maxU) == MS::kSuccess);
    CHECK(maxS == 2 && maxT == 2 && maxU == 2);
    CHECK(component.elementCount() == 8);
    CHECK(component.getElements(readS, readT, readU) == MS::kSuccess);
    CHECK(readS.length() == 8);
    CHECK(readS[0] == 0 && readT[0] == 0 && readU[0] == 0);
    CHECK(readS[7] == 1 && readT[7] == 1 && readU[7] == 1);

    CHECK(component.addElement(0, 0, 0) == MS::kSuccess);
    CHECK(!component.isComplete());
    CHECK(component.getElements(readS, readT, readU) == MS::kSuccess);
    CHECK(readS.length() == 1 && readS[0] == 0 && readU[0] == 0);

    MFnTripleIndexedComponent fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    MIntArray copiedS, copiedT, copiedU;
    CHECK(fromObject.getElements(copiedS, copiedT, copiedU) == MS::kSuccess);
    CHECK(copiedS.length() == 1);
    return 0;
}
