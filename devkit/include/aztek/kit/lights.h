// Aztek plug-in kit: the light function sets.
#pragma once
#include "scene.h"

class MFnLight : public MFnDagNode {
public:
    MFnLight();
    MFnLight(const MObject& object, MStatus* ReturnStatus = 0);
    MFnLight(const MDagPath& path, MStatus* ReturnStatus = 0);
    virtual ~MFnLight();
    virtual MFn::Type type() const;
    static const char* className();
};

class MFnNonAmbientLight : public MFnLight {
public:
    MFnNonAmbientLight();
    MFnNonAmbientLight(const MObject& object, MStatus* ReturnStatus = 0);
    MFnNonAmbientLight(const MDagPath& path, MStatus* ReturnStatus = 0);
    virtual ~MFnNonAmbientLight();
    virtual MFn::Type type() const;
    static const char* className();
};

class MFnNonExtendedLight : public MFnNonAmbientLight {
public:
    MFnNonExtendedLight();
    MFnNonExtendedLight(const MObject& object, MStatus* ReturnStatus = 0);
    MFnNonExtendedLight(const MDagPath& path, MStatus* ReturnStatus = 0);
    virtual ~MFnNonExtendedLight();
    virtual MFn::Type type() const;
    static const char* className();
};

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
