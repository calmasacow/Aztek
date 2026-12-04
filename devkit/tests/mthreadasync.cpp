// MThreadAsync: initialization, task creation, release and the class name.

#include <maya/MThreadAsync.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static int runs = 0;
static int callbacks = 0;
static MThreadRetVal work(void*) {
    ++runs;
    return 0;
}
static void finished(void*) { ++callbacks; }

int main() {
    CHECK(std::string(MThreadAsync::className()) == "MThreadAsync");
    CHECK(MThreadAsync::init() == MS::kSuccess);
    MThreadRootTask root;
    CHECK(MThreadAsync::createTask(work, 0, finished, &root) == MS::kSuccess);
    CHECK(root.azTasks.size() == 1);
    CHECK(runs == 0);
    root.azTasks[0].first(root.azTasks[0].second);
    finished(0);
    CHECK(runs == 1);
    CHECK(callbacks == 1);
    CHECK(MThreadAsync::createTask(work, 0, finished, 0) == MS::kSuccess);
    CHECK(runs == 2);
    CHECK(callbacks == 2);
    CHECK(MThreadAsync::createTask(0, 0, finished, &root) == MS::kInvalidParameter);
    MThreadAsync::release();
    return 0;
}
