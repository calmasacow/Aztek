// Aztek plug-in kit: MURI, an RFC 3986 URI value. Written for Aztek from the public API reference; see
// docs/openmaya_work/SUBAGENT_RULES.md for the clean-room rules.

#include <aztek/kit/base.h>

#include <cctype>
#include <string>
#include <vector>

namespace {

bool isSchemeStart(char c) {
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
}

bool isSchemeChar(char c) {
    return isSchemeStart(c) || (c >= '0' && c <= '9') || c == '+' || c == '-' || c == '.';
}

bool validScheme(const std::string& scheme) {
    if (scheme.empty() || !isSchemeStart(scheme[0])) return false;
    for (size_t i = 1; i < scheme.size(); ++i) {
        if (!isSchemeChar(scheme[i])) return false;
    }
    return true;
}

bool readPort(const std::string& text, int& port) {
    if (text.empty()) {
        port = -1;
        return true;
    }
    unsigned value = 0;
    for (size_t i = 0; i < text.size(); ++i) {
        char c = text[i];
        if (c < '0' || c > '9') return false;
        value = value * 10 + (unsigned)(c - '0');
        if (value > 65535) return false;
    }
    port = (int)value;
    return true;
}

// Splits authority into user info and host/port. A bracketed host may carry a port after ']'; otherwise the last ':'
// followed by digits is the port. A malformed port leaves the host whole and reports failure.
bool splitAuthority(const std::string& authority, std::string& user, bool& hasPassword, std::string& password,
                    std::string& host, int& port) {
    user.clear();
    password.clear();
    host.clear();
    hasPassword = false;
    port = -1;

    std::string hostPort = authority;
    size_t at = authority.rfind('@');
    if (at != std::string::npos) {
        std::string userInfo = authority.substr(0, at);
        hostPort = authority.substr(at + 1);
        size_t colon = userInfo.find(':');
        if (colon == std::string::npos) {
            user = userInfo;
        } else {
            user = userInfo.substr(0, colon);
            password = userInfo.substr(colon + 1);
            hasPassword = true;
        }
    }

    if (!hostPort.empty() && hostPort[0] == '[') {
        size_t close = hostPort.find(']');
        if (close == std::string::npos) {
            host = hostPort;
            return false;
        }
        host = hostPort.substr(0, close + 1);
        if (close + 1 == hostPort.size()) return true;
        if (hostPort[close + 1] != ':') {
            host = hostPort;
            return false;
        }
        int parsed = -1;
        if (!readPort(hostPort.substr(close + 2), parsed)) {
            host = hostPort;
            return false;
        }
        port = parsed;
        return true;
    }

    size_t colon = hostPort.rfind(':');
    if (colon == std::string::npos) {
        host = hostPort;
        return true;
    }
    std::string portText = hostPort.substr(colon + 1);
    if (portText.find(':') != std::string::npos) {
        // An unbracketed IPv6 address: no port follows it.
        host = hostPort;
        return true;
    }
    int parsed = -1;
    if (!readPort(portText, parsed)) {
        host = hostPort;
        return false;
    }
    host = hostPort.substr(0, colon);
    port = parsed;
    return true;
}

bool equalIgnoreCase(const std::string& a, const std::string& b) {
    if (a.size() != b.size()) return false;
    for (size_t i = 0; i < a.size(); ++i) {
        unsigned char ca = (unsigned char)a[i];
        unsigned char cb = (unsigned char)b[i];
        if (std::tolower(ca) != std::tolower(cb)) return false;
    }
    return true;
}

} // namespace

MURI::MURI() {}

MURI::MURI(const MString& URI) { setURI(URI); }

MURI::MURI(const MURI& other) { copy(other); }

MURI::~MURI() {}

MURI& MURI::operator=(const MURI& rhs) {
    copy(rhs);
    return *this;
}

MURI& MURI::operator=(const MString& URI) {
    setURI(URI);
    return *this;
}

