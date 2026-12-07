// MFnBlinnShader: creation, type, eccentricity and specular roll-off, over the inherited reflective values.

#include <maya/MFnBlinnShader.h>
#include <maya/MFnReflectShader.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(float a, float b) { return std::fabs(a - b) < 1.0e-6f; }

int main() {
    CHECK(std::string(MFnBlinnShader::className()) == "MFnBlinnShader");
    MFnBlinnShader empty;
    CHECK(empty.type() == MFn::kBlinn);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kBlinn);
    CHECK(empty.eccentricity(&status) == 0.3f && status == MS::kSuccess);
    CHECK(empty.setEccentricity(0.42f) == MS::kSuccess);
    CHECK(near(empty.eccentricity(&status), 0.42f) && status == MS::kSuccess);
    CHECK(near(empty.specularRollOff(&status), 0.7f) && status == MS::kSuccess);
    CHECK(empty.setSpecularRollOff(0.25f) == MS::kSuccess);
    CHECK(near(empty.specularRollOff(), 0.25f));

    CHECK(empty.setColor(MColor(0.1f, 0.2f, 0.3f)) == MS::kSuccess);
    CHECK(near(empty.color().r, 0.1f) && near(empty.color().g, 0.2f));

    MFnBlinnShader copy(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(near(copy.eccentricity(), 0.42f));
    const MObject constObject = object;
    MFnBlinnShader constCopy(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constCopy.type() == MFn::kBlinn);

    MFnBlinnShader wrong(MObject(), &status);
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
