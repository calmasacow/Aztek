// MThreadAsync: asynchronous thread tasks for plug-ins.

#include "internal.h"

MThreadAsync::MThreadAsync() {}
MThreadAsync::MThreadAsync(const MThreadAsync&) {}
MThreadAsync::~MThreadAsync() {}

MStatus MThreadAsync::init() { return MS::kSuccess; }

MStatus MThreadAsync::createTask(MThreadFunc func, void* data, MThreadAsyncCallbackFunc afunc,
                                 MThreadRootTask* root) {
    if (!func) return MS::kInvalidParameter;
    if (root) {
        root->azTasks.push_back(std::make_pair(func, data));
    } else {
        func(data);
        if (afunc) afunc(data);
    }
    return MS::kSuccess;
}

void MThreadAsync::release() {}

const char* MThreadAsync::className() { return "MThreadAsync"; }
