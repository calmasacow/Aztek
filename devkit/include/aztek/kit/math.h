// Aztek plug-in kit: vectors, points, matrices, rotations. Row vectors, as the API has them: p * M.
#ifndef AZTEK_KIT_MATH_H
#define AZTEK_KIT_MATH_H

#include "base.h"

class MPoint;
class MFloatPoint;
class MFloatVector;
class MMatrix;
class MFloatMatrix;
class MQuaternion;
class MEulerRotation;

class MVector {
public:
    enum Axis { kXaxis, kYaxis, kZaxis, kWaxis };
    MVector() : x(0), y(0), z(0) {}
    MVector(double xx, double yy, double zz = 0.0) : x(xx), y(yy), z(zz) {}
    MVector(const double d[3]) : x(d[0]), y(d[1]), z(d[2]) {}
    MVector(const float d[3]) : x(d[0]), y(d[1]), z(d[2]) {}
    MVector(const MPoint& p);
    MVector(const MFloatVector& v);
    MVector(const MFloatPoint& p);
    double operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : z; }
    double& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : z; }
    double operator()(unsigned int i) const { return (*this)[i]; }
    double& operator()(unsigned int i) { return (*this)[i]; }
    MVector operator+(const MVector& o) const { return MVector(x + o.x, y + o.y, z + o.z); }
    MVector operator-(const MVector& o) const { return MVector(x - o.x, y - o.y, z - o.z); }
    MVector operator-() const { return MVector(-x, -y, -z); }
    MVector operator*(double s) const { return MVector(x * s, y * s, z * s); }
    MVector operator*(int s) const { return *this * double(s); }
    MVector operator*(short s) const { return *this * double(s); }
    MVector operator*(unsigned int s) const { return *this * double(s); }
    MVector operator*(unsigned short s) const { return *this * double(s); }
    MVector operator*(float s) const { return *this * double(s); }
    MVector operator/(double s) const { return MVector(x / s, y / s, z / s); }
    double operator*(const MVector& o) const { return x * o.x + y * o.y + z * o.z; }
    MVector operator^(const MVector& o) const { return MVector(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x); }
    MVector operator*(const MMatrix& m) const;
    MVector& operator*=(const MMatrix& m);
    MVector& operator+=(const MVector& o) { x += o.x; y += o.y; z += o.z; return *this; }
    MVector& operator-=(const MVector& o) { x -= o.x; y -= o.y; z -= o.z; return *this; }
    MVector& operator*=(double s) { x *= s; y *= s; z *= s; return *this; }
    MVector& operator*=(int s) { return *this *= double(s); }
    MVector& operator*=(short s) { return *this *= double(s); }
    MVector& operator*=(unsigned int s) { return *this *= double(s); }
    MVector& operator*=(unsigned short s) { return *this *= double(s); }
    MVector& operator*=(float s) { return *this *= double(s); }
    MVector& operator/=(double s) { x /= s; y /= s; z /= s; return *this; }
    bool operator==(const MVector& o) const { return x == o.x && y == o.y && z == o.z; }
    bool operator!=(const MVector& o) const { return !(*this == o); }
    MVector rotateBy(const MQuaternion& q) const;
    MVector rotateBy(const MEulerRotation& e) const;
    MQuaternion rotateTo(const MVector& to) const;
    MStatus get(double out[3]) const { out[0] = x; out[1] = y; out[2] = z; return MS::kSuccess; }
    double length() const;
    double lengthSquared() const { return x * x + y * y + z * z; }
    MVector normal() const;
    MStatus normalize();
    double angle(const MVector& o) const;
    bool isEquivalent(const MVector& o, double tol = 1e-10) const;
    bool isParallel(const MVector& o, double tol = 1e-10) const;
    MVector transformAsNormal(const MMatrix& m) const;
    double x, y, z;
    static const MVector zero, one, xAxis, yAxis, zAxis, xNegAxis, yNegAxis, zNegAxis;
};
// A number of any type times a vector, as the reference declares them: one for each, so none is ambiguous.
MVector operator*(int s, const MVector& v);
MVector operator*(short s, const MVector& v);
MVector operator*(unsigned int s, const MVector& v);
MVector operator*(unsigned short s, const MVector& v);
MVector operator*(float s, const MVector& v);
MVector operator*(double s, const MVector& v);
MVector operator*(const MMatrix& m, const MVector& v);
std::ostream& operator<<(std::ostream& os, const MVector& v);

