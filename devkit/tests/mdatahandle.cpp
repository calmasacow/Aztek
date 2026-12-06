// MDataHandle: the residual identity, address, four-double, geometry, generic and block entry points.

#include <maya/MDataHandle.h>
#include <maya/MDataBlock.h>
#include <maya/MTypeId.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MDataHandle::className()) == "MDataHandle");

    MDataHandle handle;
    CHECK(handle.typeId() == MTypeId());
    CHECK(handle.attribute().isNull());
    CHECK(handle.asNurbsSurface().isNull());
    CHECK(handle.asNurbsSurfaceTransformed().isNull());
    CHECK(handle.asSubdSurface().isNull());
    CHECK(handle.asSubdSurfaceTransformed().isNull());
    CHECK(handle.asFalloffFunction().isNull());

    void*& address = handle.asAddr();
    address = &handle;
    CHECK(address == &handle);

    double4& four = handle.asDouble4();
    CHECK(four[0] == 0 && four[1] == 0 && four[2] == 0 && four[3] == 0);

    handle.setMObject(MObject());
    handle.setMPxData(0);
    handle.setGenericBool(true, true);
    handle.setGenericChar(2, true);
    handle.setGenericDouble(3.5, true);
    handle.setGenericFloat(4.5f, true);
    handle.setGenericShort(5, true);
    handle.setGenericInt(6, true);
    handle.setGenericInt64(7, true);

    CHECK(!handle.asGenericBool());
    CHECK(handle.asGenericChar() == 0);
    CHECK(handle.asGenericDouble() == 0.0);
    CHECK(handle.asGenericFloat() == 0.0f);
    CHECK(handle.asGenericShort() == 0);
    CHECK(handle.asGenericInt() == 0);
    CHECK(handle.asGenericInt64() == 0);

    handle.set4Double(1, 2, 3, 4);
    double4& setFour = handle.asDouble4();
    CHECK(setFour[0] == 1 && setFour[1] == 2 && setFour[2] == 3 && setFour[3] == 4);

    MStatus status = MS::kSuccess;
    MDataBlock block = handle.datablock(&status);
    CHECK(status == MS::kInvalidParameter);
    (void)block;
    return 0;
}
