// MProfilingScope: a scope that starts and ends one profiler event, including nested and disabled cases.

#include <maya/MProfiler.h>
#include <maya/MProfilingScope.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MProfilingScope::className()) == "MProfilingScope");
    CHECK(MProfiler::resetRecording());
    MProfiler::enable();

    const int category = MProfiler::addCategory("kitScopeCategory", "scope category");
    CHECK(category >= 0);

    const int before = MProfiler::getEventCount();
    {
        MStatus status = MS::kFailure;
        MProfilingScope scope(category, MProfiler::kBlue, "kitScopeEvent", "scope description", MObject::kNullObj,
                              &status);
        CHECK(status == MS::kSuccess);
        CHECK(MProfiler::getEventCount() == before + 1);
        CHECK(MProfiler::getEventCategory(before) == category);
        CHECK(std::string(MProfiler::getEventName(before)) == "kitScopeEvent");
        CHECK(std::string(MProfiler::getDescription(before)) == "scope description");
        CHECK(MProfiler::getColor(before) == MProfiler::kBlue);
        CHECK(!MProfiler::isSignalEvent(before));
    }
    CHECK(MProfiler::getEventDuration(before) >= 0);

    const int middle = MProfiler::getEventCount();
    {
        MProfilingScope outer(category, MProfiler::kGreen, "kitOuter");
        CHECK(MProfiler::getEventCount() == middle + 1);
        {
            MProfilingScope inner(category, MProfiler::kRed, "kitInner", "inner description");
            CHECK(MProfiler::getEventCount() == middle + 2);
            CHECK(std::string(MProfiler::getEventName(middle + 1)) == "kitInner");
            CHECK(std::string(MProfiler::getDescription(middle + 1)) == "inner description");
        }
        CHECK(MProfiler::getEventCount() == middle + 2);
        CHECK(std::string(MProfiler::getEventName(middle)) == "kitOuter");
        CHECK(MProfiler::getEventDuration(middle + 1) >= 0);
        CHECK(MProfiler::getEventDuration(middle) == 0);
    }
    CHECK(MProfiler::getEventDuration(middle) >= 0);

    MProfiler::disable();
    const int disabled = MProfiler::getEventCount();
    {
        MStatus status = MS::kFailure;
        MProfilingScope scope(category, MProfiler::kGrey, "disabledScope", 0, MObject::kNullObj, &status);
        CHECK(status == MS::kSuccess);
        CHECK(MProfiler::getEventCount() == disabled);
    }
    MProfiler::enable();
    return 0;
}
