// MObjectHandle: assignment and object hashing.

#include <maya/MObjectHandle.h>
#include <maya/MObject.h>

#include <cassert>

int main() {
    MObject object;
    MObjectHandle handle;
    handle = object;
    assert(handle.object() == object);
    MObjectHandle other(object);
    handle = other;
    assert(handle == other);
    assert(MObjectHandle::objectHashCode(object) == 0);
    return 0;
}
