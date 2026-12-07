// MIffFile: a reader for the tagged groups and chunks of an IFF file.

#include "internal.h"

#include <cstring>
#include <fstream>

namespace {

unsigned int bigEndian32(const unsigned char* p) {
    return (static_cast<unsigned int>(p[0]) << 24) | (static_cast<unsigned int>(p[1]) << 16) |
           (static_cast<unsigned int>(p[2]) << 8) | static_cast<unsigned int>(p[3]);
}

} // namespace

MIffFile::MIffFile() : at_(0), chunkAt_(0), chunkEnd_(0), active_(false) {}
MIffFile::MIffFile(const MString& fileName) : at_(0), chunkAt_(0), chunkEnd_(0), active_(false) {
    open(fileName);
}
MIffFile::~MIffFile() { close(); }
const char* MIffFile::className() { return "MIffFile"; }

MStatus MIffFile::open(const MString& fileName) {
    close();
    std::ifstream input(fileName.asChar(), std::ios::binary);
    if (!input) return MS::kFailure;
    input.seekg(0, std::ios::end);
    std::streamoff length = input.tellg();
    input.seekg(0, std::ios::beg);
    if (length <= 0) return MS::kFailure;
    bytes_.assign(static_cast<size_t>(length), 0);
    input.read(reinterpret_cast<char*>(&bytes_[0]), length);
    if (!input) {
        bytes_.clear();
        return MS::kFailure;
    }
    at_ = 0;
    active_ = true;
    return MS::kSuccess;
}

MStatus MIffFile::close() {
    bytes_.clear();
    groups_.clear();
    at_ = chunkAt_ = chunkEnd_ = 0;
    active_ = false;
    return MS::kSuccess;
}

bool MIffFile::isActive() const { return active_; }
bool MIffFile::inGroup() const { return !groups_.empty(); }

size_t MIffFile::currentEnd() const {
    if (groups_.empty()) return bytes_.size();
    return groups_.back().end;
}

MStatus MIffFile::beginReadGroup(MIffTag& id, MIffTag& type) {
    if (!active_) return MS::kFailure;
    size_t end = currentEnd();
    if (at_ + 12 > end) return MS::kFailure;
    const unsigned char* p = &bytes_[at_];
    unsigned int value = bigEndian32(p);
    unsigned int size = bigEndian32(p + 4);
    unsigned int form = bigEndian32(p + 8);
    id = MIffTag(value);
    type = MIffTag(form);
    size_t content = at_ + 12;
    size_t limit = content + size;
    if (limit > end) limit = end;
    Group group;
    group.begin = at_;
    group.end = limit;
    groups_.push_back(group);
    at_ = content;
    return MS::kSuccess;
}

MStatus MIffFile::endReadGroup() {
    if (!active_ || groups_.empty()) return MS::kFailure;
    size_t groupEnd = groups_.back().end;
    groups_.pop_back();
    at_ = groupEnd;
    if (at_ & 1) ++at_;
    chunkAt_ = chunkEnd_ = 0;
    return MS::kSuccess;
}

const void* MIffFile::getChunk(MIffTag& chunkTag, unsigned* byteCount) {
    if (!active_) return 0;
    size_t end = currentEnd();
    while (at_ + 8 <= end) {
        const unsigned char* p = &bytes_[at_];
        unsigned int tag = bigEndian32(p);
        unsigned int size = bigEndian32(p + 4);
        size_t content = at_ + 8;
        size_t after = content + size;
        if (after > end) return 0;
        if (tag == chunkTag.value_) {
            chunkAt_ = content;
            chunkEnd_ = after;
            at_ = after + (size & 1u);
            if (byteCount) *byteCount = size;
            return size ? static_cast<const void*>(&bytes_[content]) : static_cast<const void*>("");
        }
        at_ = after + (size & 1u);
    }
    return 0;
}

MStatus MIffFile::beginGet(MIffTag& chunkTag, unsigned* byteCount) {
    unsigned size = 0;
    if (!getChunk(chunkTag, &size)) return MS::kFailure;
    if (byteCount) *byteCount = size;
    return MS::kSuccess;
}

MStatus MIffFile::endGet() {
    if (!active_) return MS::kFailure;
    chunkAt_ = chunkEnd_ = 0;
    return MS::kSuccess;
}

int MIffFile::get(void* buf, unsigned byteCount, MStatus* stat) {
    if (!active_ || !buf || chunkAt_ == 0) {
        if (stat) *stat = MS::kFailure;
        return 0;
    }
    size_t available = chunkEnd_ - chunkAt_;
    size_t take = byteCount < available ? byteCount : available;
    if (take) std::memcpy(buf, &bytes_[chunkAt_], take);
    chunkAt_ += take;
    if (stat) *stat = take == byteCount ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return static_cast<int>(take);
}

MStatus MIffFile::iffGetShort(short int& result) {
    unsigned char raw[2] = {0, 0};
    MStatus status;
    if (get(raw, 2, &status) != 2) return MS::kFailure;
    result = static_cast<short>((static_cast<unsigned int>(raw[0]) << 8) | raw[1]);
    return MS::kSuccess;
}

MStatus MIffFile::iffGetInt(int& result) {
    unsigned char raw[4] = {0, 0, 0, 0};
    MStatus status;
    if (get(raw, 4, &status) != 4) return MS::kFailure;
    result = static_cast<int>(bigEndian32(raw));
    return MS::kSuccess;
}

MStatus MIffFile::iffGetFloat(float& result) {
    unsigned char raw[4] = {0, 0, 0, 0};
    MStatus status;
    if (get(raw, 4, &status) != 4) return MS::kFailure;
    unsigned int bits = bigEndian32(raw);
    std::memcpy(&result, &bits, sizeof(result));
    return MS::kSuccess;
}
