// MEvaluationManager: the manager state queries for normal and timed contexts.

#include <maya/MEvaluationManager.h>
#include <maya/MDGContext.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MEvaluationManager::className()) == "MEvaluationManager");
    MDGContext normal;
    CHECK(!MEvaluationManager::graphConstructionActive());
    CHECK(!MEvaluationManager::evaluationManagerActive(normal));
    CHECK(!MEvaluationManager::evaluationInExecution(normal));
    MTime when(1.0, MTime::kSeconds);
    MDGContext timed(when);
    CHECK(!MEvaluationManager::evaluationManagerActive(timed));
    CHECK(!MEvaluationManager::evaluationInExecution(timed));
    return 0;
}
