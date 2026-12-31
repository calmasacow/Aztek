#!/usr/bin/env python3
"""The tone curves in resources/OCIO-configs, worked out from the published formulas.

Usage: curves.py

Prints the control points OCIO's curve takes: log2(x + 0.01) of the linear value, and the sRGB encoded result.
"""
import math

OFFSET = 0.01


def neutral(x):
    """The neutral tone curve of Unity's post-processing, white at 5.3, sRGB encoded."""
    a, b, c, d, e, f = 0.2, 0.29, 0.24, 0.272, 0.02, 0.3

    def h(v):
        return (v * (a * v + c * b) + d * e) / (v * (a * v + b) + d * f) - e / f

    white = 1 / h(5.3)
    v = h(x * white) * white
    return v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055


def film(x):
    """Hejl and Dawson's film curve, which gives encoded values, scaled as the reference has it."""
    x = max(0.0, x - 0.004)
    return 1.003 * x * (6.2 * x + 0.5) / (x * (6.2 * x + 1.7) + 0.06)


def points(curve, start=0.0):
    xs = [0.0] + ([start] if start else []) + [start + OFFSET * (2 ** (i * 0.75) - 1) for i in range(1, 19)]
    return "[" + ", ".join(f"{v:.8g}" for x in xs for v in (math.log2(x + OFFSET), curve(x))) + "]"


if __name__ == "__main__":
    print("Unity neutral:", points(neutral))
    print("Stingray:", points(film, 0.004))
