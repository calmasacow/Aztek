// MScriptUtil: the working storage and the reference helpers.
#include "internal.h"
#include <aztek/kit/script_util.h>
#include <algorithm>
#include <cmath>
#include <cstring>

static_assert(sizeof(bool) == 1, "MScriptUtil stores bool working values as bytes");

MScriptUtil::MScriptUtil() {}
MScriptUtil::~MScriptUtil() {}

MScriptUtil::MScriptUtil(int value) { values_.push_back((double)value); }
MScriptUtil::MScriptUtil(short value) { values_.push_back((double)value); }
MScriptUtil::MScriptUtil(float value) { values_.push_back((double)value); }
MScriptUtil::MScriptUtil(double value) { values_.push_back(value); }
MScriptUtil::MScriptUtil(unsigned int value) { values_.push_back((double)value); }
MScriptUtil::MScriptUtil(bool value) { values_.push_back(value ? 1.0 : 0.0); }
MScriptUtil::MScriptUtil(const int* value) { if (value) values_.push_back((double)*value); }
MScriptUtil::MScriptUtil(const short* value) { if (value) values_.push_back((double)*value); }
MScriptUtil::MScriptUtil(const float* value) { if (value) values_.push_back((double)*value); }
MScriptUtil::MScriptUtil(const double* value) { if (value) values_.push_back(*value); }
MScriptUtil::MScriptUtil(const unsigned int* value) { if (value) values_.push_back((double)*value); }
MScriptUtil::MScriptUtil(const bool* value) { if (value) values_.push_back(*value ? 1.0 : 0.0); }
MScriptUtil::MScriptUtil(const MIntArray& array) {
    for (unsigned int i = 0; i < array.length(); ++i) values_.push_back((double)array[i]);
}
MScriptUtil::MScriptUtil(const MDoubleArray& array) {
    for (unsigned int i = 0; i < array.length(); ++i) values_.push_back(array[i]);
}
MScriptUtil::MScriptUtil(const MUintArray& array) {
    for (unsigned int i = 0; i < array.length(); ++i) values_.push_back((double)array[i]);
}
MScriptUtil::MScriptUtil(const MUint64Array& array) {
    for (unsigned int i = 0; i < array.length(); ++i) values_.push_back((double)array[i]);
}

void MScriptUtil::setInitial(const std::vector<double>& values) {
    values_ = values;
    resetWorking();
}
void MScriptUtil::resetWorking() {
    intWork_.clear();
    shortWork_.clear();
    ushortWork_.clear();
    floatWork_.clear();
    doubleWork_.clear();
    uintWork_.clear();
    boolWork_.clear();
    charWork_.clear();
    ucharWork_.clear();
}

void MScriptUtil::createFromInt(int x, int y, int z, int w) {
    values_.clear();
    values_.push_back((double)x);
    values_.push_back((double)y);
    values_.push_back((double)z);
    values_.push_back((double)w);
    resetWorking();
}
void MScriptUtil::createFromDouble(double x, double y, double z, double w) {
    values_.clear();
    values_.push_back(x);
    values_.push_back(y);
    values_.push_back(z);
    values_.push_back(w);
    resetWorking();
}
bool MScriptUtil::createFromList(void* pythonList, unsigned int length) {
    if (!pythonList || length == 0) return false;
    const double* list = static_cast<const double*>(pythonList);
    values_.assign(list, list + length);
    resetWorking();
    return true;
}

int MScriptUtil::asInt() { return values_.empty() ? 0 : (int)values_[0]; }
short MScriptUtil::asShort() { return values_.empty() ? 0 : (short)values_[0]; }
float MScriptUtil::asFloat() { return values_.empty() ? 0.0f : (float)values_[0]; }
double MScriptUtil::asDouble() { return values_.empty() ? 0.0 : values_[0]; }
unsigned int MScriptUtil::asUint() { return values_.empty() ? 0u : (unsigned int)values_[0]; }
bool MScriptUtil::asBool() { return !values_.empty() && values_[0] != 0.0; }

