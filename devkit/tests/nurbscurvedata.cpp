// MFnNurbsCurveData::create: the empty curve data object a curve attribute holds.
#include <maya/MFnNurbsCurve.h>
#include <maya/MFnNurbsCurveData.h>
#include <cstdio>

int main() {
    MFnNurbsCurveData dataFn;
    MStatus status = MS::kFailure;
    MObject data = dataFn.create(&status);
    if (status != MS::kSuccess || data.isNull()) {
        std::fprintf(stderr, "create did not return a data object\n");
        return 1;
    }
    if (data.apiType() != MFn::kNurbsCurveData) {
        std::fprintf(stderr, "create returned %s, not NURBS curve data\n", data.apiTypeStr());
        return 1;
    }

    MStatus dataStatus = MS::kFailure;
    MFnNurbsCurveData fromData(data, &dataStatus);
    if (dataStatus != MS::kSuccess) {
        std::fprintf(stderr, "the data object was not accepted by the data function set\n");
        return 1;
    }

    MStatus curveStatus = MS::kFailure;
    MFnNurbsCurve curveFn(data, &curveStatus);
    if (curveStatus != MS::kSuccess) {
        std::fprintf(stderr, "the data object was not accepted by the curve function set\n");
        return 1;
    }
    if (curveFn.type() != MFn::kNurbsCurve) {
        std::fprintf(stderr, "the curve function set has the wrong type\n");
        return 1;
    }
    return 0;
}
