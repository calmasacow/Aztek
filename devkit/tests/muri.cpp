#include <maya/MURI.h>
#include <maya/MStatus.h>
#include <maya/MString.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(MString(MURI::className()) == "MURI");

    MURI empty;
    CHECK(empty.isEmpty());
    CHECK(!empty.isValid());
    CHECK(empty.asString() == "");
    CHECK(empty.clear() == MS::kSuccess);

    MURI full("foo://username:password@example.com:8042/over/there/index.dtb?type=animal&name=narwhal#nose");
    CHECK(full.isValid());
    CHECK(full.asString() == "foo://username:password@example.com:8042/over/there/index.dtb?type=animal&name=narwhal#nose");
    CHECK(full.getScheme() == "foo");
    CHECK(full.getUserName() == "username");
    CHECK(full.getPassword() == "password");
    CHECK(full.getUserInfo() == "username:password");
    CHECK(full.getHost() == "example.com");
    CHECK(full.getPort() == 8042);
    CHECK(full.getAuthority() == "username:password@example.com:8042");
    CHECK(full.getPath() == "/over/there/index.dtb");
    CHECK(full.getDirectory() == "/over/there/");
    CHECK(full.getFileName() == "index.dtb");
    CHECK(full.getFileName(false) == "index");
    CHECK(full.getFragment() == "nose");
    CHECK(full.getQueryValueDelimiter() == '=');
    CHECK(full.getQueryPairDelimiter() == '&');
    CHECK(full.getQueryItemValue("type") == "animal");
    CHECK(full.getQueryItemValue("name") == "narwhal");
    CHECK(full.getQueryItemValue("missing") == "");
    CHECK(full.getAllQueryItemKeys().length() == 2);
    CHECK(full.getAllQueryItemKeys()[0] == "type");
    CHECK(full.getAllQueryItemKeys()[1] == "name");
    CHECK(full.getAllQueryItemValues("type").length() == 1);
    CHECK(full.getAllQueryItemValues("type")[0] == "animal");

    MURI file("file:///C:/dir/texture.jpg");
    CHECK(file.isValid());
    CHECK(file.getScheme() == "file");
    CHECK(file.getAuthority() == "");
    CHECK(file.getHost() == "");
    CHECK(file.getPort() == -1);
    CHECK(file.getPath() == "/C:/dir/texture.jpg");
    CHECK(file.getDirectory() == "/C:/dir/");
    CHECK(file.getFileName() == "texture.jpg");
    CHECK(file.getFileName(false) == "texture");
    CHECK(file.asString() == "file:///C:/dir/texture.jpg");
    CHECK(MURI::isValidURI("file:///C:/dir/texture.jpg"));
    CHECK(!MURI::isValidURI("C:\\dir\\texture.jpg"));
    CHECK(!MURI::isValidURI(""));
    CHECK(!MURI::isValidURI("//host/path"));
    CHECK(!MURI::isValidURI("foo://host:notaport/path"));
    CHECK(MURI::isValidURI("mailto:user@example.com"));
    CHECK(MURI::isValidURI("foo:bar"));

    MURI built;
    CHECK(built.setScheme("http") == MS::kSuccess);
    CHECK(built.setUserName("u") == MS::kSuccess);
    CHECK(built.setPassword("p") == MS::kSuccess);
    CHECK(built.setHost("h") == MS::kSuccess);
    CHECK(built.setPort(8080) == MS::kSuccess);
    CHECK(built.setPath("/a/b.txt") == MS::kSuccess);
    CHECK(built.setFragment("frag") == MS::kSuccess);
    CHECK(built.isValid());
    CHECK(built.asString() == "http://u:p@h:8080/a/b.txt#frag");
    CHECK(built.setFileName("c.dat") == MS::kSuccess);
    CHECK(built.getPath() == "/a/c.dat");
    CHECK(built.getFileName() == "c.dat");
    CHECK(built.setDirectory("/a/z") == MS::kSuccess);
    CHECK(built.getPath() == "/a/z/c.dat");
    CHECK(built.getDirectory() == "/a/z/");
    CHECK(built.setDirectory("/a/z/") == MS::kSuccess);
    CHECK(built.getPath() == "/a/z/c.dat");
    CHECK(built.setDirectory("") == MS::kSuccess);
    CHECK(built.getPath() == "c.dat");

    MURI authority;
    CHECK(authority.setScheme("http") == MS::kSuccess);
    CHECK(authority.setAuthority("user:pass@host.example:99") == MS::kSuccess);
    CHECK(authority.getUserName() == "user");
    CHECK(authority.getPassword() == "pass");
    CHECK(authority.getHost() == "host.example");
    CHECK(authority.getPort() == 99);
    CHECK(authority.getAuthority() == "user:pass@host.example:99");
    CHECK(authority.setAuthority("[::1]:443") == MS::kSuccess);
    CHECK(authority.getHost() == "[::1]");
    CHECK(authority.getPort() == 443);
    CHECK(authority.setUserInfo("solo") == MS::kSuccess);
    CHECK(authority.getUserInfo() == "solo");
    CHECK(authority.getPassword() == "");
    CHECK(authority.setPort(-1) == MS::kSuccess);
    CHECK(authority.getPort() == -1);
    CHECK(authority.setPort(70000) == MS::kInvalidParameter);
    CHECK(authority.setScheme("1bad") == MS::kInvalidParameter);
    CHECK(authority.setScheme("") == MS::kInvalidParameter);

    MURI query("http://example.com/path?a=1&b=2&a=3");
    CHECK(query.getAllQueryItemKeys().length() == 3);
    CHECK(query.getAllQueryItemValues("a").length() == 2);
    CHECK(query.getAllQueryItemValues("a")[0] == "1");
    CHECK(query.getAllQueryItemValues("a")[1] == "3");
    CHECK(query.getQueryItemValue("a") == "1");
    CHECK(query.removeQueryItem("a") == MS::kSuccess);
    CHECK(query.getQueryItemValue("a") == "3");
    CHECK(query.removeAllQueryItems("a") == MS::kSuccess);
    CHECK(query.getAllQueryItemValues("a").length() == 0);
    CHECK(query.removeQueryItem("a") == MS::kFailure);
    CHECK(query.addQueryItem("c", "4") == MS::kSuccess);
    CHECK(query.asString() == "http://example.com/path?b=2&c=4");
    CHECK(query.setQueryDelimiters(':', ';') == MS::kSuccess);
    CHECK(query.getQueryValueDelimiter() == ':');
    CHECK(query.getQueryPairDelimiter() == ';');
    CHECK(query.setQueryDelimiters('=', '=') == MS::kInvalidParameter);
    CHECK(query.setQueryDelimiters('\0', '&') == MS::kInvalidParameter);

    MURI custom;
    CHECK(custom.setQueryDelimiters(':', ';') == MS::kSuccess);
    CHECK(custom.setURI("x://h/p?a:1;b:2") == MS::kSuccess);
    CHECK(custom.getQueryItemValue("a") == "1");
    CHECK(custom.getQueryItemValue("b") == "2");
    CHECK(custom.asString() == "x://h/p?a:1;b:2");

    MURI roundTrip("scheme://user:pass@host:123/path/to/file.ext?x=1&y=2#frag");
    MURI copied(roundTrip);
    CHECK(copied == roundTrip);
    CHECK(!(copied != roundTrip));
    MURI copiedByMethod;
    CHECK(copiedByMethod.copy(roundTrip) == MS::kSuccess);
    CHECK(copiedByMethod == roundTrip);
    copiedByMethod.setFragment("other");
    CHECK(copiedByMethod != roundTrip);
    MURI assigned;
    assigned = roundTrip;
    CHECK(assigned == roundTrip);
    assigned = MString("http://h/");
    CHECK(assigned.getScheme() == "http");
    CHECK(assigned.getHost() == "h");
    CHECK(assigned.getPath() == "/");

    MURI invalid("//host/path");
    CHECK(!invalid.isValid());
    CHECK(invalid.getScheme() == "");
    CHECK(invalid.asString() == "//host/path");

    CHECK(empty.clear() == MS::kSuccess);
    CHECK(empty.isEmpty());
}