int* MScriptUtil::asIntPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) intWork_.push_back((int)values_[i]);
    return intWork_.empty() ? 0 : intWork_.data();
}
short* MScriptUtil::asShortPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) shortWork_.push_back((short)values_[i]);
    return shortWork_.empty() ? 0 : shortWork_.data();
}
unsigned short* MScriptUtil::asUshortPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) ushortWork_.push_back((unsigned short)values_[i]);
    return ushortWork_.empty() ? 0 : ushortWork_.data();
}
float* MScriptUtil::asFloatPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) floatWork_.push_back((float)values_[i]);
    return floatWork_.empty() ? 0 : floatWork_.data();
}
double* MScriptUtil::asDoublePtr() {
    resetWorking();
    doubleWork_ = values_;
    return doubleWork_.empty() ? 0 : doubleWork_.data();
}
unsigned int* MScriptUtil::asUintPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) uintWork_.push_back((unsigned int)values_[i]);
    return uintWork_.empty() ? 0 : uintWork_.data();
}
bool* MScriptUtil::asBoolPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) boolWork_.push_back(values_[i] != 0.0 ? 1 : 0);
    return boolWork_.empty() ? 0 : reinterpret_cast<bool*>(boolWork_.data());
}
char* MScriptUtil::asCharPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) charWork_.push_back((char)(int)values_[i]);
    return charWork_.empty() ? 0 : charWork_.data();
}
unsigned char* MScriptUtil::asUcharPtr() {
    resetWorking();
    for (size_t i = 0; i < values_.size(); ++i) ucharWork_.push_back((unsigned char)(int)values_[i]);
    return ucharWork_.empty() ? 0 : ucharWork_.data();
}

#define SCRIPT_INT_WORK(T, Name)                                                                                       \
    T* MScriptUtil::Name() {                                                                                           \
        resetWorking();                                                                                                \
        for (size_t i = 0; i < values_.size(); ++i) intWork_.push_back((int)values_[i]);                               \
        return intWork_.empty() ? 0 : reinterpret_cast<T*>(static_cast<void*>(intWork_.data()));                       \
    }
SCRIPT_INT_WORK(Mint2, asInt2Ptr)
SCRIPT_INT_WORK(Mint3, asInt3Ptr)
SCRIPT_INT_WORK(Mint4, asInt4Ptr)
#undef SCRIPT_INT_WORK

#define SCRIPT_SHORT_WORK(T, Name)                                                                                     \
    T* MScriptUtil::Name() {                                                                                           \
        resetWorking();                                                                                                \
        for (size_t i = 0; i < values_.size(); ++i) shortWork_.push_back((short)values_[i]);                           \
        return shortWork_.empty() ? 0 : reinterpret_cast<T*>(static_cast<void*>(shortWork_.data()));                   \
    }
SCRIPT_SHORT_WORK(Mshort2, asShort2Ptr)
SCRIPT_SHORT_WORK(Mshort3, asShort3Ptr)
SCRIPT_SHORT_WORK(Mshort4, asShort4Ptr)
#undef SCRIPT_SHORT_WORK

#define SCRIPT_FLOAT_WORK(T, Name)                                                                                     \
    T* MScriptUtil::Name() {                                                                                           \
        resetWorking();                                                                                                \
        for (size_t i = 0; i < values_.size(); ++i) floatWork_.push_back((float)values_[i]);                           \
        return floatWork_.empty() ? 0 : reinterpret_cast<T*>(static_cast<void*>(floatWork_.data()));                   \
    }
SCRIPT_FLOAT_WORK(Mfloat2, asFloat2Ptr)
SCRIPT_FLOAT_WORK(Mfloat3, asFloat3Ptr)
SCRIPT_FLOAT_WORK(Mfloat4, asFloat4Ptr)
#undef SCRIPT_FLOAT_WORK

#define SCRIPT_DOUBLE_WORK(T, Name)                                                                                    \
    T* MScriptUtil::Name() {                                                                                           \
        resetWorking();                                                                                                \
        for (size_t i = 0; i < values_.size(); ++i) floatWork_.push_back((float)values_[i]);                           \
        return floatWork_.empty() ? 0 : reinterpret_cast<T*>(static_cast<void*>(floatWork_.data()));                   \
    }
// The double tuple pointers share the double initial values directly.
#undef SCRIPT_DOUBLE_WORK

Mdouble2* MScriptUtil::asDouble2Ptr() {
    resetWorking();
    doubleWork_ = values_;
    return doubleWork_.empty() ? 0 : reinterpret_cast<Mdouble2*>(static_cast<void*>(doubleWork_.data()));
}
Mdouble3* MScriptUtil::asDouble3Ptr() {
    resetWorking();
    doubleWork_ = values_;
    return doubleWork_.empty() ? 0 : reinterpret_cast<Mdouble3*>(static_cast<void*>(doubleWork_.data()));
}
Mdouble4* MScriptUtil::asDouble4Ptr() {
    resetWorking();
    doubleWork_ = values_;
    return doubleWork_.empty() ? 0 : reinterpret_cast<Mdouble4*>(static_cast<void*>(doubleWork_.data()));
}

#define SCRIPT_UINT_WORK(T, Name)                                                                                      \
    T* MScriptUtil::Name() {                                                                                           \
        resetWorking();                                                                                                \
        for (size_t i = 0; i < values_.size(); ++i) uintWork_.push_back((unsigned int)values_[i]);                     \
        return uintWork_.empty() ? 0 : reinterpret_cast<T*>(static_cast<void*>(uintWork_.data()));                     \
    }
