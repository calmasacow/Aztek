#include <maya/MPlug.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>
#include <maya/MStringArray.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MFnNumericAttribute attr;
    MObject a = attr.create("kit", "k", MFnNumericData::kFloat);
    MPlug p;
    CHECK(p.setAttribute(a) == MS::kSuccess);
    CHECK(!p.isProcedural());
    CHECK(!p.isCachingFlagSet());
    CHECK(p.setCaching(true) == MS::kSuccess);
    CHECK(!p.isFromReferencedFile());
    CHECK(!p.isIgnoredWhenRendering());
    CHECK(!p.isDefaultValue());
    MStringArray cmds;
    CHECK(p.getSetAttrCmds(cmds) == MS::kSuccess);
    MPlugArray dest;
    CHECK(!p.destinationsWithConversions(dest));
    CHECK(p.connectionByPhysicalIndex(0).isNull());
    MObject asObject = p;
    CHECK(asObject == a);
    CHECK((!p) == p.isNull());
    return 0;
}
