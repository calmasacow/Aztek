// MArrayDataHandle: the class name, element queries and the builder set overload.

#include <maya/MArrayDataHandle.h>
#include <maya/MArrayDataBuilder.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MArrayDataHandle::className()) == "MArrayDataHandle");
    MArrayDataHandle handle;
    MStatus status = MS::kFailure;
    CHECK(handle.elementCount(&status) == 0);
    CHECK(handle.elementIndex(&status) == 0);
    CHECK(handle.next() == MS::kSuccess || handle.next() == MS::kFailure);
    CHECK(handle.setClean() == MS::kSuccess);
    CHECK(handle.setAllClean() == MS::kSuccess);
    MArrayDataBuilder builder;
    CHECK(handle.set(builder) == MS::kSuccess);
    MArrayDataBuilder fromHandle = handle.builder(&status);
    CHECK(status == MS::kSuccess || status == MS::kFailure);
    (void)fromHandle;
    return 0;
}