SCRIPT_UINT_WORK(Muint2, asUint2Ptr)
SCRIPT_UINT_WORK(Muint3, asUint3Ptr)
SCRIPT_UINT_WORK(Muint4, asUint4Ptr)
#undef SCRIPT_UINT_WORK

void MScriptUtil::setInt(int& var, int value) { var = value; }
void MScriptUtil::setShort(short& var, int value) { var = (short)value; }
void MScriptUtil::setFloat(float& var, double value) { var = (float)value; }
void MScriptUtil::setDouble(double& var, double value) { var = value; }
void MScriptUtil::setUint(unsigned int& var, int value) { var = (unsigned int)value; }
void MScriptUtil::setBool(bool& var, int value) { var = value != 0; }
void MScriptUtil::setChar(char& var, int value) { var = (char)value; }
void MScriptUtil::setUchar(unsigned char& var, int value) { var = (unsigned char)value; }
int MScriptUtil::getInt(int& var) { return var; }
int MScriptUtil::getShort(short& var) { return var; }
double MScriptUtil::getFloat(float& var) { return var; }
double MScriptUtil::getDouble(double& var) { return var; }
int MScriptUtil::getUint(unsigned int& var) { return (int)var; }
int MScriptUtil::getBool(bool& var) { return var ? 1 : 0; }
int MScriptUtil::getChar(char& var) { return var; }
int MScriptUtil::getUchar(unsigned char& var) { return var; }

bool MScriptUtil::setIntArray(int* var, unsigned int index, int value) { if (!var) return false; var[index] = value; return true; }
bool MScriptUtil::setShortArray(short* var, unsigned int index, int value) { if (!var) return false; var[index] = (short)value; return true; }
bool MScriptUtil::setFloatArray(float* var, unsigned int index, double value) { if (!var) return false; var[index] = (float)value; return true; }
bool MScriptUtil::setDoubleArray(double* var, unsigned int index, double value) { if (!var) return false; var[index] = value; return true; }
bool MScriptUtil::setUintArray(unsigned int* var, unsigned int index, int value) { if (!var) return false; var[index] = (unsigned int)value; return true; }
bool MScriptUtil::setUshortArray(unsigned short* var, unsigned int index, int value) { if (!var) return false; var[index] = (unsigned short)value; return true; }
bool MScriptUtil::setBoolArray(bool* var, unsigned int index, int value) { if (!var) return false; var[index] = value != 0; return true; }
bool MScriptUtil::setCharArray(char* var, unsigned int index, int value) { if (!var) return false; var[index] = (char)value; return true; }
bool MScriptUtil::setUcharArray(unsigned char* var, unsigned int index, int value) { if (!var) return false; var[index] = (unsigned char)value; return true; }
int MScriptUtil::getIntArrayItem(int* var, unsigned int index) { return var ? var[index] : 0; }
int MScriptUtil::getShortArrayItem(short* var, unsigned int index) { return var ? var[index] : 0; }
double MScriptUtil::getFloatArrayItem(float* var, unsigned int index) { return var ? var[index] : 0.0; }
double MScriptUtil::getDoubleArrayItem(double* var, unsigned int index) { return var ? var[index] : 0.0; }
int MScriptUtil::getUintArrayItem(unsigned int* var, unsigned int index) { return var ? (int)var[index] : 0; }
int MScriptUtil::getUshortArrayItem(unsigned short* var, unsigned int index) { return var ? var[index] : 0; }
int MScriptUtil::getBoolArrayItem(bool* var, unsigned int index) { return var ? (var[index] ? 1 : 0) : 0; }
int MScriptUtil::getCharArrayItem(char* var, unsigned int index) { return var ? var[index] : 0; }
int MScriptUtil::getUcharArrayItem(unsigned char* var, unsigned int index) { return var ? var[index] : 0; }

bool MScriptUtil::createMatrixFromList(void* pythonList, MMatrix& matrix) {
    if (!pythonList) return false;
    const double* list = static_cast<const double*>(pythonList);
    for (int r = 0; r < 4; ++r)
        for (int c = 0; c < 4; ++c) matrix.matrix[r][c] = list[r * 4 + c];
    return true;
}
bool MScriptUtil::createFloatMatrixFromList(void* pythonList, MFloatMatrix& matrix) {
    if (!pythonList) return false;
    const double* list = static_cast<const double*>(pythonList);
    for (int r = 0; r < 4; ++r)
        for (int c = 0; c < 4; ++c) matrix.matrix[r][c] = (float)list[r * 4 + c];
    return true;
}
// The list's first value is its count, then the values themselves; the host turns a script list into that form.
bool MScriptUtil::createIntArrayFromList(void* pythonList, MIntArray& array) {
    if (!pythonList) return false;
    const double* list = static_cast<const double*>(pythonList);
    const unsigned int count = (unsigned int)list[0];
    array.clear();
    for (unsigned int i = 0; i < count; ++i) array.append((int)list[i + 1]);
    return true;
}
bool MScriptUtil::createFloatArrayFromList(void* pythonList, MFloatArray& array) {
    if (!pythonList) return false;
    const double* list = static_cast<const double*>(pythonList);
    const unsigned int count = (unsigned int)list[0];
    array.clear();
    for (unsigned int i = 0; i < count; ++i) array.append((float)list[i + 1]);
    return true;
}

