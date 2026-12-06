#include <maya/MFn.h>
#include <cstdio>
int main(){
    MFn fn;
    (void)fn;
    if (MFn::kTransform == MFn::kInvalid) { std::printf("FAIL type values\n"); return 1; }
    std::printf("MFn checks passed\n");
    return 0;
}
