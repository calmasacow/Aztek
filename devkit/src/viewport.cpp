// Aztek plug-in kit: locator nodes, Viewport 2.0 draw overrides, ramps and scene messages.
#include "internal.h"

#include <algorithm>
#include <atomic>
#include <cmath>

using namespace az;

// ---------------------------------------------------------------------------------------------------------------------
// M3dView: the legacy view a locator's draw got. Nothing calls it here.

M3dView::M3dView() {}
M3dView M3dView::active3dView(MStatus* st) {
    if (st) *st = MS::kSuccess;
    return M3dView();
}
MStatus M3dView::beginGL() { return MS::kSuccess; }
MStatus M3dView::endGL() { return MS::kSuccess; }
void M3dView::setDrawColor(const MColor&) {}
void M3dView::setDrawColor(unsigned int, ColorTable) {}
MStatus M3dView::drawText(const MString&, const MPoint&, TextPosition) { return MS::kSuccess; }
MStatus M3dView::modelViewMatrix(MMatrix& out) const {
    out = MMatrix();
    return MS::kSuccess;
}
MStatus M3dView::projectionMatrix(MMatrix& out) const {
    out = MMatrix();
    return MS::kSuccess;
}
MStatus M3dView::refresh(bool, bool) { return MS::kSuccess; }
int M3dView::portWidth(MStatus* st) {
    if (st) *st = MS::kSuccess;
    return 640;
}
int M3dView::portHeight(MStatus* st) {
    if (st) *st = MS::kSuccess;
    return 480;
}

// ---------------------------------------------------------------------------------------------------------------------
// MPxLocatorNode

MPxLocatorNode::MPxLocatorNode() {}
MPxLocatorNode::~MPxLocatorNode() {}
MPxNode::Type MPxLocatorNode::type() const { return kLocatorNode; }
void MPxLocatorNode::draw(M3dView&, const MDagPath&, M3dView::DisplayStyle, M3dView::DisplayStatus) {}
bool MPxLocatorNode::isBounded() const { return false; }
MBoundingBox MPxLocatorNode::boundingBox() const { return MBoundingBox(); }
bool MPxLocatorNode::isTransparent() const { return false; }
bool MPxLocatorNode::drawLast() const { return false; }
bool MPxLocatorNode::excludeAsLocator() const { return false; }
MColor MPxLocatorNode::color(M3dView::DisplayStatus status) {
    // The reference's dormant and lead locator colours are of its colour preferences; these stand in.
    return status == M3dView::kLead ? MColor(0.26f, 1.0f, 0.64f) : status == M3dView::kActive ? MColor(1.0f, 1.0f, 1.0f) : MColor(0.0f, 0.016f, 0.376f);
}

MObject MPxLocatorNode::underWorldObject = attrObject(builtinAttr("underWorldObject"));
MObject MPxLocatorNode::localPosition = attrObject(builtinAttr("localPosition"));
MObject MPxLocatorNode::localPositionX = attrObject(builtinAttr("localPositionX"));
MObject MPxLocatorNode::localPositionY = attrObject(builtinAttr("localPositionY"));
MObject MPxLocatorNode::localPositionZ = attrObject(builtinAttr("localPositionZ"));
MObject MPxLocatorNode::worldPosition = attrObject(builtinAttr("worldPosition"));
MObject MPxLocatorNode::worldPositionX = attrObject(builtinAttr("worldPositionX"));
MObject MPxLocatorNode::worldPositionY = attrObject(builtinAttr("worldPositionY"));
MObject MPxLocatorNode::worldPositionZ = attrObject(builtinAttr("worldPositionZ"));
MObject MPxLocatorNode::localScale = attrObject(builtinAttr("localScale"));
MObject MPxLocatorNode::localScaleX = attrObject(builtinAttr("localScaleX"));
MObject MPxLocatorNode::localScaleY = attrObject(builtinAttr("localScaleY"));
MObject MPxLocatorNode::localScaleZ = attrObject(builtinAttr("localScaleZ"));
MObject MPxLocatorNode::nodeBoundingBox = attrObject(builtinAttr("boundingBox"));

// ---------------------------------------------------------------------------------------------------------------------
// MUserData

MUserData::MUserData() : delete_(true) {}
MUserData::MUserData(bool deleteAfterUse) : delete_(deleteAfterUse) {}
MUserData::~MUserData() {}
bool MUserData::deleteAfterUse() const { return delete_; }
void MUserData::setDeleteAfterUse(bool on) { delete_ = on; }

// ---------------------------------------------------------------------------------------------------------------------
// Viewport 2.0

