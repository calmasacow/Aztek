// MPxImagePlane: the attributes and file state of a plug-in image plane node.

#include "internal.h"

#include <cctype>
#include <cstdio>
#include <fstream>
#include <string>

namespace {

MObject numberAttr(const char* name, const char* shortName, MFnNumericData::Type type, double value) {
    MFnNumericAttribute attr;
    return attr.create(MString(name), MString(shortName), type, value);
}

MObject stringAttr(const char* name, const char* shortName) {
    MFnTypedAttribute attr;
    return attr.create(MString(name), MString(shortName), MFnData::kString);
}

MObject compoundAttr(const char* name, const char* shortName, const MObject* children, unsigned int count) {
    MFnCompoundAttribute compound;
    MObject made = compound.create(MString(name), MString(shortName));
    for (unsigned int i = 0; i < count; ++i) compound.addChild(children[i]);
    return made;
}

bool fileExists(const std::string& path) {
    std::ifstream in(path.c_str());
    return in.good();
}

std::string frameName(const std::string& pattern, int frame) {
    std::string out;
    size_t i = 0;
    while (i < pattern.size()) {
        if (pattern[i] != '#') {
            out += pattern[i++];
            continue;
        }
        size_t run = 0;
        while (i + run < pattern.size() && pattern[i + run] == '#') ++run;
        char digits[32];
        std::snprintf(digits, sizeof(digits), "%0*d", (int)run, frame);
        out += digits;
        i += run;
    }
    return out;
}

struct ImagePlaneInit {
    ImagePlaneInit() {
        MPxImagePlane::imageType = numberAttr("imageType", "it", MFnNumericData::kLong, 0.0);
        MPxImagePlane::imageName = stringAttr("imageName", "in");
        MPxImagePlane::useFrameExtension = numberAttr("useFrameExtension", "ufe", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::frameExtension = numberAttr("frameExtension", "fe", MFnNumericData::kLong, 0.0);

        MPxImagePlane::coverageX = numberAttr("coverageX", "cx", MFnNumericData::kDouble, 1.0);
        MPxImagePlane::coverageY = numberAttr("coverageY", "cy", MFnNumericData::kDouble, 1.0);
        MObject coverageChildren[2] = {MPxImagePlane::coverageX, MPxImagePlane::coverageY};
        MPxImagePlane::coverage = compoundAttr("coverage", "c", coverageChildren, 2);

        MPxImagePlane::coverageOriginX = numberAttr("coverageOriginX", "cox", MFnNumericData::kDouble, 0.0);
        MPxImagePlane::coverageOriginY = numberAttr("coverageOriginY", "coy", MFnNumericData::kDouble, 0.0);
        MObject originChildren[2] = {MPxImagePlane::coverageOriginX, MPxImagePlane::coverageOriginY};
        MPxImagePlane::coverageOrigin = compoundAttr("coverageOrigin", "co", originChildren, 2);

        MPxImagePlane::sourceTexture = stringAttr("sourceTexture", "st");
        MPxImagePlane::fit = numberAttr("fit", "f", MFnNumericData::kLong, 0.0);
        MPxImagePlane::displayMode = numberAttr("displayMode", "dm", MFnNumericData::kLong, 0.0);
        MPxImagePlane::displayOnlyIfCurrent = numberAttr("displayOnlyIfCurrent", "doc", MFnNumericData::kBoolean, 0.0);

        MPxImagePlane::colorGainR = numberAttr("colorGainR", "cgr", MFnNumericData::kFloat, 1.0);
        MPxImagePlane::colorGainG = numberAttr("colorGainG", "cgg", MFnNumericData::kFloat, 1.0);
        MPxImagePlane::colorGainB = numberAttr("colorGainB", "cgb", MFnNumericData::kFloat, 1.0);
        MObject gainChildren[3] = {MPxImagePlane::colorGainR, MPxImagePlane::colorGainG, MPxImagePlane::colorGainB};
        MPxImagePlane::colorGain = compoundAttr("colorGain", "cg", gainChildren, 3);

        MPxImagePlane::colorOffsetR = numberAttr("colorOffsetR", "cor", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::colorOffsetG = numberAttr("colorOffsetG", "cog", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::colorOffsetB = numberAttr("colorOffsetB", "cob", MFnNumericData::kFloat, 0.0);
        MObject offsetChildren[3] = {MPxImagePlane::colorOffsetR, MPxImagePlane::colorOffsetG, MPxImagePlane::colorOffsetB};
        MPxImagePlane::colorOffset = compoundAttr("colorOffset", "cof", offsetChildren, 3);

        MPxImagePlane::alphaGain = numberAttr("alphaGain", "ag", MFnNumericData::kFloat, 1.0);
        MPxImagePlane::shadingSamplesOverride = numberAttr("shadingSamplesOverride", "sso", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::shadingSamples = numberAttr("shadingSamples", "ss", MFnNumericData::kLong, 1.0);
        MPxImagePlane::maxShadingSamples = numberAttr("maxShadingSamples", "mss", MFnNumericData::kLong, 1.0);
        MPxImagePlane::lockedToCamera = numberAttr("lockedToCamera", "ltc", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::depth = numberAttr("depth", "d", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::squeezeCorrection = numberAttr("squeezeCorrection", "sc", MFnNumericData::kBoolean, 0.0);

        MPxImagePlane::sizeX = numberAttr("sizeX", "sx", MFnNumericData::kDouble, 1.0);
        MPxImagePlane::sizeY = numberAttr("sizeY", "sy", MFnNumericData::kDouble, 1.0);
        MObject sizeChildren[2] = {MPxImagePlane::sizeX, MPxImagePlane::sizeY};
        MPxImagePlane::size = compoundAttr("size", "s", sizeChildren, 2);

        MPxImagePlane::offsetX = numberAttr("offsetX", "ox", MFnNumericData::kDouble, 0.0);
        MPxImagePlane::offsetY = numberAttr("offsetY", "oy", MFnNumericData::kDouble, 0.0);
        MObject offsetChildren2[2] = {MPxImagePlane::offsetX, MPxImagePlane::offsetY};
        MPxImagePlane::offset = compoundAttr("offset", "o", offsetChildren2, 2);

        MPxImagePlane::centerX = numberAttr("centerX", "ctx", MFnNumericData::kDouble, 0.0);
        MPxImagePlane::centerY = numberAttr("centerY", "cty", MFnNumericData::kDouble, 0.0);
        MPxImagePlane::centerZ = numberAttr("centerZ", "ctz", MFnNumericData::kDouble, 0.0);
        MObject centerChildren[3] = {MPxImagePlane::centerX, MPxImagePlane::centerY, MPxImagePlane::centerZ};
        MPxImagePlane::center = compoundAttr("center", "ct", centerChildren, 3);

        MPxImagePlane::width = numberAttr("width", "w", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::height = numberAttr("height", "h", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::visibleInReflections = numberAttr("visibleInReflections", "vir", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::visibleInRefractions = numberAttr("visibleInRefractions", "vif", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::rotate = numberAttr("rotate", "r", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::alreadyPremult = numberAttr("alreadyPremult", "ap", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::useDepthMap = numberAttr("useDepthMap", "udm", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::composite = numberAttr("composite", "cmp", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::depthOversample = numberAttr("depthOversample", "dos", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::separateDepth = numberAttr("separateDepth", "sd", MFnNumericData::kBoolean, 0.0);
        MPxImagePlane::depthFile = stringAttr("depthFile", "df");
        MPxImagePlane::depthBias = numberAttr("depthBias", "db", MFnNumericData::kFloat, 0.0);
        MPxImagePlane::depthScale = numberAttr("depthScale", "ds", MFnNumericData::kFloat, 1.0);
    }
};


}  // namespace

MObject MPxImagePlane::imageType;
MObject MPxImagePlane::imageName;
MObject MPxImagePlane::useFrameExtension;
MObject MPxImagePlane::frameExtension;
MObject MPxImagePlane::coverage;
MObject MPxImagePlane::coverageX;
MObject MPxImagePlane::coverageY;
MObject MPxImagePlane::coverageOrigin;
MObject MPxImagePlane::coverageOriginX;
MObject MPxImagePlane::coverageOriginY;
MObject MPxImagePlane::sourceTexture;
MObject MPxImagePlane::fit;
MObject MPxImagePlane::displayMode;
MObject MPxImagePlane::displayOnlyIfCurrent;
MObject MPxImagePlane::colorGain;
MObject MPxImagePlane::colorGainR;
MObject MPxImagePlane::colorGainG;
MObject MPxImagePlane::colorGainB;
MObject MPxImagePlane::colorOffset;
MObject MPxImagePlane::colorOffsetR;
MObject MPxImagePlane::colorOffsetG;
MObject MPxImagePlane::colorOffsetB;
MObject MPxImagePlane::alphaGain;
MObject MPxImagePlane::shadingSamplesOverride;
MObject MPxImagePlane::shadingSamples;
MObject MPxImagePlane::maxShadingSamples;
MObject MPxImagePlane::lockedToCamera;
MObject MPxImagePlane::depth;
MObject MPxImagePlane::squeezeCorrection;
MObject MPxImagePlane::size;
MObject MPxImagePlane::sizeX;
MObject MPxImagePlane::sizeY;
MObject MPxImagePlane::offset;
MObject MPxImagePlane::offsetX;
MObject MPxImagePlane::offsetY;
MObject MPxImagePlane::center;
MObject MPxImagePlane::centerX;
MObject MPxImagePlane::centerY;
MObject MPxImagePlane::centerZ;
MObject MPxImagePlane::width;
MObject MPxImagePlane::height;
MObject MPxImagePlane::visibleInReflections;
MObject MPxImagePlane::visibleInRefractions;
MObject MPxImagePlane::rotate;
MObject MPxImagePlane::alreadyPremult;
MObject MPxImagePlane::useDepthMap;
MObject MPxImagePlane::composite;
MObject MPxImagePlane::depthOversample;
MObject MPxImagePlane::separateDepth;
MObject MPxImagePlane::depthFile;
MObject MPxImagePlane::depthBias;
MObject MPxImagePlane::depthScale;

ImagePlaneInit imagePlaneInit;

MPxImagePlane::MPxImagePlane() : imageDirty_(false) {}
MPxImagePlane::~MPxImagePlane() {}
MPxNode::Type MPxImagePlane::type() const { return kImagePlaneNode; }
const char* MPxImagePlane::className() { return "MPxImagePlane"; }
MStatus MPxImagePlane::loadImageMap(const MString& fileName, int frame, MImage& image) {
    if (fileName.length() == 0) return MS::kInvalidParameter;
    std::string name = frameName(fileName.asChar(), frame);
    MStatus status = image.readFromFile(MString(name.c_str()));
    if (status) imageDirty_ = false;
    return status;
}
bool MPxImagePlane::getExactImageFile(const MString& refFileName, MString& actualName) {
    if (refFileName.length() == 0) return false;
    if (!fileExists(refFileName.asChar())) return false;
    actualName = refFileName;
    return true;
}
MString MPxImagePlane::exactImageFile(const MString& refFileName) {
    MString actual;
    return getExactImageFile(refFileName, actual) ? actual : refFileName;
}
void MPxImagePlane::refreshImage() { imageDirty_ = false; }
void MPxImagePlane::setImageDirty() { imageDirty_ = true; }
