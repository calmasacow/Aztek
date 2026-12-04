// MCommandResult: every result type, the matching getter and the mismatched-type failures.

#include <maya/MCommandResult.h>
#include <maya/MDoubleArray.h>
#include <maya/MInt64Array.h>
#include <maya/MIntArray.h>
#include <maya/MStringArray.h>
#include <maya/MVector.h>
#include <maya/MVectorArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MCommandResult::className()) == "MCommandResult");

    MStatus status = MS::kFailure;
    MCommandResult result(&status);
    CHECK(status == MS::kSuccess);
    CHECK(result.resultType(&status) == MCommandResult::kInvalid);
    CHECK(status == MS::kSuccess);

    int intValue = 7;
    MInt64 int64Value = 7;
    MIntArray ints;
    MInt64Array int64s;
    double doubleValue = 7.0;
    MDoubleArray doubles;
    MString stringValue;
    MStringArray strings;
    MVector vector;
    MVectorArray vectors;
    int rows = 0, columns = 0;
    CHECK(result.getResult(intValue) == MS::kFailure);
    CHECK(result.getResult(int64Value) == MS::kFailure);
    CHECK(result.getResult(ints) == MS::kFailure);
    CHECK(result.getResult(int64s) == MS::kFailure);
    CHECK(result.getResult(doubleValue) == MS::kFailure);
    CHECK(result.getResult(doubles) == MS::kFailure);
    CHECK(result.getResult(stringValue) == MS::kFailure);
    CHECK(result.getResult(strings) == MS::kFailure);
    CHECK(result.getResult(vector) == MS::kFailure);
    CHECK(result.getResult(vectors) == MS::kFailure);
    CHECK(result.getResult(doubles, rows, columns) == MS::kFailure);
    status = MS::kSuccess;
    CHECK(result.stringResult(&status).length() == 0);
    CHECK(status == MS::kFailure);

    result.setResult(42);
    CHECK(result.resultType() == MCommandResult::kInt);
    CHECK(result.getResult(intValue) == MS::kSuccess && intValue == 42);
    CHECK(result.getResult(doubleValue) == MS::kFailure);

    result.setResult(static_cast<MInt64>(1234567890123LL));
    CHECK(result.resultType() == MCommandResult::kInt64);
    CHECK(result.getResult(int64Value) == MS::kSuccess && int64Value == 1234567890123LL);

    ints.clear();
    ints.append(1);
    ints.append(2);
    ints.append(3);
    result.setResult(ints);
    CHECK(result.resultType() == MCommandResult::kIntArray);
    MIntArray readInts;
    CHECK(result.getResult(readInts) == MS::kSuccess && readInts.length() == 3 && readInts[2] == 3);

    int64s.clear();
    int64s.append(11);
    int64s.append(12);
    result.setResult(int64s);
    CHECK(result.resultType() == MCommandResult::kInt64Array);
    MInt64Array readInt64s;
    CHECK(result.getResult(readInt64s) == MS::kSuccess && readInt64s.length() == 2 && readInt64s[1] == 12);

    result.setResult(2.5);
    CHECK(result.resultType() == MCommandResult::kDouble);
    CHECK(result.getResult(doubleValue) == MS::kSuccess && doubleValue == 2.5);

    doubles.clear();
    doubles.append(0.5);
    doubles.append(1.5);
    result.setResult(doubles);
    CHECK(result.resultType() == MCommandResult::kDoubleArray);
    MDoubleArray readDoubles;
    CHECK(result.getResult(readDoubles) == MS::kSuccess && readDoubles.length() == 2 && readDoubles[1] == 1.5);

    result.setResult(MString("command text"));
    CHECK(result.resultType() == MCommandResult::kString);
    CHECK(std::string(result.stringResult().asChar()) == "command text");
    MString readString;
    CHECK(result.getResult(readString) == MS::kSuccess && readString == MString("command text"));

    strings.clear();
    strings.append(MString("a"));
    strings.append(MString("b"));
    result.setResult(strings);
    CHECK(result.resultType() == MCommandResult::kStringArray);
    MStringArray readStrings;
    CHECK(result.getResult(readStrings) == MS::kSuccess && readStrings.length() == 2 && readStrings[1] == MString("b"));

    result.setResult(MVector(1.0, 2.0, 3.0));
    CHECK(result.resultType() == MCommandResult::kVector);
    MVector readVector;
    CHECK(result.getResult(readVector) == MS::kSuccess && readVector == MVector(1.0, 2.0, 3.0));

    vectors.clear();
    vectors.append(MVector(1.0, 0.0, 0.0));
    vectors.append(MVector(0.0, 1.0, 0.0));
    result.setResult(vectors);
    CHECK(result.resultType() == MCommandResult::kVectorArray);
    MVectorArray readVectors;
    CHECK(result.getResult(readVectors) == MS::kSuccess && readVectors.length() == 2 && readVectors[1] == MVector(0, 1, 0));

    MDoubleArray matrix;
    matrix.append(1);
    matrix.append(2);
    matrix.append(3);
    matrix.append(4);
    result.setMatrixResult(matrix, 2, 2);
    CHECK(result.resultType() == MCommandResult::kMatrix);
    MDoubleArray readMatrix;
    CHECK(result.getResult(readMatrix, rows, columns) == MS::kSuccess);
    CHECK(rows == 2 && columns == 2 && readMatrix.length() == 4 && readMatrix[3] == 4);
    return 0;
}