namespace MHWRender {

MFrameContext::MFrameContext() {}
MFrameContext::~MFrameContext() {}
MDagPath MFrameContext::getCurrentCameraPath(MStatus* st) const {
    MDagPath p;
    int64_t cam = nodeNamed("perspShape");
    MStatus s = MDagPath::getAPathTo(nodeObject(cam), p);
    if (st) *st = s;
    return p;
}
void MFrameContext::getViewportDimensions(int& x, int& y, int& w, int& h) const {
    x = 0;
    y = 0;
    w = 640;
    h = 480;
}

MDrawContext::MDrawContext() {}

MUIDrawManager::MUIDrawManager() : color_(1.0f, 1.0f, 1.0f) {}
void MUIDrawManager::beginDrawable() {}
void MUIDrawManager::endDrawable() {}
void MUIDrawManager::setColor(const MColor& c) { color_ = c; }
void MUIDrawManager::setLineWidth(float) {}
void MUIDrawManager::setLineStyle(LineStyle) {}
void MUIDrawManager::setPointSize(float) {}
void MUIDrawManager::setFontSize(unsigned int) {}
static MUIDrawManager::Item item(int kind, const MColor& c, const MPoint& a, const MPoint& b, double r = 0, double h = 0, bool filled = false) {
    MUIDrawManager::Item i;
    i.kind = kind;
    i.color = c;
    i.a = a;
    i.b = b;
    i.r = r;
    i.h = h;
    i.filled = filled;
    return i;
}
void MUIDrawManager::line(const MPoint& a, const MPoint& b) { azItems.push_back(item(0, color_, a, b)); }
void MUIDrawManager::point(const MPoint& p) { azItems.push_back(item(4, color_, p, p)); }
void MUIDrawManager::circle(const MPoint& c, const MVector& n, double r, bool filled) { azItems.push_back(item(1, color_, c, MPoint(n.x, n.y, n.z), r, 0, filled)); }
void MUIDrawManager::rect(const MPoint& c, const MVector& up, const MVector& normal, double sx, double sy, bool) {
    MVector right = (up ^ normal).normal();
    MVector u = up.normal();
    MPoint p[4] = {c + right * sx + u * sy, c - right * sx + u * sy, c - right * sx - u * sy, c + right * sx - u * sy};
    for (int i = 0; i < 4; ++i) line(p[i], p[(i + 1) % 4]);
}
void MUIDrawManager::sphere(const MPoint& c, double r, bool filled) { azItems.push_back(item(5, color_, c, c, r, 0, filled)); }
void MUIDrawManager::cone(const MPoint& base, const MVector& dir, double r, double h, bool filled) {
    azItems.push_back(item(2, color_, base, MPoint(dir.x, dir.y, dir.z), r, h, filled));
}
void MUIDrawManager::box(const MPoint& c, const MVector& up, const MVector& right, double sx, double sy, double sz, bool) {
    MVector u = up.normal() * sy, r = right.normal() * sx, f = (right ^ up).normal() * sz;
    MPoint p[8];
    for (int i = 0; i < 8; ++i) p[i] = c + r * ((i & 1) ? 1 : -1) + u * ((i & 2) ? 1 : -1) + f * ((i & 4) ? 1 : -1);
    static const int e[12][2] = {{0, 1}, {2, 3}, {4, 5}, {6, 7}, {0, 2}, {1, 3}, {4, 6}, {5, 7}, {0, 4}, {1, 5}, {2, 6}, {3, 7}};
    for (int i = 0; i < 12; ++i) line(p[e[i][0]], p[e[i][1]]);
}
void MUIDrawManager::text(const MPoint& p, const MString& t, TextAlignment, const int*, const MColor*, bool) {
    Item i = item(3, color_, p, p);
    i.text = t.asChar();
    azItems.push_back(i);
}
void MUIDrawManager::mesh(Primitive mode, const MPointArray& pts) {
    if (mode == kLines) {
        for (unsigned int i = 0; i + 1 < pts.length(); i += 2) line(pts[i], pts[i + 1]);
    } else if (mode == kLineStrip || mode == kClosedLine) {
        for (unsigned int i = 0; i + 1 < pts.length(); ++i) line(pts[i], pts[i + 1]);
        if (mode == kClosedLine && pts.length() > 2) line(pts[pts.length() - 1], pts[0]);
    } else if (mode == kPoints) {
        for (unsigned int i = 0; i < pts.length(); ++i) point(pts[i]);
    }
}

MPxDrawOverride::MPxDrawOverride(const MObject&, GeometryDrawOverrideCb, bool) {}
MPxDrawOverride::~MPxDrawOverride() {}
DrawAPI MPxDrawOverride::supportedDrawAPIs() const { return kOpenGL; }
bool MPxDrawOverride::isBounded(const MDagPath&, const MDagPath&) const { return false; }
MBoundingBox MPxDrawOverride::boundingBox(const MDagPath&, const MDagPath&) const { return MBoundingBox(); }
bool MPxDrawOverride::disableInternalBoundingBoxDraw() const { return false; }
bool MPxDrawOverride::hasUIDrawables() const { return false; }
void MPxDrawOverride::addUIDrawables(const MDagPath&, MUIDrawManager&, const MFrameContext&, const MUserData*) {}
bool MPxDrawOverride::excludedFromPostEffects() const { return true; }
bool MPxDrawOverride::isTransparent() const { return false; }

MStatus MDrawRegistry::registerDrawOverrideCreator(const MString& classification, const MString& id, DrawOverrideCreator creator) {
    drawOverrides()[classification.asChar()] = std::make_pair(std::string(id.asChar()), creator);
    return MS::kSuccess;
}
MStatus MDrawRegistry::deregisterDrawOverrideCreator(const MString& classification, const MString&) {
    drawOverrides().erase(classification.asChar());
    return MS::kSuccess;
}

DisplayStatus MGeometryUtilities::displayStatus(const MDagPath& path, MStatus* st) {
    if (st) *st = MS::kSuccess;
    // Selected last: lead; selected: active; otherwise dormant.
    Json sel = command("ls", Json::array(), Json::object().set("selection", true).set("long", true), 0);
    std::string name = path.fullPathName().asChar();
    std::string transform = name.substr(0, name.rfind('|'));
    for (size_t i = 0; i < sel.size(); ++i) {
        std::string s = sel[i].str();
        if (s == name || s == transform || ("|" + s) == name || ("|" + s) == transform) return i + 1 == sel.size() ? kLead : kActive;
    }
    return kDormant;
}
MColor MGeometryUtilities::wireframeColor(const MDagPath& path) {
    DisplayStatus s = displayStatus(path);
    return s == kLead ? MColor(0.26f, 1.0f, 0.64f) : s == kActive ? MColor(1.0f, 1.0f, 1.0f) : MColor(0.0f, 0.016f, 0.376f);
}

void MRenderer::setGeometryDrawDirty(const MObject&, bool) {}

}  // namespace MHWRender

// ---------------------------------------------------------------------------------------------------------------------
// MFnCamera: what a draw override reads of the camera, from its world matrix and attributes.