bool MURI::operator==(const MURI& rhs) const {
    if (!equalIgnoreCase(scheme_, rhs.scheme_)) return false;
    if (userName_ != rhs.userName_ || password_ != rhs.password_ || hasPassword_ != rhs.hasPassword_) return false;
    if (!equalIgnoreCase(host_, rhs.host_) || port_ != rhs.port_) return false;
    if (path_ != rhs.path_ || fragment_ != rhs.fragment_) return false;
    if (hasAuthority_ != rhs.hasAuthority_ || hasQuery_ != rhs.hasQuery_ || hasFragment_ != rhs.hasFragment_) return false;
    if (valueDelimiter_ != rhs.valueDelimiter_ || pairDelimiter_ != rhs.pairDelimiter_) return false;
    if (query_.size() != rhs.query_.size()) return false;
    for (size_t i = 0; i < query_.size(); ++i) {
        if (query_[i].key != rhs.query_[i].key || query_[i].value != rhs.query_[i].value ||
            query_[i].hasValue != rhs.query_[i].hasValue) {
            return false;
        }
    }
    return true;
}

bool MURI::operator!=(const MURI& rhs) const { return !(*this == rhs); }

MStatus MURI::copy(const MURI& other) {
    scheme_ = other.scheme_;
    userName_ = other.userName_;
    password_ = other.password_;
    host_ = other.host_;
    port_ = other.port_;
    path_ = other.path_;
    query_ = other.query_;
    fragment_ = other.fragment_;
    hasAuthority_ = other.hasAuthority_;
    hasQuery_ = other.hasQuery_;
    hasFragment_ = other.hasFragment_;
    hasPassword_ = other.hasPassword_;
    authorityValid_ = other.authorityValid_;
    valueDelimiter_ = other.valueDelimiter_;
    pairDelimiter_ = other.pairDelimiter_;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setURI(const MString& URI) {
    parse(URI.str());
    return MStatus(isValid() ? MS::kSuccess : MS::kFailure);
}

MStatus MURI::setScheme(const MString& scheme) {
    std::string value = scheme.str();
    if (!validScheme(value)) return MStatus(MS::kInvalidParameter);
    scheme_ = value;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setPath(const MString& path) {
    std::string value = path.str();
    if (hasAuthority_ && !value.empty() && value[0] != '/') value.insert(value.begin(), '/');
    path_ = value;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setFragment(const MString& fragment) {
    fragment_ = fragment.str();
    hasFragment_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setFileName(const MString& fileName) {
    size_t slash = path_.rfind('/');
    std::string directory = slash == std::string::npos ? std::string() : path_.substr(0, slash + 1);
    path_ = directory + fileName.str();
    return MStatus(MS::kSuccess);
}

MStatus MURI::setDirectory(const MString& directory) {
    std::string value = directory.str();
    if (!value.empty() && value[value.size() - 1] != '/') value += '/';
    path_ = value + getFileName(true).str();
    return MStatus(MS::kSuccess);
}

MStatus MURI::setAuthority(const MString& authority) {
    authorityValid_ = splitAuthority(authority.str(), userName_, hasPassword_, password_, host_, port_);
    hasAuthority_ = true;
    return MStatus(authorityValid_ ? MS::kSuccess : MS::kInvalidParameter);
}

MStatus MURI::setUserInfo(const MString& userInfo) {
    std::string value = userInfo.str();
    userName_.clear();
    password_.clear();
    hasPassword_ = false;
    size_t colon = value.find(':');
    if (colon == std::string::npos) {
        userName_ = value;
    } else {
        userName_ = value.substr(0, colon);
        password_ = value.substr(colon + 1);
        hasPassword_ = true;
    }
    hasAuthority_ = true;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setUserName(const MString& userName) {
    userName_ = userName.str();
    hasAuthority_ = true;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setPassword(const MString& password) {
    password_ = password.str();
    hasPassword_ = true;
    hasAuthority_ = true;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setHost(const MString& host) {
    host_ = host.str();
    hasAuthority_ = true;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setPort(int port) {
    if (port < -1 || port > 65535) return MStatus(MS::kInvalidParameter);
    port_ = port;
    if (port >= 0) hasAuthority_ = true;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::addQueryItem(const MString& key, const MString& value) {
    QueryItem item;
    item.key = key.str();
    item.value = value.str();
    item.hasValue = true;
    query_.push_back(item);
    hasQuery_ = true;
    return MStatus(MS::kSuccess);
}

MStatus MURI::setQueryDelimiters(char valueDelimiter, char pairDelimiter) {
    if (valueDelimiter == '\0' || pairDelimiter == '\0' || valueDelimiter == pairDelimiter) {
        return MStatus(MS::kInvalidParameter);
    }
    valueDelimiter_ = valueDelimiter;
    pairDelimiter_ = pairDelimiter;
    return MStatus(MS::kSuccess);
}

MString MURI::asString() const {
    std::string out;
    if (!scheme_.empty()) {
        out += scheme_;
        out += ':';
    }
    if (hasAuthority_) {
        out += "//";
        out += getAuthority().str();
    }
    out += path_;
    if (hasQuery_) {
        out += '?';
        for (size_t i = 0; i < query_.size(); ++i) {
            if (i) out += pairDelimiter_;
            out += query_[i].key;
            if (query_[i].hasValue) {
                out += valueDelimiter_;
                out += query_[i].value;
            }
        }
    }
    if (hasFragment_) {
        out += '#';
        out += fragment_;
    }
    return MString(out);
}

MString MURI::getScheme() const {
    return MString(isValid() ? scheme_ : std::string());
}

MString MURI::getPath() const { return MString(path_); }

MString MURI::getFragment() const { return MString(fragment_); }

MString MURI::getFileName(bool includeExtension) const {
    size_t slash = path_.rfind('/');
    std::string name = slash == std::string::npos ? path_ : path_.substr(slash + 1);
    if (!includeExtension) {
        size_t dot = name.rfind('.');
        if (dot != std::string::npos && dot != 0) name.resize(dot);
    }
    return MString(name);
}

MString MURI::getDirectory() const {
    size_t slash = path_.rfind('/');
    if (slash == std::string::npos) return MString();
    return MString(path_.substr(0, slash + 1));
}

MString MURI::getAuthority() const {
    std::string out;
    if (!userName_.empty() || hasPassword_) {
        out += userName_;
        if (hasPassword_) {
            out += ':';
            out += password_;
        }
        out += '@';
    }
    out += host_;
    if (port_ >= 0) {
        out += ':';
        out += std::to_string(port_);
    }
    return MString(out);
}

MString MURI::getUserInfo() const {
    std::string out = userName_;
    if (hasPassword_) {
        out += ':';
        out += password_;
    }
    return MString(out);
}

MString MURI::getUserName() const { return MString(userName_); }

MString MURI::getPassword() const { return MString(password_); }

MString MURI::getHost() const { return MString(host_); }

int MURI::getPort() const { return port_; }

MStringArray MURI::getAllQueryItemKeys() const {
    MStringArray out;
    for (size_t i = 0; i < query_.size(); ++i) out.append(MString(query_[i].key));
    return out;
}

MString MURI::getQueryItemValue(const MString& key) const {
    std::string wanted = key.str();
    for (size_t i = 0; i < query_.size(); ++i) {
        if (query_[i].key == wanted) return MString(query_[i].value);
    }
    return MString();
}

MStringArray MURI::getAllQueryItemValues(const MString& key) const {
    MStringArray out;
    std::string wanted = key.str();
    for (size_t i = 0; i < query_.size(); ++i) {
        if (query_[i].key == wanted) out.append(MString(query_[i].value));
    }
    return out;
}

char MURI::getQueryValueDelimiter() const { return valueDelimiter_; }

char MURI::getQueryPairDelimiter() const { return pairDelimiter_; }

MStatus MURI::removeQueryItem(const MString& key) {
    std::string wanted = key.str();
    for (size_t i = 0; i < query_.size(); ++i) {
        if (query_[i].key == wanted) {
            query_.erase(query_.begin() + i);
            return MStatus(MS::kSuccess);
        }
    }
    return MStatus(MS::kFailure);
}

MStatus MURI::removeAllQueryItems(const MString& key) {
    std::string wanted = key.str();
    bool removed = false;
    for (size_t i = 0; i < query_.size();) {
        if (query_[i].key == wanted) {
            query_.erase(query_.begin() + i);
            removed = true;
        } else {
            ++i;
        }
    }
    return MStatus(removed ? MS::kSuccess : MS::kFailure);
}

bool MURI::isEmpty() const { return asString().str().empty(); }

bool MURI::isValid() const {
    if (isEmpty()) return false;
    if (!validScheme(scheme_)) return false;
    if (!authorityValid_) return false;
    // A Windows drive path ("C:\dir\file") is not a URI: its one-letter scheme would otherwise make it look like one.
    if (scheme_.size() == 1 && !path_.empty() && path_[0] == '\\') return false;
    if (hasAuthority_ && !path_.empty() && path_[0] != '/') return false;
    if (!hasAuthority_ && path_.size() >= 2 && path_[0] == '/' && path_[1] == '/') return false;
    return true;
}

MStatus MURI::clear() {
    scheme_.clear();
    userName_.clear();
    password_.clear();
    host_.clear();
    port_ = -1;
    path_.clear();
    query_.clear();
    fragment_.clear();
    hasAuthority_ = false;
    hasQuery_ = false;
    hasFragment_ = false;
    hasPassword_ = false;
    authorityValid_ = true;
    return MStatus(MS::kSuccess);
}

bool MURI::isValidURI(const MString& URI) {
    MURI parsed(URI);
    return parsed.isValid();
}

const char* MURI::className() { return "MURI"; }

void MURI::parse(const std::string& uri) {
    scheme_.clear();
    userName_.clear();
    password_.clear();
    host_.clear();
    port_ = -1;
    path_.clear();
    query_.clear();
    fragment_.clear();
    hasAuthority_ = false;
    hasQuery_ = false;
    hasFragment_ = false;
    hasPassword_ = false;
    authorityValid_ = true;

    std::string rest = uri;

    size_t hash = rest.find('#');
    if (hash != std::string::npos) {
        hasFragment_ = true;
        fragment_ = rest.substr(hash + 1);
        rest.resize(hash);
    }

    size_t question = rest.find('?');
    if (question != std::string::npos) {
        hasQuery_ = true;
        std::string queryText = rest.substr(question + 1);
        rest.resize(question);
        if (!queryText.empty()) {
            size_t start = 0;
            for (;;) {
                size_t end = queryText.find(pairDelimiter_, start);
                std::string pair = queryText.substr(start, end == std::string::npos ? std::string::npos : end - start);
                QueryItem item;
                size_t equals = pair.find(valueDelimiter_);
                if (equals == std::string::npos) {
                    item.key = pair;
                } else {
                    item.key = pair.substr(0, equals);
                    item.value = pair.substr(equals + 1);
                    item.hasValue = true;
                }
                query_.push_back(item);
                if (end == std::string::npos) break;
                start = end + 1;
                if (start == queryText.size()) {
                    query_.push_back(QueryItem());
                    break;
                }
            }
        }
    }

    size_t colon = std::string::npos;
    for (size_t i = 0; i < rest.size(); ++i) {
        char c = rest[i];
        if (c == ':') {
            colon = i;
            break;
        }
        if (c == '/' || c == '?' || c == '#') break;
    }
    if (colon != std::string::npos && colon > 0 && validScheme(rest.substr(0, colon))) {
        scheme_ = rest.substr(0, colon);
        rest.erase(0, colon + 1);
    }

    if (rest.size() >= 2 && rest[0] == '/' && rest[1] == '/') {
        hasAuthority_ = true;
        rest.erase(0, 2);
        size_t slash = rest.find('/');
        std::string authority = slash == std::string::npos ? rest : rest.substr(0, slash);
        path_ = slash == std::string::npos ? std::string() : rest.substr(slash);
        authorityValid_ = splitAuthority(authority, userName_, hasPassword_, password_, host_, port_);
    } else {
        path_ = rest;
    }
}
