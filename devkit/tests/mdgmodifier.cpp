// MDGModifier: the queued edits for attributes, extension attributes, metadata and multi-instances.

#include <maya/MDGModifier.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MNodeClass.h>
#include <maya/MPlug.h>
#include <maya/adskDataAssociations.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MDGModifier::className()) == "MDGModifier");
    MDGModifier modifier;

    MFnNumericAttribute attrMaker;
    MObject attribute = attrMaker.create("azAttr", "aza", MFnNumericData::kDouble, 1.0);
    CHECK(!attribute.isNull());

    MNodeClass nodeClass("transform");
    MStatus status = MS::kFailure;
    CHECK(nodeClass.typeName(&status) == MString("transform") && status == MS::kSuccess);
    CHECK(nodeClass.isValid(&status) && status == MS::kSuccess);
    MNodeClass empty;
    CHECK(!empty.isValid());
    CHECK(empty.typeName(&status).length() == 0 && status == MStatus::kInvalidParameter);

    CHECK(modifier.addAttribute(attribute, attribute, MFnDependencyNode::kNormalAttr) == MS::kSuccess);
    CHECK(modifier.removeAttribute(attribute, attribute, MFnDependencyNode::kNormalAttr) == MS::kSuccess);
    CHECK(modifier.renameAttribute(attribute, attribute, "short", "long") == MS::kSuccess);
    CHECK(modifier.renameAttribute(MObject(), attribute, "short", "long") == MStatus::kInvalidParameter);
    CHECK(modifier.renameAttribute(attribute, attribute, "short", "") == MStatus::kInvalidParameter);

    CHECK(modifier.addExtensionAttribute(nodeClass, attribute) == MS::kSuccess);
    CHECK(modifier.removeExtensionAttribute(nodeClass, attribute) == MS::kSuccess);
    CHECK(modifier.removeExtensionAttributeIfUnset(nodeClass, attribute) == MS::kSuccess);
    CHECK(modifier.addExtensionAttribute(empty, attribute) == MStatus::kInvalidParameter);
    CHECK(modifier.addExtensionAttribute(nodeClass, MObject()) == MStatus::kInvalidParameter);
    CHECK(modifier.linkExtensionAttributeToPlugin(attribute, attribute) == MS::kSuccess);
    CHECK(modifier.unlinkExtensionAttributeFromPlugin(attribute, attribute) == MS::kSuccess);
    CHECK(modifier.unlinkExtensionAttributeFromPlugin(MObject(), attribute) == MStatus::kInvalidParameter);

    MPlug plug = MPlug::azMake(42, "azAttr", std::shared_ptr<az::AttrSpec>(), -1);
    CHECK(!plug.isNull());
    CHECK(modifier.removeMultiInstance(plug, true) == MS::kSuccess);
    CHECK(modifier.removeMultiInstance(plug, false) == MS::kSuccess);
    CHECK(modifier.removeMultiInstance(MPlug(), true) == MStatus::kInvalidParameter);

    adsk::Data::Associations associations;
    CHECK(modifier.setMetadata(attribute, associations) == MS::kSuccess);
    CHECK(modifier.deleteMetadata(attribute) == MS::kSuccess);
    CHECK(modifier.setMetadata(MObject(), associations) == MStatus::kInvalidParameter);
    CHECK(modifier.deleteMetadata(MObject()) == MStatus::kInvalidParameter);
    return 0;
}
