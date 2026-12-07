// MStreamUtils: text and binary round trips on standard streams.

#include <maya/MStreamUtils.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(&MStreamUtils::stdOutStream() == &std::cout);
    CHECK(&MStreamUtils::stdErrorStream() == &std::cerr);

    std::stringstream text;
    CHECK(MStreamUtils::writeChar(text, 'A') == MS::kSuccess);
    CHECK(MStreamUtils::writeCharBuffer(text, "hello") == MS::kSuccess);
    char c = 0;
    CHECK(MStreamUtils::readChar(text, c) == MS::kSuccess && c == 'A');
    char* buffer = 0;
    CHECK(MStreamUtils::readCharBuffer(text, buffer, 5) == MS::kSuccess);
    CHECK(buffer && std::strcmp(buffer, "hello") == 0);
    delete[] buffer;
    int i = 0;
    float f = 0;
    double d = 0;
    std::stringstream textInt;
    std::stringstream textFloat;
    std::stringstream textDouble;
    CHECK(MStreamUtils::writeInt(textInt, 42) == MS::kSuccess);
    CHECK(MStreamUtils::writeFloat(textFloat, 1.5f) == MS::kSuccess);
    CHECK(MStreamUtils::writeDouble(textDouble, 2.25) == MS::kSuccess);
    CHECK(MStreamUtils::readInt(textInt, i) == MS::kSuccess && i == 42);
    CHECK(MStreamUtils::readFloat(textFloat, f) == MS::kSuccess && f == 1.5f);
    CHECK(MStreamUtils::readDouble(textDouble, d) == MS::kSuccess && d == 2.25);

    std::stringstream binary;
    CHECK(MStreamUtils::writeChar(binary, 'B', true) == MS::kSuccess);
    CHECK(MStreamUtils::writeCharBuffer(binary, "hi", true) == MS::kSuccess);
    CHECK(MStreamUtils::writeInt(binary, 13, true) == MS::kSuccess);
    CHECK(MStreamUtils::writeFloat(binary, 3.5f, true) == MS::kSuccess);
    CHECK(MStreamUtils::writeDouble(binary, 4.75, true) == MS::kSuccess);
    c = 0;
    CHECK(MStreamUtils::readChar(binary, c, true) == MS::kSuccess && c == 'B');
    char* binaryBuffer = 0;
    CHECK(MStreamUtils::readCharBuffer(binary, binaryBuffer, 2, true) == MS::kSuccess);
    CHECK(binaryBuffer && std::strcmp(binaryBuffer, "hi") == 0);
    delete[] binaryBuffer;
    i = 0; f = 0; d = 0;
    CHECK(MStreamUtils::readInt(binary, i, true) == MS::kSuccess && i == 13);
    CHECK(MStreamUtils::readFloat(binary, f, true) == MS::kSuccess && f == 3.5f);
    CHECK(MStreamUtils::readDouble(binary, d, true) == MS::kSuccess && d == 4.75);

    std::stringstream empty;
    CHECK(MStreamUtils::writeCharBuffer(empty, 0) == MS::kFailure);
    i = 0;
    CHECK(MStreamUtils::readInt(empty, i) == MS::kFailure);
    return 0;
}
