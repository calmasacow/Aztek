// MItInstancer: walking the instanced paths in the scene.

#include "internal.h"

MItInstancer::MItInstancer() : at_(0) { reset(); }
MItInstancer::~MItInstancer() {}

MStatus MItInstancer::reset() {
    entries_.clear();
    at_ = 0;
    MStatus status;
    MItDependencyNodes nodes(MFn::kInstancer, &status);
    if (!status) return status;
    for (; !nodes.isDone(); nodes.next()) {
        MObject node = nodes.thisNode();
        if (node.isNull()) continue;
        MFnDagNode dag(node);
        MDagPathArray paths;
        if (dag.getAllPaths(paths) != MS::kSuccess) continue;
        for (unsigned int i = 0; i < paths.length(); ++i) {
            Entry entry;
            entry.instancer = node;
            entry.path = paths[i];
            entry.matrix = paths[i].inclusiveMatrix();
            entry.id = reinterpret_cast<uintptr_t>(node.azData().get());
            entry.particle = i;
            entry.pathIndex = i;
            entries_.push_back(entry);
        }
    }
    return MS::kSuccess;
}

MStatus MItInstancer::next() {
    if (at_ < entries_.size()) ++at_;
    return MS::kSuccess;
}

MStatus MItInstancer::nextParticle() { return next(); }

MStatus MItInstancer::nextInstancer() {
    if (at_ >= entries_.size()) return MS::kSuccess;
    MObject current = entries_[at_].instancer;
    ++at_;
    while (at_ < entries_.size() && entries_[at_].instancer == current) ++at_;
    return MS::kSuccess;
}

bool MItInstancer::isDone() const { return at_ >= entries_.size(); }

MObject MItInstancer::instancer() const { return isDone() ? MObject() : entries_[at_].instancer; }

MDagPath MItInstancer::instancerPath() const { return isDone() ? MDagPath() : entries_[at_].path; }

MDagPath MItInstancer::path() { return instancerPath(); }

MMatrix MItInstancer::matrix() { return isDone() ? MMatrix::identity : entries_[at_].matrix; }

uintptr_t MItInstancer::instancerId() const { return isDone() ? 0 : entries_[at_].id; }

unsigned int MItInstancer::particleId() const { return isDone() ? 0 : entries_[at_].particle; }

unsigned int MItInstancer::pathId() const { return isDone() ? 0 : entries_[at_].pathIndex; }
