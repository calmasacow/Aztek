// MPxCacheConfigRuleFilter: the default cache-rule filter hooks.

#include "internal.h"

MPxCacheConfigRuleFilter::~MPxCacheConfigRuleFilter() {}
void MPxCacheConfigRuleFilter::preRulesExecution() {}
void MPxCacheConfigRuleFilter::postRulesExecution() {}
bool MPxCacheConfigRuleFilter::isMatch(const MEvaluationNode&) { return false; }
