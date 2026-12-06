#include <maya/MOpenCLInfo.h>
#include <maya/MStringArray.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    CHECK(MOpenCLInfo::createOpenCLCommandQueue() == 0);
    CHECK(!MOpenCLInfo::supportsDoublePrecision());
    MStringArray messages;
    MOpenCLInfo::appendMessage(&messages, "value %d", 4);
    CHECK(messages.length() == 1);
    CHECK(messages[0] == MString("value 4"));
    MOpenCLInfo::appendMessage(&messages, (const MStringResourceId*)0, 1);
    CHECK(messages.length() == 2);
    return 0;
}
