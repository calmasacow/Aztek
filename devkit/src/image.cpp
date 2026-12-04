// MImage: an image in memory, byte or float, with color channels, an optional depth map and the file helpers. Written
// from the public API reference for Aztek; the kit stores pixels in its own arrays and reads and writes a portable
// format for the extensions the host does not decode.

#include "aztek/kit/all.h"

#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstring>
#include <fstream>
#include <limits>
#include <sstream>
#include <string>
#include <cstdio>

const char* MImage::kIffStringDefault = "iff";
const char* MImage::kIffString = "iff";
const char* MImage::kJpegString = "jpg";
const char* MImage::kPngString = "png";
const char* MImage::kTiffString = "tif";
const char* MImage::kTgaString = "tga";
const char* MImage::kBmpString = "bmp";
const char* MImage::kDdsString = "dds";
const char* MImage::kHdrString = "hdr";
const char* MImage::kNullString = "null";

namespace {
std::string lowerExt(const MString& path) {
    const std::string s = path.str();
    const size_t dot = s.find_last_of('.');
    if (dot == std::string::npos || dot + 1 >= s.size()) return "iff";
    std::string e = s.substr(dot + 1);
    for (size_t i = 0; i < e.size(); ++i) e[i] = static_cast<char>(std::tolower(static_cast<unsigned char>(e[i])));
    return e;
}

bool isPpm(const std::string& ext) { return ext == "ppm" || ext == "pnm" || ext == "pgm"; }

unsigned char clampByte(double v) {
    if (v <= 0.0) return 0;
    if (v >= 255.0) return 255;
    return static_cast<unsigned char>(v + 0.5);
}

float clampFloat(double v) { return static_cast<float>(std::max(0.0, std::min(1.0, v))); }

void putU32(std::ostream& o, unsigned int v) {
    const char b[4] = { static_cast<char>(v & 0xff), static_cast<char>((v >> 8) & 0xff),
                        static_cast<char>((v >> 16) & 0xff), static_cast<char>((v >> 24) & 0xff) };
    o.write(b, 4);
}
unsigned int getU32(std::istream& i) {
    unsigned char b[4] = {0,0,0,0};
    i.read(reinterpret_cast<char*>(b), 4);
    return static_cast<unsigned int>(b[0]) | (static_cast<unsigned int>(b[1]) << 8) |
           (static_cast<unsigned int>(b[2]) << 16) | (static_cast<unsigned int>(b[3]) << 24);
}
void putF32(std::ostream& o, float v) {
    unsigned int u = 0;
    std::memcpy(&u, &v, sizeof(u));
    putU32(o, u);
}
float getF32(std::istream& i) {
    const unsigned int u = getU32(i);
    float v = 0;
    std::memcpy(&v, &u, sizeof(v));
    return v;
}
} // namespace

MImageFileInfo::MImageFileInfo()
    : width_(0), height_(0), channels_(0), images_(1), pixelType_(MImage::kUnknown), imageType_(kImageTypeUnknown),
      hardwareType_(kHwTextureUnknown), alpha_(false), mipMaps_(false) {}
void MImageFileInfo::width(unsigned int value) { width_ = value; }
void MImageFileInfo::height(unsigned int value) { height_ = value; }
void MImageFileInfo::channels(unsigned int value) { channels_ = value; }
void MImageFileInfo::numberOfImages(unsigned int value) { images_ = value; }
void MImageFileInfo::pixelType(MImage::MPixelType value) { pixelType_ = value; }
void MImageFileInfo::imageType(MImageType value) { imageType_ = value; }
void MImageFileInfo::hardwareType(MHwTextureType value) { hardwareType_ = value; }
void MImageFileInfo::hasAlpha(bool value) { alpha_ = value; }
void MImageFileInfo::hasMipMaps(bool value) { mipMaps_ = value; }
unsigned int MImageFileInfo::width() const { return width_; }
unsigned int MImageFileInfo::height() const { return height_; }
unsigned int MImageFileInfo::channels() const { return channels_; }
unsigned int MImageFileInfo::numberOfImages() const { return images_; }
MImage::MPixelType MImageFileInfo::pixelType() const { return pixelType_; }
MImageFileInfo::MImageType MImageFileInfo::imageType() const { return imageType_; }
MImageFileInfo::MHwTextureType MImageFileInfo::hardwareType() const { return hardwareType_; }
bool MImageFileInfo::hasAlpha() const { return alpha_; }
bool MImageFileInfo::hasMipMaps() const { return mipMaps_; }

