// MMeshSmoothOptions: defaults, every setter and getter, the enum values and copying an options object.

#include "aztek/kit/all.h"

#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <cmath>
#include <string>

static bool close(float a, float b) { return std::fabs(a - b) < 1e-6f; }

int main() {
    MMeshSmoothOptions o;
    assert(o.divisions() == 1);
    assert(close(o.smoothness(), 1.0f));
    assert(!o.smoothUVs());
    assert(!o.propEdgeHardness());
    assert(!o.keepBorderEdge());
    assert(!o.keepHardEdge());
    assert(o.openSubdivSmoothTriangles());
    assert(o.boundaryRule() == MMeshSmoothOptions::kLegacy);
    assert(o.openSubdivVertexBoundary() == MMeshSmoothOptions::kNone);
    assert(o.openSubdivFaceVaryingBoundary() == MMeshSmoothOptions::kNone);
    assert(o.openSubdivCreaseMethod() == MMeshSmoothOptions::kNormal);
    assert(o.subdivisionType() == MMeshSmoothOptions::kCatmullClark);

    MStatus st = MS::kFailure;
    o.setDivisions(3, &st);
    assert(st == MS::kSuccess && o.divisions() == 3);
    o.setSmoothness(0.75f, &st);
    assert(st == MS::kSuccess && close(o.smoothness(), 0.75f));
    o.setSmoothUVs(true, &st);
    assert(st == MS::kSuccess && o.smoothUVs());
    o.setPropEdgeHardness(true, &st);
    assert(st == MS::kSuccess && o.propEdgeHardness());
    o.setKeepBorderEdge(true, &st);
    assert(st == MS::kSuccess && o.keepBorderEdge());
    o.setKeepHardEdge(true, &st);
    assert(st == MS::kSuccess && o.keepHardEdge());
    o.setOpenSubdivSmoothTriangles(false, &st);
    assert(st == MS::kSuccess && !o.openSubdivSmoothTriangles());
    o.setBoundaryRule(MMeshSmoothOptions::kCreaseEdge, &st);
    assert(st == MS::kSuccess && o.boundaryRule() == MMeshSmoothOptions::kCreaseEdge);
    o.setOpenSubdivVertexBoundary(MMeshSmoothOptions::kSharpEdges, &st);
    assert(st == MS::kSuccess && o.openSubdivVertexBoundary() == MMeshSmoothOptions::kSharpEdges);
    o.setOpenSubdivFaceVaryingBoundary(MMeshSmoothOptions::kAlwaysSharp, &st);
    assert(st == MS::kSuccess && o.openSubdivFaceVaryingBoundary() == MMeshSmoothOptions::kAlwaysSharp);
    o.setOpenSubdivCreaseMethod(MMeshSmoothOptions::kChaikin, &st);
    assert(st == MS::kSuccess && o.openSubdivCreaseMethod() == MMeshSmoothOptions::kChaikin);
    o.setSubdivisionType(MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive, &st);
    assert(st == MS::kSuccess && o.subdivisionType() == MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive);

    MMeshSmoothOptions copied;
    copied.copy(o);
    assert(copied.divisions() == 3);
    assert(close(copied.smoothness(), 0.75f));
    assert(copied.smoothUVs() && copied.propEdgeHardness() && copied.keepBorderEdge() && copied.keepHardEdge());
    assert(!copied.openSubdivSmoothTriangles());
    assert(copied.boundaryRule() == MMeshSmoothOptions::kCreaseEdge);
    assert(copied.openSubdivVertexBoundary() == MMeshSmoothOptions::kSharpEdges);
    assert(copied.openSubdivFaceVaryingBoundary() == MMeshSmoothOptions::kAlwaysSharp);
    assert(copied.openSubdivCreaseMethod() == MMeshSmoothOptions::kChaikin);
    assert(copied.subdivisionType() == MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive);

    assert(std::string(MMeshSmoothOptions::className()) == "MMeshSmoothOptions");
    return 0;
}
