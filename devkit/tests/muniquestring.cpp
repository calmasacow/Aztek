// MUniqueString: interning, identity comparison, hashing and the string comparisons.

#include <maya/MUniqueString.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MUniqueString empty;
    CHECK(empty.string().length() == 0);
    CHECK(empty == MString(""));
    CHECK(empty == "");

    MUniqueString alpha = MUniqueString::intern(MString("alpha"));
    MUniqueString alphaAgain = MUniqueString::intern(MString("alpha"));
    MUniqueString beta = MUniqueString::intern(MString("beta"));
    CHECK(alpha.string() == MString("alpha"));
    CHECK(alpha == alphaAgain);
    CHECK(alpha.hash() == alphaAgain.hash());
    CHECK(alpha != beta);
    CHECK(alpha == MString("alpha"));
    CHECK(alpha == "alpha");
    CHECK(alpha != MString("beta"));
    CHECK(alpha != "beta");
    CHECK(alpha < beta || beta < alpha);
    CHECK(alpha <= alphaAgain);
    CHECK(alpha >= alphaAgain);
    CHECK((alpha > beta) == (beta < alpha));
    CHECK(alpha.identity() != beta.identity());

    MUniqueString copy(alpha);
    CHECK(copy == alpha);
    MUniqueString moved(std::move(copy));
    CHECK(moved == alpha);
    CHECK(copy.string().length() == 0);
    MUniqueString moveAssigned;
    moveAssigned = std::move(moved);
    CHECK(moveAssigned == alpha);
    CHECK(moved.string().length() == 0);
    return 0;
}
