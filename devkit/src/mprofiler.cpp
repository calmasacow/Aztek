// Aztek plug-in kit: MProfiler, a process-local event and counter recorder. Written for Aztek from the public API
// reference; see docs/openmaya_work/SUBAGENT_RULES.md for the clean-room rules. The host has no sampled profiler, so
// event times are markers from the steady clock and a saved recording is the kit's own text file.

#include <aztek/kit/base.h>

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <fstream>
#include <iomanip>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

namespace {

struct Category {
    std::string name;
    std::string info;
    bool active = true;
    bool removed = false;
};

struct Event {
    int category = -1;
    MProfiler::ProfilingColor color = MProfiler::kGrey;
    std::string name;
    std::string description;
    MUint64 time = 0;
    int duration = 0;
    bool signal = false;
    int thread = 0;
    int cpu = 0;
};

struct Counter {
    std::string name;
    int value = 0;
};

struct State {
    std::vector<Category> categories;
    std::vector<Event> events;
    std::vector<Counter> counters;
    bool enabled = true;
    bool recording = true;
    bool fromFile = false;
    int bufferMegabytes = 10;
    int frames = 0;
    std::chrono::steady_clock::time_point origin = std::chrono::steady_clock::now();
    std::vector<std::pair<std::thread::id, int>> threads;
};

State& state() {
    static State s;
    return s;
}

MUint64 nowMark() {
    State& s = state();
    return static_cast<MUint64>(std::chrono::duration_cast<std::chrono::nanoseconds>(
                                    std::chrono::steady_clock::now() - s.origin)
                                    .count());
}

int threadNumber(std::thread::id id) {
    State& s = state();
    for (size_t i = 0; i < s.threads.size(); ++i)
        if (s.threads[i].first == id)
            return s.threads[i].second;
    int n = static_cast<int>(s.threads.size()) + 1;
    s.threads.push_back(std::make_pair(id, n));
    return n;
}

const std::string kEmpty;

Category* categoryAt(State& s, int id) {
    if (id < 0 || static_cast<size_t>(id) >= s.categories.size())
        return 0;
    if (s.categories[static_cast<size_t>(id)].removed)
        return 0;
    return &s.categories[static_cast<size_t>(id)];
}

int categoryByName(State& s, const char* name) {
    if (!name) return -1;
    for (size_t i = 0; i < s.categories.size(); ++i)
        if (!s.categories[i].removed && s.categories[i].name == name)
            return static_cast<int>(i);
    return -1;
}

const Event* eventAt(State& s, int index) {
    if (index < 0 || static_cast<size_t>(index) >= s.events.size())
        return 0;
    return &s.events[static_cast<size_t>(index)];
}

int counterByName(State& s, const char* name) {
    if (!name) return -1;
    for (size_t i = 0; i < s.counters.size(); ++i)
        if (s.counters[i].name == name)
            return static_cast<int>(i);
    return -1;
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------
// Categories.

int MProfiler::addCategory(const char* categoryName, const char* categoryInfo) {
    if (!categoryName || !*categoryName) return -1;
    State& s = state();
    int found = categoryByName(s, categoryName);
    if (found >= 0) {
        s.categories[static_cast<size_t>(found)].info = categoryInfo ? categoryInfo : "";
        return found;
    }
    Category c;
    c.name = categoryName;
    c.info = categoryInfo ? categoryInfo : "";
    s.categories.push_back(c);
    return static_cast<int>(s.categories.size()) - 1;
}

int MProfiler::addCategory(const char* categoryName) { return addCategory(categoryName, ""); }

int MProfiler::registerCategory(const char* categoryName, const char* categoryInfo) {
    return addCategory(categoryName, categoryInfo);
}

int MProfiler::removeCategory(const char* categoryName) {
    State& s = state();
    int id = categoryByName(s, categoryName);
    if (id < 0) return -1;
    s.categories[static_cast<size_t>(id)].removed = true;
    return id;
}

void MProfiler::getAllCategories(MStringArray& categoryNames, MStringArray& categoryInfo) {
    State& s = state();
    categoryNames.clear();
    categoryInfo.clear();
    for (size_t i = 0; i < s.categories.size(); ++i) {
        if (s.categories[i].removed) continue;
        categoryNames.append(MString(s.categories[i].name.c_str()));
        categoryInfo.append(MString(s.categories[i].info.c_str()));
    }
}

void MProfiler::getAllCategories(MStringArray& categoryNames) {
    MStringArray info;
    getAllCategories(categoryNames, info);
}

int MProfiler::getCategoryIndex(const char* categoryName) {
    State& s = state();
    return categoryByName(s, categoryName);
}

const char* MProfiler::getCategoryName(int categoryId) {
    State& s = state();
    Category* c = categoryAt(s, categoryId);
    return c ? c->name.c_str() : kEmpty.c_str();
}

const char* MProfiler::getCategoryInfo(int categoryId) {
    State& s = state();
    Category* c = categoryAt(s, categoryId);
    return c ? c->info.c_str() : kEmpty.c_str();
}

int MProfiler::getCategoryCount() {
    State& s = state();
    int n = 0;
    for (size_t i = 0; i < s.categories.size(); ++i)
        if (!s.categories[i].removed) ++n;
    return n;
}

bool MProfiler::categoryRecording(const char* categoryName) {
    State& s = state();
    int id = categoryByName(s, categoryName);
    return id >= 0 ? categoryRecording(id) : false;
}

bool MProfiler::categoryRecording(int categoryId) {
    State& s = state();
    Category* c = categoryAt(s, categoryId);
    return c && c->active && s.enabled;
}

void MProfiler::setCategoryRecording(const char* categoryName, bool active) {
    State& s = state();
    int id = categoryByName(s, categoryName);
    if (id >= 0) s.categories[static_cast<size_t>(id)].active = active;
}

void MProfiler::setCategoryRecording(int categoryId, bool active) {
    State& s = state();
    Category* c = categoryAt(s, categoryId);
    if (c) c->active = active;
}

// ---------------------------------------------------------------------------------------------------------------------
// Events.

void MProfiler::signalEvent(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description) {
    State& s = state();
    if (!s.enabled || !s.recording) return;
    Event e;
    e.category = categoryId;
    e.color = colorIndex;
    e.name = eventName ? eventName : "";
    e.description = description ? description : "";
    e.time = nowMark();
    e.signal = true;
    e.thread = threadNumber(std::this_thread::get_id());
    e.cpu = 0;
    s.events.push_back(e);
}

int MProfiler::eventBegin(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description) {
    State& s = state();
    if (!s.enabled || !s.recording) return -1;
    Event e;
    e.category = categoryId;
    e.color = colorIndex;
    e.name = eventName ? eventName : "";
    e.description = description ? description : "";
    e.time = nowMark();
    e.thread = threadNumber(std::this_thread::get_id());
    e.cpu = 0;
    s.events.push_back(e);
    return static_cast<int>(s.events.size()) - 1;
}

void MProfiler::eventEnd(int eventId) {
    State& s = state();
    if (eventId < 0 || static_cast<size_t>(eventId) >= s.events.size()) return;
    Event& e = s.events[static_cast<size_t>(eventId)];
    if (e.duration == 0) {
        MUint64 end = nowMark();
        e.duration = static_cast<int>((end > e.time ? end - e.time : 0) / 1000);
    }
}

int MProfiler::begin(int categoryId, ProfilingColor colorIndex, const char* eventName, const char* description) {
    return eventBegin(categoryId, colorIndex, eventName, description);
}

void MProfiler::end(int eventId) { eventEnd(eventId); }

void MProfiler::beginFrame() {
    State& s = state();
    if (s.enabled && s.recording) ++s.frames;
}

void MProfiler::endFrame() {
    State& s = state();
    if (s.enabled && s.recording) ++s.frames;
}

int MProfiler::getEventCount() {
    State& s = state();
    return static_cast<int>(s.events.size());
}

MUint64 MProfiler::getEventTime(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->time : 0;
}

int MProfiler::getEventDuration(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->duration : 0;
}

const char* MProfiler::getEventName(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->name.c_str() : kEmpty.c_str();
}

const char* MProfiler::getDescription(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->description.c_str() : kEmpty.c_str();
}

int MProfiler::getEventCategory(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->category : -1;
}

int MProfiler::getThreadId(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->thread : 0;
}

int MProfiler::getCPUId(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->cpu : 0;
}

bool MProfiler::isSignalEvent(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e && e->signal;
}

MProfiler::ProfilingColor MProfiler::getColor(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    return e ? e->color : kGrey;
}

int MProfiler::getThreadDuration(int eventIndex) {
    State& s = state();
    const Event* e = eventAt(s, eventIndex);
    if (!e) return 0;
    int total = 0;
    for (int i = 0; i <= eventIndex && static_cast<size_t>(i) < s.events.size(); ++i)
        if (s.events[static_cast<size_t>(i)].thread == e->thread) total += s.events[static_cast<size_t>(i)].duration;
    return total;
}

int MProfiler::getSampleCount() { return getEventCount(); }
MUint64 MProfiler::getSampleTime(int sampleIndex) { return getEventTime(sampleIndex); }
int MProfiler::getSampleDuration(int sampleIndex) { return getEventDuration(sampleIndex); }
const char* MProfiler::getSampleName(int sampleIndex) { return getEventName(sampleIndex); }
int MProfiler::getSampleCategory(int sampleIndex) { return getEventCategory(sampleIndex); }

// ---------------------------------------------------------------------------------------------------------------------
// Counters.

int MProfiler::addCounter(const char* counterName, int initialValue) {
    if (!counterName || !*counterName) return -1;
    State& s = state();
    int found = counterByName(s, counterName);
    if (found >= 0) return found;
    Counter c;
    c.name = counterName;
    c.value = initialValue;
    s.counters.push_back(c);
    return static_cast<int>(s.counters.size()) - 1;
}

void MProfiler::setCounter(const char* counterName, int value) {
    int index = addCounter(counterName);
    if (index >= 0) state().counters[static_cast<size_t>(index)].value = value;
}

void MProfiler::setCounter(int counterIndex, int value) {
    State& s = state();
    if (counterIndex >= 0 && static_cast<size_t>(counterIndex) < s.counters.size())
        s.counters[static_cast<size_t>(counterIndex)].value = value;
}

int MProfiler::getCounterCount() { return static_cast<int>(state().counters.size()); }

const char* MProfiler::getCounterName(int counterIndex) {
    State& s = state();
    if (counterIndex < 0 || static_cast<size_t>(counterIndex) >= s.counters.size()) return kEmpty.c_str();
    return s.counters[static_cast<size_t>(counterIndex)].name.c_str();
}

int MProfiler::getCounterValue(int counterIndex) {
    State& s = state();
    if (counterIndex < 0 || static_cast<size_t>(counterIndex) >= s.counters.size()) return 0;
    return s.counters[static_cast<size_t>(counterIndex)].value;
}

int MProfiler::getCounterValue(const char* counterName) {
    State& s = state();
    int index = counterByName(s, counterName);
    return index >= 0 ? s.counters[static_cast<size_t>(index)].value : 0;
}

// ---------------------------------------------------------------------------------------------------------------------
// Recording state.

int MProfiler::getBufferSize() { return state().bufferMegabytes; }

MStatus MProfiler::setBufferSize(int sizeInMegabytes) {
    if (sizeInMegabytes <= 0) return MS::kInvalidParameter;
    state().bufferMegabytes = sizeInMegabytes;
    return MS::kSuccess;
}

bool MProfiler::recordingActive() {
    State& s = state();
    return s.enabled && s.recording;
}

bool MProfiler::eventDataAvailable() { return !state().events.empty(); }

bool MProfiler::resetRecording() {
    State& s = state();
    s.events.clear();
    s.counters.clear();
    s.fromFile = false;
    return true;
}

void MProfiler::setRecordingActive(bool val) { state().recording = val; }

bool MProfiler::saveRecording(const MString& fileName) {
    if (!fileName.asChar() || !*fileName.asChar()) return false;
    State& s = state();
    std::ofstream out(fileName.asChar(), std::ios::binary);
    if (!out) return false;
    out << "MPROFILER 1\n";
    for (size_t i = 0; i < s.categories.size(); ++i) {
        const Category& c = s.categories[i];
        out << "CAT " << i << ' ' << (c.active ? 1 : 0) << ' ' << (c.removed ? 1 : 0) << ' '
            << std::quoted(c.name) << ' ' << std::quoted(c.info) << '\n';
    }
    for (size_t i = 0; i < s.counters.size(); ++i)
        out << "COUNTER " << std::quoted(s.counters[i].name) << ' ' << s.counters[i].value << '\n';
    for (size_t i = 0; i < s.events.size(); ++i) {
        const Event& e = s.events[i];
        out << "EVENT " << e.category << ' ' << static_cast<int>(e.color) << ' ' << (e.signal ? 1 : 0) << ' '
            << e.thread << ' ' << e.cpu << ' ' << e.time << ' ' << e.duration << ' '
            << std::quoted(e.name) << ' ' << std::quoted(e.description) << '\n';
    }
    return out.good();
}

bool MProfiler::loadRecording(const MString& fileName) {
    if (!fileName.asChar() || !*fileName.asChar()) return false;
    std::ifstream in(fileName.asChar(), std::ios::binary);
    if (!in) return false;
    State s;
    std::string magic;
    int version = 0;
    if (!(in >> magic >> version) || magic != "MPROFILER" || version != 1) return false;
    std::string kind;
    while (in >> kind) {
        if (kind == "CAT") {
            int id = 0, active = 1, removed = 0;
            Category c;
            if (!(in >> id >> active >> removed >> std::quoted(c.name) >> std::quoted(c.info))) return false;
            c.active = active != 0;
            c.removed = removed != 0;
            if (id < 0) return false;
            if (static_cast<size_t>(id) >= s.categories.size()) s.categories.resize(static_cast<size_t>(id) + 1);
            s.categories[static_cast<size_t>(id)] = c;
        } else if (kind == "COUNTER") {
            Counter c;
            if (!(in >> std::quoted(c.name) >> c.value)) return false;
            s.counters.push_back(c);
        } else if (kind == "EVENT") {
            int color = 0, signal = 0;
            Event e;
            if (!(in >> e.category >> color >> signal >> e.thread >> e.cpu >> e.time >> e.duration >>
                  std::quoted(e.name) >> std::quoted(e.description)))
                return false;
            e.color = static_cast<ProfilingColor>(color);
            e.signal = signal != 0;
            s.events.push_back(e);
        } else {
            return false;
        }
    }
    s.fromFile = true;
    s.recording = false;
    s.enabled = true;
    s.origin = std::chrono::steady_clock::now();
    state() = s;
    return true;
}

bool MProfiler::isDataFromFile() { return state().fromFile; }

int MProfiler::getNumberOfCPUs() {
    unsigned n = std::thread::hardware_concurrency();
    return n ? static_cast<int>(n) : 1;
}

void MProfiler::enable() { state().enabled = true; }
void MProfiler::disable() { state().enabled = false; }
bool MProfiler::isEnabled() { return state().enabled; }
void MProfiler::setEnabled(bool val) { state().enabled = val; }

const char* MProfiler::className() { return "MProfiler"; }

// ---------------------------------------------------------------------------------------------------------------------
// Scopes.

MProfilingScope::MProfilingScope(int categoryId, MProfiler::ProfilingColor colorIndex, const char* eventName,
                                 const char* description, const MObject&, MStatus* ReturnStatus)
    : eventId_(MProfiler::eventBegin(categoryId, colorIndex, eventName, description)) {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}

MProfilingScope::~MProfilingScope() {
    if (eventId_ >= 0) MProfiler::eventEnd(eventId_);
}

const char* MProfilingScope::className() { return "MProfilingScope"; }
