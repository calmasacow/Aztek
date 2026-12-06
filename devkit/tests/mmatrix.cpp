// Tests the MMatrix accumulation and left scaling operators through the public kit header.
#include <maya/MMatrix.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b) { return std::fabs(a - b) < 1e-12; }

int main() {
    MMatrix a;
    a[0][3] = 2.0;
    a[1][3] = -4.0;
    a[2][3] = 6.0;

    const MMatrix identity;

    MMatrix added = identity;
    MMatrix& addedRef = (added += a);
    check(&addedRef == &added, "operator+= returns the matrix itself");
    check(near(added[0][0], 2.0) && near(added[1][1], 2.0) && near(added[2][2], 2.0) && near(added[3][3], 2.0),
          "operator+= adds every entry, the diagonal included");
    check(near(added[0][3], 2.0) && near(added[1][3], -4.0) && near(added[2][3], 6.0),
          "operator+= keeps the translation it added");

    MMatrix subtracted = a;
    MMatrix& subtractedRef = (subtracted -= a);
    check(&subtractedRef == &subtracted, "operator-= returns the matrix itself");
    check(subtracted == MMatrix() * 0.0, "operator-= takes the matrix to zero when given itself");

    MMatrix twice = identity;
    twice -= identity;
    check(twice == MMatrix() * 0.0, "operator-= removes an identity");

    MMatrix scaled = 3.0 * a;
    check(near(scaled[0][3], 6.0) && near(scaled[1][3], -12.0) && near(scaled[2][3], 18.0),
          "a scale on the left multiplies every entry");
    check(scaled == a * 3.0, "the free scale agrees with the member scale");
    check(1.0 * a == a, "a unit scale leaves the matrix alone");

    MMatrix chained;
    chained += a;
    chained -= a;
    check(chained == identity, "the operators chain back to identity");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MMatrix: all checks passed\n");
    return 0;
}
