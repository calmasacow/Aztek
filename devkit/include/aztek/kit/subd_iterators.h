// Aztek plug-in kit: iterators over a subdivision surface's vertices, edges and faces.
// The kit keeps a subdivision base mesh, so level() reports the requested level while these iterators walk the base
// components the mesh holds.
#pragma once
#include "geometry.h"

// A subdivision surface's vertices at one level.
class MItSubdVertex {
public:
    MItSubdVertex(MObject& subdObject, MStatus* ReturnStatus = 0);
    virtual ~MItSubdVertex();
    bool isDone(MStatus* ReturnStatus = 0);
    MStatus next();
    MStatus reset();
    int level(MStatus* ReturnStatus = 0) const;
    void setLevel(int level, MStatus* ReturnStatus = 0);
    bool isValid(MStatus* ReturnStatus = 0) const;
    MUint64 index(MStatus* ReturnStatus = 0);
    static const char* className() { return "MItSubdVertex"; }

private:
    void azBuild();
    MFnSubd subd_;
    std::vector<MUint64> ids_;
    size_t at_;
    int level_;
    bool valid_;
};

// A subdivision surface's faces at one level.
class MItSubdFace {
public:
    MItSubdFace(MObject& subdObject, MStatus* ReturnStatus = 0);
    virtual ~MItSubdFace();
    MStatus reset();
    MStatus next();
    bool isDone(MStatus* ReturnStatus = 0);
    bool isValid(MStatus* ReturnStatus = 0) const;
    unsigned int level(MStatus* ReturnStatus = 0) const;
    void setLevel(unsigned int level, MStatus* ReturnStatus = 0);
    MUint64 index(MStatus* ReturnStatus = 0);
    static const char* className() { return "MItSubdFace"; }

private:
    void azBuild();
    MFnSubd subd_;
    std::vector<MUint64> ids_;
    size_t at_;
    unsigned int level_;
    bool valid_;
};

// A subdivision surface's edges at one level, with their sharpness and boundary state.
class MItSubdEdge {
public:
    MItSubdEdge(MObject& subdObject, MStatus* ReturnStatus = 0);
    virtual ~MItSubdEdge();
    MStatus reset();
    MStatus next();
    bool isDone(MStatus* ReturnStatus = 0);
    bool isValid(MStatus* ReturnStatus = 0) const;
    int level(MStatus* ReturnStatus = 0) const;
    void setLevel(int level, MStatus* ReturnStatus = 0);
    MUint64 index(MStatus* ReturnStatus = 0);
    bool isSharp(MStatus* ReturnStatus = 0);
    void setSharpness(bool sharp, MStatus* ReturnStatus = 0);
    bool isBoundary(MStatus* ReturnStatus = 0);
    static const char* className() { return "MItSubdEdge"; }

private:
    void azBuild();
    MFnSubd subd_;
    std::vector<MUint64> ids_;
    size_t at_;
    int level_;
    bool valid_;
};