#define SCRIPT_2D_INT(T, GetName, SetName)                                                                             \
    int MScriptUtil::GetName(T (*var)[2], unsigned int r, unsigned int c) { return var ? var[r][c] : 0; }              \
    bool MScriptUtil::SetName(T (*var)[2], unsigned int r, unsigned int c, int value) {                                \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_INT(int, getInt2ArrayItem, setInt2ArrayItem)
#undef SCRIPT_2D_INT

#define SCRIPT_2D_INT_N(T, N, GetName, SetName)                                                                        \
    int MScriptUtil::GetName(T (*var)[N], unsigned int r, unsigned int c) { return var ? var[r][c] : 0; }             \
    bool MScriptUtil::SetName(T (*var)[N], unsigned int r, unsigned int c, int value) {                                \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_INT_N(int, 3, getInt3ArrayItem, setInt3ArrayItem)
SCRIPT_2D_INT_N(int, 4, getInt4ArrayItem, setInt4ArrayItem)
#undef SCRIPT_2D_INT_N

#define SCRIPT_2D_SHORT(N, GetName, SetName)                                                                            \
    short MScriptUtil::GetName(short (*var)[N], unsigned int r, unsigned int c) { return var ? var[r][c] : 0; }       \
    bool MScriptUtil::SetName(short (*var)[N], unsigned int r, unsigned int c, short value) {                           \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_SHORT(2, getShort2ArrayItem, setShort2ArrayItem)
SCRIPT_2D_SHORT(3, getShort3ArrayItem, setShort3ArrayItem)
SCRIPT_2D_SHORT(4, getShort4ArrayItem, setShort4ArrayItem)
#undef SCRIPT_2D_SHORT

#define SCRIPT_2D_FLOAT(N, GetName, SetName)                                                                            \
    float MScriptUtil::GetName(float (*var)[N], unsigned int r, unsigned int c) { return var ? var[r][c] : 0.0f; }    \
    bool MScriptUtil::SetName(float (*var)[N], unsigned int r, unsigned int c, float value) {                           \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_FLOAT(2, getFloat2ArrayItem, setFloat2ArrayItem)
SCRIPT_2D_FLOAT(3, getFloat3ArrayItem, setFloat3ArrayItem)
SCRIPT_2D_FLOAT(4, getFloat4ArrayItem, setFloat4ArrayItem)
#undef SCRIPT_2D_FLOAT

#define SCRIPT_2D_DOUBLE(N, GetName, SetName)                                                                           \
    double MScriptUtil::GetName(double (*var)[N], unsigned int r, unsigned int c) { return var ? var[r][c] : 0.0; }   \
    bool MScriptUtil::SetName(double (*var)[N], unsigned int r, unsigned int c, double value) {                         \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_DOUBLE(2, getDouble2ArrayItem, setDouble2ArrayItem)
SCRIPT_2D_DOUBLE(3, getDouble3ArrayItem, setDouble3ArrayItem)
SCRIPT_2D_DOUBLE(4, getDouble4ArrayItem, setDouble4ArrayItem)
#undef SCRIPT_2D_DOUBLE

#define SCRIPT_2D_UINT(N, GetName, SetName)                                                                             \
    unsigned int MScriptUtil::GetName(unsigned int (*var)[N], unsigned int r, unsigned int c) {                         \
        return var ? var[r][c] : 0u;                                                                                    \
    }                                                                                                                   \
    bool MScriptUtil::SetName(unsigned int (*var)[N], unsigned int r, unsigned int c, unsigned int value) {             \
        if (!var) return false;                                                                                         \
        var[r][c] = value;                                                                                              \
        return true;                                                                                                    \
    }
SCRIPT_2D_UINT(2, getUint2ArrayItem, setUint2ArrayItem)
SCRIPT_2D_UINT(3, getUint3ArrayItem, setUint3ArrayItem)
SCRIPT_2D_UINT(4, getUint4ArrayItem, setUint4ArrayItem)
#undef SCRIPT_2D_UINT
