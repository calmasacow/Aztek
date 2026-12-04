#include <maya/MPxObjectSet.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MPxObjectSet::className()) == "MPxObjectSet");
    MPxObjectSet set;
    CHECK(set.type() == MPxNode::kObjectSet);
    CHECK(set.canBeDeleted(false));
    CHECK(set.canBeDeleted(true));
    CHECK(set.thisMObject().isNull());
    MObject attributes[] = {
        MPxObjectSet::dagSetMembers, MPxObjectSet::DNSetMembers, MPxObjectSet::memberWireframeColor,
        MPxObjectSet::annotation, MPxObjectSet::isLayer, MPxObjectSet::verticesOnlySet,
        MPxObjectSet::edgesOnlySet, MPxObjectSet::facetsOnlySet, MPxObjectSet::editPointsOnlySet,
        MPxObjectSet::renderableOnlySet, MPxObjectSet::partition, MPxObjectSet::groupNodes,
        MPxObjectSet::usedByNodes
    };
    CHECK(sizeof(attributes) / sizeof(attributes[0]) == 13);
    return 0;
}
