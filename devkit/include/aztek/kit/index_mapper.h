// Aztek plug-in kit: the subset-to-full index mapping a deformer sees.
#pragma once
#include "base.h"
#include <vector>

class MIndexMapper {
public:
    using Index = unsigned int;
    static Index InvalidIndex;

    MIndexMapper();
    ~MIndexMapper();
    MIndexMapper(const MIndexMapper& other);
    MIndexMapper(MIndexMapper&& other);
    MIndexMapper& operator=(const MIndexMapper& other);
    MIndexMapper& operator=(MIndexMapper&& other);

    Index fullCount() const;
    Index affectCount() const;
    Index affectToFull(Index affectIndex) const;
    Index fullToAffect(Index fullIndex) const;
    bool isIdentityMap() const;
    MUintArray affectMap() const;

    // The kit's own: makes a mapping for a deformer.
    MIndexMapper(const MUintArray& affectMap, Index fullCount);

private:
    std::vector<Index> affect_;
    Index fullCount_;
};
