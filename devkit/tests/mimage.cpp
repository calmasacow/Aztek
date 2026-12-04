// MImage: creation, bytes and floats, pixels and channels, depth maps, resize/flip/filter, conversion and files.

#include "aztek/kit/all.h"

#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <cmath>
#include <cstdio>
#include <string>
#include <vector>

static bool close(float a, float b) { return std::fabs(a - b) < 1e-2f; }

int main() {
    MImage img;
    assert(!img.haveImage());
    assert(!img.isRGBA());
    assert(MImage::className() == std::string("MImage"));

    assert(img.create(4, 3, 4, MImage::kByte) == MS::kSuccess);
    assert(img.haveImage());
    assert(img.width() == 4 && img.height() == 3 && img.channels() == 4 && img.depth() == 4);
    assert(img.pixelType() == MImage::kByte);
    assert(img.isRGBA() && !img.isGray());
    assert(img.pixels() != NULL && img.channel(0) != NULL && img.channel(4) == NULL);
    assert(img.pixel(1, 1) != NULL);

    std::vector<unsigned char> bytes(4 * 3 * 4);
    for (size_t i = 0; i < bytes.size(); ++i) bytes[i] = static_cast<unsigned char>(i * 5 % 256);
    img.setPixels(&bytes[0], 4, 3);
    for (unsigned int c = 0; c < 4; ++c) assert(img.pixels()[c] == bytes[c]);

    unsigned char raw[4] = {1, 2, 3, 4};
    assert(img.setPixel(0, 0, raw) == MS::kSuccess);
    unsigned char got[4] = {0, 0, 0, 0};
    assert(img.getPixel(0, 0, got) == MS::kSuccess);
    for (int i = 0; i < 4; ++i) assert(got[i] == raw[i]);
    float fraw[4] = {0.25f, 0.5f, 0.75f, 1.0f};
    assert(img.setPixel(2, 2, fraw) == MS::kSuccess);
    float fgot[4] = {0, 0, 0, 0};
    assert(img.getPixel(2, 2, fgot) == MS::kSuccess);
    assert(close(fgot[0], 0.25f) && close(fgot[2], 0.75f));
    MColor color;
    assert(img.getPixel(2, 2, color) == MS::kSuccess);
    assert(close(color.g, 0.5f));

    MImage flipped = img;
    flipped.verticalFlip();
    unsigned char before[4], after[4];
    img.getPixel(0, 0, before);
    flipped.getPixel(0, 2, after);
    for (int i = 0; i < 4; ++i) assert(before[i] == after[i]);

    assert(img.resize(2, 2, false) == MS::kSuccess);
    assert(img.width() == 2 && img.height() == 2);
    assert(img.resize(8, 8, true) == MS::kSuccess);
    assert(img.width() == 8 && img.height() == 8);

    MImage gray;
    assert(gray.create(2, 2, 1, MImage::kByte) == MS::kSuccess);
    assert(gray.isGray() && !gray.isRGBA());

    MImage floats;
    assert(floats.create(3, 2, 4, MImage::kFloat) == MS::kSuccess);
    std::vector<float> fp(3 * 2 * 4, 0.5f);
    floats.setFloatPixels(&fp[0], 3, 2, 4);
    assert(floats.floatPixels() != NULL && floats.floatChannel(1) != NULL);
    assert(floats.floatPixel(1, 1) != NULL);
    assert(floats.convertPixelFormat(MImage::kByte, 1.0, 0.0) == MS::kSuccess);
    assert(floats.pixelType() == MImage::kByte);
    assert(floats.pixels()[0] == 128);
    assert(floats.convertPixelFormat(MImage::kFloat, 1.0, 0.0) == MS::kSuccess);
    assert(close(floats.floatPixels()[0], 128.0f / 255.0f));

    std::vector<float> depth(2 * 2);
    depth[0] = -1.0f; depth[1] = 0.25f; depth[2] = 0.5f; depth[3] = 2.0f;
    assert(img.setDepthMap(&depth[0], 2, 2) == MS::kSuccess);
    assert(img.haveDepth());
    unsigned int dw = 0, dh = 0;
    assert(img.getDepthMapSize(dw, dh) == MS::kSuccess && dw == 2 && dh == 2);
    float dmin = 0, dmax = 0;
    assert(img.getDepthMapRange(dmin, dmax) == MS::kSuccess);
    assert(close(dmin, -1.0f) && close(dmax, 2.0f));
    assert(img.depthMap() != NULL);
    MFloatArray arr;
    arr.append(-2.0f); arr.append(0.0f); arr.append(1.0f); arr.append(3.0f);
    assert(img.setDepthMap(arr, 2, 2) == MS::kSuccess);

    const char* ppm = "/tmp/aztek_mimage.ppm";
    const char* iff = "/tmp/aztek_mimage.iff";
    std::remove(ppm);
    std::remove(iff);
    MImage empty;
    assert(empty.writeToFile(ppm, MImage::kPngString) != MS::kSuccess);
    MImage ppmImage;
    assert(ppmImage.create(3, 2, 3, MImage::kByte) == MS::kSuccess);
    unsigned char* p = ppmImage.pixels();
    for (int i = 0; i < 3 * 2 * 3; ++i) p[i] = static_cast<unsigned char>(i * 7);
    assert(ppmImage.writeToFile(ppm, "ppm") == MS::kSuccess);
    MImage ppmRead;
    assert(ppmRead.readFromFile(ppm, MImage::kByte) == MS::kSuccess);
    assert(ppmRead.width() == 3 && ppmRead.height() == 2 && ppmRead.channels() == 3);
    assert(ppmRead.pixels()[0] == ppmImage.pixels()[0]);

    MImage deep;
    assert(deep.create(2, 1, 2, MImage::kFloat) == MS::kSuccess);
    deep.floatPixels()[0] = 0.1f; deep.floatPixels()[1] = 0.2f;
    float dd[2] = {1.0f, 2.0f};
    assert(deep.setDepthMap(dd, 2, 1) == MS::kSuccess);
    assert(deep.writeToFileWithDepth(iff, "iff", true) == MS::kSuccess);
    MImage deepRead;
    assert(deepRead.readFromFile(iff, MImage::kFloat) == MS::kSuccess);
    assert(deepRead.width() == 2 && deepRead.height() == 1 && deepRead.channels() == 2);
    assert(close(deepRead.floatPixels()[0], 0.1f));
    assert(deepRead.haveDepth());
    assert(deepRead.readDepthMap(iff) == MS::kSuccess);
    assert(close(deepRead.depthMap()[1], 2.0f));

    MImage bump;
    assert(bump.create(3, 3, 1, MImage::kFloat) == MS::kSuccess);
    for (int i = 0; i < 9; ++i) bump.floatPixels()[i] = static_cast<float>(i) / 9.0f;
    assert(MImage::filterExists(MImage::kHeightFieldBumpFormat, MImage::kNormalMapBumpFormat));
    assert(bump.filter(MImage::kHeightFieldBumpFormat, MImage::kNormalMapBumpFormat) == MS::kSuccess);
    assert(bump.channels() == 3);
    assert(!MImage::filterExists(MImage::kNormalMapBumpFormat, MImage::kHeightFieldBumpFormat));

    assert(MImage::formatFromPath("thing.PNG") == MString("png"));
    assert(MImage::formatFromPath("thing") == MString("iff"));
    MImage tex;
    assert(tex.readFromTextureNode(MObject::kNullObj) != MS::kSuccess);
    assert(tex.release() == MS::kSuccess && !tex.haveImage());

    std::remove(ppm);
    std::remove(iff);
    return 0;
}
