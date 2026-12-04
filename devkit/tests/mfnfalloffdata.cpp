// MFnFalloffData: creating falloff data, calling its function and the context, buffer and index helpers.

#include <maya/MFnData.h>
#include <maya/MFnFalloffData.h>
#include <maya/MFloatArray.h>
#include <maya/MIndexMapper.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class TestFalloff : public MFalloffFunction {
public:
    TestFalloff() : bufferId(0, 3) {}

    ReturnValue operator()(MFalloffContext& context) override {
        MFloatArray values = context.getValues(bufferId);
        for (unsigned int i = 0; i < values.length(); ++i) values[i] = values[i] * 2.0f;
        context.setValue(values, bufferId);
        sawTopologyDirty = context.isTopologyDirty();
        context.sync(17, bufferId);
        sawSync = context.isSync(17, bufferId);
        geometry = context.getGeometry();
        mapper = context.getIndexMapper();
        return ReturnValue(bufferId, ReturnValue::CurrentGeom, ReturnValue::Cached);
    }

    MBufferIdentifier bufferId;
    bool sawTopologyDirty = false;
    bool sawSync = false;
    MObject geometry;
    MIndexMapper mapper;
};

int main() {
    CHECK(std::string(MFnFalloffData::className()) == "MFnFalloffData");
    CHECK(MFnData::kFalloffFunction != MFnData::kInvalid);

    MFnFalloffData empty;
    MFalloffContext context;
    MFalloffFunction::ReturnValue emptyValue = empty.call(context);
    CHECK(emptyValue.getRequirement() == MFalloffFunction::ReturnValue::None);
    CHECK(emptyValue.getCachedIndicator() == MFalloffFunction::ReturnValue::NotCached);

    MFloatArray source;
    source.append(1.0f);
    source.append(2.0f);
    source.append(3.0f);
    MBufferIdentifier buffer(0, 3);
    context.setValue(source, buffer);
    context.setTopologyDirty(true);

    MUintArray affectMap;
    affectMap.append(1);
    affectMap.append(3);
    MIndexMapper mapper(affectMap, 4);
    context.setIndexMapper(mapper);

    TestFalloff* function = new TestFalloff;
    MFnFalloffData maker;
    MStatus status = MS::kFailure;
    MObject data = maker.create(MSharedPtr<MFalloffFunction>(function), &status);
    CHECK(status == MS::kSuccess);
    CHECK(!data.isNull());
    CHECK(data.apiType() == MFn::kWeightFunctionData);
    CHECK(std::string(data.apiTypeStr()) == "kWeightFunctionData");
    CHECK(data.hasFn(MFn::kData));
    CHECK(maker.type() == MFn::kWeightFunctionData);

    MStatus fromStatus = MS::kFailure;
    MFnFalloffData fromData(data, &fromStatus);
    CHECK(fromStatus == MS::kSuccess);
    CHECK(fromData.type() == MFn::kWeightFunctionData);

    MStatus badStatus = MS::kSuccess;
    MFnFalloffData bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    MFalloffFunction::ReturnValue value = fromData.call(context);
    CHECK(value.getRequirement() == MFalloffFunction::ReturnValue::CurrentGeom);
    CHECK(value.getCachedIndicator() == MFalloffFunction::ReturnValue::Cached);
    CHECK(function->sawTopologyDirty);
    CHECK(function->sawSync);
    CHECK(function->geometry.isNull());
    CHECK(!function->mapper.isIdentityMap());

    MFloatArray doubled = context.getValues(buffer);
    CHECK(doubled.length() == 3);
    CHECK(doubled[0] == 2.0f && doubled[1] == 4.0f && doubled[2] == 6.0f);
    CHECK(context.isSync(17, buffer));

    MIndexMapper readMapper = context.getIndexMapper();
    CHECK(readMapper.fullCount() == 4);
    CHECK(readMapper.affectCount() == 2);
    CHECK(readMapper.affectToFull(1) == 3);
    CHECK(readMapper.fullToAffect(1) == 0);
    CHECK(readMapper.fullToAffect(2) == MIndexMapper::InvalidIndex);
    CHECK(!readMapper.isIdentityMap());
    CHECK(readMapper.affectMap().length() == 2);

    MUintArray identityMap;
    for (unsigned int i = 0; i < 4; ++i) identityMap.append(i);
    MIndexMapper identity(identityMap, 4);
    CHECK(identity.isIdentityMap());
    CHECK(identity.affectToFull(2) == 2);
    CHECK(identity.fullToAffect(3) == 3);

    MIndexMapper fresh;
    CHECK(fresh.fullCount() == 0);
    CHECK(fresh.affectCount() == 0);
    CHECK(fresh.isIdentityMap());
    return 0;
}
