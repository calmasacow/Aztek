// MAutoCLKernel: ownership transfer, comparison, ordering and the raw handle accessors.

#include <maya/MAutoCLKernel.h>

#include <cstdint>
#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MAutoCLKernel empty;
    CHECK(empty.isNull());
    CHECK(!empty);

    cl_kernel raw = reinterpret_cast<cl_kernel>(static_cast<intptr_t>(0x10));
    MAutoCLKernel one(raw, MAutoCLKernel::NoRef());
    CHECK(!one.isNull());
    CHECK(one.get() == raw);
    CHECK(one == raw);
    CHECK(one.getReadOnlyRef() == one.getReadOnlyRef());
    CHECK(*one.getReadOnlyRef() == raw);

    MAutoCLKernel copied(one);
    CHECK(copied == one);
    MAutoCLKernel moved(static_cast<MAutoCLKernel&&>(copied));
    CHECK(moved == one);
    CHECK(copied.isNull());

    MAutoCLKernel assigned;
    assigned = one;
    CHECK(assigned == one);
    assigned = static_cast<MAutoCLKernel&&>(moved);
    CHECK(assigned == one);
    CHECK(moved.isNull());

    cl_kernel otherRaw = reinterpret_cast<cl_kernel>(static_cast<intptr_t>(0x20));
    MAutoCLKernel other(otherRaw, MAutoCLKernel::NoRef());
    CHECK(one < other);
    CHECK(!(other < one));

    one.swap(other);
    CHECK(one.get() == otherRaw);
    CHECK(other.get() == raw);

    cl_kernel detached = one.detach();
    CHECK(detached == otherRaw);
    CHECK(one.isNull());

    cl_kernel* slot = other.getReferenceForAssignment();
    CHECK(slot != 0);
    CHECK(other.isNull());
    *slot = raw;
    CHECK(other.get() == raw);

    other.reset();
    CHECK(other.isNull());
    return 0;
}
