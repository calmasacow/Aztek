// MItSubdVertex, MItSubdFace and MItSubdEdge: walking a subdivision surface's base components.

#include "internal.h"

#include <algorithm>

namespace {

MStatus setStatus(MStatus* status, bool good) {
    if (status) *status = good ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return good ? MS::kSuccess : MS::kFailure;
}

void appendUnique(std::vector<MUint64>& values, MUint64 value) {
    if (std::find(values.begin(), values.end(), value) == values.end()) values.push_back(value);
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------
// MItSubdVertex

MItSubdVertex::MItSubdVertex(MObject& subdObject, MStatus* status)
    : subd_(subdObject, status), at_(0), level_(0), valid_(false) {
    azBuild();
    setStatus(status, valid_);
}
MItSubdVertex::~MItSubdVertex() {}

void MItSubdVertex::azBuild() {
    ids_.clear();
    at_ = 0;
    MStatus status;
    unsigned int count = subd_.vertexCount(0, &status);
    valid_ = status == MS::kSuccess && count > 0;
    for (unsigned int i = 0; valid_ && i < count; ++i) {
        MStatus idStatus;
        MUint64 id = subd_.vertexIdFromBaseVertexIndex(static_cast<int>(i), &idStatus);
        if (idStatus == MS::kSuccess) ids_.push_back(id);
    }
}

bool MItSubdVertex::isDone(MStatus* status) {
    setStatus(status, valid_);
    return !valid_ || at_ >= ids_.size();
}

MStatus MItSubdVertex::next() {
    if (!valid_) return MS::kFailure;
    if (at_ < ids_.size()) ++at_;
    return MS::kSuccess;
}

MStatus MItSubdVertex::reset() {
    if (!valid_) return MS::kFailure;
    at_ = 0;
    return MS::kSuccess;
}

int MItSubdVertex::level(MStatus* status) const {
    setStatus(status, valid_);
    return level_;
}

void MItSubdVertex::setLevel(int level, MStatus* status) {
    if (level < 0 || !valid_) {
        setStatus(status, false);
        return;
    }
    level_ = level;
    at_ = 0;
    setStatus(status, true);
}

bool MItSubdVertex::isValid(MStatus* status) const {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return false;
    }
    return subd_.vertexIsValid(ids_[at_], status);
}

MUint64 MItSubdVertex::index(MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return 0;
    }
    setStatus(status, true);
    return ids_[at_];
}

// ---------------------------------------------------------------------------------------------------------------------
// MItSubdFace

MItSubdFace::MItSubdFace(MObject& subdObject, MStatus* status)
    : subd_(subdObject, status), at_(0), level_(0), valid_(false) {
    azBuild();
    setStatus(status, valid_);
}
MItSubdFace::~MItSubdFace() {}

void MItSubdFace::azBuild() {
    ids_.clear();
    at_ = 0;
    MStatus status;
    unsigned int count = subd_.polygonCount(0, &status);
    valid_ = status == MS::kSuccess && count > 0;
    for (unsigned int i = 0; valid_ && i < count; ++i) ids_.push_back(static_cast<MUint64>(i) + 1);
}

MStatus MItSubdFace::reset() {
    if (!valid_) return MS::kFailure;
    at_ = 0;
    return MS::kSuccess;
}

MStatus MItSubdFace::next() {
    if (!valid_) return MS::kFailure;
    if (at_ < ids_.size()) ++at_;
    return MS::kSuccess;
}

bool MItSubdFace::isDone(MStatus* status) {
    setStatus(status, valid_);
    return !valid_ || at_ >= ids_.size();
}

bool MItSubdFace::isValid(MStatus* status) const {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return false;
    }
    return subd_.polygonIsValid(ids_[at_], status);
}

unsigned int MItSubdFace::level(MStatus* status) const {
    setStatus(status, valid_);
    return level_;
}

void MItSubdFace::setLevel(unsigned int level, MStatus* status) {
    if (!valid_) {
        setStatus(status, false);
        return;
    }
    level_ = level;
    at_ = 0;
    setStatus(status, true);
}

MUint64 MItSubdFace::index(MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return 0;
    }
    setStatus(status, true);
    return ids_[at_];
}

// ---------------------------------------------------------------------------------------------------------------------
// MItSubdEdge

MItSubdEdge::MItSubdEdge(MObject& subdObject, MStatus* status)
    : subd_(subdObject, status), at_(0), level_(0), valid_(false) {
    azBuild();
    setStatus(status, valid_);
}
MItSubdEdge::~MItSubdEdge() {}

void MItSubdEdge::azBuild() {
    ids_.clear();
    at_ = 0;
    MStatus status;
    unsigned int count = subd_.polygonCount(0, &status);
    valid_ = status == MS::kSuccess && count > 0;
    for (unsigned int i = 0; valid_ && i < count; ++i) {
        MUint64 polygon = static_cast<MUint64>(i) + 1;
        MUint64Array edges;
        if (subd_.polygonEdges(polygon, edges) != MS::kSuccess) continue;
        for (unsigned int e = 0; e < edges.length(); ++e) appendUnique(ids_, edges[e]);
    }
}

MStatus MItSubdEdge::reset() {
    if (!valid_) return MS::kFailure;
    at_ = 0;
    return MS::kSuccess;
}

MStatus MItSubdEdge::next() {
    if (!valid_) return MS::kFailure;
    if (at_ < ids_.size()) ++at_;
    return MS::kSuccess;
}

bool MItSubdEdge::isDone(MStatus* status) {
    setStatus(status, valid_);
    return !valid_ || at_ >= ids_.size();
}

bool MItSubdEdge::isValid(MStatus* status) const {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return false;
    }
    return subd_.edgeIsValid(ids_[at_], status);
}

int MItSubdEdge::level(MStatus* status) const {
    setStatus(status, valid_);
    return level_;
}

void MItSubdEdge::setLevel(int level, MStatus* status) {
    if (level < 0 || !valid_) {
        setStatus(status, false);
        return;
    }
    level_ = level;
    at_ = 0;
    setStatus(status, true);
}

MUint64 MItSubdEdge::index(MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return 0;
    }
    setStatus(status, true);
    return ids_[at_];
}

bool MItSubdEdge::isSharp(MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return false;
    }
    return subd_.edgeIsCreased(ids_[at_], status);
}

void MItSubdEdge::setSharpness(bool sharp, MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return;
    }
    setStatus(status, subd_.edgeSetCrease(ids_[at_], sharp) == MS::kSuccess);
}

bool MItSubdEdge::isBoundary(MStatus* status) {
    if (!valid_ || at_ >= ids_.size()) {
        setStatus(status, false);
        return false;
    }
    return subd_.edgeIsBoundary(ids_[at_], status);
}
