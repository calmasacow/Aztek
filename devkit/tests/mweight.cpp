// MWeight: the default fully weighted value and the influence/seam accessors.

#include <maya/MWeight.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MWeight::className()) == "MWeight");
    MWeight weight;
    CHECK(weight.influence() == 1.0f);
    CHECK(weight.seam() == 0.0f);
    weight.setInfluence(0.25f);
    weight.setSeam(0.75f);
    CHECK(weight.influence() == 0.25f);
    CHECK(weight.seam() == 0.75f);

    MWeight copy(weight);
    CHECK(copy.influence() == 0.25f);
    CHECK(copy.seam() == 0.75f);
    MWeight assigned;
    assigned = weight;
    CHECK(assigned.influence() == 0.25f);
    CHECK(assigned.seam() == 0.75f);
    assigned.setInfluence(2.0f);
    CHECK(assigned.influence() == 2.0f);
    CHECK(weight.influence() == 0.25f);
    return 0;
}
