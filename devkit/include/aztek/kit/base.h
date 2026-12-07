// Aztek plug-in kit: basic types. Written for Aztek from the public API reference; see devkit/README.md.
#ifndef AZTEK_KIT_BASE_H
#define AZTEK_KIT_BASE_H

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <iosfwd>
#include <memory>
#include <mutex>
#include <string>
#include <vector>
// As the reference's headers do on Linux, where its builds define REQUIRE_IOSTREAM: cout, endl and ios at file scope.
#ifdef REQUIRE_IOSTREAM
#include <maya/MIOStream.h>
#endif

#if defined(_WIN32)
#define PLUGIN_EXPORT __declspec(dllexport)
#else
#define PLUGIN_EXPORT __attribute__((visibility("default")))
#endif
#ifndef MLLEXPORT
#define MLLEXPORT PLUGIN_EXPORT
#endif
#define AZTEK_KIT 1
// The API version the kit answers to: what MGlobal::apiVersion() returns.
#define MAYA_API_VERSION 20240000

typedef unsigned int uint;
typedef float float2[2];
typedef float float3[3];
typedef double double2[2];
typedef double double3[3];
typedef double double4[4];
typedef int int2[2];
typedef int int3[3];
typedef short short2[2];
typedef short short3[3];
typedef std::uintptr_t MUintPtrSz;
typedef MUintPtrSz MCallbackId;
typedef std::uint64_t MUint64;
typedef long long MInt64;

namespace az {
struct ObjectData;
struct AttrSpec;
struct MeshData;
}

// ---------------------------------------------------------------------------------------------------------------------

namespace MS {
enum MStatusCode {
    kSuccess = 0,
    kFailure,
    kInsufficientMemory,
    kInvalidParameter,
    kLicenseFailure,
    kUnknownParameter,
    kNotImplemented,
    kNotFound,
    kEndOfFile
};
}

class MString;
class MColor;

class MStatus {
public:
    enum MStatusCode {
        kSuccess = MS::kSuccess,
        kFailure = MS::kFailure,
        kInsufficientMemory = MS::kInsufficientMemory,
        kInvalidParameter = MS::kInvalidParameter,
        kLicenseFailure = MS::kLicenseFailure,
        kUnknownParameter = MS::kUnknownParameter,
        kNotImplemented = MS::kNotImplemented,
        kNotFound = MS::kNotFound,
        kEndOfFile = MS::kEndOfFile
    };
    MStatus();
    MStatus(MS::MStatusCode code);
    MStatus(MStatusCode code);
    MStatus(const MStatus& other);
    ~MStatus();
    MStatus& operator=(const MStatus& other);
    bool operator==(const MStatus& other) const;
    bool operator==(MS::MStatusCode code) const;
    bool operator!=(const MStatus& other) const;
    bool operator!=(MS::MStatusCode code) const;
    bool operator==(MStatusCode code) const { return *this == MS::MStatusCode(code); }
    bool operator!=(MStatusCode code) const { return *this != MS::MStatusCode(code); }
    operator bool() const;
    bool error() const;
    void clear();
    MS::MStatusCode statusCode() const;
    MString errorString() const;
    void perror(const char* text = 0) const;
    void pAPIerror(const char* file, int line) const;
    void perror(const MString& text) const;
    void set(bool status, unsigned char statusCode, unsigned char internalStatusCode);
    void setSuccess();
    void setErrorString(const MString& text);

private:
    MS::MStatusCode code_;
    std::shared_ptr<std::string> text_;
};

// A code compared with a status, the code first: without these the status became a bool, and kSuccess (0) never
// equalled a successful status (true).
inline bool operator==(MS::MStatusCode code, const MStatus& s) { return s == code; }
inline bool operator!=(MS::MStatusCode code, const MStatus& s) { return s != code; }
// The same with the code spelled MStatus::kSuccess, as the reference's own check macros spell it.
inline bool operator==(MStatus::MStatusCode code, const MStatus& s) { return s == code; }
inline bool operator!=(MStatus::MStatusCode code, const MStatus& s) { return s != code; }

std::ostream& operator<<(std::ostream& os, const MStatus& s);

// Reports a failed status with where it happened.
void azReportStatus(const MStatus& s, const char* expr, const char* file, int line);

