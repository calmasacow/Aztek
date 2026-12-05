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
