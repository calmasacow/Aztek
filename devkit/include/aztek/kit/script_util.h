// MScriptUtil: pointers to simple values and their arrays, for out-arguments and array arguments.
#ifndef AZTEK_KIT_SCRIPT_UTIL_H
#define AZTEK_KIT_SCRIPT_UTIL_H

#include "base.h"
#include "math.h"
#include <maya/MTypes.h>

class MScriptUtil {
public:
    MScriptUtil();
    ~MScriptUtil();
    MScriptUtil(int value);
    MScriptUtil(short value);
    MScriptUtil(float value);
    MScriptUtil(double value);
    MScriptUtil(unsigned int value);
    MScriptUtil(bool value);
    MScriptUtil(const int* value);
    MScriptUtil(const short* value);
    MScriptUtil(const float* value);
    MScriptUtil(const double* value);
    MScriptUtil(const unsigned int* value);
    MScriptUtil(const bool* value);
    MScriptUtil(const MIntArray& array);
    MScriptUtil(const MDoubleArray& array);
    MScriptUtil(const MUintArray& array);
    MScriptUtil(const MUint64Array& array);

    // Initial values; createFromInt and createFromDouble always keep four.
    void createFromInt(int x, int y = 0, int z = 0, int w = 0);
    void createFromDouble(double x, double y = 0, double z = 0, double w = 0);
    // The list is read as doubles; a list of another type cannot be told apart here.
    bool createFromList(void* pythonList, unsigned int length);

    int asInt();
    short asShort();
    float asFloat();
    double asDouble();
    unsigned int asUint();
    bool asBool();

    // Each call replaces the working storage; a pointer is valid until the next as*Ptr call.
    int* asIntPtr();
    short* asShortPtr();
    unsigned short* asUshortPtr();
    float* asFloatPtr();
    double* asDoublePtr();
    unsigned int* asUintPtr();
    bool* asBoolPtr();
    char* asCharPtr();
    unsigned char* asUcharPtr();
    Mint2* asInt2Ptr();
    Mint3* asInt3Ptr();
    Mint4* asInt4Ptr();
    Mshort2* asShort2Ptr();
    Mshort3* asShort3Ptr();
    Mshort4* asShort4Ptr();
    Mfloat2* asFloat2Ptr();
    Mfloat3* asFloat3Ptr();
    Mfloat4* asFloat4Ptr();
    Mdouble2* asDouble2Ptr();
    Mdouble3* asDouble3Ptr();
    Mdouble4* asDouble4Ptr();
    Muint2* asUint2Ptr();
    Muint3* asUint3Ptr();
    Muint4* asUint4Ptr();

    static void setInt(int& var, int value);
    static void setShort(short& var, int value);
    static void setFloat(float& var, double value);
    static void setDouble(double& var, double value);
    static void setUint(unsigned int& var, int value);
    static void setBool(bool& var, int value);
    static void setChar(char& var, int value);
    static void setUchar(unsigned char& var, int value);
    static int getInt(int& var);
    static int getShort(short& var);
    static double getFloat(float& var);
    static double getDouble(double& var);
    static int getUint(unsigned int& var);
    static int getBool(bool& var);
    static int getChar(char& var);
    static int getUchar(unsigned char& var);

    static bool setIntArray(int* var, unsigned int index, int value);
    static bool setShortArray(short* var, unsigned int index, int value);
    static bool setFloatArray(float* var, unsigned int index, double value);
    static bool setDoubleArray(double* var, unsigned int index, double value);
    static bool setUintArray(unsigned int* var, unsigned int index, int value);
    static bool setUshortArray(unsigned short* var, unsigned int index, int value);
    static bool setBoolArray(bool* var, unsigned int index, int value);
    static bool setCharArray(char* var, unsigned int index, int value);
    static bool setUcharArray(unsigned char* var, unsigned int index, int value);
    static int getIntArrayItem(int* var, unsigned int index);
    static int getShortArrayItem(short* var, unsigned int index);
    static double getFloatArrayItem(float* var, unsigned int index);
    static double getDoubleArrayItem(double* var, unsigned int index);
    static int getUintArrayItem(unsigned int* var, unsigned int index);
    static int getUshortArrayItem(unsigned short* var, unsigned int index);
    static int getBoolArrayItem(bool* var, unsigned int index);
    static int getCharArrayItem(char* var, unsigned int index);
    static int getUcharArrayItem(unsigned char* var, unsigned int index);

