#include <maya/MColor.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MColor c(0.2f, 0.4f, 0.6f, 0.8f);
    CHECK(c(0) == 0.2f && c(3) == 0.8f);
    c *= 2.0f;
    CHECK(c.r > 0.3999f && c.r < 0.4001f && c.a > 1.5999f && c.a < 1.6001f);
    c /= 2.0f;
    CHECK(c.r > 0.1999f && c.r < 0.2001f);
    c += MColor(0.1f, 0.1f, 0.1f, 0.1f);
    CHECK(c.g > 0.4999f && c.g < 0.5001f);
    c *= MColor(2.0f, 2.0f, 2.0f, 1.0f);
    CHECK(c.b > 1.3999f && c.b < 1.4001f);
    return 0;
}
