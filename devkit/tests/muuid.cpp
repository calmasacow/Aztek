// MUuid: construction from text, bytes and words, generation and round-tripping.

#include <maya/MString.h>
#include <maya/MUuid.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MUuid::className()) == "MUuid");
    MUuid empty;
    CHECK(!empty.valid());
    CHECK(empty.asString().length() == 0);

    MStatus status = MS::kFailure;
    MUuid fromText(MString("01234567-89AB-CDEF-0123-456789ABCDEF"), &status);
    CHECK(status == MS::kSuccess && fromText.valid());
    CHECK(fromText.asString() == MString("01234567-89AB-CDEF-0123-456789ABCDEF"));

    unsigned char bytes[16];
    CHECK(fromText.get(bytes) == MS::kSuccess);
    MUuid fromBytes(bytes);
    CHECK(fromBytes == fromText);

    unsigned int words[4];
    std::memcpy(words, bytes, sizeof words);
    MUuid fromWords(words);
    CHECK(fromWords.valid() && fromWords == fromText);
    CHECK(MUuid(static_cast<const unsigned int*>(0)).valid() == false);

    MUuid generated;
    CHECK(generated.generate() == MS::kSuccess);
    CHECK(generated.valid());
    CHECK(generated.asString().length() == 36);
    MUuid again;
    CHECK(again.generate() == MS::kSuccess);
    CHECK(again != generated);

    MUuid assigned;
    CHECK(assigned.copy(generated) == MS::kSuccess);
    CHECK(assigned == generated);
    assigned = fromText;
    CHECK(assigned == fromText && assigned.asString() == fromText.asString());

    unsigned char roundTrip[16];
    CHECK(assigned.get(roundTrip) == MS::kSuccess);
    CHECK(std::memcmp(roundTrip, bytes, 16) == 0);
    CHECK(MUuid(MString("not-a-uuid"), &status).valid() == false && status == MStatus::kInvalidParameter);
    return 0;
}
