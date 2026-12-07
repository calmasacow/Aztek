// MAttributeIndex: the integer and float forms, ranges and the status-checked accessors.

#include <maya/MAttributeIndex.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAttributeIndex::className()) == "MAttributeIndex");
    MAttributeIndex empty;
    int intValue = 0;
    double doubleValue = 0.0;
    CHECK(empty.type() == MAttributeIndex::kInteger);
    CHECK(!empty.hasRange());
    CHECK(!empty.hasValidRange());
    CHECK(!empty.isBounded());
    CHECK(empty.getValue(intValue) == MS::kFailure);
    CHECK(empty.getValue(doubleValue) == MS::kFailure);

    MAttributeIndex integer(7);
    CHECK(integer.type() == MAttributeIndex::kInteger);
    CHECK(integer.getValue(intValue) == MS::kSuccess && intValue == 7);
    CHECK(integer.getValue(doubleValue) == MS::kFailure);

    MAttributeIndex floating(1.5);
    CHECK(floating.type() == MAttributeIndex::kFloat);
    CHECK(floating.getValue(doubleValue) == MS::kSuccess && doubleValue == 1.5);
    CHECK(floating.getValue(intValue) == MS::kFailure);

    MAttributeIndex range;
    CHECK(range.setType(MAttributeIndex::kInteger) == MS::kSuccess);
    CHECK(range.setLower(2) == MS::kSuccess);
    CHECK(range.setUpper(9) == MS::kSuccess);
    CHECK(range.hasLowerBound());
    CHECK(range.hasUpperBound());
    CHECK(range.hasRange());
    CHECK(range.hasValidRange());
    CHECK(range.isBounded());
    CHECK(range.getLower(intValue) == MS::kSuccess && intValue == 2);
    CHECK(range.getUpper(intValue) == MS::kSuccess && intValue == 9);
    double d = 0;
    CHECK(range.getLower(d) == MS::kFailure);
    CHECK(range.getUpper(d) == MS::kFailure);
    CHECK(range.getValue(intValue) == MS::kFailure);

    MAttributeIndex badRange;
    badRange.setLower(5);
    badRange.setUpper(3);
    CHECK(!badRange.hasValidRange());

    MAttributeIndex assigned;
    assigned = range;
    CHECK(assigned == range);
    CHECK(assigned != integer);
    return 0;
}
