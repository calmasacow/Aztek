// MArgList: typed get overloads.

#include <maya/MArgList.h>
#include <maya/MString.h>
#include <maya/MVector.h>
#include <maya/MPoint.h>
#include <maya/MMatrix.h>
#include <maya/MIntArray.h>

#include <cassert>

int main() {
    MArgList args;
    args.addArg(true);
    args.addArg(7);
    args.addArg(2.5);
    args.addArg(MString("text"));
    bool b = false; int i = 0; double d = 0; MString s;
    assert(args.get(0, b) == MS::kSuccess && b);
    assert(args.get(1, i) == MS::kSuccess && i == 7);
    assert(args.get(2, d) == MS::kSuccess && d == 2.5);
    assert(args.get(3, s) == MS::kSuccess && s == "text");
    unsigned int index = 1;
    MVector v;
    assert(args.get(index, v) == MS::kSuccess);
    return 0;
}
