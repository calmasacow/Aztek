// Aztek plug-in kit: MPlug, MDagPath, MSelectionList, MGlobal, over the host's commands and queries.
#include "internal.h"

#include <algorithm>
#include <set>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <sstream>

using namespace az;

static const double kDeg = 180.0 / 3.14159265358979323846;

namespace az {

// Every number in a value, flattened.
std::vector<double> numbers(const Json& v) {
    std::vector<double> out;
    if (v.isArray()) {
        for (size_t i = 0; i < v.size(); ++i) {
            std::vector<double> k = numbers(v[i]);
            out.insert(out.end(), k.begin(), k.end());
        }
    } else if (v.isNumber()) {
        out.push_back(v.num());
    }
    return out;
}

Json args1(const std::string& a) {
    Json j = Json::array();
    j.push(a);
    return j;
}

// The shared pointer behind a spec's parent: specs only hold a raw pointer up.
static std::shared_ptr<AttrSpec> findIn(const std::shared_ptr<AttrSpec>& at, const AttrSpec* s) {
    if (at.get() == s) return at;
    for (size_t j = 0; j < at->children.size(); ++j) {
        std::shared_ptr<AttrSpec> f = findIn(at->children[j], s);
        if (f) return f;
    }
    return std::shared_ptr<AttrSpec>();
}

std::shared_ptr<AttrSpec> sharedOf(const AttrSpec* s) {
    if (!s) return std::shared_ptr<AttrSpec>();
    for (size_t k = 0; k < nodeClasses().size(); ++k) {
        NodeClass* c = nodeClasses()[k];
        for (size_t i = 0; i < c->attrs.size(); ++i) {
            std::shared_ptr<AttrSpec> f = findIn(c->attrs[i], s);
            if (f) return f;
        }
    }
    const char* builtins[] = {"input", "weightList"};
    for (int i = 0; i < 2; ++i)
        if (builtinAttr(builtins[i]).get() == s) return builtinAttr(builtins[i]);
    return std::shared_ptr<AttrSpec>();
}

// A plug-in attribute of a node by its long or short name.
std::shared_ptr<AttrSpec> specNamed(int64_t node, const std::string& name) {
    NodeClass* c = classOfNode(node);
    if (!c) return std::shared_ptr<AttrSpec>();
    // Top-level attributes first, then children at any depth.
    for (size_t i = 0; i < c->attrs.size(); ++i) {
        const std::shared_ptr<AttrSpec>& s = c->attrs[i];
        if (s->name == name || s->shortName == name) return s;
    }
    struct Walk {
        static std::shared_ptr<AttrSpec> in(const std::shared_ptr<AttrSpec>& s, const std::string& name) {
            for (size_t j = 0; j < s->children.size(); ++j) {
                const std::shared_ptr<AttrSpec>& k = s->children[j];
                if (k->name == name || k->shortName == name) return k;
                std::shared_ptr<AttrSpec> f = in(k, name);
                if (f) return f;
            }
            return std::shared_ptr<AttrSpec>();
        }
    };
    for (size_t i = 0; i < c->attrs.size(); ++i) {
        std::shared_ptr<AttrSpec> f = Walk::in(c->attrs[i], name);
        if (f) return f;
    }
    return std::shared_ptr<AttrSpec>();
}

// node.attr, node.attr[3], node.parent[3].child.
MPlug plugNamed(const std::string& full) {
    size_t dot = full.find('.');
    if (dot == std::string::npos) return MPlug();
    int64_t node = nodeNamed(full.substr(0, dot));
    if (node < 0) return MPlug();
    std::string attr = full.substr(dot + 1);
    // a[1].b[2].c[3]: the indices of the parts before the last are the outer ones, the last part's is its own.
    std::vector<int> outer;
    int element = -1;
    size_t start = 0;
    for (;;) {
        size_t next = attr.find('.', start);
        std::string part = attr.substr(start, next == std::string::npos ? std::string::npos : next - start);
        size_t open = part.find('[');
        int index = open == std::string::npos ? -1 : atoi(part.c_str() + open + 1);
        if (next == std::string::npos) {
            element = index;
            attr = open == std::string::npos ? part : part.substr(0, open);
            break;
        }
        if (index >= 0) outer.push_back(index);
        start = next + 1;
    }
    std::shared_ptr<AttrSpec> spec = specNamed(node, attr);
    return MPlug::azMake(node, spec ? spec->name : attr, spec, element, outer);
}

bool isAngleName(const std::string& a) {
    static const char* names[] = {"rotate", "rotateX", "rotateY", "rotateZ", "r", "rx", "ry", "rz", "jointOrient", "jointOrientX", "jointOrientY",
                                  "jointOrientZ", "jo", "jox", "joy", "joz", "rotateAxis", "rotateAxisX", "rotateAxisY", "rotateAxisZ", "ra", "rax", "ray", "raz"};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i)
        if (a == names[i]) return true;
    return false;
}

}  // namespace az

// ---------------------------------------------------------------------------------------------------------------------
// MPlug

MPlug::MPlug() : node_(-1), element_(-1) {}
MPlug::MPlug(const MObject& node, const MObject& attr) : node_(nodeOf(node)), element_(-1) {
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (d && d->attr) {
        spec_ = d->attr;
        attr_ = spec_->name;
    } else if (d && !d->str.empty()) {
        attr_ = d->str;
    }
}
MPlug::MPlug(const MPlug& o) : node_(o.node_), attr_(o.attr_), spec_(o.spec_), element_(o.element_), outer_(o.outer_) {}
MPlug::~MPlug() {}
MPlug& MPlug::operator=(const MPlug& o) {
    node_ = o.node_;
    attr_ = o.attr_;
    spec_ = o.spec_;
    element_ = o.element_;
    outer_ = o.outer_;
    return *this;
}
MPlug MPlug::azMake(int64_t node, const std::string& attr, const std::shared_ptr<AttrSpec>& spec, int element, const std::vector<int>& outer) {
    MPlug p;
    p.node_ = node;
    p.attr_ = attr;
    p.spec_ = spec;
    p.element_ = element;
    p.outer_ = outer;
    return p;
}
bool MPlug::operator==(const MPlug& o) const {
    return node_ == o.node_ && attr_ == o.attr_ && element_ == o.element_ && outer_ == o.outer_;
}
bool MPlug::operator==(const MObject& attr) const {
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (!d || !d->attr) return false;
    if (spec_) return spec_ == d->attr;
    return attr_ == d->attr->name || attr_ == d->attr->shortName;
}
bool MPlug::operator!=(const MPlug& o) const { return !(*this == o); }
bool MPlug::operator!=(const MObject& a) const { return !(*this == a); }

// The array compounds above a plug with their elements, as names: "driverList[0].pose[2]." for long, or short names.
static std::string outerPath(const std::shared_ptr<AttrSpec>& spec, const std::vector<int>& outer, bool useLong) {
    std::string out;
    if (!spec || outer.empty()) return out;
    std::vector<const AttrSpec*> arrays = arrayAncestors(spec.get());
    for (size_t i = 0; i < arrays.size() && i < outer.size(); ++i)
        out += (useLong ? arrays[i]->name : arrays[i]->shortName) + "[" + std::to_string(outer[i]) + "].";
    return out;
}

std::string MPlug::azAttrPath() const {
    std::string out = outerPath(spec_, outer_, true) + attr_;
    if (element_ >= 0) out += "[" + std::to_string(element_) + "]";
    return out;
}
std::string MPlug::azPath() const { return nodePath(node_) + "." + azAttrPath(); }

static Json plugInfo(const MPlug& p, MStatus* st) {
    Json a = Json::object();
    a.set("name", p.azPath());
    return query("plug.info", a, st);
}

static void ok(MStatus* st) { if (st) *st = MS::kSuccess; }

static std::vector<int> elementsOf(const MPlug& p);

// The plugs whose value changed in this session, for getSetAttrCmds(kChanged).
static std::set<std::string>& changedPlugs() {
    static std::set<std::string> paths;
    return paths;
}

bool MPlug::isNull(MStatus* st) const { ok(st); return node_ < 0 || attr_.empty(); }
MObject MPlug::attribute(MStatus* st) const {
    if (spec_) {
        ok(st);
        return attrObject(spec_);
    }
    MStatus s;
    Json info = plugInfo(*this, &s);
    if (st) *st = s;
    if (!s) return MObject();
    std::shared_ptr<AttrSpec> spec = std::make_shared<AttrSpec>();
    int componentIndex = (int)info["component"].integer(-1);
    bool component = componentIndex >= 0;
    spec->name = component && info["children"].size() ? attr_ : info["long"].str();
    const Json& childShort = info["childShort"];
    spec->shortName = component && componentIndex < (int)childShort.size() ? childShort[(size_t)componentIndex].str() : info["short"].str();
    if (spec->shortName.empty()) spec->shortName = spec->name;
    spec->type = component ? "float" : info["type"].str();
    spec->array = component ? false : info["array"].truth();
    spec->keyable = info["keyable"].truth();
    spec->fn = spec->type == "vec3" ? MFn::kAttribute3Double : spec->type == "matrix" ? MFn::kMatrixAttribute : spec->type == "enum" ? MFn::kEnumAttribute
             : spec->type == "string" || spec->type == "mesh" ? MFn::kTypedAttribute : MFn::kNumericAttribute;
    if (isAngleName(spec->name)) spec->unit = "angle";
    return attrObject(spec);
}
MObject MPlug::node(MStatus* st) const { ok(st); return nodeObject(node_); }
MString MPlug::name(MStatus* st) const {
    ok(st);
    if (isNull()) return MString();
    return MString(nodePath(node_) + "." + azAttrPath());
}
MString MPlug::partialName(bool includeNode, bool, bool, bool, bool, bool useLong, MStatus* st) const {
    ok(st);
    std::string a = attr_;
    if (!useLong) {
        // An attribute added without a short name goes by its long one.
        if (spec_) {
            if (!spec_->shortName.empty()) a = spec_->shortName;
        } else {
            Json info = plugInfo(*this, 0);
            if (info["short"].isString() && !info["short"].str().empty() && info["component"].integer(-1) < 0) a = info["short"].str();
        }
    }
    std::string base = outerPath(spec_, outer_, useLong) + a;
    if (element_ >= 0) base += "[" + std::to_string(element_) + "]";
    if (includeNode) {
        Json args = Json::object();
        args.set("id", node_);
        base = query("node.info", args)["name"].str() + "." + base;
    }
    return MString(base);
}
MString MPlug::info(MStatus* st) const { return name(st); }
bool MPlug::isNetworked(MStatus* st) const { ok(st); return false; }
bool MPlug::isArray(MStatus* st) const {
    ok(st);
    if (element_ >= 0) return false;
    if (spec_) return spec_->array;
    return plugInfo(*this, 0)["array"].truth();
}
bool MPlug::isElement(MStatus* st) const { ok(st); return element_ >= 0; }
bool MPlug::isCompound(MStatus* st) const {
    ok(st);
    if (spec_) return spec_->type == "compound" || spec_->type == "vec3";
    Json info = plugInfo(*this, 0);
    return info["children"].size() > 0 && info["component"].integer(-1) < 0;
}
bool MPlug::isChild(MStatus* st) const {
    ok(st);
    if (spec_) return spec_->parent != 0;
    return plugInfo(*this, 0)["component"].integer(-1) >= 0;
}
bool MPlug::isDynamic(MStatus* st) const { ok(st); return !spec_ && plugInfo(*this, 0)["user"].truth(); }
bool MPlug::isKeyable(MStatus* st) const { return spec_ ? (ok(st), spec_->keyable) : plugInfo(*this, st)["keyable"].truth(); }
MStatus MPlug::setKeyable(bool on) {
    MStatus st;
    command("setAttr", args1(azPath()), Json::object().set("keyable", on), &st);
    return st;
}
bool MPlug::isChannelBox(MStatus* st) const {
    Json info = plugInfo(*this, st);
    return info["channelBox"].truth() || info["keyable"].truth();
}
MStatus MPlug::setChannelBox(bool on) {
    MStatus st;
    command("setAttr", args1(azPath()), Json::object().set("channelBox", on), &st);
    return st;
}
bool MPlug::isLocked(MStatus* st) const { return plugInfo(*this, st)["locked"].truth(); }
MStatus MPlug::setLocked(bool on) { MStatus st; command("setAttr", args1(azPath()), Json::object().set("lock", on), &st); return st; }

