// Tests MDagPath's sub-path and draw override surface through the public kit header.
#include <maya/MDagPath.h>
#include <maya/MDagPathArray.h>
#include <maya/MTransformationMatrix.h>

#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

int main() {
    MDagPath empty;
    MStatus status = MS::kSuccess;
    check(empty.pathCount(&status) == 0 && status == MS::kFailure, "an empty path counts no sub-paths");

    MDagPath out;
    check(empty.getPath(out) == MS::kFailure, "an empty path has no sub-path to return");

    status = MS::kSuccess;
    check(!empty.isTemplated(&status) && status == MS::kFailure, "an empty path is not templated");

    MDAGDrawOverrideInfo none = empty.getDrawOverrideInfo();
    check(!none.fOverrideEnabled && none.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeNormal,
          "an empty path has no draw override");
    check(none.fLOD == MDAGDrawOverrideInfo::kLODFull && none.fEnableShading && none.fEnableTexturing
              && none.fEnableVisible && none.fPlaybackVisible,
          "an empty path keeps the full display defaults");

    MDagPathArray below;
    check(empty.getAllPathsBelow(below) == MS::kInvalidParameter && below.length() == 0,
          "an empty path has nothing below it");

    MDagPath known = MDagPath::azOf(42);
    status = MS::kFailure;
    check(known.pathCount(&status) == 1 && status == MS::kSuccess, "a path to a known node counts one sub-path");
    check(known.getPath(out, 0) == MS::kSuccess && out == known, "the zero'th sub-path is the path itself");
    check(known.getPath(out, 1) == MS::kInvalidParameter, "a second sub-path is out of range");

    status = MS::kFailure;
    check(!known.isTemplated(&status) && status == MS::kSuccess, "a node without a template attribute is not templated");
    MDAGDrawOverrideInfo info = known.getDrawOverrideInfo();
    check(!info.fOverrideEnabled && info.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeNormal,
          "a node without override attributes keeps the defaults");

    MTransformationMatrix matrix;
    check(MDagPath::matchTransform(known, known, MDagPath(), matrix) == MS::kFailure,
          "matchTransform refuses a path the scene does not know");

    MDAGDrawOverrideInfo made;
    check(made.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeNormal && made.fLOD == MDAGDrawOverrideInfo::kLODFull,
          "a new draw override info starts normal and full");
    made.fOverrideEnabled = true;
    made.fDisplayType = MDAGDrawOverrideInfo::kDisplayTypeTemplate;
    made.fLOD = MDAGDrawOverrideInfo::kLODBoundingBox;
    made.fEnableShading = false;
    made.fPlaybackVisible = false;
    check(made.fDisplayType == MDAGDrawOverrideInfo::kDisplayTypeTemplate && made.fLOD == MDAGDrawOverrideInfo::kLODBoundingBox
              && !made.fEnableShading && !made.fPlaybackVisible,
          "the draw override info keeps the values it is given");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MDagPath: all checks passed\n");
    return 0;
}
