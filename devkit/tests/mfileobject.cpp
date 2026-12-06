// MFileObject: search paths, absolute paths and resolution.

#include <maya/MFileObject.h>
#include <cassert>
#include <cstdlib>
#include <string>

int main() {
    MFileObject file;
    assert(!file.isSet());
    assert(file.pathCount() == 0);

    assert(file.setRawPath("$HOME/one:$HOME/two/") == MS::kSuccess);
    assert(file.setRawName("mesh.ma") == MS::kSuccess);
    assert(file.isSet());
    assert(file.pathCount() == 2);
    assert(file.ithPath(0).length() > 1);
    assert(std::string(file.ithPath(0).asChar()).substr(0, 1) == "/");
    assert(std::string(file.ithPath(1).asChar()).find("two") != std::string::npos);
    assert(std::string(file.ithFullName(1).asChar()).find("mesh.ma") != std::string::npos);
    assert(!file.exists(0));
    assert(!file.exists(2));

    file.setResolveMethod(MFileObject::kExact);
    assert(file.resolveMethod() == MFileObject::kExact);
    file.setResolveMethod(MFileObject::kNone);
    assert(file.resolveMethod() == MFileObject::kNone);

    assert(MFileObject::isAbsolutePath("/tmp/file.ma"));
    assert(!MFileObject::isAbsolutePath("relative/file.ma"));
    assert(!MFileObject::isAbsolutePath(""));

    const MString resolved = MFileObject::getResolvedFullName(MString("$HOME/file.ma"));
    assert(std::string(resolved.asChar()).find("file.ma") != std::string::npos);
    assert(std::string(resolved.asChar()).substr(0, 1) == "/");

    bool exists = true;
    MFileObject::getResolvedFullName(MString("/tmp/opencode/absent-file"), exists);
    assert(!exists);
    return 0;
}
