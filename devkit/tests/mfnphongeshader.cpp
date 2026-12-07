// MFnPhongEShader: creation, type, roughness, highlight size and whiteness.

#include <maya/MFnPhongEShader.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(float a, float b) { return std::fabs(a - b) < 1.0e-6f; }

int main() {
    CHECK(std::string(MFnPhongEShader::className()) == "MFnPhongEShader");
    MFnPhongEShader empty;
    CHECK(empty.type() == MFn::kPhongExplorer);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kPhongExplorer);

    CHECK(near(empty.roughness(&status), 0.5f) && status == MS::kSuccess);
    CHECK(empty.setRoughness(0.75f) == MS::kSuccess);
    CHECK(near(empty.roughness(), 0.75f));
    CHECK(near(empty.highlightSize(&status), 0.5f) && status == MS::kSuccess);
    CHECK(empty.setHighlightSize(0.2f) == MS::kSuccess);
    CHECK(near(empty.highlightSize(), 0.2f));
    CHECK(near(empty.whiteness(&status).r, 1.0f) && status == MS::kSuccess);
    CHECK(empty.setWhiteness(MColor(0.5f, 0.25f, 0.125f)) == MS::kSuccess);
    MColor white = empty.whiteness(&status);
    CHECK(status == MS::kSuccess && near(white.r, 0.5f) && near(white.g, 0.25f) && near(white.b, 0.125f));

    MFnPhongEShader copy(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(near(copy.roughness(), 0.75f));
    const MObject constObject = object;
    MFnPhongEShader constCopy(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constCopy.type() == MFn::kPhongExplorer);

    MFnPhongEShader wrong(MObject(), &status);
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
