// MCacheFormatDescription: distribution, timing, description strings and channels.

#include <maya/MCacheFormatDescription.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MCacheFormatDescription::className()) == "MCacheFormatDescription");
    MCacheFormatDescription description;
    CHECK(description.getDistribution() == MCacheFormatDescription::kNoFile);
    CHECK(description.getNumChannels() == 0);
    CHECK(description.getDescriptionInfo().length() == 0);

    description.setDistribution(MCacheFormatDescription::kOneFile);
    description.setTimePerFrame(MTime(1.0, MTime::kSeconds));
    CHECK(description.getDistribution() == MCacheFormatDescription::kOneFile);
    CHECK(description.getTimePerFrame().value() == 1.0);
    description.addDescriptionInfo("first");
    description.addDescriptionInfo("second");
    MStringArray info;
    description.getDescriptionInfo(info);
    CHECK(info.length() == 2 && info[0] == MString("first") && info[1] == MString("second"));

    MStatus status = MS::kFailure;
    unsigned int channel = description.addChannel("points", "point", MCacheFormatDescription::kDoubleVectorArray,
                                                   MCacheFormatDescription::kRegular, MTime(1.0, MTime::kSeconds),
                                                   MTime(1.0, MTime::kSeconds), MTime(24.0, MTime::kSeconds), &status);
    CHECK(status == MS::kSuccess && channel == 0);
    CHECK(description.getNumChannels() == 1);
    CHECK(description.getChannelName(0) == MString("points"));
    CHECK(description.getChannelInterpretation(0) == MString("point"));
    CHECK(description.getChannelDataType(0) == MCacheFormatDescription::kDoubleVectorArray);
    CHECK(description.getChannelSamplingType(0) == MCacheFormatDescription::kRegular);
    CHECK(description.getChannelSamplingRate(0).value() == 1.0);
    CHECK(description.getChannelStartTime(0).value() == 1.0);
    CHECK(description.getChannelEndTime(0).value() == 24.0);
    CHECK(description.getChannelName(4).length() == 0);

    channel = description.addChannel("times", "", MCacheFormatDescription::kDouble,
                                      MCacheFormatDescription::kIrregular, MTime(0.5, MTime::kSeconds),
                                      MTime(2.0, MTime::kSeconds), MTime(30.0, MTime::kSeconds), &status);
    CHECK(status == MS::kSuccess && channel == 1);
    MTime start, end;
    description.getStartAndEndTimes(start, end);
    CHECK(start.value() == 1.0);
    CHECK(end.value() == 30.0);

    status = MS::kSuccess;
    CHECK(description.addChannel("", "", MCacheFormatDescription::kUnknownData,
                                 MCacheFormatDescription::kRegular, MTime(), MTime(), MTime(), &status) == 0);
    CHECK(status == MS::kFailure);
    return 0;
}
