// MPxImagePlane: static attributes, frame-file resolution, loading and the dirty state.

#include <maya/MFnNumericAttribute.h>
#include <maya/MImage.h>
#include <maya/MPxImagePlane.h>

#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
#define CHECK_ATTR(name) CHECK(!MPxImagePlane::name.isNull())

int main() {
    CHECK(std::string(MPxImagePlane::className()) == "MPxImagePlane");
    CHECK_ATTR(imageType);
    CHECK_ATTR(imageName);
    CHECK_ATTR(useFrameExtension);
    CHECK_ATTR(frameExtension);
    CHECK_ATTR(coverage);
    CHECK_ATTR(coverageX);
    CHECK_ATTR(coverageY);
    CHECK_ATTR(coverageOrigin);
    CHECK_ATTR(coverageOriginX);
    CHECK_ATTR(coverageOriginY);
    CHECK_ATTR(sourceTexture);
    CHECK_ATTR(fit);
    CHECK_ATTR(displayMode);
    CHECK_ATTR(displayOnlyIfCurrent);
    CHECK_ATTR(colorGain);
    CHECK_ATTR(colorGainR);
    CHECK_ATTR(colorGainG);
    CHECK_ATTR(colorGainB);
    CHECK_ATTR(colorOffset);
    CHECK_ATTR(colorOffsetR);
    CHECK_ATTR(colorOffsetG);
    CHECK_ATTR(colorOffsetB);
    CHECK_ATTR(alphaGain);
    CHECK_ATTR(shadingSamplesOverride);
    CHECK_ATTR(shadingSamples);
    CHECK_ATTR(maxShadingSamples);
    CHECK_ATTR(lockedToCamera);
    CHECK_ATTR(depth);
    CHECK_ATTR(squeezeCorrection);
    CHECK_ATTR(size);
    CHECK_ATTR(sizeX);
    CHECK_ATTR(sizeY);
    CHECK_ATTR(offset);
    CHECK_ATTR(offsetX);
    CHECK_ATTR(offsetY);
    CHECK_ATTR(center);
    CHECK_ATTR(centerX);
    CHECK_ATTR(centerY);
    CHECK_ATTR(centerZ);
    CHECK_ATTR(width);
    CHECK_ATTR(height);
    CHECK_ATTR(visibleInReflections);
    CHECK_ATTR(visibleInRefractions);
    CHECK_ATTR(rotate);
    CHECK_ATTR(alreadyPremult);
    CHECK_ATTR(useDepthMap);
    CHECK_ATTR(composite);
    CHECK_ATTR(depthOversample);
    CHECK_ATTR(separateDepth);
    CHECK_ATTR(depthFile);
    CHECK_ATTR(depthBias);
    CHECK_ATTR(depthScale);
    CHECK(MPxImagePlane::coverage != MPxImagePlane::coverageX);

    const char* existing = "mpximageplane_test.ppm";
    {
        std::ofstream out(existing, std::ios::binary);
        out << "P6\n2 2\n255\n";
        for (int i = 0; i < 12; ++i) out.put((char)(i * 10));
    }

    MPxImagePlane plane;
    MString actual;
    CHECK(plane.getExactImageFile(existing, actual) == true);
    CHECK(actual == MString(existing));
    CHECK(plane.getExactImageFile("does_not_exist.xyz", actual) == false);
    CHECK(plane.exactImageFile("does_not_exist.xyz") == MString("does_not_exist.xyz"));
    CHECK(plane.exactImageFile(existing) == MString(existing));

    CHECK(plane.type() == MPxNode::kImagePlaneNode);
    CHECK(!plane.azImageDirty());
    plane.setImageDirty();
    CHECK(plane.azImageDirty());
    plane.refreshImage();
    CHECK(!plane.azImageDirty());

    MImage image;
    MStatus status = plane.loadImageMap("mpximageplane_test.####.ppm", 1, image);
    CHECK(status == MS::kNotFound);
    {
        std::ofstream out("mpximageplane_test.0002.ppm", std::ios::binary);
        out << "P6\n2 2\n255\n";
        for (int i = 0; i < 12; ++i) out.put((char)(i * 10));
    }
    plane.setImageDirty();
    status = plane.loadImageMap("mpximageplane_test.####.ppm", 2, image);
    CHECK(status == MS::kSuccess);
    CHECK(image.width() == 2 && image.height() == 2);
    CHECK(!plane.azImageDirty());

    std::remove(existing);
    std::remove("mpximageplane_test.0002.ppm");
    return 0;
}
