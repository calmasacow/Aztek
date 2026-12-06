#include <maya/MFnCamera.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MFnCamera camera;
    MStatus s;
    CHECK(camera.setHorizontalFilmAperture(1.5) == MS::kSuccess);
    CHECK(camera.horizontalFilmAperture(&s) == 0.0);
    CHECK(camera.setVerticalLock(true) == MS::kSuccess);
    CHECK(!camera.isVerticalLock());
    CHECK(camera.setFilmFit(MFnCamera::kHorizontalFilmFit) == MS::kSuccess);
    CHECK(camera.filmFit() == MFnCamera::kInvalid);
    CHECK(camera.setFStop(2.8) == MS::kSuccess);
    CHECK(camera.fStop() == 0.0);
    CHECK(camera.computeDepthOfField() == MS::kSuccess);
    CHECK(camera.setStereo(true) == MS::kSuccess);
    CHECK(!camera.isStereo());
    return 0;
}