MFnCamera::MFnCamera() {}
MFnCamera::MFnCamera(const MObject& o, MStatus* st) : MFnDagNode(o, st) {}
MFnCamera::MFnCamera(const MDagPath& p, MStatus* st) : MFnDagNode(p, st) {}
MFn::Type MFnCamera::type() const { return MFn::kCamera; }
static MMatrix cameraMatrix(const MDagPath& p, MSpace::Space space) { return space == MSpace::kWorld ? p.inclusiveMatrix() : MMatrix(); }
MPoint MFnCamera::eyePoint(MSpace::Space space, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    MMatrix m = cameraMatrix(path_, space);
    return MPoint(m[3][0], m[3][1], m[3][2]);
}
MVector MFnCamera::viewDirection(MSpace::Space space, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return (MVector(0, 0, -1) * cameraMatrix(path_, space)).normal();
}
MVector MFnCamera::upDirection(MSpace::Space space, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return (MVector(0, 1, 0) * cameraMatrix(path_, space)).normal();
}
MVector MFnCamera::rightDirection(MSpace::Space space, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return (MVector(1, 0, 0) * cameraMatrix(path_, space)).normal();
}
// The reference converts film inches to millimetres through this constant.
static constexpr double millimetresPerInch = 1.0 / 0.03937;

static double cameraAttr(const MDagPath& path, const char* name, MStatus* status = nullptr) {
    return command("getAttr", args1(nodePath(path.azNode()) + "." + name), Json::object(), status).num();
}

static MStatus setCameraAttr(const MDagPath& path, const char* name, const Json& value) {
    MStatus status;
    command("setAttr", args1(nodePath(path.azNode()) + "." + name).push(value), Json::object(), &status);
    return status;
}

static MStatus cameraTransform(MDagPath& path) {
    if (!path.hasFn(MFn::kCamera)) return MS::kInvalidParameter;
    return path.pop();
}

// The local camera aims down -Z. Project the up vector onto the plane perpendicular to the aim.
static MStatus setCameraAim(const MDagPath& transform, const MVector& direction, const MVector& up) {
    const MVector back = -direction.normal();
    const MVector right = (up ^ back).normal();
    if (back.length() < 1e-10 || right.length() < 1e-10) return MS::kInvalidParameter;
    const MVector correctedUp = back ^ right;
    const double basis[4][4] = {
        {right.x, right.y, right.z, 0},
        {correctedUp.x, correctedUp.y, correctedUp.z, 0},
        {back.x, back.y, back.z, 0},
        {0, 0, 0, 1},
    };
    MStatus status;
    const auto order = MFnTransform(transform).rotationOrder(&status);
    if (!status) return status;
    const auto rotation = MEulerRotation::decompose(MMatrix(basis), static_cast<MEulerRotation::RotationOrder>(order - 1));
    Json angles = Json::array();
    angles.push(rotation.x).push(rotation.y).push(rotation.z);
    command("xform", args1(nodePath(transform.azNode())), Json::object().set("worldSpace", true).set("rotation", angles), &status);
    return status;
}

MStatus MFnCamera::setEyePoint(const MPoint& eye, MSpace::Space space) {
    MDagPath transform = path_;
    MStatus status = cameraTransform(transform);
    if (!status) return status;
    const MPoint world = space == MSpace::kObject ? eye * path_.inclusiveMatrix() : eye;
    if (!std::isfinite(world.x) || !std::isfinite(world.y) || !std::isfinite(world.z)) return MS::kInvalidParameter;
    return MFnTransform(transform).setTranslation(MVector(world.x, world.y, world.z), MSpace::kWorld);
}

MPoint MFnCamera::centerOfInterestPoint(MSpace::Space space, MStatus* status) const {
    const double distance = cameraAttr(path_, "centerOfInterest", status);
    return eyePoint(space) + viewDirection(space) * distance;
}

MStatus MFnCamera::setCenterOfInterestPoint(const MPoint& interest, MSpace::Space space) {
    MDagPath transform = path_;
    MStatus status = cameraTransform(transform);
    if (!status) return status;
    const MPoint world = space == MSpace::kObject ? interest * path_.inclusiveMatrix() : interest;
    const MVector direction = world - eyePoint(MSpace::kWorld);
    const double distance = direction.length();
    if (!std::isfinite(distance) || distance < 1e-6) return MS::kInvalidParameter;
    const MVector oldView = viewDirection(MSpace::kWorld);
    const MVector up = upDirection(MSpace::kWorld) * oldView.rotateTo(direction.normal()).asMatrix();
    status = setCameraAim(transform, direction, up);
    return status ? setCameraAttr(path_, "centerOfInterest", distance) : status;
}

MStatus MFnCamera::set(const MPoint& eye, const MVector& view, const MVector& up, double fov, double aspect) {
    if (!(fov > 0 && fov < std::acos(-1.0)) || !(aspect > 0) || !std::isfinite(aspect)
            || !std::isfinite(eye.x) || !std::isfinite(eye.y) || !std::isfinite(eye.z)
            || !std::isfinite(view.length()) || !std::isfinite(up.length())) return MS::kInvalidParameter;
    MDagPath transform = path_;
    MStatus status = cameraTransform(transform);
    if (!status) return status;
    const double width = aspect * cameraAttr(path_, "verticalFilmAperture", &status);
    const double lens = width * millimetresPerInch / (2 * std::tan(fov / 2));
    if (!status) return status;
    if (!(width >= 0.0001 && std::isfinite(width) && lens >= 2.5 && lens <= 100000)) return MS::kInvalidParameter;
    status = setCameraAim(transform, view, up);
    if (status) status = setEyePoint(eye, MSpace::kWorld);
    if (status) status = setCameraAttr(path_, "horizontalFilmAperture", width);
    return status ? setFocalLength(lens) : status;
}

static const char* const viewAttrs[] = {
    "orthographic", "nearClipPlane", "farClipPlane", "cameraScale",
    "horizontalFilmAperture", "verticalFilmAperture",
};

bool MFnCamera::hasSamePerspective(const MDagPath& other, MStatus* status) {
    const bool valid = path_.hasFn(MFn::kCamera) && other.hasFn(MFn::kCamera);
    if (status) *status = valid ? MS::kSuccess : MS::kInvalidParameter;
    if (!valid || !path_.inclusiveMatrix().isEquivalent(other.inclusiveMatrix(), 1e-6)) return false;
    for (const char* attr : viewAttrs) {
        if (std::abs(cameraAttr(path_, attr) - cameraAttr(other, attr)) > 1e-6) return false;
    }
    const char* lens = isOrtho() ? "orthographicWidth" : "focalLength";
    return std::abs(cameraAttr(path_, lens) - cameraAttr(other, lens)) <= 1e-6;
}

