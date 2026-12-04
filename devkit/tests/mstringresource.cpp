// MStringResource: registering and retrieving string resources by id.

#include <maya/MStringResource.h>
#include <maya/MStringResourceId.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MStringResource resource;

    MStringResourceId missing("kitStringPlugin", "notRegistered", MString("unused"));
    MStatus status = MS::kSuccess;
    MString value = MStringResource::getString(missing, status);
    CHECK(status == MS::kFailure);
    CHECK(value.length() == 0);

    MStringResourceId greeting("kitStringPlugin", "greeting", MString("Hello from the kit"));
    CHECK(MStringResource::registerString(greeting) == MS::kSuccess);
    status = MS::kFailure;
    value = MStringResource::getString(greeting, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Hello from the kit");

    MStringResourceId greetingCopy(greeting);
    status = MS::kFailure;
    value = MStringResource::getString(greetingCopy, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Hello from the kit");

    MStringResourceId farewell("kitStringPlugin", "farewell", MString("Goodbye"));
    CHECK(MStringResource::registerString(farewell) == MS::kSuccess);
    status = MS::kFailure;
    value = MStringResource::getString(farewell, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Goodbye");
    status = MS::kFailure;
    value = MStringResource::getString(greeting, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Hello from the kit");

    MStringResourceId blank("kitStringPlugin", "blank", MString(""));
    CHECK(MStringResource::registerString(blank) == MS::kSuccess);
    status = MS::kSuccess;
    value = MStringResource::getString(blank, status);
    CHECK(status == MS::kFailure);
    CHECK(value.length() == 0);

    MStringResourceId otherPlugin("otherStringPlugin", "greeting", MString("Other"));
    CHECK(MStringResource::registerString(otherPlugin) == MS::kSuccess);
    status = MS::kFailure;
    value = MStringResource::getString(otherPlugin, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Other");
    status = MS::kFailure;
    value = MStringResource::getString(greeting, status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(value.asChar()) == "Hello from the kit");
    return 0;
}
