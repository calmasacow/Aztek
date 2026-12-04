// MPxCameraSet: the camera set node and its layer attributes.

#include "internal.h"

MObject MPxCameraSet::cameraLayer;
MObject MPxCameraSet::camera;
MObject MPxCameraSet::sceneData;
MObject MPxCameraSet::active;
MObject MPxCameraSet::order;

namespace {

struct CameraSetInit {
    CameraSetInit() {
        MFnCompoundAttribute compound;
        MFnMessageAttribute message;
        MFnNumericAttribute numeric;
        MPxCameraSet::cameraLayer = compound.create(MString("cameraLayer"), MString("cl"));
        MPxCameraSet::camera = message.create(MString("camera"), MString("cam"));
        MPxCameraSet::sceneData = message.create(MString("sceneData"), MString("sd"));
        MPxCameraSet::active = numeric.create(MString("active"), MString("act"), MFnNumericData::kBoolean, 1.0);
        MPxCameraSet::order = numeric.create(MString("order"), MString("ord"), MFnNumericData::kLong, 0.0);
        compound.addChild(MPxCameraSet::camera);
        compound.addChild(MPxCameraSet::sceneData);
        compound.addChild(MPxCameraSet::active);
        compound.addChild(MPxCameraSet::order);
    }
};

CameraSetInit cameraSetInit;

} // namespace

MPxCameraSet::MPxCameraSet() : MPxNode() {}
MPxCameraSet::~MPxCameraSet() {}
MPxNode::Type MPxCameraSet::type() const { return MPxNode::kCameraSetNode; }
const char* MPxCameraSet::className() { return "MPxCameraSet"; }
MObject MPxCameraSet::thisMObject() const { return MPxNode::thisMObject(); }
