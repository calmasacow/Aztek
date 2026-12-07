// MComputation: the progress range and values around a computation.

#include <maya/MComputation.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MComputation::className()) == "MComputation");
    MComputation computation;
    MStatus status = MS::kSuccess;
    CHECK(computation.progress(&status) == -1 && status == MS::kFailure);
    CHECK(computation.progressMin(&status) == -1 && status == MS::kFailure);
    CHECK(computation.progressMax(&status) == -1 && status == MS::kFailure);
    CHECK(computation.setProgress(10) == MS::kFailure);
    CHECK(computation.setProgressRange(0, 10) == MS::kFailure);
    CHECK(computation.setProgressStatus("working") == MS::kFailure);
    CHECK(!computation.isInterruptRequested());
    computation.endComputation();

    computation.beginComputation(false);
    CHECK(computation.progress(&status) == -1 && status == MS::kFailure);
    CHECK(computation.setProgressRange(0, 10) == MS::kFailure);
    computation.endComputation();

    computation.beginComputation(true);
    CHECK(computation.setProgressRange(0, 0) == MS::kInvalidParameter);
    CHECK(computation.setProgressRange(0, 100) == MS::kSuccess);
    CHECK(computation.progressMin(&status) == 0 && status == MS::kSuccess);
    CHECK(computation.progressMax(&status) == 100 && status == MS::kSuccess);
    CHECK(computation.setProgress(40) == MS::kSuccess);
    CHECK(computation.progress(&status) == 40 && status == MS::kSuccess);
    CHECK(computation.setProgressStatus("40%") == MS::kSuccess);
    CHECK(!computation.isInterruptRequested());
    computation.endComputation();
    CHECK(computation.progress(&status) == -1 && status == MS::kFailure);
    return 0;
}
