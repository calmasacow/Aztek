#include <maya/MFnAssembly.h>
#include <maya/MFnDagNode.h>
#include <maya/MBoundingBox.h>
#include <maya/MObjectArray.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnAssembly::className()) == "MFnAssembly");

    MFnAssembly maker;
    MObject object = maker.create("kitAssembly");
    CHECK(!object.isNull());
    CHECK(maker.type() == MFn::kAssembly);
    CHECK(MFnAssembly(object).getAssembly() == object);
    CHECK(MFnAssembly(object).isTopLevel());
    CHECK(MFnAssembly(object).getParentAssembly().isNull());
    CHECK(MFnAssembly(object).getSubAssemblies().length() == 0);
    (void)MFnAssembly(object).boundingBox();

    MStatus status;
    MString rep = MFnAssembly(object).createRepresentation("kitInput.ma", "mayaAscii", 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(rep.asChar()) == "kitInput.ma");
    CHECK(MFnAssembly(object).getRepresentations().length() == 1);
    CHECK(std::string(MFnAssembly(object).getRepresentations()[0].asChar()) == "kitInput.ma");
    CHECK(std::string(MFnAssembly(object).getRepType("kitInput.ma").asChar()) == "mayaAscii");
    CHECK(std::string(MFnAssembly(object).getRepLabel("kitInput.ma").asChar()) == "kitInput.ma");
    CHECK(MFnAssembly(object).canActivate());
    CHECK(MFnAssembly(object).activate("kitInput.ma") == MS::kSuccess);
    CHECK(std::string(MFnAssembly(object).getActive().asChar()) == "kitInput.ma");
    CHECK(std::string(MFnAssembly(object).getRepresentation().asChar()) == "kitInput.ma");
    CHECK(MFnAssembly(object).isActive("kitInput.ma"));
    CHECK(MFnAssembly(object).isActive("missing") == false);
    CHECK(MFnAssembly(object).repTypes().length() >= 1);
    CHECK(MFnAssembly(object).supportsEdits());
    CHECK(MFnAssembly(object).supportsMemberChanges());
    CHECK(MFnAssembly(object).canRepApplyEdits("kitInput.ma"));
    CHECK(MFnAssembly(object).handlesAddEdits());
    CHECK(MFnAssembly(object).postLoad() == MS::kSuccess);
    CHECK(std::string(MFnAssembly(object).getRepNamespace().asChar()) == "kitAssembly");
    CHECK(std::string(MFnAssembly(object).getAbsoluteRepNamespace().asChar()) == "kitAssembly");

    bool hasInitial = false;
    CHECK(std::string(MFnAssembly(object).getInitialRep(hasInitial).asChar()) == "kitInput.ma");
    CHECK(hasInitial);

    MString second = MFnAssembly(object).createRepresentation("ignored", "gpuCache", "kitProxy", 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(second.asChar()) == "kitProxy");
    CHECK(MFnAssembly(object).getRepresentations().length() == 2);
    CHECK(MFnAssembly(object).setRepresentation("kitProxy") == MS::kSuccess);
    CHECK(std::string(MFnAssembly(object).getActive().asChar()) == "kitProxy");
    CHECK(MFnAssembly(object).setRepLabel("kitProxy", "Proxy Label") == MS::kSuccess);
    CHECK(std::string(MFnAssembly(object).getRepLabel("kitProxy").asChar()) == "Proxy Label");
    CHECK(std::string(MFnAssembly(object).setRepName("kitProxy", "renamedProxy").asChar()) == "renamedProxy");
    CHECK(std::string(MFnAssembly(object).getActive().asChar()) == "renamedProxy");
    CHECK(MFnAssembly(object).deleteRepresentation("renamedProxy") == MS::kSuccess);
    CHECK(MFnAssembly(object).deleteAllRepresentations() == MS::kSuccess);
    CHECK(MFnAssembly(object).getRepresentations().length() == 0);
    CHECK(MFnAssembly(object).importFile("kitImported.mb", 0, false, 0, false) == MS::kSuccess);
    CHECK(MFnAssembly(object).getRepresentations().length() == 1);
    CHECK(std::string(MFnAssembly(object).getRepType("kitImported.mb").asChar()) == "mayaBinary");

    MObject parent = MFnAssembly().create("kitParentAssembly");
    MObject child = MFnAssembly().create("kitChildAssembly", parent);
    MFnAssembly childAssembly(child);
    MFnAssembly parentAssembly(parent);
    CHECK(childAssembly.isProxy());
    CHECK(!parentAssembly.isProxy());
    CHECK(childAssembly.getParentAssembly() == parent);
    CHECK(parentAssembly.getSubAssemblies().length() == 1);
    CHECK(parentAssembly.getSubAssemblies()[0] == child);
    CHECK(!childAssembly.isTopLevel());
    CHECK(parentAssembly.isTopLevel());
    MObjectArray top = MFnAssembly::getTopLevelAssemblies();
    bool foundParent = false;
    for (unsigned int i = 0; i < top.length(); ++i)
        if (top[i] == parent) foundParent = true;
    CHECK(foundParent);

    CHECK(MFnAssembly(object).getActive(&status) == MString(""));
    CHECK(status == MS::kSuccess);
    return 0;
}
