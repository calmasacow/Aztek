// Aztek plug-in kit: MTesselationParams, the value type a NURBS surface tessellates with. Written for Aztek from the
// public API reference; see docs/openmaya_work/SUBAGENT_RULES.md for the clean-room rules. The type only stores the
// settings; the host's tessellation commands read them.

#include <aztek/kit/geometry.h>

MTesselationParams::MTesselationParams(TessFormat format, PolyType type)
    : format_(format),
      output_(type),
      triangleCount_(0),
      stdChordHeightRatio_(0.0),
      stdFractionalTolerance_(0.0),
      stdMinEdgeLength_(0.0),
      fitTolerance_(0.0),
      chordHeightRatio_(0.0),
      minEdgeLength_(0.0),
      maxEdgeLength_(0.0),
      maxNumberPolys_(0),
      maxSubdivisionLevel_(0.0),
      relativeFitTolerance_(0.0),
      edgeSmoothFactor_(0.0),
      delta3D_(0.0),
      uIsoparm_(kSurface3DDistance),
      vIsoparm_(kSurface3DDistance),
      uNumber_(0),
      vNumber_(0),
      boundingBoxDiagonal_(0.0),
      uDistanceFraction_(0.0),
      vDistanceFraction_(0.0) {
    for (int i = 0; i < kLastFlag; ++i) subdivision_[i] = false;
    minScreen_[0] = minScreen_[1] = 0.0;
    maxUVRectangle_[0] = maxUVRectangle_[1] = 0.0;
}

MTesselationParams::MTesselationParams(const MTesselationParams& other) { *this = other; }

MTesselationParams::~MTesselationParams() {}

MTesselationParams& MTesselationParams::operator=(const MTesselationParams& rhs) {
    if (this == &rhs) return *this;
    format_ = rhs.format_;
    output_ = rhs.output_;
    triangleCount_ = rhs.triangleCount_;
    stdChordHeightRatio_ = rhs.stdChordHeightRatio_;
    stdFractionalTolerance_ = rhs.stdFractionalTolerance_;
    stdMinEdgeLength_ = rhs.stdMinEdgeLength_;
    for (int i = 0; i < kLastFlag; ++i) subdivision_[i] = rhs.subdivision_[i];
    fitTolerance_ = rhs.fitTolerance_;
    chordHeightRatio_ = rhs.chordHeightRatio_;
    minEdgeLength_ = rhs.minEdgeLength_;
    maxEdgeLength_ = rhs.maxEdgeLength_;
    maxNumberPolys_ = rhs.maxNumberPolys_;
    maxSubdivisionLevel_ = rhs.maxSubdivisionLevel_;
    minScreen_[0] = rhs.minScreen_[0];
    minScreen_[1] = rhs.minScreen_[1];
    worldToScreen_ = rhs.worldToScreen_;
    maxUVRectangle_[0] = rhs.maxUVRectangle_[0];
    maxUVRectangle_[1] = rhs.maxUVRectangle_[1];
    relativeFitTolerance_ = rhs.relativeFitTolerance_;
    edgeSmoothFactor_ = rhs.edgeSmoothFactor_;
    delta3D_ = rhs.delta3D_;
    uIsoparm_ = rhs.uIsoparm_;
    vIsoparm_ = rhs.vIsoparm_;
    uNumber_ = rhs.uNumber_;
    vNumber_ = rhs.vNumber_;
    boundingBoxDiagonal_ = rhs.boundingBoxDiagonal_;
    uDistanceFraction_ = rhs.uDistanceFraction_;
    vDistanceFraction_ = rhs.vDistanceFraction_;
    return *this;
}

void MTesselationParams::setFormatType(TessFormat type) { format_ = type; }
void MTesselationParams::setOutputType(PolyType type) { output_ = type; }
void MTesselationParams::setTriangleCount(int count) { triangleCount_ = count; }
void MTesselationParams::setStdChordHeightRatio(double value) { stdChordHeightRatio_ = value; }
void MTesselationParams::setStdFractionalTolerance(double value) { stdFractionalTolerance_ = value; }
void MTesselationParams::setStdMinEdgeLength(double value) { stdMinEdgeLength_ = value; }

void MTesselationParams::setSubdivisionFlag(SubdivisionType type, bool use) {
    if (type >= 0 && type < kLastFlag) subdivision_[type] = use;
}

