// MAttributeSpecArray: specifications kept in order, edited, copied and iterated.

#include <maya/MAttributeSpecArray.h>
#include <maya/MAttributeSpec.h>
#include <maya/MAttributeIndex.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAttributeIndex::className()) == "MAttributeIndex");
    CHECK(std::string(MAttributeSpec::className()) == "MAttributeSpec");
    CHECK(std::string(MAttributeSpecArray::className()) == "MAttributeSpecArray");

    MAttributeIndex number(3);
    CHECK(number.type() == MAttributeIndex::kInteger);
    int value = 0;
    CHECK(number.getValue(value) == MS::kSuccess && value == 3);
    CHECK(number.setType(MAttributeIndex::kFloat) == MS::kSuccess);
    CHECK(number.type() == MAttributeIndex::kFloat);
    CHECK(number.setValue(1.5) == MS::kSuccess);
    double wide = 0.0;
    CHECK(number.getValue(wide) == MS::kSuccess && wide == 1.5);
    CHECK(number.setLower(1) == MS::kSuccess);
    CHECK(number.setUpper(4.0) == MS::kSuccess);
    CHECK(number.hasRange() && number.isBounded() && number.hasValidRange());
    CHECK(number.getLower(value) == MS::kSuccess && value == 1);
    CHECK(number.getUpper(wide) == MS::kSuccess && wide == 4.0);
    MAttributeIndex rangeCopy(number);
    CHECK(rangeCopy == number && !(rangeCopy != number));

    MAttributeSpec foo("foo");
    CHECK(std::string(foo.name().asChar()) == "foo");
    CHECK(foo.dimensions() == 0);
    foo.setDimensions(2);
    CHECK(foo.dimensions() == 2);
    CHECK(foo[0].type() == MAttributeIndex::kInteger);
    MAttributeSpec named(MString("bar"));
    named.setName("baz");
    CHECK(std::string(named.name().asChar()) == "baz");
    MAttributeSpec specCopy(foo);
    CHECK(specCopy == foo);

    MAttributeSpecArray empty;
    CHECK(empty.length() == 0);
    MAttributeSpecArray sized(2, foo);
    CHECK(sized.length() == 2);
    CHECK(std::string(sized[1].name().asChar()) == "foo");
    CHECK(std::string(sized[9].name().asChar()) == "");

    MAttributeSpecArray specs;
    CHECK(specs.setLength(2) == MS::kSuccess);
    CHECK(specs.set(foo, 0) == MS::kSuccess);
    CHECK(specs.set(named, 1) == MS::kSuccess);
    CHECK(specs.set(foo, 2) == MS::kFailure);
    CHECK(std::string(specs[0].name().asChar()) == "foo");

    CHECK(specs.insert(named, 1) == MS::kSuccess);
    CHECK(specs.append(foo) == MS::kSuccess);
    CHECK(specs.length() == 4);
    CHECK(specs.remove(1) == MS::kSuccess);
    CHECK(specs.remove(99) == MS::kFailure);
    CHECK(specs.length() == 3);

    specs.setSizeIncrement(4);
    CHECK(specs.sizeIncrement() == 4);

    MAttributeSpecArray copied(specs);
    CHECK(copied.length() == specs.length());
    MAttributeSpecArray assigned;
    CHECK(assigned.copy(specs) == MS::kSuccess);
    assigned = sized;
    CHECK(assigned.length() == 2);

    unsigned int walked = 0;
    for (MAttributeSpecArray::Iterator it = specs.begin(); it != specs.end(); ++it) ++walked;
    CHECK(walked == specs.length());
    const MAttributeSpecArray& view = specs;
    walked = 0;
    for (MAttributeSpecArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == specs.length());
    CHECK(view.begin() != view.end());

    CHECK(specs.clear() == MS::kSuccess);
    CHECK(specs.length() == 0);
    return 0;
}
