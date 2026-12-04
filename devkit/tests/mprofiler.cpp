#include <maya/MProfiler.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MProfiler::className()) == "MProfiler");
    CHECK(MProfiler::getNumberOfCPUs() >= 1);
    CHECK(MProfiler::resetRecording());
    MProfiler::enable();
    CHECK(MProfiler::isEnabled());
    CHECK(MProfiler::recordingActive());

    int cat = MProfiler::addCategory("kitProfilerCategory", "kit profiler category");
    CHECK(cat >= 0);
    CHECK(MProfiler::getCategoryIndex("kitProfilerCategory") == cat);
    CHECK(std::string(MProfiler::getCategoryName(cat)) == "kitProfilerCategory");
    CHECK(std::string(MProfiler::getCategoryInfo(cat)) == "kit profiler category");
    CHECK(MProfiler::getCategoryCount() >= 1);
    CHECK(std::string(MProfiler::getCategoryName(9999)) == "");
    CHECK(MProfiler::getCategoryIndex("noSuchCategory") < 0);

    MStringArray names;
    MStringArray info;
    MProfiler::getAllCategories(names, info);
    CHECK(names.length() == info.length());
    CHECK(names.length() >= 1);
    MStringArray namesOnly;
    MProfiler::getAllCategories(namesOnly);
    CHECK(namesOnly.length() == names.length());

    CHECK(MProfiler::categoryRecording(cat));
    MProfiler::setCategoryRecording(cat, false);
    CHECK(!MProfiler::categoryRecording(cat));
    CHECK(!MProfiler::categoryRecording("kitProfilerCategory"));
    MProfiler::setCategoryRecording(cat, true);
    CHECK(MProfiler::categoryRecording(cat));

    int first = MProfiler::eventBegin(cat, MProfiler::kGreen, "kitEvent", "kit event description");
    CHECK(first >= 0);
    MProfiler::eventEnd(first);
    CHECK(MProfiler::getEventCount() == 1);
    CHECK(MProfiler::getEventCategory(first) == cat);
    CHECK(std::string(MProfiler::getEventName(first)) == "kitEvent");
    CHECK(std::string(MProfiler::getDescription(first)) == "kit event description");
    CHECK(MProfiler::getColor(first) == MProfiler::kGreen);
    CHECK(!MProfiler::isSignalEvent(first));
    CHECK(MProfiler::getThreadId(first) > 0);
    CHECK(MProfiler::getCPUId(first) == 0);
    CHECK(MProfiler::getEventDuration(first) >= 0);
    CHECK(MProfiler::getThreadDuration(first) >= MProfiler::getEventDuration(first));

    MProfiler::signalEvent(cat, MProfiler::kYellow, "kitSignal", "signal description");
    CHECK(MProfiler::getEventCount() == 2);
    CHECK(MProfiler::isSignalEvent(1));
    CHECK(MProfiler::getEventDuration(1) == 0);
    CHECK(std::string(MProfiler::getEventName(1)) == "kitSignal");
    CHECK(std::string(MProfiler::getDescription(1)) == "signal description");

    int aliased = MProfiler::begin(cat, MProfiler::kBlue, "kitAlias");
    CHECK(aliased >= 0);
    MProfiler::end(aliased);
    CHECK(MProfiler::getEventCount() == 3);
    MProfiler::beginFrame();
    MProfiler::endFrame();
    CHECK(MProfiler::eventDataAvailable());

    CHECK(MProfiler::getSampleCount() == MProfiler::getEventCount());
    CHECK(MProfiler::getSampleCategory(0) == cat);
    CHECK(std::string(MProfiler::getSampleName(0)) == "kitEvent");
    CHECK(MProfiler::getSampleTime(0) == MProfiler::getEventTime(0));

    int counter = MProfiler::addCounter("kitCounter", 3);
    CHECK(counter >= 0);
    CHECK(MProfiler::getCounterCount() == 1);
    CHECK(std::string(MProfiler::getCounterName(counter)) == "kitCounter");
    CHECK(MProfiler::getCounterValue(counter) == 3);
    CHECK(MProfiler::getCounterValue("kitCounter") == 3);
    MProfiler::setCounter("kitCounter", 7);
    CHECK(MProfiler::getCounterValue(counter) == 7);
    MProfiler::setCounter(counter, 11);
    CHECK(MProfiler::getCounterValue("kitCounter") == 11);
    CHECK(MProfiler::getCounterValue("missingCounter") == 0);

    CHECK(MProfiler::getBufferSize() > 0);
    CHECK(MProfiler::setBufferSize(32) == MS::kSuccess);
    CHECK(MProfiler::getBufferSize() == 32);
    CHECK(MProfiler::setBufferSize(0) == MS::kInvalidParameter);

    MProfiler::disable();
    CHECK(!MProfiler::isEnabled());
    CHECK(!MProfiler::recordingActive());
    CHECK(MProfiler::eventBegin(cat, MProfiler::kGreen, "disabled") < 0);
    MProfiler::enable();
    CHECK(MProfiler::isEnabled());

    const int before = MProfiler::getEventCount();
    const char* path = "/tmp/aztek_mprofiler_recording.txt";
    CHECK(MProfiler::saveRecording(MString(path)));
    CHECK(MProfiler::loadRecording(MString(path)));
    CHECK(MProfiler::isDataFromFile());
    CHECK(MProfiler::getEventCount() == before);
    CHECK(std::string(MProfiler::getEventName(0)) == "kitEvent");
    CHECK(MProfiler::getCounterValue("kitCounter") == 11);
    std::remove(path);
    CHECK(MProfiler::resetRecording());
    CHECK(!MProfiler::eventDataAvailable());
    CHECK(!MProfiler::isDataFromFile());

    CHECK(MProfiler::removeCategory("kitProfilerCategory") == cat);
    CHECK(MProfiler::getCategoryIndex("kitProfilerCategory") < 0);
    CHECK(std::string(MProfiler::getEventName(9999)) == "");
    CHECK(MProfiler::getEventCategory(9999) == -1);
    return 0;
}
