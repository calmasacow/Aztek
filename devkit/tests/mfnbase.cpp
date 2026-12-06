#include <maya/MFnBase.h>
#include <cstdio>
#include <cstring>
static int failures=0;
static void check(bool ok,const char* w){if(!ok){std::printf("FAIL %s\n",w);++failures;}}
int main(){
    check(std::strcmp(MFnBase::className(),"MFnBase")==0,"class name");
    check(std::strcmp(MFnBase::typeString(MFn::kTransform),"transform")==0,"transform string");
    check(std::strcmp(MFnBase::typeString(MFn::kInvalid),"invalid")==0,"invalid string");
    check(MFnBase::isValid(MFn::kTransform),"valid type");
    check(!MFnBase::isValid(MFn::kInvalid),"invalid type");
    MFnBase base;
    check(base.type()==MFn::kBase,"base type");
    if(failures){std::printf("%d MFnBase checks failed\n",failures);return 1;}
    std::printf("MFnBase checks passed\n");return 0;
}