class MFloatVector {
public:
    MFloatVector() : x(0), y(0), z(0) {}
    MFloatVector(float xx, float yy, float zz = 0.0f) : x(xx), y(yy), z(zz) {}
    MFloatVector(const float d[3]) : x(d[0]), y(d[1]), z(d[2]) {}
    MFloatVector(const MVector& v) : x((float)v.x), y((float)v.y), z((float)v.z) {}
    MFloatVector(const MFloatPoint& p);
    MFloatVector(const MPoint& p);
    float operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : z; }
    float& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : z; }
    float operator()(unsigned int i) const { return (*this)[i]; }
    float& operator()(unsigned int i) { return (*this)[i]; }
    MFloatVector operator+(const MFloatVector& o) const { return MFloatVector(x + o.x, y + o.y, z + o.z); }
    MFloatVector operator-(const MFloatVector& o) const { return MFloatVector(x - o.x, y - o.y, z - o.z); }
    MFloatVector operator-() const { return MFloatVector(-x, -y, -z); }
    MFloatVector operator*(float s) const { return MFloatVector(x * s, y * s, z * s); }
    MFloatVector operator/(float s) const { return MFloatVector(x / s, y / s, z / s); }
    float operator*(const MFloatVector& o) const { return x * o.x + y * o.y + z * o.z; }
    MFloatVector operator^(const MFloatVector& o) const { return MFloatVector(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x); }
    MFloatVector operator*(const MFloatMatrix& m) const;
    MFloatVector& operator+=(const MFloatVector& o) { x += o.x; y += o.y; z += o.z; return *this; }
    MFloatVector& operator-=(const MFloatVector& o) { x -= o.x; y -= o.y; z -= o.z; return *this; }
    MFloatVector operator*(int s) const { return *this * (float)s; }
    MFloatVector operator*(short s) const { return *this * (float)s; }
    MFloatVector operator*(unsigned int s) const { return *this * (float)s; }
    MFloatVector operator*(unsigned short s) const { return *this * (float)s; }
    MFloatVector operator*(double s) const { return *this * (float)s; }
    MFloatVector& operator*=(int s) { return *this *= (float)s; }
    MFloatVector& operator*=(short s) { return *this *= (float)s; }
    MFloatVector& operator*=(unsigned int s) { return *this *= (float)s; }
    MFloatVector& operator*=(unsigned short s) { return *this *= (float)s; }
    MFloatVector& operator*=(double s) { return *this *= (float)s; }
    MFloatVector& operator*=(float s) { x *= s; y *= s; z *= s; return *this; }
    MFloatVector& operator*=(const MFloatMatrix& m) { *this = *this * m; return *this; }
    MFloatVector& operator/=(float s) { x /= s; y /= s; z /= s; return *this; }
    bool operator==(const MFloatVector& o) const { return x == o.x && y == o.y && z == o.z; }
    bool operator!=(const MFloatVector& o) const { return !(*this == o); }
    MStatus get(float out[3]) const { out[0] = x; out[1] = y; out[2] = z; return MS::kSuccess; }
    float length() const;
    MFloatVector normal() const;
    MStatus normalize();
    bool isEquivalent(const MFloatVector& o, float tol = 1e-5f) const;
    float angle(const MFloatVector& other) const;
    bool isParallel(const MFloatVector& other, float tolerance = 1e-5f) const;
    MFloatVector transformAsNormal(const MFloatMatrix& matrix) const;
    float x, y, z;
};
MFloatVector operator*(int s, const MFloatVector& v);
MFloatVector operator*(short s, const MFloatVector& v);
MFloatVector operator*(unsigned int s, const MFloatVector& v);
MFloatVector operator*(unsigned short s, const MFloatVector& v);
MFloatVector operator*(float s, const MFloatVector& v);
MFloatVector operator*(double s, const MFloatVector& v);
std::ostream& operator<<(std::ostream& os, const MFloatVector& v);

class MPoint {
public:
    MPoint() : x(0), y(0), z(0), w(1) {}
    MPoint(double xx, double yy, double zz = 0.0, double ww = 1.0) : x(xx), y(yy), z(zz), w(ww) {}
    MPoint(const double d[4]) : x(d[0]), y(d[1]), z(d[2]), w(d[3]) {}
    MPoint(const float d[4]) : x(d[0]), y(d[1]), z(d[2]), w(d[3]) {}
    MPoint(const MVector& v) : x(v.x), y(v.y), z(v.z), w(1) {}
    MPoint(const MFloatPoint& p);
    MPoint(const MFloatVector& v) : x(v.x), y(v.y), z(v.z), w(1) {}
    double operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    double& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    MVector operator-(const MPoint& o) const { return MVector(x - o.x, y - o.y, z - o.z); }
    MPoint operator+(const MVector& v) const { return MPoint(x + v.x, y + v.y, z + v.z, w); }
    MPoint operator-(const MVector& v) const { return MPoint(x - v.x, y - v.y, z - v.z, w); }
    MPoint operator+(const MPoint& o) const { return MPoint(x + o.x, y + o.y, z + o.z, w); }
    MPoint operator*(double s) const { return MPoint(x * s, y * s, z * s, w); }
    MPoint operator/(double s) const { return MPoint(x / s, y / s, z / s, w); }
    MPoint operator*(const MMatrix& m) const;
    MPoint& operator*=(const MMatrix& m);
    MPoint& operator+=(const MVector& v) { x += v.x; y += v.y; z += v.z; return *this; }
    MPoint& operator-=(const MVector& v) { x -= v.x; y -= v.y; z -= v.z; return *this; }
    MPoint& operator*=(double s) { x *= s; y *= s; z *= s; return *this; }
    bool operator==(const MPoint& o) const { return x == o.x && y == o.y && z == o.z && w == o.w; }
    bool operator!=(const MPoint& o) const { return !(*this == o); }
    MStatus get(double out[4]) const { out[0] = x; out[1] = y; out[2] = z; out[3] = w; return MS::kSuccess; }
    MStatus get(float out[4]) const;
    MPoint& cartesianize();
    MPoint& rationalize();
    MPoint& homogenize();
    double distanceTo(const MPoint& o) const;
    bool isEquivalent(const MPoint& o, double tol = 1e-10) const;
    double x, y, z, w;
    static const MPoint origin;
};
MPoint operator*(const MMatrix& m, const MPoint& p);
std::ostream& operator<<(std::ostream& os, const MPoint& p);

