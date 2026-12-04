#include <maya/MOpenCLBuffer.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MOpenCLBuffer empty;
    CHECK(empty.bufferSize() == 0);
    CHECK(empty.buffer().isNull());
    CHECK(empty.bufferReadyEvent().isNull());
    CHECK(empty.ensureBufferSize(64) == CL_INVALID_VALUE);
    CHECK(empty.bufferSize() == 0);
    CHECK(empty.uploadDataToGPU(0, CL_TRUE, 0, 16, 0, 0, 0) == CL_INVALID_VALUE);
    empty.reset();

    cl_int error = CL_SUCCESS;
    MOpenCLBuffer sized((cl_context)1, CL_MEM_READ_WRITE, 128, 0, &error);
    CHECK(error == CL_INVALID_VALUE);
    CHECK(sized.bufferSize() == 0);
    CHECK(sized.buffer().isNull());
    sized.reset();
    CHECK(sized.bufferSize() == 0);

    MOpenCLBuffer contextOnly((cl_context)1, CL_MEM_WRITE_ONLY);
    CHECK(contextOnly.bufferSize() == 0);
    CHECK(contextOnly.ensureBufferSize(0) == CL_SUCCESS);
    CHECK(contextOnly.ensureBufferSize(32) == CL_INVALID_VALUE);

    MOpenCLBuffer moved(static_cast<MOpenCLBuffer&&>(contextOnly));
    CHECK(moved.bufferSize() == 0);
    CHECK(contextOnly.bufferSize() == 0);
    MOpenCLBuffer assigned;
    assigned = static_cast<MOpenCLBuffer&&>(moved);
    CHECK(assigned.bufferSize() == 0);
    CHECK(moved.bufferSize() == 0);
    return 0;
}
