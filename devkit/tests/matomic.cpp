// MAtomic: the increment, decrement, set and compare-and-swap forms, including concurrent use.

#include <maya/MAtomic.h>

#include <cstdio>
#include <cstdlib>
#include <thread>
#include <vector>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    volatile int value = 0;

    CHECK(MAtomic::preIncrement(&value) == 1);
    CHECK(value == 1);
    CHECK(MAtomic::postIncrement(&value) == 1);
    CHECK(value == 2);
    CHECK(MAtomic::increment(&value, 5) == 2);
    CHECK(value == 7);

    CHECK(MAtomic::preDecrement(&value) == 6);
    CHECK(value == 6);
    CHECK(MAtomic::postDecrement(&value) == 6);
    CHECK(value == 5);
    CHECK(MAtomic::decrement(&value, 2) == 5);
    CHECK(value == 3);

    CHECK(MAtomic::set(&value, 9) == 3);
    CHECK(value == 9);
    CHECK(MAtomic::compareAndSwap(&value, 9, 4) != 0);
    CHECK(value == 4);
    CHECK(MAtomic::compareAndSwap(&value, 9, 5) == 0);
    CHECK(value == 4);
    CHECK(MAtomic::set(&value, 0) == 4);
    CHECK(value == 0);

    const int threads = 4;
    const int perThread = 20000;
    std::vector<std::thread> workers;
    for (int i = 0; i < threads; ++i) {
        workers.push_back(std::thread([&value, perThread]() {
            for (int j = 0; j < perThread; ++j) MAtomic::preIncrement(&value);
        }));
    }
    for (size_t i = 0; i < workers.size(); ++i) workers[i].join();
    CHECK(value == threads * perThread);
    return 0;
}
