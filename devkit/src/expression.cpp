// MFnExpression: an expression node's text, default object, animation flag, unit conversion and evaluation.

#include "internal.h"

#include <cctype>
#include <cmath>
#include <cstdlib>
#include <map>
#include <string>
#include <vector>

namespace {

struct ExpressionState {
    std::string text;
    MObject defaultObject;
    bool animated = false;
    MFnExpression::UnitConversion conversion = MFnExpression::kAll;
};

std::map<const void*, ExpressionState>& states() {
    static std::map<const void*, ExpressionState> kept;
    return kept;
}

ExpressionState* stateOf(const MObject& object) {
    if (object.isNull()) return 0;
    std::map<const void*, ExpressionState>::iterator it = states().find(object.azData().get());
    return it == states().end() ? 0 : &it->second;
}

MStatus setStatus(MStatus* status, bool good) {
    if (status) *status = good ? MS::kSuccess : MS::kFailure;
    return good ? MS::kSuccess : MS::kFailure;
}

// A small arithmetic reader: numbers, the four operations, signs and parentheses.
class Reader {
public:
    explicit Reader(const std::string& text) : text_(text), at_(0), ok_(true) {}

    bool atEnd() const { return at_ >= text_.size(); }
    char peek() const { return at_ < text_.size() ? text_[at_] : '\0'; }
    void skipSpace() {
        while (at_ < text_.size() && std::isspace(static_cast<unsigned char>(text_[at_]))) ++at_;
    }
    double expression() {
        double value = term();
        for (;;) {
            skipSpace();
            char op = peek();
            if (op != '+' && op != '-') break;
            ++at_;
            double rhs = term();
            value = op == '+' ? value + rhs : value - rhs;
        }
        return value;
    }
    bool ok() const { return ok_; }

private:
    double term() {
        double value = factor();
        for (;;) {
            skipSpace();
            char op = peek();
            if (op != '*' && op != '/') break;
            ++at_;
            double rhs = factor();
            if (op == '/') {
                if (std::fabs(rhs) < 1.0e-300) {
                    ok_ = false;
                    return 0.0;
                }
                value /= rhs;
            } else {
                value *= rhs;
            }
        }
        return value;
    }
    double factor() {
        skipSpace();
        char c = peek();
        if (c == '+' || c == '-') {
            ++at_;
            double value = factor();
            return c == '-' ? -value : value;
        }
        if (c == '(') {
            ++at_;
            double value = expression();
            skipSpace();
            if (peek() == ')') ++at_;
            else ok_ = false;
            return value;
        }
        if (std::isdigit(static_cast<unsigned char>(c)) || c == '.') {
            size_t begin = at_;
            while (at_ < text_.size() &&
                   (std::isdigit(static_cast<unsigned char>(text_[at_])) || text_[at_] == '.')) ++at_;
            if (at_ < text_.size() && (text_[at_] == 'e' || text_[at_] == 'E')) {
                ++at_;
                if (at_ < text_.size() && (text_[at_] == '+' || text_[at_] == '-')) ++at_;
                while (at_ < text_.size() && std::isdigit(static_cast<unsigned char>(text_[at_]))) ++at_;
            }
            if (at_ == begin) {
                ok_ = false;
                return 0.0;
            }
            return std::strtod(text_.substr(begin, at_ - begin).c_str(), 0);
        }
        ok_ = false;
        return 0.0;
    }

    const std::string& text_;
    size_t at_;
    bool ok_;
};

} // namespace

MFnExpression::MFnExpression() : MFnDependencyNode() {}
MFnExpression::MFnExpression(MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnExpression::MFnExpression(const MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnExpression::~MFnExpression() {}
MFn::Type MFnExpression::type() const { return MFn::kExpression; }
const char* MFnExpression::className() { return "MFnExpression"; }

MObject MFnExpression::create(const MString& text, const MObject& object, MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kExpression;
    data->str = text.asChar();
    MObject made(data);
    ExpressionState& state = states()[data.get()];
    state.text = text.asChar();
    state.defaultObject = object;
    obj_ = made;
    setStatus(status, true);
    return made;
}

MString MFnExpression::expression(MStatus* status) {
    ExpressionState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return MString(state ? state->text.c_str() : "");
}

MStatus MFnExpression::setExpression(const MString& text) {
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    state->text = text.asChar();
    return MS::kSuccess;
}

MStatus MFnExpression::getDefaultObject(MObject& object) {
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    object = state->defaultObject;
    return MS::kSuccess;
}

MStatus MFnExpression::setDefaultObject(MObject& object) {
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    state->defaultObject = object;
    return MS::kSuccess;
}

bool MFnExpression::isAnimated(MStatus* status) {
    ExpressionState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return state && state->animated;
}

MStatus MFnExpression::setAnimated(bool value) {
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    state->animated = value;
    return MS::kSuccess;
}

MStatus MFnExpression::evaluate(MDoubleArray& result) {
    ExpressionState* state = stateOf(obj_);
    result.clear();
    if (!state) return MS::kFailure;
    std::string text = state->text;
    for (size_t i = 0; i < text.size(); ++i)
        if (text[i] == '\n') text[i] = ';';
    size_t begin = 0;
    bool any = false;
    while (begin <= text.size()) {
        size_t end = text.find(';', begin);
        std::string piece = text.substr(begin, end == std::string::npos ? std::string::npos : end - begin);
        Reader reader(piece);
        reader.skipSpace();
        if (!reader.atEnd()) {
            double value = reader.expression();
            reader.skipSpace();
            if (!reader.ok() || !reader.atEnd()) return MS::kFailure;
            result.append(value);
            any = true;
        }
        if (end == std::string::npos) break;
        begin = end + 1;
    }
    return any ? MS::kSuccess : MS::kFailure;
}

MFnExpression::UnitConversion MFnExpression::unitConversion(MStatus* status) const {
    ExpressionState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return state ? state->conversion : kAll;
}

MStatus MFnExpression::setUnitConversion(UnitConversion conversion) {
    if (conversion < kAll || conversion > kAngularOnly) return MS::kInvalidParameter;
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    state->conversion = conversion;
    return MS::kSuccess;
}

MStatus MFnExpression::getExpression(MString& text) {
    ExpressionState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    text = MString(state->text.c_str());
    return MS::kSuccess;
}
