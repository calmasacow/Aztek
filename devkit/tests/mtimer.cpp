// MTimer: the begin/end interval, copy and equality.

#include <maya/MTimer.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MTimer timer;
    CHECK(timer.elapsedTime() == 0.0);
    timer.beginTimer();
    timer.endTimer();
    CHECK(timer.elapsedTime() >= 0.0);
    CHECK(timer.elapsedTime() < 60.0);

    MTimer copy(timer);
    CHECK(copy == timer);
    MTimer other;
    other = timer;
    CHECK(other == timer);
    CHECK(!(other != timer));

    timer.clear();
    CHECK(timer.elapsedTime() == 0.0);
    CHECK(timer != copy);
    return 0;
}
