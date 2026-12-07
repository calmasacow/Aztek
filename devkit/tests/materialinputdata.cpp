// MaterialInputData: the default phong values and the public fields.

#include <maya/MaterialInputData.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MaterialInputData data;
    CHECK(data.shininess == 0.0f);
    CHECK(data.ambient == MColor(0.0f, 0.0f, 0.0f, 1.0f));
    CHECK(data.diffuse == MColor(0.0f, 0.0f, 0.0f, 1.0f));
    CHECK(data.emission == MColor(0.0f, 0.0f, 0.0f, 1.0f));
    CHECK(data.specular == MColor(0.0f, 0.0f, 0.0f, 1.0f));
    CHECK(!data.hasTransparency);
    data.shininess = 12.5f;
    data.ambient = MColor(0.1f, 0.2f, 0.3f);
    data.diffuse = MColor(0.4f, 0.5f, 0.6f);
    data.emission = MColor(0.7f, 0.8f, 0.9f);
    data.specular = MColor(1.0f, 0.5f, 0.25f);
    data.hasTransparency = true;
    CHECK(data.shininess == 12.5f);
    CHECK(data.ambient.r == 0.1f);
    CHECK(data.diffuse.g == 0.5f);
    CHECK(data.emission.b == 0.9f);
    CHECK(data.specular.r == 1.0f);
    CHECK(data.hasTransparency);
    return 0;
}
