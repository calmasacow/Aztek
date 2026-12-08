#include <maya/MPlug.h>
#include <maya/MDataBlock.h>
#include <maya/MDataHandle.h>
#include <maya/MDGContext.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MPxData.h>
#include <maya/MStringArray.h>
#include <cstdio>
#include <cstdlib>
#include <string>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    CHECK(std::string(MPlug::className()) == "MPlug");

    MFnNumericAttribute attr;
    MObject a = attr.create("kit", "k", MFnNumericData::kFloat);
    MPlug p;
    CHECK(p.isNull());
    CHECK(p.setAttribute(a) == MS::kSuccess);

    // What the attribute says about the plug.
    CHECK(!p.isProcedural());
    CHECK(p.isCachingFlagSet());
    CHECK(p.setCaching(false) == MS::kSuccess);
    CHECK(!p.isCachingFlagSet());
    CHECK(p.setCaching(true) == MS::kSuccess);
    CHECK(p.isCachingFlagSet());
    CHECK(!p.isChannelBoxFlagSet());
    CHECK(!p.isFromReferencedFile());
    CHECK(!p.isIgnoredWhenRendering());
    CHECK(p.isDefaultValue());
    CHECK(p.isFreeToChange() == MPlug::kFreeToChange);

    // A setAttr line per value the selector wants.
    MStringArray all;
    CHECK(p.getSetAttrCmds(all) == MS::kSuccess);
    CHECK(all.length() == 1);
    CHECK(std::string(all[0].asChar()) == "setAttr \"kit\" 0;");
    MStringArray defaults;
    CHECK(p.getSetAttrCmds(defaults, MPlug::kNonDefault) == MS::kSuccess);
    CHECK(defaults.length() == 0);
    MStringArray changed;
    CHECK(p.getSetAttrCmds(changed, MPlug::kChanged) == MS::kSuccess);
    CHECK(changed.length() == 0);
    MStringArray longNames;
    CHECK(p.getSetAttrCmds(longNames, MPlug::kAll, true) == MS::kSuccess);
    CHECK(longNames.length() == 1);
    CHECK(std::string(longNames[0].asChar()) == "setAttr \"kit\" 0;");

    // Connections and elements: none on a plug without a node.
    MPlugArray destinations;
    CHECK(!p.destinationsWithConversions(destinations));
    CHECK(p.connectionByPhysicalIndex(0) == MPlug());
    CHECK(p.numElements() == 0);

    // Handles and data are refused where they have no scene state to work on.
    MDataBlock block(nullptr);
    MDataHandle constructed = p.constructHandle(block);
    CHECK(constructed.azBlock == 0);
    MDataHandle handle;
    handle.azLoose.push_back(3.0);
    p.destructHandle(handle);
    CHECK(handle.azLoose.empty());
    CHECK(p.setMPxData(0) == MS::kInvalidParameter);
    CHECK(p.setMDataHandle(MDataHandle()) == MS::kInvalidParameter);
    CHECK(p.setNumElements(2) == MS::kInvalidParameter);

    // The object forms.
    MObject asObject = p;
    CHECK(asObject == a);
    CHECK((!p) == true);
    MObject attributeObject = a;
    CHECK(p[attributeObject].isNull());

    // Every documented overload resolves to a member of its arity.
    MStatus (MPlug::*gvBoolCtx)(bool&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvIntCtx)(int&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvShortCtx)(short&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvFloatCtx)(float&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvDoubleCtx)(double&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvInt64Ctx)(int64_t&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvCharCtx)(char&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvStringCtx)(MString&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvObjectCtx)(MObject&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvHandleCtx)(MDataHandle&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvAngleCtx)(MAngle&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvDistanceCtx)(MDistance&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvTimeCtx)(MTime&, MDGContext&) const = &MPlug::getValue;
    MStatus (MPlug::*gvInt64)(int64_t&) const = &MPlug::getValue;
    MStatus (MPlug::*gvChar)(char&) const = &MPlug::getValue;
    MStatus (MPlug::*gvHandle)(MDataHandle&) const = &MPlug::getValue;
    MObject (MPlug::*asObjectCtx)(const MDGContext&, MStatus*) const = &MPlug::asMObject;
    MDataHandle (MPlug::*asHandleCtx)(const MDGContext&, MStatus*) const = &MPlug::asMDataHandle;
    double (MPlug::*asDoubleCtx)(const MDGContext&, MStatus*) const = &MPlug::asDouble;
    float (MPlug::*asFloatCtx)(const MDGContext&, MStatus*) const = &MPlug::asFloat;
    int64_t (MPlug::*asInt64Ctx)(const MDGContext&, MStatus*) const = &MPlug::asInt64;
    int (MPlug::*asIntCtx)(const MDGContext&, MStatus*) const = &MPlug::asInt;
    short (MPlug::*asShortCtx)(const MDGContext&, MStatus*) const = &MPlug::asShort;
    bool (MPlug::*asBoolCtx)(const MDGContext&, MStatus*) const = &MPlug::asBool;
    MDistance (MPlug::*asDistanceCtx)(const MDGContext&, MStatus*) const = &MPlug::asMDistance;
    MAngle (MPlug::*asAngleCtx)(const MDGContext&, MStatus*) const = &MPlug::asMAngle;
    MTime (MPlug::*asTimeCtx)(const MDGContext&, MStatus*) const = &MPlug::asMTime;
    char (MPlug::*asCharCtx)(const MDGContext&, MStatus*) const = &MPlug::asChar;
    MString (MPlug::*asStringCtx)(const MDGContext&, MStatus*) const = &MPlug::asString;
    MStatus (MPlug::*setPxData)(const MPxData*) = &MPlug::setValue;
    MStatus (MPlug::*setHandle)(const MDataHandle&) = &MPlug::setValue;
    MStatus (MPlug::*setChar)(char) = &MPlug::setValue;
    MPlug (MPlug::*subObject)(MObject&) const = &MPlug::operator[];
    (void)gvBoolCtx;
    (void)gvIntCtx;
    (void)gvShortCtx;
    (void)gvFloatCtx;
    (void)gvDoubleCtx;
    (void)gvInt64Ctx;
    (void)gvCharCtx;
    (void)gvStringCtx;
    (void)gvObjectCtx;
    (void)gvHandleCtx;
    (void)gvAngleCtx;
    (void)gvDistanceCtx;
    (void)gvTimeCtx;
    (void)gvInt64;
    (void)gvChar;
    (void)gvHandle;
    (void)asObjectCtx;
    (void)asHandleCtx;
    (void)asDoubleCtx;
    (void)asFloatCtx;
    (void)asInt64Ctx;
    (void)asIntCtx;
    (void)asShortCtx;
    (void)asBoolCtx;
    (void)asDistanceCtx;
    (void)asAngleCtx;
    (void)asTimeCtx;
    (void)asCharCtx;
    (void)asStringCtx;
    (void)setPxData;
    (void)setHandle;
    (void)setChar;
    (void)subObject;
    return 0;
}
