// MAutoCLEvent: handle ownership, comparison, detachment and exchange.

#include <maya/MAutoCLEvent.h>
#include <cassert>
#include <cstdint>

static cl_event eventOf(std::uintptr_t value) { return reinterpret_cast<cl_event>(value); }

int main() {
    MAutoCLEvent empty;
    assert(empty.isNull());
    assert(!empty);
    assert(empty.get() == 0);

    MAutoCLEvent first(eventOf(0x11), MAutoCLEvent::NoRef());
    assert(!first.isNull() && first.get() == eventOf(0x11));

    MAutoCLEvent copy(first);
    assert(copy == first);
    assert(copy == eventOf(0x11));

    MAutoCLEvent moved(static_cast<MAutoCLEvent&&>(copy));
    assert(moved.get() == eventOf(0x11));
    assert(copy.isNull());

    MAutoCLEvent assigned;
    assigned = first;
    assert(assigned == first);

    MAutoCLEvent second(eventOf(0x22), MAutoCLEvent::NoRef());
    assert(first < second);
    assert(!(second < first));

    first.swap(second);
    assert(first.get() == eventOf(0x22));
    assert(second.get() == eventOf(0x11));

    cl_event raw = second.detach();
    assert(raw == eventOf(0x11));
    assert(second.isNull());

    second.attach(raw);
    assert(second == eventOf(0x11));
    second.reset();
    assert(second.isNull());
    return 0;
}
