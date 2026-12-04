// MPxCacheConfigRuleFilter: default and overridden rule filter hooks.

#include <maya/MPxCacheConfigRuleFilter.h>
#include <maya/MEvaluationNode.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class TestFilter : public MPxCacheConfigRuleFilter {
public:
    void preRulesExecution() override { ++pre; }
    void postRulesExecution() override { ++post; }
    bool isMatch(const MEvaluationNode&) override { ++matches; return true; }
    int pre = 0;
    int post = 0;
    int matches = 0;
};

int main() {
    MPxCacheConfigRuleFilter base;
    MEvaluationNode node;
    base.preRulesExecution();
    base.postRulesExecution();
    CHECK(!base.isMatch(node));

    TestFilter filter;
    MPxCacheConfigRuleFilter* proxy = &filter;
    proxy->preRulesExecution();
    proxy->postRulesExecution();
    CHECK(proxy->isMatch(node));
    CHECK(filter.pre == 1);
    CHECK(filter.post == 1);
    CHECK(filter.matches == 1);
    return 0;
}
