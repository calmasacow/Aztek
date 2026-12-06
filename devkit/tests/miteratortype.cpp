// MIteratorType filter and object-type storage, through the public kit header.
#include <maya/MIteratorType.h>

#include <cstdio>

static int failures = 0;
static void check(bool ok, const char* what) { if (!ok) { std::printf("FAIL %s\n", what); ++failures; } }

int main() {
    MStatus status = MS::kFailure;
    MIteratorType type(&status);
    check(status == MS::kSuccess, "construction succeeds");
    check(type.getObjectType(&status) == MIteratorType::kMObject && status == MS::kSuccess, "object type defaults to MObject");
    check(!type.filterListEnabled(), "no filter list by default");

    type.setObjectType(MIteratorType::kMDagPathObject, &status);
    check(status == MS::kSuccess && type.getObjectType() == MIteratorType::kMDagPathObject, "object type changes");

    MIntArray filters;
    filters.append((int)MFn::kTransform);
    filters.append((int)MFn::kMesh);
    type.setFilterList(filters, &status);
    check(status == MS::kSuccess && type.filterListEnabled(), "filter list becomes active");
    MIntArray out;
    check(type.getFilterList(out) == MS::kSuccess && out.length() == 2 && out[1] == (int)MFn::kMesh, "filter list reads back");

    type.setFilterType(MFn::kTransform, &status);
    check(status == MS::kSuccess && type.getFilterType() == MFn::kTransform && !type.filterListEnabled(), "single filter replaces the list");

    MIteratorType copy(type, &status);
    check(status == MS::kSuccess && copy.getFilterType() == MFn::kTransform, "copy keeps the filter");

    if (failures) { std::printf("%d MIteratorType checks failed\n", failures); return 1; }
    std::printf("MIteratorType checks passed\n");
    return 0;
}
