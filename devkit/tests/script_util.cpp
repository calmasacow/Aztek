// MScriptUtil's pointer creators, getters, setters and array helpers, through the public kit header.
#include <maya/MScriptUtil.h>
#include <maya/MMatrix.h>
#include <maya/MFloatMatrix.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b) { return std::fabs(a - b) < 1e-9; }

int main() {
    MScriptUtil util;
    util.createFromInt(3, 4, 5, 6);
    check(util.asInt() == 3, "asInt returns the first initial value");
    int* ints = util.asIntPtr();
    check(ints != 0 && ints[0] == 3 && ints[1] == 4 && ints[2] == 5 && ints[3] == 6,
          "asIntPtr returns every initial value");
    ints[2] = 42;
    check(MScriptUtil::getIntArrayItem(ints, 2) == 42, "an array pointer round-trips a written value");
    check(MScriptUtil::getInt(ints[0]) == 3, "getInt reads a reference");

    util.createFromDouble(1.5, 2.5, 3.5, 4.5);
    check(near(util.asDouble(), 1.5), "asDouble returns the first value");
    check(near(util.asFloat(), 1.5), "asFloat converts the first value");
    check(near(util.asShort(), 1.0), "asShort converts the first value");
    check(util.asUint() == 1u, "asUint converts the first value");
    check(util.asBool() == true, "asBool converts the first value");
    double* doubles = util.asDoublePtr();
    check(doubles != 0 && near(doubles[3], 4.5), "asDoublePtr returns the values");
    MScriptUtil::setDoubleArray(doubles, 1, 9.25);
    check(near(MScriptUtil::getDoubleArrayItem(doubles, 1), 9.25), "setDoubleArray writes and getDoubleArrayItem reads");

    MScriptUtil one(7);
    check(one.asInt() == 7, "the int constructor sets one value");
    MScriptUtil d(2.25);
    check(near(d.asDouble(), 2.25), "the double constructor sets one value");
    MScriptUtil s((short)8);
    check(s.asShort() == 8, "the short constructor sets one value");
    MScriptUtil f(1.75f);
    check(near(f.asFloat(), 1.75), "the float constructor sets one value");
    MScriptUtil u((unsigned int)9);
    check(u.asUint() == 9u, "the unsigned int constructor sets one value");
    MScriptUtil b(true);
    check(b.asBool() == true, "the bool constructor sets one value");

    int intValue = 12;
    MScriptUtil fromIntPtr(&intValue);
    check(fromIntPtr.asInt() == 12, "the int pointer constructor reads the value");
    double doubleValue = 3.5;
    MScriptUtil fromDoublePtr(&doubleValue);
    check(near(fromDoublePtr.asDouble(), 3.5), "the double pointer constructor reads the value");

    MIntArray intArray;
    intArray.append(1);
    intArray.append(2);
    intArray.append(3);
    MScriptUtil fromIntArray(intArray);
    check(fromIntArray.asInt() == 1, "the MIntArray constructor keeps the first value");
    int* arrayInts = fromIntArray.asIntPtr();
    check(arrayInts[2] == 3, "the MIntArray constructor keeps every value");

    MUint64Array uint64Array;
    uint64Array.append((uint64_t)11);
    uint64Array.append((uint64_t)12);
    MScriptUtil fromUint64Array(uint64Array);
    check(fromUint64Array.asUint() == 11u, "the MUint64Array constructor keeps the first value");

    util.createFromInt(1, 0, 2, 0);
    bool* bools = util.asBoolPtr();
    check(bools[0] == true && bools[1] == false && bools[2] == true, "asBoolPtr converts the values");
    char* chars = util.asCharPtr();
    check(chars[0] == 1 && chars[2] == 2, "asCharPtr converts the values");
    unsigned char* uchars = util.asUcharPtr();
    check(uchars[0] == 1 && uchars[2] == 2, "asUcharPtr converts the values");
    unsigned short* ushorts = util.asUshortPtr();
    check(ushorts[0] == 1 && ushorts[2] == 2, "asUshortPtr converts the values");
    unsigned int* uints = util.asUintPtr();
    check(uints[0] == 1u && uints[3] == 0u, "asUintPtr converts the values");

    util.createFromInt(1, 2, 3, 4);
    Mint2* pairs = util.asInt2Ptr();
    check(MScriptUtil::getInt2ArrayItem((int (*)[2])pairs, 1, 0) == 3, "asInt2Ptr groups the values");
    check(MScriptUtil::setInt2ArrayItem((int (*)[2])pairs, 0, 1, 9), "setInt2ArrayItem writes");
    check(MScriptUtil::getInt2ArrayItem((int (*)[2])pairs, 0, 1) == 9, "getInt2ArrayItem reads the written value");
    Mint3* triples = util.asInt3Ptr();
    check(MScriptUtil::getInt3ArrayItem((int (*)[3])triples, 0, 2) == 3, "asInt3Ptr groups the values");
    Mint4* quads = util.asInt4Ptr();
    check(MScriptUtil::getInt4ArrayItem((int (*)[4])quads, 0, 3) == 4, "asInt4Ptr groups the values");

    util.createFromDouble(1.0, 2.0, 3.0, 4.0);
    Mdouble2* dpairs = util.asDouble2Ptr();
    check(near(MScriptUtil::getDouble2ArrayItem((double (*)[2])dpairs, 1, 1), 4.0), "asDouble2Ptr groups the values");
    check(MScriptUtil::setDouble2ArrayItem((double (*)[2])dpairs, 1, 0, 7.5), "setDouble2ArrayItem writes");
    check(near(MScriptUtil::getDouble2ArrayItem((double (*)[2])dpairs, 1, 0), 7.5), "getDouble2ArrayItem reads");
    Mfloat2* fpairs = util.asFloat2Ptr();
    check(near(MScriptUtil::getFloat2ArrayItem((float (*)[2])fpairs, 0, 1), 2.0), "asFloat2Ptr groups the values");
    Muint2* upairs = util.asUint2Ptr();
    check(MScriptUtil::getUint2ArrayItem((unsigned int (*)[2])upairs, 1, 0) == 3u, "asUint2Ptr groups the values");

    Mshort2* spairs = util.asShort2Ptr();
    check(MScriptUtil::getShort2ArrayItem((short (*)[2])spairs, 0, 0) == 1, "asShort2Ptr groups the values");

    int intRef = 0;
    short shortRef = 0;
    float floatRef = 0;
    double doubleRef = 0;
    unsigned int uintRef = 0;
    bool boolRef = false;
    char charRef = 0;
    unsigned char ucharRef = 0;
    MScriptUtil::setInt(intRef, 4);
    MScriptUtil::setShort(shortRef, 5);
    MScriptUtil::setFloat(floatRef, 6.5);
    MScriptUtil::setDouble(doubleRef, 7.5);
    MScriptUtil::setUint(uintRef, 8);
    MScriptUtil::setBool(boolRef, 1);
    MScriptUtil::setChar(charRef, 9);
    MScriptUtil::setUchar(ucharRef, 10);
    check(MScriptUtil::getInt(intRef) == 4 && MScriptUtil::getShort(shortRef) == 5, "the int and short references round-trip");
    check(near(MScriptUtil::getFloat(floatRef), 6.5) && near(MScriptUtil::getDouble(doubleRef), 7.5), "the float and double references round-trip");
    check(MScriptUtil::getUint(uintRef) == 8 && MScriptUtil::getBool(boolRef) == 1, "the uint and bool references round-trip");
    check(MScriptUtil::getChar(charRef) == 9 && MScriptUtil::getUchar(ucharRef) == 10, "the char references round-trip");

    int plainInts[3] = {0, 0, 0};
    double plainDoubles[3] = {0, 0, 0};
    unsigned short plainUshorts[3] = {0, 0, 0};
    check(MScriptUtil::setIntArray(plainInts, 1, 12), "setIntArray writes");
    check(MScriptUtil::getIntArrayItem(plainInts, 1) == 12, "getIntArrayItem reads");
    check(MScriptUtil::setDoubleArray(plainDoubles, 2, 2.5), "setDoubleArray writes");
    check(near(MScriptUtil::getDoubleArrayItem(plainDoubles, 2), 2.5), "getDoubleArrayItem reads");
    check(MScriptUtil::setUshortArray(plainUshorts, 0, 6), "setUshortArray writes");
    check(MScriptUtil::getUshortArrayItem(plainUshorts, 0) == 6, "getUshortArrayItem reads");

    double list[3] = {1.0, 2.0, 3.0};
    check(util.createFromList(list, 3), "createFromList accepts a numeric array");
    check(near(util.asDouble(), 1.0) && util.asIntPtr()[2] == 3, "createFromList keeps every value");
    check(util.createFromList(0, 3) == false, "createFromList rejects a null list");

    double matrixValues[16];
    for (int i = 0; i < 16; ++i) matrixValues[i] = i;
    MMatrix matrix;
    check(MScriptUtil::createMatrixFromList(matrixValues, matrix), "createMatrixFromList succeeds");
    check(near(matrix.matrix[1][2], 6), "createMatrixFromList fills the matrix row by row");
    MFloatMatrix floatMatrix;
    check(MScriptUtil::createFloatMatrixFromList(matrixValues, floatMatrix), "createFloatMatrixFromList succeeds");
    check(near(floatMatrix.matrix[2][1], 9.0), "createFloatMatrixFromList fills the matrix row by row");

    double intList[4] = {3.0, 4.0, 5.0, 6.0};
    double floatList[3] = {2.0, 1.25, 9.5};
    MIntArray listedInts;
    MFloatArray listedFloats;
    check(MScriptUtil::createIntArrayFromList(intList, listedInts),
          "createIntArrayFromList accepts a counted list");
    check(listedInts.length() == 3 && listedInts[0] == 4 && listedInts[2] == 6,
          "createIntArrayFromList keeps every value");
    check(MScriptUtil::createFloatArrayFromList(floatList, listedFloats),
          "createFloatArrayFromList accepts a counted list");
    check(listedFloats.length() == 2 && near(listedFloats[0], 1.25) && near(listedFloats[1], 9.5),
          "createFloatArrayFromList keeps every value");
    check(MScriptUtil::createIntArrayFromList(0, listedInts) == false,
          "an empty list is rejected");
    check(MScriptUtil::createFloatArrayFromList(0, listedFloats) == false,
          "an empty float list is rejected");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MScriptUtil: all checks passed\n");
    return 0;
}
