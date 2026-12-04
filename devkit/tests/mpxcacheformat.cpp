#include <maya/MPxCacheFormat.h>
#include <maya/MDoubleArray.h>
#include <maya/MFloatArray.h>
#include <maya/MFloatVectorArray.h>
#include <maya/MIntArray.h>
#include <maya/MString.h>
#include <maya/MTime.h>
#include <maya/MVectorArray.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(MString(MPxCacheFormat::className()) == "MPxCacheFormat");

    const char* path = "mpxcacheformat_test.cache";
    const char* timesPath = "mpxcacheformat_times.cache";
    const char* channelsPath = "mpxcacheformat_channels.cache";
    std::remove(path);
    std::remove(timesPath);
    std::remove(channelsPath);

    MPxCacheFormat format;
    CHECK(format.isValid() == MS::kFailure);
    CHECK(format.rewind() == MS::kFailure);
    CHECK(format.open(path, MPxCacheFormat::kWrite) == MS::kSuccess);
    CHECK(format.isValid() == MS::kSuccess);
    CHECK(format.extension() == "");
    CHECK(!format.handlesDescription());

    MTime start(1.0, MTime::kSeconds);
    MTime end(2.0, MTime::kSeconds);
    CHECK(format.writeHeader("1.0", start, end) == MS::kSuccess);
    CHECK(format.version() == "1.0");

    MDoubleArray doubles;
    doubles.append(1.5);
    doubles.append(-2.25);
    MFloatArray floats;
    floats.append(0.5f);
    floats.append(3.25f);
    MIntArray ints;
    ints.append(7);
    ints.append(-9);
    MVectorArray vectors;
    vectors.append(MVector(1, 2, 3));
    vectors.append(MVector(-4, 5.5, 6.25));
    MFloatVectorArray floatVectors;
    floatVectors.append(MFloatVector(0.25f, 0.5f, 0.75f));
    floatVectors.append(MFloatVector(-1.0f, -2.0f, -3.0f));

    format.beginWriteChunk();
    CHECK(format.writeTime(start) == MS::kSuccess);
    CHECK(format.writeInt32(42) == MS::kSuccess);
    CHECK(format.writeDoubleArray(doubles) == MS::kSuccess);
    CHECK(format.writeFloatArray(floats) == MS::kSuccess);
    CHECK(format.writeIntArray(ints) == MS::kSuccess);
    CHECK(format.writeDoubleVectorArray(vectors) == MS::kSuccess);
    CHECK(format.writeFloatVectorArray(floatVectors) == MS::kSuccess);
    CHECK(format.writeChannelName("position") == MS::kSuccess);
    format.endWriteChunk();
    format.close();
    CHECK(format.isValid() == MS::kFailure);

    CHECK(format.open(path, MPxCacheFormat::kRead) == MS::kSuccess);
    CHECK(format.isValid() == MS::kSuccess);
    CHECK(format.readHeader() == MS::kSuccess);
    CHECK(format.version() == "1.0");
    CHECK(format.startTime() == start);
    CHECK(format.endTime() == end);
    CHECK(format.beginReadChunk() == MS::kSuccess);

    MTime readTime;
    CHECK(format.readTime(readTime) == MS::kSuccess);
    CHECK(readTime == start);
    CHECK(format.readInt32() == 42);

    CHECK(format.readArraySize() == doubles.length());
    MDoubleArray readDoubles;
    CHECK(format.readDoubleArray(readDoubles, doubles.length()) == MS::kSuccess);
    CHECK(readDoubles.length() == doubles.length());
    for (unsigned i = 0; i < doubles.length(); ++i) CHECK(readDoubles[i] == doubles[i]);

    CHECK(format.readArraySize() == floats.length());
    MFloatArray readFloats;
    CHECK(format.readFloatArray(readFloats, floats.length()) == MS::kSuccess);
    for (unsigned i = 0; i < floats.length(); ++i) CHECK(readFloats[i] == floats[i]);

    CHECK(format.readArraySize() == ints.length());
    MIntArray readInts;
    CHECK(format.readIntArray(readInts, ints.length()) == MS::kSuccess);
    for (unsigned i = 0; i < ints.length(); ++i) CHECK(readInts[i] == ints[i]);

    CHECK(format.readArraySize() == vectors.length());
    MVectorArray readVectors;
    CHECK(format.readDoubleVectorArray(readVectors, vectors.length()) == MS::kSuccess);
    for (unsigned i = 0; i < vectors.length(); ++i) CHECK(readVectors[i] == vectors[i]);

    CHECK(format.readArraySize() == floatVectors.length());
    MFloatVectorArray readFloatVectors;
    CHECK(format.readFloatVectorArray(readFloatVectors, floatVectors.length()) == MS::kSuccess);
    for (unsigned i = 0; i < floatVectors.length(); ++i) CHECK(readFloatVectors[i] == floatVectors[i]);

    MString channel;
    CHECK(format.readChannelName(channel) == MS::kSuccess);
    CHECK(channel == "position");
    format.endReadChunk();

    CHECK(format.rewind() == MS::kSuccess);
    CHECK(format.readHeader() == MS::kSuccess);
    CHECK(format.beginReadChunk() == MS::kSuccess);
    CHECK(format.readTime(readTime) == MS::kSuccess);
    CHECK(readTime == start);
    format.endReadChunk();
    format.close();
    CHECK(format.isValid() == MS::kFailure);

    // Times and channels can be found by scanning the same stream.
    MPxCacheFormat times;
    CHECK(times.open(timesPath, MPxCacheFormat::kWrite) == MS::kSuccess);
    MTime first(10.0, MTime::kSeconds);
    MTime second(20.0, MTime::kSeconds);
    CHECK(times.writeTime(first) == MS::kSuccess);
    CHECK(times.writeTime(second) == MS::kSuccess);
    times.close();

    CHECK(times.open(timesPath, MPxCacheFormat::kRead) == MS::kSuccess);
    MTime found;
    CHECK(times.findTime(second, found) == MS::kSuccess);
    CHECK(found == second);
    CHECK(times.rewind() == MS::kSuccess);
    CHECK(times.readNextTime(found) == MS::kSuccess);
    CHECK(found == first);
    CHECK(times.readNextTime(found) == MS::kSuccess);
    CHECK(found == second);
    CHECK(times.readNextTime(found) == MS::kFailure);
    times.close();

    MPxCacheFormat channels;
    CHECK(channels.open(channelsPath, MPxCacheFormat::kWrite) == MS::kSuccess);
    CHECK(channels.writeChannelName("first") == MS::kSuccess);
    CHECK(channels.writeChannelName("second") == MS::kSuccess);
    channels.close();

    CHECK(channels.open(channelsPath, MPxCacheFormat::kRead) == MS::kSuccess);
    CHECK(channels.readChannelName(channel) == MS::kSuccess);
    CHECK(channel == "first");
    CHECK(channels.readChannelName(channel) == MS::kSuccess);
    CHECK(channel == "second");
    CHECK(channels.readChannelName(channel) == MS::kFailure);
    CHECK(channels.findChannelName("second") == MS::kSuccess);
    CHECK(channels.findChannelName("missing") == MS::kFailure);
    channels.close();

    // A read of an array does not need a separate readArraySize().
    MPxCacheFormat direct;
    CHECK(direct.open(path, MPxCacheFormat::kWrite) == MS::kSuccess);
    CHECK(direct.writeDoubleArray(doubles) == MS::kSuccess);
    direct.close();
    CHECK(direct.open(path, MPxCacheFormat::kRead) == MS::kSuccess);
    MDoubleArray directDoubles;
    CHECK(direct.readDoubleArray(directDoubles, doubles.length()) == MS::kSuccess);
    CHECK(directDoubles.length() == doubles.length());
    for (unsigned i = 0; i < doubles.length(); ++i) CHECK(directDoubles[i] == doubles[i]);
    direct.close();

    MPxCacheFormat strings;
    MStringArray stringArray;
    stringArray.append("alpha");
    stringArray.append("beta");
    CHECK(strings.open(path, MPxCacheFormat::kWrite) == MS::kSuccess);
    CHECK(strings.writeString("hello") == MS::kSuccess);
    CHECK(strings.writeStringArray(stringArray) == MS::kSuccess);
    strings.close();

    CHECK(strings.open(path, MPxCacheFormat::kRead) == MS::kSuccess);
    MString text;
    CHECK(strings.readString(text) == MS::kSuccess);
    CHECK(text == "hello");
    CHECK(strings.readArraySize() == stringArray.length());
    MStringArray readStrings;
    CHECK(strings.readStringArray(readStrings, stringArray.length()) == MS::kSuccess);
    for (unsigned i = 0; i < stringArray.length(); ++i) CHECK(readStrings[i] == stringArray[i]);
    CHECK(strings.skip(0) == MS::kSuccess);
    strings.close();

    CHECK(format.open("/nonexistent/mpxcacheformat.cache", MPxCacheFormat::kRead) == MS::kFailure);
    CHECK(format.isValid() == MS::kFailure);

    std::remove(path);
    std::remove(timesPath);
    std::remove(channelsPath);
}
