// MFnGeometryData: matrix, object groups and component tags.

#include <maya/MFnGeometryData.h>
#include <maya/MFnMeshData.h>
#include <maya/MFnSingleIndexedComponent.h>
#include <maya/MMatrix.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnGeometryData::className()) == "MFnGeometryData");
    CHECK(MFnGeometryData::kAuto == MFnGeometryData::ComponentTagCategory(0));
    CHECK(MFnGeometryData::kVerts != MFnGeometryData::kFaces);
    CHECK(MFnGeometryData::kEmptyGroup == MFnGeometryData::SubsetState(1));

    MStatus status = MS::kFailure;
    MFnMeshData dataMaker;
    MObject dataObject = dataMaker.create(&status);
    CHECK(status == MS::kSuccess && !dataObject.isNull());
    MFnGeometryData geom(dataObject, &status);
    CHECK(status == MS::kSuccess);

    MMatrix read;
    CHECK(geom.getMatrix(read) == MS::kSuccess && read.isEquivalent(MMatrix::identity, 1e-12));
    CHECK(geom.matrixIsIdentity(&status) && status == MS::kSuccess);
    CHECK(!geom.matrixIsNotIdentity(&status) && status == MS::kSuccess);
    MMatrix moved;
    moved[3][0] = 4.0;
    CHECK(geom.setMatrix(moved) == MS::kSuccess);
    CHECK(geom.matrixIsIdentity(&status) == false);
    CHECK(geom.matrixIsNotIdentity(&status) == true);
    CHECK(geom.getMatrix(read) == MS::kSuccess && read.isEquivalent(moved, 1e-12));

    CHECK(!geom.hasObjectGroup(7, &status));
    CHECK(geom.addObjectGroup(7) == MS::kSuccess);
    CHECK(geom.addObjectGroup(9) == MS::kSuccess);
    CHECK(geom.addObjectGroup(7) == MS::kFailure);
    CHECK(geom.objectGroupCount(&status) == 2 && status == MS::kSuccess);
    CHECK(geom.hasObjectGroup(7, &status) && status == MS::kSuccess);
    CHECK(geom.objectGroup(0, &status) == 7 && status == MS::kSuccess);
    CHECK(geom.objectGroup(1, &status) == 9 && status == MS::kSuccess);
    CHECK(geom.objectGroup(2, &status) == 0 && status == MStatus::kInvalidParameter);

    MFnSingleIndexedComponent componentMaker;
    MObject vertices = componentMaker.create(MFn::kMeshVertComponent, &status);
    CHECK(status == MS::kSuccess && !vertices.isNull());
    CHECK(componentMaker.addElement(2) == MS::kSuccess);
    CHECK(geom.setObjectGroupComponent(7, vertices) == MS::kSuccess);
    CHECK(geom.objectGroupType(7, &status) == MFn::kMeshVertComponent && status == MS::kSuccess);
    CHECK(geom.objectGroupSubsetState(7, &status) == MFnGeometryData::kPartialGroup && status == MS::kSuccess);
    CHECK(geom.objectGroupComponent(7, &status) == vertices && status == MS::kSuccess);
    CHECK(componentMaker.setCompleteData(8) == MS::kSuccess);
    CHECK(geom.addObjectGroupComponent(9, vertices) == MS::kSuccess);
    CHECK(geom.objectGroupSubsetState(9, &status) == MFnGeometryData::kCompleteGroup);
    MObject removed;
    CHECK(geom.removeObjectGroupComponent(9, removed) == MS::kSuccess);
    CHECK(geom.objectGroupSubsetState(9, &status) == MFnGeometryData::kEmptyGroup);
    CHECK(geom.changeObjectGroupId(7, 11) == MS::kSuccess);
    CHECK(!geom.hasObjectGroup(7) && geom.hasObjectGroup(11));
    CHECK(geom.removeObjectGroup(11) == MS::kSuccess);
    CHECK(geom.removeObjectGroup(11) == MS::kFailure);

    MFnMeshData otherMaker;
    MObject otherObject = otherMaker.create(&status);
    CHECK(geom.addObjectGroup(21) == MS::kSuccess);
    CHECK(geom.copyObjectGroups(otherObject) == MS::kSuccess);
    CHECK(!geom.hasObjectGroup(21) && geom.objectGroupCount() == 0);

    MStringArray keys;
    CHECK(geom.componentTags(keys) == MS::kSuccess && keys.length() == 0);
    CHECK(geom.addComponentTag("skin") == MS::kSuccess);
    CHECK(geom.addComponentTag("") == MStatus::kInvalidParameter);
    CHECK(geom.hasComponentTag("skin", &status) && status == MS::kSuccess);
    CHECK(geom.componentTags(keys) == MS::kSuccess && keys.length() == 1 && keys[0] == MString("skin"));
    CHECK(geom.setComponentTagContents("skin", vertices) == MS::kSuccess);
    CHECK(geom.componentTagType("skin", &status) == MFn::kMeshVertComponent && status == MS::kSuccess);
    CHECK(geom.componentTagCategory("skin", &status) == MFnGeometryData::kVerts && status == MS::kSuccess);
    CHECK(geom.componentTagContents("skin", &status) == vertices && status == MS::kSuccess);
    CHECK(geom.componentTagExpressionSubsetState("skin") == MFnGeometryData::kCompleteGroup);
    CHECK(geom.componentTagExpressionSubsetState("") == MFnGeometryData::kEmptyGroup);
    CHECK(geom.resolveComponentTagExpression("skin") == vertices);
    CHECK(geom.resolveComponentTagExpression("").isNull());
    CHECK(geom.renameComponentTag("skin", "deform") == MS::kSuccess);
    CHECK(!geom.hasComponentTag("skin") && geom.hasComponentTag("deform"));
    CHECK(geom.renameComponentTag("deform", "deform") == MS::kFailure);
    CHECK(geom.removeComponentTag("deform") == MS::kSuccess);
    CHECK(geom.removeComponentTag("deform") == MS::kFailure);

    MFnGeometryData empty;
    CHECK(empty.getMatrix(read) == MStatus::kInvalidParameter);
    CHECK(empty.addObjectGroup(1) == MStatus::kInvalidParameter);
    CHECK(empty.addComponentTag("x") == MStatus::kInvalidParameter);
    return 0;
}
