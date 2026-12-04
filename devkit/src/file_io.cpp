#include "internal.h"

using az::command;
using az::Json;

namespace {
Json fileFlags(const char* operation, const char* type = nullptr) {
    Json flags = Json::object();
    flags.set(operation, Json(true));
    if (type && *type) flags.set("type", Json(type));
    return flags;
}

MStatus fileAction(const MString& path, const Json& flags) {
    MStatus status;
    command("file", Json(path.asChar()), flags, &status);
    return status;
}

Json fileQuery(const char* flag, MStatus* status = nullptr) {
    Json flags = fileFlags("query");
    flags.set(flag, Json(true));
    return command("file", Json(), flags, status);
}

MStatus stringList(const char* name, const Json& args, const Json& flags, MStringArray& out) {
    MStatus status;
    const Json values = command(name, args, flags, &status);
    if (!status) return status;
    out.clear();
    for (size_t i = 0; i < values.size(); ++i) out.append(MString(values[i].text()));
    return status;
}

MStatus exportFile(const MString& path, const char* op, const char* type, bool preserveReferences) {
    Json flags = fileFlags(op, type ? type : "mayaAscii");
    if (preserveReferences) flags.set("preserveReferences", Json(true));
    return fileAction(path, flags);
}

bool activity(const char* flag) {
    return az::query("file.activity", Json(flag)).truth();
}
} // namespace

MFileIO::MFileIO(const MString& fileName) { setCurrentFile(fileName); }

MString MFileIO::currentFile() {
    MStatus status;
    const Json name = fileQuery("sceneName", &status);
    if (!status || !name.str().empty()) return MString(name.str());
    Json flags = fileFlags("query");
    flags.set("rootDirectory", Json(true));
    const Json root = command("workspace", Json(), flags, &status);
    return MString(root.str() + "untitled");
}

MStatus MFileIO::setCurrentFile(const MString& fileName) {
    Json flags = Json::object();
    flags.set("rename", Json(fileName.asChar()));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MString MFileIO::fileType() { return MString(fileQuery("type")[size_t(0)].str()); }

MStatus MFileIO::getFileTypes(MStringArray& types) {
    Json flags = fileFlags("query");
    flags.set("list", Json(true));
    return stringList("translator", Json(), flags, types);
}

MStatus MFileIO::newFile(bool force) {
    Json flags = fileFlags("new");
    flags.set("force", Json(force));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MStatus MFileIO::open(const MString& fileName, const char* type, bool force, ReferenceMode refMode, bool ignoreVersion) {
    Json flags = fileFlags("open", type);
    flags.set("force", Json(force));
    if (ignoreVersion) flags.set("ignoreVersion", Json(true));
    switch (refMode) {
        case kLoadDefault: break;
        case kLoadAllReferences: flags.set("loadAllReferences", Json(true)); break;
        case kLoadNoReferences: flags.set("loadNoReferences", Json(true)); break;
        default: return MS::kInvalidParameter;
    }
    return fileAction(fileName, flags);
}

MStatus MFileIO::save(bool force) {
    Json flags = fileFlags("save");
    flags.set("force", Json(force));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MStatus MFileIO::saveAs(const MString& fileName, const char* type, bool force) {
    if (!fileName.length()) return MS::kInvalidParameter;
    Json flags = fileFlags("save", type ? type : "mayaAscii");
    flags.set("force", Json(force));
    return fileAction(fileName, flags);
}

MStatus MFileIO::importFile(const MString& fileName, const char* type, bool preserveReferences, const char* nameSpace,
                           bool ignoreVersion) {
    Json flags = fileFlags("import", type);
    if (preserveReferences) flags.set("preserveReferences", Json(true));
    if (nameSpace) flags.set("namespace", Json(nameSpace));
    if (ignoreVersion) flags.set("ignoreVersion", Json(true));
    return fileAction(fileName, flags);
}

MStatus MFileIO::exportSelected(const MString& fileName, const char* type, bool preserveReferences) {
    return exportFile(fileName, "exportSelected", type, preserveReferences);
}

MStatus MFileIO::exportAll(const MString& fileName, const char* type, bool preserveReferences) {
    return exportFile(fileName, "exportAll", type, preserveReferences);
}

MStatus MFileIO::getReferences(MStringArray& references, bool wantUnresolvedNames) {
    Json flags = fileFlags("query");
    flags.set("reference", Json(true));
    if (wantUnresolvedNames) flags.set("unresolvedName", Json(true));
    return stringList("file", Json(), flags, references);
}

MStatus MFileIO::getReferenceNodes(const MString& fileName, MStringArray& nodes) {
    return getReferenceNodes(fileName, nodes, false);
}

MStatus MFileIO::getReferenceNodes(const MString& fileName, MStringArray& nodes, bool dagPath) {
    Json flags = fileFlags("nodes");
    if (dagPath) flags.set("dagPath", Json(true));
    return stringList("referenceQuery", Json(fileName.asChar()), flags, nodes);
}

MStatus MFileIO::getReferenceNodes(const MString& fileName, MSelectionList& list) {
    MStringArray nodes;
    MStatus status = getReferenceNodes(fileName, nodes, true);
    if (!status) return status;
    MSelectionList result;
    for (unsigned int i = 0; i < nodes.length(); ++i) {
        status = result.add(nodes[i]);
        if (!status) return status;
    }
    list = result;
    return status;
}

MStatus MFileIO::reference(const MString& fileName, bool deferReference, bool lockReference, const MString& nameSpace) {
    Json flags = fileFlags("reference");
    if (deferReference) flags.set("deferReference", Json(true));
    if (lockReference) flags.set("lockReference", Json(true));
    if (nameSpace.length()) flags.set("namespace", Json(nameSpace.asChar()));
    return fileAction(fileName, flags);
}

MStatus MFileIO::removeReference(const MString& fileName, NamespaceMergeMethod method) {
    Json flags = fileFlags("removeReference");
    switch (method) {
        case kRemoveNamespaceIfEmpty: break;
        case kMergeNamespaceWithRootNamespace: flags.set("mergeNamespaceWithRoot", Json(true)); break;
        case kMergeNamespaceWithParentNamespace: flags.set("mergeNamespaceWithParent", Json(true)); break;
        case kForceDeleteNamespaceContent: return MS::kNotImplemented;
        default: return MS::kInvalidParameter;
    }
    return fileAction(fileName, flags);
}

bool MFileIO::isReadingFile() { return activity("read"); }
bool MFileIO::isWritingFile() { return activity("write"); }
bool MFileIO::isOpeningFile() { return activity("open"); }
bool MFileIO::isNewingFile() { return activity("new"); }
bool MFileIO::isSavingReference() { return activity("saveReference"); }
bool MFileIO::isImportingFile() { return activity("import"); }
bool MFileIO::isReferencingFile() { return activity("reference"); }

bool MFileIO::mustRenameToSave(MStatus* status) { return fileQuery("renameToSave", status).truth(); }
MString MFileIO::getLastTempFile(MStatus* status) { return MString(fileQuery("lastTempFile", status).str()); }
bool MFileIO::getErrorStatus(MStatus* status) { return fileQuery("errorStatus", status).truth(); }

MStatus MFileIO::setMustRenameToSave(bool on) {
    Json flags = Json::object();
    flags.set("renameToSave", Json(on));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MStatus MFileIO::resetError() {
    MStatus status;
    command("file", Json(), fileFlags("resetError"), &status);
    return status;
}