MStatus MFnCamera::copyViewFrom(const MDagPath& other) {
    MDagPath transform = path_;
    MStatus status = cameraTransform(transform);
    if (!status) return status;
    if (!other.hasFn(MFn::kCamera)) return MS::kInvalidParameter;
    if (path_ == other) return MS::kSuccess;
    const MFnCamera source(other);
    status = setCameraAim(transform, source.viewDirection(MSpace::kWorld), source.upDirection(MSpace::kWorld));
    if (status) status = setEyePoint(source.eyePoint(MSpace::kWorld), MSpace::kWorld);
    for (const char* attr : viewAttrs) {
        if (!status) return status;
        const double value = cameraAttr(other, attr, &status);
        if (!status) return status;
        status = setCameraAttr(path_, attr, value);
    }
    if (!status) return status;
    return source.isOrtho() ? setOrthoWidth(source.orthoWidth()) : setFocalLength(source.focalLength());
}

bool MFnCamera::isOrtho(MStatus* status) const { return cameraAttr(path_, "orthographic", status) != 0; }
double MFnCamera::focalLength(MStatus* status) const { return cameraAttr(path_, "focalLength", status); }
double MFnCamera::nearClippingPlane(MStatus* status) const { return cameraAttr(path_, "nearClipPlane", status); }
double MFnCamera::farClippingPlane(MStatus* status) const { return cameraAttr(path_, "farClipPlane", status); }
double MFnCamera::orthoWidth(MStatus* status) const { return cameraAttr(path_, "orthographicWidth", status); }
MStatus MFnCamera::setIsOrtho(bool state) { return setCameraAttr(path_, "orthographic", state); }
MStatus MFnCamera::setIsOrtho(bool state, double distance) {
    if (!std::isfinite(distance) || distance <= 0) return MS::kInvalidParameter;
    MStatus status;
    const double lens = focalLength(&status);
    if (!status || lens <= 0) return MS::kFailure;
    if (state == isOrtho()) return MS::kSuccess;
    const double aperture = cameraAttr(path_, "horizontalFilmAperture");
    status = state ? setOrthoWidth(distance * aperture * millimetresPerInch / lens) : setFocalLength(distance * aperture * millimetresPerInch / orthoWidth());
    return status ? setIsOrtho(state) : status;
}
MStatus MFnCamera::setFocalLength(double length) {
    return std::isfinite(length) && length >= 2.5 && length <= 100000
        ? setCameraAttr(path_, "focalLength", length) : MS::kInvalidParameter;
}
MStatus MFnCamera::setNearClippingPlane(double distance) {
    return std::isfinite(distance) && distance > 0 ? setCameraAttr(path_, "nearClipPlane", distance) : MS::kInvalidParameter;
}
MStatus MFnCamera::setFarClippingPlane(double distance) {
    return std::isfinite(distance) && distance > 0 ? setCameraAttr(path_, "farClipPlane", distance) : MS::kInvalidParameter;
}
MStatus MFnCamera::setNearFarClippingPlanes(double nearDistance, double farDistance) {
    if (!(nearDistance > 0 && farDistance > nearDistance && std::isfinite(farDistance))) return MS::kInvalidParameter;
    const MStatus status = setNearClippingPlane(nearDistance);
    return status ? setFarClippingPlane(farDistance) : status;
}
MStatus MFnCamera::setOrthoWidth(double width) {
    return std::isfinite(width) && width >= 1e-6
        ? setCameraAttr(path_, "orthographicWidth", width) : MS::kInvalidParameter;
}

struct CameraGate {
    double width, height, x, y;
};

// Film dimensions and offsets are in inches. Camera scale is applied when projecting the gate.
static MStatus cameraGate(const MDagPath& path, bool ortho, bool squeeze, CameraGate& gate) {
    MStatus status;
    gate.width = cameraAttr(path, ortho ? "orthographicWidth" : "horizontalFilmAperture", &status);
    if (!status) return status;
    gate.height = ortho ? gate.width : cameraAttr(path, "verticalFilmAperture");
    gate.x = ortho ? 0 : cameraAttr(path, "horizontalFilmOffset");
    gate.y = ortho ? 0 : cameraAttr(path, "verticalFilmOffset");
    if (cameraAttr(path, "shakeEnabled") != 0) {
        gate.x += cameraAttr(path, "horizontalShake");
        gate.y += cameraAttr(path, "verticalShake");
    }
    if (squeeze && !ortho) {
        const double ratio = cameraAttr(path, "lensSqueezeRatio");
        gate.width *= ratio;
        gate.x *= ratio;
    }
    return gate.width > 0 && gate.height > 0 ? MS::kSuccess : MS::kFailure;
}

static void cameraPanZoom(const MDagPath& path, CameraGate& gate, bool squeeze) {
    if (cameraAttr(path, "panZoomEnabled") == 0) return;
    const double zoom = cameraAttr(path, "zoom");
    gate.width *= zoom;
    gate.height *= zoom;
    const double ratio = squeeze ? cameraAttr(path, "lensSqueezeRatio") : 1;
    gate.x += cameraAttr(path, "horizontalPan") * ratio;
    gate.y += cameraAttr(path, "verticalPan");
}

MStatus MFnCamera::getFilmFrustum(double distance, double& width, double& height, double& x, double& y, bool panZoom) const {
    if (!std::isfinite(distance) || distance < 0) return MS::kInvalidParameter;
    MStatus status;
    const bool ortho = isOrtho(&status);
    if (!status) return status;
    CameraGate gate;
    status = cameraGate(path_, ortho, true, gate);
    if (!status) return status;
    if (panZoom) cameraPanZoom(path_, gate, !ortho);
    const double scale = cameraAttr(path_, "cameraScale");
    const double factor = ortho ? scale : scale * distance * millimetresPerInch / focalLength();
    width = gate.width * factor;
    height = gate.height * factor;
    x = gate.x;
    y = gate.y;
    return MS::kSuccess;
}

