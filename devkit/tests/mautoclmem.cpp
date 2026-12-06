// Tests MAutoCLMem's borrowed handle lifecycle through the public kit header.
#include <maya/MAutoCLMem.h>

#include <cstdint>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

int main() {
    cl_mem first = reinterpret_cast<cl_mem>(static_cast<uintptr_t>(0x10));
    cl_mem second = reinterpret_cast<cl_mem>(static_cast<uintptr_t>(0x20));

    MAutoCLMem empty;
    check(empty.isNull() && empty.get() == 0, "a new auto pointer holds no handle");
    check(!empty, "a new auto pointer is false");
    check(empty == MAutoCLMem(), "two empty auto pointers compare equal");

    empty.attach(first);
    check(!empty.isNull() && empty.get() == first, "attach borrows the handle");
    check(empty == first, "an auto pointer compares with its raw handle");
    check(!!empty, "a held handle makes the auto pointer true");
    check(*empty.getReadOnlyRef() == first, "the read-only reference names the handle");

    MAutoCLMem fromRaw(second, MAutoCLMem::NoRef());
    check(fromRaw.get() == second, "the no-reference constructor keeps the handle");

    MAutoCLMem copied(empty);
    check(copied == empty && copied.get() == first, "the copy holds the same handle");

    MAutoCLMem assigned;
    assigned = fromRaw;
    check(assigned.get() == second, "assignment takes the other handle");

    check(empty < fromRaw, "a lower handle orders first");
    check(!(fromRaw < empty), "the order is strict");

    copied.swap(assigned);
    check(copied.get() == second && assigned.get() == first, "swap exchanges the handles");

    cl_mem taken = assigned.detach();
    check(taken == first && assigned.isNull(), "detach returns the handle and empties the auto pointer");

    *assigned.getReferenceForAssignment() = taken;
    check(assigned.get() == first, "the assignment reference writes the handle");
    assigned.reset();
    check(assigned.isNull(), "reset drops the handle");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MAutoCLMem: all checks passed\n");
    return 0;
}
