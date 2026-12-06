// MFnGenericAttribute: which data, numeric and plug-in types an attribute accepts.

#include <maya/MFnData.h>
#include <maya/MFnGenericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MTypeId.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnGenericAttribute::className()) == "MFnGenericAttribute");
    MStatus status = MS::kFailure;
    MFnGenericAttribute maker;
    MObject object = maker.create("azGeneric", "azg", &status);
    CHECK(status == MS::kSuccess && !object.isNull());

    CHECK(maker.addDataAccept(MFnData::kMesh) == MS::kSuccess);
    CHECK(maker.addDataAccept(MFnData::kMesh) == MS::kSuccess);
    CHECK(maker.removeDataAccept(MFnData::kMesh) == MS::kSuccess);
    CHECK(maker.removeDataAccept(MFnData::kMesh) == MS::kFailure);
    CHECK(maker.addAccept(MFnData::kString) == MS::kSuccess);
    CHECK(maker.removeAccept(MFnData::kString) == MS::kSuccess);
    CHECK(maker.removeAccept(MFnData::kString) == MS::kFailure);
    CHECK(maker.addDataAccept(MFnData::kMatrix) == MS::kSuccess);
    CHECK(maker.removeAccept(MFnData::kMatrix) == MS::kSuccess);

    CHECK(maker.addNumericDataAccept(MFnNumericData::kDouble) == MS::kSuccess);
    CHECK(maker.addNumericDataAccept(MFnNumericData::kDouble) == MS::kSuccess);
    CHECK(maker.removeNumericDataAccept(MFnNumericData::kDouble) == MS::kSuccess);
    CHECK(maker.removeNumericDataAccept(MFnNumericData::kDouble) == MS::kFailure);
    CHECK(maker.addAccept(MFnNumericData::kLong) == MS::kSuccess);
    CHECK(maker.removeAccept(MFnNumericData::kLong) == MS::kSuccess);
    CHECK(maker.removeAccept(MFnNumericData::kLong) == MS::kFailure);

    MTypeId pluginType(0x000A1234);
    CHECK(maker.addAccept(pluginType) == MS::kSuccess);
    CHECK(maker.addAccept(pluginType) == MS::kSuccess);
    CHECK(maker.removeAccept(pluginType) == MS::kSuccess);
    CHECK(maker.removeAccept(pluginType) == MS::kFailure);

    MFnGenericAttribute fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.type() == MFn::kGenericAttribute);
    return 0;
}
