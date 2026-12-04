// MFnPhongShader: creation, Phong channels and the inherited reflective and Lambert channels.

#include <maya/MFnLambertShader.h>
#include <maya/MFnPhongShader.h>
#include <maya/MFnReflectShader.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnPhongShader::className()) == "MFnPhongShader");
    CHECK(std::string(MFnReflectShader::className()) == "MFnReflectShader");
    CHECK(std::string(MFnLambertShader::className()) == "MFnLambertShader");

    MFnPhongShader maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(true, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!object.isNull());
    CHECK(object.apiType() == MFn::kPhong);
    CHECK(maker.type() == MFn::kPhong);

    MStatus fromStatus = MS::kFailure;
    MFnPhongShader phong(object, &fromStatus);
    CHECK(fromStatus == MS::kSuccess);
    CHECK(phong.type() == MFn::kPhong);

    float power = phong.cosPower(&status);
    CHECK(status == MS::kSuccess && power == 20.0f);
    CHECK(phong.setCosPower(35.0f) == MS::kSuccess);
    CHECK(phong.cosPower() == 35.0f);

    CHECK(phong.setReflectivity(0.25f) == MS::kSuccess);
    CHECK(phong.reflectivity() == 0.25f);
    CHECK(phong.setSpecularColor(MColor(0.1f, 0.2f, 0.3f)) == MS::kSuccess);
    CHECK(phong.specularColor() == MColor(0.1f, 0.2f, 0.3f));
    CHECK(phong.setReflectedColor(MColor(0.4f, 0.5f, 0.6f)) == MS::kSuccess);
    CHECK(phong.reflectedColor() == MColor(0.4f, 0.5f, 0.6f));
    CHECK(phong.setReflectedRayDepthLimit(3) == MS::kSuccess);
    CHECK(phong.reflectedRayDepthLimit() == 3);

    CHECK(phong.setDiffuseCoeff(0.7f) == MS::kSuccess);
    CHECK(phong.diffuseCoeff() == 0.7f);
    CHECK(phong.setColor(MColor(0.2f, 0.3f, 0.4f)) == MS::kSuccess);
    CHECK(phong.color() == MColor(0.2f, 0.3f, 0.4f));
    CHECK(phong.setTransparency(MColor(0.1f, 0.0f, 0.0f)) == MS::kSuccess);
    CHECK(phong.transparency() == MColor(0.1f, 0.0f, 0.0f));
    CHECK(phong.setAmbientColor(MColor(0.05f, 0.05f, 0.05f)) == MS::kSuccess);
    CHECK(phong.ambientColor() == MColor(0.05f, 0.05f, 0.05f));
    CHECK(phong.setIncandescence(MColor(0.3f, 0.2f, 0.1f)) == MS::kSuccess);
    CHECK(phong.incandescence() == MColor(0.3f, 0.2f, 0.1f));
    CHECK(phong.setRefractiveIndex(1.4f) == MS::kSuccess);
    CHECK(phong.refractiveIndex() == 1.4f);
    CHECK(phong.setRefractedRayDepthLimit(2) == MS::kSuccess);
    CHECK(phong.refractedRayDepthLimit() == 2);
    CHECK(phong.setRtRefractedColor(true) == MS::kSuccess);
    CHECK(phong.rtRefractedColor());
    CHECK(phong.setTranslucenceCoeff(0.2f) == MS::kSuccess);
    CHECK(phong.translucenceCoeff() == 0.2f);
    CHECK(phong.setGlowIntensity(0.9f) == MS::kSuccess);
    CHECK(phong.glowIntensity() == 0.9f);
    CHECK(phong.setHideSource(true) == MS::kSuccess);
    CHECK(phong.hideSource());

    MStatus reflectStatus = MS::kFailure;
    MFnReflectShader reflect(object, &reflectStatus);
    CHECK(reflectStatus == MS::kSuccess);
    CHECK(reflect.reflectivity() == 0.25f);

    MStatus badStatus = MS::kSuccess;
    MFnPhongShader bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    MFnLambertShader lambertMaker;
    MStatus lambertStatus = MS::kFailure;
    MObject lambert = lambertMaker.create(true, &lambertStatus);
    CHECK(lambertStatus == MS::kSuccess);
    CHECK(lambert.apiType() == MFn::kLambert);
    CHECK(lambertMaker.type() == MFn::kLambert);
    return 0;
}
