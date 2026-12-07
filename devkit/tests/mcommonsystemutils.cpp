// MCommonSystemUtils: environment lookup and update, directory creation and the class name.

#include <maya/MCommonSystemUtils.h>
#include <maya/MString.h>

#include <cstdio>
#include <cstdlib>
#include <string>
#include <sys/stat.h>
#ifdef _WIN32
#include <direct.h>
#include <process.h>
#ifndef S_ISDIR
#define S_ISDIR(m) (((m) & _S_IFDIR) == _S_IFDIR)
#endif
#define rmdir _rmdir
#else
#include <unistd.h>
#endif

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static long long pid() {
#ifdef _WIN32
    return static_cast<long long>(_getpid());
#else
    return static_cast<long long>(getpid());
#endif
}

static std::string withPid(const char* prefix) {
    return std::string(prefix) + std::to_string(pid());
}

int main() {
    CHECK(std::string(MCommonSystemUtils::className()) == "MCommonSystemUtils");

    const std::string variable = withPid("AZTEK_KIT_SYSTEM_UTILS_");
    const MString name(variable.c_str());

    MStatus status = MS::kFailure;
    MString value = MCommonSystemUtils::getEnv(name, &status);
    CHECK(status == MS::kSuccess);
    CHECK(value.length() == 0);

    MString out;
    CHECK(MCommonSystemUtils::getEnv(name, out) == MS::kSuccess);
    CHECK(out.length() == 0);

    CHECK(MCommonSystemUtils::putEnv(name, MString("first")) == MS::kSuccess);
    status = MS::kFailure;
    value = MCommonSystemUtils::getEnv(name, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "first");
    CHECK(MCommonSystemUtils::getEnv(name, out) == MS::kSuccess);
    CHECK(std::string(out.asChar()) == "first");

    CHECK(MCommonSystemUtils::putEnv(name, MString("second value")) == MS::kSuccess);
    CHECK(std::string(MCommonSystemUtils::getEnv(name).asChar()) == "second value");

    CHECK(MCommonSystemUtils::putEnv(MString(""), MString("x")) == MS::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(MCommonSystemUtils::getEnv(MString(""), &status).length() == 0);
    CHECK(status == MS::kInvalidParameter);
    CHECK(MCommonSystemUtils::getEnv(MString(""), out) == MS::kInvalidParameter);
    CHECK(out.length() == 0);
    CHECK(MCommonSystemUtils::makeDirectory(MString("")) == MS::kInvalidParameter);

#ifdef _WIN32
    const char* temp = std::getenv("TEMP");
    const std::string root = std::string(temp ? temp : ".") + "\\aztek_kit_system_utils_" + std::to_string(pid());
#else
    const std::string root = withPid("/tmp/aztek_kit_system_utils_");
#endif
    const std::string nested = root + "/one/two";
    CHECK(MCommonSystemUtils::makeDirectory(MString(nested.c_str())) == MS::kSuccess);
    struct stat st;
    CHECK(stat(nested.c_str(), &st) == 0 && S_ISDIR(st.st_mode));
    CHECK(MCommonSystemUtils::makeDirectory(MString(nested.c_str())) == MS::kSuccess);

    rmdir((nested).c_str());
    rmdir((root + "/one").c_str());
    rmdir(root.c_str());
    return 0;
}
