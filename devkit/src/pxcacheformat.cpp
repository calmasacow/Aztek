// Aztek plug-in kit: MPxCacheFormat, the cache-format proxy. Written for Aztek from the public API reference; see
// docs/openmaya_work/SUBAGENT_RULES.md for the clean-room rules.

#include <aztek/kit/pxnodes.h>

#include <cmath>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

namespace {

void putU32(std::vector<unsigned char>& out, uint32_t value) {
    for (int i = 0; i < 4; ++i) out.push_back((unsigned char)(value >> (8 * i)));
}

void putU64(std::vector<unsigned char>& out, uint64_t value) {
    for (int i = 0; i < 8; ++i) out.push_back((unsigned char)(value >> (8 * i)));
}

void putF32(std::vector<unsigned char>& out, float value) {
    uint32_t bits = 0;
    std::memcpy(&bits, &value, sizeof bits);
    putU32(out, bits);
}

void putF64(std::vector<unsigned char>& out, double value) {
    uint64_t bits = 0;
    std::memcpy(&bits, &value, sizeof bits);
    putU64(out, bits);
}

void putString(std::vector<unsigned char>& out, const std::string& text) {
    putU32(out, (uint32_t)text.size());
    out.insert(out.end(), text.begin(), text.end());
}

bool takeU32(const std::vector<unsigned char>& in, size_t& at, uint32_t& value) {
    if (in.size() - at < 4) return false;
    value = 0;
    for (int i = 0; i < 4; ++i) value |= (uint32_t)in[at + i] << (8 * i);
    at += 4;
    return true;
}

bool takeU64(const std::vector<unsigned char>& in, size_t& at, uint64_t& value) {
    if (in.size() - at < 8) return false;
    value = 0;
    for (int i = 0; i < 8; ++i) value |= (uint64_t)in[at + i] << (8 * i);
    at += 8;
    return true;
}

bool takeF32(const std::vector<unsigned char>& in, size_t& at, float& value) {
    uint32_t bits = 0;
    if (!takeU32(in, at, bits)) return false;
    std::memcpy(&value, &bits, sizeof value);
    return true;
}

bool takeF64(const std::vector<unsigned char>& in, size_t& at, double& value) {
    uint64_t bits = 0;
    if (!takeU64(in, at, bits)) return false;
    std::memcpy(&value, &bits, sizeof value);
    return true;
}

bool takeString(const std::vector<unsigned char>& in, size_t& at, std::string& text) {
    uint32_t length = 0;
    if (!takeU32(in, at, length)) return false;
    if (in.size() - at < length) return false;
    text.assign((const char*)in.data() + at, (size_t)length);
    at += length;
    return true;
}

unsigned elementCount(int tag, const std::vector<unsigned char>& payload, bool& ok) {
    size_t at = 0;
    uint32_t count = 0;
    ok = takeU32(payload, at, count);
    return ok ? (unsigned)count : 0;
}

} // namespace

MPxCacheFormat::MPxCacheFormat() {}

MPxCacheFormat::~MPxCacheFormat() { close(); }

MStatus MPxCacheFormat::open(const MString& fileName, FileAccessMode mode) {
    close();
    fileName_ = fileName.str();
    mode_ = mode;
    data_.clear();
    pos_ = 0;
    open_ = false;
    valid_ = false;
    pendingTag_ = 0;
    pendingArray_.clear();
    pendingCount_ = 0;

    if (!fileName_.empty() && (mode == kRead || mode == kReadWrite)) {
        std::ifstream in(fileName_.c_str(), std::ios::binary);
        if (!in) return MStatus(MS::kFailure);
        data_.assign(std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>());
    }
    if (mode == kReadWrite) pos_ = data_.size();
    open_ = true;
    valid_ = true;
    return MStatus(MS::kSuccess);
}

void MPxCacheFormat::close() {
    if (open_ && mode_ != kRead && !fileName_.empty()) {
        std::ofstream out(fileName_.c_str(), std::ios::binary | std::ios::trunc);
        if (!out) {
            valid_ = false;
        } else if (!data_.empty()) {
            out.write((const char*)data_.data(), (std::streamsize)data_.size());
            if (!out) valid_ = false;
        }
    }
    open_ = false;
    valid_ = false;
    pos_ = 0;
    pendingTag_ = 0;
    pendingArray_.clear();
    pendingCount_ = 0;
}

MStatus MPxCacheFormat::isValid() { return MStatus(open_ && valid_ ? MS::kSuccess : MS::kFailure); }

