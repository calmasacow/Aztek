#include <maya/MPxMaterialInformation.h>
#include <maya/MObject.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Material : public MPxMaterialInformation {
public:
    Material(MObject& node) : MPxMaterialInformation(node) {}
    MObject node() const { return fMaterialNode; }
    void setType(MaterialType type) { fMaterialType = type; }
    bool materialInfoIsDirty(const MPlug&) override { return true; }
    bool connectAsTexture(const MPlug&) override { return true; }
    bool textureDisconnected(const MPlug&) override { return true; }
    bool computeMaterial(MaterialInputData& data) override {
        data.shininess = 12.5f;
        data.ambient = MColor(0.1f, 0.2f, 0.3f);
        data.diffuse = MColor(0.4f, 0.5f, 0.6f);
        data.emission = MColor(0.7f, 0.8f, 0.9f);
        data.specular = MColor(1.0f, 0.5f, 0.25f);
        data.hasTransparency = true;
        return true;
    }
};
}

int main() {
    MObject node;
    Material material(node);
    CHECK(material.node() == node);
    CHECK(!material.useMaterialAsTexture());
    material.setType(MPxMaterialInformation::kTexture);
    CHECK(material.useMaterialAsTexture());
    material.setType(MPxMaterialInformation::kOverrideDraw);
    CHECK(!material.useMaterialAsTexture());
    CHECK(MPxMaterialInformation::kSimpleMaterial == 0);
    CHECK(MPxMaterialInformation::kTexture == 1);
    CHECK(MPxMaterialInformation::kOverrideDraw == 2);

    MPlug plug;
    CHECK(material.materialInfoIsDirty(plug));
    CHECK(material.connectAsTexture(plug));
    CHECK(material.textureDisconnected(plug));

    MaterialInputData data;
    CHECK(material.computeMaterial(data));
    CHECK(data.shininess == 12.5f);
    CHECK(data.ambient.g == 0.2f);
    CHECK(data.diffuse.b == 0.6f);
    CHECK(data.emission.r == 0.7f);
    CHECK(data.specular.g == 0.5f);
    CHECK(data.hasTransparency);
    return 0;
}
