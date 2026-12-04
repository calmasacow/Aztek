#include <maya/MPxEditData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Tag : public MPxEditData {
public:
    explicit Tag(int value) : value_(value) {}
    int value() const { return value_; }
protected:
    bool performIsEqual(const MPxEditData* other) const override {
        const Tag* tag = static_cast<const Tag*>(other);
        return tag && tag->value_ == value_;
    }
    bool performIsLessThan(const MPxEditData* other) const override {
        const Tag* tag = static_cast<const Tag*>(other);
        return tag && value_ < tag->value_;
    }
private:
    int value_;
};
}

int main() {
    CHECK(std::string(MPxEditData::className()) == "MPxEditData");
    Tag one(1), same(1), two(2);
    CHECK(one.isEqual(&same));
    CHECK(!one.isLessThan(&same));
    CHECK(one.isLessThan(&two));
    CHECK(!two.isLessThan(&one));
    CHECK(!one.isEqual(0));
    CHECK(!one.isLessThan(0));
    CHECK(one._dataValue == 0);
    CHECK(one._dataStringValue == 0);
    return 0;
}
