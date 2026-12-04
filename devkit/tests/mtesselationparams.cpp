#include <maya/MTesselationParams.h>
#include <cstring>

int main() {
    using Params = MTesselationParams;
    Params options(Params::kTriangleCountFormat, Params::kQuads);
    options.setFormatType(Params::kGeneralFormat);
    options.setOutputType(Params::kTriangles);
    options.setTriangleCount(80);
    options.setStdChordHeightRatio(0.2);
    options.setStdFractionalTolerance(0.02);
    options.setStdMinEdgeLength(0.002);
    options.setSubdivisionFlag(Params::kUseEdgeSmooth, true);
    options.setSubdivisionFlag(Params::kUseEdgeSmooth, false);
    options.setSubdivisionFlag(Params::kLastFlag, true);
    options.setFitTolerance(0.03);
    options.setChordHeightRatio(0.3);
    options.setMinEdgeLength(0.003);
    options.setMaxEdgeLength(2.0);
    options.setMaxNumberPolys(160);
    options.setMaxSubdivisionLevel(3.0);
    options.setMinScreenSize(5.0, 6.0);
    MMatrix transform;
    options.setWorldspaceToScreenTransform(transform);
    options.setMaxUVRectangleSize(0.5, 0.6);
    options.setRelativeFitTolerance(0.04);
    options.setEdgeSmoothFactor(0.7);
    options.set3DDelta(0.2);
    options.setUIsoparmType(Params::kSurfaceEquiSpaced);
    options.setVIsoparmType(Params::kSpanEquiSpaced);
    options.setUNumber(6);
    options.setVNumber(7);
    options.setBoundingBoxDiagonal(9.0);
    options.setUDistanceFraction(0.8);
    options.setVDistanceFraction(0.9);

    const Params copy(options);
    Params assigned;
    if (&(assigned = copy) != &assigned)
        return 1;
    return std::strcmp(assigned.className(), "MTesselationParams") != 0;
}
