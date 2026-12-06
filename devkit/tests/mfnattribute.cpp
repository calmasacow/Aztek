// MFnAttribute: the residual flag, category, command, path and type-acceptance surface.

#include <maya/MFnAttribute.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MFnTypedAttribute.h>
#include <maya/MFnData.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MFnNumericAttribute numeric;
    MObject object = numeric.create("kitValue", "kv", MFnNumericData::kDouble);
    MFnAttribute attr(object);
    MStatus status;

    CHECK(attr.indexMatters(&status) && status == MS::kSuccess);
    CHECK(!attr.isIndeterminant());
    CHECK(!attr.isRenderSource());
    CHECK(!attr.isExtension());
    CHECK(!attr.isWorldSpace());
    CHECK(!attr.isAffectsWorldSpace());
    CHECK(!attr.isUsedAsFilename());
    CHECK(!attr.affectsAppearance());
    CHECK(!attr.isProxyAttribute());
    CHECK(!attr.isEnforcingUniqueName());
    CHECK(!attr.internal());
    CHECK(attr.disconnectBehavior() == MFnAttribute::kNothing);

    CHECK(attr.setIndexMatters(false) == MS::kSuccess);
    CHECK(!attr.indexMatters());
    CHECK(attr.setIndeterminant(true) == MS::kSuccess);
    CHECK(attr.isIndeterminant());
    CHECK(attr.setRenderSource(true) == MS::kSuccess);
    CHECK(attr.isRenderSource());
    CHECK(attr.setWorldSpace(true) == MS::kSuccess);
    CHECK(attr.isWorldSpace());
    CHECK(attr.setAffectsWorldSpace(true) == MS::kSuccess);
    CHECK(attr.isAffectsWorldSpace());
    CHECK(attr.setUsedAsFilename(true) == MS::kSuccess);
    CHECK(attr.isUsedAsFilename());
    CHECK(attr.setAffectsAppearance(true) == MS::kSuccess);
    CHECK(attr.affectsAppearance());
    CHECK(attr.setProxyAttribute(true) == MS::kSuccess);
    CHECK(attr.isProxyAttribute());
    CHECK(attr.setEnforcingUniqueName(true) == MS::kSuccess);
    CHECK(attr.isEnforcingUniqueName());
    CHECK(attr.setInternal(true) == MS::kSuccess);
    CHECK(attr.internal());
    CHECK(attr.setDisconnectBehavior(MFnAttribute::kReset) == MS::kSuccess);
    CHECK(attr.disconnectBehavior() == MFnAttribute::kReset);

    CHECK(!attr.hasCategory("kitCategory"));
    CHECK(attr.addToCategory("kitCategory") == MS::kSuccess);
    CHECK(attr.hasCategory("kitCategory"));
    MStringArray categories;
    CHECK(attr.getCategories(categories) == MS::kSuccess);
    CHECK(categories.length() == 1 && categories[0] == MString("kitCategory"));
    CHECK(attr.removeFromCategory("kitCategory") == MS::kSuccess);
    CHECK(!attr.hasCategory("kitCategory"));
    CHECK(attr.removeFromCategory("kitCategory") == MS::kFailure);

    MString path = attr.pathName();
    CHECK(std::string(path.asChar()).find("kitValue") != std::string::npos);
    MString command = attr.getAddAttrCmd();
    CHECK(std::string(command.asChar()).find("addAttr") == 0);
    CHECK(std::string(command.asChar()).find("kitValue") != std::string::npos);

    MFnNumericAttribute twin;
    MObject twinObject = twin.create("kitOther", "ko", MFnNumericData::kDouble);
    MFnAttribute twinAttr(twinObject);
    CHECK(attr.acceptsAttribute(twinAttr, &status) && status == MS::kSuccess);

    MFnTypedAttribute text;
    MObject textObject = text.create("kitText", "kt", MFnData::kString);
    MFnAttribute textAttr(textObject);
    CHECK(textAttr.accepts(MFnData::kString));
    CHECK(!textAttr.accepts(MFnData::kMesh));
    CHECK(!numeric.acceptsAttribute(textAttr));
    return 0;
}
