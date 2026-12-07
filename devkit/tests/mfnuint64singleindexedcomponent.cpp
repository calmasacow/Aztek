// MFnUint64SingleIndexedComponent: element ids beyond 32 bits, sparse or complete.

#include <maya/MFnUint64SingleIndexedComponent.h>
#include <maya/MUint64Array.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnUint64SingleIndexedComponent::className()) == "MFnUint64SingleIndexedComponent");
    MFnUint64SingleIndexedComponent component;
    MStatus status = MS::kFailure;
    MObject object = component.create(MFn::kMeshVertComponent, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(component.type() == MFn::kUint64SingleIndexedComponent);
    CHECK(component.componentType(&status) == MFn::kMeshVertComponent && status == MS::kSuccess);

    const MUint64 high = 0x100000001ull;
    CHECK(component.addElement(3) == MS::kSuccess);
    MUint64Array more;
    more.append(high);
    more.append(0xffffffffffffffffull);
    CHECK(component.addElements(more) == MS::kSuccess);
    CHECK(component.elementCount() == 3);

    CHECK(component.element(0, &status) == 3 && status == MS::kSuccess);
    CHECK(component.element(1, &status) == high && status == MS::kSuccess);
    CHECK(component.element(2, &status) == 0xffffffffffffffffull && status == MS::kSuccess);
    CHECK(component.element(3, &status) == 0 && status == MS::kInvalidParameter);

    MUint64Array read;
    CHECK(component.getElements(read) == MS::kSuccess);
    CHECK(read.length() == 3 && read[1] == high && read[2] == 0xffffffffffffffffull);

    CHECK(component.setCompleteData(4) == MS::kSuccess);
    CHECK(component.isComplete());
    MUint64 complete = 0;
    CHECK(component.getCompleteData(complete) == MS::kSuccess);
    CHECK(complete == 4);
    CHECK(component.elementCount() == 4);
    CHECK(component.getElements(read) == MS::kSuccess);
    CHECK(read.length() == 4 && read[3] == 3);

    CHECK(component.addElement(9) == MS::kSuccess);
    CHECK(!component.isComplete());
    CHECK(component.getElements(read) == MS::kSuccess);
    CHECK(read.length() == 1 && read[0] == 9);

    MFnUint64SingleIndexedComponent fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    MUint64Array copied;
    CHECK(fromObject.getElements(copied) == MS::kSuccess);
    CHECK(copied.length() == 1 && copied[0] == 9);
    return 0;
}