MStatus MFnCamera::getFilmFrustum(double distance, MPoint corners[4], bool panZoom) const {
    if (!corners) return MS::kInvalidParameter;
    double width, height, x, y;
    const MStatus status = getFilmFrustum(distance, width, height, x, y, panZoom);
    if (!status) return status;
    const double scale = cameraAttr(path_, "cameraScale");
    const double factor = isOrtho() ? scale : scale * distance * millimetresPerInch / focalLength();
    // Film offsets move the gate in the opposite direction to the returned corners.
    x *= -factor;
    y *= -factor;
    const double right = x + width / 2, left = x - width / 2;
    const double top = y + height / 2, bottom = y - height / 2;
    corners[0] = MPoint(right, top, distance);
    corners[1] = MPoint(right, bottom, distance);
    corners[2] = MPoint(left, bottom, distance);
    corners[3] = MPoint(left, top, distance);
    return MS::kSuccess;
}

// This legacy overload takes the array by value, so changes stay in its local copy.
MStatus MFnCamera::getFilmFrustum(double distance, MPointArray corners, bool panZoom) const {
    MPoint points[4];
    const MStatus status = getFilmFrustum(distance, points, panZoom);
    if (!status) return status;
    return corners.copy(MPointArray(points, 4));
}

MStatus MFnCamera::getViewParameters(double aspect, double& width, double& height, double& x, double& y,
                                      bool overscan, bool squeeze, bool panZoom) const {
    if (!std::isfinite(aspect) || aspect <= 0) return MS::kInvalidParameter;
    MStatus status;
    const bool ortho = isOrtho(&status);
    if (!status) return status;
    CameraGate gate;
    status = cameraGate(path_, ortho, squeeze, gate);
    if (!status) return status;
    const double fit = cameraAttr(path_, "filmFit");
    const bool narrower = aspect < gate.width / gate.height;
    if (fit == 1 || (fit == 0 && !narrower) || (fit == 3 && narrower)) {
        const double heightFit = gate.width / aspect;
        if (!ortho && fit == 1 && heightFit > gate.height)
            gate.y += cameraAttr(path_, "filmFitOffset") * (gate.height - heightFit) / 2;
        gate.height = heightFit;
    } else {
        const double widthFit = gate.height * aspect;
        if (!ortho && fit == 2 && widthFit > gate.width)
            gate.x += cameraAttr(path_, "filmFitOffset") * (gate.width - widthFit) / 2;
        gate.width = widthFit;
    }
    if (overscan) {
        const double scale = cameraAttr(path_, "overscan");
        gate.width *= scale;
        gate.height *= scale;
    }
    if (panZoom) cameraPanZoom(path_, gate, squeeze && !ortho);
    width = gate.width;
    height = gate.height;
    x = gate.x;
    y = gate.y;
    return MS::kSuccess;
}

MStatus MFnCamera::getViewingFrustum(double aspect, double& left, double& right, double& bottom, double& top,
                                      bool overscan, bool squeeze, bool panZoom) const {
    double width, height, x, y;
    MStatus status = getViewParameters(aspect, width, height, x, y, overscan, squeeze, panZoom);
    if (!status) return status;
    const double scale = cameraAttr(path_, "cameraScale");
    const double factor = isOrtho() ? scale : scale * nearClippingPlane() * millimetresPerInch / focalLength();
    left = (x - width / 2) * factor;
    right = (x + width / 2) * factor;
    bottom = (y - height / 2) * factor;
    top = (y + height / 2) * factor;
    return MS::kSuccess;
}

MStatus MFnCamera::getRenderingFrustum(double aspect, double& left, double& right, double& bottom, double& top) const {
    return getViewingFrustum(aspect, left, right, bottom, top, false, true, cameraAttr(path_, "renderPanZoom") != 0);
}

MStatus MFnCamera::getPortFieldOfView(int width, int height, double& horizontal, double& vertical) const {
    if (width <= 0 || height <= 0) return MS::kInvalidParameter;
    double left, right, bottom, top;
    MStatus status = getViewingFrustum(double(width) / height, left, right, bottom, top, true);
    if (!status) return status;
    const double near = nearClippingPlane();
    horizontal = 2 * std::atan2(right - left, 2 * near);
    vertical = 2 * std::atan2(top - bottom, 2 * near);
    return MS::kSuccess;
}

MFloatMatrix MFnCamera::projectionMatrix(MStatus* result) const {
    const double aspect = command("getAttr", args1("defaultResolution.deviceAspectRatio")).num();
    double left, right, bottom, top;
    MStatus status = getRenderingFrustum(aspect, left, right, bottom, top);
    if (result) *result = status;
    if (!status) return MFloatMatrix();
    const double near = nearClippingPlane(), far = farClippingPlane();
    const double width = right - left, height = top - bottom, depth = far - near;
    if (!(width > 0 && height > 0 && depth > 0)) {
        if (result) *result = MS::kFailure;
        return MFloatMatrix();
    }
    MFloatMatrix matrix;
    if (isOrtho()) {
        matrix[0][0] = float(2 / width);
        matrix[1][1] = float(2 / height);
        matrix[2][2] = float(2 / depth);
        matrix[3][0] = float(-(right + left) / width);
        matrix[3][1] = float(-(top + bottom) / height);
        matrix[3][2] = float((far + near) / depth);
    } else {
        matrix[0][0] = float(2 * near / width);
        matrix[1][1] = float(2 * near / height);
        matrix[2][0] = float((right + left) / width);
        matrix[2][1] = float((top + bottom) / height);
        matrix[2][2] = float((far + near) / depth);
        matrix[2][3] = -1;
        matrix[3][2] = float(2 * far * near / depth);
        matrix[3][3] = 0;
    }
    return matrix;
}

// ---------------------------------------------------------------------------------------------------------------------
// MRampAttribute: entries are elements of the array compound, children position, value (or colour) and interpolation.

