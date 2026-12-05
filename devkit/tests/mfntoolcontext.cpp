#include <maya/MFnToolContext.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnToolContext::className()) == "MFnToolContext");
    MFnToolContext empty;
    CHECK(empty.type() == MFn::kToolContext);
    MStatus status;
    CHECK(empty.name(&status) == MString());
    CHECK(status == MS::kInvalidParameter);
    CHECK(empty.title(&status) == MString());
    CHECK(status == MS::kInvalidParameter);

    MFnNumericData data;
    MObject object = data.create(MFnNumericData::kFloat, &status);
    MFnToolContext context(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(context.name(&status) == MString());
    CHECK(status == MS::kSuccess);
    CHECK(context.title(&status) == MString());
    CHECK(status == MS::kSuccess);
    return 0;
}
