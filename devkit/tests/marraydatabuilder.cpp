// MArrayDataBuilder: adding array elements at an index and at the end.

#include <maya/MArrayDataBuilder.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MFnNumericAttribute numeric;
    MStatus createStatus = MS::kFailure;
    MObject attribute = numeric.create(MString("values"), MString("vals"), MFnNumericData::kLong, 0.0, &createStatus);
    CHECK(createStatus == MS::kSuccess);
    MArrayDataBuilder builder(attribute, 1);
    MStatus status = MS::kFailure;
    MArrayDataHandle last = builder.addLastArray(&status);
    CHECK(status == MS::kSuccess);
    CHECK(builder.elementCount() == 1);
    MStatus indexStatus = MS::kFailure;
    MArrayDataHandle indexed = builder.addElementArray(3, &indexStatus);
    CHECK(indexStatus == MS::kSuccess);
    CHECK(builder.elementCount() == 2);
    CHECK(last.elementCount() >= 0);
    CHECK(indexed.elementCount() >= 0);
    return 0;
}
