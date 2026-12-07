// MNodeClass: identity, classification, extension attributes and attribute queries.

#include <maya/MNodeClass.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MNodeClass::className()) == "MNodeClass");
    MNodeClass transform("transform");
    MStatus status = MS::kFailure;
    CHECK(transform.typeName() == MString("transform"));
    CHECK(transform.typeName(&status) == MString("transform") && status == MS::kSuccess);
    CHECK(transform.isValid(&status) && status == MS::kSuccess);
    CHECK(transform.typeId().id() == 0);
    CHECK(transform.classification().length() == 0);
    CHECK(transform.pluginName(&status).length() == 0 && status == MS::kFailure);
    CHECK(transform.addToClassification("drawdb/shader") == MS::kSuccess);
    CHECK(transform.classification() == MString("drawdb/shader"));
    CHECK(transform.addToClassification("bad:value") == MS::kInvalidParameter);
    CHECK(transform.removeFromClassification("drawdb/shader") == MS::kSuccess);
    CHECK(transform.classification().length() == 0);

    CHECK(transform.attributeCount(&status) == 0 && status == MS::kSuccess);
    MObjectArray empty;
    CHECK(transform.getAttributes(empty) == MS::kSuccess && empty.length() == 0);
    MObject none = transform.attribute("missing", &status);
    CHECK(none.isNull() && status == MS::kFailure);
    CHECK(!transform.hasAttribute("missing"));

    MFnNumericAttribute maker;
    MObject attribute = maker.create("azExtension", "aze", MFnNumericData::kInt, 3);
    CHECK(transform.addExtensionAttribute(attribute) == MS::kSuccess);
    CHECK(transform.attributeCount() == 1);
    CHECK(transform.hasAttribute("azExtension"));
    CHECK(transform.attribute("azExtension", &status) == attribute && status == MS::kSuccess);
    CHECK(transform.attribute(0u, &status) == attribute && status == MS::kSuccess);
    MObjectArray all;
    CHECK(transform.getAttributes(all) == MS::kSuccess && all.length() == 1);
    CHECK(transform.removeExtensionAttributeIfUnset(attribute) == MS::kSuccess);
    CHECK(transform.attributeCount() == 0);
    CHECK(transform.removeExtensionAttribute(attribute) == MS::kInvalidParameter);
    CHECK(transform.addExtensionAttribute(MObject()) == MS::kInvalidParameter);

    MNodeClass noneClass;
    CHECK(!noneClass.isValid());
    CHECK(noneClass.attributeCount(&status) == 0 && status == MS::kFailure);
    CHECK(noneClass.typeName(&status).length() == 0 && status == MS::kInvalidParameter);
    return 0;
}