    // A fixed 16-value list fills a matrix. The array forms read a count followed by that many values, the list
    // representation the host hands a C++ caller; a null list is false.
    static bool createMatrixFromList(void* pythonList, MMatrix& matrix);
    static bool createFloatMatrixFromList(void* pythonList, MFloatMatrix& matrix);
    static bool createIntArrayFromList(void* pythonList, MIntArray& array);
    static bool createFloatArrayFromList(void* pythonList, MFloatArray& array);

    static int getInt2ArrayItem(int (*var)[2], unsigned int r, unsigned int c);
    static bool setInt2ArrayItem(int (*var)[2], unsigned int r, unsigned int c, int value);
    static int getInt3ArrayItem(int (*var)[3], unsigned int r, unsigned int c);
    static bool setInt3ArrayItem(int (*var)[3], unsigned int r, unsigned int c, int value);
    static int getInt4ArrayItem(int (*var)[4], unsigned int r, unsigned int c);
    static bool setInt4ArrayItem(int (*var)[4], unsigned int r, unsigned int c, int value);
    static short getShort2ArrayItem(short (*var)[2], unsigned int r, unsigned int c);
    static bool setShort2ArrayItem(short (*var)[2], unsigned int r, unsigned int c, short value);
    static short getShort3ArrayItem(short (*var)[3], unsigned int r, unsigned int c);
    static bool setShort3ArrayItem(short (*var)[3], unsigned int r, unsigned int c, short value);
    static short getShort4ArrayItem(short (*var)[4], unsigned int r, unsigned int c);
    static bool setShort4ArrayItem(short (*var)[4], unsigned int r, unsigned int c, short value);
    static float getFloat2ArrayItem(float (*var)[2], unsigned int r, unsigned int c);
    static bool setFloat2ArrayItem(float (*var)[2], unsigned int r, unsigned int c, float value);
    static float getFloat3ArrayItem(float (*var)[3], unsigned int r, unsigned int c);
    static bool setFloat3ArrayItem(float (*var)[3], unsigned int r, unsigned int c, float value);
    static float getFloat4ArrayItem(float (*var)[4], unsigned int r, unsigned int c);
    static bool setFloat4ArrayItem(float (*var)[4], unsigned int r, unsigned int c, float value);
    static double getDouble2ArrayItem(double (*var)[2], unsigned int r, unsigned int c);
    static bool setDouble2ArrayItem(double (*var)[2], unsigned int r, unsigned int c, double value);
    static double getDouble3ArrayItem(double (*var)[3], unsigned int r, unsigned int c);
    static bool setDouble3ArrayItem(double (*var)[3], unsigned int r, unsigned int c, double value);
    static double getDouble4ArrayItem(double (*var)[4], unsigned int r, unsigned int c);
    static bool setDouble4ArrayItem(double (*var)[4], unsigned int r, unsigned int c, double value);
    static unsigned int getUint2ArrayItem(unsigned int (*var)[2], unsigned int r, unsigned int c);
    static bool setUint2ArrayItem(unsigned int (*var)[2], unsigned int r, unsigned int c, unsigned int value);
    static unsigned int getUint3ArrayItem(unsigned int (*var)[3], unsigned int r, unsigned int c);
    static bool setUint3ArrayItem(unsigned int (*var)[3], unsigned int r, unsigned int c, unsigned int value);
    static unsigned int getUint4ArrayItem(unsigned int (*var)[4], unsigned int r, unsigned int c);
    static bool setUint4ArrayItem(unsigned int (*var)[4], unsigned int r, unsigned int c, unsigned int value);

private:
    void setInitial(const std::vector<double>& values);
    void resetWorking();

    std::vector<double> values_;
    std::vector<int> intWork_;
    std::vector<short> shortWork_;
    std::vector<unsigned short> ushortWork_;
    std::vector<float> floatWork_;
    std::vector<double> doubleWork_;
    std::vector<unsigned int> uintWork_;
    std::vector<char> boolWork_;
    std::vector<char> charWork_;
    std::vector<unsigned char> ucharWork_;
};

#endif
