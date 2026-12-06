#include <maya/MString.h>
#include <maya/MStringArray.h>
#include <cstdio>
#include <cstdlib>
#include <type_traits>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MStringArray values;
    const MStringArray& view = values;
    static_assert(std::is_same<decltype(view[0]), MString>::value, "const access returns a value");
    CHECK(values.sizeIncrement() == 8);
    values.setSizeIncrement(2);
    CHECK(values.sizeIncrement() == 2);

    CHECK(values.append("b"));
    CHECK(values.insert("a", 0));
    CHECK(values.insert(values[0], values.length()));
    CHECK(values.indexOf("a") == 0);
    CHECK(values.indexOf("missing") == -1);
    CHECK(values.remove(0));
    CHECK(values.remove(values.length()) == MS::kInvalidParameter);
    CHECK(values.set(MString("missing"), values.length()) == MS::kInvalidParameter);

    char first[] = "first";
    CHECK(values.set(first, 0));
    MStringArray::Iterator item = values.begin();
    *item = "edited";
    MStringArray::ConstIterator constItem = view.cbegin();
    CHECK(*constItem == "edited");
    ++constItem;
    CHECK(constItem != view.cend());
    CHECK(*constItem == "a");
    ++constItem;
    CHECK(constItem == view.end());

    MString copied[2];
    char* borrowed[2];
    CHECK(view.get(copied) && copied[0] == "edited" && copied[1] == "a");
    CHECK(view.get(borrowed) && borrowed[0] == values[0].asChar());
    CHECK(view.get(static_cast<MString*>(nullptr)) == MS::kFailure);
    CHECK(view.get(static_cast<char**>(nullptr)) == MS::kFailure);
    CHECK(view[100].isEmpty() && values[100].isEmpty());

    CHECK(values.setLength(3));
    CHECK(values.length() == 3 && view[2].isEmpty());
    CHECK(values.setLength(1));
    CHECK(values.length() == 1 && view[0] == "edited");
    CHECK(values.insert("past end", 5));
    CHECK(values.length() == 2 && view[1].isEmpty());
    CHECK(values.clear() && values.begin() == values.end());
    CHECK(values.sizeIncrement() == 2);

    const char* textValues[2] = {"one", "two"};
    MStringArray fromText(textValues, 2);
    CHECK(fromText.length() == 2 && fromText[0] == "one" && fromText[1] == "two");
}
