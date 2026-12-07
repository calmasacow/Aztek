// MAttributePattern: the named root-attribute list and the process-wide pattern registry.

#include <maya/MAttributePattern.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAttributePattern::className()) == "MAttributePattern");
    MAttributePattern none;
    MStatus status = MS::kSuccess;
    CHECK(none.name(&status).length() == 0 && status == MS::kFailure);
    CHECK(none.rootAttrCount(&status) == 0 && status == MS::kFailure);

    MFnNumericAttribute numeric;
    MObject first = numeric.create("firstValue", "fv", MFnNumericData::kInt, 0);
    MObject second = numeric.create("secondValue", "sv", MFnNumericData::kDouble, 0);

    MAttributePattern pattern("azPattern");
    CHECK(pattern.name(&status) == MString("azPattern") && status == MS::kSuccess);
    CHECK(pattern.rootAttrCount(&status) == 0 && status == MS::kSuccess);
    CHECK(pattern.addRootAttr(first) == MS::kSuccess);
    CHECK(pattern.addRootAttr(first) == MS::kInvalidParameter);
    CHECK(pattern.addRootAttr(second) == MS::kSuccess);
    CHECK(pattern.rootAttrCount() == 2);
    CHECK(pattern.rootAttr(0, &status) == first && status == MS::kSuccess);
    CHECK(pattern.rootAttr(2, &status).isNull() && status == MS::kInvalidParameter);
    CHECK(pattern.removeRootAttr(first) == MS::kSuccess);
    CHECK(pattern.rootAttrCount() == 1);
    CHECK(pattern.removeRootAttr(MObject()) == MS::kInvalidParameter);
    CHECK(pattern.removeRootAttr(0u) == MS::kSuccess);
    CHECK(pattern.rootAttrCount() == 0);

    CHECK(pattern.addRootAttr(first) == MS::kSuccess);
    CHECK(MAttributePattern::findPattern("azPattern") == &pattern);
    CHECK(MAttributePattern::attrPatternCount() >= 1);
    bool found = false;
    for (unsigned int i = 0; i < MAttributePattern::attrPatternCount(); ++i)
        if (MAttributePattern::attrPattern(i) == &pattern) found = true;
    CHECK(found);

    MAttributePattern copy(pattern);
    CHECK(copy == pattern);
    CHECK(copy.rootAttrCount() == 1);
    MAttributePattern assigned;
    assigned = pattern;
    CHECK(assigned == pattern);
    CHECK(pattern.expression().length() == 0);
    return 0;
}
