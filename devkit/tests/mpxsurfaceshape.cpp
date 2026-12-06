// MPxSurfaceShape: draw-database, geometry, selection and display queries.

#include <maya/MEvaluationNode.h>
#include <maya/MMatrix.h>
#include <maya/MObjectArray.h>
#include <maya/MPointArray.h>
#include <maya/MPxSurfaceShape.h>
#include <maya/MSelectionList.h>
#include <maya/MTransformationMatrix.h>
#include <maya/MVectorArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MPxSurfaceShape::className()) == "MPxSurfaceShape");
    CHECK(MPxSurfaceShape::kNoPointCaching == MPxSurfaceShape::MVertexCachingMode(0));
    CHECK(MPxSurfaceShape::kSavePoints == MPxSurfaceShape::MVertexCachingMode(1));
    CHECK(MPxSurfaceShape::kRestorePoints == MPxSurfaceShape::MVertexCachingMode(2));
    CHECK(MPxSurfaceShape::kUpdatePoints == MPxSurfaceShape::MVertexCachingMode(3));
    CHECK(MPxSurfaceShape::kTransformOriginalPoints == MPxSurfaceShape::MVertexCachingMode(4));
    CHECK(MPxSurfaceShape::kNormal == MPxSurfaceShape::MVertexOffsetMode(0));
    CHECK(MPxSurfaceShape::kUVNTriad == MPxSurfaceShape::MVertexOffsetMode(3));
    CHECK(MPxSurfaceShape::kObjectChanged == MPxSurfaceShape::MChildChanged(0));
    CHECK(MPxSurfaceShape::kBoundingBoxChanged == MPxSurfaceShape::MChildChanged(1));

    MPxSurfaceShape shape;
    CHECK(shape.type() == MPxNode::kSurfaceShape);
    CHECK(!shape.isBounded());
    CHECK(!shape.evalNodeAffectsDrawDb(MEvaluationNode()));

    MObjectArray components;
    MPointArray cache;
    shape.transformUsing(MMatrix::identity, components, MPxSurfaceShape::kNoPointCaching, &cache);
    MTransformationMatrix xform;
    shape.weightedTransformUsing(xform, 0, components, MPxSurfaceShape::kNoPointCaching, &cache, 0);

    MObject component;
    MVectorArray directions;
    CHECK(!shape.vertexOffsetDirection(component, directions, MPxSurfaceShape::kNormal, true));
    CHECK(directions.length() == 0);
    CHECK(shape.newControlPointComponent().isNull());

    MAttributeSpecArray specs;
    MSelectionList items, matched;
    CHECK(shape.matchComponent(items, specs, matched) == MPxSurfaceShape::kMatchNone);
    CHECK(shape.renderGroupComponentType() == MFn::kInvalid);
    CHECK(!shape.canMakeLive());

    MPoint hit;
    MVector normal;
    CHECK(!shape.closestPoint(MPoint(), MVector(0, 1, 0), hit, normal, true));
    shape.closestPoint(MPoint(), hit);
    CHECK(!shape.pointAtParm(MPoint(), hit));

    MObject componentsObject;
    CHECK(shape.geometryIteratorSetup(components, componentsObject, false) == 0);
    CHECK(!shape.acceptsGeometryIterator());
    CHECK(!shape.acceptsGeometryIterator(componentsObject, true, true));

    CHECK(shape.activeComponents().length() == 0);
    CHECK(!shape.hasActiveComponents());
    CHECK(shape.isRenderable());
    shape.setRenderable(false);
    CHECK(!shape.isRenderable());
    shape.setRenderable(true);
    CHECK(shape.isRenderable());

    MPlug plug;
    CHECK(!shape.convertToTweakNodePlug(plug));
    shape.childChanged(MPxSurfaceShape::kObjectChanged);
    shape.childChanged();
    CHECK(!shape.localShapeInAttr().isNull() == false);
    return 0;
}