class MFloatPoint {
public:
    MFloatPoint() : x(0), y(0), z(0), w(1) {}
    MFloatPoint(const MFloatPoint&) = default;
    MFloatPoint(const MPoint& p) : x((float)p.x), y((float)p.y), z((float)p.z), w((float)p.w) {}
    MFloatPoint(const MFloatVector& v) : x(v.x), y(v.y), z(v.z), w(1) {}
    MFloatPoint(const MVector& v) : x((float)v.x), y((float)v.y), z((float)v.z), w(1) {}
    MFloatPoint(float xx, float yy, float zz = 0.0f, float ww = 1.0f) : x(xx), y(yy), z(zz), w(ww) {}
    MFloatPoint(const float f[4]) : x(f[0]), y(f[1]), z(f[2]), w(f[3]) {}
    MFloatPoint(const double d[4]) : x((float)d[0]), y((float)d[1]), z((float)d[2]), w((float)d[3]) {}
    ~MFloatPoint() {}
    MStatus get(double dest[4]) const;
    MStatus get(float dest[4]) const;
    MStatus setCast(const MPoint& p) { *this = MFloatPoint(p); return MS::kSuccess; }
    MStatus setCast(const MVector& v) { x = (float)v.x; y = (float)v.y; z = (float)v.z; w = 1.0f; return MS::kSuccess; }
    MStatus setCast(const double d[4]) { x = (float)d[0]; y = (float)d[1]; z = (float)d[2]; w = (float)d[3]; return MS::kSuccess; }
    MFloatPoint& operator=(const MFloatPoint&) = default;
    float operator()(unsigned int i) const { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    float& operator()(unsigned int i) { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    float operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    float& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    MFloatVector operator-(const MFloatPoint& o) const { return MFloatVector(x - o.x, y - o.y, z - o.z); }
    MFloatPoint operator+(const MFloatVector& v) const { return MFloatPoint(x + v.x, y + v.y, z + v.z, w); }
    MFloatPoint operator-(const MFloatVector& v) const { return MFloatPoint(x - v.x, y - v.y, z - v.z, w); }
    MFloatPoint& operator+=(const MFloatVector& v) { x += v.x; y += v.y; z += v.z; return *this; }
    MFloatPoint& operator-=(const MFloatVector& v) { x -= v.x; y -= v.y; z -= v.z; return *this; }
    MFloatPoint operator*(int s) const { return scaled((float)s); }
    MFloatPoint operator*(short s) const { return scaled((float)s); }
    MFloatPoint operator*(unsigned int s) const { return scaled((float)s); }
    MFloatPoint operator*(unsigned short s) const { return scaled((float)s); }
    MFloatPoint operator*(float s) const { return scaled(s); }
    MFloatPoint operator*(double s) const { return scaled((float)s); }
    MFloatPoint operator/(float s) const { return scaled(1.0f / s); }
    MFloatPoint operator*(const MFloatMatrix& m) const;
    MFloatPoint& operator*=(const MFloatMatrix& m) { return *this = *this * m; }
    MFloatPoint& operator*=(int s) { return *this = *this * s; }
    MFloatPoint& operator*=(short s) { return *this = *this * s; }
    MFloatPoint& operator*=(unsigned int s) { return *this = *this * s; }
    MFloatPoint& operator*=(unsigned short s) { return *this = *this * s; }
    MFloatPoint& operator*=(float s) { return *this = *this * s; }
    MFloatPoint& operator*=(double s) { return *this = *this * s; }
    bool operator==(const MFloatPoint& o) const { return x == o.x && y == o.y && z == o.z && w == o.w; }
    bool operator!=(const MFloatPoint& o) const { return !(*this == o); }
    // The homogeneous forms, as MPoint keeps them.
    MFloatPoint& cartesianize();
    MFloatPoint& rationalize();
    MFloatPoint& homogenize();
    float distanceTo(const MFloatPoint& o) const;
    bool isEquivalent(const MFloatPoint& o, float tolerance = 1.0e-5f) const;
    static const char* className();
    float x, y, z, w;
    static const MFloatPoint origin;

private:
    MFloatPoint scaled(float s) const { return MFloatPoint(x * s, y * s, z * s, w); }
};
MFloatPoint operator*(int s, const MFloatPoint& p);
MFloatPoint operator*(short s, const MFloatPoint& p);
MFloatPoint operator*(unsigned int s, const MFloatPoint& p);
MFloatPoint operator*(unsigned short s, const MFloatPoint& p);
MFloatPoint operator*(float s, const MFloatPoint& p);
MFloatPoint operator*(double s, const MFloatPoint& p);
MFloatPoint operator*(const MFloatMatrix& m, const MFloatPoint& p);
std::ostream& operator<<(std::ostream& os, const MFloatPoint& p);

class MColor {
public:
    enum MColorType { kRGB, kHSV, kCMY, kCMYK };
    MColor() : r(0), g(0), b(0), a(1) {}
    MColor(float rr, float gg, float bb = 0.0f, float aa = 1.0f) : r(rr), g(gg), b(bb), a(aa) {}
    MColor(MColorType t, float c1, float c2, float c3, float alpha = 1.0f);
    MColor(const float d[3]) : r(d[0]), g(d[1]), b(d[2]), a(1) {}
    float operator[](unsigned int i) const { return i == 0 ? r : i == 1 ? g : i == 2 ? b : a; }
    float& operator[](unsigned int i) { return i == 0 ? r : i == 1 ? g : i == 2 ? b : a; }
    MColor operator+(const MColor& o) const { return MColor(r + o.r, g + o.g, b + o.b, a + o.a); }
    MColor operator-(const MColor& o) const { return MColor(r - o.r, g - o.g, b - o.b, a - o.a); }
    MColor operator*(const MColor& o) const { return MColor(r * o.r, g * o.g, b * o.b, a * o.a); }
    float operator()(unsigned int i) const { return (*this)[i]; }
    float& operator()(unsigned int i) { return (*this)[i]; }
    MColor& operator*=(float s) { r *= s; g *= s; b *= s; a *= s; return *this; }
    MColor& operator*=(const MColor& o) { r *= o.r; g *= o.g; b *= o.b; a *= o.a; return *this; }
    MColor& operator/=(float s) { r /= s; g /= s; b /= s; a /= s; return *this; }
    MColor& operator+=(const MColor& o) { r += o.r; g += o.g; b += o.b; a += o.a; return *this; }
    MColor operator*(float s) const { return MColor(r * s, g * s, b * s, a * s); }
    MColor operator/(float s) const { return MColor(r / s, g / s, b / s, a / s); }
    bool operator==(const MColor& o) const { return r == o.r && g == o.g && b == o.b && a == o.a; }
    bool operator!=(const MColor& o) const { return !(*this == o); }
    bool get(MColorType t, float& c1, float& c2, float& c3) const;
    float r, g, b, a;
};
std::ostream& operator<<(std::ostream& os, const MColor& c);

class MMatrix {
public:
    MMatrix();
    MMatrix(const double m[4][4]);
    MMatrix(const float m[4][4]);
    MMatrix(const MFloatMatrix& m);
    double operator()(unsigned int r, unsigned int c) const { return matrix[r][c]; }
    double& operator()(unsigned int r, unsigned int c) { return matrix[r][c]; }
    double* operator[](unsigned int r) { return matrix[r]; }
    const double* operator[](unsigned int r) const { return matrix[r]; }
    MStatus get(double out[4][4]) const;
    MStatus get(float out[4][4]) const;
    MMatrix transpose() const;
    MMatrix& setToIdentity();
    MMatrix& setToProduct(const MMatrix& a, const MMatrix& b);
    MMatrix inverse() const;
    MMatrix adjoint() const;
    MMatrix homogenize() const;
    double det4x4() const;
    double det3x3() const;
    bool isEquivalent(const MMatrix& o, double tol = 1e-10) const;
    bool isSingular() const;
    MMatrix operator*(const MMatrix& o) const;
    MMatrix& operator*=(const MMatrix& o);
    MMatrix operator*(double s) const;
    MMatrix operator+(const MMatrix& o) const;
    MMatrix& operator+=(const MMatrix& o);
    MMatrix operator-(const MMatrix& o) const;
    MMatrix& operator-=(const MMatrix& o);
    bool operator==(const MMatrix& o) const;
    bool operator!=(const MMatrix& o) const;
    double matrix[4][4];
    static const MMatrix identity;
};
// The scale on the left, as the reference's no-script overload allows.
MMatrix operator*(double s, const MMatrix& m);
std::ostream& operator<<(std::ostream& os, const MMatrix& m);

class MFloatMatrix {
public:
    MFloatMatrix();
    MFloatMatrix(const float m[4][4]);
    MFloatMatrix(const double m[4][4]);
    MFloatMatrix(const MMatrix& m);
    MFloatMatrix(const MFloatMatrix& other) {
        for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) matrix[r][c] = other.matrix[r][c];
    }
    MFloatMatrix& operator=(const MFloatMatrix& other) {
        if (this != &other)
            for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) matrix[r][c] = other.matrix[r][c];
        return *this;
    }
    ~MFloatMatrix() {}
    float operator()(unsigned int r, unsigned int c) const { return matrix[r][c]; }
    float& operator()(unsigned int r, unsigned int c) { return matrix[r][c]; }
    float* operator[](unsigned int r) { return matrix[r]; }
    const float* operator[](unsigned int r) const { return matrix[r]; }
    MStatus get(float out[4][4]) const;
    MStatus get(double out[4][4]) const;
    MFloatMatrix transpose() const;
    MFloatMatrix& setToIdentity();
    MFloatMatrix& setToProduct(const MFloatMatrix& left, const MFloatMatrix& right);
    MFloatMatrix& operator+=(const MFloatMatrix& right);
    MFloatMatrix operator+(const MFloatMatrix& right) const;
    MFloatMatrix& operator-=(const MFloatMatrix& right);
    MFloatMatrix operator-(const MFloatMatrix& right) const;
    MFloatMatrix& operator*=(const MFloatMatrix& right);
    MFloatMatrix operator*(const MFloatMatrix& o) const;
    MFloatMatrix& operator*=(float s);
    MFloatMatrix operator*(float s) const;
    bool operator==(const MFloatMatrix& o) const;
    bool operator!=(const MFloatMatrix& o) const;
    MFloatMatrix inverse() const;
    MFloatMatrix adjoint() const;
    MFloatMatrix homogenize() const;
    float det4x4() const;
    float det3x3() const;
    bool isEquivalent(const MFloatMatrix& other, float tolerance = 1.0e-5f) const;
    static const char* className() { return "MFloatMatrix"; }
    float matrix[4][4];
};
MFloatMatrix operator*(float s, const MFloatMatrix& m);
std::ostream& operator<<(std::ostream& os, const MFloatMatrix& m);