MImage::MImage() : width_(0), height_(0), channels_(0), type_(kByte), rgba_(false),
    depthWidth_(0), depthHeight_(0), depthMin_(0), depthMax_(0) {}

MImage::MImage(const MImage& o) : width_(o.width_), height_(o.height_), channels_(o.channels_), type_(o.type_),
    rgba_(o.rgba_), bytes_(o.bytes_), floats_(o.floats_), depth_(o.depth_), depthWidth_(o.depthWidth_),
    depthHeight_(o.depthHeight_), depthMin_(o.depthMin_), depthMax_(o.depthMax_) {}

MImage& MImage::operator=(const MImage& o) {
    if (this != &o) {
        width_ = o.width_; height_ = o.height_; channels_ = o.channels_; type_ = o.type_; rgba_ = o.rgba_;
        bytes_ = o.bytes_; floats_ = o.floats_; depth_ = o.depth_; depthWidth_ = o.depthWidth_;
        depthHeight_ = o.depthHeight_; depthMin_ = o.depthMin_; depthMax_ = o.depthMax_;
    }
    return *this;
}

MImage::~MImage() {}

void MImage::clearPixels() {
    bytes_.clear();
    floats_.clear();
    width_ = height_ = channels_ = 0;
    rgba_ = false;
}

void MImage::computeDepthRange() {
    depthMin_ = depthMax_ = 0;
    if (depth_.empty()) return;
    depthMin_ = depthMax_ = depth_[0];
    for (size_t i = 1; i < depth_.size(); ++i) {
        depthMin_ = std::min(depthMin_, depth_[i]);
        depthMax_ = std::max(depthMax_, depth_[i]);
    }
}

size_t MImage::index(unsigned int x, unsigned int y, unsigned int c) const {
    return (static_cast<size_t>(y) * width_ + x) * channels_ + c;
}

bool MImage::validPixel(unsigned int x, unsigned int y) const {
    return width_ > 0 && height_ > 0 && x < width_ && y < height_ && channels_ > 0;
}

MStatus MImage::create(unsigned int width, unsigned int height, unsigned int channels, MPixelType type) {
    if (width == 0 || height == 0 || channels == 0 || channels > 4 || type == kUnknown)
        return MStatus(MS::kInvalidParameter);
    width_ = width;
    height_ = height;
    channels_ = channels;
    type_ = type;
    rgba_ = (channels == 4);
    if (type == kByte) {
        bytes_.assign(static_cast<size_t>(width) * height * channels, 0);
        floats_.clear();
    } else {
        floats_.assign(static_cast<size_t>(width) * height * channels, 0.0f);
        bytes_.clear();
    }
    return MStatus(MS::kSuccess);
}

bool MImage::haveImage() const {
    return width_ > 0 && height_ > 0 && channels_ > 0 &&
        ((type_ == kByte && !bytes_.empty()) || (type_ == kFloat && !floats_.empty()));
}
bool MImage::isRGBA() const { return rgba_ && channels_ >= 4; }
bool MImage::isGray() const { return channels_ <= 2; }
bool MImage::haveDepth() const { return !depth_.empty() && depthWidth_ > 0 && depthHeight_ > 0; }
unsigned int MImage::width() const { return width_; }
unsigned int MImage::height() const { return height_; }
unsigned int MImage::channels() const { return channels_; }
unsigned int MImage::depth() const { return channels_; }
MImage::MPixelType MImage::pixelType() const { return type_; }

