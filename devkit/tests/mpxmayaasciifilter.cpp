#include <maya/MPxMayaAsciiFilter.h>
#include <maya/MPxMayaAsciiFilterOutput.h>
#include <maya/MPxFileTranslator.h>
#include <maya/MFileObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Filter : public MPxMayaAsciiFilter {
public:
    const MFileObject exposedFile() const { return file(); }
    bool requirements() const { return writesRequirements(); }
    bool metadata() const { return writesMetadata(); }
    bool createNode(const MObject& o) const { return writesCreateNode(o); }
    bool setAttr(const MPlug& p) const { return writesSetAttr(p); }
    bool connectAttr(const MPlug& a, const MPlug& b) const { return writesConnectAttr(a, b); }
    bool disconnectAttr(const MPlug& a, const MPlug& b) const { return writesDisconnectAttr(a, b); }
    bool parentNode(const MDagPath& a, const MDagPath& b) const { return writesParentNode(a, b); }
    bool selectNode(const MObject& o) const { return writesSelectNode(o); }
    bool fileReference(const MFileObject& f) const { return writesFileReference(f); }
    MStatus postHeader(MPxMayaAsciiFilterOutput& o) { return writePostHeader(o); }
    MStatus postRequires(MPxMayaAsciiFilterOutput& o) { return writePostRequires(o); }
    MStatus preCreate(MPxMayaAsciiFilterOutput& o) { return writePreCreateNodesBlock(o); }
    MStatus postCreate(MPxMayaAsciiFilterOutput& o) { return writePostCreateNodesBlock(o); }
    MStatus preConnect(MPxMayaAsciiFilterOutput& o) { return writePreConnectAttrsBlock(o); }
    MStatus postConnect(MPxMayaAsciiFilterOutput& o) { return writePostConnectAttrsBlock(o); }
    MStatus preTrailer(MPxMayaAsciiFilterOutput& o) { return writePreTrailer(o); }
};
}

int main() {
    Filter filter;
    CHECK(filter.haveReadMethod());
    CHECK(filter.haveWriteMethod());
    MFileObject file;
    file.setRawFullName(MString("scene.ma"));
    CHECK(filter.writer(file, MString(), MPxFileTranslator::kSaveAccessMode) == MS::kSuccess);
    CHECK(std::string(filter.exposedFile().rawFullName().asChar()) == "scene.ma");
    CHECK(filter.reader(file, MString(), MPxFileTranslator::kOpenAccessMode) == MS::kSuccess);

    CHECK(filter.requirements());
    CHECK(filter.metadata());
    CHECK(filter.createNode(MObject()));
    CHECK(filter.setAttr(MPlug()));
    CHECK(filter.connectAttr(MPlug(), MPlug()));
    CHECK(filter.disconnectAttr(MPlug(), MPlug()));
    CHECK(filter.parentNode(MDagPath(), MDagPath()));
    CHECK(filter.selectNode(MObject()));
    CHECK(filter.fileReference(file));

    MPxMayaAsciiFilterOutput out(0);
    out << "first" << "second";
    CHECK(out.azText() == "firstsecond");
    CHECK(filter.postHeader(out) == MS::kSuccess);
    CHECK(filter.postRequires(out) == MS::kSuccess);
    CHECK(filter.preCreate(out) == MS::kSuccess);
    CHECK(filter.postCreate(out) == MS::kSuccess);
    CHECK(filter.preConnect(out) == MS::kSuccess);
    CHECK(filter.postConnect(out) == MS::kSuccess);
    CHECK(filter.preTrailer(out) == MS::kSuccess);

    MPxFileTranslator base;
    CHECK(!base.haveReadMethod());
    CHECK(!base.haveWriteMethod());
    CHECK(!base.haveNamespaceSupport());
    CHECK(!base.haveReferenceMethod());
    CHECK(!base.allowMultipleFileOptimization());
    CHECK(base.defaultExtension() == MString());
    CHECK(base.filter() == MString());
    CHECK(!base.canBeOpened());
    CHECK(base.identifyFile(file, 0, 0) == MPxFileTranslator::kNotMyFileType);
    CHECK(MPxFileTranslator::fileAccessMode() == MPxFileTranslator::kUnknownAccessMode);
    CHECK(base.reader(file, MString(), MPxFileTranslator::kOpenAccessMode) == MS::kNotImplemented);
    CHECK(base.writer(file, MString(), MPxFileTranslator::kSaveAccessMode) == MS::kNotImplemented);
    return 0;
}
