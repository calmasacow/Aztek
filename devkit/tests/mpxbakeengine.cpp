#include <maya/MPxBakeEngine.h>
#include <maya/MDagPath.h>
#include <maya/MFloatArray.h>
#include <maya/MImage.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Baker : public MPxBakeEngine {
public:
    int calls;
    Baker() : calls(0) {}
    MStatus bake(const MDagPath&, const MDagPath&, const MPlug&, MImage& image) override {
        ++calls;
        return image.create(2, 2, 4) == MS::kSuccess ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    }
};
}

int main() {
    Baker baker;
    baker.setNeedTransparency(true);
    baker.setNeedTransparency(false);
    MFloatArray minUV, maxUV;
    baker.getUVRange(minUV, maxUV);
    MImage image;
    CHECK(baker.bake(MDagPath(), MDagPath(), MPlug(), image) == MS::kSuccess);
    CHECK(baker.calls == 1);
    CHECK(image.width() == 2);
    CHECK(image.height() == 2);
    return 0;
}
