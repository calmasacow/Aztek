// MFnComponent: weights and class identity.

#include <maya/MFnComponent.h>
#include <maya/MWeight.h>

#include <cassert>
#include <string>

int main() {
    MFnComponent fn;
    assert(!fn.hasWeights());
    MWeight weight;
    weight.setInfluence(0.5f);
    weight.setSeam(0.25f);
    assert(weight.influence() == 0.5f && weight.seam() == 0.25f);
    assert(fn.setWeight(0, weight) == MS::kSuccess);
    assert(fn.setWeights(weight) == MS::kSuccess);
    assert(fn.weight(0).influence() == 0.0f);
    assert(std::string(MFnComponent::className()) == "MFnComponent");
    assert(std::string(MWeight::className()) == "MWeight");
    return 0;
}