class MEulerRotation {
public:
    enum RotationOrder { kXYZ, kYZX, kZXY, kXZY, kYXZ, kZYX };
    MEulerRotation() : x(0), y(0), z(0), order(kXYZ) {}
    MEulerRotation(double xx, double yy, double zz, RotationOrder o = kXYZ) : x(xx), y(yy), z(zz), order(o) {}
    MEulerRotation(const MVector& v, RotationOrder o = kXYZ) : x(v.x), y(v.y), z(v.z), order(o) {}
    MEulerRotation& operator=(const MQuaternion& q);
    MEulerRotation& operator=(const MMatrix& m);
    MEulerRotation& operator=(const MVector& v);
    double operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : z; }
    double& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : z; }
    MEulerRotation operator+(const MEulerRotation& o) const { return MEulerRotation(x + o.x, y + o.y, z + o.z, order); }
    MEulerRotation operator-(const MEulerRotation& o) const { return MEulerRotation(x - o.x, y - o.y, z - o.z, order); }
    MEulerRotation operator-() const { return MEulerRotation(-x, -y, -z, order); }
    MEulerRotation operator*(double s) const { return MEulerRotation(x * s, y * s, z * s, order); }
    MEulerRotation operator*(const MEulerRotation& o) const;
    MEulerRotation operator*(const MQuaternion& o) const;
    MEulerRotation& operator*=(double s) { x *= s; y *= s; z *= s; return *this; }
    MEulerRotation& operator*=(const MEulerRotation& o);
    MEulerRotation& operator*=(const MQuaternion& o);
    MEulerRotation& operator+=(const MEulerRotation& o) { x += o.x; y += o.y; z += o.z; return *this; }
    MEulerRotation& operator-=(const MEulerRotation& o) { x -= o.x; y -= o.y; z -= o.z; return *this; }
    bool operator==(const MEulerRotation& o) const { return x == o.x && y == o.y && z == o.z && order == o.order; }
    bool operator!=(const MEulerRotation& o) const { return !(*this == o); }
    MEulerRotation& setValue(double xx, double yy, double zz, RotationOrder o = kXYZ) { x = xx; y = yy; z = zz; order = o; return *this; }
    MEulerRotation& setValue(const MVector& v, RotationOrder o = kXYZ) { return setValue(v.x, v.y, v.z, o); }
    MMatrix asMatrix() const;
    MQuaternion asQuaternion() const;
    MVector asVector() const { return MVector(x, y, z); }
    MEulerRotation reorder(RotationOrder o) const;
    MEulerRotation& reorderIt(RotationOrder o);
    MEulerRotation bound() const;
    MEulerRotation& boundIt(const MEulerRotation& src);
    MEulerRotation& boundIt();
    MEulerRotation inverse() const;
    MEulerRotation& invertIt();
    bool isZero(double tol = 1e-10) const;
    MEulerRotation alternateSolution() const;
    MEulerRotation& setToAlternateSolution(const MEulerRotation& src);
    MEulerRotation& setToAlternateSolution();
    MEulerRotation closestSolution(const MEulerRotation& target) const;
    MEulerRotation& setToClosestSolution(const MEulerRotation& src, const MEulerRotation& target);
    MEulerRotation& setToClosestSolution(const MEulerRotation& target);
    MEulerRotation closestCut(const MEulerRotation& target) const;
    MEulerRotation& setToClosestCut(const MEulerRotation& src, const MEulerRotation& target);
    MEulerRotation& setToClosestCut(const MEulerRotation& target);
    MEulerRotation& incrementalRotateBy(const MVector& axis, double angle);
    bool isEquivalent(const MEulerRotation& o, double tol = 1e-10) const;
    static MEulerRotation decompose(const MMatrix& m, RotationOrder o);
    static MEulerRotation bound(const MEulerRotation& src);
    static MEulerRotation alternateSolution(const MEulerRotation& src);
    static MEulerRotation closestSolution(const MEulerRotation& src, const MEulerRotation& target);
    static MEulerRotation closestCut(const MEulerRotation& src, const MEulerRotation& target);
    double x, y, z;
    RotationOrder order;
    static const MEulerRotation identity;
};
std::ostream& operator<<(std::ostream& os, const MEulerRotation& e);

