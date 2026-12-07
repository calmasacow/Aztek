// MNamespace: the namespace tree, name validation and the string helpers.

#include <maya/MNamespace.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MNamespace::className()) == "MNamespace");
    MStatus status = MS::kFailure;
    CHECK(MNamespace::rootNamespace(&status) == MString(":") && status == MS::kSuccess);
    CHECK(MNamespace::currentNamespace(&status) == MString(":") && status == MS::kSuccess);
    CHECK(MNamespace::parentNamespace(&status).length() == 0 && status == MS::kFailure);
    CHECK(!MNamespace::relativeNames());
    CHECK(MNamespace::validateName("@name@space@") == MString("name_space_"));
    CHECK(MNamespace::validateName("123").length() == 0);
    CHECK(MNamespace::makeNamepathAbsolute("a:b::c:") == MString(":a:b:c"));
    CHECK(MNamespace::getNamespaceFromName("a:b:c:ball") == MString("a:b:c"));
    CHECK(MNamespace::stripNamespaceFromName("a:b:c:ball") == MString("ball"));
    CHECK(MNamespace::getNamespaceFromName("").length() == 0);

    CHECK(MNamespace::addNamespace("a") == MS::kSuccess);
    CHECK(MNamespace::namespaceExists(":a", &status) && status == MS::kSuccess);
    CHECK(MNamespace::addNamespace("a") == MS::kInvalidParameter);
    CHECK(MNamespace::setCurrentNamespace(":a") == MS::kSuccess);
    CHECK(MNamespace::currentNamespace() == MString(":a"));
    CHECK(MNamespace::parentNamespace() == MString(":"));
    CHECK(MNamespace::addNamespace("b") == MS::kSuccess);
    CHECK(MNamespace::addNamespace("c:d") == MS::kSuccess);
    CHECK(MNamespace::namespaceExists(":a:b"));
    CHECK(MNamespace::namespaceExists(":a:c:d"));

    MStringArray direct = MNamespace::getNamespaces(false, &status);
    CHECK(status == MS::kSuccess);
    CHECK(direct.length() == 2);
    MStringArray recursive = MNamespace::getNamespaces(true);
    CHECK(recursive.length() == 3);
    MStringArray children = MNamespace::getNamespaces(MString(":a"), false);
    CHECK(children.length() == 2);
    MStringArray missing = MNamespace::getNamespaces(":missing", false, &status);
    CHECK(missing.length() == 0 && status == MS::kInvalidParameter);

    CHECK(MNamespace::removeNamespace(":a:c", false) == MS::kFailure);
    CHECK(MNamespace::removeNamespace(":a:c", true) == MS::kSuccess);
    CHECK(!MNamespace::namespaceExists(":a:c:d"));
    CHECK(MNamespace::renameNamespace(":a:b", "bb") == MS::kSuccess);
    CHECK(MNamespace::namespaceExists(":a:bb"));
    CHECK(MNamespace::renameNamespace(":a:bb", "a:b") == MS::kFailure);
    MString root(":");
    CHECK(MNamespace::renameNamespace(":a:bb", "cc", &root) == MS::kSuccess);
    CHECK(MNamespace::namespaceExists(":cc"));

    CHECK(MNamespace::setRelativeNames(true) == MS::kSuccess);
    CHECK(MNamespace::relativeNames());
    CHECK(MNamespace::setRelativeNames(false) == MS::kSuccess);
    CHECK(!MNamespace::relativeNames());
    CHECK(MNamespace::setCurrentNamespace(MNamespace::rootNamespace()) == MS::kSuccess);
    CHECK(MNamespace::currentNamespace() == MString(":"));
    CHECK(MNamespace::getNamespaceObjects(":cc", false, &status).length() == 0 && status == MS::kSuccess);
    CHECK(MNamespace::getNamespaceObjects(":missing", false, &status).length() == 0 && status == MS::kInvalidParameter);
    CHECK(MNamespace::removeNamespace(":") == MS::kFailure);
    return 0;
}
