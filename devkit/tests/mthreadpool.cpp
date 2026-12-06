// MThreadPool: initialization, parallel regions, queued tasks and the class name.

#include <maya/MThreadPool.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static int regions = 0;
static int runs = 0;

static MThreadRetVal task(void*) {
    ++runs;
    return 0;
}

static void region(void*, MThreadRootTask* root) {
    ++regions;
    MThreadPool::createTask(task, 0, root);
    MThreadPool::createTask(task, 0, root);
}

int main() {
    CHECK(std::string(MThreadPool::className()) == "MThreadPool");
    CHECK(MThreadPool::init() == MS::kSuccess);

    CHECK(MThreadPool::newParallelRegion(region, 0) == MS::kSuccess);
    CHECK(regions == 1);
    CHECK(runs == 2);

    MThreadRootTask root;
    CHECK(MThreadPool::createTask(task, 0, &root) == MS::kSuccess);
    CHECK(root.azTasks.size() == 1);
    CHECK(runs == 2);
    CHECK(MThreadPool::executeAndJoin(&root) == MS::kSuccess);
    CHECK(runs == 3);

    MThreadRootTask second;
    CHECK(MThreadPool::createTask(task, 0, &second) == MS::kSuccess);
    CHECK(MThreadPool::executeAndRelease(&second) == MS::kSuccess);
    CHECK(runs == 4);

    CHECK(MThreadPool::newParallelRegionWithSpinLock(region, 0) == MS::kSuccess);
    CHECK(regions == 2);
    CHECK(runs == 6);

    MThreadPool::release();
    return 0;
}
