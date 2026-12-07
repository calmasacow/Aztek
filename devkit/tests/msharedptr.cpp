// MSharedPtr: the shared pointer surface, ownership transfer and the cast helpers.

#include <maya/MSharedPtr.h>

#include <cstdio>
#include <cstdlib>
#include <memory>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

struct SharedBase {
    SharedBase() : value(1) {}
    virtual ~SharedBase() {}
    int value;
};

struct SharedDerived : SharedBase {
    SharedDerived() : extra(2) {}
    int extra;
};

int main() {
    MSharedPtr<SharedBase> empty;
    CHECK(!empty);
    CHECK(empty.get() == 0);
    MSharedPtr<SharedBase> fromNull(nullptr);
    CHECK(!fromNull);

    MSharedPtr<SharedBase> made = MSharedPtr<SharedBase>::make();
    CHECK(made);
    CHECK(made->value == 1);
    CHECK((*made).value == 1);

    MSharedPtr<SharedDerived> derived(new SharedDerived);
    CHECK(derived->extra == 2);
    MSharedPtr<SharedBase> base(derived);
    CHECK(base.get() == derived.get());
    CHECK(base == derived);
    CHECK(!(base != derived));

    MSharedPtr<SharedBase> copied(base);
    CHECK(copied == base);
    MSharedPtr<SharedBase> moved(std::move(copied));
    CHECK(moved == base);
    CHECK(!copied);

    MSharedPtr<SharedBase> assigned;
    assigned = moved;
    CHECK(assigned == moved);
    MSharedPtr<SharedBase> moveAssigned;
    moveAssigned = std::move(moved);
    CHECK(moveAssigned == assigned);
    CHECK(!moved);

    MSharedPtr<SharedDerived> down = MSharedPtr<SharedDerived>::dynamic_pointer_cast<SharedBase>(base);
    CHECK(down.get() == derived.get());
    MSharedPtr<SharedBase> up = MSharedPtr<SharedBase>::static_pointer_cast<SharedDerived>(down);
    CHECK(up.get() == derived.get());
    MSharedPtr<const SharedBase> constBase(base);
    MSharedPtr<SharedBase> constCast = MSharedPtr<SharedBase>::const_pointer_cast<const SharedBase>(constBase);
    CHECK(constCast.get() == base.get());
    MSharedPtr<SharedDerived> reinterpreted = MSharedPtr<SharedDerived>::reinterpret_pointer_cast<SharedBase>(base);
    CHECK(reinterpreted.get() == reinterpret_cast<SharedDerived*>(base.get()));

    std::shared_ptr<SharedBase> standard = base;
    CHECK(standard.get() == base.get());

    base.reset();
    CHECK(!base);
    CHECK(assigned);
    derived.reset(new SharedDerived);
    CHECK(derived->extra == 2);
    assigned.reset();
    CHECK(!assigned);
    return 0;
}
