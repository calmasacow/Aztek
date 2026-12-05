// MCacheConfigRuleRegistry: the named cache rule filter creators.

#include "internal.h"

#include <map>
#include <string>

bool MCacheConfigRuleRegistry::registeringCallableScript_ = false;

namespace {

std::map<std::string, MCreateCacheConfigRuleFilterFunction>& filters() {
    static std::map<std::string, MCreateCacheConfigRuleFilterFunction> table;
    return table;
}

} // namespace

MStatus MCacheConfigRuleRegistry::registerFilter(const MString& filterName,
                                                 MCreateCacheConfigRuleFilterFunction creatorFunction) {
    if (filterName.length() == 0 || !creatorFunction) return MS::kInvalidParameter;
    filters()[filterName.asChar()] = creatorFunction;
    return MS::kSuccess;
}

MStatus MCacheConfigRuleRegistry::unregisterFilter(const MString& filterName) {
    return filters().erase(filterName.asChar()) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

const char* MCacheConfigRuleRegistry::className() { return "MCacheConfigRuleRegistry"; }

void MCacheConfigRuleRegistry::setRegisteringCallableScript() { registeringCallableScript_ = true; }

bool MCacheConfigRuleRegistry::registeringCallableScript() { return registeringCallableScript_; }
