#include <maya/MFnStringArrayData.h>
#include <cstdio>
#include <cstring>
static int failures=0;
static void check(bool ok,const char* w){if(!ok){std::printf("FAIL %s\n",w);++failures;}}
int main(){
    MStringArray a; a.append("one"); a.append("two");
    MFnStringArrayData fn; MStatus st;
    MObject o=fn.create(a,&st);
    check(st==MS::kSuccess && fn.length()==2,"create and length");
    check(std::strcmp(fn[1].asChar(),"two")==0,"indexed read");
    check(fn.set("three",1)==MS::kSuccess && std::strcmp(fn[1].asChar(),"three")==0,"indexed set");
    const MFnStringArrayData& cf=fn;
    check(std::strcmp(cf[0].asChar(),"one")==0,"const indexed read");
    if(failures){std::printf("%d MFnStringArrayData checks failed\n",failures);return 1;}
    std::printf("MFnStringArrayData checks passed\n");return 0;
}