MStatus MPxCacheFormat::rewind() {
    if (!open_) return MStatus(MS::kFailure);
    pos_ = 0;
    pendingTag_ = 0;
    pendingArray_.clear();
    pendingCount_ = 0;
    return MStatus(MS::kSuccess);
}

MString MPxCacheFormat::extension() { return MString(); }

MStatus MPxCacheFormat::readHeader() {
    std::vector<unsigned char> payload;
    if (!getRecord(kHeaderTag, payload)) return MStatus(MS::kFailure);
    size_t at = 0;
    std::string version;
    double start = 0;
    double end = 0;
    if (!takeString(payload, at, version) || !takeF64(payload, at, start) || !takeF64(payload, at, end)) {
        return MStatus(MS::kFailure);
    }
    headerVersion_ = version;
    headerStart_ = MTime(start, MTime::kSeconds);
    headerEnd_ = MTime(end, MTime::kSeconds);
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::writeHeader(const MString& version, MTime& startTime, MTime& endTime) {
    std::vector<unsigned char> payload;
    putString(payload, version.str());
    putF64(payload, startTime.as(MTime::kSeconds));
    putF64(payload, endTime.as(MTime::kSeconds));
    if (!putRecord(kHeaderTag, payload)) return MStatus(MS::kFailure);
    headerVersion_ = version.str();
    headerStart_ = startTime;
    headerEnd_ = endTime;
    return MStatus(MS::kSuccess);
}

void MPxCacheFormat::beginWriteChunk() {
    if (!putRecord(kBeginChunkTag, std::vector<unsigned char>())) valid_ = false;
}

void MPxCacheFormat::endWriteChunk() {
    if (!putRecord(kEndChunkTag, std::vector<unsigned char>())) valid_ = false;
}

MStatus MPxCacheFormat::beginReadChunk() {
    std::vector<unsigned char> payload;
    if (!getRecord(kBeginChunkTag, payload)) {
        valid_ = false;
        return MStatus(MS::kFailure);
    }
    return MStatus(MS::kSuccess);
}

void MPxCacheFormat::endReadChunk() {
    std::vector<unsigned char> payload;
    if (!getRecord(kEndChunkTag, payload)) valid_ = false;
}

MStatus MPxCacheFormat::writeTime(MTime& time) {
    std::vector<unsigned char> payload;
    putF64(payload, time.as(MTime::kSeconds));
    return MStatus(putRecord(kTimeTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::readTime(MTime& time) {
    std::vector<unsigned char> payload;
    if (!getRecord(kTimeTag, payload)) return MStatus(MS::kFailure);
    size_t at = 0;
    double seconds = 0;
    if (!takeF64(payload, at, seconds)) return MStatus(MS::kFailure);
    time = MTime(seconds, MTime::kSeconds);
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::findTime(MTime& time, MTime& foundTime) {
    if (!open_) return MStatus(MS::kFailure);
    size_t saved = pos_;
    pos_ = 0;
    const double wanted = time.as(MTime::kSeconds);
    bool found = false;
    double best = 0;
    MTime bestTime;
    size_t bestPosition = 0;
    std::vector<unsigned char> payload;
    unsigned char tag = 0;
    while (nextRecord(tag, payload)) {
        if (tag != kTimeTag) continue;
        size_t at = 0;
        double seconds = 0;
        if (!takeF64(payload, at, seconds)) break;
        double distance = std::fabs(seconds - wanted);
        if (!found || distance < best) {
            found = true;
            best = distance;
            bestTime = MTime(seconds, MTime::kSeconds);
            bestPosition = pos_;
        }
    }
    if (found) {
        pos_ = bestPosition;
        foundTime = bestTime;
        return MStatus(MS::kSuccess);
    }
    pos_ = saved;
    return MStatus(MS::kFailure);
}

MStatus MPxCacheFormat::readNextTime(MTime& foundTime) { return readTime(foundTime); }

unsigned MPxCacheFormat::readArraySize() {
    if (pendingTag_ != 0) return pendingCount_;
    size_t saved = pos_;
    std::vector<unsigned char> payload;
    unsigned char tag = 0;
    if (!nextRecord(tag, payload) || !isArrayTag(tag)) {
        pos_ = saved;
        return 0;
    }
    bool ok = false;
    unsigned count = elementCount(tag, payload, ok);
    if (!ok) {
        pos_ = saved;
        return 0;
    }
    pendingTag_ = tag;
    pendingArray_.swap(payload);
    pendingCount_ = count;
    return count;
}

MStatus MPxCacheFormat::writeDoubleArray(const MDoubleArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) putF64(payload, array[i]);
    return MStatus(putRecord(kDoubleArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeFloatArray(const MFloatArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) putF32(payload, array[i]);
    return MStatus(putRecord(kFloatArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeIntArray(const MIntArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) putU32(payload, (uint32_t)array[i]);
    return MStatus(putRecord(kIntArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeDoubleVectorArray(const MVectorArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) {
        putF64(payload, array[i].x);
        putF64(payload, array[i].y);
        putF64(payload, array[i].z);
    }
    return MStatus(putRecord(kDoubleVectorArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeFloatVectorArray(const MFloatVectorArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) {
        putF32(payload, array[i].x);
        putF32(payload, array[i].y);
        putF32(payload, array[i].z);
    }
    return MStatus(putRecord(kFloatVectorArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeInt32(int value) {
    std::vector<unsigned char> payload;
    putU32(payload, (uint32_t)value);
    return MStatus(putRecord(kIntTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::readDoubleArray(MDoubleArray& array, unsigned size) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kDoubleArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kDoubleArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != size) return MStatus(MS::kFailure);
    array.setLength(size);
    for (unsigned i = 0; i < size; ++i) {
        double value = 0;
        if (!takeF64(payload, at, value)) return MStatus(MS::kFailure);
        array[i] = value;
    }
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::readFloatArray(MFloatArray& array, unsigned size) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kFloatArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kFloatArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != size) return MStatus(MS::kFailure);
    array.setLength(size);
    for (unsigned i = 0; i < size; ++i) {
        float value = 0;
        if (!takeF32(payload, at, value)) return MStatus(MS::kFailure);
        array[i] = value;
    }
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::readIntArray(MIntArray& array, unsigned size) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kIntArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kIntArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != size) return MStatus(MS::kFailure);
    array.setLength(size);
    for (unsigned i = 0; i < size; ++i) {
        uint32_t value = 0;
        if (!takeU32(payload, at, value)) return MStatus(MS::kFailure);
        array[i] = (int)value;
    }
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::readDoubleVectorArray(MVectorArray& array, unsigned arraySize) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kDoubleVectorArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kDoubleVectorArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != arraySize) return MStatus(MS::kFailure);
    array.setLength(arraySize);
    for (unsigned i = 0; i < arraySize; ++i) {
        double x = 0, y = 0, z = 0;
        if (!takeF64(payload, at, x) || !takeF64(payload, at, y) || !takeF64(payload, at, z)) {
            return MStatus(MS::kFailure);
        }
        array[i] = MVector(x, y, z);
    }
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::readFloatVectorArray(MFloatVectorArray& array, unsigned arraySize) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kFloatVectorArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kFloatVectorArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != arraySize) return MStatus(MS::kFailure);
    array.setLength(arraySize);
    for (unsigned i = 0; i < arraySize; ++i) {
        float x = 0, y = 0, z = 0;
        if (!takeF32(payload, at, x) || !takeF32(payload, at, y) || !takeF32(payload, at, z)) {
            return MStatus(MS::kFailure);
        }
        array[i] = MFloatVector(x, y, z);
    }
    return MStatus(MS::kSuccess);
}

int MPxCacheFormat::readInt32() {
    std::vector<unsigned char> payload;
    if (!getRecord(kIntTag, payload)) return 0;
    size_t at = 0;
    uint32_t value = 0;
    if (!takeU32(payload, at, value)) return 0;
    return (int)value;
}

MStatus MPxCacheFormat::writeChannelName(const MString& name) {
    std::vector<unsigned char> payload;
    putString(payload, name.str());
    return MStatus(putRecord(kChannelTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::writeString(const MString& value) {
    std::vector<unsigned char> payload;
    putString(payload, value.str());
    return MStatus(putRecord(kStringTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::readString(MString& value) {
    std::vector<unsigned char> payload;
    if (!getRecord(kStringTag, payload)) return MStatus(MS::kFailure);
    size_t at = 0;
    std::string text;
    if (!takeString(payload, at, text)) return MStatus(MS::kFailure);
    value = MString(text);
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::writeStringArray(const MStringArray& array) {
    std::vector<unsigned char> payload;
    putU32(payload, array.length());
    for (unsigned i = 0; i < array.length(); ++i) putString(payload, array[i].str());
    return MStatus(putRecord(kStringArrayTag, payload) ? MS::kSuccess : MS::kFailure);
}

MStatus MPxCacheFormat::readStringArray(MStringArray& array, unsigned size) {
    std::vector<unsigned char> payload;
    if (pendingTag_ == kStringArrayTag) {
        payload.swap(pendingArray_);
        pendingTag_ = 0;
        pendingCount_ = 0;
    } else {
        pendingTag_ = 0;
        pendingArray_.clear();
        pendingCount_ = 0;
        if (!getRecord(kStringArrayTag, payload)) return MStatus(MS::kFailure);
    }
    size_t at = 0;
    uint32_t count = 0;
    if (!takeU32(payload, at, count) || count != size) return MStatus(MS::kFailure);
    array.setLength(size);
    for (unsigned i = 0; i < size; ++i) {
        std::string text;
        if (!takeString(payload, at, text)) return MStatus(MS::kFailure);
        array[i] = MString(text);
    }
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::skip(unsigned int bytes) {
    if (!open_ || (size_t)bytes > data_.size() - pos_) return MStatus(MS::kFailure);
    pos_ += bytes;
    pendingTag_ = 0;
    pendingArray_.clear();
    pendingCount_ = 0;
    return MStatus(MS::kSuccess);
}

MStatus MPxCacheFormat::findChannelName(const MString& name) {
    if (!open_) return MStatus(MS::kFailure);
    size_t saved = pos_;
    pos_ = 0;
    std::vector<unsigned char> payload;
    unsigned char tag = 0;
    while (nextRecord(tag, payload)) {
        if (tag != kChannelTag) continue;
        size_t at = 0;
        std::string found;
        if (!takeString(payload, at, found)) break;
        if (found == name.str()) return MStatus(MS::kSuccess);
    }
    pos_ = saved;
    return MStatus(MS::kFailure);
}

MStatus MPxCacheFormat::readChannelName(MString& name) {
    std::vector<unsigned char> payload;
    if (!getRecord(kChannelTag, payload)) return MStatus(MS::kFailure);
    size_t at = 0;
    std::string text;
    if (!takeString(payload, at, text)) return MStatus(MS::kFailure);
    name = MString(text);
    return MStatus(MS::kSuccess);
}

bool MPxCacheFormat::handlesDescription() { return false; }

MStatus MPxCacheFormat::readDescription(MCacheFormatDescription&, const MString&, const MString&) {
    return MStatus(MS::kFailure);
}

MStatus MPxCacheFormat::writeDescription(const MCacheFormatDescription&, const MString&, const MString&) {
    return MStatus(MS::kFailure);
}

const char* MPxCacheFormat::className() { return "MPxCacheFormat"; }

MString MPxCacheFormat::version() const { return MString(headerVersion_); }

MTime MPxCacheFormat::startTime() const { return headerStart_; }

MTime MPxCacheFormat::endTime() const { return headerEnd_; }

bool MPxCacheFormat::isArrayTag(int tag) {
    return tag == kDoubleArrayTag || tag == kFloatArrayTag || tag == kIntArrayTag || tag == kDoubleVectorArrayTag ||
           tag == kFloatVectorArrayTag || tag == kStringArrayTag;
}

bool MPxCacheFormat::putRecord(unsigned char tag, const std::vector<unsigned char>& payload) {
    if (!open_ || mode_ == kRead) {
        valid_ = false;
        return false;
    }
    if (pos_ > data_.size()) pos_ = data_.size();
    data_.resize(pos_);
    data_.push_back(tag);
    putU32(data_, (uint32_t)payload.size());
    data_.insert(data_.end(), payload.begin(), payload.end());
    pos_ = data_.size();
    return true;
}

bool MPxCacheFormat::nextRecord(unsigned char& tag, std::vector<unsigned char>& payload) {
    if (!open_ || pos_ >= data_.size()) return false;
    size_t start = pos_;
    unsigned char found = data_[pos_++];
    uint32_t length = 0;
    if (!takeU32(data_, pos_, length) || (size_t)length > data_.size() - pos_) {
        pos_ = start;
        return false;
    }
    payload.assign(data_.begin() + pos_, data_.begin() + pos_ + length);
    pos_ += length;
    tag = found;
    return true;
}

bool MPxCacheFormat::getRecord(unsigned char tag, std::vector<unsigned char>& payload) {
    size_t start = pos_;
    unsigned char found = 0;
    if (!nextRecord(found, payload) || found != tag) {
        pos_ = start;
        return false;
    }
    return true;
}
