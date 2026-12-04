// MPxAssembly: the representation store, activation flow, namespace, edit hooks and node queries of a proxy assembly.

#include <maya/MPxAssembly.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <map>
#include <string>
#include <vector>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class TestAssembly : public MPxAssembly {
public:
    MString createRepresentation(const MString& input, const MString& type, const MString& representation,
                                 MDagModifier*, MStatus* status) override {
        ++createCalls;
        lastInput = input.asChar();
        lastType = type.asChar();
        reps[representation.asChar()] = type.asChar();
        labels[representation.asChar()] = representation.asChar();
        if (status) *status = MS::kSuccess;
        return representation;
    }

    MString getActive() const override { return MString(active.c_str()); }

    MStringArray getRepresentations(MStatus* status = 0) const override {
        if (status) *status = MS::kSuccess;
        MStringArray out;
        for (std::map<std::string, std::string>::const_iterator it = reps.begin(); it != reps.end(); ++it)
            out.append(MString(it->first.c_str()));
        return out;
    }

    MString getRepType(const MString& representation) const override {
        std::map<std::string, std::string>::const_iterator it = reps.find(representation.asChar());
        return it == reps.end() ? MString() : MString(it->second.c_str());
    }

    MString getRepLabel(const MString& representation) const override {
        std::map<std::string, std::string>::const_iterator it = labels.find(representation.asChar());
        return it == labels.end() ? MString() : MString(it->second.c_str());
    }

    MStringArray repTypes() const override {
        MStringArray out;
        out.append(MString("typeA"));
        out.append(MString("typeB"));
        return out;
    }

    MStatus deleteRepresentation(const MString& representation) override {
        ++deleteCalls;
        reps.erase(representation.asChar());
        labels.erase(representation.asChar());
        return MS::kSuccess;
    }

    MStatus deleteAllRepresentations() override {
        ++deleteAllCalls;
        reps.clear();
        labels.clear();
        return MS::kSuccess;
    }

    MString setRepName(const MString& representation, const MString& newName, MStatus* status) override {
        std::map<std::string, std::string>::iterator it = reps.find(representation.asChar());
        if (it == reps.end()) {
            if (status) *status = MS::kFailure;
            return representation;
        }
        std::string type = it->second;
        std::string label = labels[representation.asChar()];
        reps.erase(it);
        reps[newName.asChar()] = type;
        labels.erase(representation.asChar());
        labels[newName.asChar()] = label;
        if (status) *status = MS::kSuccess;
        return newName;
    }

    MStatus setRepLabel(const MString& representation, const MString& label) override {
        labels[representation.asChar()] = label.asChar();
        return MS::kSuccess;
    }

    bool activateRep(const MString& representation) override {
        ++activateRepCalls;
        activatingDuringActivate = activating();
        order.push_back("activateRep");
        if (failActivate) return false;
        active = representation.asChar();
        return true;
    }

    bool inactivateRep() override {
        ++inactivateRepCalls;
        activatingDuringInactivate = activating();
        order.push_back("inactivateRep");
        if (failInactivate) return false;
        active.clear();
        return true;
    }

    void postActivateRep(const MString&) override {
        ++postActivateCalls;
        activatingDuringPostActivate = activating();
        order.push_back("postActivateRep");
    }

    void preApplyEdits() override {
        ++preApplyCalls;
        activatingDuringPreApply = activating();
        order.push_back("preApplyEdits");
    }

    void preUnapplyEdits() override {
        ++preUnapplyCalls;
        activatingDuringPreUnapply = activating();
        order.push_back("preUnapplyEdits");
    }

    void postApplyEdits() override {
        ++postApplyCalls;
        activatingDuringPostApply = activating();
        order.push_back("postApplyEdits");
    }

    void postUnapplyEdits() override {
        ++postUnapplyCalls;
        activatingDuringPostUnapply = activating();
        order.push_back("postUnapplyEdits");
    }

    void beforeSave() override { ++beforeSaveCalls; }
    void postLoad() override { ++postLoadCalls; }
    void memberAdded(MObject&) override { ++memberAddedCalls; }
    void memberRemoved(MObject&) override { ++memberRemovedCalls; }

    MString getInitialRep(const MObject&, bool& hasInitialRep, MStatus* status) const override {
        hasInitialRep = true;
        if (status) *status = MS::kSuccess;
        return MString("initialRep");
    }

    MString deprecatedInitialRep(MStatus* status) { return MPxAssembly::getInitialRep(MObject(), status); }
    MStatus setDoNotWriteForTest(bool flag) { return this->setDoNotWrite(flag); }
    bool doNotWriteForTest(MStatus* status = 0) const { return this->doNotWrite(status); }

    std::map<std::string, std::string> reps;
    std::map<std::string, std::string> labels;
    std::string active;
    std::string lastInput;
    std::string lastType;
    std::vector<std::string> order;
    int createCalls = 0;
    int deleteCalls = 0;
    int deleteAllCalls = 0;
    int activateRepCalls = 0;
    int inactivateRepCalls = 0;
    int postActivateCalls = 0;
    int preApplyCalls = 0;
    int preUnapplyCalls = 0;
    int postApplyCalls = 0;
    int postUnapplyCalls = 0;
    int beforeSaveCalls = 0;
    int postLoadCalls = 0;
    int memberAddedCalls = 0;
    int memberRemovedCalls = 0;
    bool failActivate = false;
    bool failInactivate = false;
    bool activatingDuringActivate = false;
    bool activatingDuringInactivate = false;
    bool activatingDuringPostActivate = false;
    bool activatingDuringPreApply = false;
    bool activatingDuringPreUnapply = false;
    bool activatingDuringPostApply = false;
    bool activatingDuringPostUnapply = false;
};

