// MIffTag: the four-byte IFF block tag, its constructors, comparison and named block tags.

#include <maya/MIffTag.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MIffTag empty;
    CHECK(empty == MIffTag(0u));
    CHECK(empty == MIffTag(0, 0, 0, 0));

    MIffTag form('F', 'O', 'R', 'M');
    CHECK(form == MIffTag(0x464F524Du));
    CHECK(form == MIffTag::kFORM);
    CHECK(!(form == empty));

    CHECK(MIffTag::kCAT == MIffTag('C', 'A', 'T', ' '));
    CHECK(MIffTag::kLIST == MIffTag('L', 'I', 'S', 'T'));
    CHECK(MIffTag::kPROP == MIffTag('P', 'R', 'O', 'P'));

    CHECK(MIffTag::kFOR4 == MIffTag('F', 'O', 'R', '4'));
    CHECK(MIffTag::kFOR8 == MIffTag('F', 'O', 'R', '8'));
    CHECK(MIffTag::kCAT4 == MIffTag('C', 'A', 'T', '4'));
    CHECK(MIffTag::kCAT8 == MIffTag('C', 'A', 'T', '8'));
    CHECK(MIffTag::kLIS4 == MIffTag('L', 'I', 'S', '4'));
    CHECK(MIffTag::kLIS8 == MIffTag('L', 'I', 'S', '8'));
    CHECK(MIffTag::kPRO4 == MIffTag('P', 'R', 'O', '4'));
    CHECK(MIffTag::kPRO8 == MIffTag('P', 'R', 'O', '8'));

    CHECK(!(MIffTag::kFORM == MIffTag::kCAT));
    CHECK(!(MIffTag::kFOR4 == MIffTag::kFOR8));
    CHECK(!(MIffTag::kCAT4 == MIffTag::kCAT8));
    CHECK(!(MIffTag::kLIS4 == MIffTag::kLIS8));
    CHECK(!(MIffTag::kPRO4 == MIffTag::kPRO8));

    MIffTag copied(form);
    CHECK(copied == form);
    copied = MIffTag(0u);
    CHECK(copied == empty);
    return 0;
}
