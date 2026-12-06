#include <maya/MFnMatrixAttribute.h>
#include <maya/MMatrix.h>
#include <maya/MFloatMatrix.h>
#include <cstdio>
static int failures=0;
static void check(bool ok,const char* w){if(!ok){std::printf("FAIL %s\n",w);++failures;}}
int main(){
    MFnMatrixAttribute fn; MStatus st;
    MObject o=fn.create("matrix","mx",MFnMatrixAttribute::kDouble,&st);
    check(st==MS::kSuccess && !o.isNull(),"create matrix attribute");
    MMatrix m; m[1][2]=3.5;
    check(fn.setDefault(m)==MS::kSuccess,"set default");
    MMatrix out;
    check(fn.getDefault(out)==MS::kSuccess && out[1][2]==3.5,"get default");
    MFloatMatrix fout;
    check(fn.getDefault(fout)==MS::kSuccess && fout[1][2]==3.5f,"get float default");
    if(failures){std::printf("%d MFnMatrixAttribute checks failed\n",failures);return 1;}
    std::printf("MFnMatrixAttribute checks passed\n");return 0;
}