void MTesselationParams::setFitTolerance(double value) { fitTolerance_ = value; }
void MTesselationParams::setChordHeightRatio(double value) { chordHeightRatio_ = value; }
void MTesselationParams::setMinEdgeLength(double value) { minEdgeLength_ = value; }
void MTesselationParams::setMaxEdgeLength(double value) { maxEdgeLength_ = value; }
void MTesselationParams::setMaxNumberPolys(int count) { maxNumberPolys_ = count; }
void MTesselationParams::setMaxSubdivisionLevel(double value) { maxSubdivisionLevel_ = value; }

void MTesselationParams::setMinScreenSize(double width, double height) {
    minScreen_[0] = width;
    minScreen_[1] = height;
}

void MTesselationParams::setWorldspaceToScreenTransform(MMatrix& matrix) { worldToScreen_ = matrix; }

void MTesselationParams::setMaxUVRectangleSize(double width, double height) {
    maxUVRectangle_[0] = width;
    maxUVRectangle_[1] = height;
}

void MTesselationParams::setRelativeFitTolerance(double value) { relativeFitTolerance_ = value; }
void MTesselationParams::setEdgeSmoothFactor(double value) { edgeSmoothFactor_ = value; }
void MTesselationParams::set3DDelta(double value) { delta3D_ = value; }
void MTesselationParams::setUIsoparmType(IsoparmType type) { uIsoparm_ = type; }
void MTesselationParams::setVIsoparmType(IsoparmType type) { vIsoparm_ = type; }
void MTesselationParams::setUNumber(int count) { uNumber_ = count; }
void MTesselationParams::setVNumber(int count) { vNumber_ = count; }
void MTesselationParams::setBoundingBoxDiagonal(double distance) { boundingBoxDiagonal_ = distance; }
void MTesselationParams::setUDistanceFraction(double value) { uDistanceFraction_ = value; }
void MTesselationParams::setVDistanceFraction(double value) { vDistanceFraction_ = value; }

MTesselationParams::TessFormat MTesselationParams::formatType() const { return format_; }
MTesselationParams::PolyType MTesselationParams::outputType() const { return output_; }
int MTesselationParams::triangleCount() const { return triangleCount_; }
double MTesselationParams::stdChordHeightRatio() const { return stdChordHeightRatio_; }
double MTesselationParams::stdFractionalTolerance() const { return stdFractionalTolerance_; }
double MTesselationParams::stdMinEdgeLength() const { return stdMinEdgeLength_; }

bool MTesselationParams::subdivisionFlag(SubdivisionType type) const {
    return type >= 0 && type < kLastFlag ? subdivision_[type] : false;
}

double MTesselationParams::fitTolerance() const { return fitTolerance_; }
double MTesselationParams::chordHeightRatio() const { return chordHeightRatio_; }
double MTesselationParams::minEdgeLength() const { return minEdgeLength_; }
double MTesselationParams::maxEdgeLength() const { return maxEdgeLength_; }
int MTesselationParams::maxNumberPolys() const { return maxNumberPolys_; }
double MTesselationParams::maxSubdivisionLevel() const { return maxSubdivisionLevel_; }

void MTesselationParams::getMinScreenSize(double& width, double& height) const {
    width = minScreen_[0];
    height = minScreen_[1];
}

void MTesselationParams::getWorldspaceToScreenTransform(MMatrix& matrix) const { matrix = worldToScreen_; }

void MTesselationParams::getMaxUVRectangleSize(double& width, double& height) const {
    width = maxUVRectangle_[0];
    height = maxUVRectangle_[1];
}

double MTesselationParams::relativeFitTolerance() const { return relativeFitTolerance_; }
double MTesselationParams::edgeSmoothFactor() const { return edgeSmoothFactor_; }
double MTesselationParams::delta3D() const { return delta3D_; }
MTesselationParams::IsoparmType MTesselationParams::uIsoparmType() const { return uIsoparm_; }
MTesselationParams::IsoparmType MTesselationParams::vIsoparmType() const { return vIsoparm_; }
int MTesselationParams::uNumber() const { return uNumber_; }
int MTesselationParams::vNumber() const { return vNumber_; }
double MTesselationParams::boundingBoxDiagonal() const { return boundingBoxDiagonal_; }
double MTesselationParams::uDistanceFraction() const { return uDistanceFraction_; }
double MTesselationParams::vDistanceFraction() const { return vDistanceFraction_; }
