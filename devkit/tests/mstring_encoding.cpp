#include <maya/MString.h>
#include <cstdio>
#include <cstring>
static int failures=0;
static void check(bool ok,const char* w){if(!ok){std::printf("FAIL %s\n",w);++failures;}}
int main(){
    MString s;
    check(s.setUTF8("hello")==MS::kSuccess && std::strcmp(s.asChar(),"hello")==0,"UTF8 set");
    const wchar_t w[] = {L'w',L'o',L'r',L'l',L'd',L'\0'};
    check(s.setWChar(w)==MS::kSuccess && std::strcmp(s.asChar(),"world")==0,"wide set");
    check(s.setWChar(w,3)==MS::kSuccess && std::strcmp(s.asChar(),"wor")==0,"wide set with length");
    check(s.setUTF8(0)==MS::kInvalidParameter,"null UTF8 is rejected");
    if(failures){std::printf("%d MString encoding checks failed\n",failures);return 1;}
    std::printf("MString encoding checks passed\n");return 0;
}
