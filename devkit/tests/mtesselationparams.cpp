#include <maya/MTesselationParams.h>
#include <maya/MMatrix.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
#define CHECK_NEAR(a, b) CHECK((a) - (b) < 1e-9 && (b) - (a) < 1e-9)

int main() {
    CHECK(std::string(MTesselationParams::className()) == "MTesselationParams");

    MTesselationParams params(MTesselationParams::kGeneralFormat, MTesselationParams::kQuads);
    CHECK(params.formatType() == MTesselationParams::kGeneralFormat);
    CHECK(params.outputType() == MTesselationParams::kQuads);
    params.setFormatType(MTesselationParams::kTriangleCountFormat);
    params.setTessellationType(MTesselationParams::kStandardFitFormat);
    params.setOutputType(MTesselationParams::kTriangles);
    params.setPolygonType(MTesselationParams::kQuads);
    params.setTriangleCount(1234);
    params.setStdChordHeightRatio(0.11);
    params.setStdFractionalTolerance(0.22);
    params.setStdMinEdgeLength(0.33);
    params.setSubdivisionFlag(MTesselationParams::kUseFractionalTolerance, true);
    params.setSubdivisionFlag(MTesselationParams::kUseChordHeightRatio, true);
    params.setSubdivisionFlag(MTesselationParams::kUseMaxSubdivisionLevel, true);
    params.setSubdivisionFlag(MTesselationParams::kUseEdgeSmooth, true);
    params.setFitTolerance(0.44);
    params.setChordHeightRatio(0.55);
    params.setMinEdgeLength(0.66);
    params.setMaxEdgeLength(0.77);
    params.setMaxNumberPolys(4321);
    params.setMaxSubdivisionLevel(5.5);
    params.setMinScreenSize(11.0, 12.0);
    MMatrix screen;
    screen(0, 3) = 7.5;
    params.setWorldspaceToScreenTransform(screen);
    params.setMaxUVRectangleSize(0.88, 0.99);
    params.setRelativeFitTolerance(0.12);
    params.setEdgeSmoothFactor(0.13);
    params.set3DDelta(0.14);
    params.setUIsoparmType(MTesselationParams::kSurface3DEquiSpaced);
    params.setVIsoparmType(MTesselationParams::kSpanEquiSpaced);
    params.setUNumber(17);
    params.setVNumber(18);
    params.setBoundingBoxDiagonal(19.0);
    params.setUDistanceFraction(0.2);
    params.setVDistanceFraction(0.3);

    CHECK(params.formatType() == MTesselationParams::kStandardFitFormat);
    CHECK(params.outputType() == MTesselationParams::kQuads);
    CHECK(params.triangleCount() == 1234);
    CHECK_NEAR(params.stdChordHeightRatio(), 0.11);
    CHECK_NEAR(params.stdFractionalTolerance(), 0.22);
    CHECK_NEAR(params.stdMinEdgeLength(), 0.33);
    CHECK(params.subdivisionFlag(MTesselationParams::kUseFractionalTolerance));
    CHECK(params.subdivisionFlag(MTesselationParams::kUseChordHeightRatio));
    CHECK(params.subdivisionFlag(MTesselationParams::kUseMaxSubdivisionLevel));
    CHECK(params.subdivisionFlag(MTesselationParams::kUseEdgeSmooth));
    CHECK(!params.subdivisionFlag(MTesselationParams::kUseMinEdgeLength));
    CHECK_NEAR(params.fitTolerance(), 0.44);
    CHECK_NEAR(params.chordHeightRatio(), 0.55);
    CHECK_NEAR(params.minEdgeLength(), 0.66);
    CHECK_NEAR(params.maxEdgeLength(), 0.77);
    CHECK(params.maxNumberPolys() == 4321);
    CHECK_NEAR(params.maxSubdivisionLevel(), 5.5);
    double width = 0.0, height = 0.0;
    params.getMinScreenSize(width, height);
    CHECK_NEAR(width, 11.0);
    CHECK_NEAR(height, 12.0);
    MMatrix readScreen;
    params.getWorldspaceToScreenTransform(readScreen);
    CHECK_NEAR(readScreen(0, 3), 7.5);
    params.getMaxUVRectangleSize(width, height);
    CHECK_NEAR(width, 0.88);
    CHECK_NEAR(height, 0.99);
    CHECK_NEAR(params.relativeFitTolerance(), 0.12);
    CHECK_NEAR(params.edgeSmoothFactor(), 0.13);
    CHECK_NEAR(params.delta3D(), 0.14);
    CHECK(params.uIsoparmType() == MTesselationParams::kSurface3DEquiSpaced);
    CHECK(params.vIsoparmType() == MTesselationParams::kSpanEquiSpaced);
    CHECK(params.uNumber() == 17);
    CHECK(params.vNumber() == 18);
    CHECK_NEAR(params.boundingBoxDiagonal(), 19.0);
    CHECK_NEAR(params.uDistanceFraction(), 0.2);
    CHECK_NEAR(params.vDistanceFraction(), 0.3);

    MTesselationParams copy(params);
    CHECK(copy.formatType() == params.formatType());
    CHECK(copy.outputType() == params.outputType());
    CHECK(copy.triangleCount() == params.triangleCount());
    CHECK_NEAR(copy.stdChordHeightRatio(), params.stdChordHeightRatio());
    CHECK_NEAR(copy.stdFractionalTolerance(), params.stdFractionalTolerance());
    CHECK_NEAR(copy.stdMinEdgeLength(), params.stdMinEdgeLength());
    CHECK(copy.subdivisionFlag(MTesselationParams::kUseEdgeSmooth));
    CHECK_NEAR(copy.fitTolerance(), params.fitTolerance());
    CHECK_NEAR(copy.chordHeightRatio(), params.chordHeightRatio());
    CHECK_NEAR(copy.minEdgeLength(), params.minEdgeLength());
    CHECK_NEAR(copy.maxEdgeLength(), params.maxEdgeLength());
    CHECK(copy.maxNumberPolys() == params.maxNumberPolys());
    CHECK_NEAR(copy.maxSubdivisionLevel(), params.maxSubdivisionLevel());
    copy.getMinScreenSize(width, height);
    CHECK_NEAR(width, 11.0);
    CHECK_NEAR(height, 12.0);
    copy.getWorldspaceToScreenTransform(readScreen);
    CHECK_NEAR(readScreen(0, 3), 7.5);
    copy.getMaxUVRectangleSize(width, height);
    CHECK_NEAR(width, 0.88);
    CHECK_NEAR(height, 0.99);
    CHECK_NEAR(copy.relativeFitTolerance(), params.relativeFitTolerance());
    CHECK_NEAR(copy.edgeSmoothFactor(), params.edgeSmoothFactor());
    CHECK_NEAR(copy.delta3D(), params.delta3D());
    CHECK(copy.uIsoparmType() == params.uIsoparmType());
    CHECK(copy.vIsoparmType() == params.vIsoparmType());
    CHECK(copy.uNumber() == params.uNumber());
    CHECK(copy.vNumber() == params.vNumber());
    CHECK_NEAR(copy.boundingBoxDiagonal(), params.boundingBoxDiagonal());
    CHECK_NEAR(copy.uDistanceFraction(), params.uDistanceFraction());
    CHECK_NEAR(copy.vDistanceFraction(), params.vDistanceFraction());

    MTesselationParams assigned;
    assigned = params;
    CHECK(assigned.formatType() == params.formatType());
    CHECK(assigned.triangleCount() == params.triangleCount());
    CHECK_NEAR(assigned.maxEdgeLength(), params.maxEdgeLength());
    CHECK(assigned.subdivisionFlag(MTesselationParams::kUseEdgeSmooth));
    return 0;
}
