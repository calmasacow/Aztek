// MIffFile: opening a file, reading its group and chunks, and the numbers a chunk holds.

#include <maya/MIffFile.h>
#include <maya/MIffTag.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <string>
#include <vector>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

void be32(std::vector<unsigned char>& out, unsigned int value) {
    out.push_back((unsigned char)((value >> 24) & 0xff));
    out.push_back((unsigned char)((value >> 16) & 0xff));
    out.push_back((unsigned char)((value >> 8) & 0xff));
    out.push_back((unsigned char)(value & 0xff));
}

void tag(std::vector<unsigned char>& out, const char* text) { out.insert(out.end(), text, text + 4); }

void chunk(std::vector<unsigned char>& out, const char* id, const std::vector<unsigned char>& body) {
    tag(out, id);
    be32(out, (unsigned int)body.size());
    out.insert(out.end(), body.begin(), body.end());
    if (body.size() & 1u) out.push_back(0);
}

} // namespace

int main() {
    const char* path = "mifffile_test.iff";
    std::vector<unsigned char> body;
    {
        std::vector<unsigned char> number;
        be32(number, 0x01020304u);
        chunk(body, "VERS", number);
    }
    {
        std::vector<unsigned char> number;
        number.push_back(0x12);
        number.push_back(0x34);
        chunk(body, "SHOR", number);
    }
    {
        std::vector<unsigned char> number;
        be32(number, 0x7f000001u);
        chunk(body, "INTG", number);
    }
    {
        float value = 1.5f;
        unsigned int bits = 0;
        std::memcpy(&bits, &value, sizeof(bits));
        std::vector<unsigned char> number;
        be32(number, bits);
        chunk(body, "FLOT", number);
    }

    std::vector<unsigned char> whole;
    tag(whole, "FORM");
    be32(whole, (unsigned int)(body.size() + 4));
    tag(whole, "TEST");
    whole.insert(whole.end(), body.begin(), body.end());

    {
        std::ofstream out(path, std::ios::binary);
        out.write(reinterpret_cast<const char*>(&whole[0]), (std::streamsize)whole.size());
    }

    CHECK(std::string(MIffFile::className()) == "MIffFile");
    MIffFile file;
    CHECK(!file.isActive());
    MStatus status = file.open(path);
    CHECK(status == MS::kSuccess);
    CHECK(file.isActive());

    MIffTag id, type;
    CHECK(file.beginReadGroup(id, type) == MS::kSuccess);
    CHECK(id == MIffTag::kFORM);
    CHECK(type == MIffTag('T', 'E', 'S', 'T'));

    unsigned count = 0;
    MIffTag vers('V', 'E', 'R', 'S');
    const void* found = file.getChunk(vers, &count);
    CHECK(found != 0 && count == 4);
    CHECK(std::memcmp(found, "\x01\x02\x03\x04", 4) == 0);

    MIffTag shor('S', 'H', 'O', 'R');
    CHECK(file.beginGet(shor, &count) == MS::kSuccess);
    CHECK(count == 2);
    short small = 0;
    CHECK(file.iffGetShort(small) == MS::kSuccess);
    CHECK(small == 0x1234);
    CHECK(file.endGet() == MS::kSuccess);

    MIffTag intg('I', 'N', 'T', 'G');
    CHECK(file.beginGet(intg, &count) == MS::kSuccess);
    int number = 0;
    CHECK(file.iffGetInt(number) == MS::kSuccess);
    CHECK(number == 0x7f000001);
    CHECK(file.endGet() == MS::kSuccess);

    MIffTag flot('F', 'L', 'O', 'T');
    CHECK(file.beginGet(flot, &count) == MS::kSuccess);
    float real = 0.0f;
    CHECK(file.iffGetFloat(real) == MS::kSuccess);
    CHECK(real == 1.5f);

    unsigned char buffer[2] = {0, 0};
    CHECK(file.get(buffer, 2) == 0);
    CHECK(file.endGet() == MS::kSuccess);

    MIffTag none('N', 'O', 'N', 'E');
    CHECK(file.getChunk(none, &count) == 0);
    CHECK(file.endReadGroup() == MS::kSuccess);
    CHECK(file.close() == MS::kSuccess);
    CHECK(!file.isActive());
    std::remove(path);

    MIffFile missing("no-such-iff-file.iff");
    CHECK(!missing.isActive());

    MIffFile empty;
    short value = 0;
    CHECK(empty.iffGetShort(value) == MS::kFailure);
    CHECK(empty.beginReadGroup(id, type) == MS::kFailure);
    CHECK(empty.endReadGroup() == MS::kFailure);
    return 0;
}