static Json connections(const MPlug& p) {
    Json a = Json::object();
    a.set("name", p.azPath());
    return query("plug.connections", a);
}
bool MPlug::isConnected(MStatus* st) const {
    ok(st);
    Json c = connections(*this);
    return !c["source"].isNull() || c["dests"].size() > 0;
}
bool MPlug::isSource(MStatus* st) const { ok(st); return connections(*this)["dests"].size() > 0; }
bool MPlug::isDestination(MStatus* st) const { ok(st); return !connections(*this)["source"].isNull(); }
MPlug::FreeToChangeState MPlug::isFreeToChange(bool checkParents, bool checkChildren, MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return kNotFreeToChange;
    }
    ok(st);
    if (isLocked() || isDestination()) return kNotFreeToChange;
    if (checkParents) {
        MStatus status;
        MPlug up = parent(&status);
        while (status && !up.isNull()) {
            if (up.isLocked() || up.isDestination()) return kNotFreeToChange;
            up = up.parent(&status);
        }
    }
    if (checkChildren) {
        if (isArray() && element_ < 0) {
            std::vector<int> ids = elementsOf(*this);
            for (size_t i = 0; i < ids.size(); ++i) {
                MStatus status;
                if (elementByLogicalIndex(ids[i], &status).isFreeToChange(false, true, &status) != kFreeToChange) return kChildrenNotFreeToChange;
            }
        } else {
            unsigned int children = numChildren();
            for (unsigned int i = 0; i < children; ++i) {
                MStatus status;
                MPlug child = this->child(i, &status);
                if (!status || child.isFreeToChange(false, true, &status) != kFreeToChange) return kChildrenNotFreeToChange;
            }
        }
    }
    return kFreeToChange;
}
unsigned int MPlug::logicalIndex(MStatus* st) const {
    if (st) *st = element_ >= 0 ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return element_ >= 0 ? (unsigned int)element_ : 0;
}
MPlug MPlug::array(MStatus* st) const {
    if (element_ < 0) {
        if (st) *st = MS::kFailure;
        return MPlug();
    }
    ok(st);
    return azMake(node_, attr_, spec_, -1, outer_);
}
MPlug MPlug::parent(MStatus* st) const {
    if (spec_ && spec_->parent) {
        ok(st);
        std::shared_ptr<AttrSpec> p = sharedOf(spec_->parent);
        // An array compound's element: the last of the outer elements is its own.
        std::vector<int> outer = outer_;
        int element = -1;
        if (spec_->parent->array && !outer.empty()) {
            element = outer.back();
            outer.pop_back();
        }
        return azMake(node_, spec_->parent->name, p, element, outer);
    }
    if (!spec_) {
        Json info = plugInfo(*this, 0);
        if (info["component"].integer(-1) >= 0) {
            ok(st);
            return azMake(node_, info["long"].str(), std::shared_ptr<AttrSpec>(), -1);
        }
    }
    if (st) *st = MS::kFailure;
    return MPlug();
}
MPlug MPlug::child(unsigned int i, MStatus* st) const {
    if (spec_) {
        if (i >= spec_->children.size()) {
            if (st) *st = MS::kInvalidParameter;
            return MPlug();
        }
        ok(st);
        // A child of an array's element carries that element among its outer ones.
        std::vector<int> outer = outer_;
        if (spec_->array && element_ >= 0) outer.push_back(element_);
        return azMake(node_, spec_->children[i]->name, spec_->children[i], -1, outer);
    }
    Json info = plugInfo(*this, 0);
    const Json& kids = info["children"];
    if (i >= kids.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MPlug();
    }
    ok(st);
    return azMake(node_, kids[i].str(), std::shared_ptr<AttrSpec>(), element_);
}
MPlug MPlug::child(const MObject& attr, MStatus* st) const {
    unsigned int n = numChildren();
    for (unsigned int i = 0; i < n; ++i) {
        MPlug c = child(i);
        if (c == attr) {
            ok(st);
            return c;
        }
    }
    if (st) *st = MS::kInvalidParameter;
    return MPlug();
}
unsigned int MPlug::numChildren(MStatus* st) const {
    ok(st);
    if (spec_) return (unsigned int)spec_->children.size();
    Json info = plugInfo(*this, 0);
    return info["component"].integer(-1) >= 0 ? 0 : (unsigned int)info["children"].size();
}

// The elements of the host attribute behind a spec, each as its indices at every array level.
static std::vector<std::vector<int> > hostElements(int64_t node, const AttrSpec* leaf) {
    std::vector<std::vector<int> > out;
    std::vector<const AttrSpec*> arrays = arrayAncestors(leaf);
    std::string name;
    for (size_t i = 0; i < arrays.size(); ++i) name += arrays[i]->name + ".";
    Json a = Json::object();
    a.set("name", nodePath(node) + "." + name + leaf->name);
    std::vector<double> e = numbers(query("plug.elements", a));
    int levels = arrayDepth(leaf);
    for (size_t k = 0; k < e.size(); ++k) out.push_back(unpackPath((int)e[k], levels));
    return out;
}

// The indices at the level below `outer` that any leaf under a spec has.
static void elementsUnder(int64_t node, const AttrSpec* s, const std::vector<int>& outer, std::set<int>& out) {
    if (s->type == "compound") {
        for (size_t i = 0; i < s->children.size(); ++i) elementsUnder(node, s->children[i].get(), outer, out);
        return;
    }
    std::vector<std::vector<int> > all = hostElements(node, s);
    for (size_t k = 0; k < all.size(); ++k)
        if (all[k].size() > outer.size() && std::equal(outer.begin(), outer.end(), all[k].begin())) out.insert(all[k][outer.size()]);
}

unsigned int MPlug::numConnectedChildren(MStatus* st) const {
    ok(st);
    unsigned int n = 0, kids = numChildren();
    for (unsigned int i = 0; i < kids; ++i)
        if (child(i).isConnected()) ++n;
    return n;
}
MStatus MPlug::setAttribute(MObject& attr) {
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (!d || !d->attr) return MS::kInvalidParameter;
    spec_ = d->attr;
    attr_ = spec_->name;
    element_ = -1;
    outer_.clear();
    return MS::kSuccess;
}

static std::vector<int> elementsOf(const MPlug& p) {
    std::vector<int> out;
    if (p.azSpec() && (p.azSpec()->type == "compound" || arrayDepth(p.azSpec().get()) >= 2)) {
        // An array compound's elements: those of its children; inside arrays, under the plug's outer elements.
        std::set<int> all;
        elementsUnder(p.azNode(), p.azSpec().get(), p.azOuter(), all);
        out.assign(all.begin(), all.end());
        return out;
    }
    Json a = Json::object();
    a.set("name", p.azPath());
    std::vector<double> e = numbers(query("plug.elements", a));
    for (size_t k = 0; k < e.size(); ++k) out.push_back((int)e[k]);
    return out;
}
unsigned int MPlug::numElements(MStatus* st) const { ok(st); return (unsigned int)elementsOf(*this).size(); }
unsigned int MPlug::evaluateNumElements(MStatus* st) const { return numElements(st); }
unsigned int MPlug::numConnectedElements(MStatus* st) const {
    ok(st);
    unsigned int n = 0;
    std::vector<int> ids = elementsOf(*this);
    for (size_t i = 0; i < ids.size(); ++i)
        if (elementByLogicalIndex(ids[i]).isConnected()) ++n;
    return n;
}
unsigned int MPlug::getExistingArrayAttributeIndices(MIntArray& out, MStatus* st) const {
    ok(st);
    out.clear();
    std::vector<int> ids = elementsOf(*this);
    for (size_t i = 0; i < ids.size(); ++i) out.append(ids[i]);
    return out.length();
}
MPlug MPlug::elementByLogicalIndex(unsigned int i, MStatus* st) const {
    ok(st);
    return azMake(node_, attr_, spec_, (int)i, outer_);
}
MPlug MPlug::elementByPhysicalIndex(unsigned int i, MStatus* st) const {
    std::vector<int> ids = elementsOf(*this);
    if (i >= ids.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MPlug();
    }
    return elementByLogicalIndex(ids[i], st);
}
MPlug MPlug::operator[](unsigned int i) const { return elementByPhysicalIndex(i); }
bool MPlug::connectedTo(MPlugArray& out, bool asDst, bool asSrc, MStatus* st) const {
    ok(st);
    out.clear();
    Json c = connections(*this);
    if (asDst && c["source"].isString()) out.append(plugNamed(c["source"].str()));
    if (asSrc)
        for (size_t i = 0; i < c["dests"].size(); ++i) out.append(plugNamed(c["dests"][i].str()));
    return out.length() > 0;
}
MPlug MPlug::source(MStatus* st) const {
    ok(st);
    Json c = connections(*this);
    return c["source"].isString() ? plugNamed(c["source"].str()) : MPlug();
}
MPlug MPlug::sourceWithConversion(MStatus* st) const { return source(st); }
bool MPlug::destinations(MPlugArray& out, MStatus* st) const { return connectedTo(out, false, true, st); }
MStatus MPlug::selectAncestorLogicalIndex(unsigned int i, const MObject& attr) {
    // The level the attribute named is at among the arrays above; the plug's own when it names none of them.
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (spec_ && d && d->attr) {
        std::vector<const AttrSpec*> arrays = arrayAncestors(spec_.get());
        for (size_t k = 0; k < arrays.size(); ++k)
            if (arrays[k] == d->attr.get()) {
                if (outer_.size() <= k) outer_.resize(k + 1, 0);
                outer_[k] = (int)i;
                return MS::kSuccess;
            }
    }
    if (spec_ && spec_->parent && !spec_->array) {
        if (outer_.empty()) outer_.push_back(0);
        outer_.back() = (int)i;
    } else {
        element_ = (int)i;
    }
    return MS::kSuccess;
}

// Values. Inside its own node's compute a plug reads the data block; elsewhere getAttr.

static bool fromBlock(const MPlug& p, MDataHandle& h) {
    BlockImpl* b = currentBlock();
    if (!b || b->node != p.azNode() || !p.azSpec()) return false;
    h.azBlock = b;
    h.azSpec = p.azSpec();
    h.azElement = p.azOwnElement();
    h.azOuter = p.azOuter();
    return true;
}

MDataHandle MPlug::asMDataHandle(MStatus* st) const {
    MDataHandle h;
    ok(st);
    if (fromBlock(*this, h)) return h;
    // Outside a compute: the plug's numbers now, as getAttr gives them.
    h.azSpec = spec_;
    h.azElement = element_;
    h.azOuter = outer_;
    h.azLoose = numbers(command("getAttr", args1(azPath()), Json::object(), st));
    return h;
}

static bool angled(const MPlug& p) {
    if (p.azSpec()) return p.azSpec()->unit == "angle";
    std::string a = p.azAttrPath();
    size_t k = a.find('[');
    return isAngleName(k == std::string::npos ? a : a.substr(0, k));
}

static double plugNumber(const MPlug& p, MStatus* st) {
    MDataHandle h;
    if (fromBlock(p, h)) {
        ok(st);
        return h.asDouble();
    }
    MStatus s;
    Json v = command("getAttr", args1(p.azPath()), Json::object(), &s);
    if (st) *st = s;
    std::vector<double> n = numbers(v);
    double x = n.empty() ? (v.isString() ? v.num() : 0.0) : n[0];
    return angled(p) ? x / kDeg : x;
}

