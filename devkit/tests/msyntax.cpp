// MSyntax: class identity and basic argument settings.

#include "aztek/kit/all.h"
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <string>

int main() {
    MSyntax syntax;
    syntax.setMinObjects(1);
    syntax.setMaxObjects(3);
    syntax.enableQuery();
    syntax.enableEdit();
    assert(syntax.minObjects() == 1);
    assert(syntax.maxObjects() == 3);
    assert(syntax.canQuery());
    assert(syntax.canEdit());
    assert(std::string(MSyntax::className()) == "MSyntax");
    return 0;
}
