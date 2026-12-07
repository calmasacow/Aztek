// MFnReference: the file names, namespace, parent, nodes and edit-ignore switch.

#include <maya/MFnReference.h>
#include <maya/MObjectArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnReference::className()) == "MFnReference");

    MFnReference empty;
    CHECK(empty.type() == MFn::kReference);
    MStatus status = MS::kFailure;
    CHECK(!empty.isValidReference(&status));
    CHECK(status == MS::kFailure);
    CHECK(empty.fileName(true, true, true, &status).length() == 0);
    CHECK(status == MS::kFailure);
    CHECK(empty.parentReference(&status).isNull());
    CHECK(!empty.isLoaded(&status));

    MFnReference maker;
    MObject object = maker.create("/tmp/kit/reference.ma", "kit:ref", &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kReference);

    MFnReference reference(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(reference.isValidReference(&status) && status == MS::kSuccess);
    CHECK(std::string(reference.fileName(true, true, true, &status).asChar()) == "/tmp/kit/reference.ma");
    CHECK(status == MS::kSuccess);
    CHECK(std::string(reference.fileName(true, false, false, &status).asChar()) == "reference.ma");
    CHECK(std::string(reference.associatedNamespace(false, &status).asChar()) == "kit:ref");
    CHECK(std::string(reference.associatedNamespace(true, &status).asChar()) == "ref");
    CHECK(reference.isLoaded(&status) && status == MS::kSuccess);
    CHECK(!reference.isLocked(&status) && status == MS::kSuccess);
    CHECK(!reference.isExportEditsFile(&status) && status == MS::kSuccess);

    MFnReference parentMaker;
    MObject parent = parentMaker.create("/tmp/kit/parent.ma", "kit:parent", &status);
    CHECK(!parent.isNull());
    reference.azSetParent(parent);
    CHECK(reference.parentReference(&status) == parent && status == MS::kSuccess);
    CHECK(std::string(reference.parentFileName(true, true, true, &status).asChar()) == "/tmp/kit/parent.ma");
    CHECK(status == MS::kSuccess);
    CHECK(reference.parentAssembly(&status).isNull());
    CHECK(status == MS::kFailure);

    MFnReference childMaker;
    MObject child = childMaker.create("/tmp/kit/child.ma", "kit:child", &status);
    reference.azAddNode(child);
    MObjectArray children;
    reference.nodes(children, &status);
    CHECK(status == MS::kSuccess);
    CHECK(children.length() == 1);
    CHECK(reference.containsNodeExactly(child, &status) && status == MS::kSuccess);
    CHECK(reference.containsNode(child, &status) && status == MS::kSuccess);
    CHECK(!reference.containsNode(parent, &status));

    CHECK(!MFnReference::ignoreReferenceEdits());
    MFnReference::setIgnoreReferenceEdits(true);
    CHECK(MFnReference::ignoreReferenceEdits());
    MFnReference::setIgnoreReferenceEdits(false);
    CHECK(!MFnReference::ignoreReferenceEdits());

    const MObject constObject = object;
    MFnReference constReference(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constReference.isValidReference(&status));
    return 0;
}