bool MPlug::asBool(MStatus* st) const { return plugNumber(*this, st) != 0; }
char MPlug::asChar(MStatus* st) const { return (char)plugNumber(*this, st); }
short MPlug::asShort(MStatus* st) const { return (short)plugNumber(*this, st); }
int MPlug::asInt(MStatus* st) const { return (int)std::floor(plugNumber(*this, st) + 0.5); }
int64_t MPlug::asInt64(MStatus* st) const { return (int64_t)std::floor(plugNumber(*this, st) + 0.5); }
float MPlug::asFloat(MStatus* st) const { return (float)plugNumber(*this, st); }
double MPlug::asDouble(MStatus* st) const { return plugNumber(*this, st); }
MString MPlug::asString(MStatus* st) const {
    MDataHandle h;
    if (fromBlock(*this, h)) {
        ok(st);
        return h.asString();
    }
    Json v = command("getAttr", args1(azPath()), Json::object(), st);
    return MString(v.isString() ? v.str() : v.isNull() ? std::string() : v.dump());
}
MAngle MPlug::asMAngle(MStatus* st) const { return MAngle(plugNumber(*this, st), MAngle::kRadians); }
MDistance MPlug::asMDistance(MStatus* st) const { return MDistance(plugNumber(*this, st), MDistance::kCentimeters); }
MTime MPlug::asMTime(MStatus* st) const { return MTime(plugNumber(*this, st), MTime::uiUnit()); }
MObject MPlug::asMObject(MStatus* st) const {
    MDataHandle h;
    if (fromBlock(*this, h)) {
        ok(st);
        return h.data();
    }
    MStatus s;
    Json info = plugInfo(*this, &s);
    if (!s) {
        if (st) *st = s;
        return MObject();
    }
    std::string type = info["type"].str();
    if (type == "mesh") {
        char* err = 0;
        AzMesh* m = host->mesh_of_node(node_, &err);
        take(err);
        if (st) *st = m ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
        if (!m) return MObject();
        std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
        d->type = MFn::kMeshData;
        d->mesh = std::make_shared<MeshData>();
        d->mesh->setHandle(m);
        return MObject(d);
    }
    Json v = command("getAttr", args1(azPath()), Json::object(), st);
    const std::string kind = info["arrayData"].str();
    if (!kind.empty()) {
        MFn::Type t = kind == "doubleArray" ? MFn::kDoubleArrayData : kind == "floatArray" ? MFn::kFloatArrayData : kind == "Int32Array" ? MFn::kIntArrayData
                    : kind == "stringArray" ? MFn::kStringArrayData : kind == "pointArray" ? MFn::kPointArrayData : MFn::kVectorArrayData;
        std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
        d->type = t;
        if (t == MFn::kStringArrayData) {
            for (size_t i = 0; i < v.size(); ++i) d->strs.push_back(v[i].text());
        } else {
            d->nums = numbers(v);
        }
        return MObject(d);
    }
    if (type == "matrix") {
        std::vector<double> n = numbers(v);
        MMatrix m;
        if (n.size() == 16)
            for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) m.matrix[r][c] = n[r * 4 + c];
        MFnMatrixData f;
        return f.create(m);
    }
    if (type == "string") {
        MFnStringData f;
        return f.create(MString(v.text()));
    }
    std::vector<double> n = numbers(v);
    MFnNumericData f;
    MObject o = f.create(n.size() >= 3 ? MFnNumericData::k3Double : MFnNumericData::kDouble);
    o.azData()->nums = n;
    return o;
}
MStatus MPlug::getValue(bool& v) const { MStatus st; v = asBool(&st); return st; }
MStatus MPlug::getValue(int& v) const { MStatus st; v = asInt(&st); return st; }
MStatus MPlug::getValue(short& v) const { MStatus st; v = asShort(&st); return st; }
MStatus MPlug::getValue(float& v) const { MStatus st; v = asFloat(&st); return st; }
MStatus MPlug::getValue(double& v) const { MStatus st; v = asDouble(&st); return st; }
MStatus MPlug::getValue(MString& v) const { MStatus st; v = asString(&st); return st; }
MStatus MPlug::getValue(MObject& v) const { MStatus st; v = asMObject(&st); return st; }
MStatus MPlug::getValue(MAngle& v) const { MStatus st; v = asMAngle(&st); return st; }
MStatus MPlug::getValue(MDistance& v) const { MStatus st; v = asMDistance(&st); return st; }
MStatus MPlug::getValue(MTime& v) const { MStatus st; v = asMTime(&st); return st; }

static MStatus setNumber(MPlug& p, double v) {
    MDataHandle h;
    if (fromBlock(p, h)) {
        h.setDouble(v);
        changedPlugs().insert(p.azPath());
        return MS::kSuccess;
    }
    Json a = args1(p.azPath());
    a.push(angled(p) ? v * kDeg : v);
    MStatus st;
    command("setAttr", a, Json::object(), &st);
    if (st) changedPlugs().insert(p.azPath());
    return st;
}
MStatus MPlug::setValue(bool v) { return setNumber(*this, v ? 1 : 0); }
MStatus MPlug::setValue(int v) { return setNumber(*this, v); }
MStatus MPlug::setValue(short v) { return setNumber(*this, v); }
MStatus MPlug::setValue(float v) { return setNumber(*this, v); }
MStatus MPlug::setValue(double v) { return setNumber(*this, v); }
MStatus MPlug::setValue(int64_t v) { return setNumber(*this, (double)v); }
MStatus MPlug::setValue(const MString& v) {
    MDataHandle h;
    if (fromBlock(*this, h)) {
        h.setString(v);
        changedPlugs().insert(azPath());
        return MS::kSuccess;
    }
    Json a = args1(azPath());
    a.push(v.asChar());
    MStatus st;
    command("setAttr", a, Json::object().set("type", "string"), &st);
    if (st) changedPlugs().insert(azPath());
    return st;
}
MStatus MPlug::setValue(const char* v) { return setValue(MString(v)); }
MStatus MPlug::setValue(const MObject& data) {
    MDataHandle h;
    if (fromBlock(*this, h)) return h.set(data);
    const std::shared_ptr<ObjectData>& d = data.azData();
    if (!d) return MS::kInvalidParameter;
    if (d->pxData && d->pxData->data) return setMPxData(d->pxData->data);
    Json a = args1(azPath());
    MStatus st;
    auto mark = [&](const MStatus& status) {
        if (status) changedPlugs().insert(azPath());
    };
    switch (d->type) {
    case MFn::kMatrixData:
        for (size_t i = 0; i < d->nums.size(); ++i) a.push(d->nums[i]);
        command("setAttr", a, Json::object().set("type", "matrix"), &st);
        mark(st);
        return st;
    case MFn::kStringData: return setValue(MString(d->str));
    case MFn::kNumericData:
        for (size_t i = 0; i < d->nums.size(); ++i) a.push(angled(*this) ? d->nums[i] * kDeg : d->nums[i]);
        command("setAttr", a, Json::object(), &st);
        mark(st);
        return st;
    case MFn::kDoubleArrayData:
    case MFn::kFloatArrayData:
    case MFn::kIntArrayData:
    case MFn::kVectorArrayData:
    case MFn::kPointArrayData: {
        // The count first, as a file has it, then the values: x y z for points and vectors.
        const char* kind = d->type == MFn::kDoubleArrayData ? "doubleArray" : d->type == MFn::kFloatArrayData ? "floatArray"
                         : d->type == MFn::kIntArrayData ? "Int32Array" : d->type == MFn::kVectorArrayData ? "vectorArray" : "pointArray";
        size_t per = d->type == MFn::kPointArrayData ? 4 : d->type == MFn::kVectorArrayData ? 3 : 1;
        size_t n = d->nums.size() / per;
        a.push((int64_t)n);
        for (size_t i = 0; i < n; ++i)
            for (size_t k = 0; k < (per == 4 ? 3 : per); ++k) a.push(d->nums[i * per + k]);
        command("setAttr", a, Json::object().set("type", kind), &st);
        mark(st);
        return st;
    }
    case MFn::kStringArrayData:
        a.push((int64_t)d->strs.size());
        for (size_t i = 0; i < d->strs.size(); ++i) a.push(d->strs[i]);
        command("setAttr", a, Json::object().set("type", "stringArray"), &st);
        mark(st);
        return st;
    default: return fail(MStatus::kNotImplemented, "setValue: data of that kind can't be set on a scene plug yet");
    }
}
MStatus MPlug::setValue(const MAngle& v) { return setNumber(*this, angled(*this) ? v.asRadians() : v.asDegrees()); }
MStatus MPlug::setValue(const MDistance& v) { return setNumber(*this, v.asCentimeters()); }
MStatus MPlug::setValue(const MTime& v) { return setNumber(*this, v.as(MTime::uiUnit())); }
MStatus MPlug::setBool(bool v) { return setValue(v); }
MStatus MPlug::setChar(char v) { return setNumber(*this, v); }
MStatus MPlug::setShort(short v) { return setValue(v); }
MStatus MPlug::setInt(int v) { return setValue(v); }
MStatus MPlug::setInt64(int64_t v) { return setNumber(*this, (double)v); }
MStatus MPlug::setFloat(float v) { return setValue(v); }
MStatus MPlug::setDouble(double v) { return setValue(v); }
MStatus MPlug::setString(const MString& v) { return setValue(v); }
MStatus MPlug::setMObject(const MObject& v) { return setValue(v); }
MStatus MPlug::setMAngle(const MAngle& v) { return setValue(v); }
MStatus MPlug::setMDistance(const MDistance& v) { return setValue(v); }
MStatus MPlug::setMTime(const MTime& v) { return setValue(v); }

// ---------------------------------------------------------------------------------------------------------------------
// MDagPath

static Json nodeInfo(int64_t id, MStatus* st = 0) {
    Json a = Json::object();
    a.set("id", id);
    Json info = query("node.info", a, st);
    if (st && *st && !info.isObject()) *st = fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object does not exist");
    return info;
}

static bool isShapeNode(int64_t id) {
    Json info = nodeInfo(id);
    const Json& chain = info["chain"];
    for (size_t i = 0; i < chain.size(); ++i)
        if (chain[i].str() == "shape") return true;
    return false;
}

static MMatrix matrixFrom(const Json& v) {
    MMatrix m;
    std::vector<double> n = numbers(v);
    if (n.size() == 16)
        for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) m.matrix[r][c] = n[r * 4 + c];
    return m;
}

static Json dagMatrices(int64_t id, MStatus* st) {
    Json a = Json::object();
    a.set("id", id);
    return query("dag.matrices", a, st);
}

