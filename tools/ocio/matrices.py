#!/usr/bin/env python3
"""The matrices in resources/OCIO-configs, worked out from the published primaries.

Usage: matrices.py

Prints each set of RGB primaries into ACES2065-1, adapted from D65 to the ACES white by Bradford, and CIE XYZ (D65) into
AdobeRGB for its display, as OCIO writes a 4x4 matrix.
"""
D65 = (0.3127, 0.3290)
ACES_WHITE = (0.32168, 0.33767)
AP0 = ((0.7347, 0.2653), (0.0, 1.0), (0.0001, -0.0770))
RGB = {
    "Rec.709 (sRGB)": ((0.64, 0.33), (0.30, 0.60), (0.15, 0.06)),
    "P3": ((0.680, 0.320), (0.265, 0.690), (0.150, 0.060)),
    "AdobeRGB": ((0.64, 0.33), (0.21, 0.71), (0.15, 0.06)),
    "Rec.2020": ((0.708, 0.292), (0.170, 0.797), (0.131, 0.046)),
}
# Sets with a white or an adaptation of their own: S-Gamut taken with the ACES white, as the reference has
# it, Sharp RGB, and P3 with the white of cinema projectors.
DCI_WHITE = (0.314, 0.351)
S_GAMUT = ((0.730, 0.280), (0.140, 0.855), (0.100, -0.050))
SHARP = ((0.6898, 0.3206), (0.0736, 0.9003), (0.1166, 0.0374))
BRADFORD = [[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]]


def mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(len(b[0]))] for i in range(3)]


def inverse(m):
    (a, b, c), (d, e, f), (g, h, i) = m
    det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    return [[(e * i - f * h) / det, (c * h - b * i) / det, (b * f - c * e) / det],
            [(f * g - d * i) / det, (a * i - c * g) / det, (c * d - a * f) / det],
            [(d * h - e * g) / det, (b * g - a * h) / det, (a * e - b * d) / det]]


def xyz(x, y):
    return [x / y, 1.0, (1.0 - x - y) / y]


def to_xyz(primaries, white):
    m = [list(r) for r in zip(*[[x, y, 1.0 - x - y] for x, y in primaries])]
    s = mul(inverse(m), [[v] for v in xyz(*white)])
    return [[m[i][j] * s[j][0] for j in range(3)] for i in range(3)]


def adapt(source, target):
    a, b = (mul(BRADFORD, [[v] for v in xyz(*w)]) for w in (source, target))
    scale = [[b[i][0] / a[i][0] if i == j else 0.0 for j in range(3)] for i in range(3)]
    return mul(inverse(BRADFORD), mul(scale, BRADFORD))


def written(m):
    return "[" + ", ".join(f"{v:.12g}" for r in [*(row + [0.0] for row in m), [0.0, 0.0, 0.0, 1.0]] for v in r) + "]"


def to_ap0(primaries, white):
    return mul(mul(inverse(to_xyz(AP0, ACES_WHITE)), adapt(white, ACES_WHITE)), to_xyz(primaries, white))


from_xyz = mul(inverse(to_xyz(AP0, ACES_WHITE)), adapt(D65, ACES_WHITE))
if __name__ == "__main__":
    for name, primaries in RGB.items():
        print(f"{name} to ACES2065-1: {written(mul(from_xyz, to_xyz(primaries, D65)))}")
    print(f"S-Gamut to ACES2065-1: {written(to_ap0(S_GAMUT, ACES_WHITE))}")
    print(f"DCI-P3 to ACES2065-1: {written(to_ap0(RGB['P3'], DCI_WHITE))}")
    print(f"Sharp RGB to ACES2065-1: {written(to_ap0(SHARP, (1 / 3, 1 / 3)))}")
    print(f"CIE XYZ (D65) to ACES2065-1: {written(from_xyz)}")
    print(f"CIE XYZ (D65) to AdobeRGB: {written(inverse(to_xyz(RGB['AdobeRGB'], D65)))}")
