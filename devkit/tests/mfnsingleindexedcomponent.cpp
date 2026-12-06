// MFnSingleIndexedComponent: element maximum and class identity.

#include <maya/MFnSingleIndexedComponent.h>
#include <maya/MIntArray.h>

#include <cassert>
#include <string>

int main() {
    MFnSingleIndexedComponent fn;
    MStatus status = MS::kFailure;
    MObject component = fn.create(MFn::kMeshVertComponent, &status);
    assert(status == MS::kSuccess && !component.isNull());
    fn.addElement(3);
    fn.addElement(7);
    assert(fn.elementMax() == 8);
    assert(std::string(MFnSingleIndexedComponent::className()) == "MFnSingleIndexedComponent");
    return 0;
}