MStatus MImage::getSize(unsigned int& w, unsigned int& h) const {
    w = width_;
    h = height_;
    return haveImage() ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

unsigned char* MImage::pixels() const {
    return const_cast<unsigned char*>(bytes_.empty() ? NULL : &bytes_[0]);
}
float* MImage::floatPixels() const {
    return const_cast<float*>(floats_.empty() ? NULL : &floats_[0]);
}
unsigned char* MImage::channel(unsigned int c) const {
    if (c >= channels_ || type_ != kByte || bytes_.empty()) return NULL;
    return const_cast<unsigned char*>(&bytes_[c]);
}
float* MImage::floatChannel(unsigned int c) const {
    if (c >= channels_ || type_ != kFloat || floats_.empty()) return NULL;
    return const_cast<float*>(&floats_[c]);
}
unsigned char* MImage::pixel(unsigned int x, unsigned int y) const {
    if (!validPixel(x, y) || type_ != kByte || bytes_.empty()) return NULL;
    return const_cast<unsigned char*>(&bytes_[index(x, y, 0)]);
}
float* MImage::floatPixel(unsigned int x, unsigned int y) const {
    if (!validPixel(x, y) || type_ != kFloat || floats_.empty()) return NULL;
    return const_cast<float*>(&floats_[index(x, y, 0)]);
}

MStatus MImage::getPixel(unsigned int x, unsigned int y, unsigned char rgba[4]) const {
    if (!validPixel(x, y) || !rgba) return MStatus(MS::kInvalidParameter);
    for (unsigned int c = 0; c < 4; ++c) {
        if (c >= channels_) rgba[c] = (c == 3 ? 255 : 0);
        else if (type_ == kByte) rgba[c] = bytes_[index(x, y, c)];
        else rgba[c] = clampByte(floats_[index(x, y, c)] * 255.0f);
    }
    return MStatus(MS::kSuccess);
}

MStatus MImage::getPixel(unsigned int x, unsigned int y, float rgba[4]) const {
    if (!validPixel(x, y) || !rgba) return MStatus(MS::kInvalidParameter);
    for (unsigned int c = 0; c < 4; ++c) {
        if (c >= channels_) rgba[c] = (c == 3 ? 1.0f : 0.0f);
        else if (type_ == kFloat) rgba[c] = floats_[index(x, y, c)];
        else rgba[c] = bytes_[index(x, y, c)] / 255.0f;
    }
    return MStatus(MS::kSuccess);
}

MStatus MImage::getPixel(unsigned int x, unsigned int y, MColor& color) const {
    float rgba[4];
    MStatus st = getPixel(x, y, rgba);
    if (st == MS::kSuccess) {
        color.r = rgba[0]; color.g = rgba[1]; color.b = rgba[2]; color.a = rgba[3];
    }
    return st;
}

MStatus MImage::setPixel(unsigned int x, unsigned int y, const unsigned char rgba[4]) {
    if (!validPixel(x, y) || !rgba) return MStatus(MS::kInvalidParameter);
    for (unsigned int c = 0; c < channels_; ++c) {
        if (type_ == kByte) bytes_[index(x, y, c)] = rgba[c];
        else floats_[index(x, y, c)] = rgba[c] / 255.0f;
    }
    return MStatus(MS::kSuccess);
}

MStatus MImage::setPixel(unsigned int x, unsigned int y, const float rgba[4]) {
    if (!validPixel(x, y) || !rgba) return MStatus(MS::kInvalidParameter);
    for (unsigned int c = 0; c < channels_; ++c) {
        if (type_ == kFloat) floats_[index(x, y, c)] = rgba[c];
        else bytes_[index(x, y, c)] = clampByte(rgba[c] * 255.0f);
    }
    return MStatus(MS::kSuccess);
}

MStatus MImage::setPixel(unsigned int x, unsigned int y, const MColor& color) {
    const float rgba[4] = { color.r, color.g, color.b, color.a };
    return setPixel(x, y, rgba);
}

void MImage::setPixels(unsigned char* pixels, unsigned int width, unsigned int height) {
    if (!pixels || width == 0 || height == 0) return;
    if (channels_ == 0) channels_ = 4;
    width_ = width;
    height_ = height;
    type_ = kByte;
    rgba_ = (channels_ == 4);
    bytes_.assign(pixels, pixels + static_cast<size_t>(width) * height * channels_);
    floats_.clear();
}

void MImage::setFloatPixels(float* pixels, unsigned int width, unsigned int height, unsigned int channels) {
    if (!pixels || width == 0 || height == 0 || channels == 0 || channels > 4) return;
    width_ = width;
    height_ = height;
    channels_ = channels;
    type_ = kFloat;
    rgba_ = (channels == 4);
    floats_.assign(pixels, pixels + static_cast<size_t>(width) * height * channels);
    bytes_.clear();
}

MStatus MImage::getDepthMapSize(unsigned int& w, unsigned int& h) const {
    if (!haveDepth()) return MStatus(MS::kFailure);
    w = depthWidth_;
    h = depthHeight_;
    return MStatus(MS::kSuccess);
}

MStatus MImage::getDepthMapRange(float& minValue, float& maxValue) const {
    if (!haveDepth()) return MStatus(MS::kFailure);
    minValue = depthMin_;
    maxValue = depthMax_;
    return MStatus(MS::kSuccess);
}

MStatus MImage::setDepthMap(float* depth, unsigned int width, unsigned int height) {
    if (!depth || width == 0 || height == 0) return MStatus(MS::kInvalidParameter);
    depthWidth_ = width;
    depthHeight_ = height;
    depth_.assign(depth, depth + static_cast<size_t>(width) * height);
    computeDepthRange();
    return MStatus(MS::kSuccess);
}

MStatus MImage::setDepthMap(const MFloatArray& depth, unsigned int width, unsigned int height) {
    if (width == 0 || height == 0 || depth.length() < static_cast<unsigned int>(width) * height)
        return MStatus(MS::kInvalidParameter);
    depthWidth_ = width;
    depthHeight_ = height;
    depth_.assign(depth.begin(), depth.end());
    computeDepthRange();
    return MStatus(MS::kSuccess);
}

float* MImage::depthMap(MStatus* ReturnStatus) const {
    if (!haveDepth()) {
        if (ReturnStatus) *ReturnStatus = MStatus(MS::kFailure);
        return NULL;
    }
    if (ReturnStatus) *ReturnStatus = MStatus(MS::kSuccess);
    return const_cast<float*>(&depth_[0]);
}

// ---------------------------------------------------------------------------------------------------------------------
// Image files

MString MImage::formatFromPath(const MString& pathname) {
    return MString(lowerExt(pathname).c_str());
}

MStatus MImage::read(const MString& pathname, MPixelType type) {
    return readFromFile(MString(pathname), type);
}

MStatus MImage::write(const MString& pathname, const MString& outputFormat) const {
    return writeToFile(MString(pathname), MString(outputFormat));
}

MStatus MImage::readFromFile(MString pathname, MPixelType requested) {
    if (pathname.length() == 0) return MStatus(MS::kInvalidParameter);
    std::ifstream in(pathname.asChar(), std::ios::binary);
    if (!in) return MStatus(MS::kNotFound);
    const std::string ext = lowerExt(pathname);
    char first[2] = {0, 0};
    in.read(first, 2);
    in.seekg(0);
    MImage loaded;
    if (first[0] == 'P' && (first[1] == '5' || first[1] == '6')) {
        std::string magic;
        unsigned int w = 0, h = 0, maxv = 255;
        in >> magic >> w >> h >> maxv;
        in.get();
        if (w == 0 || h == 0) return MStatus(MS::kFailure);
        const unsigned int ch = (magic == "P6") ? 3 : 1;
        if (loaded.create(w, h, ch, kByte) != MS::kSuccess) return MStatus(MS::kFailure);
        std::vector<unsigned char> data(static_cast<size_t>(w) * h * ch);
        in.read(reinterpret_cast<char*>(&data[0]), static_cast<std::streamsize>(data.size()));
        if (!in) return MStatus(MS::kFailure);
        if (maxv != 255) {
            for (size_t i = 0; i < data.size(); ++i)
                data[i] = clampByte(static_cast<double>(data[i]) * 255.0 / maxv);
        }
        for (unsigned int y = 0; y < h; ++y)
            for (unsigned int x = 0; x < w; ++x)
                for (unsigned int c = 0; c < ch; ++c)
                    loaded.bytes_[loaded.index(x, y, c)] = data[(static_cast<size_t>(y) * w + x) * ch + c];
    } else if (first[0] == 'A' && first[1] == 'Z') {
        char magic[5] = {0,0,0,0,0};
        in.read(magic, 5);
        if (std::string(magic, 5) != "AZIM1") return MStatus(MS::kFailure);
        in.get();
        unsigned int w = 0, h = 0, ch = 0, ty = 0, hasDepth = 0, dw = 0, dh = 0;
        float dmin = 0, dmax = 0;
        in >> w >> h >> ch >> ty >> hasDepth >> dw >> dh >> dmin >> dmax;
        in.get();
        if (w == 0 || h == 0 || ch == 0 || ch > 4) return MStatus(MS::kFailure);
        if (loaded.create(w, h, ch, ty == 2 ? kFloat : kByte) != MS::kSuccess) return MStatus(MS::kFailure);
        if (ty == 2) {
            in.read(reinterpret_cast<char*>(&loaded.floats_[0]), static_cast<std::streamsize>(loaded.floats_.size() * sizeof(float)));
        } else {
            in.read(reinterpret_cast<char*>(&loaded.bytes_[0]), static_cast<std::streamsize>(loaded.bytes_.size()));
        }
        if (!in) return MStatus(MS::kFailure);
        if (hasDepth && dw > 0 && dh > 0) {
            loaded.depth_.resize(static_cast<size_t>(dw) * dh);
            in.read(reinterpret_cast<char*>(&loaded.depth_[0]), static_cast<std::streamsize>(loaded.depth_.size() * sizeof(float)));
            loaded.depthWidth_ = dw;
            loaded.depthHeight_ = dh;
            loaded.computeDepthRange();
        }
    } else {
        return MStatus(MS::kFailure);
    }
    if (requested == kFloat && loaded.type_ == kByte)
        loaded.convertPixelFormat(kFloat, 1.0, 0.0);
    else if (requested == kByte && loaded.type_ == kFloat)
        loaded.convertPixelFormat(kByte, 1.0, 0.0);
    *this = loaded;
    (void)ext;
    return MStatus(MS::kSuccess);
}

MStatus MImage::readFromTextureNode(const MObject& fileTextureObject, MPixelType type) {
    if (fileTextureObject.isNull()) return MStatus(MS::kInvalidParameter);
    MFnDependencyNode fn(fileTextureObject);
    MStatus st;
    MPlug plug = fn.findPlug(MString("fileTextureName"), &st);
    if (st != MS::kSuccess || plug.isNull()) {
        plug = fn.findPlug(MString("imageName"), &st);
        if (st != MS::kSuccess || plug.isNull()) return MStatus(MS::kFailure);
    }
    MString path = plug.asString(&st);
    if (st != MS::kSuccess || path.length() == 0) return MStatus(MS::kFailure);
    return readFromFile(path, type);
}

MStatus MImage::writeToFile(MString pathname, MString outputFormat) const {
    return writeToFileWithDepth(pathname, outputFormat, false);
}

MStatus MImage::writeToFileWithDepth(MString pathname, MString outputFormat, bool writeDepth) const {
    if (pathname.length() == 0 || !haveImage()) return MStatus(MS::kInvalidParameter);
    std::string ext = lowerExt(pathname);
    if (outputFormat.length() > 0 && outputFormat != kIffStringDefault)
        ext = outputFormat.str();
    for (size_t i = 0; i < ext.size(); ++i) ext[i] = static_cast<char>(std::tolower(static_cast<unsigned char>(ext[i])));
    std::ofstream out(pathname.asChar(), std::ios::binary);
    if (!out) return MStatus(MS::kFailure);
    if (isPpm(ext) && !writeDepth && !haveDepth()) {
        const bool color = channels_ >= 3;
        out << (color ? "P6" : "P5") << "\n" << width_ << " " << height_ << "\n255\n";
        std::vector<unsigned char> row(static_cast<size_t>(width_) * (color ? 3 : 1));
        for (unsigned int y = 0; y < height_; ++y) {
            for (unsigned int x = 0; x < width_; ++x) {
                if (type_ == kByte) {
                    for (unsigned int c = 0; c < (color ? 3u : 1u); ++c)
                        row[static_cast<size_t>(x) * (color ? 3 : 1) + c] = bytes_[index(x, y, c)];
                } else {
                    for (unsigned int c = 0; c < (color ? 3u : 1u); ++c)
                        row[static_cast<size_t>(x) * (color ? 3 : 1) + c] = clampByte(floats_[index(x, y, c)] * 255.0f);
                }
            }
            out.write(reinterpret_cast<const char*>(&row[0]), static_cast<std::streamsize>(row.size()));
        }
    } else {
        out.write("AZIM1", 5);
        out.put('\n');
        out << width_ << " " << height_ << " " << channels_ << " " << (type_ == kFloat ? 2 : 1) << " "
            << (writeDepth && haveDepth() ? 1 : 0) << " " << (writeDepth ? depthWidth_ : 0) << " "
            << (writeDepth ? depthHeight_ : 0) << " " << depthMin_ << " " << depthMax_ << "\n";
        if (type_ == kFloat)
            out.write(reinterpret_cast<const char*>(&floats_[0]), static_cast<std::streamsize>(floats_.size() * sizeof(float)));
        else
            out.write(reinterpret_cast<const char*>(&bytes_[0]), static_cast<std::streamsize>(bytes_.size()));
        if (writeDepth && haveDepth())
            out.write(reinterpret_cast<const char*>(&depth_[0]), static_cast<std::streamsize>(depth_.size() * sizeof(float)));
    }
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MImage::readDepthMap(MString pathname) {
    MImage temp;
    MStatus st = temp.readFromFile(pathname, kFloat);
    if (st != MS::kSuccess) return st;
    if (temp.haveDepth()) {
        depth_ = temp.depth_;
        depthWidth_ = temp.depthWidth_;
        depthHeight_ = temp.depthHeight_;
        computeDepthRange();
        return MStatus(MS::kSuccess);
    }
    if (temp.channels_ >= 1) {
        depthWidth_ = temp.width_;
        depthHeight_ = temp.height_;
        depth_.resize(static_cast<size_t>(temp.width_) * temp.height_);
        for (unsigned int y = 0; y < temp.height_; ++y)
            for (unsigned int x = 0; x < temp.width_; ++x) {
                float v = 0;
                if (temp.type_ == kFloat) v = temp.floats_[temp.index(x, y, 0)];
                else v = temp.bytes_[temp.index(x, y, 0)] / 255.0f;
                depth_[static_cast<size_t>(y) * temp.width_ + x] = v;
            }
        computeDepthRange();
        return MStatus(MS::kSuccess);
    }
    return MStatus(MS::kFailure);
}

// ---------------------------------------------------------------------------------------------------------------------
// Transformations and filters

MStatus MImage::resize(int width, int height, bool preserveAspectRatio) {
    if (width <= 0 || height <= 0 || !haveImage()) return MStatus(MS::kInvalidParameter);
    unsigned int tw = static_cast<unsigned int>(width);
    unsigned int th = static_cast<unsigned int>(height);
    if (preserveAspectRatio) {
        const double sx = static_cast<double>(width) / width_;
        const double sy = static_cast<double>(height) / height_;
        const double s = std::min(sx, sy);
        tw = std::max(1u, static_cast<unsigned int>(std::floor(width_ * s + 0.5)));
        th = std::max(1u, static_cast<unsigned int>(std::floor(height_ * s + 0.5)));
    }
    MImage out;
    if (out.create(tw, th, channels_, type_) != MS::kSuccess) return MStatus(MS::kFailure);
    for (unsigned int y = 0; y < th; ++y)
        for (unsigned int x = 0; x < tw; ++x) {
            const unsigned int sx = std::min(width_ - 1, static_cast<unsigned int>(static_cast<double>(x) * width_ / tw));
            const unsigned int sy = std::min(height_ - 1, static_cast<unsigned int>(static_cast<double>(y) * height_ / th));
            for (unsigned int c = 0; c < channels_; ++c) {
                if (type_ == kByte) out.bytes_[out.index(x, y, c)] = bytes_[index(sx, sy, c)];
                else out.floats_[out.index(x, y, c)] = floats_[index(sx, sy, c)];
            }
        }
    width_ = out.width_; height_ = out.height_; bytes_ = out.bytes_; floats_ = out.floats_;
    return MStatus(MS::kSuccess);
}

MStatus MImage::filter(MImageFilterFormat sourceFormat, MImageFilterFormat targetFormat, double scale, double offset) {
    if (sourceFormat == kNoFormat || targetFormat == kNoFormat) return MStatus(MS::kSuccess);
    if (sourceFormat == targetFormat) return MStatus(MS::kSuccess);
    if (!(sourceFormat == kHeightFieldBumpFormat && targetFormat == kNormalMapBumpFormat))
        return MStatus(MS::kFailure);
    if (!haveImage()) return MStatus(MS::kFailure);
    MImage out;
    if (out.create(width_, height_, 3, kFloat) != MS::kSuccess) return MStatus(MS::kFailure);
    for (unsigned int y = 0; y < height_; ++y) {
        for (unsigned int x = 0; x < width_; ++x) {
            const unsigned int xl = x == 0 ? 0 : x - 1;
            const unsigned int xr = std::min(width_ - 1, x + 1);
            const unsigned int yu = y == 0 ? 0 : y - 1;
            const unsigned int yd = std::min(height_ - 1, y + 1);
            const float l = (type_ == kFloat ? floats_[index(xl, y, 0)] : bytes_[index(xl, y, 0)] / 255.0f);
            const float r = (type_ == kFloat ? floats_[index(xr, y, 0)] : bytes_[index(xr, y, 0)] / 255.0f);
            const float u = (type_ == kFloat ? floats_[index(x, yu, 0)] : bytes_[index(x, yu, 0)] / 255.0f);
            const float d = (type_ == kFloat ? floats_[index(x, yd, 0)] : bytes_[index(x, yd, 0)] / 255.0f);
            float nx = (l - r) * static_cast<float>(scale);
            float ny = (u - d) * static_cast<float>(scale);
            float nz = 1.0f;
            const float len = std::sqrt(nx * nx + ny * ny + nz * nz);
            if (len > 1e-8f) { nx /= len; ny /= len; nz /= len; }
            out.floats_[out.index(x, y, 0)] = clampFloat(nx * 0.5 + 0.5 + offset);
            out.floats_[out.index(x, y, 1)] = clampFloat(ny * 0.5 + 0.5 + offset);
            out.floats_[out.index(x, y, 2)] = clampFloat(nz * 0.5 + 0.5 + offset);
        }
    }
    *this = out;
    return MStatus(MS::kSuccess);
}

MStatus MImage::convertPixelFormat(MPixelType requested, double scale, double offset) {
    if (!haveImage() || requested == kUnknown) return MStatus(MS::kInvalidParameter);
    if (requested == type_) return MStatus(MS::kSuccess);
    const size_t n = static_cast<size_t>(width_) * height_ * channels_;
    if (requested == kFloat) {
        floats_.resize(n);
        for (size_t i = 0; i < n; ++i)
            floats_[i] = static_cast<float>(bytes_[i] / 255.0 * scale + offset);
        bytes_.clear();
    } else {
        bytes_.resize(n);
        for (size_t i = 0; i < n; ++i)
            bytes_[i] = clampByte((floats_[i] * scale + offset) * 255.0);
        floats_.clear();
    }
    type_ = requested;
    return MStatus(MS::kSuccess);
}

void MImage::verticalFlip() {
    if (!haveImage()) return;
    for (unsigned int y = 0; y < height_ / 2; ++y) {
        const unsigned int other = height_ - 1 - y;
        for (unsigned int x = 0; x < width_; ++x)
            for (unsigned int c = 0; c < channels_; ++c) {
                if (type_ == kByte) std::swap(bytes_[index(x, y, c)], bytes_[index(x, other, c)]);
                else std::swap(floats_[index(x, y, c)], floats_[index(x, other, c)]);
            }
    }
}

void MImage::setRGBA(bool rgbaFormat) {
    const unsigned int wanted = rgbaFormat ? 4u : 3u;
    rgba_ = rgbaFormat;
    if (!haveImage() || channels_ == wanted) {
        if (channels_ > 0) channels_ = wanted;
        return;
    }
    const unsigned int oldChannels = channels_;
    channels_ = wanted;
    const size_t n = static_cast<size_t>(width_) * height_ * channels_;
    if (type_ == kByte) {
        std::vector<unsigned char> out(n, 0);
        for (unsigned int y = 0; y < height_; ++y)
            for (unsigned int x = 0; x < width_; ++x)
                for (unsigned int c = 0; c < channels_; ++c) {
                    const unsigned int from = c < oldChannels ? c : oldChannels - 1;
                    out[index(x, y, c)] = bytes_[static_cast<size_t>(y) * width_ * oldChannels + static_cast<size_t>(x) * oldChannels + from];
                }
        bytes_.swap(out);
    } else {
        std::vector<float> out(n, 0.0f);
        for (unsigned int y = 0; y < height_; ++y)
            for (unsigned int x = 0; x < width_; ++x)
                for (unsigned int c = 0; c < channels_; ++c) {
                    const unsigned int from = c < oldChannels ? c : oldChannels - 1;
                    out[index(x, y, c)] = floats_[static_cast<size_t>(y) * width_ * oldChannels + static_cast<size_t>(x) * oldChannels + from];
                }
        floats_.swap(out);
    }
}

MStatus MImage::release() {
    clearPixels();
    depth_.clear();
    depthWidth_ = depthHeight_ = 0;
    depthMin_ = depthMax_ = 0;
    return MStatus(MS::kSuccess);
}

bool MImage::filterExists(MImageFilterFormat sourceFormat, MImageFilterFormat targetFormat) {
    if (sourceFormat == kNoFormat || targetFormat == kNoFormat) return true;
    if (sourceFormat == targetFormat) return true;
    return sourceFormat == kHeightFieldBumpFormat && targetFormat == kNormalMapBumpFormat;
}

const char* MImage::className() { return "MImage"; }
