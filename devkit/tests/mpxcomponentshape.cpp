#include <maya/MPxComponentShape.h>
#include <maya/MFnSingleIndexedComponent.h>
#include <maya/MObjectArray.h>
#include <maya/MSelectionList.h>
#include <maya/MVectorArray.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxComponentShape shape;
    CHECK(shape.getControlPoints() != 0);
    CHECK(shape.getControlPoints()->length() == 0);

    MVectorArray points;
    points.append(MVector(1.0, 2.0, 3.0));
    points.append(MVector(4.0, 5.0, 6.0));
    CHECK(shape.setControlPoints(&points) == MS::kSuccess);
    CHECK(shape.getControlPoints()->length() == 2);
    CHECK((*shape.getControlPoints())[1] == MVector(4.0, 5.0, 6.0));
    CHECK(shape.setControlPoints(0) == MS::kInvalidParameter);
    CHECK(shape.getControlPoints()->length() == 2);

    MObjectArray components;
    shape.transformUsing(MMatrix::identity, components);
    MPointArray cache;
    shape.transformUsing(MMatrix::identity, components, MPxSurfaceShape::kNoPointCaching, &cache);

    CHECK(shape.match(MSelectionMask(MSelectionMask::kSelectObjectsMask), components));
    CHECK(!shape.match(MSelectionMask(MSelectionMask::kSelectMeshVerts), components));
    CHECK(shape.localShapeInAttr() == MPxSurfaceShape::mControlPoints);

    MObject group = shape.createFullVertexGroup();
    CHECK(!group.isNull());
    CHECK(group.hasFn(MFn::kSingleIndexedComponent));

    MFnSingleIndexedComponent component;
    MObject selected = component.create(MFn::kMeshVertComponent);
    component.addElement(1);
    MSelectionList list;
    shape.componentToPlugs(selected, list);
    return 0;
}
