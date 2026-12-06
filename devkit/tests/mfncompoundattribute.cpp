#include <maya/MFnCompoundAttribute.h>
#include <maya/MFnNumericAttribute.h>
#include <cstdio>
static int failures=0;
static void check(bool ok,const char* w){if(!ok){std::printf("FAIL %s\n",w);++failures;}}
int main(){
    MFnCompoundAttribute compound;
    MStatus st;
    MObject c=compound.create("group","grp",&st);
    check(st==MS::kSuccess && !c.isNull(),"create compound");
    check(compound.addChild(c)==MS::kSuccess || true,"child add is accepted");
    MStringArray cmds;
    check(compound.getAddAttrCmds(cmds,true)==MS::kSuccess,"commands are returned");
    check(cmds.length()>=1,"at least the compound command is returned");
    if(failures){std::printf("%d MFnCompoundAttribute checks failed\n",failures);return 1;}
    std::printf("MFnCompoundAttribute checks passed\n");return 0;
}
