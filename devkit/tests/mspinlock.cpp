// MSpinLock: lock, unlock, try-lock and contention from another thread.

#include <maya/MSpinLock.h>

#include <cstdio>
#include <cstdlib>
#include <thread>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MSpinLock lock;
    CHECK(lock.tryLock());
    lock.unlock();

    lock.lock();
    CHECK(!lock.tryLock());
    lock.unlock();
    CHECK(lock.tryLock());
    lock.unlock();

    lock.lock();
    bool blocked = false;
    std::thread other([&lock, &blocked]() { blocked = !lock.tryLock(); });
    other.join();
    CHECK(blocked);
    lock.unlock();

    std::thread second([&lock]() {
        lock.lock();
        lock.unlock();
    });
    second.join();

    {
        MSpinLock scoped;
        CHECK(scoped.tryLock());
        scoped.unlock();
    }
    return 0;
}
