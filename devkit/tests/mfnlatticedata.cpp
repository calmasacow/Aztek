#include <maya/MFnLatticeData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnLatticeData::className()) == "MFnLatticeData");
    MFnLatticeData maker;
    CHECK(maker.type() == MFn::kLatticeData);
    MStatus status;
    MObject data = maker.create(&status);
    CHECK(status == MS::kSuccess);
    CHECK(!data.isNull());
    CHECK(maker.object(&status) == data);
    CHECK(status == MS::kSuccess);
    CHECK(maker.lattice(&status).isNull());
    CHECK(status == MS::kFailure);

    MFnLatticeData fromObject(data, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.type() == MFn::kLatticeData);

    MFnLatticeData missing;
    CHECK(missing.lattice(&status).isNull());
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
