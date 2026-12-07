// Aztek plug-in kit: the area-light function set.
#pragma once
#include "scene.h"

class MFnAreaLight : public MFnNonExtendedLight {
public:
    MFnAreaLight();
    MFnAreaLight(MObject& object, MStatus* ReturnStatus = 0);
    MFnAreaLight(const MDagPath& object, MStatus* ret = 0);
    virtual ~MFnAreaLight();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false,
                   MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* ReturnStatus = 0);
    MFnAreaLight(const MObject& object, MStatus* ret = 0);
};

// The ambient-light function set: its shade and soft-shadow radius.
class MFnAmbientLight : public MFnLight {
public:
    MFnAmbientLight();
    MFnAmbientLight(MObject& object, MStatus* ReturnStatus = 0);
    MFnAmbientLight(const MDagPath& object, MStatus* ret = 0);
    MFnAmbientLight(const MObject& object, MStatus* ret = 0);
    virtual ~MFnAmbientLight();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false,
                   MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* ReturnStatus = 0);
    float ambientShade(MStatus* ReturnStatus = 0) const;
    MStatus setAmbientShade(const float& ambient_shade);
    bool castSoftShadows(MStatus* ReturnStatus = 0) const;
    MStatus setCastSoftShadows(const bool& cast_soft_shadows);
    float shadowRadius(MStatus* ReturnStatus = 0) const;
    MStatus setShadowRadius(const float& shadow_radius);
};

// The directional-light function set: its shadow angle and whether the light's position is used.
class MFnDirectionalLight : public MFnNonExtendedLight {
public:
    MFnDirectionalLight();
    MFnDirectionalLight(MObject& object, MStatus* ReturnStatus = 0);
    MFnDirectionalLight(const MDagPath& object, MStatus* ret = 0);
    MFnDirectionalLight(const MObject& object, MStatus* ret = 0);
    virtual ~MFnDirectionalLight();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false,
                   MStatus* ReturnStatus = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* ReturnStatus = 0);
    float shadowAngle(MStatus* ReturnStatus = 0) const;
    MStatus setShadowAngle(const float& shadow_angle);
    bool useLightPosition(MStatus* ReturnStatus = 0) const;
    MStatus setUseLightPosition(const bool use_light_position);
};