MDagPath::MDagPath() : node_(-1) {}
MDagPath::MDagPath(const MDagPath& o) : node_(o.node_) {}
MDagPath::~MDagPath() {}
MDagPath& MDagPath::operator=(const MDagPath& o) { node_ = o.node_; return *this; }
bool MDagPath::operator==(const MDagPath& o) const { return node_ == o.node_; }
bool MDagPath::operator!=(const MDagPath& o) const { return node_ != o.node_; }
MDagPath MDagPath::azOf(int64_t node) {
    MDagPath p;
    p.node_ = node;
    return p;
}
MStatus MDagPath::getAPathTo(const MObject& node, MDagPath& path) {
    int64_t id = nodeOf(node);
    if (id < 0 || !nodeInfo(id)["dag"].truth()) return fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object is not a DAG node");
    path.node_ = id;
    return MS::kSuccess;
}
MStatus MDagPath::getAllPathsTo(const MObject& node, MDagPathArray& paths) {
    MDagPath p;
    MStatus st = getAPathTo(node, p);
    paths.clear();
    if (st) paths.append(p);
    return st;
}
bool MDagPath::isValid(MStatus* st) const {
    ok(st);
    if (node_ < 0) return false;
    Json a = Json::object();
    a.set("id", node_);
    return query("node.exists", a).truth();
}
bool MDagPath::hasFn(MFn::Type t, MStatus* st) const { ok(st); return node_ >= 0 && nodeHasFn(node_, t); }
MFn::Type MDagPath::apiType(MStatus* st) const { ok(st); return node_ >= 0 ? fnOfNode(node_) : MFn::kInvalid; }
MObject MDagPath::node(MStatus* st) const {
    if (st) *st = node_ >= 0 ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return nodeObject(node_);
}
MObject MDagPath::transform(MStatus* st) const {
    if (node_ < 0) {
        if (st) *st = MS::kFailure;
        return MObject();
    }
    ok(st);
    if (isShapeNode(node_)) return nodeObject(nodeInfo(node_)["parent"].integer(-1));
    return nodeObject(node_);
}
unsigned int MDagPath::length(MStatus* st) const {
    ok(st);
    std::string full = fullPathName().asChar();
    unsigned int n = 0;
    for (size_t i = 0; i < full.size(); ++i) if (full[i] == '|') ++n;
    return n;
}
MStatus MDagPath::push(const MObject& child) {
    int64_t c = nodeOf(child);
    if (c < 0) return MS::kInvalidParameter;
    node_ = c;
    return MS::kSuccess;
}
MStatus MDagPath::pop(unsigned int levels) {
    for (unsigned int i = 0; i < levels; ++i) {
        int64_t p = nodeInfo(node_)["parent"].integer(-1);
        if (p <= 0 && p != 0) return MS::kFailure;
        node_ = p;
    }
    return MS::kSuccess;
}
unsigned int MDagPath::childCount(MStatus* st) const { ok(st); return (unsigned int)nodeInfo(node_)["children"].size(); }
MObject MDagPath::child(unsigned int i, MStatus* st) const {
    Json kids = nodeInfo(node_)["children"];
    if (i >= kids.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    ok(st);
    return nodeObject(kids[i].integer());
}
static std::vector<int64_t> shapesBelow(int64_t id) {
    std::vector<int64_t> out;
    Json kids = nodeInfo(id)["children"];
    for (size_t i = 0; i < kids.size(); ++i) {
        int64_t k = kids[i].integer();
        if (isShapeNode(k) && !nodeInfo(k)["intermediate"].truth()) out.push_back(k);
    }
    return out;
}
MStatus MDagPath::extendToShape() {
    if (isShapeNode(node_)) return MS::kSuccess;
    std::vector<int64_t> s = shapesBelow(node_);
    if (s.size() != 1) return fail(MStatus::kFailure, "(kFailure): no single shape below " + nodePath(node_));
    node_ = s[0];
    return MS::kSuccess;
}
MStatus MDagPath::extendToShapeDirectlyBelow(unsigned int i) {
    std::vector<int64_t> s = shapesBelow(node_);
    if (i >= s.size()) return MS::kInvalidParameter;
    node_ = s[i];
    return MS::kSuccess;
}
MStatus MDagPath::numberOfShapesDirectlyBelow(unsigned int& n) const {
    n = (unsigned int)shapesBelow(node_).size();
    return MS::kSuccess;
}
unsigned int MDagPath::instanceNumber(MStatus* st) const { ok(st); return 0; }
bool MDagPath::isInstanced(MStatus* st) const { ok(st); return false; }
MMatrix MDagPath::inclusiveMatrix(MStatus* st) const { return matrixFrom(dagMatrices(node_, st)["world"]); }
MMatrix MDagPath::exclusiveMatrix(MStatus* st) const { return matrixFrom(dagMatrices(node_, st)["parent"]); }
MMatrix MDagPath::inclusiveMatrixInverse(MStatus* st) const { return inclusiveMatrix(st).inverse(); }
MMatrix MDagPath::exclusiveMatrixInverse(MStatus* st) const { return exclusiveMatrix(st).inverse(); }
MString MDagPath::fullPathName(MStatus* st) const { return MString(nodeInfo(node_, st)["full"].str()); }
MString MDagPath::partialPathName(MStatus* st) const { return MString(nodeInfo(node_, st)["path"].str()); }
bool MDagPath::isVisible(MStatus* st) const {
    MStatus s;
    Json v = command("getAttr", args1(nodePath(node_) + ".visibility"), Json::object(), &s);
    if (st) *st = s;
    return v.truth();
}
MStatus MDagPath::set(const MDagPath& src) { node_ = src.node_; return MS::kSuccess; }

namespace {
void leavesBelow(const MDagPath& path, MDagPathArray& out, int depth) {
    if (depth > 1024) return;
    MStatus s;
    unsigned int n = path.childCount(&s);
    for (unsigned int i = 0; i < n; ++i) {
        MObject child = path.child(i, &s);
        if (!s) continue;
        MDagPath below = path;
        if (below.push(child) != MS::kSuccess) continue;
        if (below.hasFn(MFn::kTransform))
            leavesBelow(below, out, depth + 1);
        else
            out.append(below);
    }
}
bool attrBool(const std::string& path, bool fallback) {
    MStatus s;
    Json v = command("getAttr", args1(path), Json::object(), &s);
    return s ? v.truth() : fallback;
}
int attrInt(const std::string& path, int fallback) {
    MStatus s;
    Json v = command("getAttr", args1(path), Json::object(), &s);
    return s ? v.integer(fallback) : fallback;
}
}  // namespace

MStatus MDagPath::getAllPathsBelow(MDagPathArray& pathArray) {
    pathArray.clear();
    if (node_ < 0 || !isValid()) return MS::kInvalidParameter;
    leavesBelow(*this, pathArray, 0);
    return MS::kSuccess;
}
unsigned int MDagPath::pathCount(MStatus* st) const {
    if (node_ < 0) {
        if (st) *st = MS::kFailure;
        return 0;
    }
    if (st) *st = MS::kSuccess;
    return 1;
}
MStatus MDagPath::getPath(MDagPath& path, unsigned int i) const {
    if (node_ < 0) return MS::kFailure;
    if (i != 0) return MS::kInvalidParameter;
    path = *this;
    return MS::kSuccess;
}
bool MDagPath::isTemplated(MStatus* st) const {
    if (node_ < 0) {
        if (st) *st = MS::kFailure;
        return false;
    }
    if (st) *st = MS::kSuccess;
    return attrBool(nodePath(node_) + ".template", false);
}
MDAGDrawOverrideInfo MDagPath::getDrawOverrideInfo() const {
    MDAGDrawOverrideInfo info;
    if (node_ < 0) return info;
    std::string p = nodePath(node_);
    info.fOverrideEnabled = attrBool(p + ".overrideEnabled", false);
    int display = attrInt(p + ".overrideDisplayType", 0);
    info.fDisplayType = display == 1 ? MDAGDrawOverrideInfo::kDisplayTypeReference
                       : display == 2 ? MDAGDrawOverrideInfo::kDisplayTypeTemplate
                                      : MDAGDrawOverrideInfo::kDisplayTypeNormal;
    info.fLOD = attrInt(p + ".overrideLevelOfDetail", 0) == 1 ? MDAGDrawOverrideInfo::kLODBoundingBox
                                                              : MDAGDrawOverrideInfo::kLODFull;
    info.fEnableShading = attrBool(p + ".overrideShading", true);
    info.fEnableTexturing = attrBool(p + ".overrideTexturing", true);
    info.fEnableVisible = attrBool(p + ".overrideVisible", true);
    info.fPlaybackVisible = attrBool(p + ".overridePlayback", true);
    return info;
}
MStatus MDagPath::matchTransform(const MDagPath& source, const MDagPath& target, const MDagPath& relative,
                                 MTransformationMatrix& transformationMatrix, bool /*preserveOffsetParentMatrix*/,
                                 bool preservePivot, bool /*preservePivotOffset*/) {
    if (!source.isValid() || !target.isValid()) return MS::kFailure;
    MStatus s;
    MMatrix parent = relative.isValid() ? relative.inclusiveMatrixInverse(&s) : source.exclusiveMatrixInverse(&s);
    if (!s) return MS::kFailure;
    transformationMatrix = MTransformationMatrix(parent * target.inclusiveMatrix(&s));
    if (!s) return MS::kFailure;
    if (!preservePivot) {
        transformationMatrix.setRotatePivot(MPoint(0, 0, 0), MSpace::kTransform, false);
        transformationMatrix.setScalePivot(MPoint(0, 0, 0), MSpace::kTransform, false);
    }
    return MS::kSuccess;
}

// ---------------------------------------------------------------------------------------------------------------------
// Components from their strings

namespace az {

// pCube1.vtx[0:3] -> the node part, its kind and its ids.
bool parseComponent(const std::string& s, std::string& node, MObject& comp) {
    size_t dot = s.rfind('.');
    if (dot == std::string::npos) return false;
    std::string rest = s.substr(dot + 1);
    size_t open = rest.find('[');
    if (open == std::string::npos) return false;
    std::string kind = rest.substr(0, open);
    MFn::Type t = kind == "vtx" ? MFn::kMeshVertComponent : kind == "e" ? MFn::kMeshEdgeComponent : kind == "f" ? MFn::kMeshPolygonComponent
                : kind == "map" ? MFn::kMeshMapComponent : kind == "cv" ? MFn::kCurveCVComponent : kind == "ep" ? MFn::kCurveEPComponent : MFn::kInvalid;
    if (t == MFn::kInvalid) return false;
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = t;
    node = s.substr(0, dot);
    std::string inner = rest.substr(open + 1, rest.find(']') - open - 1);
    if (inner == "*") {
        d->complete = true;
    } else {
        size_t colon = inner.find(':');
        int a = atoi(inner.c_str());
        int b = colon == std::string::npos ? a : atoi(inner.c_str() + colon + 1);
        for (int i = a; i <= b; ++i) d->ids.push_back(i);
    }
    d->str = node;
    comp = MObject(d);
    return true;
}

std::string componentStrings(const std::string& node, const MObject& comp, std::vector<std::string>& out) {
    const std::shared_ptr<ObjectData>& d = comp.azData();
    if (!d) return std::string();
    const char* kind = d->type == MFn::kMeshVertComponent ? "vtx" : d->type == MFn::kMeshEdgeComponent ? "e" : d->type == MFn::kMeshPolygonComponent ? "f"
                     : d->type == MFn::kMeshMapComponent ? "map" : d->type == MFn::kCurveCVComponent ? "cv" : d->type == MFn::kCurveEPComponent ? "ep" : "vtx";
    if (d->complete) {
        out.push_back(node + "." + kind + "[*]");
        return kind;
    }
    for (size_t i = 0; i < d->ids.size();) {
        size_t j = i;
        while (j + 1 < d->ids.size() && d->ids[j + 1] == d->ids[j] + 1) ++j;
        std::string r = std::to_string(d->ids[i]);
        if (j > i) r += ":" + std::to_string(d->ids[j]);
        out.push_back(node + "." + kind + "[" + r + "]");
        i = j + 1;
    }
    return kind;
}

}  // namespace az

// ---------------------------------------------------------------------------------------------------------------------
// MSelectionList

MSelectionList::MSelectionList() {}
MSelectionList::MSelectionList(const MSelectionList& o) : items_(o.items_), comps_(o.comps_) {}
MSelectionList::~MSelectionList() {}
MSelectionList& MSelectionList::operator=(const MSelectionList& o) {
    items_ = o.items_;
    comps_ = o.comps_;
    return *this;
}
void MSelectionList::azAdd(const std::string& name, const MObject& comp) {
    for (size_t i = 0; i < items_.size(); ++i)
        if (items_[i] == name && comps_[i].isNull() && comp.isNull()) return;
    items_.push_back(name);
    comps_.push_back(comp);
}
MStatus MSelectionList::clear() {
    items_.clear();
    comps_.clear();
    return MS::kSuccess;
}
bool MSelectionList::isEmpty(MStatus* st) const { ok(st); return items_.empty(); }
unsigned int MSelectionList::length(MStatus* st) const { ok(st); return (unsigned int)items_.size(); }

static void addName(MSelectionList& l, const std::string& name) {
    std::string node;
    MObject comp;
    if (parseComponent(name, node, comp)) l.azAdd(node, comp);
    else l.azAdd(name, MObject());
}

MStatus MSelectionList::add(const MString& pattern, bool) {
    std::string p = pattern.asChar();
    MStatus st;
    Json names = command("ls", args1(p), Json::object(), &st);
    if (st && names.size()) {
        for (size_t i = 0; i < names.size(); ++i) addName(*this, names[i].str());
        return MS::kSuccess;
    }
    // A plug: node.attr.
    if (p.find('.') != std::string::npos && !plugNamed(p).isNull()) {
        MStatus s;
        Json a = Json::object();
        a.set("name", p);
        query("plug.info", a, &s);
        if (s) {
            azAdd(p, MObject());
            return MS::kSuccess;
        }
    }
    return fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object " + p + " is invalid");
}
MStatus MSelectionList::add(const MObject& o, bool) {
    int64_t id = nodeOf(o);
    if (id < 0) return MS::kInvalidParameter;
    Json info = nodeInfo(id);
    azAdd(info["dag"].truth() ? info["full"].str() : info["name"].str(), MObject());
    return MS::kSuccess;
}
MStatus MSelectionList::add(const MDagPath& path, const MObject& comp, bool) {
    if (path.azNode() < 0) return MS::kInvalidParameter;
    azAdd(path.fullPathName().asChar(), comp);
    return MS::kSuccess;
}
MStatus MSelectionList::add(const MPlug& plug, bool) {
    if (plug.isNull()) return MS::kInvalidParameter;
    azAdd(plug.azPath(), MObject());
    return MS::kSuccess;
}
MStatus MSelectionList::remove(unsigned int i) {
    if (i >= items_.size()) return MS::kInvalidParameter;
    items_.erase(items_.begin() + i);
    comps_.erase(comps_.begin() + i);
    return MS::kSuccess;
}
MStatus MSelectionList::merge(const MSelectionList& o, MergeStrategy how) {
    for (size_t i = 0; i < o.items_.size(); ++i) {
        size_t k = 0;
        while (k < items_.size() && !(items_[k] == o.items_[i] && comps_[k] == o.comps_[i])) ++k;
        bool have = k < items_.size();
        if (how == kRemoveFromList || (how == kXORWithList && have)) {
            if (have) remove((unsigned int)k);
        } else if (!have) {
            azAdd(o.items_[i], o.comps_[i]);
        }
    }
    return MS::kSuccess;
}
MStatus MSelectionList::toggle(const MDagPath& path, const MObject& comp) {
    MSelectionList one;
    one.add(path, comp);
    return merge(one, kXORWithList);
}
bool MSelectionList::hasItem(const MDagPath& path, const MObject&, MStatus* st) const {
    ok(st);
    std::string full = path.fullPathName().asChar();
    for (size_t i = 0; i < items_.size(); ++i)
        if (nodeNamed(items_[i]) == path.azNode() || items_[i] == full) return true;
    return false;
}
bool MSelectionList::hasItem(const MObject& o, MStatus* st) const {
    ok(st);
    int64_t id = nodeOf(o);
    for (size_t i = 0; i < items_.size(); ++i)
        if (nodeNamed(items_[i]) == id) return true;
    return false;
}

static std::string nodePart(const std::string& item) {
    size_t dot = item.find('.');
    return dot == std::string::npos ? item : item.substr(0, dot);
}

MStatus MSelectionList::getDependNode(unsigned int i, MObject& out) const {
    if (i >= items_.size()) return MS::kInvalidParameter;
    int64_t id = nodeNamed(nodePart(items_[i]));
    if (id < 0) return fail(MStatus::kInvalidParameter, "(kInvalidParameter): " + items_[i] + " no longer exists");
    out = nodeObject(id);
    return MS::kSuccess;
}
MStatus MSelectionList::getDagPath(unsigned int i, MDagPath& out, MObject& comp) const {
    if (i >= items_.size()) return MS::kInvalidParameter;
    MObject node;
    MStatus st = getDependNode(i, node);
    if (!st) return st;
    st = MDagPath::getAPathTo(node, out);
    comp = comps_[i];
    return st;
}
MStatus MSelectionList::getDagPath(unsigned int i, MDagPath& out) const {
    MObject comp;
    return getDagPath(i, out, comp);
}
MStatus MSelectionList::getPlug(unsigned int i, MPlug& out) const {
    if (i >= items_.size()) return MS::kInvalidParameter;
    out = plugNamed(items_[i]);
    return out.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MStatus MSelectionList::getPlug(unsigned int i, bool, MPlug& out) const { return getPlug(i, out); }
MStatus MSelectionList::add(const MUuid& uuid, bool) {
    if (!uuid.valid()) return MS::kInvalidParameter;
    MString name;
    MStatus st;
    Json found = command("ls", args1(uuid.asString().asChar()), Json::object(), &st);
    if (!st || found.size() == 0) return MS::kInvalidParameter;
    name = MString(found[(size_t)0].str());
    addName(*this, name.asChar());
    return MS::kSuccess;
}
MStatus MSelectionList::replace(unsigned int i, const MObject& item) {
    if (i >= items_.size()) return MS::kInvalidParameter;
    int64_t id = nodeOf(item);
    if (id < 0) return MS::kInvalidParameter;
    Json info = nodeInfo(id);
    items_[i] = info["dag"].truth() ? info["full"].str() : info["name"].str();
    comps_[i] = MObject();
    return MS::kSuccess;
}
MStatus MSelectionList::replace(unsigned int i, const MDagPath& item, const MObject& component) {
    if (i >= items_.size() || item.azNode() < 0) return MS::kInvalidParameter;
    items_[i] = item.fullPathName().asChar();
    comps_[i] = component;
    return MS::kSuccess;
}
MStatus MSelectionList::replace(unsigned int i, const MPlug& plug) {
    if (i >= items_.size() || plug.isNull()) return MS::kInvalidParameter;
    items_[i] = plug.azPath();
    comps_[i] = MObject();
    return MS::kSuccess;
}
bool MSelectionList::hasItem(const MPlug& plug, MStatus* st) const {
    ok(st);
    if (plug.isNull()) return false;
    const std::string path = plug.azPath();
    for (size_t i = 0; i < items_.size(); ++i)
        if (items_[i] == path) return true;
    return false;
}
bool MSelectionList::hasItemPartly(const MDagPath& path, const MObject& component, MStatus* st) const {
    ok(st);
    if (path.azNode() < 0) return false;
    const std::string full = path.fullPathName().asChar();
    const std::shared_ptr<ObjectData>& want = component.azData();
    for (size_t i = 0; i < items_.size(); ++i) {
        if (items_[i] != full && nodeNamed(nodePart(items_[i])) != path.azNode()) continue;
        if (comps_[i].isNull() || component.isNull() || comps_[i] == component) return true;
        const std::shared_ptr<ObjectData>& have = comps_[i].azData();
        if (!want || !have) continue;
        for (size_t a = 0; a < want->ids.size(); ++a)
            for (size_t b = 0; b < have->ids.size(); ++b)
                if (want->ids[a] == have->ids[b]) return true;
    }
    return false;
}
MStatus MSelectionList::merge(const MDagPath& path, const MObject& component, MergeStrategy strategy) {
    MSelectionList one;
    MStatus st = one.add(path, component);
    if (!st) return st;
    return merge(one, strategy);
}
MStatus MSelectionList::intersect(const MSelectionList& other, bool expandToLeaves) {
    std::vector<std::string> items;
    std::vector<MObject> comps;
    for (size_t i = 0; i < items_.size(); ++i) {
        bool whole = false;
        for (size_t k = 0; k < other.items_.size(); ++k)
            if (items_[i] == other.items_[k] && comps_[i] == other.comps_[k]) { whole = true; break; }
        if (whole) {
            items.push_back(items_[i]);
            comps.push_back(comps_[i]);
            continue;
        }
        if (!expandToLeaves || !comps_[i].isNull()) continue;
        const std::string node = nodePart(items_[i]);
        for (size_t k = 0; k < other.items_.size(); ++k) {
            if (other.comps_[k].isNull() || nodePart(other.items_[k]) != node) continue;
            items.push_back(other.items_[k]);
            comps.push_back(other.comps_[k]);
        }
    }
    items_.swap(items);
    comps_.swap(comps);
    return MS::kSuccess;
}
MStatus MSelectionList::getSelectionStrings(MStringArray& out) const {
    out.clear();
    for (unsigned int i = 0; i < items_.size(); ++i) {
        MStringArray one;
        getSelectionStrings(i, one);
        for (unsigned int k = 0; k < one.length(); ++k) out.append(one[k]);
    }
    return MS::kSuccess;
}
MStatus MSelectionList::getSelectionStrings(unsigned int i, MStringArray& out) const {
    out.clear();
    if (i >= items_.size()) return MS::kInvalidParameter;
    if (comps_[i].isNull()) {
        out.append(MString(items_[i]));
        return MS::kSuccess;
    }
    std::vector<std::string> s;
    componentStrings(items_[i], comps_[i], s);
    for (size_t k = 0; k < s.size(); ++k) out.append(MString(s[k]));
    return MS::kSuccess;
}

// ---------------------------------------------------------------------------------------------------------------------
// MGlobal

MStatus MGlobal::executeCommand(const MString& c, bool, bool undoEnabled) {
    MStatus st;
    mel(c.asChar(), &st, undoEnabled);
    if (!st) displayError(st.errorString());
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, int& r, bool, bool undoEnabled) {
    MStatus st;
    Json v = mel(c.asChar(), &st, undoEnabled);
    std::vector<double> n = numbers(v);
    r = n.empty() ? (int)v.num() : (int)n[0];
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, double& r, bool, bool undoEnabled) {
    MStatus st;
    Json v = mel(c.asChar(), &st, undoEnabled);
    std::vector<double> n = numbers(v);
    r = n.empty() ? v.num() : n[0];
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, MString& r, bool, bool undoEnabled) {
    MStatus st;
    Json v = mel(c.asChar(), &st, undoEnabled);
    r = MString(v.isArray() && v.size() ? v[(size_t)0].text() : v.isNull() ? std::string() : v.text());
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, MIntArray& r, bool, bool undoEnabled) {
    MStatus st;
    std::vector<double> n = numbers(mel(c.asChar(), &st, undoEnabled));
    r.clear();
    for (size_t i = 0; i < n.size(); ++i) r.append((int)n[i]);
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, MDoubleArray& r, bool, bool undoEnabled) {
    MStatus st;
    std::vector<double> n = numbers(mel(c.asChar(), &st, undoEnabled));
    r.clear();
    for (size_t i = 0; i < n.size(); ++i) r.append(n[i]);
    return st;
}
MStatus MGlobal::executeCommand(const MString& c, MStringArray& r, bool, bool undoEnabled) {
    MStatus st;
    Json v = mel(c.asChar(), &st, undoEnabled);
    r.clear();
    if (v.isArray())
        for (size_t i = 0; i < v.size(); ++i) r.append(MString(v[i].text()));
    else if (!v.isNull())
        r.append(MString(v.text()));
    return st;
}
MString MGlobal::executeCommandStringResult(const MString& c, bool d, bool u, MStatus* st) {
    MString r;
    MStatus s = executeCommand(c, r, d, u);
    if (st) *st = s;
    return r;
}
MStatus MGlobal::executeCommandOnIdle(const MString& c, bool) {
    MStatus st;
    command("evalDeferred", args1(c.asChar()), Json::object(), &st);
    return st;
}
MStatus MGlobal::executePythonCommand(const MString& c, bool, bool undoEnabled) {
    MStatus st;
    python(c.asChar(), &st, undoEnabled);
    return st;
}
MStatus MGlobal::executePythonCommand(const MString& c, int& r, bool, bool undoEnabled) {
    MStatus st;
    r = (int)python(c.asChar(), &st, undoEnabled).num();
    return st;
}
MStatus MGlobal::executePythonCommand(const MString& c, double& r, bool, bool undoEnabled) {
    MStatus st;
    r = python(c.asChar(), &st, undoEnabled).num();
    return st;
}
MStatus MGlobal::executePythonCommand(const MString& c, MString& r, bool, bool undoEnabled) {
    MStatus st;
    Json v = python(c.asChar(), &st, undoEnabled);
    r = MString(v.isNull() ? std::string() : v.text());
    return st;
}
MString MGlobal::executePythonCommandStringResult(const MString& c, bool d, bool u, MStatus* st) {
    MString r;
    MStatus s = executePythonCommand(c, r, d, u);
    if (st) *st = s;
    return r;
}
MStatus MGlobal::executePythonCommandOnIdle(const MString& c, bool) {
    MStatus st;
    command("evalDeferred", args1("python(" + quoted(c.asChar()) + ")"), Json::object(), &st);
    return st;
}
MStatus MGlobal::sourceFile(const MString& f) {
    MStatus st;
    mel("source " + quoted(f.asChar()), &st);
    return st;
}
void MGlobal::displayInfo(const MString& t) { az::log(t.asChar(), 0); }
void MGlobal::displayWarning(const MString& t) { az::log(std::string("// Warning: ") + t.asChar() + " //", 4); }
void MGlobal::displayError(const MString& t) { az::log(std::string("// Error: ") + t.asChar() + " //", 2); }
MStatus MGlobal::getActiveSelectionList(MSelectionList& out, bool) {
    out.clear();
    MStatus st;
    Json names = command("ls", Json::array(), Json::object().set("selection", true), &st);
    for (size_t i = 0; i < names.size(); ++i) addName(out, names[i].str());
    return st;
}
MStatus MGlobal::setActiveSelectionList(const MSelectionList& l, ListAdjustment how) {
    MStringArray names;
    l.getSelectionStrings(names);
    Json a = Json::array();
    for (unsigned int i = 0; i < names.length(); ++i) a.push(names[i]);
    Json f = Json::object();
    switch (how) {
    case kReplaceList:
        if (a.size() == 0) f.set("clear", true);
        else f.set("replace", true);
        break;
    case kXORWithList: f.set("toggle", true); break;
    case kRemoveFromList: f.set("deselect", true); break;
    default: f.set("add", true); break;
    }
    MStatus st;
    command("select", a, f, &st);
    return st;
}
MStatus MGlobal::getSelectionListByName(const MString& name, MSelectionList& out) {
    out.clear();
    return out.add(name);
}
MStatus MGlobal::selectByName(const MString& name, ListAdjustment how) {
    MSelectionList l;
    MStatus st = l.add(name);
    return st ? setActiveSelectionList(l, how) : st;
}
MStatus MGlobal::select(const MObject& o, ListAdjustment how) {
    MSelectionList l;
    MStatus st = l.add(o);
    return st ? setActiveSelectionList(l, how) : st;
}
MStatus MGlobal::select(const MDagPath& p, const MObject& c, ListAdjustment how) {
    MSelectionList l;
    MStatus st = l.add(p, c);
    return st ? setActiveSelectionList(l, how) : st;
}
MStatus MGlobal::clearSelectionList() {
    MStatus st;
    command("select", Json::array(), Json::object().set("clear", true), &st);
    return st;
}
MStatus MGlobal::getLiveList(MSelectionList& out) { out.clear(); return MS::kSuccess; }
MGlobal::MMayaState MGlobal::mayaState(MStatus* st) {
    ok(st);
    // Batch when Aztek runs without its window (--batch), as the reference's mayabatch does.
    MStatus s;
    Json b = command("about", Json::array(), Json::object().set("batch", true), &s);
    return s && b.truth() ? kBatch : kInteractive;
}
int MGlobal::apiVersion() { return MAYA_API_VERSION; }
MString MGlobal::mayaVersion() { return MString("2024"); }
MString MGlobal::getAbsolutePathToResources() {
    return MString(query("app.resourcesDir", Json::object()).str());
}
bool MGlobal::isDefaultLanguage() {
    return getUILanguage() == "en_US";
}
MString MGlobal::getUILanguage() {
    return MString(command("about", Json::array(), Json::object().set("uiLanguage", true)).str());
}
MString MGlobal::mayaName() { return MString("Aztek"); }
static Json optionVar(const MString& name, bool* exists) {
    MStatus st;
    Json e = command("optionVar", Json::array(), Json::object().set("exists", name.asChar()), &st);
    if (exists) *exists = e.truth();
    if (!e.truth()) return Json();
    return command("optionVar", Json::array(), Json::object().set("query", name.asChar()), &st);
}
bool MGlobal::optionVarIntValue(const MString& n, bool* e) { return optionVar(n, e).num() != 0; }
double MGlobal::optionVarDoubleValue(const MString& n, bool* e) { return optionVar(n, e).num(); }
MString MGlobal::optionVarStringValue(const MString& n, bool* e) { Json v = optionVar(n, e); return MString(v.isNull() ? std::string() : v.text()); }
bool MGlobal::setOptionVarValue(const MString& n, int v) {
    MStatus st;
    Json p = Json::array();
    p.push(n).push(v);
    command("optionVar", Json::array(), Json::object().set("intValue", p), &st);
    return st;
}
bool MGlobal::setOptionVarValue(const MString& n, double v) {
    MStatus st;
    Json p = Json::array();
    p.push(n).push(v);
    command("optionVar", Json::array(), Json::object().set("floatValue", p), &st);
    return st;
}
bool MGlobal::setOptionVarValue(const MString& n, const MString& v) {
    MStatus st;
    Json p = Json::array();
    p.push(n).push(v);
    command("optionVar", Json::array(), Json::object().set("stringValue", p), &st);
    return st;
}
MStatus MGlobal::viewFrame(const MTime& t) { return viewFrame(t.as(MTime::uiUnit())); }
MStatus MGlobal::viewFrame(double f) {
    MStatus st;
    Json a = Json::array();
    a.push(f);
    command("currentTime", a, Json::object(), &st);
    return st;
}
bool MGlobal::isUndoing() { return false; }
bool MGlobal::isRedoing() { return false; }
MGlobal::MSelectionMode MGlobal::selectionMode(MStatus* st) { ok(st); return kSelectObjectMode; }
MStatus MGlobal::setSelectionMode(MSelectionMode m) {
    MStatus st;
    command("selectMode", Json::array(), Json::object().set(m == kSelectComponentMode ? "component" : "object", true), &st);
    return st;
}

// ---------------------------------------------------------------------------------------------------------------------
// MGlobal: version, selection, model and error-log surface

bool MGlobal::isCustomVersion() { return false; }
MString MGlobal::customVersionString() { return MString(); }
int MGlobal::customVersionMajor() { return 0; }
int MGlobal::customVersionMinor() { return 0; }
MString MGlobal::customVersionClient() { return MString(); }
int MGlobal::customVersion() { return 0; }
bool MGlobal::isInCrashHandler() { return false; }
MStatus MGlobal::getFunctionSetList(MObject, MStringArray& array) {
    array.clear();
    return MS::kSuccess;
}
MStatus MGlobal::getAssociatedSets(const MSelectionList&, MObjectArray& setArray) {
    setArray.clear();
    return MS::kSuccess;
}
MStatus MGlobal::getRichSelection(MRichSelection& dest, bool defaultToActiveSelection) {
    if (!defaultToActiveSelection) {
        dest.clear();
        return MS::kSuccess;
    }
    MSelectionList active;
    MStatus st = getActiveSelectionList(active);
    if (!st) return st;
    return dest.setSelection(active);
}
MStatus MGlobal::setRichSelection(const MRichSelection& src) { return setActiveSelectionList(src.selection()); }
static MSelectionList& hiliteList() {
    static MSelectionList list;
    return list;
}
MStatus MGlobal::getHiliteList(MSelectionList& dest) {
    dest = hiliteList();
    return MS::kSuccess;
}
MStatus MGlobal::setHiliteList(MSelectionList& src) {
    hiliteList() = src;
    return MS::kSuccess;
}
MStatus MGlobal::setDisplayCVs(MSelectionList&, bool) { return MS::kSuccess; }
MStatus MGlobal::selectCommand(const MSelectionList& src, ListAdjustment how) { return setActiveSelectionList(src, how); }
MStatus MGlobal::unselectByName(const MString& name) {
    MStatus st;
    command("select", args1(name.asChar()), Json::object().set("deselect", true), &st);
    return st;
}
MStatus MGlobal::unselect(MObject& object) {
    MSelectionList one;
    MStatus st = one.add(object);
    return st ? setActiveSelectionList(one, kRemoveFromList) : st;
}
MStatus MGlobal::unselect(const MDagPath& object, const MObject& component) {
    MSelectionList one;
    MStatus st = one.add(object, component);
    return st ? setActiveSelectionList(one, kRemoveFromList) : st;
}
MStatus MGlobal::selectFromScreen(const short&, const short&, ListAdjustment, SelectionMethod) { return MS::kSuccess; }
MStatus MGlobal::selectFromScreen(const short&, const short&, const short&, const short&, ListAdjustment, SelectionMethod) {
    return MS::kSuccess;
}
MGlobal::SelectionMethod MGlobal::selectionMethod(MStatus* st) {
    ok(st);
    return kWireframeSelectMethod;
}
static MSelectionMask& objectMask() {
    static MSelectionMask mask;
    return mask;
}
static MSelectionMask& componentMask() {
    static MSelectionMask mask;
    return mask;
}
static MSelectionMask& animMask() {
    static MSelectionMask mask;
    return mask;
}
static MSelectionMask& miscMask() {
    static MSelectionMask mask;
    return mask;
}
MSelectionMask MGlobal::objectSelectionMask(MStatus* st) { ok(st); return objectMask(); }
MStatus MGlobal::setObjectSelectionMask(const MSelectionMask& mask) { objectMask() = mask; return MS::kSuccess; }
MSelectionMask MGlobal::componentSelectionMask(MStatus* st) { ok(st); return componentMask(); }
MStatus MGlobal::setComponentSelectionMask(const MSelectionMask& mask) { componentMask() = mask; return MS::kSuccess; }
MSelectionMask MGlobal::animSelectionMask(MStatus* st) { ok(st); return animMask(); }
MStatus MGlobal::setAnimSelectionMask(const MSelectionMask& mask) { animMask() = mask; return MS::kSuccess; }
MSelectionMask MGlobal::miscSelectionMask(MStatus* st) { ok(st); return miscMask(); }
MStatus MGlobal::setMiscSelectionMask(const MSelectionMask& mask) { miscMask() = mask; return MS::kSuccess; }
bool MGlobal::isSelected(MObject& object, MStatus* st) {
    MSelectionList active;
    MStatus s = getActiveSelectionList(active);
    if (st) *st = s;
    return s && active.hasItem(object);
}
static bool trackSelection = false;
bool MGlobal::trackSelectionOrderEnabled(MStatus* st) { ok(st); return trackSelection; }
MStatus MGlobal::setTrackSelectionOrderEnabled(bool enable) {
    trackSelection = enable;
    return MS::kSuccess;
}
static MSelectionList& preselectList() {
    static MSelectionList list;
    return list;
}
MStatus MGlobal::getPreselectionHiliteList(MSelectionList& list) {
    list = preselectList();
    return MS::kSuccess;
}
MStatus MGlobal::setPreselectionHiliteList(const MSelectionList& list) {
    preselectList() = list;
    return MS::kSuccess;
}
MObject MGlobal::currentToolContext() { return MObject(); }
MStatus MGlobal::executeTaskOnIdle(MIdleTaskCallback task, void* clientData, MIdleTaskPriority) {
    if (!task) return MS::kInvalidParameter;
    task(clientData);
    return MS::kSuccess;
}
PyObject* MGlobal::callPythonFunction(PyObject*, PyObject*) { return 0; }
void MGlobal::catchAndReportPythonException() {}
void MGlobal::formatPythonError(PyObject*, const char*, va_list) {}
static bool addNodeToModel(MObject& object, const MObject& parent) {
    int64_t id = nodeOf(object);
    if (id < 0) return false;
    Json f = Json::object();
    if (nodeOf(parent) >= 0) f.set("parent", nodePath(nodeOf(parent)));
    else f.set("world", true);
    MStatus st;
    command("parent", args1(nodePath(id)), f, &st);
    return (bool)st;
}
MStatus MGlobal::addToModel(MObject& object, const MObject& parent) {
    return addNodeToModel(object, parent) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MStatus MGlobal::addToModelAt(MObject& object, const MVector& point, const double*, const double*,
                             MTransformationMatrix::RotationOrder) {
    MObject parent;
    MStatus st = addToModel(object, parent);
    if (!st) return st;
    int64_t id = nodeOf(object);
    if (id >= 0) {
        Json a = Json::array();
        a.push(point.x).push(point.y).push(point.z);
        command("xform", args1(nodePath(id)), Json::object().set("translation", a));
    }
    return MS::kSuccess;
}
MStatus MGlobal::removeFromModel(MObject& object) {
    MObject world;
    int64_t id = nodeOf(object);
    if (id < 0) return MS::kInvalidParameter;
    MStatus st;
    command("parent", args1(nodePath(id)), Json::object().set("world", true), &st);
    return st;
}
MStatus MGlobal::deleteNode(MObject& object) {
    int64_t id = nodeOf(object);
    if (id < 0) return MS::kInvalidParameter;
    MStatus st;
    command("delete", args1(nodePath(id)), Json::object(), &st);
    return st;
}
static bool yAxisUp = true;
MStatus MGlobal::setYAxisUp(bool) { yAxisUp = true; return MS::kSuccess; }
MStatus MGlobal::setZAxisUp(bool) { yAxisUp = false; return MS::kSuccess; }
bool MGlobal::isYAxisUp(MStatus* st) { ok(st); return yAxisUp; }
bool MGlobal::isZAxisUp(MStatus* st) { ok(st); return !yAxisUp; }
MVector MGlobal::upAxis(MStatus* st) { ok(st); return yAxisUp ? MVector::yAxis : MVector::zAxis; }
static bool stowDisabled = false;
void MGlobal::setDisableStow(bool state) { stowDisabled = state; }
bool MGlobal::disableStow() { return stowDisabled; }
bool MGlobal::optionVarExists(const MString& name) {
    bool exists = false;
    optionVar(name, &exists);
    return exists;
}
static std::string& errorLogPath() {
    static std::string path;
    return path;
}
static bool& errorLogOn() {
    static bool on = false;
    return on;
}
MString MGlobal::defaultErrorLogPathName(MStatus* st) {
    ok(st);
    return MString(errorLogPath().empty() ? std::string() : errorLogPath());
}
MStatus MGlobal::resetToDefaultErrorLogPathName() {
    errorLogPath().clear();
    return MS::kSuccess;
}
MStatus MGlobal::setErrorLogPathName(const MString& logPathName) {
    errorLogPath() = logPathName.asChar();
    return MS::kSuccess;
}
MString MGlobal::errorLogPathName(MStatus* st) {
    ok(st);
    return MString(errorLogPath());
}
MStatus MGlobal::startErrorLogging() {
    if (errorLogPath().empty()) return MS::kFailure;
    errorLogOn() = true;
    return MS::kSuccess;
}
MStatus MGlobal::startErrorLogging(const MString& logPathName) {
    MStatus st = setErrorLogPathName(logPathName);
    return st ? startErrorLogging() : st;
}
bool MGlobal::errorLoggingIsOn(MStatus* st) { ok(st); return errorLogOn(); }
MStatus MGlobal::stopErrorLogging() { errorLogOn() = false; return MS::kSuccess; }
MStatus MGlobal::closeErrorLog() { return stopErrorLogging(); }
MStatus MGlobal::doErrorLogEntry(const MString& errorLogEntry) {
    if (!errorLogOn() || errorLogPath().empty()) return MS::kFailure;
    std::ofstream out(errorLogPath().c_str(), std::ios::app);
    if (!out) return MS::kFailure;
    out << errorLogEntry.asChar() << "\n";
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
bool MGlobal::getOptionVarValue(const MString& name, int& value) {
    bool exists = false;
    value = optionVarIntValue(name, &exists);
    return exists;
}
bool MGlobal::getOptionVarValue(const MString& name, double& value) {
    bool exists = false;
    value = optionVarDoubleValue(name, &exists);
    return exists;
}
bool MGlobal::getOptionVarValue(const MString& name, MString& value) {
    bool exists = false;
    value = optionVarStringValue(name, &exists);
    return exists;
}
bool MGlobal::initOptionVar(const MString& name, int value, const MString&) {
    if (optionVarExists(name)) return false;
    return setOptionVarValue(name, value);
}
bool MGlobal::initOptionVar(const MString& name, double value, const MString&) {
    if (optionVarExists(name)) return false;
    return setOptionVarValue(name, value);
}
bool MGlobal::initOptionVar(const MString& name, MString value, const MString&) {
    if (optionVarExists(name)) return false;
    return setOptionVarValue(name, value);
}
void MGlobal::removeOptionVar(const MString& n) {
    command("optionVar", Json::array(), Json::object().set("remove", n.asChar()));
}

MRichSelection::MRichSelection() : symmetrySpace_(MSpace::kObject), hasSymmetryMatrix_(false), hasPlane_(false) {
    symmetryMatrix_.setToIdentity();
    plane_[0] = plane_[1] = plane_[2] = 0.0;
    plane_[3] = 1.0;
}
MRichSelection::MRichSelection(const MRichSelection& src)
    : selection_(src.selection_), symmetry_(src.symmetry_), symmetryMatrix_(src.symmetryMatrix_),
      symmetrySpace_(src.symmetrySpace_), hasSymmetryMatrix_(src.hasSymmetryMatrix_), hasPlane_(src.hasPlane_) {
    for (int i = 0; i < 4; ++i) plane_[i] = src.plane_[i];
}
MRichSelection::~MRichSelection() {}
MRichSelection& MRichSelection::operator=(const MRichSelection& src) {
    if (this == &src) return *this;
    selection_ = src.selection_;
    symmetry_ = src.symmetry_;
    symmetryMatrix_ = src.symmetryMatrix_;
    symmetrySpace_ = src.symmetrySpace_;
    hasSymmetryMatrix_ = src.hasSymmetryMatrix_;
    hasPlane_ = src.hasPlane_;
    for (int i = 0; i < 4; ++i) plane_[i] = src.plane_[i];
    return *this;
}
MStatus MRichSelection::clear() {
    MStatus status = selection_.clear();
    if (!status) return status;
    symmetry_.clear();
    symmetryMatrix_.setToIdentity();
    symmetrySpace_ = MSpace::kObject;
    hasSymmetryMatrix_ = false;
    hasPlane_ = false;
    plane_[0] = plane_[1] = plane_[2] = 0.0;
    plane_[3] = 1.0;
    return MS::kSuccess;
}
MStatus MRichSelection::setSelection(const MSelectionList& list) {
    selection_ = list;
    return MS::kSuccess;
}
MStatus MRichSelection::getSelection(MSelectionList& selection) const {
    selection = selection_;
    return MS::kSuccess;
}
MStatus MRichSelection::getSymmetry(MSelectionList& symmetry) const {
    symmetry = symmetry_;
    return MS::kSuccess;
}
MStatus MRichSelection::azSetSymmetry(const MSelectionList& symmetry) {
    symmetry_ = symmetry;
    return MS::kSuccess;
}
MStatus MRichSelection::azSetSymmetryMatrix(const MMatrix& matrix, MSpace::Space space) {
    symmetryMatrix_ = matrix;
    symmetrySpace_ = space;
    hasSymmetryMatrix_ = true;
    return MS::kSuccess;
}
MStatus MRichSelection::azSetSymmetryPlane(double a, double b, double c, double d) {
    plane_[0] = a;
    plane_[1] = b;
    plane_[2] = c;
    plane_[3] = d;
    hasPlane_ = true;
    return MS::kSuccess;
}
MStatus MRichSelection::getSymmetryMatrix(MMatrix& symmetryMatrix, MSpace::Space& space) const {
    if (!hasSymmetryMatrix_) return MS::kFailure;
    symmetryMatrix = symmetryMatrix_;
    space = symmetrySpace_;
    return MS::kSuccess;
}
MStatus MRichSelection::getSymmetryMatrix(const MDagPath& path, MSpace::Space space, MMatrix& symmetryMatrix) const {
    if (!hasSymmetryMatrix_) return MS::kFailure;
    symmetryMatrix = symmetryMatrix_;
    if (space == symmetrySpace_) return MS::kSuccess;
    // Move the stored matrix between object and world space through the path's inclusive matrix, when it has one.
    MStatus status;
    if (symmetrySpace_ == MSpace::kObject && space == MSpace::kWorld) {
        symmetryMatrix = symmetryMatrix_ * path.inclusiveMatrix(&status);
        return status ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    }
    if (symmetrySpace_ == MSpace::kWorld && space == MSpace::kObject) {
        symmetryMatrix = symmetryMatrix_ * path.inclusiveMatrixInverse(&status);
        return status ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    }
    return MS::kSuccess;
}
MStatus MRichSelection::getSymmetryPlane(const MDagPath&, MSpace::Space, MPlane& plane) const {
    if (!hasPlane_) return MS::kFailure;
    plane.setPlane(plane_[0], plane_[1], plane_[2], plane_[3]);
    return MS::kSuccess;
}
MStatus MPlug::getSetAttrCmds(MStringArray& cmds, MValueSelector selector, bool useLongNames) {
    cmds.clear();
    if (attr_.empty()) return MS::kInvalidParameter;
    if (node_ < 0 && !spec_) return MS::kInvalidParameter;

    std::string path;
    if (node_ >= 0) {
        MStatus status;
        path = nodePath(node_) + "." + partialName(false, false, false, false, false, useLongNames, &status).asChar();
    } else {
        path = attr_;
    }

    // A whole array: one command per element that survives the selector.
    if (isArray() && element_ < 0) {
        std::vector<int> ids = elementsOf(*this);
        for (size_t i = 0; i < ids.size(); ++i) {
            MStatus status;
            MPlug element = elementByLogicalIndex(ids[i], &status);
            if (status) element.getSetAttrCmds(cmds, selector, useLongNames);
        }
        return MS::kSuccess;
    }

    // A compound: its leaves carry the values a setAttr writes.
    if (isCompound()) {
        unsigned int children = numChildren();
        for (unsigned int i = 0; i < children; ++i) {
            MStatus status;
            MPlug child = this->child(i, &status);
            if (status) child.getSetAttrCmds(cmds, selector, useLongNames);
        }
        return MS::kSuccess;
    }

    if (selector != kAll) {
        bool changed = changedPlugs().count(azPath()) != 0;
        if (selector == kNonDefault || !changed) {
            MStatus status;
            if (isDefaultValue(true, &status) && status) return MS::kSuccess;
        }
    }

    Json value;
    if (node_ >= 0) {
        value = command("getAttr", args1(path), Json::object());
    } else if (spec_) {
        if (spec_->type == "string") {
            value = Json(spec_->defString);
        } else {
            Json row = Json::array();
            for (size_t i = 0; i < spec_->def.size(); ++i) row.push(spec_->def[i]);
            value = row;
        }
    } else {
        return MS::kInvalidParameter;
    }
    std::string type = spec_ ? spec_->type : plugInfo(*this, 0)["type"].str();
    std::string arrayKind = spec_ ? std::string() : plugInfo(*this, 0)["arrayData"].str();
    std::string line = "setAttr \"" + path + "\"";
    std::ostringstream number;
    number.precision(17);
    if (type == "string" || value.isString()) {
        line += " -type \"string\" " + quoted(value.text());
    } else if (!arrayKind.empty()) {
        line += " -type \"" + arrayKind + "\"";
        if (arrayKind == "stringArray") {
            line += " " + std::to_string(value.size());
            for (size_t i = 0; i < value.size(); ++i) line += " " + quoted(value[i].text());
        } else {
            std::vector<double> flat;
            std::vector<double> row = numbers(value);
            if (arrayKind == "pointArray") {
                // The host stores a point as four numbers; setAttr wants the three a command takes.
                for (size_t i = 0; i + 3 < row.size(); i += 4) {
                    flat.push_back(row[i]);
                    flat.push_back(row[i + 1]);
                    flat.push_back(row[i + 2]);
                }
            } else {
                flat = row;
            }
            line += " " + std::to_string(arrayKind == "pointArray" ? flat.size() / 3 : (arrayKind == "vectorArray" ? flat.size() / 3 : flat.size()));
            for (size_t i = 0; i < flat.size(); ++i) {
                number.str(std::string());
                number << flat[i];
                line += " " + number.str();
            }
        }
    } else if (type == "matrix") {
        line += " -type \"matrix\"";
        std::vector<double> values = numbers(value);
        for (size_t i = 0; i < values.size(); ++i) {
            number.str(std::string());
            number << values[i];
            line += " " + number.str();
        }
    } else {
        std::vector<double> values = numbers(value);
        if (values.empty()) return MS::kSuccess;
        for (size_t i = 0; i < values.size(); ++i) {
            number.str(std::string());
            number << values[i];
            line += " " + number.str();
        }
    }
    line += ";";
    cmds.append(MString(line.c_str()));
    return MS::kSuccess;
}

bool MPlug::isProcedural(MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    ok(st);
    // A computed attribute has no stored value; the host marks those non-storable.
    if (spec_) return !spec_->storable;
    return !plugInfo(*this, 0)["storable"].truth();
}

MPlug MPlug::connectionByPhysicalIndex(unsigned int physicalIndex, MStatus* st) const {
    if (attr_.empty() || !isArray()) {
        if (st) *st = MS::kInvalidParameter;
        return MPlug();
    }
    std::vector<int> ids = elementsOf(*this);
    unsigned int at = 0;
    for (size_t i = 0; i < ids.size(); ++i) {
        MStatus status;
        MPlug element = elementByLogicalIndex(ids[i], &status);
        if (!status) continue;
        bool connected = element.isConnected() || element.numConnectedChildren() > 0;
        if (!connected) continue;
        if (at == physicalIndex) {
            ok(st);
            return element;
        }
        ++at;
    }
    if (st) *st = MS::kInvalidParameter;
    return MPlug();
}

// The destinations past any unitConversion nodes, which only stand in for the value they carry.
static void destinationsThroughConversions(const MPlug& from, MPlugArray& out, std::set<std::string>& seen) {
    MPlugArray direct;
    from.destinations(direct);
    for (unsigned int i = 0; i < direct.length(); ++i) {
        const MPlug& destination = direct[i];
        std::string path = destination.azPath();
        if (!seen.insert(path).second) continue;
        if (destination.azNode() >= 0 && query("node.info", Json::object().set("id", destination.azNode()))["type"].str() == "unitConversion") {
            MPlug converted = plugNamed(nodePath(destination.azNode()) + ".output");
            if (!converted.isNull()) {
                destinationsThroughConversions(converted, out, seen);
                continue;
            }
        }
        out.append(destination);
    }
}

bool MPlug::destinationsWithConversions(MPlugArray& out, MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    ok(st);
    out.clear();
    std::set<std::string> seen;
    destinationsThroughConversions(*this, out, seen);
    return out.length() > 0;
}

bool MPlug::isChannelBoxFlagSet(MStatus* st) const { return isChannelBox(st); }

// Caching is kept with the attribute definition; a host attribute has no definition here, so the plug's path
// remembers the switch for the session.
static std::map<std::string, bool>& cachingFlags() {
    static std::map<std::string, bool> flags;
    return flags;
}

bool MPlug::isCachingFlagSet(MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    ok(st);
    if (spec_) return spec_->cached;
    std::map<std::string, bool>::const_iterator it = cachingFlags().find(azPath());
    return it == cachingFlags().end() ? true : it->second;
}

MStatus MPlug::setCaching(bool caching) {
    if (attr_.empty()) return MS::kInvalidParameter;
    if (spec_) spec_->cached = caching;
    cachingFlags()[azPath()] = caching;
    return MS::kSuccess;
}

bool MPlug::isFromReferencedFile(MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    ok(st);
    if (node_ < 0) return false;
    MStatus status;
    Json info = query("node.info", Json::object().set("id", node_), &status);
    if (!status) {
        if (st) *st = status;
        return false;
    }
    return info["referenced"].truth();
}

bool MPlug::isIgnoredWhenRendering(MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    ok(st);
    if (node_ < 0) return false;
    Json info = query("node.info", Json::object().set("id", node_));
    if (info["intermediate"].truth()) return true;
    MStatus status;
    Json visible = command("getAttr", args1(nodePath(node_) + ".visibility"), Json::object(), &status);
    if (!status) return false;
    return !visible.truth();
}

bool MPlug::isDefaultValue(bool forceEval, MStatus* st) const {
    if (attr_.empty()) {
        if (st) *st = MS::kInvalidParameter;
        return true;
    }
    if (node_ < 0) {
        ok(st);
        return true;
    }
    if (isArray() && element_ < 0) {
        std::vector<int> ids = elementsOf(*this);
        for (size_t i = 0; i < ids.size(); ++i) {
            MStatus status;
            if (!elementByLogicalIndex(ids[i], &status).isDefaultValue(forceEval, &status) || !status) {
                if (st) *st = status ? MStatus(MS::kSuccess) : status;
                return false;
            }
        }
        ok(st);
        return true;
    }
    if (isCompound()) {
        unsigned int children = numChildren();
        for (unsigned int i = 0; i < children; ++i) {
            MStatus status;
            MPlug child = this->child(i, &status);
            if (!status || !child.isDefaultValue(forceEval, &status)) {
                if (st) *st = status;
                return false;
            }
        }
        ok(st);
        return true;
    }
    Json args = Json::object().set("name", azPath()).set("evaluate", forceEval);
    MStatus status;
    Json answer = query("plug.default", args, &status);
    if (st) *st = status;
    return answer.truth();
}

MDataHandle MPlug::constructHandle(MDataBlock& block) const {
    MDataHandle handle;
    if (attr_.empty()) return handle;
    BlockImpl* b = block.azBlock();
    if (!b || b->node != node_) return handle;
    std::shared_ptr<AttrSpec> spec = spec_;
    if (!spec) {
        MObject attributeObject = attribute();
        if (attributeObject.azData()) spec = attributeObject.azData()->attr;
    }
    if (!spec) return handle;
    handle.azBlock = b;
    handle.azSpec = spec;
    handle.azElement = element_;
    handle.azOuter = outer_;
    return handle;
}

void MPlug::destructHandle(MDataHandle& handle) const {
    handle.azBlock = 0;
    handle.azSpec.reset();
    handle.azElement = -1;
    handle.azOuter.clear();
    handle.azLoose.clear();
}

MStatus MPlug::setMPxData(const MPxData* data) {
    if (attr_.empty() || !data) return MS::kInvalidParameter;
    PluginDataType* type = pluginDataTypeNamed(data->name().asChar());
    if (!type || !type->creator) return MS::kInvalidParameter;
    MPxData* copy = (MPxData*)type->creator();
    if (!copy) return MS::kFailure;
    copy->copy(*data);
    MDataHandle handle;
    if (!fromBlock(*this, handle)) {
        delete copy;
        return fail(MStatus::kNotImplemented, "setMPxData: plug-in data can only be written while its node computes");
    }
    MStatus status = handle.set(copy);
    if (!status) {
        delete copy;
        return status;
    }
    changedPlugs().insert(azPath());
    return MS::kSuccess;
}

MStatus MPlug::setMDataHandle(const MDataHandle& handle) {
    if (attr_.empty()) return MS::kInvalidParameter;
    if (!handle.azSpec && handle.azLoose.empty()) return MS::kInvalidParameter;
    if (handle.azSpec) {
        const std::string& type = handle.azSpec->type;
        if (!handle.azSpec->pluginType.empty()) return setMPxData(handle.asPluginData());
        if (type == "string") return setValue(handle.asString());
        if (type == "mesh") return setValue(handle.data());
        if (type == "matrix") {
            MFnMatrixData maker;
            return setValue(maker.create(handle.asMatrix()));
        }
        if (type == "vec3") {
            double3& values = handle.asDouble3();
            Json args = args1(azPath());
            args.push(values[0]);
            args.push(values[1]);
            args.push(values[2]);
            MStatus status;
            command("setAttr", args, Json::object(), &status);
            if (status) changedPlugs().insert(azPath());
            return status;
        }
        return setValue(handle.asDouble());
    }
    return setValue(handle.azLoose[0]);
}

// Gives an array element the values its definition defaults to, so setNumElements can make it exist.
static MStatus seedElement(const MPlug& element) {
    if (element.isCompound()) {
        unsigned int children = element.numChildren();
        for (unsigned int i = 0; i < children; ++i) {
            MStatus status;
            MPlug child = element.child(i, &status);
            if (!status) return status;
            MStatus seeded = seedElement(child);
            if (!seeded) return seeded;
        }
        return MS::kSuccess;
    }
    Json info = query("plug.info", Json::object().set("name", element.azPath()));
    Json value = info["default"];
    Json args = args1(element.azPath());
    if (value.isNull()) {
        std::string type = info["type"].str();
        if (type == "string") {
            args.push("");
        } else if (type == "matrix") {
            Json row = Json::array();
            for (int i = 0; i < 16; ++i) row.push(i % 5 == 0 ? 1.0 : 0.0);
            args.push(row);
        } else {
            args.push(0.0);
        }
    } else {
        args.push(value);
    }
    MStatus status;
    command("setAttr", args, Json::object(), &status);
    return status;
}

MStatus MPlug::setNumElements(unsigned int count) {
    if (attr_.empty() || !isArray()) return MS::kInvalidParameter;
    std::vector<int> ids = elementsOf(*this);
    // Above the wanted count the elements go, highest first so the host's indices stay put.
    for (size_t i = ids.size(); i > 0; --i) {
        if (ids[i - 1] < (int)count) continue;
        MStatus status;
        command("removeMultiInstance", args1(elementByLogicalIndex(ids[i - 1]).azPath()), Json::object(), &status);
        if (!status) return status;
    }
    std::set<int> have(ids.begin(), ids.end());
    for (unsigned int index = 0; index < count; ++index) {
        if (have.count((int)index)) continue;
        MStatus status;
        MPlug element = elementByLogicalIndex(index, &status);
        if (!status) return status;
        status = seedElement(element);
        if (!status) return status;
    }
    changedPlugs().insert(azPath());
    return MS::kSuccess;
}

MStatus MPlug::getValue(int64_t& v) const { MStatus st; v = asInt64(&st); return st; }
MStatus MPlug::getValue(char& v) const { MStatus st; v = asChar(&st); return st; }
MStatus MPlug::getValue(MDataHandle& v) const {
    MStatus st;
    v = asMDataHandle(&st);
    return st;
}

MStatus MPlug::setValue(const MPxData* data) { return setMPxData(data); }
MStatus MPlug::setValue(const MDataHandle& handle) { return setMDataHandle(handle); }
MStatus MPlug::setValue(char v) {
    MStatus st = setNumber(*this, v);
    if (st) changedPlugs().insert(azPath());
    return st;
}

// The context forms read with that context current, then hand back what the plain form gives.
MObject MPlug::asMObject(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asMObject(st);
}
MDataHandle MPlug::asMDataHandle(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asMDataHandle(st);
}
double MPlug::asDouble(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asDouble(st);
}
float MPlug::asFloat(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asFloat(st);
}
int64_t MPlug::asInt64(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asInt64(st);
}
int MPlug::asInt(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asInt(st);
}
short MPlug::asShort(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asShort(st);
}
bool MPlug::asBool(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asBool(st);
}
MDistance MPlug::asMDistance(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asMDistance(st);
}
MAngle MPlug::asMAngle(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asMAngle(st);
}
MTime MPlug::asMTime(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asMTime(st);
}
char MPlug::asChar(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asChar(st);
}
MString MPlug::asString(const MDGContext& context, MStatus* st) const {
    MDGContextGuard guard(context);
    return asString(st);
}

MStatus MPlug::getValue(MObject& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(MDataHandle& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(double& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(float& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(int64_t& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(int& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(short& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(bool& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(MDistance& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(MAngle& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(MTime& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(char& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}
MStatus MPlug::getValue(MString& v, MDGContext& context) const {
    MDGContextGuard guard(context);
    return getValue(v);
}

