// MFnNurbsSurface: creation, CVs, knots, evaluation, tessellation, intersection, trims and UV assignments.

#include <maya/MDoubleArray.h>
#include <maya/MFloatArray.h>
#include <maya/MFnComponent.h>
#include <maya/MFnMesh.h>
#include <maya/MFnNurbsSurface.h>
#include <maya/MIntArray.h>
#include <maya/MMatrix.h>
#include <maya/MPointArray.h>
#include <maya/MTesselationParams.h>
#include <maya/MTrimBoundaryArray.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

MObject makeSurface(MStatus* status) {
    MPointArray cvs;
    for (int u = 0; u < 4; ++u)
        for (int v = 0; v < 4; ++v) cvs.append(MPoint(u / 3.0, v / 3.0, 0.1 * u * v));
    MDoubleArray knots;
    knots.append(0.0);
    knots.append(0.0);
    knots.append(0.0);
    knots.append(0.5);
    knots.append(1.0);
    knots.append(1.0);
    knots.append(1.0);
    MFnNurbsSurface maker;
    return maker.create(cvs, knots, knots, 2, 2, MFnNurbsSurface::kOpen, MFnNurbsSurface::kOpen, false,
                        MObject::kNullObj, status);
}

}  // namespace

int main() {
    CHECK(std::string(MFnNurbsSurface::className()) == "MFnNurbsSurface");
    MStatus status = MS::kFailure;
    MObject object = makeSurface(&status);
    CHECK(status == MS::kSuccess && !object.isNull());

    MFnNurbsSurface surface(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(surface.type() == MFn::kNurbsSurface);
    CHECK(surface.numCVsInU() == 4 && surface.numCVsInV() == 4);
    CHECK(surface.degreeU() == 2 && surface.degreeV() == 2);
    CHECK(surface.numSpansInU() == 2 && surface.numSpansInV() == 2);
    CHECK(surface.numNonZeroSpansInU() == 2 && surface.numNonZeroSpansInV() == 2);
    CHECK(surface.numKnotsInU() == 7 && surface.numKnotsInV() == 7);
    CHECK(surface.formInU() == MFnNurbsSurface::kOpen && surface.formInV() == MFnNurbsSurface::kOpen);
    CHECK(!surface.isBezier());
    CHECK(surface.isUniform());
    double u0 = 0.0, u1 = 0.0, v0 = 0.0, v1 = 0.0;
    CHECK(surface.getKnotDomain(u0, u1, v0, v1) == MS::kSuccess);
    CHECK(u0 == 0.0 && u1 == 1.0 && v0 == 0.0 && v1 == 1.0);
    CHECK(surface.isKnotU(0.5) && !surface.isKnotU(0.25));
    CHECK(surface.isKnotV(0.5) && !surface.isKnotV(0.75));
    CHECK(surface.isParamOnSurface(0.25, 0.75));
    CHECK(!surface.isParamOnSurface(1.5, 0.5, &status) && status == MS::kInvalidParameter);

    MDoubleArray knotsU, knotsV;
    CHECK(surface.getKnotsInU(knotsU) == MS::kSuccess && knotsU.length() == 7);
    CHECK(surface.getKnotsInV(knotsV) == MS::kSuccess && knotsV.length() == 7);
    CHECK(surface.knotInU(3) == 0.5 && surface.knotInV(3) == 0.5);
    CHECK(surface.knotInU(7, &status) == 0.0 && status == MS::kInvalidParameter);

    MPointArray cvs;
    CHECK(surface.getCVs(cvs) == MS::kSuccess && cvs.length() == 16);
    MPoint cv;
    CHECK(surface.getCV(2, 1, cv) == MS::kSuccess);
    CHECK(std::fabs(cv.x - 2.0 / 3.0) < 1.0e-12);
    MPoint changed(0.75, 0.75, 1.5);
    CHECK(surface.setCV(2, 1, changed) == MS::kSuccess);
    CHECK(surface.getCV(2, 1, cv) == MS::kSuccess && std::fabs(cv.z - 1.5) < 1.0e-12);

    MObject one = surface.cv(2, 1, &status);
    CHECK(status == MS::kSuccess && !one.isNull());
    MFnComponent cvComponent(one, &status);
    CHECK(status == MS::kSuccess && cvComponent.elementCount() == 1);
    MObject rowU = surface.cvsInU(1, 2, 0, &status);
    MFnComponent rowUComponent(rowU, &status);
    CHECK(status == MS::kSuccess && rowUComponent.elementCount() == 2);
    MObject rowV = surface.cvsInV(0, 3, 2, &status);
    MFnComponent rowVComponent(rowV, &status);
    CHECK(status == MS::kSuccess && rowVComponent.elementCount() == 4);

    MPoint point;
    CHECK(surface.getPointAtParam(0.5, 0.5, point) == MS::kSuccess);
    MVector normal = surface.normal(0.5, 0.5, MSpace::kObject, &status);
    CHECK(status == MS::kSuccess && std::fabs(normal.length() - 1.0) < 1.0e-9 && normal.z > 0.7);
    MVector du, dv;
    CHECK(surface.getTangents(0.5, 0.5, du, dv) == MS::kSuccess);
    CHECK(std::fabs(du.length() - 1.0) < 1.0e-9 && std::fabs(dv.length() - 1.0) < 1.0e-9);
    MVector duu, dvv, duv;
    CHECK(surface.getDerivativesAtParm(0.5, 0.5, point, du, dv, MSpace::kObject, &duu, &dvv, &duv) == MS::kSuccess);
    CHECK(!surface.isFoldedOnBispan());
    CHECK(surface.area() > 0.0);
    CHECK(surface.area(MSpace::kWorld) > 0.0);

    MPoint above = point + MVector(0.0, 0.0, 2.0);
    MPoint closest = surface.closestPoint(point, &u0, &v0, false, 1.0e-3, MSpace::kObject, &status);
    CHECK(status == MS::kSuccess && closest.distanceTo(point) < 1.0e-3);
    CHECK(surface.isPointOnSurface(point));
    CHECK(!surface.isPointOnSurface(above));
    double paramU = 0.0, paramV = 0.0;
    CHECK(surface.getParamAtPoint(point, paramU, paramV) == MS::kSuccess);
    CHECK(std::fabs(paramU - 0.5) < 0.05 && std::fabs(paramV - 0.5) < 0.05);
    CHECK(surface.getParamAtPoint(point, paramU, paramV, false) == MS::kSuccess);
    CHECK(surface.distanceToPoint(point) < 1.0e-6);

    MTesselationParams triangles;
    MObject tessellated = surface.tesselate(triangles, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !tessellated.isNull());
    MFnMesh triangleMesh(tessellated, &status);
    CHECK(status == MS::kSuccess && triangleMesh.numVertices() > 0 && triangleMesh.numPolygons() > 0);
    MTesselationParams quads(MTesselationParams::kStandardFitFormat, MTesselationParams::kQuads);
    CHECK(!surface.tesselate(quads, &status).isNull() && status == MS::kSuccess);
    MObject defaultTessellation = surface.tesselate();
    CHECK(!defaultTessellation.isNull());

    MPoint rayOrigin = point + MVector(0.0, 0.0, 2.0);
    double hitU = 0.0, hitV = 0.0, hitDistance = 0.0;
    MPoint hitPoint;
    bool exact = false;
    CHECK(surface.intersect(rayOrigin, MVector(0.0, 0.0, -1.0), hitU, hitV, hitPoint, 1.0e-3,
                            MSpace::kObject, true, &hitDistance, true, &exact, &status));
    CHECK(status == MS::kSuccess && exact);
    CHECK(hitPoint.distanceTo(point) < 1.0e-6);
    CHECK(std::fabs(hitU - 0.5) < 0.05 && std::fabs(hitV - 0.5) < 0.05);
    CHECK(std::fabs(hitDistance - 2.0) < 1.0e-3);
    MDoubleArray hitUs, hitVs, hitDistances;
    MPointArray hitPoints;
    CHECK(surface.intersect(rayOrigin, MVector(0.0, 0.0, -1.0), hitUs, hitVs, hitPoints, 1.0e-3,
                            MSpace::kObject, true, &hitDistances, false, 0, &status));
    CHECK(status == MS::kSuccess && hitUs.length() >= 1 && hitPoints.length() == hitUs.length());
    MPoint missOrigin = point + MVector(3.0, 3.0, 2.0);
    CHECK(!surface.intersect(missOrigin, MVector(0.0, 0.0, -1.0), hitU, hitV, hitPoint, 1.0e-3,
                             MSpace::kObject, false, 0, false, 0, &status));

    CHECK(!surface.hasHistoryOnCreate());
    CHECK(surface.updateSurface() == MS::kSuccess);
    CHECK(!surface.isTrimmedSurface());
    CHECK(surface.numRegions() == 0);
    CHECK(surface.numPatches() == 4 && surface.numPatchesInU() == 2 && surface.numPatchesInV() == 2);

    CHECK(surface.numUVs() == 9);
    MFloatArray us, vs;
    CHECK(surface.getUVs(us, vs) == MS::kSuccess && us.length() == 9 && vs.length() == 9);
    CHECK(surface.setUV(0, 0.125f, 0.25f) == MS::kSuccess);
    float readU = 0.0f, readV = 0.0f;
    CHECK(surface.getUV(0, readU, readV) == MS::kSuccess && std::fabs(readU - 0.125f) < 1.0e-6);
    int uvId = -1;
    CHECK(surface.getPatchUVid(0, 0, uvId) == MS::kSuccess && uvId == 0);
    CHECK(surface.getPatchUV(0, 1, readU, readV) == MS::kSuccess);
    MFloatArray patchUs, patchVs;
    CHECK(surface.getPatchUVs(0, patchUs, patchVs) == MS::kSuccess && patchUs.length() == 4);
    CHECK(surface.assignUV(0, 0, 4) == MS::kSuccess);
    CHECK(surface.getPatchUVid(0, 0, uvId) == MS::kSuccess && uvId == 4);
    MIntArray uvCounts, uvIds;
    CHECK(surface.getAssignedUVs(uvCounts, uvIds) == MS::kSuccess);
    CHECK(uvCounts.length() == 4 && uvIds.length() == 16);
    CHECK(surface.clearUVs() == MS::kSuccess && surface.numUVs() == 0);
    MFloatArray fillerU, fillerV;
    fillerU.append(0.1f);
    fillerU.append(0.2f);
    fillerV.append(0.3f);
    fillerV.append(0.4f);
    CHECK(surface.setUVs(fillerU, fillerV) == MS::kSuccess && surface.numUVs() == 2);
    MIntArray customCounts, customIds;
    for (int i = 0; i < 4; ++i) customCounts.append(4);
    for (int i = 0; i < 16; ++i) customIds.append(i % 2);
    CHECK(surface.assignUVs(customCounts, customIds) == MS::kSuccess);

    MObject dataObject = surface.getDataObject();
    CHECK(!dataObject.isNull());
    MFnNurbsSurface fromData(dataObject, &status);
    CHECK(status == MS::kSuccess && fromData.numCVsInU() == 4);
    MObject copied = surface.copy(object, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !copied.isNull());
    MFnNurbsSurface copy(copied, &status);
    CHECK(status == MS::kSuccess && copy.numCVsInV() == 4);

    MObjectArray shaders;
    MIntArray shaderIndices;
    CHECK(surface.getConnectedShaders(0, shaders, shaderIndices) == MS::kSuccess && shaders.length() == 0);

    MDoubleArray locatorU, locatorV;
    locatorU.append(0.25); locatorU.append(0.75); locatorU.append(0.75); locatorU.append(0.25);
    locatorV.append(0.25); locatorV.append(0.25); locatorV.append(0.75); locatorV.append(0.75);
    CHECK(surface.trim(locatorU, locatorV, false) == MS::kSuccess);
    CHECK(surface.isTrimmedSurface());
    CHECK(surface.numRegions() == 1);
    CHECK(surface.isPointInTrimmedRegion(0.5, 0.5));
    CHECK(!surface.isPointInTrimmedRegion(0.1, 0.1));
    CHECK(!surface.isFlipNorm(0));
    CHECK(surface.numBoundaries(0) == 1);
    CHECK(surface.boundaryType(0, 0) == MFnNurbsSurface::kOuter);
    CHECK(surface.numEdges(0, 0) == 1);
    MObjectArray edges = surface.edge(0, 0, 0, false, &status);
    CHECK(status == MS::kSuccess && edges.length() == 1);
    MTrimBoundaryArray boundaries;
    CHECK(surface.getTrimBoundaries(boundaries, 0) == MS::kSuccess && boundaries.length() == 1);
    MObject merged = boundaries.getMergedBoundary(0, &status);
    CHECK(status == MS::kSuccess && !merged.isNull());

    MObject second = makeSurface(&status);
    MFnNurbsSurface fresh(second, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fresh.trimWithBoundaries(boundaries, false, 1.0e-3, 1.0e-5, false) == MS::kSuccess);
    CHECK(fresh.numRegions() == 1);
    CHECK(!fresh.isPointInTrimmedRegion(0.1, 0.1));

    CHECK(surface.setKnotsInU(knotsU, 0, 6) == MS::kSuccess);
    MDoubleArray oneKnot;
    oneKnot.append(0.4);
    CHECK(surface.setKnotInU(3, 0.4) == MS::kSuccess && surface.knotInU(3) == 0.4);
    CHECK(surface.setKnotsInU(oneKnot, 3, 3) == MS::kSuccess);
    CHECK(surface.setKnotInV(3, 0.6) == MS::kSuccess);
    CHECK(surface.removeKnotInU(0.4, false) == MS::kSuccess);
    CHECK(surface.numCVsInU() == 3);
    CHECK(surface.removeKnotInV(0.6, false) == MS::kSuccess);
    CHECK(surface.numCVsInV() == 3);
    CHECK(surface.removeOneKnotInU(0.5) == MS::kFailure);

    MObject copyless = makeSurface(&status);
    MFnNurbsSurface editable(copyless, &status);
    CHECK(status == MS::kSuccess);
    CHECK(editable.removeOneKnotInU(0.5) == MS::kSuccess);
    CHECK(editable.removeOneKnotInV(0.5) == MS::kSuccess);

    MPointArray allCvs;
    CHECK(editable.getCVs(allCvs) == MS::kSuccess);
    CHECK(editable.setCVs(allCvs) == MS::kSuccess);

    MDagPath invalidPath;
    CHECK(surface.projectCurve(invalidPath, 0, false) != MS::kSuccess);

    MFnNurbsSurface missing(MObject::kNullObj, &status);
    CHECK(status == MS::kInvalidParameter);
    CHECK(missing.numCVsInU() == 0);
    return 0;
}
