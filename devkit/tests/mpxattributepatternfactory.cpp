#include <maya/MPxAttributePatternFactory.h>
#include <maya/MAttributePattern.h>
#include <maya/MAttributePatternArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Factory : public MPxAttributePatternFactory {
public:
    MString name() const override { return MString("kitPatternFactory"); }
    MStatus createPatternsFromString(const MString& text, MAttributePatternArray& out) const override {
        return out.append(MAttributePattern(text, text));
    }
    MStatus createPatternsFromFile(const MString& file, MAttributePatternArray& out) const override {
        return out.append(MAttributePattern(file, file));
    }
};
}

int main() {
    CHECK(std::string(MPxAttributePatternFactory::className()) == "MPxAttributePatternFactory");
    CHECK(std::string(MAttributePattern::className()) == "MAttributePattern");
    CHECK(std::string(MAttributePatternArray::className()) == "MAttributePatternArray");

    Factory factory;
    CHECK(std::string(factory.name().asChar()) == "kitPatternFactory");
    MAttributePatternArray patterns;
    CHECK(patterns.length() == 0);
    CHECK(factory.createPatternsFromString("pPlane", patterns) == MS::kSuccess);
    CHECK(patterns.length() == 1);
    CHECK(std::string(patterns[0].name().asChar()) == "pPlane");
    CHECK(factory.createPatternsFromFile("patterns.txt", patterns) == MS::kSuccess);
    CHECK(patterns.length() == 2);
    CHECK(std::string(patterns[1].expression().asChar()) == "patterns.txt");
    return 0;
}
