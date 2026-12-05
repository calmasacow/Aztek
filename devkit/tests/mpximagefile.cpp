#include <maya/MPxImageFile.h>
#include <maya/MImage.h>
#include <maya/MImageFileInfo.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Reader : public MPxImageFile {
public:
    int opened;
    Reader() : opened(0) {}
    MStatus open(MString, MImageFileInfo* info) override {
        ++opened;
        if (info) {
            info->width(4);
            info->height(3);
            info->channels(4);
            info->pixelType(MImage::kByte);
            info->hasAlpha(true);
        }
        return MS::kSuccess;
    }
    MStatus load(MImage& image, unsigned int) override { return image.create(4, 3, 4); }
    MStatus close() override { return MS::kSuccess; }
};
}

int main() {
    MImageFileInfo info;
    CHECK(info.width() == 0);
    CHECK(info.height() == 0);
    CHECK(info.channels() == 0);
    CHECK(info.numberOfImages() == 1);
    CHECK(info.pixelType() == MImage::kUnknown);
    CHECK(info.imageType() == MImageFileInfo::kImageTypeUnknown);
    CHECK(info.hardwareType() == MImageFileInfo::kHwTextureUnknown);
    CHECK(!info.hasAlpha());
    CHECK(!info.hasMipMaps());
    info.width(7);
    info.height(9);
    info.channels(3);
    info.numberOfImages(2);
    info.pixelType(MImage::kFloat);
    info.imageType(MImageFileInfo::kImageTypeNormal);
    info.hardwareType(MImageFileInfo::kHwTexture2D);
    info.hasAlpha(true);
    info.hasMipMaps(true);
    CHECK(info.width() == 7 && info.height() == 9 && info.channels() == 3);
    CHECK(info.numberOfImages() == 2);
    CHECK(info.pixelType() == MImage::kFloat);
    CHECK(info.imageType() == MImageFileInfo::kImageTypeNormal);
    CHECK(info.hardwareType() == MImageFileInfo::kHwTexture2D);
    CHECK(info.hasAlpha() && info.hasMipMaps());

    MPxImageFile base;
    CHECK(base.open(MString("image.kit"), &info) == MS::kNotImplemented);
    MImage image;
    CHECK(base.load(image, 0) == MS::kNotImplemented);
    CHECK(base.glLoad(info, 0) == MS::kNotImplemented);
    CHECK(base.close() == MS::kNotImplemented);

    Reader reader;
    CHECK(reader.open(MString("image.kit"), &info) == MS::kSuccess);
    CHECK(reader.opened == 1);
    CHECK(info.width() == 4 && info.height() == 3);
    CHECK(reader.load(image, 0) == MS::kSuccess);
    CHECK(reader.close() == MS::kSuccess);
    return 0;
}
