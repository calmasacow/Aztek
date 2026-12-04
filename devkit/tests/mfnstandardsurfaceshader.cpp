// MFnStandardSurfaceShader: create a standard surface and read and write every documented channel.

#include "aztek/kit/all.h"

#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <cmath>
#include <string>

static bool close(float a, float b) { return std::fabs(a - b) < 1e-4f; }
static bool colorClose(const MColor& a, const MColor& b) {
    return close(a.r, b.r) && close(a.g, b.g) && close(a.b, b.b);
}

int main() {
    MFnStandardSurfaceShader fn;
    MStatus st = MS::kFailure;
    MObject obj = fn.create(true, &st);
    assert(st == MS::kSuccess && !obj.isNull());
    assert(fn.type() == MFn::kStandardSurface);
    assert(std::string(MFnStandardSurfaceShader::className()) == "MFnStandardSurfaceShader");

    // A new shader starts from the reference defaults, and every setter reports success.
    MFnStandardSurfaceShader fresh;
    MObject freshObj = fresh.create(false);
    assert(!freshObj.isNull());
    assert(close(fresh.base(), 1.0f));
    assert(colorClose(fresh.baseColor(), MColor(0.8f, 0.8f, 0.8f)));
    assert(close(fresh.specular(), 1.0f));
    assert(close(fresh.specularRoughness(), 0.2f));
    assert(close(fresh.specularIOR(), 1.5f));
    assert(close(fresh.coatRoughness(), 0.1f));
    assert(close(fresh.sheenRoughness(), 0.3f));
    assert(colorClose(fresh.opacity(), MColor(1.0f, 1.0f, 1.0f)));
    assert(!fresh.thinWalled());

    assert(fn.setBase(0.4f) == MS::kSuccess); assert(close(fn.base(), 0.4f));
    assert(fn.setBaseColor(MColor(0.1f, 0.2f, 0.3f)) == MS::kSuccess); assert(colorClose(fn.baseColor(), MColor(0.1f, 0.2f, 0.3f)));
    assert(fn.setDiffuseRoughness(0.3f) == MS::kSuccess); assert(close(fn.diffuseRoughness(), 0.3f));
    assert(fn.setMetalness(0.2f) == MS::kSuccess); assert(close(fn.metalness(), 0.2f));
    assert(fn.setSpecular(0.8f) == MS::kSuccess); assert(close(fn.specular(), 0.8f));
    assert(fn.setSpecularColor(MColor(0.9f, 0.8f, 0.7f)) == MS::kSuccess); assert(colorClose(fn.specularColor(), MColor(0.9f, 0.8f, 0.7f)));
    assert(fn.setSpecularRoughness(0.6f) == MS::kSuccess); assert(close(fn.specularRoughness(), 0.6f));
    assert(fn.setSpecularIOR(1.5f) == MS::kSuccess); assert(close(fn.specularIOR(), 1.5f));
    assert(fn.setSpecularAnisotropy(0.1f) == MS::kSuccess); assert(close(fn.specularAnisotropy(), 0.1f));
    assert(fn.setSpecularRotation(45.0f) == MS::kSuccess); assert(close(fn.specularRotation(), 45.0f));
    assert(fn.setTransmission(0.2f) == MS::kSuccess); assert(close(fn.transmission(), 0.2f));
    assert(fn.setTransmissionColor(MColor(0.2f, 0.3f, 0.4f)) == MS::kSuccess); assert(colorClose(fn.transmissionColor(), MColor(0.2f, 0.3f, 0.4f)));
    assert(fn.setTransmissionDepth(0.5f) == MS::kSuccess); assert(close(fn.transmissionDepth(), 0.5f));
    assert(fn.setTransmissionScatter(MColor(0.5f, 0.6f, 0.7f)) == MS::kSuccess); assert(colorClose(fn.transmissionScatter(), MColor(0.5f, 0.6f, 0.7f)));
    assert(fn.setTransmissionScatterAnisotropy(0.4f) == MS::kSuccess); assert(close(fn.transmissionScatterAnisotropy(), 0.4f));
    assert(fn.setTransmissionDispersion(0.1f) == MS::kSuccess); assert(close(fn.transmissionDispersion(), 0.1f));
    assert(fn.setTransmissionExtraRoughness(0.2f) == MS::kSuccess); assert(close(fn.transmissionExtraRoughness(), 0.2f));
    assert(fn.setSubsurface(0.3f) == MS::kSuccess); assert(close(fn.subsurface(), 0.3f));
    assert(fn.setSubsurfaceColor(MColor(0.4f, 0.3f, 0.2f)) == MS::kSuccess); assert(colorClose(fn.subsurfaceColor(), MColor(0.4f, 0.3f, 0.2f)));
    assert(fn.setSubsurfaceRadius(MColor(0.2f, 0.1f, 0.05f)) == MS::kSuccess); assert(colorClose(fn.subsurfaceRadius(), MColor(0.2f, 0.1f, 0.05f)));
    assert(fn.setSubsurfaceScale(1.2f) == MS::kSuccess); assert(close(fn.subsurfaceScale(), 1.2f));
    assert(fn.setSubsurfaceAnisotropy(0.2f) == MS::kSuccess); assert(close(fn.subsurfaceAnisotropy(), 0.2f));
    assert(fn.setCoat(0.5f) == MS::kSuccess); assert(close(fn.coat(), 0.5f));
    assert(fn.setCoatColor(MColor(0.7f, 0.8f, 0.9f)) == MS::kSuccess); assert(colorClose(fn.coatColor(), MColor(0.7f, 0.8f, 0.9f)));
    assert(fn.setCoatRoughness(0.4f) == MS::kSuccess); assert(close(fn.coatRoughness(), 0.4f));
    assert(fn.setCoatIOR(1.6f) == MS::kSuccess); assert(close(fn.coatIOR(), 1.6f));
    assert(fn.setCoatAnisotropy(0.1f) == MS::kSuccess); assert(close(fn.coatAnisotropy(), 0.1f));
    assert(fn.setCoatRotation(30.0f) == MS::kSuccess); assert(close(fn.coatRotation(), 30.0f));
    assert(fn.setCoatAffectColor(0.2f) == MS::kSuccess); assert(close(fn.coatAffectColor(), 0.2f));
    assert(fn.setCoatAffectRoughness(0.3f) == MS::kSuccess); assert(close(fn.coatAffectRoughness(), 0.3f));
    assert(fn.setSheen(0.2f) == MS::kSuccess); assert(close(fn.sheen(), 0.2f));
    assert(fn.setSheenColor(MColor(0.3f, 0.4f, 0.5f)) == MS::kSuccess); assert(colorClose(fn.sheenColor(), MColor(0.3f, 0.4f, 0.5f)));
    assert(fn.setSheenRoughness(0.5f) == MS::kSuccess); assert(close(fn.sheenRoughness(), 0.5f));
    assert(fn.setEmission(2.0f) == MS::kSuccess); assert(close(fn.emission(), 2.0f));
    assert(fn.setEmissionColor(MColor(1.0f, 0.5f, 0.25f)) == MS::kSuccess); assert(colorClose(fn.emissionColor(), MColor(1.0f, 0.5f, 0.25f)));
    assert(fn.setThinFilmThickness(100.0f) == MS::kSuccess); assert(close(fn.thinFilmThickness(), 100.0f));
    assert(fn.setThinFilmIOR(1.4f) == MS::kSuccess); assert(close(fn.thinFilmIOR(), 1.4f));
    assert(fn.setThinWalled(true) == MS::kSuccess); assert(fn.thinWalled());
    assert(fn.setThinWalled(false) == MS::kSuccess); assert(!fn.thinWalled());
    assert(fn.setOpacity(MColor(0.9f, 0.8f, 0.7f)) == MS::kSuccess); assert(colorClose(fn.opacity(), MColor(0.9f, 0.8f, 0.7f)));

    MStatus gs = MS::kFailure;
    float v = fn.base(&gs);
    assert(gs == MS::kSuccess && close(v, 0.4f));
    MColor c = fn.baseColor(&gs);
    assert(gs == MS::kSuccess && colorClose(c, MColor(0.1f, 0.2f, 0.3f)));
    bool b = fn.thinWalled(&gs);
    assert(gs == MS::kSuccess && !b);

    MFnStandardSurfaceShader copied(obj, &st);
    assert(st == MS::kSuccess);
    assert(close(copied.base(), 0.4f));
    MObject byConst = static_cast<const MObject&>(obj);
    MFnStandardSurfaceShader constFn(byConst, &st);
    assert(st == MS::kSuccess && close(constFn.metalness(), 0.2f));
    return 0;
}
