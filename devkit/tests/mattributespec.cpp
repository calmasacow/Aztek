// MAttributeSpec: a name and its array dimensions.

#include <maya/MAttributeSpec.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAttributeSpec::className()) == "MAttributeSpec");
    MAttributeSpec empty;
    CHECK(empty.name().length() == 0);
    CHECK(empty.dimensions() == 0);

    MAttributeSpec fromChars("translateX");
    CHECK(fromChars.name() == MString("translateX"));
    MAttributeSpec fromString(MString("rotateY"));
    CHECK(fromString.name() == MString("rotateY"));
    fromString.setName("scaleZ");
    CHECK(fromString.name() == MString("scaleZ"));
    fromString.setDimensions(3);
    CHECK(fromString.dimensions() == 3);
    fromString.setDimensions(-1);
    CHECK(fromString.dimensions() == 3);

    MAttributeSpec copy(fromString);
    CHECK(copy == fromString);
    copy.setName("other");
    CHECK(!(copy == fromString));
    MAttributeSpec assigned;
    assigned = fromString;
    CHECK(assigned == fromString);
    CHECK(assigned[0].type() == MAttributeIndex::kInteger);
    CHECK(assigned[4].type() == MAttributeIndex::kInteger);
    return 0;
}
