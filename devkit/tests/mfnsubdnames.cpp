// MFnSubdNames: the packed fields, face masks, parent names and selection indices.

#include <maya/MFnSubdNames.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::strcmp(MFnSubdNames::className(), "MFnSubdNames") == 0);
    MFnSubdNames names;

    MUint64 id = 0;
    CHECK(MFnSubdNames::toMUint64(id, 7, 9, 2, 0x1234, 3) == MS::kSuccess);
    CHECK(id == 0x00000709080048D3ULL);

    CHECK(MFnSubdNames::base(id) == 7);
    CHECK(MFnSubdNames::first(id) == 9);
    CHECK(MFnSubdNames::level(id) == 2);
    CHECK(MFnSubdNames::path(id) == 0x1234);
    CHECK(MFnSubdNames::corner(id) == 3);

    int base = -1, first = -1, level = -1, path = -1, corner = -1;
    CHECK(MFnSubdNames::fromMUint64(id, base, first, level, path, corner) == MS::kSuccess);
    CHECK(base == 7 && first == 9 && level == 2 && path == 0x1234 && corner == 3);

    CHECK(MFnSubdNames::baseFaceId(id) == 0x0000070000000000ULL);
    CHECK(MFnSubdNames::baseFaceIndex(id) == 7);
    CHECK(MFnSubdNames::baseFaceIndexFromId(id) == 7);

    CHECK(MFnSubdNames::levelOneFaceId(id) == 0x0000070900000000ULL);
    CHECK(MFnSubdNames::levelOneFaceIndexFromId(id) == 0x709);
    CHECK(MFnSubdNames::levelOneFaceAsLong(id) == 0x709);

    CHECK(MFnSubdNames::baseFaceIdFromIndex(5) == 0x0000050000000000ULL);
    CHECK(MFnSubdNames::baseFaceIdFromLong(5) == 0x0000050000000000ULL);
    CHECK(MFnSubdNames::levelOneFaceIdFromIndex(0x709) == 0x0000070900000000ULL);
    CHECK(MFnSubdNames::levelOneFaceIdFromLong(0x709) == 0x0000070900000000ULL);

    // A base face has no path, and its whole low word is the corner.
    MUint64 baseId = MFnSubdNames::baseFaceIdFromIndex(1) | 0x1234;
    CHECK(MFnSubdNames::level(baseId) == 0);
    CHECK(MFnSubdNames::path(baseId) == 0);
    CHECK(MFnSubdNames::corner(baseId) == 0x1234);
    CHECK(MFnSubdNames::baseFaceId(baseId) == 0x0000010000000000ULL);

    // The parent of a second-level face keeps the path, the parent of a third-level one trims its top two bits.
    MUint64 levelTwo = 0;
    CHECK(MFnSubdNames::toMUint64(levelTwo, 7, 9, 2, 0x1234, 3) == MS::kSuccess);
    MUint64 parent = MFnSubdNames::parentFaceId(levelTwo);
    CHECK(MFnSubdNames::level(parent) == 1);
    CHECK(MFnSubdNames::path(parent) == 0);
    CHECK(MFnSubdNames::corner(parent) == 0);
    CHECK(MFnSubdNames::base(parent) == 7 && MFnSubdNames::first(parent) == 9);
    CHECK(MFnSubdNames::parentFaceId(parent) == MFnSubdNames::baseFaceId(parent));

    MUint64 levelThree = 0;
    CHECK(MFnSubdNames::toMUint64(levelThree, 7, 9, 3, 0x123456, 2) == MS::kSuccess);
    MUint64 parentTwo = MFnSubdNames::parentFaceId(levelThree);
    CHECK(MFnSubdNames::level(parentTwo) == 2);
    CHECK(MFnSubdNames::path(parentTwo) == 2);
    CHECK(MFnSubdNames::corner(parentTwo) == 0);
    CHECK(parentTwo == 0x0000070908000008ULL);

    MUint64 v1 = 0, v2 = 0, v3 = 0, v4 = 0;
    CHECK(MFnSubdNames::nonBaseFaceVertices(levelTwo, v1, v2, v3, v4) == MS::kSuccess);
    CHECK(v1 == 0x00000700080048D3ULL);
    CHECK(v2 == 0x00000701080048D3ULL);
    CHECK(v3 == 0x00000702080048D3ULL);
    CHECK(v4 == 0x00000703080048D3ULL);

    MUint64 e1 = 0, e2 = 0, e3 = 0, e4 = 0;
    CHECK(MFnSubdNames::nonBaseFaceEdges(levelTwo, e1, e2, e3, e4) == MS::kSuccess);
    CHECK(e1 == v1 && e2 == v2 && e3 == v3 && e4 == v4);

    CHECK(MFnSubdNames::nonBaseFaceVertices(MFnSubdNames::baseFaceIdFromIndex(3), v1, v2, v3, v4) == MS::kFailure);
    CHECK(MFnSubdNames::nonBaseFaceEdges(MFnSubdNames::baseFaceIdFromIndex(3), e1, e2, e3, e4) == MS::kFailure);

    MUint64 selection = 0;
    CHECK(MFnSubdNames::fromSelectionIndices(selection, 0xDEADBEEF, 0x12345678) == MS::kSuccess);
    CHECK(selection == 0xDEADBEEF12345678ULL);
    unsigned int firstIndex = 0, secondIndex = 0;
    CHECK(MFnSubdNames::toSelectionIndices(selection, firstIndex, secondIndex) == MS::kSuccess);
    CHECK(firstIndex == 0xDEADBEEF && secondIndex == 0x12345678);
    return 0;
}
