// MTime: compound arithmetic, frame stepping and the tick rate.

#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MTime time(2.0, MTime::kSeconds);
    time *= 3.0;
    CHECK(time.as(MTime::kSeconds) == 6.0);
    time /= 2.0;
    CHECK(time.as(MTime::kSeconds) == 3.0);
    time = MTime(1.0, MTime::kSeconds);
    ++time;
    CHECK(time.as(MTime::kSeconds) == 2.0);
    time--;
    CHECK(time.as(MTime::kSeconds) == 1.0);
    MTime post(0.0, MTime::kSeconds);
    post++;
    CHECK(post.as(MTime::kSeconds) == 1.0);
    post--;
    CHECK(post.as(MTime::kSeconds) == 0.0);
    CHECK(MTime::ticksPerSecond() == 141120000);
    return 0;
}