class MQuaternion {
public:
    MQuaternion() : x(0), y(0), z(0), w(1) {}
    MQuaternion(double xx, double yy, double zz, double ww) : x(xx), y(yy), z(zz), w(ww) {}
    MQuaternion(const MVector& a, const MVector& b);
    MQuaternion(const MVector& a, const MVector& b, double factor);
    MQuaternion(double angle, const MVector& axis);
    double operator[](unsigned int i) const { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    double& operator[](unsigned int i) { return i == 0 ? x : i == 1 ? y : i == 2 ? z : w; }
    MQuaternion operator*(const MQuaternion& o) const;
    MQuaternion& operator*=(const MQuaternion& o);
    MQuaternion operator+(const MQuaternion& o) const { return MQuaternion(x + o.x, y + o.y, z + o.z, w + o.w); }
    MQuaternion operator-(const MQuaternion& o) const { return MQuaternion(x - o.x, y - o.y, z - o.z, w - o.w); }
    MQuaternion operator-() const { return MQuaternion(-x, -y, -z, -w); }
    bool operator==(const MQuaternion& o) const { return x == o.x && y == o.y && z == o.z && w == o.w; }
    bool operator!=(const MQuaternion& o) const { return !(*this == o); }
    MMatrix asMatrix() const;
    MEulerRotation asEulerRotation() const;
    MQuaternion& setAxisAngle(const MVector& axis, double angle);
    bool getAxisAngle(MVector& axis, double& angle) const;
    MQuaternion normal() const;
    MQuaternion& normalizeIt();
    MQuaternion conjugate() const;
    MQuaternion& conjugateIt();
    MQuaternion inverse() const;
    MQuaternion& invertIt();
    MQuaternion log() const;
    MQuaternion exp() const;
    MQuaternion& setToXAxis(double a);
    MQuaternion& setToYAxis(double a);
    MQuaternion& setToZAxis(double a);
    bool isEquivalent(const MQuaternion& o, double tol = 1e-10) const;
    MStatus get(double dest[4]) const;
    MQuaternion& negateIt();
    MQuaternion& scaleIt(double scale);
    operator MMatrix() const;
    MQuaternion& operator=(const MMatrix& m);
    MQuaternion& operator=(const MEulerRotation& e);
    double x, y, z, w;
    static const MQuaternion identity;
};
MQuaternion slerp(const MQuaternion& a, const MQuaternion& b, double t, short spin = 0);
std::ostream& operator<<(std::ostream& os, const MQuaternion& q);

class MTransformationMatrix {
public:
    enum RotationOrder { kInvalid, kXYZ, kYZX, kZXY, kXZY, kYXZ, kZYX, kLast };
    MTransformationMatrix();
    MTransformationMatrix(const MMatrix& m);
    MTransformationMatrix& operator=(const MTransformationMatrix& o);
    MTransformationMatrix& operator=(const MMatrix& m);
    MMatrix asMatrix() const;
    MMatrix asMatrix(double percent) const;
    MMatrix asMatrixInverse() const;
    MMatrix asScaleMatrix() const;
    MMatrix asRotateMatrix() const;
    MVector getTranslation(MSpace::Space space, MStatus* status = 0) const;
    MVector translation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setTranslation(const MVector& v, MSpace::Space space);
    MStatus addTranslation(const MVector& v, MSpace::Space space);
    MStatus getScale(double out[3], MSpace::Space space) const;
    MStatus setScale(const double s[3], MSpace::Space space);
    MStatus addScale(const double s[3], MSpace::Space space);
    MStatus getShear(double out[3], MSpace::Space space) const;
    MStatus setShear(const double s[3], MSpace::Space space);
    MStatus addShear(const double s[3], MSpace::Space space);
    MQuaternion rotation() const;
    MStatus getRotation(double out[3], RotationOrder& order) const;
    MStatus setRotation(const double r[3], RotationOrder order);
    MStatus setRotationQuaternion(double x, double y, double z, double w, MSpace::Space space = MSpace::kTransform);
    MStatus addRotationQuaternion(double x, double y, double z, double w, MSpace::Space space);
    MStatus getRotationQuaternion(double& x, double& y, double& z, double& w, MSpace::Space space = MSpace::kTransform) const;
    MStatus addRotation(const double rotation[3], RotationOrder order, MSpace::Space space);
    MStatus setToRotationAxis(const MVector& axis, double rotation);
    MTransformationMatrix& rotateTo(const MQuaternion& q);
    MTransformationMatrix& rotateTo(const MEulerRotation& e);
    MTransformationMatrix& rotateBy(const MQuaternion& q, MSpace::Space space, MStatus* status = 0);
    MTransformationMatrix& rotateBy(const MEulerRotation& e, MSpace::Space space, MStatus* status = 0);
    MEulerRotation eulerRotation() const;
    MQuaternion rotationOrientation() const;
    MStatus setRotationOrientation(const MQuaternion& q);
    RotationOrder rotationOrder(MStatus* status = 0) const;
    MStatus reorderRotation(RotationOrder order);
    MPoint scalePivot(MSpace::Space space, MStatus* status = 0) const;
    MStatus setScalePivot(const MPoint& p, MSpace::Space space, bool balance);
    MVector scalePivotTranslation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setScalePivotTranslation(const MVector& v, MSpace::Space space);
    MPoint rotatePivot(MSpace::Space space, MStatus* status = 0) const;
    MStatus setRotatePivot(const MPoint& p, MSpace::Space space, bool balance);
    MVector rotatePivotTranslation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setRotatePivotTranslation(const MVector& v, MSpace::Space space);
    bool isEquivalent(const MTransformationMatrix& o, double tol = 1e-10) const;
    bool operator==(const MTransformationMatrix& o) const;
    bool operator!=(const MTransformationMatrix& o) const;
    static const char* className() { return "MTransformationMatrix"; }
    static const MTransformationMatrix identity;

private:
    MVector t_;
    double s_[3];
    double sh_[3];
    MEulerRotation r_;
    MQuaternion ro_;
    MPoint rp_, sp_;
    MVector rpt_, spt_;
};

class MBoundingBox {
public:
    MBoundingBox();
    MBoundingBox(const MBoundingBox& other);
    MBoundingBox(const MPoint& a, const MPoint& b);
    ~MBoundingBox();
    MBoundingBox& operator=(const MBoundingBox& other);
    void clear();
    void transformUsing(const MMatrix& m);
    void expand(const MPoint& p);
    void expand(const MBoundingBox& b);
    bool contains(const MPoint& p) const;
    bool intersects(const MBoundingBox& b, double tol = 0.0) const;
    double width() const;
    double height() const;
    double depth() const;
    MPoint center() const;
    MPoint min() const;
    MPoint max() const;

private:
    MPoint lo_, hi_;
    bool empty_;
};

class MPointArray : public az::ArrayOf<MPoint> {
public:
    typedef MPoint Elem;
    typedef az::ArrayOf<MPoint>::iterator Iterator;
    typedef az::ArrayOf<MPoint>::const_iterator ConstIterator;
    MPointArray() {}
    MPointArray(const MPointArray& other) : az::ArrayOf<MPoint>(other) {}
    MPointArray(const MPoint points[], unsigned int count) : az::ArrayOf<MPoint>(points, count) {}
    MPointArray(const double points[][4], unsigned int count) {
        for (unsigned int i = 0; i < count; ++i) v_.push_back(MPoint(points[i][0], points[i][1], points[i][2], points[i][3]));
    }
    MPointArray(const float points[][4], unsigned int count) {
        for (unsigned int i = 0; i < count; ++i) v_.push_back(MPoint(points[i][0], points[i][1], points[i][2], points[i][3]));
    }
    MPointArray(unsigned int initialSize, const MPoint& initialValue = MPoint::origin)
        : az::ArrayOf<MPoint>(initialSize, initialValue) {}
    ~MPointArray() {}
    MPointArray& operator=(const MPointArray& other) { v_ = other.v_; return *this; }
    const MPoint& operator[](unsigned int index) const { return v_[index]; }
    MPoint& operator[](unsigned int index) { return v_[index]; }
    MStatus set(const MPoint& element, unsigned int index) { return az::ArrayOf<MPoint>::set(element, index); }
    MStatus set(unsigned int index, double x, double y, double z = 0, double w = 1) {
        return set(MPoint(x, y, z, w), index);
    }
    MStatus set(double element[4], unsigned int index) { return set(MPoint(element), index); }
    MStatus set(float element[4], unsigned int index) { return set(MPoint(element), index); }
    MStatus setLength(unsigned int n) { return az::ArrayOf<MPoint>::setLength(n); }
    unsigned int length() const { return az::ArrayOf<MPoint>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<MPoint>::remove(index); }
    MStatus insert(const MPoint& element, unsigned int index) { return az::ArrayOf<MPoint>::insert(element, index); }
    MStatus append(const MPoint& element) { return az::ArrayOf<MPoint>::append(element); }
    MStatus append(double x, double y, double z = 0, double w = 1) { return append(MPoint(x, y, z, w)); }
    MStatus copy(const MPointArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<MPoint>::clear(); }
    MStatus get(double out[][4]) const {
        for (size_t i = 0; i < v_.size(); ++i) { out[i][0] = v_[i].x; out[i][1] = v_[i].y; out[i][2] = v_[i].z; out[i][3] = v_[i].w; }
        return MS::kSuccess;
    }
    MStatus get(float out[][4]) const {
        for (size_t i = 0; i < v_.size(); ++i) {
            out[i][0] = (float)v_[i].x; out[i][1] = (float)v_[i].y;
            out[i][2] = (float)v_[i].z; out[i][3] = (float)v_[i].w;
        }
        return MS::kSuccess;
    }
    void setSizeIncrement(unsigned int n) { az::ArrayOf<MPoint>::setSizeIncrement(n); }
    unsigned int sizeIncrement() const { return az::ArrayOf<MPoint>::sizeIncrement(); }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MPointArray"; }
};
std::ostream& operator<<(std::ostream& os, const MPointArray& array);
AZ_ARRAY(MFloatPointArray, MFloatPoint)
class MVectorArray : public az::ArrayOf<MVector> {
public:
    typedef MVector Elem;
    typedef az::ArrayOf<MVector>::iterator Iterator;
    typedef az::ArrayOf<MVector>::const_iterator ConstIterator;
    MVectorArray() {}
    MVectorArray(const MVectorArray& other) : az::ArrayOf<MVector>(other) {}
    MVectorArray(const MVector vectors[], unsigned int count) : az::ArrayOf<MVector>(vectors, count) {}
    MVectorArray(const double vectors[][3], unsigned int count) {
        for (unsigned int i = 0; i < count; ++i) v_.push_back(MVector(vectors[i][0], vectors[i][1], vectors[i][2]));
    }
    MVectorArray(const float vectors[][3], unsigned int count) {
        for (unsigned int i = 0; i < count; ++i) v_.push_back(MVector(vectors[i][0], vectors[i][1], vectors[i][2]));
    }
    MVectorArray(unsigned int initialSize, const MVector& initialValue = MVector::zero)
        : az::ArrayOf<MVector>(initialSize, initialValue) {}
    ~MVectorArray() {}
    MVectorArray& operator=(const MVectorArray& other) { v_ = other.v_; return *this; }
    const MVector& operator[](unsigned int index) const { return v_[index]; }
    MVector& operator[](unsigned int index) { return v_[index]; }
    MStatus set(const MVector& element, unsigned int index) { return az::ArrayOf<MVector>::set(element, index); }
    MStatus set(double element[3], unsigned int index) { return set(MVector(element), index); }
    MStatus set(float element[3], unsigned int index) { return set(MVector(element), index); }
    MStatus setLength(unsigned int n) { return az::ArrayOf<MVector>::setLength(n); }
    unsigned int length() const { return az::ArrayOf<MVector>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<MVector>::remove(index); }
    MStatus insert(const MVector& element, unsigned int index) { return az::ArrayOf<MVector>::insert(element, index); }
    MStatus append(const MVector& element) { return az::ArrayOf<MVector>::append(element); }
    MStatus copy(const MVectorArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<MVector>::clear(); }
    MStatus get(double out[][3]) const {
        for (size_t i = 0; i < v_.size(); ++i) { out[i][0] = v_[i].x; out[i][1] = v_[i].y; out[i][2] = v_[i].z; }
        return MS::kSuccess;
    }
    MStatus get(float out[][3]) const {
        for (size_t i = 0; i < v_.size(); ++i) {
            out[i][0] = (float)v_[i].x; out[i][1] = (float)v_[i].y; out[i][2] = (float)v_[i].z;
        }
        return MS::kSuccess;
    }
    void setSizeIncrement(unsigned int n) { az::ArrayOf<MVector>::setSizeIncrement(n); }
    unsigned int sizeIncrement() const { return az::ArrayOf<MVector>::sizeIncrement(); }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MVectorArray"; }
};
std::ostream& operator<<(std::ostream& os, const MVectorArray& array);
class MFloatVectorArray : public az::ArrayOf<MFloatVector> {
public:
    typedef az::ArrayOf<MFloatVector>::iterator Iterator;
    typedef az::ArrayOf<MFloatVector>::const_iterator ConstIterator;
    MFloatVectorArray() {}
    MFloatVectorArray(const MFloatVectorArray& other) : az::ArrayOf<MFloatVector>(other) {}
    MFloatVectorArray(const MFloatVector vectors[], unsigned int count) : az::ArrayOf<MFloatVector>(vectors, count) {}
    MFloatVectorArray(const double vectors[][3], unsigned int count) { for (unsigned int i = 0; i < count; ++i) append(MFloatVector((float)vectors[i][0], (float)vectors[i][1], (float)vectors[i][2])); }
    MFloatVectorArray(const float vectors[][3], unsigned int count) { for (unsigned int i = 0; i < count; ++i) append(MFloatVector(vectors[i])); }
    MFloatVectorArray(unsigned int initialSize, const MFloatVector& initialValue = MFloatVector())
        : az::ArrayOf<MFloatVector>(initialSize, initialValue) {}
    const MFloatVector& operator[](unsigned int index) const { return v_[index]; }
    MFloatVector& operator[](unsigned int index) { return v_[index]; }
    MFloatVectorArray& operator=(const MFloatVectorArray& other) { v_ = other.v_; return *this; }
    MStatus set(const MFloatVector& element, unsigned int index) { return az::ArrayOf<MFloatVector>::set(element, index); }
    MStatus set(double element[3], unsigned int index) { return set(MFloatVector((float)element[0], (float)element[1], (float)element[2]), index); }
    MStatus set(float element[3], unsigned int index) { return set(MFloatVector(element), index); }
    MStatus setLength(unsigned int n) { return az::ArrayOf<MFloatVector>::setLength(n); }
    unsigned int length() const { return az::ArrayOf<MFloatVector>::length(); }
    MStatus remove(unsigned int index) { return az::ArrayOf<MFloatVector>::remove(index); }
    MStatus insert(const MFloatVector& element, unsigned int index) { return az::ArrayOf<MFloatVector>::insert(element, index); }
    MStatus append(const MFloatVector& element) { return az::ArrayOf<MFloatVector>::append(element); }
    MStatus copy(const MFloatVectorArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { return az::ArrayOf<MFloatVector>::clear(); }
    MStatus get(double out[][3]) const { for (unsigned int i = 0; i < length(); ++i) { out[i][0] = v_[i].x; out[i][1] = v_[i].y; out[i][2] = v_[i].z; } return MS::kSuccess; }
    MStatus get(float out[][3]) const { for (unsigned int i = 0; i < length(); ++i) { out[i][0] = v_[i].x; out[i][1] = v_[i].y; out[i][2] = v_[i].z; } return MS::kSuccess; }
    void setSizeIncrement(unsigned int n) { az::ArrayOf<MFloatVector>::setSizeIncrement(n); }
    unsigned int sizeIncrement() const { return az::ArrayOf<MFloatVector>::sizeIncrement(); }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MFloatVectorArray"; }
};

class MColorArray : public az::ArrayOf<MColor> {
public:
    typedef MColor Elem;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;
    MColorArray() {}
    MColorArray(const MColorArray& other) : az::ArrayOf<MColor>(other) {}
    MColorArray(const MColor src[], unsigned int count) : az::ArrayOf<MColor>(src, count) {}
    MColorArray(const float src[][4], unsigned int count);
    MColorArray(const double src[][4], unsigned int count);
    MColorArray(unsigned int initialSize, const MColor& initialValue = MColor()) : az::ArrayOf<MColor>(initialSize, initialValue) {}
    ~MColorArray() {}
    MColorArray& operator=(const MColorArray& other) { v_ = other.v_; return *this; }
    const MColor& operator[](unsigned int index) const { return v_[index]; }
    MColor& operator[](unsigned int index) { return v_[index]; }
    MStatus set(const MColor& element, unsigned int index);
    MStatus set(unsigned int index, float r, float g, float b, float a = 1);
    MStatus set(float val[4], unsigned int index);
    MStatus set(float elements[][4], unsigned int size);
    MStatus set(double elements[][4], unsigned int size);
    MStatus setLength(unsigned int length) { v_.resize(length); return MS::kSuccess; }
    unsigned int length() const { return (unsigned int)v_.size(); }
    MStatus remove(unsigned int index);
    MStatus insert(const MColor& element, unsigned int index);
    MStatus append(const MColor& element) { v_.push_back(element); return MS::kSuccess; }
    MStatus append(float r, float g, float b, float a = 1) { return append(MColor(r, g, b, a)); }
    MStatus copy(const MColorArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { v_.clear(); return MS::kSuccess; }
    MStatus get(float dest[][4]) const;
    void setSizeIncrement(unsigned int increment) { increment_ = increment; }
    unsigned int sizeIncrement() const { return increment_; }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MColorArray"; }

private:
    unsigned int increment_ = 8;
};
class MMatrixArray : public az::ArrayOf<MMatrix> {
public:
    typedef MMatrix Elem;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;
    MMatrixArray() {}
    MMatrixArray(const MMatrixArray& other) : az::ArrayOf<MMatrix>(other) {}
    MMatrixArray(unsigned int initialSize) : az::ArrayOf<MMatrix>(initialSize, MMatrix()) {}
    ~MMatrixArray() {}
    MMatrixArray& operator=(const MMatrixArray& other) { v_ = other.v_; return *this; }
    const MMatrix& operator[](unsigned int index) const { return v_[index]; }
    MMatrix& operator[](unsigned int index) { return v_[index]; }
    MStatus set(const MMatrix& element, unsigned int index) { if (index >= v_.size()) return MS::kFailure; v_[index] = element; return MS::kSuccess; }
    MStatus setLength(unsigned int length) { v_.resize(length); return MS::kSuccess; }
    unsigned int length() const { return (unsigned int)v_.size(); }
    MStatus remove(unsigned int index) { if (index >= v_.size()) return MS::kFailure; v_.erase(v_.begin() + index); return MS::kSuccess; }
    MStatus insert(const MMatrix& element, unsigned int index) { if (index > v_.size()) return MS::kFailure; v_.insert(v_.begin() + index, element); return MS::kSuccess; }
    MStatus append(const MMatrix& element) { v_.push_back(element); return MS::kSuccess; }
    MStatus copy(const MMatrixArray& source) { v_ = source.v_; return MS::kSuccess; }
    MStatus clear() { v_.clear(); return MS::kSuccess; }
    void setSizeIncrement(unsigned int increment) { increment_ = increment; }
    unsigned int sizeIncrement() const { return increment_; }
    Iterator begin() { return v_.begin(); }
    Iterator end() { return v_.end(); }
    ConstIterator begin() const { return v_.begin(); }
    ConstIterator end() const { return v_.end(); }
    ConstIterator cbegin() const { return v_.cbegin(); }
    ConstIterator cend() const { return v_.cend(); }
    static const char* className() { return "MMatrixArray"; }

private:
    unsigned int increment_ = 8;
};

#endif
