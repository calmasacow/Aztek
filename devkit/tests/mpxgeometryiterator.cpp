// MPxGeometryIterator: component and whole-geometry traversal, counters and default geometry hooks.

#include <maya/MPxGeometryIterator.h>
#include <maya/MPxSurfaceShape.h>
#include <maya/MFnSingleIndexedComponent.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MObject componentWith(int first, int second = -1) {
    MFnSingleIndexedComponent fn;
    MObject component = fn.create(MFn::kMeshVertComponent);
    fn.addElement(first);
    if (second >= 0) fn.addElement(second);
    return component;
}

int main() {
    CHECK(std::strcmp(MPxGeometryIterator::className(), "MPxGeometryIterator") == 0);

    MObject one = componentWith(4, 9);
    MObjectArray list;
    list.append(one);
    list.append(componentWith(7));

    int geometry = 0;
    MPxGeometryIterator byList(&geometry, list);
    CHECK(byList.geometry() == &geometry);
    CHECK(byList.iteratorCount() == 2);
    CHECK(byList.index() == 0);
    CHECK(!byList.isDone());

    MObject current;
    byList.component(current);
    CHECK(!current.isNull());

    CHECK(byList.next() == MS::kSuccess);
    CHECK(byList.index() == 1 && !byList.isDone());
    byList.component(current);
    CHECK(!current.isNull());

    CHECK(byList.next() == MS::kSuccess);
    CHECK(byList.index() == 2 && byList.isDone());
    byList.reset();
    CHECK(byList.index() == 0 && !byList.isDone());

    MObject single = componentWith(3);
    MPxGeometryIterator oneComponent(0, single);
    CHECK(oneComponent.geometry() == 0);
    CHECK(oneComponent.iteratorCount() == 1);
    CHECK(!oneComponent.isDone());
    CHECK(oneComponent.next() == MS::kSuccess && oneComponent.isDone());

    MObject none;
    MPxGeometryIterator whole(&geometry, none);
    CHECK(whole.iteratorCount() == 0);
    CHECK(whole.isDone());
    whole.setMaxPoints(3);
    CHECK(whole.maxPoints() == 3 && !whole.isDone());
    CHECK(whole.currentPoint() == 0);
    whole.setCurrentPoint(2);
    CHECK(whole.currentPoint() == 2);
    CHECK(whole.next() == MS::kSuccess && whole.isDone());
    whole.setMaxPoints(5);
    CHECK(whole.iteratorCount() == 5 && !whole.isDone());

    CHECK(!whole.hasPoints());
    CHECK(!whole.hasNormals());
    MPxGeometryIterator& base = whole;
    CHECK(base.hasPoints() == false && base.hasNormals() == false);
    CHECK(base.indexUnsimplified() == 0);

    MPoint p = whole.point();
    CHECK(p.x == 0.0 && p.y == 0.0 && p.z == 0.0);
    MPoint moved(1, 2, 3);
    whole.setPoint(moved);
    MPoint next(4, 5, 6);
    CHECK(whole.setPointGetNext(next) == 0);

    MPxSurfaceShape shape;
    whole.setObject(shape);

    MPxGeometryIterator* owned = new MPxGeometryIterator(&geometry, list);
    delete owned;
    return 0;
}
