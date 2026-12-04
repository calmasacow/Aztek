// MCommonSystemUtils: environment variables and directory creation for plug-ins.

#include <aztek/kit/base.h>

#include <cerrno>
#include <cstdlib>
#include <string>
#include <sys/stat.h>
#ifdef _WIN32
#include <direct.h>
#else
#include <unistd.h>
#endif

namespace {

bool directoryExists(const std::string& path) {
    struct stat st;
    if (stat(path.c_str(), &st) != 0) return false;
#ifdef _WIN32
    return (st.st_mode & _S_IFDIR) != 0;
#else
    return S_ISDIR(st.st_mode);
#endif
}

bool makeDirectoryPath(const std::string& path) {
    if (path.empty()) return false;
    if (directoryExists(path)) return true;
    const std::string::size_type slash = path.find_last_of("/\\");
    if (slash != std::string::npos && slash > 0) {
        std::string parent = path.substr(0, slash);
#ifdef _WIN32
        if (parent.size() == 2 && parent[1] == ':') {
            // A drive root already exists; do not try to create it.
        } else
#endif
        if (!parent.empty() && !makeDirectoryPath(parent)) return false;
    }
#ifdef _WIN32
    return _mkdir(path.c_str()) == 0 || errno == EEXIST;
#else
    return mkdir(path.c_str(), 0777) == 0 || errno == EEXIST;
#endif
}

} // namespace

MString MCommonSystemUtils::getEnv(const MString& variable, MStatus* ResultStatus) {
    MString result;
    if (variable.length() == 0) {
        if (ResultStatus) *ResultStatus = MS::kInvalidParameter;
        return result;
    }
    const char* value = std::getenv(variable.asChar());
    if (value) result = value;
    if (ResultStatus) *ResultStatus = MS::kSuccess;
    return result;
}

MStatus MCommonSystemUtils::getEnv(const MString& variable, MString& result) {
    result.clear();
    if (variable.length() == 0) return MS::kInvalidParameter;
    const char* value = std::getenv(variable.asChar());
    if (value) result = value;
    return MS::kSuccess;
}

MStatus MCommonSystemUtils::putEnv(const MString& variable, const MString& value) {
    if (variable.length() == 0) return MS::kInvalidParameter;
#ifdef _WIN32
    return _putenv_s(variable.asChar(), value.asChar()) == 0 ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
#else
    return setenv(variable.asChar(), value.asChar(), 1) == 0 ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
#endif
}

MStatus MCommonSystemUtils::makeDirectory(const MString& path) {
    if (path.length() == 0) return MS::kInvalidParameter;
    return makeDirectoryPath(path.asChar()) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

const char* MCommonSystemUtils::className() { return "MCommonSystemUtils"; }