static bool hasOrder(const TestAssembly& assembly, const char* first, const char* second) {
    for (size_t i = 0; i < assembly.order.size(); ++i)
        if (assembly.order[i] == first) {
            for (size_t j = i + 1; j < assembly.order.size(); ++j)
                if (assembly.order[j] == second) return true;
            return false;
        }
    return false;
}

int main() {
    CHECK(std::string(MPxAssembly::className()) == "MPxAssembly");

    TestAssembly assembly;
    CHECK(assembly.type() == MPxNode::kAssembly);
    CHECK(!assembly.activating());
    CHECK(!assembly.supportsEdits());
    CHECK(!assembly.supportsMemberChanges());
    CHECK(!assembly.canRepApplyEdits(MString("any")));
    CHECK(!assembly.handlesAddEdits());
    CHECK(assembly.addEdits() == MS::kFailure);

    const MString defaultNamespace = assembly.getRepNamespace();
    CHECK(std::string(defaultNamespace.asChar()).find("_NS") != std::string::npos);
    assembly.updateRepNamespace(MString("customNamespace"));
    CHECK(std::string(assembly.getRepNamespace().asChar()) == "customNamespace");

    MStatus status = MS::kFailure;
    bool hasInitialRep = true;
    CHECK(assembly.MPxAssembly::getInitialRep(MObject(), hasInitialRep, &status).length() == 0);
    CHECK(!hasInitialRep);
    CHECK(status == MS::kSuccess);
    status = MS::kFailure;
    CHECK(std::string(assembly.getInitialRep(MObject(), hasInitialRep, &status).asChar()) == "initialRep");
    CHECK(hasInitialRep);
    CHECK(status == MS::kSuccess);
    status = MS::kFailure;
    CHECK(assembly.deprecatedInitialRep(&status).length() == 0);
    CHECK(status == MS::kSuccess);

    MString created = assembly.createRepresentation(MString("inputText"), MString("typeA"), MString("repA"), 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(created.asChar()) == "repA");
    CHECK(assembly.createCalls == 1);
    CHECK(assembly.lastInput == "inputText");
    CHECK(assembly.lastType == "typeA");
    CHECK(std::string(assembly.getRepType(MString("repA")).asChar()) == "typeA");
    CHECK(std::string(assembly.getRepLabel(MString("repA")).asChar()) == "repA");
    CHECK(assembly.getRepresentations(&status).length() == 1);
    CHECK(status == MS::kSuccess);
    CHECK(assembly.repTypes().length() == 2);
    CHECK(!assembly.isActive(MString("repA")));

    CHECK(assembly.activate(MString("repA")));
    CHECK(std::string(assembly.getActive().asChar()) == "repA");
    CHECK(assembly.isActive(MString("repA")));
    CHECK(assembly.activateRepCalls == 1);
    CHECK(assembly.inactivateRepCalls == 1);
    CHECK(assembly.postActivateCalls == 1);
    CHECK(assembly.preApplyCalls == 1);
    CHECK(assembly.postApplyCalls == 1);
    CHECK(assembly.preUnapplyCalls == 1);
    CHECK(assembly.postUnapplyCalls == 1);
    CHECK(assembly.activatingDuringActivate);
    CHECK(assembly.activatingDuringInactivate);
    CHECK(!assembly.activatingDuringPostActivate);
    CHECK(!assembly.activatingDuringPreApply);
    CHECK(!assembly.activatingDuringPostApply);
    CHECK(assembly.activatingDuringPreUnapply);
    CHECK(assembly.activatingDuringPostUnapply);
    CHECK(hasOrder(assembly, "inactivateRep", "activateRep"));
    CHECK(hasOrder(assembly, "activateRep", "postActivateRep"));
    CHECK(hasOrder(assembly, "postActivateRep", "preApplyEdits"));
    CHECK(hasOrder(assembly, "preApplyEdits", "postApplyEdits"));
    CHECK(!assembly.activating());

    CHECK(assembly.setRepLabel(MString("repA"), MString("Representation A")) == MS::kSuccess);
    CHECK(std::string(assembly.getRepLabel(MString("repA")).asChar()) == "Representation A");
    CHECK(std::string(assembly.setRepName(MString("repA"), MString("repB"), &status).asChar()) == "repB");
    CHECK(status == MS::kSuccess);
    CHECK(assembly.getRepType(MString("repB")) == MString("typeA"));
    CHECK(assembly.getRepLabel(MString("repB")) == MString("Representation A"));

    assembly.failActivate = true;
    CHECK(!assembly.activate(MString("repB")));
    CHECK(!assembly.activating());
    assembly.failActivate = false;

    assembly.failInactivate = true;
    CHECK(!assembly.activate(MString("repB")));
    CHECK(!assembly.activating());
    assembly.failInactivate = false;

    CHECK(assembly.performActivate(MString("repB")));
    CHECK(std::string(assembly.getActive().asChar()) == "repB");
    CHECK(assembly.performInactivate());
    CHECK(assembly.getActive().length() == 0);

    CHECK(assembly.deleteRepresentation(MString("repB")) == MS::kSuccess);
    CHECK(assembly.getRepresentations().length() == 0);
    CHECK(assembly.createRepresentation(MString(), MString("typeB"), MString("repC"), 0, &status) == MString("repC"));
    CHECK(assembly.deleteAllRepresentations() == MS::kSuccess);
    CHECK(assembly.getRepresentations().length() == 0);

    CHECK(assembly.setExistWithoutInConnections(false) == MS::kSuccess);
    CHECK(assembly.existWithoutInConnections() == true);
    CHECK(assembly.setExistWithoutOutConnections(false) == MS::kSuccess);
    CHECK(assembly.existWithoutOutConnections() == true);
    CHECK(assembly.thisMObject().isNull());
    CHECK(assembly.typeName().length() == 0);
    CHECK(assembly.name().length() == 0);
    CHECK(assembly.typeId().id() == 0);

    int instance = 0;
    CHECK(assembly.getInstancePtr() == 0);
    assembly.setInstancePtr(&instance);
    CHECK(assembly.getInstancePtr() == &instance);

    CHECK(assembly.addSetAttrEdit(MString("a"), MString("n.a"), MString("1")) == MS::kFailure);
    CHECK(assembly.addConnectAttrEdit(MString("a"), MString("n.a"), MString("m.b")) == MS::kFailure);
    CHECK(assembly.addDisconnectAttrEdit(MString("a"), MString("n.a"), MString("m.b")) == MS::kFailure);
    CHECK(assembly.addDeleteAttrEdit(MString("a"), MString("n"), MString("a")) == MS::kFailure);
    CHECK(assembly.addAddAttrEdit(MString("a"), MString("n"), MString("long"), MString("short"), MString()) == MS::kFailure);
    CHECK(assembly.addParentEdit(MString("a"), MString("child"), MString("parent"), MString()) == MS::kFailure);

    CHECK(assembly.setDoNotWriteForTest(true) == MS::kSuccess);
    CHECK(assembly.doNotWriteForTest() == true);
    CHECK(assembly.setDoNotWriteForTest(false) == MS::kSuccess);
    CHECK(assembly.doNotWriteForTest() == false);

    assembly.beforeSave();
    assembly.postLoad();
    MObject member;
    assembly.memberAdded(member);
    assembly.memberRemoved(member);
    CHECK(assembly.beforeSaveCalls == 1);
    CHECK(assembly.postLoadCalls == 1);
    CHECK(assembly.memberAddedCalls == 1);
    CHECK(assembly.memberRemovedCalls == 1);
    return 0;
}
