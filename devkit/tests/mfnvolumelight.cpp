// MFnVolumeLight: creation, shape and direction values, ambient emission, ramps and shadow angle.

#include <maya/MFnVolumeLight.h>
#include <maya/MRampAttribute.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnVolumeLight::className()) == "MFnVolumeLight");

    MFnVolumeLight light;
    MObject shape = light.create();
    CHECK(!shape.isNull());
    CHECK(light.type() == MFn::kVolumeLight);

    CHECK(light.lightShape() == MFnVolumeLight::kSphereVolume);
    CHECK(light.setLightShape(MFnVolumeLight::kConeVolume) == MS::kSuccess);
    CHECK(light.lightShape() == MFnVolumeLight::kConeVolume);
    CHECK(light.setLightShape(static_cast<MFnVolumeLight::MLightShape>(9)) == MS::kInvalidParameter);

    CHECK(light.volumeLightDirection() == MFnVolumeLight::kOutward);
    CHECK(light.setVolumeLightDirection(MFnVolumeLight::kInward) == MS::kSuccess);
    CHECK(light.volumeLightDirection() == MFnVolumeLight::kInward);
    CHECK(light.setFaceAxis(MFnVolumeLight::kYaxis) == MS::kSuccess);
    CHECK(light.setFaceAxis(static_cast<MFnVolumeLight::Axis>(9)) == MS::kInvalidParameter);

    CHECK(light.arc() == 360.0f);
    CHECK(light.setArc(180.0f) == MS::kSuccess);
    CHECK(light.arc() == 180.0f);
    CHECK(light.coneEndRadius() == 0.0f);
    CHECK(light.setConeEndRadius(0.5f) == MS::kSuccess);
    CHECK(light.coneEndRadius() == 0.5f);

    CHECK(!light.emitAmbient());
    CHECK(light.setEmitAmbient(true) == MS::kSuccess);
    CHECK(light.emitAmbient());

    CHECK(light.shadowAngle() == 0.0f);
    CHECK(light.setShadowAngle(30.0f) == MS::kSuccess);
    CHECK(light.shadowAngle() == 30.0f);

    MStatus status = MS::kFailure;
    MRampAttribute colors = light.colorRamp(0);
    CHECK(colors.isColorRamp(&status) && status == MS::kSuccess);
    MRampAttribute penumbra = light.penumbraRamp(0);
    CHECK(penumbra.isCurveRamp(&status) && status == MS::kSuccess);

    MObject parented = light.create(shape, true, &status);
    CHECK(!parented.isNull());
    MObject transformed = light.create(shape, true, true);
    CHECK(!transformed.isNull());

    MFnVolumeLight another;
    CHECK(!another.create(false).isNull());
    CHECK(another.type() == MFn::kVolumeLight);
    CHECK(another.lightShape() == MFnVolumeLight::kSphereVolume);
    return 0;
}
