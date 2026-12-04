// MCacheConfigRuleRegistry: filter registration, removal and the callable-script flag.

#include <maya/MCacheConfigRuleRegistry.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MPxCacheConfigRuleFilter* makeFilter(const MString&) { return 0; }

int main() {
    CHECK(std::string(MCacheConfigRuleRegistry::className()) == "MCacheConfigRuleRegistry");
    CHECK(MCacheConfigRuleRegistry::registerFilter(MString("filterA"), makeFilter) == MS::kSuccess);
    CHECK(MCacheConfigRuleRegistry::registerFilter(MString(""), makeFilter) == MS::kInvalidParameter);
    CHECK(MCacheConfigRuleRegistry::registerFilter(MString("filterB"), 0) == MS::kInvalidParameter);
    CHECK(MCacheConfigRuleRegistry::unregisterFilter(MString("filterA")) == MS::kSuccess);
    CHECK(MCacheConfigRuleRegistry::unregisterFilter(MString("filterA")) == MS::kFailure);
    MCacheConfigRuleRegistry::setRegisteringCallableScript();
    CHECK(MCacheConfigRuleRegistry::registeringCallableScript());
    return 0;
}
