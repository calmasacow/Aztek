// MAttributePatternArray: patterns kept in order, edited, copied, iterated and written out.

#include <maya/MAttributePatternArray.h>
#include <maya/MAttributePattern.h>

#include <cstdio>
#include <cstdlib>
#include <sstream>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MAttributePatternArray::className()) == "MAttributePatternArray");

    MAttributePatternArray empty;
    CHECK(empty.length() == 0);
    MAttributePattern first("first", "a*");
    MAttributePattern second("second", "b*");
    MAttributePatternArray sized(2, first);
    CHECK(sized.length() == 2);
    CHECK(std::string(sized[1].name().asChar()) == "first");

    MAttributePatternArray patterns;
    CHECK(patterns.setLength(2) == MS::kSuccess);
    CHECK(patterns.set(first, 0) == MS::kSuccess);
    CHECK(patterns.set(second, 1) == MS::kSuccess);
    CHECK(patterns.set(first, 2) == MS::kFailure);
    CHECK(std::string(patterns[0].expression().asChar()) == "a*");
    patterns[1] = first;
    CHECK(std::string(patterns[1].name().asChar()) == "first");

    CHECK(patterns.append(second) == MS::kSuccess);
    CHECK(patterns.insert(first, 1) == MS::kSuccess);
    CHECK(patterns.length() == 4);
    CHECK(std::string(patterns[1].name().asChar()) == "first");
    CHECK(std::string(patterns[3].name().asChar()) == "second");
    CHECK(patterns.remove(1) == MS::kSuccess);
    CHECK(patterns.remove(99) == MS::kFailure);
    CHECK(patterns.length() == 3);

    patterns.setSizeIncrement(5);
    CHECK(patterns.sizeIncrement() == 5);

    MAttributePatternArray copied(patterns);
    CHECK(copied.length() == patterns.length());
    MAttributePatternArray assigned;
    CHECK(assigned.copy(patterns) == MS::kSuccess);
    assigned = sized;
    CHECK(assigned.length() == 2);

    unsigned int walked = 0;
    for (MAttributePatternArray::Iterator it = patterns.begin(); it != patterns.end(); ++it) ++walked;
    CHECK(walked == patterns.length());
    const MAttributePatternArray& view = patterns;
    walked = 0;
    for (MAttributePatternArray::ConstIterator it = view.cbegin(); it != view.cend(); ++it) ++walked;
    CHECK(walked == patterns.length());
    CHECK(view.begin() != view.end());

    std::ostringstream text;
    text << sized;
    CHECK(text.str() == "[first, first]");

    CHECK(patterns.clear() == MS::kSuccess);
    CHECK(patterns.length() == 0);
    return 0;
}
