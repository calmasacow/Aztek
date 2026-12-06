// Aztek plug-in kit. Metadata associations are an opaque value the kit carries for a node.
#pragma once

namespace adsk {
namespace Data {

class Associations {
public:
    Associations() : empty_(true) {}
    ~Associations() {}
    bool isEmpty() const { return empty_; }

private:
    bool empty_;
};

}  // namespace Data
}  // namespace adsk
