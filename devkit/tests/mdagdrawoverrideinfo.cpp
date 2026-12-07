// MDAGDrawOverrideInfo: the display and LOD enums and the per-path defaults.

#include <maya/MDAGDrawOverrideInfo.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MDAGDrawOverrideInfo info;
    CHECK(info.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeNormal);
    CHECK(info.fLOD == MDAGDrawOverrideInfo::kLODFull);
    CHECK(info.fDisplayType != MDAGDrawOverrideInfo::kDisplayTypeReference);
    CHECK(info.fDisplayType != MDAGDrawOverrideInfo::kDisplayTypeTemplate);
    CHECK(info.fLOD != MDAGDrawOverrideInfo::kLODBoundingBox);
    info.fDisplayType = MDAGDrawOverrideInfo::kDisplayTypeTemplate;
    info.fLOD = MDAGDrawOverrideInfo::kLODBoundingBox;
    CHECK(info.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeTemplate);
    CHECK(info.fLOD == MDAGDrawOverrideInfo::kLODBoundingBox);
    return 0;
}
