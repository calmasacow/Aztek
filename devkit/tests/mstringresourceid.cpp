#include <maya/MStringResourceId.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MStringResourceId empty;
    MStringResourceId otherEmpty;
    CHECK(empty == otherEmpty);
    CHECK(!(empty != otherEmpty));

    MStringResourceId id("kitPlugin", "greeting", MString("Hello"));
    MStringResourceId same("kitPlugin", "greeting", MString("Hello"));
    CHECK(id == same);
    CHECK(!(id != same));

    MStringResourceId otherPlugin("otherPlugin", "greeting", MString("Hello"));
    CHECK(id != otherPlugin);
    CHECK(!(id == otherPlugin));

    MStringResourceId otherKey("kitPlugin", "farewell", MString("Hello"));
    CHECK(id != otherKey);

    MStringResourceId otherDefault("kitPlugin", "greeting", MString("Goodbye"));
    CHECK(id != otherDefault);

    MStringResourceId copied(id);
    CHECK(copied == id);
    copied = otherDefault;
    CHECK(copied == otherDefault);
    CHECK(copied != id);
    copied = copied;
    CHECK(copied == otherDefault);

    CHECK(empty != id);
    return 0;
}
