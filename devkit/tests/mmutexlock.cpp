// MMutexLock: lock, unlock, try-lock and contention from another thread.

#include <maya/MMutexLock.h>

#include <cstdio>
#include <cstdlib>
#include <thread>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MMutexLock lock;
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
        MMutexLock scoped;
        CHECK(scoped.tryLock());
        scoped.unlock();
    }
    return 0;
}