MRampAttribute::MRampAttribute() {}
MRampAttribute::MRampAttribute(const MPlug& p, MStatus* st) : plug_(p) {
    if (st) *st = p.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MRampAttribute::MRampAttribute(const MObject& node, const MObject& attr, MStatus* st) : plug_(node, attr) {
    if (st) *st = plug_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MRampAttribute::MRampAttribute(const MRampAttribute& o) : plug_(o.plug_) {}
MRampAttribute& MRampAttribute::operator=(const MRampAttribute& o) {
    plug_ = o.plug_;
    return *this;
}
MRampAttribute::~MRampAttribute() {}

namespace {
struct Entry {
    int index;
    double position;
    double value[3];
    int interp;
};
std::vector<Entry> entriesOf(const MPlug& ramp, bool colour) {
    std::vector<Entry> out;
    MIntArray ids;
    ramp.getExistingArrayAttributeIndices(ids);
    for (unsigned int i = 0; i < ids.length(); ++i) {
        MPlug e = ramp.elementByLogicalIndex(ids[i]);
        Entry x;
        x.index = ids[i];
        x.position = e.child(0).asDouble();
        if (colour) {
            MPlug c = e.child(1);
            for (int k = 0; k < 3; ++k) x.value[k] = c.child(k).asDouble();
        } else {
            x.value[0] = e.child(1).asDouble();
            x.value[1] = x.value[2] = 0.0;
        }
        x.interp = e.child(2).asInt();
        out.push_back(x);
    }
    std::sort(out.begin(), out.end(), [](const Entry& a, const Entry& b) { return a.position < b.position; });
    return out;
}
// A ramp at t: None holds, Linear, Smooth and Spline (Catmull-Rom over the neighbouring spans) as remapValue's ramp
// is evaluated; each span takes its interpolation from its left point.
double rampAt(const std::vector<Entry>& pts, double t, int k3) {
    if (pts.empty()) return 0.0;
    if (t <= pts.front().position) return pts.front().value[k3];
    if (t >= pts.back().position) return pts.back().value[k3];
    size_t k = 0;
    for (size_t i = 0; i < pts.size(); ++i)
        if (pts[i].position <= t) k = i;
    const Entry& a = pts[k];
    const Entry& c = pts[k + 1];
    double span = c.position - a.position;
    double u = span > 0 ? (t - a.position) / span : 0.0;
    double av = a.value[k3], cv = c.value[k3];
    switch (a.interp) {
    case 0: return av;
    case 2: {
        double s = u * u * (3.0 - 2.0 * u);
        return av + (cv - av) * s;
    }
    case 3: {
        double before = k > 0 ? pts[k - 1].value[k3] : av;
        double after = k + 2 < pts.size() ? pts[k + 2].value[k3] : cv;
        double t0 = (cv - before) * 0.5, t1 = (after - av) * 0.5;
        double u2 = u * u, u3 = u2 * u;
        return av * (2 * u3 - 3 * u2 + 1) + t0 * (u3 - 2 * u2 + u) + cv * (-2 * u3 + 3 * u2) + t1 * (u3 - u2);
    }
    default: return av + (cv - av) * u;
    }
}
}  // namespace

unsigned int MRampAttribute::getNumEntries(MStatus* st) {
    if (st) *st = MS::kSuccess;
    return (unsigned int)entriesOf(plug_, false).size();
}
void MRampAttribute::getEntries(MIntArray& indexes, MFloatArray& positions, MFloatArray& values, MIntArray& interps, MStatus* st) {
    indexes.clear();
    positions.clear();
    values.clear();
    interps.clear();
    std::vector<Entry> all = entriesOf(plug_, false);
    for (size_t i = 0; i < all.size(); ++i) {
        indexes.append(all[i].index);
        positions.append((float)all[i].position);
        values.append((float)all[i].value[0]);
        interps.append(all[i].interp);
    }
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::getEntries(MIntArray& indexes, MFloatArray& positions, MColorArray& colors, MIntArray& interps, MStatus* st) {
    indexes.clear();
    positions.clear();
    colors.clear();
    interps.clear();
    std::vector<Entry> all = entriesOf(plug_, true);
    for (size_t i = 0; i < all.size(); ++i) {
        indexes.append(all[i].index);
        positions.append((float)all[i].position);
        colors.append(MColor((float)all[i].value[0], (float)all[i].value[1], (float)all[i].value[2]));
        interps.append(all[i].interp);
    }
    if (st) *st = MS::kSuccess;
}
namespace {
void writeEntry(const MPlug& ramp, int index, double position, const double value[3], bool colour, int interp) {
    MPlug entry = ramp.elementByLogicalIndex((unsigned int)index);
    entry.child(0).setFloat((float)position);
    if (colour) {
        MPlug c = entry.child(1);
        for (int k = 0; k < 3; ++k) c.child(k).setFloat((float)value[k]);
    } else {
        entry.child(1).setFloat((float)value[0]);
    }
    entry.child(2).setInt(interp);
}
std::vector<int> entryIndices(const MPlug& ramp) {
    std::vector<int> ids;
    MIntArray found;
    ramp.getExistingArrayAttributeIndices(found);
    for (unsigned int i = 0; i < found.length(); ++i) ids.push_back(found[i]);
    return ids;
}
void dropEntry(const MPlug& ramp, int index) {
    Json a = Json::object();
    a.set("b", true);
    command("removeMultiInstance", args1(ramp.elementByLogicalIndex((unsigned int)index).azPath()), a, 0);
}
// Write the wanted entries at consecutive indices and drop every old entry the new count does not cover.
void replaceEntries(const MPlug& ramp, const std::vector<Entry>& want, bool colour) {
    std::vector<int> old = entryIndices(ramp);
    for (size_t i = 0; i < want.size(); ++i) writeEntry(ramp, (int)i, want[i].position, want[i].value, colour, want[i].interp);
    for (size_t i = 0; i < old.size(); ++i)
        if (old[i] >= (int)want.size()) dropEntry(ramp, old[i]);
}
}  // namespace

MStatus MRampAttribute::setRamp(float value, float position, MInterpolation interp) {
    std::vector<Entry> want(1);
    want[0].position = position;
    want[0].value[0] = value;
    want[0].value[1] = want[0].value[2] = 0.0;
    want[0].interp = interp;
    replaceEntries(plug_, want, false);
    return MS::kSuccess;
}
MStatus MRampAttribute::setRamp(const MColor& colour, float position, MInterpolation interp) {
    std::vector<Entry> want(1);
    want[0].position = position;
    want[0].value[0] = colour.r;
    want[0].value[1] = colour.g;
    want[0].value[2] = colour.b;
    want[0].interp = interp;
    replaceEntries(plug_, want, true);
    return MS::kSuccess;
}
MStatus MRampAttribute::setRamp(const MFloatArray& values, const MFloatArray& positions, const MIntArray& interps) {
    size_t n = values.length() < positions.length() ? values.length() : positions.length();
    if (n == 0) return MS::kInvalidParameter;
    std::vector<Entry> want(n);
    for (size_t i = 0; i < n; ++i) {
        want[i].position = positions[(unsigned int)i];
        want[i].value[0] = values[(unsigned int)i];
        want[i].value[1] = want[i].value[2] = 0.0;
        want[i].interp = i < interps.length() ? interps[(unsigned int)i] : (int)kLinear;
    }
    replaceEntries(plug_, want, false);
    return MS::kSuccess;
}
MStatus MRampAttribute::setRamp(const MColorArray& values, const MFloatArray& positions, const MIntArray& interps) {
    size_t n = values.length() < positions.length() ? values.length() : positions.length();
    if (n == 0) return MS::kInvalidParameter;
    std::vector<Entry> want(n);
    for (size_t i = 0; i < n; ++i) {
        want[i].position = positions[(unsigned int)i];
        want[i].value[0] = values[(unsigned int)i].r;
        want[i].value[1] = values[(unsigned int)i].g;
        want[i].value[2] = values[(unsigned int)i].b;
        want[i].interp = i < interps.length() ? interps[(unsigned int)i] : (int)kLinear;
    }
    replaceEntries(plug_, want, true);
    return MS::kSuccess;
}
void MRampAttribute::addEntries(MFloatArray& positions, MFloatArray& values, MIntArray& interps, MStatus* st) {
    MIntArray ids;
    plug_.getExistingArrayAttributeIndices(ids);
    int next = 0;
    for (unsigned int i = 0; i < ids.length(); ++i) next = std::max(next, ids[i] + 1);
    for (unsigned int i = 0; i < positions.length() && i < values.length(); ++i) {
        MPlug e = plug_.elementByLogicalIndex(next + i);
        e.child(0).setFloat(positions[i]);
        e.child(1).setFloat(values[i]);
        e.child(2).setInt(i < interps.length() ? interps[i] : 1);
    }
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::addEntries(MFloatArray& positions, MColorArray& values, MIntArray& interps, MStatus* st) {
    MIntArray ids;
    plug_.getExistingArrayAttributeIndices(ids);
    int next = 0;
    for (unsigned int i = 0; i < ids.length(); ++i) next = std::max(next, ids[i] + 1);
    for (unsigned int i = 0; i < positions.length() && i < values.length(); ++i) {
        MPlug e = plug_.elementByLogicalIndex(next + i);
        e.child(0).setFloat(positions[i]);
        MPlug c = e.child(1);
        c.child(0).setFloat(values[i].r);
        c.child(1).setFloat(values[i].g);
        c.child(2).setFloat(values[i].b);
        e.child(2).setInt(i < interps.length() ? interps[i] : 1);
    }
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::deleteEntries(MIntArray& indexes, MStatus* st) {
    for (unsigned int i = 0; i < indexes.length(); ++i) {
        Json a = Json::object();
        a.set("b", true);
        command("removeMultiInstance", args1(plug_.elementByLogicalIndex(indexes[i]).azPath()), a, 0);
    }
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::getValueAtPosition(float position, float& value, MStatus* st) {
    value = (float)rampAt(entriesOf(plug_, false), position, 0);
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::getColorAtPosition(float position, MColor& color, MStatus* st) {
    std::vector<Entry> all = entriesOf(plug_, true);
    color = MColor((float)rampAt(all, position, 0), (float)rampAt(all, position, 1), (float)rampAt(all, position, 2));
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::setValueAtIndex(float value, unsigned int index, MStatus* st) {
    if (!hasIndex(index, 0)) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    plug_.elementByLogicalIndex(index).child(1).setFloat(value);
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::setPositionAtIndex(float position, unsigned int index, MStatus* st) {
    if (!hasIndex(index, 0)) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    plug_.elementByLogicalIndex(index).child(0).setFloat(position);
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::setColorAtIndex(MColor& color, unsigned int index, MStatus* st) {
    if (!hasIndex(index, 0)) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    MPlug c = plug_.elementByLogicalIndex(index).child(1);
    c.child(0).setFloat(color.r);
    c.child(1).setFloat(color.g);
    c.child(2).setFloat(color.b);
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::setInterpolationAtIndex(MInterpolation interp, unsigned int index, MStatus* st) {
    if (!hasIndex(index, 0)) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    plug_.elementByLogicalIndex(index).child(2).setInt(interp);
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::sampleValueRamp(unsigned int numberOfSamples, MFloatArray& values, MStatus* st) {
    values.clear();
    if (numberOfSamples == 0) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    std::vector<Entry> all = entriesOf(plug_, false);
    double first = all.empty() ? 0.0 : all.front().position;
    double last = all.empty() ? 1.0 : all.back().position;
    for (unsigned int i = 0; i < numberOfSamples; ++i) {
        double t = numberOfSamples == 1 ? first : first + (last - first) * (double)i / (double)(numberOfSamples - 1);
        values.append((float)rampAt(all, t, 0));
    }
    if (st) *st = MS::kSuccess;
}
void MRampAttribute::sampleColorRamp(unsigned int numberOfSamples, MColorArray& colors, MStatus* st) {
    colors.clear();
    if (numberOfSamples == 0) {
        if (st) *st = MS::kInvalidParameter;
        return;
    }
    std::vector<Entry> all = entriesOf(plug_, true);
    double first = all.empty() ? 0.0 : all.front().position;
    double last = all.empty() ? 1.0 : all.back().position;
    for (unsigned int i = 0; i < numberOfSamples; ++i) {
        double t = numberOfSamples == 1 ? first : first + (last - first) * (double)i / (double)(numberOfSamples - 1);
        colors.append(MColor((float)rampAt(all, t, 0), (float)rampAt(all, t, 1), (float)rampAt(all, t, 2)));
    }
    if (st) *st = MS::kSuccess;
}
bool MRampAttribute::hasIndex(unsigned int index, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    MIntArray ids;
    plug_.getExistingArrayAttributeIndices(ids);
    for (unsigned int i = 0; i < ids.length(); ++i)
        if (ids[i] == (int)index) return true;
    return false;
}
MStatus MRampAttribute::sort(bool ascending) {
    bool colour = isColorRamp(0);
    std::vector<Entry> all = entriesOf(plug_, colour);
    if (!ascending) std::reverse(all.begin(), all.end());
    replaceEntries(plug_, all, colour);
    return MS::kSuccess;
}
MStatus MRampAttribute::pack() {
    bool colour = isColorRamp(0);
    std::vector<Entry> all = entriesOf(plug_, colour);
    std::sort(all.begin(), all.end(), [](const Entry& a, const Entry& b) { return a.index < b.index; });
    replaceEntries(plug_, all, colour);
    return MS::kSuccess;
}
bool MRampAttribute::isCurveRamp(MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return plug_.azSpec() && plug_.azSpec()->children.size() >= 2 && plug_.azSpec()->children[1]->type != "vec3";
}
bool MRampAttribute::isColorRamp(MStatus* st) const {
    if (st) *st = MS::kSuccess;
    return plug_.azSpec() && plug_.azSpec()->children.size() >= 2 && plug_.azSpec()->children[1]->type == "vec3";
}

// The ramp's attributes, named as the reference names them: blendCurve[0].blendCurve_Position (bcp),
// blendCurve_FloatValue (bcfv) or blendCurve_Color (bcc), and blendCurve_Interp (bci).
static MObject makeRamp(const MString& ln, const MString& sn, bool colour, MStatus* st) {
    std::string l = ln.asChar(), s = sn.asChar();
    MFnNumericAttribute n;
    MObject pos = n.create(MString((l + "_Position").c_str()), MString((s + "p").c_str()), MFnNumericData::kFloat, 0.0);
    MObject val;
    if (colour) {
        val = n.createColor(MString((l + "_Color").c_str()), MString((s + "c").c_str()));
    } else {
        val = n.create(MString((l + "_FloatValue").c_str()), MString((s + "fv").c_str()), MFnNumericData::kFloat, 0.0);
    }
    MFnEnumAttribute e;
    MObject interp = e.create(MString((l + "_Interp").c_str()), MString((s + "i").c_str()), 1);
    e.addField("None", 0);
    e.addField("Linear", 1);
    e.addField("Smooth", 2);
    e.addField("Spline", 3);
    MFnCompoundAttribute c;
    MObject ramp = c.create(ln, sn);
    c.addChild(pos);
    c.addChild(val);
    c.addChild(interp);
    c.setArray(true);
    if (st) *st = MS::kSuccess;
    return ramp;
}
MObject MRampAttribute::createCurveRamp(const MString& ln, const MString& sn, MStatus* st) { return makeRamp(ln, sn, false, st); }
MObject MRampAttribute::createColorRamp(const MString& ln, const MString& sn, MStatus* st) { return makeRamp(ln, sn, true, st); }

static MObject attachRamp(const MObject& ramp, const MObject& node, MStatus* st) {
    if (!node.isNull()) {
        MFnDependencyNode dn(node);
        MStatus s = dn.addAttribute(ramp);
        if (s != MS::kSuccess) {
            if (st) *st = s;
            return MObject();
        }
    }
    if (st) *st = MS::kSuccess;
    return ramp;
}
MObject MRampAttribute::createRamp(const MString& ln, const MString& sn, const MObject& node, float value, float position,
                                   MInterpolation interp, MStatus* st) {
    MObject attr = makeRamp(ln, sn, false, st);
    if (attr.isNull() || attachRamp(attr, node, st).isNull()) return MObject();
    MRampAttribute ramp(node, attr);
    ramp.setRamp(value, position, interp);
    return attr;
}
MObject MRampAttribute::createRamp(const MString& ln, const MString& sn, const MObject& node, const MColor& colour,
                                   float position, MInterpolation interp, MStatus* st) {
    MObject attr = makeRamp(ln, sn, true, st);
    if (attr.isNull() || attachRamp(attr, node, st).isNull()) return MObject();
    MRampAttribute ramp(node, attr);
    ramp.setRamp(colour, position, interp);
    return attr;
}
MObject MRampAttribute::createRamp(const MString& ln, const MString& sn, const MObject& node, const MFloatArray& values,
                                   const MFloatArray& positions, const MIntArray& interps, MStatus* st) {
    MObject attr = makeRamp(ln, sn, false, st);
    if (attr.isNull() || attachRamp(attr, node, st).isNull()) return MObject();
    MRampAttribute ramp(node, attr);
    if (ramp.setRamp(values, positions, interps) != MS::kSuccess) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    return attr;
}
MObject MRampAttribute::createRamp(const MString& ln, const MString& sn, const MObject& node, const MColorArray& colours,
                                   const MFloatArray& positions, const MIntArray& interps, MStatus* st) {
    MObject attr = makeRamp(ln, sn, true, st);
    if (attr.isNull() || attachRamp(attr, node, st).isNull()) return MObject();
    MRampAttribute ramp(node, attr);
    if (ramp.setRamp(colours, positions, interps) != MS::kSuccess) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    return attr;
}
MObject MRampAttribute::createRamp(const MString& ln, const MString& sn, const MObject&, MStatus* st) { return makeRamp(ln, sn, false, st); }