#define CHECK_MSTATUS(_status)                                                                                         \
    do {                                                                                                               \
        MStatus _azs = (_status);                                                                                      \
        if (_azs != MS::kSuccess) azReportStatus(_azs, #_status, __FILE__, __LINE__);                                  \
    } while (0)
#define CHECK_MSTATUS_AND_RETURN(_status, _retVal)                                                                     \
    do {                                                                                                               \
        MStatus _azs = (_status);                                                                                      \
        if (_azs != MS::kSuccess) {                                                                                    \
            azReportStatus(_azs, #_status, __FILE__, __LINE__);                                                        \
            return (_retVal);                                                                                          \
        }                                                                                                              \
    } while (0)
#define CHECK_MSTATUS_AND_RETURN_IT(_status) CHECK_MSTATUS_AND_RETURN((_status), (_status))
#define MFAIL(_status) (MS::kSuccess != (_status))
#define MSUCCESS(_status) (MS::kSuccess == (_status))

// ---------------------------------------------------------------------------------------------------------------------

class MStringArray;

class MString {
public:
    MString();
    MString(const char* text);
    MString(const char* text, int length);
    MString(const wchar_t* text);
    MString(const MString& other);
    MString(const std::string& text);
    ~MString();
    MString& operator=(const MString& other);
    MString& operator=(const char* text);
    MString& operator=(double v);
    MString& operator+=(const MString& other);
    MString& operator+=(const char* text);
    MString& operator+=(double v);
    MString& operator+=(int v);
    MString& operator+=(unsigned int v);
    MString& operator+=(float v);
    MString operator+(const MString& other) const;
    MString operator+(const char* other) const;
    MString operator+(double v) const;
    MString operator+(int v) const;
    MString operator+(unsigned int v) const;
    bool operator==(const MString& other) const;
    bool operator==(const char* other) const;
    bool operator!=(const MString& other) const;
    bool operator!=(const char* other) const;
    bool operator<(const MString& other) const;
    bool operator>(const MString& other) const;
    MString& set(const char* text);
    MString& set(const char* text, int length);
    MString& set(double v);
    MString& set(double v, int precision);
    const char* asChar() const;
    const char* asChar(int& length) const;
    const char* asUTF8() const;
    const char* asUTF8(int& length) const;
    const wchar_t* asWChar() const;
    MStatus setUTF8(const char* utf8String);
    MStatus setWChar(const wchar_t* wcharString);
    MStatus setWChar(const wchar_t* wcharString, int wcharLength);
    unsigned int length() const;
    unsigned int numChars() const;
    void clear();
    int index(char c) const;
    int rindex(char c) const;
    int indexW(const MString& s) const;
    int indexW(char c) const;
    int rindexW(const MString& s) const;
    int rindexW(char c) const;
    MStatus split(char c, MStringArray& out) const;
    MString substring(int start, int end) const;
    MString substringW(int start, int end) const;
    MString& toUpperCase();
    MString& toLowerCase();
    MString toUpperCase() const;
    MString toLowerCase() const;
    bool isShort() const;
    short asShort() const;
    bool isInt() const;
    int asInt() const;
    bool isUnsigned() const;
    unsigned int asUnsigned() const;
    bool isFloat() const;
    float asFloat() const;
    bool isDouble() const;
    double asDouble() const;
    MString expandEnvironmentVariablesAndTilde(MStatus* status = 0) const;
    MString expandFilePath(MStatus* status = 0) const;
    MString& substitute(const MString& find, const MString& with);
    MString& substituteFirst(const MString& find, const MString& with);
    MString& substituteW(const MString& find, const MString& with);
    MString& substituteFirstW(const MString& find, const MString& with);
    bool isEmpty() const;
    MStatus format(const MString& fmt, const MString& a1 = MString(), const MString& a2 = MString(),
                   const MString& a3 = MString(), const MString& a4 = MString(), const MString& a5 = MString(),
                   const MString& a6 = MString(), const MString& a7 = MString(), const MString& a8 = MString(),
                   const MString& a9 = MString(), const MString& a10 = MString());
    // The kit's own: the text as a std::string.
    const std::string& str() const { return s_; }

private:
    std::string s_;
    mutable std::wstring w_;
};

MString operator+(const char* a, const MString& b);
std::ostream& operator<<(std::ostream& os, const MString& s);

// Atomic operations on a plain int shared between threads.
class MAtomic {
public:
    static int preIncrement(volatile int* variable);
    static int postIncrement(volatile int* variable);
    static int increment(volatile int* variable, int incrementValue);
    static int preDecrement(volatile int* variable);
    static int postDecrement(volatile int* variable);
    static int decrement(volatile int* variable, int decrementValue);
    static int set(volatile int* variable, int newValue);
    static int compareAndSwap(volatile int* variable, int compareValue, int swapValue);
};

// A lightweight spin lock for very short critical sections.
class MSpinLock {
public:
    MSpinLock();
    ~MSpinLock();
    void lock();
    void unlock();
    bool tryLock();

private:
    MSpinLock(const MSpinLock&);
    MSpinLock& operator=(const MSpinLock&);
    std::atomic_flag flag_ = ATOMIC_FLAG_INIT;
};

// A mutual-exclusion lock for threads of a plug-in.
class MMutexLock {
public:
    MMutexLock();
    ~MMutexLock();
    void lock();
    void unlock();
    bool tryLock();

private:
    MMutexLock(const MMutexLock&);
    MMutexLock& operator=(const MMutexLock&);
    std::mutex mutex_;
};

// Operating-system conveniences: environment variables and directory creation.
class MCommonSystemUtils {
public:
    static MString getEnv(const MString& variable, MStatus* ResultStatus = 0);
    static MStatus putEnv(const MString& variable, const MString& value);
    static MStatus makeDirectory(const MString& path);
    static MStatus getEnv(const MString& variable, MString& result);
    static const char* className();
};

// ASCII and binary stream helpers. Text writes leave the value in its usual stream form; binary writes copy the bytes.
class MStreamUtils {
public:
    static std::ostream& stdErrorStream();
    static std::ostream& stdOutStream();
    static MStatus writeChar(std::ostream& out, const char value, bool binary = false);
    static MStatus writeCharBuffer(std::ostream& out, const char* value, bool binary = false);
    static MStatus writeInt(std::ostream& out, const int value, bool binary = false);
    static MStatus writeFloat(std::ostream& out, const float value, bool binary = false);
    static MStatus writeDouble(std::ostream& out, const double value, bool binary = false);
    static MStatus readChar(std::istream& in, char& value, bool binary = false);
    static MStatus readCharBuffer(std::istream& in, char*& value, unsigned int length, bool binary = false);
    static MStatus readInt(std::istream& in, int& value, bool binary = false);
    static MStatus readFloat(std::istream& in, float& value, bool binary = false);
    static MStatus readDouble(std::istream& in, double& value, bool binary = false);
};

// A stopwatch over a steady clock. The times are kept as seconds; elapsedTime() reports the interval to two decimals.
class MTimer {
public:
    MTimer();
    MTimer(const MTimer& other);
    ~MTimer();
    void beginTimer();
    void endTimer();
    double elapsedTime();
    MTimer& operator=(const MTimer& rhs);
    bool operator==(const MTimer& rhs) const;
    bool operator!=(const MTimer& rhs) const;
    void clear();

private:
    double begin_;
    double end_;
    bool running_;
};

// A long computation's progress and interrupt state. The kit keeps the progress values; there is no host progress bar
// or cursor to drive, and no interrupt arrives without one, so isInterruptRequested() stays false.
class MComputation {
public:
    MComputation();
    virtual ~MComputation();
    void beginComputation(bool showProgressBar = false, bool isInterruptable = true, bool useWaitCursor = true);
    bool isInterruptRequested();
    void endComputation();
    MStatus setProgressRange(const int minValue, const int maxValue);
    int progressMin(MStatus* ReturnStatus = 0) const;
    int progressMax(MStatus* ReturnStatus = 0) const;
    MStatus setProgress(const int amount);
    int progress(MStatus* ReturnStatus = 0) const;
    MStatus setProgressStatus(const MString&);
    static const char* className();

private:
    bool active_;
    bool progressBar_;
    int min_;
    int max_;
    int value_;
    MString status_;
};

// A key into a plug-in's string resource table: the plug-in id, the key and the text shown when no translation exists.
// Two ids are equal only when all three agree.
class MStringResourceId {
public:
    MStringResourceId();
    MStringResourceId(const char* pluginId, const char* keyString, const MString& defaultValue);
    MStringResourceId(const MStringResourceId& other);
    ~MStringResourceId();
    MStringResourceId& operator=(const MStringResourceId& other);
    bool operator==(const MStringResourceId& other) const;
    bool operator!=(const MStringResourceId& other) const;

private:
    friend class MStringResource;
    std::string pluginId_;
    std::string keyString_;
    std::string defaultValue_;
};

// Localizable string values registered by a plug-in and looked up by resource id.
class MStringResource {
public:
    MStringResource();
    ~MStringResource();
    static const MString getString(const MStringResourceId& id, MStatus& status);
    static MStatus registerString(const MStringResourceId& id);
};

// ---------------------------------------------------------------------------------------------------------------------
// Arrays: each array class of the reference is a class of its own over one template, so plug-ins may forward-declare them.

namespace az {
template <typename T>
class ArrayOf {
public:
    ArrayOf() {}
    ArrayOf(unsigned int n, const T& init) : v_(n, init) {}
    ArrayOf(const T* src, unsigned int n) : v_(src, src + n) {}
    unsigned int length() const { return (unsigned int)v_.size(); }
    MStatus setLength(unsigned int n) { v_.resize(n); return MS::kSuccess; }
    MStatus set(const T& x, unsigned int i) {
        if (i >= v_.size()) return MS::kFailure;
        v_[i] = x;
        return MS::kSuccess;
    }
    MStatus append(const T& x) { v_.push_back(x); return MS::kSuccess; }
    MStatus insert(const T& x, unsigned int i) {
        if (i > v_.size()) return MS::kFailure;
        v_.insert(v_.begin() + i, x);
        return MS::kSuccess;
    }
    MStatus remove(unsigned int i) {
        if (i >= v_.size()) return MS::kFailure;
        v_.erase(v_.begin() + i);
        return MS::kSuccess;
    }
    MStatus clear() { v_.clear(); return MS::kSuccess; }
    MStatus get(T* out) const {
        for (size_t i = 0; i < v_.size(); ++i) out[i] = v_[i];
        return MS::kSuccess;
    }
    MStatus copy(const ArrayOf& other) { v_ = other.v_; return MS::kSuccess; }
    void setSizeIncrement(unsigned int n) { increment_ = n ? n : 1; }
    unsigned int sizeIncrement() const { return increment_; }
    T& operator[](unsigned int i) { return v_[i]; }
    const T& operator[](unsigned int i) const { return v_[i]; }
    // STL-style access, as newer API arrays have.
    typedef typename std::vector<T>::iterator iterator;
    typedef typename std::vector<T>::const_iterator const_iterator;
    iterator begin() { return v_.begin(); }
    iterator end() { return v_.end(); }
    const_iterator begin() const { return v_.begin(); }
    const_iterator end() const { return v_.end(); }
    std::vector<T>& vec() { return v_; }
    const std::vector<T>& vec() const { return v_; }

protected:
    std::vector<T> v_;
    unsigned int increment_ = 1;
};
}

#define AZ_ARRAY(Name, T)                                                                                              \
    class Name : public az::ArrayOf<T> {                                                                               \
    public:                                                                                                            \
        typedef T Elem;                                                                                                \
        Name() {}                                                                                                      \
        Name(unsigned int n, const T& init = Elem()) : az::ArrayOf<T>(n, init) {}                                      \
        Name(const T* src, unsigned int n) : az::ArrayOf<T>(src, n) {}                                                 \
        Name(const Name& o) : az::ArrayOf<T>(o) {}                                                                     \
        ~Name() {}                                                                                                     \
        Name& operator=(const Name& o) { v_ = o.v_; return *this; }                                                    \
        typedef typename az::ArrayOf<T>::iterator iterator;                                                            \
        typedef typename az::ArrayOf<T>::const_iterator const_iterator;                                                \
        typedef iterator Iterator;                                                                                     \
        typedef const_iterator ConstIterator;                                                                          \
        T& operator[](unsigned int i) { return v_[i]; }                                                                \
        const T& operator[](unsigned int i) const { return v_[i]; }                                                    \
        MStatus set(const T& x, unsigned int i) { return az::ArrayOf<T>::set(x, i); }                                  \
        MStatus setLength(unsigned int n) { return az::ArrayOf<T>::setLength(n); }                                     \
        unsigned int length() const { return az::ArrayOf<T>::length(); }                                               \
        MStatus remove(unsigned int i) { return az::ArrayOf<T>::remove(i); }                                           \
        MStatus insert(const T& x, unsigned int i) { return az::ArrayOf<T>::insert(x, i); }                            \
        MStatus append(const T& x) { return az::ArrayOf<T>::append(x); }                                               \
        MStatus copy(const Name& other) { v_ = other.v_; return MS::kSuccess; }                                        \
        MStatus clear() { return az::ArrayOf<T>::clear(); }                                                            \
        void setSizeIncrement(unsigned int n) { az::ArrayOf<T>::setSizeIncrement(n); }                                 \
        unsigned int sizeIncrement() const { return az::ArrayOf<T>::sizeIncrement(); }                                 \
        MStatus get(T* out) const { return az::ArrayOf<T>::get(out); }                                                 \
        iterator begin() { return v_.begin(); }                                                                        \
        iterator end() { return v_.end(); }                                                                            \
        const_iterator begin() const { return v_.begin(); }                                                            \
        const_iterator end() const { return v_.end(); }                                                                \
        const_iterator cbegin() const { return v_.cbegin(); }                                                          \
        const_iterator cend() const { return v_.cend(); }                                                              \
        static const char* className() { return #Name; }                                                               \
        friend std::ostream& operator<<(std::ostream& os, const Name& a);                                              \
    };

AZ_ARRAY(MIntArray, int)
AZ_ARRAY(MInt64Array, MInt64)
AZ_ARRAY(MCallbackIdArray, MCallbackId)

// The unsigned-integer array: construction from a copy, a C array or a size, and indexed access.
class MUintArray : public az::ArrayOf<unsigned int> {
public:
    typedef az::ArrayOf<unsigned int>::iterator Iterator;
    typedef az::ArrayOf<unsigned int>::const_iterator ConstIterator;

    MUintArray() {}
    MUintArray(const MUintArray& other) : az::ArrayOf<unsigned int>(other) {}
    MUintArray(const unsigned int src[], unsigned int count) : az::ArrayOf<unsigned int>(src, count) {}
    MUintArray(unsigned int initialSize, unsigned int initialValue = 0)
        : az::ArrayOf<unsigned int>(initialSize, initialValue) {}
    ~MUintArray() {}
    MUintArray& operator=(const MUintArray& other) {
        v_ = other.v_;
        return *this;
    }
    MStatus set(unsigned int element, unsigned int index) { return az::ArrayOf<unsigned int>::set(element, index); }
    MStatus setLength(unsigned int length) { return az::ArrayOf<unsigned int>::setLength(length); }
    unsigned int length() const { return az::ArrayOf<unsigned int>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<unsigned int>::remove(index); }
    MStatus insert(unsigned int element, unsigned int index) {
        return az::ArrayOf<unsigned int>::insert(element, index);
    }
    MStatus append(unsigned int element) { return az::ArrayOf<unsigned int>::append(element); }
    MStatus copy(const MUintArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<unsigned int>::clear(); }
    MStatus get(unsigned int out[]) const { return az::ArrayOf<unsigned int>::get(out); }
    void setSizeIncrement(unsigned int increment) { az::ArrayOf<unsigned int>::setSizeIncrement(increment); }
    unsigned int sizeIncrement() const { return az::ArrayOf<unsigned int>::sizeIncrement(); }
    unsigned int operator[](unsigned int index) const { return v_[index]; }
    unsigned int& operator[](unsigned int index) { return v_[index]; }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MUintArray"; }
};

// The unsigned 64-bit array: construction from a copy, a C array or a size, and indexed access.
class MUint64Array : public az::ArrayOf<MUint64> {
public:
    typedef az::ArrayOf<MUint64>::iterator Iterator;
    typedef az::ArrayOf<MUint64>::const_iterator ConstIterator;

    MUint64Array() {}
    MUint64Array(const MUint64Array& other) : az::ArrayOf<MUint64>(other) {}
    MUint64Array(const MUint64 src[], unsigned int count) : az::ArrayOf<MUint64>(src, count) {}
    MUint64Array(unsigned int initialSize, MUint64 initialValue = 0)
        : az::ArrayOf<MUint64>(initialSize, initialValue) {}
    ~MUint64Array() {}
    MUint64Array& operator=(const MUint64Array& other) {
        v_ = other.v_;
        return *this;
    }
    MStatus set(MUint64 element, unsigned int index) { return az::ArrayOf<MUint64>::set(element, index); }
    MStatus setLength(unsigned int length) { return az::ArrayOf<MUint64>::setLength(length); }
    unsigned int length() const { return az::ArrayOf<MUint64>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<MUint64>::remove(index); }
    MStatus insert(MUint64 element, unsigned int index) { return az::ArrayOf<MUint64>::insert(element, index); }
    MStatus append(MUint64 element) { return az::ArrayOf<MUint64>::append(element); }
    MStatus copy(const MUint64Array& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<MUint64>::clear(); }
    MStatus get(MUint64 out[]) const { return az::ArrayOf<MUint64>::get(out); }
    void setSizeIncrement(unsigned int increment) { az::ArrayOf<MUint64>::setSizeIncrement(increment); }
    unsigned int sizeIncrement() const { return az::ArrayOf<MUint64>::sizeIncrement(); }
    MUint64 operator[](unsigned int index) const { return v_[index]; }
    MUint64& operator[](unsigned int index) { return v_[index]; }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MUint64Array"; }
};



// The double array also converts to and from float, as the reference's does.
class MDoubleArray : public az::ArrayOf<double> {
public:
    typedef double Elem;
    typedef az::ArrayOf<double>::iterator iterator;
    typedef az::ArrayOf<double>::const_iterator const_iterator;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;

    MDoubleArray() {}
    MDoubleArray(unsigned int n, double init = 0) : ArrayOf(n, init) {}
    MDoubleArray(const double* src, unsigned int n) : ArrayOf(src, n) {}
    MDoubleArray(const float* src, unsigned int n) : ArrayOf() {
        if (src) v_.assign(src, src + n);
    }
    MDoubleArray(const MDoubleArray& other) : ArrayOf(other) {}
    ~MDoubleArray() {}
    MDoubleArray& operator=(const MDoubleArray& other) { v_ = other.v_; return *this; }

    MStatus set(double element, unsigned int index) { return ArrayOf::set(element, index); }
    MStatus set(float element, unsigned int index) { return ArrayOf::set((double)element, index); }
    MStatus get(double* out) const { return ArrayOf::get(out); }
    MStatus get(float* out) const {
        if (!out) return MS::kFailure;
        for (size_t i = 0; i < v_.size(); ++i) out[i] = (float)v_[i];
        return MS::kSuccess;
    }
    const_iterator cbegin() const { return v_.cbegin(); }
    const_iterator cend() const { return v_.cend(); }
    static const char* className() { return "MDoubleArray"; }
    friend std::ostream& operator<<(std::ostream& os, const MDoubleArray& a);
};

// The float array also converts to and from double, as the reference's does.
class MFloatArray : public az::ArrayOf<float> {
public:
    typedef float Elem;
    typedef az::ArrayOf<float>::iterator iterator;
    typedef az::ArrayOf<float>::const_iterator const_iterator;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;

    MFloatArray() {}
    MFloatArray(unsigned int n, float init = 0) : ArrayOf(n, init) {}
    MFloatArray(const float* src, unsigned int n) : ArrayOf(src, n) {}
    MFloatArray(const double* src, unsigned int n) : ArrayOf() {
        if (src) v_.assign(src, src + n);
    }
    MFloatArray(const MFloatArray& other) : ArrayOf(other) {}
    ~MFloatArray() {}
    MFloatArray& operator=(const MFloatArray& other) { v_ = other.v_; return *this; }

    MStatus set(float element, unsigned int index) { return ArrayOf::set(element, index); }
    MStatus set(double element, unsigned int index) { return ArrayOf::set((float)element, index); }
    MStatus get(float* out) const { return ArrayOf::get(out); }
    MStatus get(double* out) const {
        if (!out) return MS::kFailure;
        for (size_t i = 0; i < v_.size(); ++i) out[i] = v_[i];
        return MS::kSuccess;
    }
    const_iterator cbegin() const { return v_.cbegin(); }
    const_iterator cend() const { return v_.cend(); }
    static const char* className() { return "MFloatArray"; }
    friend std::ostream& operator<<(std::ostream& os, const MFloatArray& a);
};

class MStringArray : public az::ArrayOf<MString> {
public:
    using Elem = MString;
    using Iterator = iterator;
    using ConstIterator = const_iterator;

    MStringArray() = default;
    MStringArray(unsigned int n, const MString& init = MString()) : ArrayOf(n, init) {}
    MStringArray(const MString* src, unsigned int n) : ArrayOf(src, n) {}
    MStringArray(const char* src[], unsigned int n) { for (unsigned int i = 0; i < n; ++i) append(MString(src[i])); }
    MStringArray(const MStringArray& other) : ArrayOf(other) {}
    MStringArray& operator=(const MStringArray& other) { v_ = other.v_; return *this; }

    MString operator[](unsigned int index) const;
    MString& operator[](unsigned int index);
    MStatus set(const MString& element, unsigned int index);
    MStatus set(char* element, unsigned int index);
    MStatus setLength(unsigned int length);
    MStatus remove(unsigned int index);
    MStatus insert(const MString& element, unsigned int index);
    MStatus append(const MString& element) { return insert(element, length()); }
    MStatus get(MString out[]) const;
    // The reference's signature returns borrowed pointers. Treat the strings as read-only.
    MStatus get(char* out[]) const;
    int indexOf(const MString& element) const;
    void setSizeIncrement(unsigned int increment) { increment_ = increment; }
    unsigned int sizeIncrement() const { return increment_; }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }

private:
    void reserveFor(size_t length);
    unsigned int increment_ = 8;
};

// A string interned once and compared by identity. Copies share the stored text, so equality is constant time.
class MUniqueString {
public:
    MUniqueString();
    MUniqueString(const MUniqueString& other);
    ~MUniqueString();
    MUniqueString(MUniqueString&& other);
    MUniqueString& operator=(MUniqueString&& other);
    const MString& string() const;
    size_t hash() const;
    bool operator==(const MUniqueString& other) const;
    bool operator!=(const MUniqueString& other) const;
    bool operator>(const MUniqueString& other) const;
    bool operator>=(const MUniqueString& other) const;
    bool operator<(const MUniqueString& other) const;
    bool operator<=(const MUniqueString& other) const;
    bool operator==(const MString& other) const;
    bool operator==(const char* other) const;
    bool operator!=(const MString& other) const;
    bool operator!=(const char* other) const;
    static MUniqueString intern(const MString& s);

    // The kit's own: the interned identity, for containers and the ordering operators.
    std::size_t identity() const;

    // The kit's own: the record the table keeps alive while any copy exists.
    struct Entry;

private:
    std::shared_ptr<const Entry> entry_;
};

// A URI in the RFC 3986 sense: scheme, authority (user info, host and port), path, query and fragment. Components are
// kept as given; asString() joins them back in that order. Query pairs keep their order and repeats, and the default
// separators are '=' between a key and value and '&' between pairs.
class MURI {
public:
    MURI();
    MURI(const MString& URI);
    MURI(const MURI& other);
    ~MURI();
    MURI& operator=(const MURI& rhs);
    MURI& operator=(const MString& URI);
    bool operator==(const MURI& rhs) const;
    bool operator!=(const MURI& rhs) const;
    MStatus copy(const MURI& other);
    MStatus setURI(const MString& URI);
    MStatus setScheme(const MString& scheme);
    MStatus setPath(const MString& path);
    MStatus setFragment(const MString& fragment);
    MStatus setFileName(const MString& fileName);
    MStatus setDirectory(const MString& directory);
    MStatus setAuthority(const MString& authority);
    MStatus setUserInfo(const MString& userInfo);
    MStatus setUserName(const MString& userName);
    MStatus setPassword(const MString& password);
    MStatus setHost(const MString& host);
    MStatus setPort(int port);
    MStatus addQueryItem(const MString& key, const MString& value);
    MStatus setQueryDelimiters(char valueDelimiter, char pairDelimiter);
    MString asString() const;
    MString getScheme() const;
    MString getPath() const;
    MString getFragment() const;
    MString getFileName(bool includeExtension = true) const;
    MString getDirectory() const;
    MString getAuthority() const;
    MString getUserInfo() const;
    MString getUserName() const;
    MString getPassword() const;
    MString getHost() const;
    int getPort() const;
    MStringArray getAllQueryItemKeys() const;
    MString getQueryItemValue(const MString& key) const;
    MStringArray getAllQueryItemValues(const MString& key) const;
    char getQueryValueDelimiter() const;
    char getQueryPairDelimiter() const;
    MStatus removeQueryItem(const MString& key);
    MStatus removeAllQueryItems(const MString& key);
    bool isEmpty() const;
    bool isValid() const;
    MStatus clear();
    static bool isValidURI(const MString& URI);
    static const char* className();

private:
    struct QueryItem {
        std::string key;
        std::string value;
        bool hasValue = false;
    };
    void parse(const std::string& uri);

    std::string scheme_;
    std::string userName_;
    std::string password_;
    std::string host_;
    int port_ = -1;
    std::string path_;
    std::vector<QueryItem> query_;
    std::string fragment_;
    bool hasAuthority_ = false;
    bool hasQuery_ = false;
    bool hasFragment_ = false;
    bool hasPassword_ = false;
    bool authorityValid_ = true;
    char valueDelimiter_ = '=';
    char pairDelimiter_ = '&';
};

std::ostream& operator<<(std::ostream& os, const MIntArray& a);
std::ostream& operator<<(std::ostream& os, const MInt64Array& a);
std::ostream& operator<<(std::ostream& os, const MFloatArray& a);
std::ostream& operator<<(std::ostream& os, const MDoubleArray& a);
std::ostream& operator<<(std::ostream& os, const MCallbackIdArray& a);
std::ostream& operator<<(std::ostream& os, const MUintArray& a);
std::ostream& operator<<(std::ostream& os, const MUint64Array& a);

class MVector;
class MVectorArray;

// The value a MEL command returned, kept in the type the command produced.
class MCommandResult {
public:
    enum Type {
        kInvalid = 0,
        kInt,
        kInt64,
        kIntArray,
        kInt64Array,
        kDouble,
        kDoubleArray,
        kString,
        kStringArray,
        kVector,
        kVectorArray,
        kMatrix,
        kMatrixArray
    };

    MCommandResult(MStatus* ReturnStatus = 0);
    virtual ~MCommandResult();
    Type resultType(MStatus* ReturnStatus = 0) const;
    MStatus getResult(int& result) const;
    MStatus getResult(MInt64& result) const;
    MStatus getResult(MIntArray& result) const;
    MStatus getResult(MInt64Array& result) const;
    MStatus getResult(double& result) const;
    MStatus getResult(MDoubleArray& result) const;
    MString stringResult(MStatus* ReturnResult = 0) const;
    MStatus getResult(MString& result) const;
    MStatus getResult(MStringArray& result) const;
    MStatus getResult(MVector& result) const;
    MStatus getResult(MVectorArray& result) const;
    MStatus getResult(MDoubleArray& result, int& numRows, int& numColumns) const;
    static const char* className();

    // The kit's own: fills the result the way a command would have.
    void setResult(int value);
    void setResult(MInt64 value);
    void setResult(const MIntArray& value);
    void setResult(const MInt64Array& value);
    void setResult(double value);
    void setResult(const MDoubleArray& value);
    void setResult(const MString& value);
    void setResult(const MStringArray& value);
    void setResult(const MVector& value);
    void setResult(const MVectorArray& value);
    void setMatrixResult(const MDoubleArray& value, int numRows, int numColumns);

private:
    Type type_;
    int intValue_;
    MInt64 int64Value_;
    MIntArray intArray_;
    MInt64Array int64Array_;
    double doubleValue_;
    MDoubleArray doubleArray_;
    MString stringValue_;
    MStringArray stringArray_;
    double vectorValue_[3];
    std::vector<double> vectorArrayValues_;
    MDoubleArray matrixValues_;
    int matrixRows_;
    int matrixColumns_;
};

// ---------------------------------------------------------------------------------------------------------------------

class MTypeId {
public:
    MTypeId();
    MTypeId(unsigned int id);
    MTypeId(unsigned int prefix, unsigned int id);
    MTypeId(const MTypeId& other);
    ~MTypeId();
    MTypeId& operator=(const MTypeId& other);
    bool operator==(const MTypeId& other) const;
    bool operator!=(const MTypeId& other) const;
    unsigned int id(MStatus* status = 0) const;
    static const char* className() { return "MTypeId"; }

private:
    unsigned int id_;
};

// Function set and object kinds. A subset, with the reference's numbers (2027).
class MFn {
public:
    MFn();
    enum Type {
        kInvalid = 0,
        kBase = 1,
        kNamedObject = 2,
        kDependencyNode = 4,
        kDagNode = 107,
        kTransform = 110,
        kJoint = 121,
        kIkHandle = 120,
        kIkEffector = 119,
        kShape = 248,
        kGeometric = 265,
        kSurface = 293,
        kMesh = 296,
        kSubdiv = 685,
        kSubdivData = 812,
        kCurve = 266,
        kNurbsCurve = 267,
        kNurbsSurface = 294,
        kLocator = 281,
        kCamera = 250,
        kLight = 302,
        kAmbientLight = 303,
        kNonAmbientLight = 304,
        kAreaLight = 305,
        kNonExtendedLight = 307,
        kDirectionalLight = 308,
        kPointLight = 309,
        kSpotLight = 310,
        kVolumeLight = 898,
        kLattice = 279,
        kGeometryFilt = 334,
        kWeightGeometryFilt = 346,
        kSkinClusterFilter = 687,
        kBlendShape = 336,
        kCluster = 251,
        kFFD = 339,
        kNonLinear = 624,
        kAnisotropy = 623,
        kWire = 355,
        kTweak = 345,
        kPolyTweak = 402,
        kAnimCurve = 7,
        kAnimCurveTimeToAngular = 8,
        kAnimCurveTimeToDistance = 9,
        kAnimCurveTimeToTime = 10,
        kAnimCurveTimeToUnitless = 11,
        kAnimCurveUnitlessToAngular = 12,
        kAnimCurveUnitlessToDistance = 13,
        kAnimCurveUnitlessToTime = 14,
        kAnimCurveUnitlessToUnitless = 15,
        kConstraint = 933,
        kAimConstraint = 111,
        kOrientConstraint = 239,
        kParentConstraint = 242,
        kPointConstraint = 240,
        kScaleConstraint = 244,
        kSet = 471,
        kShadingEngine = 320,
        kExpression = 327,
        kLambert = 371,
        kReflect = 372,
        kBlinn = 373,
        kPhong = 374,
        kPhongExplorer = 375,
        kLayeredShader = 376,
        kStandardSurface = 377,
        kMultiplyDivide = 448,
        kPolyCreator = 435,
        kPolyPrimitive = 436,
        kPolyCube = 438,
        kPolySphere = 441,
        kPolyCylinder = 439,
        kPolyCone = 437,
        kPolyMesh = 440,
        kPolyTorus = 442,
        kPartition = 456,
        kPluginDependNode = 459,
        kPluginDeformerNode = 616,
        kPluginLocatorNode = 460,
        kPluginTransformNode = 914,
        kPluginConstraintNode = 1018,
        kPluginShape = 712,
        kSubdivCVComponent = 702,
        kSubdivEdgeComponent = 703,
        kSubdivFaceComponent = 704,
        kPluginIkSolver = 762,
        kReference = 756,
        kInstancer = 763,
        kPluginData = 602,
        kSphereData = 605,
        kWeightFunctionData = 1148,
        kDisplayLayer = 734,
        kTime = 520,
        kUnknown = 532,
        kAttribute = 565,
        kNumericAttribute = 566,
        kUnitAttribute = 573,
        kTypedAttribute = 574,
        kEnumAttribute = 572,
        kCompoundAttribute = 575,
        kLightDataAttribute = 577,
        kMatrixAttribute = 578,
        kMessageAttribute = 580,
        kGenericAttribute = 576,
        kAttribute3Double = 752,
        kAttribute3Float = 753,
        kDoubleLinearAttribute = 569,
        kDoubleAngleAttribute = 567,
        kTimeAttribute = 571,
        kData = 583,
        kNumericData = 593,
        kMeshData = 590,
        kMatrixData = 589,
        kStringData = 606,
        kGeometryData = 713,
        kNurbsSurfaceData = 591,
        kNurbsCurveData = 592,
        kDoubleArrayData = 585,
        kLatticeData = 588,
        kFloatArrayData = 1038,
        kIntArrayData = 586,
        kUintArrayData = 587,
        kStringArrayData = 607,
        kPointArrayData = 603,
        kVectorArrayData = 608,
        kMatrixArrayData = 604,
        kUInt64ArrayData = 814,
        kFloatVectorArrayData = 1015,
        kRamp = 504,
        kComponent = 535,
        kIsoparmComponent = 540,
        kSurfaceCVComponent = 542,
        kSurfaceEPComponent = 543,
        kSurfaceKnotComponent = 544,
        kSingleIndexedComponent = 714,
        kDoubleIndexedComponent = 715,
        kTripleIndexedComponent = 716,
        kUint64SingleIndexedComponent = 1041,
        kMeshComponent = 550,
        kMeshVertComponent = 554,
        kMeshEdgeComponent = 551,
        kMeshPolygonComponent = 552,
        kMeshMapComponent = 818,
        kMeshVtxFaceComponent = 746,
        kCurveCVComponent = 536,
        kCurveEPComponent = 537,
        kPlugin = 582,
        kWorld = 247,
        kAssembly = 1082,
        kContainer = 1014,
        kToolContext = 1095,
        kCameraSet = 1012,
        kComponentListData = 1200,
        kDynArrayAttrsData = 1201,
    };
};

class MObject {
public:
    MObject();
    MObject(const MObject& other);
    ~MObject();
    MObject& operator=(const MObject& other);
    bool isNull() const;
    MFn::Type apiType() const;
    bool hasFn(MFn::Type type) const;
    const char* apiTypeStr() const;
    bool operator==(const MObject& other) const;
    bool operator!=(const MObject& other) const;
    static const MObject kNullObj;

    // The kit's own.
    explicit MObject(const std::shared_ptr<az::ObjectData>& d);
    const std::shared_ptr<az::ObjectData>& azData() const { return d_; }

private:
    std::shared_ptr<az::ObjectData> d_;
};

AZ_ARRAY(MObjectArray, MObject)

class MObjectHandle {
public:
    MObjectHandle();
    MObjectHandle(const MObject& o);
    MObject object() const;
    const MObject& objectRef() const;
    bool isValid() const;
    bool isAlive() const;
    unsigned int hashCode() const;
    MObjectHandle& operator=(const MObject& o);
    MObjectHandle& operator=(const MObjectHandle& o);
    bool operator==(const MObjectHandle& o) const;
    bool operator==(const MObject& o) const;
    bool operator!=(const MObjectHandle& o) const;
    bool operator!=(const MObject& o) const;
    static unsigned int objectHashCode(const MObject& o);

private:
    MObject o_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Units

class MTime {
public:
    typedef int64_t MTick;
    enum Unit {
        kInvalid = 0,
        kHours,
        kMinutes,
        kSeconds,
        kMilliseconds,
        k15FPS,
        k24FPS,
        k25FPS,
        k30FPS,
        k48FPS,
        k50FPS,
        k60FPS,
        k120FPS,
        kGames = k15FPS,
        kFilm = k24FPS,
        kPALFrame = k25FPS,
        kNTSCFrame = k30FPS,
        kShowScan = k48FPS,
        kPALField = k50FPS,
        kNTSCField = k60FPS,
        kUserDef,
        kLast
    };
    MTime();
    MTime(double value, Unit unit = kInvalid);
    MTime(const MTime& other);
    MTime& operator=(const MTime& other);
    Unit unit() const;
    double value() const;
    MStatus setUnit(Unit u);
    MStatus setValue(double v);
    double as(Unit u) const;
    double asUnits(Unit u) const;
    static Unit uiUnit();
    static MStatus setUIUnit(Unit u);
    static double framesPerSecond(Unit u);
    MTime operator+(const MTime& o) const;
    MTime operator-(const MTime& o) const;
    MTime operator*(double d) const;
    MTime operator/(double d) const;
    MTime& operator+=(const MTime& o);
    MTime& operator-=(const MTime& o);
    MTime& operator*=(double d);
    MTime& operator/=(double d);
    MTime& operator++();
    MTime& operator++(int);
    MTime& operator--();
    MTime& operator--(int);
    static MTick ticksPerSecond();
    bool operator==(const MTime& o) const;
    bool operator!=(const MTime& o) const;
    bool operator<(const MTime& o) const;
    bool operator>(const MTime& o) const;
    bool operator<=(const MTime& o) const;
    bool operator>=(const MTime& o) const;

private:
    double seconds_;
    Unit unit_;
};

// A run of times, with the reference's iterator and copy spellings.
class MTimeArray : public az::ArrayOf<MTime> {
public:
    typedef MTime Elem;
    typedef az::ArrayOf<MTime>::iterator Iterator;
    typedef az::ArrayOf<MTime>::const_iterator ConstIterator;

    MTimeArray() {}
    MTimeArray(const MTimeArray& other) : az::ArrayOf<MTime>(other) {}
    MTimeArray(const MTime src[], unsigned int count) : az::ArrayOf<MTime>(src, count) {}
    MTimeArray(unsigned int initialSize, const MTime& initialValue = MTime()) : az::ArrayOf<MTime>(initialSize, initialValue) {}
    ~MTimeArray() {}
    MTimeArray& operator=(const MTimeArray& other) { v_ = other.v_; return *this; }
    MTime& operator[](unsigned int index) { return v_[index]; }
    const MTime& operator[](unsigned int index) const { return v_[index]; }
    MStatus set(const MTime& element, unsigned int index) { return az::ArrayOf<MTime>::set(element, index); }
    MStatus setLength(unsigned int length) { return az::ArrayOf<MTime>::setLength(length); }
    unsigned int length() const { return az::ArrayOf<MTime>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<MTime>::remove(index); }
    MStatus insert(const MTime& element, unsigned int index) { return az::ArrayOf<MTime>::insert(element, index); }
    MStatus append(const MTime& element) { return az::ArrayOf<MTime>::append(element); }
    MStatus copy(const MTimeArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<MTime>::clear(); }
    void setSizeIncrement(unsigned int increment) { az::ArrayOf<MTime>::setSizeIncrement(increment); }
    unsigned int sizeIncrement() const { return az::ArrayOf<MTime>::sizeIncrement(); }
    MStatus get(MTime array[]) const { return az::ArrayOf<MTime>::get(array); }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MTimeArray"; }
};

class MAngle {
public:
    enum Unit { kInvalid = 0, kRadians, kDegrees, kAngMinutes, kAngSeconds, kLast };
    MAngle();
    MAngle(double value, Unit unit = kRadians);
    MAngle(const MAngle& other);
    MAngle& operator=(const MAngle& other);
    Unit unit() const;
    double value() const;
    MStatus setUnit(Unit u);
    MStatus setValue(double v);
    double as(Unit u, MStatus* ReturnStatus = 0) const;
    double asUnits(Unit u, MStatus* ReturnStatus = 0) const;
    double asRadians() const;
    double asDegrees() const;
    double asAngMinutes() const;
    double asAngSeconds() const;
    static Unit uiUnit();
    static MStatus setUIUnit(Unit u);
    static Unit internalUnit();
    static double internalToUI(double internalValue);
    static double uiToInternal(double uiValue);
    static MStatus setInternalUnit(Unit internalUnit);
    static const char* className();

private:
    double radians_;
    Unit unit_;
};

class MDistance {
public:
    enum Unit { kInvalid = 0, kInches, kFeet, kYards, kMiles, kMillimeters, kCentimeters, kKilometers, kMeters, kLast };
    MDistance();
    MDistance(double value, Unit unit = kCentimeters);
    MDistance(const MDistance& other);
    MDistance& operator=(const MDistance& other);
    Unit unit() const;
    double value() const;
    MStatus setUnit(Unit u);
    MStatus setValue(double v);
    double as(Unit u, MStatus* status = 0) const;
    double asUnits(Unit u, MStatus* status = 0) const;
    double asCentimeters() const;
    double asMeters() const;
    double asMillimeters() const;
    double asInches() const;
    double asFeet() const;
    double asYards() const;
    double asMiles() const;
    double asKilometers() const;
    static Unit uiUnit();
    static MStatus setUIUnit(Unit u);
    static Unit internalUnit();
    // A number in the internal unit as the UI unit, and the other way round.
    static double internalToUI(double internalValue);
    static double uiToInternal(double uiValue);
    static MStatus setInternalUnit(Unit internalUnit);
    static const char* className();

private:
    double cm_;
    Unit unit_;
};

// The profiler records named events, counters and categories in this process. There is no sampled profiler in the
// host, so the times are markers taken from the steady clock and a recording is the kit's own text file. Calls that
// would sample a running process, such as a per-CPU breakdown, answer with the thread's id and CPU 0.
class MProfiler {
public:
    enum ProfilingColor {
        kRed = 0,
        kOrange,
        kYellow,
        kGreen,
        kBlue,
        kPurple,
        kCyan,
        kGrey,
        kBlack,
        kWhite,
        kColorCount
    };

    static int addCategory(const char* categoryName, const char* categoryInfo);
    static int addCategory(const char* categoryName);
    static int registerCategory(const char* categoryName, const char* categoryInfo = 0);
    static int removeCategory(const char* categoryName);
    static void getAllCategories(MStringArray& categoryNames, MStringArray& categoryInfo);
    static void getAllCategories(MStringArray& categoryNames);
    static int getCategoryIndex(const char* categoryName);
    static const char* getCategoryName(int categoryId);
    static const char* getCategoryInfo(int categoryId);
    static int getCategoryCount();
    static bool categoryRecording(const char* categoryName);
    static bool categoryRecording(int categoryId);
    static void setCategoryRecording(const char* categoryName, bool active);
    static void setCategoryRecording(int categoryId, bool active);

    static void signalEvent(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description = 0);
    static int eventBegin(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description = 0);
    static void eventEnd(int eventId);
    static int begin(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description = 0);
    static void end(int eventId);
    static void beginFrame();
    static void endFrame();

    static int getEventCount();
    static MUint64 getEventTime(int eventIndex);
    static int getEventDuration(int eventIndex);
    static const char* getEventName(int eventIndex);
    static const char* getDescription(int eventIndex);
    static int getEventCategory(int eventIndex);
    static int getThreadId(int eventIndex);
    static int getCPUId(int eventIndex);
    static bool isSignalEvent(int eventIndex);
    static ProfilingColor getColor(int eventIndex);
    static int getThreadDuration(int eventIndex);

    static int getSampleCount();
    static MUint64 getSampleTime(int sampleIndex);
    static int getSampleDuration(int sampleIndex);
    static const char* getSampleName(int sampleIndex);
    static int getSampleCategory(int sampleIndex);

    static int addCounter(const char* counterName, int initialValue = 0);
    static void setCounter(const char* counterName, int value);
    static void setCounter(int counterIndex, int value);
    static int getCounterCount();
    static const char* getCounterName(int counterIndex);
    static int getCounterValue(int counterIndex);
    static int getCounterValue(const char* counterName);

    static int getBufferSize();
    static MStatus setBufferSize(int sizeInMegabytes);
    static bool recordingActive();
    static bool eventDataAvailable();
    static bool resetRecording();
    static void setRecordingActive(bool val);
    static bool saveRecording(const MString& fileName);
    static bool loadRecording(const MString& fileName);
    static bool isDataFromFile();
    static int getNumberOfCPUs();
    static void enable();
    static void disable();
    static bool isEnabled();
    static void setEnabled(bool val);
    static const char* className();
};

// A block of code measured as one profiler event. Building the scope starts the event and destroying it ends the
// event, so the measurement follows the block even when it leaves through an early return.
class MProfilingScope {
public:
    MProfilingScope(int categoryId, MProfiler::ProfilingColor colorIndex, const char* eventName,
                    const char* description = 0, const MObject& associatedNode = MObject::kNullObj,
                    MStatus* ReturnStatus = 0);
    ~MProfilingScope();
    static const char* className();

private:
    MProfilingScope(const MProfilingScope&);
    MProfilingScope& operator=(const MProfilingScope&);
    int eventId_;
};

class MSpace {
public:
    enum Space { kInvalid = 0, kTransform, kPreTransform, kPostTransform, kWorld, kObject = kPreTransform, kLast };
};

// ---------------------------------------------------------------------------------------------------------------------
// Images

// A four-character IFF block tag. The four bytes are held most significant first, so a tag built from a word reads
// the same as the equivalent integer.
class MIffTag {
public:
    MIffTag();
    MIffTag(unsigned char a, unsigned char b, unsigned char c, unsigned char d);
    MIffTag(unsigned int tag);
    ~MIffTag();
    bool operator==(const MIffTag& tag) const;

    static const MIffTag kFORM;
    static const MIffTag kCAT;
    static const MIffTag kLIST;
    static const MIffTag kPROP;
    static const MIffTag kFOR4;
    static const MIffTag kFOR8;
    static const MIffTag kCAT4;
    static const MIffTag kCAT8;
    static const MIffTag kLIS4;
    static const MIffTag kLIS8;
    static const MIffTag kPRO4;
    static const MIffTag kPRO8;

private:
    unsigned int value_;
    friend class MIffFile;
};

// Reads an IFF image file: groups, chunks and the numbers they hold.
class MIffFile {
public:
    MIffFile();
    MIffFile(const MString& fileName);
    virtual ~MIffFile();
    MStatus open(const MString& fileName);
    MStatus close();
    bool isActive() const;
    MStatus beginReadGroup(MIffTag& id, MIffTag& type);
    MStatus endReadGroup();
    const void* getChunk(MIffTag& chunkTag, unsigned* byteCount);
    MStatus beginGet(MIffTag& chunkTag, unsigned* byteCount);
    MStatus endGet();
    int get(void* buf, unsigned byteCount, MStatus* stat = 0);
    MStatus iffGetShort(short int& result);
    MStatus iffGetInt(int& result);
    MStatus iffGetFloat(float& result);
    static const char* className();

private:
    struct Group {
        size_t begin;
        size_t end;
    };
    bool inGroup() const;
    size_t currentEnd() const;
    std::vector<unsigned char> bytes_;
    size_t at_;
    size_t chunkAt_;
    size_t chunkEnd_;
    std::vector<Group> groups_;
    bool active_;
};

class MImage {
public:
    enum MPixelType { kUnknown, kByte, kFloat };
    enum MImageFilterFormat { kNoFormat, kHeightFieldBumpFormat, kNormalMapBumpFormat, kUnknownFormat };

    static const char* kIffStringDefault;
    static const char* kIffString;
    static const char* kJpegString;
    static const char* kPngString;
    static const char* kTiffString;
    static const char* kTgaString;
    static const char* kBmpString;
    static const char* kDdsString;
    static const char* kHdrString;
    static const char* kNullString;

    MImage();
    MImage(const MImage& other);
    MImage& operator=(const MImage& other);
    ~MImage();

    MStatus create(unsigned int width, unsigned int height, unsigned int channels = 4, MPixelType type = kByte);
    MStatus readFromFile(MString pathname, MPixelType type = kByte);
    MStatus readFromTextureNode(const MObject& fileTextureObject, MPixelType type = kByte);
    MStatus read(const MString& pathname, MPixelType type = kByte);
    MStatus write(const MString& pathname, const MString& outputFormat = kIffStringDefault) const;
    MStatus writeToFile(MString pathname, MString outputFormat = kIffStringDefault) const;
    MStatus writeToFileWithDepth(MString pathname, MString outputFormat = kIffStringDefault, bool writeDepth = false) const;

    bool haveImage() const;
    bool isRGBA() const;
    bool isGray() const;
    bool haveDepth() const;
    unsigned int width() const;
    unsigned int height() const;
    unsigned int channels() const;
    unsigned int depth() const;
    MStatus getSize(unsigned int& width, unsigned int& height) const;
    MPixelType pixelType() const;

    unsigned char* pixels() const;
    float* floatPixels() const;
    unsigned char* channel(unsigned int channel) const;
    float* floatChannel(unsigned int channel) const;
    unsigned char* pixel(unsigned int x, unsigned int y) const;
    float* floatPixel(unsigned int x, unsigned int y) const;
    MStatus getPixel(unsigned int x, unsigned int y, unsigned char rgba[4]) const;
    MStatus getPixel(unsigned int x, unsigned int y, float rgba[4]) const;
    MStatus getPixel(unsigned int x, unsigned int y, MColor& color) const;
    MStatus setPixel(unsigned int x, unsigned int y, const unsigned char rgba[4]);
    MStatus setPixel(unsigned int x, unsigned int y, const float rgba[4]);
    MStatus setPixel(unsigned int x, unsigned int y, const MColor& color);
    void setPixels(unsigned char* pixels, unsigned int width, unsigned int height);
    void setFloatPixels(float* pixels, unsigned int width, unsigned int height, unsigned int channels = 4);

    MStatus getDepthMapSize(unsigned int& width, unsigned int& height) const;
    MStatus getDepthMapRange(float& minValue, float& maxValue) const;
    MStatus setDepthMap(float* depth, unsigned int width, unsigned int height);
    MStatus setDepthMap(const MFloatArray& depth, unsigned int width, unsigned int height);
    float* depthMap(MStatus* ReturnStatus = NULL) const;
    MStatus readDepthMap(MString pathname);

    MStatus resize(int width, int height, bool preserveAspectRatio = true);
    MStatus filter(MImageFilterFormat sourceFormat, MImageFilterFormat targetFormat, double scale = 1.0, double offset = 0.0);
    MStatus convertPixelFormat(MPixelType type, double scale = 1.0, double offset = 0.0);
    MStatus release();
    void verticalFlip();
    void setRGBA(bool rgbaFormat);

    static bool filterExists(MImageFilterFormat sourceFormat, MImageFilterFormat targetFormat);
    static const char* className();
    static MString formatFromPath(const MString& pathname);

private:
    void clearPixels();
    void computeDepthRange();
    size_t index(unsigned int x, unsigned int y, unsigned int c) const;
    bool validPixel(unsigned int x, unsigned int y) const;

    unsigned int width_;
    unsigned int height_;
    unsigned int channels_;
    MPixelType type_;
    bool rgba_;
    std::vector<unsigned char> bytes_;
    std::vector<float> floats_;
    std::vector<float> depth_;
    unsigned int depthWidth_;
    unsigned int depthHeight_;
    float depthMin_;
    float depthMax_;
};

// The dimensions, pixel kind and texture kind of an image file, as a reader describes it.
class MImageFileInfo {
public:
    enum MHwTextureType { kHwTextureUnknown, kHwTexture1D, kHwTexture2D, kHwTexture3D, kHwTextureRectangle, kHwTextureCubeMap };
    enum MImageType { kImageTypeUnknown, kImageTypeColor, kImageTypeNormal, kImageTypeBump };

    MImageFileInfo();
    void width(unsigned int value);
    void height(unsigned int value);
    void channels(unsigned int value);
    void numberOfImages(unsigned int value);
    void pixelType(MImage::MPixelType value);
    void imageType(MImageType value);
    void hardwareType(MHwTextureType value);
    void hasAlpha(bool value);
    void hasMipMaps(bool value);
    unsigned int width() const;
    unsigned int height() const;
    unsigned int channels() const;
    unsigned int numberOfImages() const;
    MImage::MPixelType pixelType() const;
    MImageType imageType() const;
    MHwTextureType hardwareType() const;
    bool hasAlpha() const;
    bool hasMipMaps() const;

private:
    unsigned int width_;
    unsigned int height_;
    unsigned int channels_;
    unsigned int images_;
    MImage::MPixelType pixelType_;
    MImageType imageType_;
    MHwTextureType hardwareType_;
    bool alpha_;
    bool mipMaps_;
};

#endif
