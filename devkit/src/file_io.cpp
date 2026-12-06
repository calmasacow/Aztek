#include "internal.h"

using az::command;
using az::Json;
using az::nodeOf;
using az::nodePath;

namespace {
std::string& lastOpen() { static std::string value; return value; }
std::string& lastImport() { static std::string value; return value; }
std::string& lastSave() { static std::string value; return value; }
std::string& lastExport() { static std::string value; return value; }
std::string& lastReference() { static std::string value; return value; }
std::string& renameMessage() { static std::string value; return value; }
MFileIO::ExportType& lastExportType() { static MFileIO::ExportType value = MFileIO::kExportTypeAll; return value; }
bool& kitError() { static bool value = false; return value; }
const adsk::Data::Associations*& fileMetadata() { static const adsk::Data::Associations* value = 0; return value; }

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

MStatus connectionStrings(const MString& target, bool failed, MStringArray& out) {
    Json flags = Json::object();
    flags.set("editStrings", Json(true));
    if (failed) flags.set("failedEdits", Json(true));
    else flags.set("successfulEdits", Json(true));
    return stringList("referenceQuery", Json(target.asChar()), flags, out);
}

// The quoted names in a connection edit, in order.
std::vector<std::string> quotedNames(const std::string& text) {
    std::vector<std::string> out;
    std::string current;
    bool quoted = false, escape = false;
    for (size_t i = 0; i < text.size(); ++i) {
        const char c = text[i];
        if (!quoted) {
            if (c == '"') { quoted = true; current.clear(); }
            continue;
        }
        if (escape) { current += c; escape = false; continue; }
        if (c == '\\') { escape = true; continue; }
        if (c == '"') { out.push_back(current); quoted = false; continue; }
        current += c;
    }
    return out;
}

MStatus connectionPlugs(const MStringArray& strings, MPlugArray& sources, MPlugArray& destinations) {
    for (unsigned int i = 0; i < strings.length(); ++i) {
        std::vector<std::string> names = quotedNames(strings[i].asChar());
        if (names.size() < 2) continue;
        MSelectionList list;
        MPlug src, dst;
        if (list.add(MString(names[0].c_str())) != MS::kSuccess || list.getPlug(0, src) != MS::kSuccess) continue;
        MSelectionList other;
        if (other.add(MString(names[1].c_str())) != MS::kSuccess || other.getPlug(0, dst) != MS::kSuccess) continue;
        sources.append(src);
        destinations.append(dst);
    }
    return MS::kSuccess;
}

MString referenceFileOf(const MObject& node, MStatus* status) {
    Json flags = Json::object();
    flags.set("filename", Json(true));
    Json name = command("referenceQuery", Json(nodePath(nodeOf(node)).c_str()), flags, status);
    return MString(name.str().c_str());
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
    lastOpen() = fileName.asChar();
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
    lastSave() = currentFile().asChar();
    Json flags = fileFlags("save");
    flags.set("force", Json(force));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MStatus MFileIO::saveAs(const MString& fileName, const char* type, bool force) {
    if (!fileName.length()) return MS::kInvalidParameter;
    lastSave() = fileName.asChar();
    Json flags = fileFlags("save", type ? type : "mayaAscii");
    flags.set("force", Json(force));
    return fileAction(fileName, flags);
}

MStatus MFileIO::importFile(const MString& fileName, const char* type, bool preserveReferences, const char* nameSpace,
                           bool ignoreVersion) {
    lastImport() = fileName.asChar();
    Json flags = fileFlags("import", type);
    if (preserveReferences) flags.set("preserveReferences", Json(true));
    if (nameSpace) flags.set("namespace", Json(nameSpace));
    if (ignoreVersion) flags.set("ignoreVersion", Json(true));
    return fileAction(fileName, flags);
}

MStatus MFileIO::exportSelected(const MString& fileName, const char* type, bool preserveReferences) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeSelected;
    return exportFile(fileName, "exportSelected", type, preserveReferences);
}

MStatus MFileIO::exportAll(const MString& fileName, const char* type, bool preserveReferences) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAll;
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
    lastReference() = fileName.asChar();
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
bool MFileIO::getErrorStatus(MStatus* status) {
    MStatus read;
    const bool failed = fileQuery("errorStatus", &read).truth();
    if (status) *status = read ? MS::kSuccess : MS::kFailure;
    return failed || kitError();
}

MStatus MFileIO::setMustRenameToSave(bool on) {
    Json flags = Json::object();
    flags.set("renameToSave", Json(on));
    MStatus status;
    command("file", Json(), flags, &status);
    return status;
}

MStatus MFileIO::setError() {
    kitError() = true;
    return MS::kSuccess;
}

MStatus MFileIO::resetError() {
    kitError() = false;
    command("file", Json(), fileFlags("resetError"), 0);
    return MS::kSuccess;
}

MString MFileIO::mustRenameToSaveMsg(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(renameMessage().c_str());
}

MStatus MFileIO::setMustRenameToSaveMsg(const MString& message) {
    renameMessage() = message.asChar();
    return MS::kSuccess;
}

MString MFileIO::beforeOpenFilename(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(lastOpen().c_str());
}
MString MFileIO::beforeImportFilename(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(lastImport().c_str());
}
MString MFileIO::beforeSaveFilename(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(lastSave().c_str());
}
MString MFileIO::beforeExportFilename(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(lastExport().c_str());
}
MString MFileIO::beforeReferenceFilename(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return MString(lastReference().c_str());
}
MPxFileTranslator* MFileIO::beforeOpenUserFileTranslator(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return 0;
}
MPxFileTranslator* MFileIO::beforeImportUserFileTranslator(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return 0;
}
MPxFileTranslator* MFileIO::beforeSaveUserFileTranslator(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return 0;
}
MPxFileTranslator* MFileIO::beforeExportUserFileTranslator(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return 0;
}
MPxFileTranslator* MFileIO::beforeReferenceUserFileTranslator(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return 0;
}
MFileIO::ExportType MFileIO::exportType(MStatus* status) {
    if (status) *status = MS::kSuccess;
    return lastExportType();
}

MStatus MFileIO::exportAnimFromReference(const MString& fileName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnimFromReference;
    return fileAction(fileName, fileFlags("exportAnimFromReference", type));
}
MStatus MFileIO::exportAnimFromReference(const MString& fileName, const MString& refNodeName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnimFromReference;
    Json flags = fileFlags("exportAnimFromReference", type);
    flags.set("referenceNode", Json(refNodeName.asChar()));
    return fileAction(fileName, flags);
}
MStatus MFileIO::exportSelectedAnimFromReference(const MString& fileName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnimFromReference;
    return fileAction(fileName, fileFlags("exportSelectedAnimFromReference", type));
}
MStatus MFileIO::exportSelectedAnimFromReference(const MString& fileName, const MString& refNodeName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnimFromReference;
    Json flags = fileFlags("exportSelectedAnimFromReference", type);
    flags.set("referenceNode", Json(refNodeName.asChar()));
    return fileAction(fileName, flags);
}
MStatus MFileIO::exportAnim(const MString& fileName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnim;
    return fileAction(fileName, fileFlags("exportAnim", type));
}
MStatus MFileIO::exportSelectedAnim(const MString& fileName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAnim;
    return fileAction(fileName, fileFlags("exportSelectedAnim", type));
}
MStatus MFileIO::exportAsReference(const MString& fileName, const char* type) {
    lastExport() = fileName.asChar();
    lastExportType() = kExportTypeAsReference;
    return fileAction(fileName, fileFlags("exportAsReference", type));
}

MStatus MFileIO::getFiles(MStringArray& files, bool wantUnresolvedNames, bool wantReferencesOnly) {
    Json flags = fileFlags("query");
    flags.set("list", Json(true));
    if (wantUnresolvedNames) flags.set("unresolvedName", Json(true));
    MStatus status;
    Json values = command("file", Json(), flags, &status);
    if (!status) return status;
    files.clear();
    for (size_t i = wantReferencesOnly ? 1 : 0; i < values.size(); ++i) files.append(MString(values[i].str().c_str()));
    return MS::kSuccess;
}

MStatus MFileIO::getReferenceConnectionsMade(const MString& fileName, MStringArray& connections) {
    return connectionStrings(fileName, false, connections);
}
MStatus MFileIO::getReferenceConnectionsBroken(const MString& fileName, MStringArray& connections) {
    return connectionStrings(fileName, true, connections);
}
MStatus MFileIO::getReferenceConnectionsBroken(const MString& fileName, MPlugArray& srcPlugs, MPlugArray& destPlugs) {
    MStringArray strings;
    MStatus status = connectionStrings(fileName, true, strings);
    if (!status) return status;
    srcPlugs.clear();
    destPlugs.clear();
    return connectionPlugs(strings, srcPlugs, destPlugs);
}
MStatus MFileIO::getReferenceConnectionsBroken(const MObject& node, MStringArray& connections, bool append,
                                               bool removeDuplicates) {
    MStringArray found;
    MStatus status = connectionStrings(MString(nodePath(nodeOf(node)).c_str()), true, found);
    if (!status) return status;
    if (!append) connections.clear();
    for (unsigned int i = 0; i < found.length(); ++i) {
        bool present = false;
        for (unsigned int k = 0; removeDuplicates && k < connections.length(); ++k)
            if (connections[k] == found[i]) { present = true; break; }
        if (!present) connections.append(found[i]);
    }
    return MS::kSuccess;
}
MStatus MFileIO::getReferenceConnectionsBroken(const MObject& node, MPlugArray& srcPlugs, MPlugArray& destPlugs,
                                               bool append, bool removeDuplicates) {
    MStringArray strings;
    MStatus status = connectionStrings(MString(nodePath(nodeOf(node)).c_str()), true, strings);
    if (!status) return status;
    MPlugArray srcs, dsts;
    status = connectionPlugs(strings, srcs, dsts);
    if (!status) return status;
    if (!append) { srcPlugs.clear(); destPlugs.clear(); }
    for (unsigned int i = 0; i < srcs.length(); ++i) {
        bool present = false;
        for (unsigned int k = 0; removeDuplicates && k < srcPlugs.length(); ++k)
            if (srcPlugs[k] == srcs[i] && destPlugs[k] == dsts[i]) { present = true; break; }
        if (!present) { srcPlugs.append(srcs[i]); destPlugs.append(dsts[i]); }
    }
    return MS::kSuccess;
}

MString MFileIO::loadReference(const MString& referenceFileName, MStatus* returnStatus) {
    lastReference() = referenceFileName.asChar();
    MStatus status = fileAction(referenceFileName, fileFlags("loadReference"));
    if (returnStatus) *returnStatus = status;
    return status ? referenceFileName : MString();
}
MString MFileIO::loadReferenceByNode(const MString& referenceNodeName, MStatus* returnStatus) {
    Json flags = fileFlags("loadReference");
    flags.set("referenceNode", Json(referenceNodeName.asChar()));
    MStatus status = fileAction(MString(), flags);
    if (returnStatus) *returnStatus = status;
    return status ? referenceNodeName : MString();
}
MString MFileIO::loadReferenceByNode(MObject& referenceNode, MStatus* returnStatus) {
    return loadReferenceByNode(MString(nodePath(nodeOf(referenceNode)).c_str()), returnStatus);
}
MString MFileIO::unloadReference(const MString& referenceFileName, MStatus* returnStatus) {
    MStatus status = fileAction(referenceFileName, fileFlags("unloadReference"));
    if (returnStatus) *returnStatus = status;
    return status ? referenceFileName : MString();
}
MString MFileIO::unloadReferenceByNode(const MString& referenceNodeName, MStatus* returnStatus) {
    Json flags = fileFlags("unloadReference");
    flags.set("referenceNode", Json(referenceNodeName.asChar()));
    MStatus status = fileAction(MString(), flags);
    if (returnStatus) *returnStatus = status;
    return status ? referenceNodeName : MString();
}
MString MFileIO::unloadReferenceByNode(MObject& referenceNode, MStatus* returnStatus) {
    return unloadReferenceByNode(MString(nodePath(nodeOf(referenceNode)).c_str()), returnStatus);
}
MString MFileIO::getReferenceFileByNode(MObject& referenceNode, MStatus* returnStatus) {
    return referenceFileOf(referenceNode, returnStatus);
}
MStatus MFileIO::cleanReference(const MString& referenceNodeName, const char* editCommand, MStatus* returnStatus) {
    Json flags = fileFlags("cleanReference");
    flags.set("referenceNode", Json(referenceNodeName.asChar()));
    if (editCommand && *editCommand) flags.set("editCommand", Json(editCommand));
    MStatus status = fileAction(MString(), flags);
    if (returnStatus) *returnStatus = status;
    return status;
}
MStatus MFileIO::saveReference(const MString& referenceNodeName, MStatus* returnStatus) {
    Json flags = fileFlags("saveReference");
    flags.set("referenceNode", Json(referenceNodeName.asChar()));
    MStatus status = fileAction(MString(), flags);
    if (returnStatus) *returnStatus = status;
    return status;
}
MString MFileIO::fileCurrentlyLoading() {
    if (!activity("read")) return MString();
    return MString(lastOpen().c_str());
}
int MFileIO::currentlyReadingFileVersion() { return fileCurrentlyLoading().length() ? 2026 : 0; }
int MFileIO::latestMayaFileVersion() { return 2026; }
MStatus MFileIO::import(const MString& fileName, const char* type, bool preserveReferences, const char* nameSpace) {
    return importFile(fileName, type, preserveReferences, nameSpace, false);
}
const adsk::Data::Associations* MFileIO::metadata(MStatus* returnStatus) {
    if (returnStatus) *returnStatus = MS::kSuccess;
    return fileMetadata();
}
MStatus MFileIO::setMetadata(const adsk::Data::Associations& associations) {
    fileMetadata() = &associations;
    return MS::kSuccess;
}
MStatus MFileIO::deleteMetadata() {
    fileMetadata() = 0;
    return MS::kSuccess;
}
