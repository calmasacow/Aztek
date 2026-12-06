// MTimeArray: construction, element access, growth, copying and iteration.

#include <maya/MTime.h>
#include <maya/MTimeArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MTimeArray::className()) == "MTimeArray");
    MTimeArray empty;
    CHECK(empty.length() == 0);
    CHECK(empty.sizeIncrement() >= 1);
    empty.setSizeIncrement(4);
    CHECK(empty.sizeIncrement() == 4);

    MTime one(1.0, MTime::kSeconds);
    MTime two(2.0, MTime::kSeconds);
    CHECK(empty.append(one) == MS::kSuccess);
    CHECK(empty.append(two) == MS::kSuccess);
    CHECK(empty.length() == 2);
    CHECK(empty[0] == one && empty[1] == two);
    empty[0] = two;
    CHECK(empty[0] == two);
    CHECK(empty.set(one, 0) == MS::kSuccess);
    CHECK(empty[0] == one);

    MTime values[2] = {one, two};
    MTimeArray fromArray(values, 2);
    CHECK(fromArray.length() == 2 && fromArray[1] == two);

    MTimeArray sized(3, one);
    CHECK(sized.length() == 3 && sized[2] == one);
    CHECK(sized.setLength(5) == MS::kSuccess && sized.length() == 5);
    CHECK(sized.setLength(2) == MS::kSuccess && sized.length() == 2);
    CHECK(sized.insert(two, 1) == MS::kSuccess && sized[1] == two && sized.length() == 3);
    CHECK(sized.remove(1) == MS::kSuccess && sized.length() == 2 && sized[1] == one);

    MTime destination[3];
    CHECK(sized.get(destination) == MS::kSuccess && destination[0] == one);

    MTimeArray copied;
    CHECK(copied.copy(sized) == MS::kSuccess && copied.length() == sized.length());
    MTimeArray assigned;
    assigned = sized;
    CHECK(assigned.length() == sized.length() && assigned[0] == sized[0]);

    unsigned int seen = 0;
    for (MTimeArray::Iterator it = copied.begin(); it != copied.end(); ++it) {
        CHECK(it->unit() == MTime::kSeconds);
        ++seen;
    }
    CHECK(seen == copied.length());
    const MTimeArray& readOnly = copied;
    seen = 0;
    for (MTimeArray::ConstIterator it = readOnly.cbegin(); it != readOnly.cend(); ++it) ++seen;
    CHECK(seen == readOnly.length());
    seen = 0;
    for (MTimeArray::ConstIterator it = readOnly.begin(); it != readOnly.end(); ++it) ++seen;
    CHECK(seen == readOnly.length());

    CHECK(copied.clear() == MS::kSuccess && copied.length() == 0);
    return 0;
}
