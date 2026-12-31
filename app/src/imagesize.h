#pragma once
// The image size of Render Settings: how width, height, the two aspect ratios and the resolution follow one another.

#include <algorithm>
#include <cmath>

namespace az {

struct ImageSize {
    double width = 960, height = 540;  // pixels
    double pixel_aspect = 1, device_aspect = 16.0 / 9.0;
    double dpi = 72;
    bool keep_ratio = false;   // Maintain width/height ratio
    bool keep_device = false;  // Maintain ratio: the device aspect, else the pixel aspect
    int units = 0;             // pixels, inches, cm, mm, points, picas

    static double limit(double v) { return std::clamp(std::round(v), 1.0, 32768.0); }

    // How many of the size's units one inch is; 0 for pixels.
    double per_inch() const {
        static const double k[] = {0, 1, 2.54, 25.4, 72, 6};
        return k[std::clamp(units, 0, 5)];
    }
    double shown(double pixels) const { return units > 0 ? pixels / dpi * per_inch() : pixels; }
    double pixels(double shown) const { return units > 0 ? shown / per_inch() * dpi : shown; }

    void set_width(double px) {
        const double ratio = height / width;
        width = limit(px);
        if (keep_ratio) height = limit(width * ratio);
        fit_aspect();
    }
    void set_height(double px) {
        const double ratio = width / height;
        height = limit(px);
        if (keep_ratio) width = limit(height * ratio);
        fit_aspect();
    }
    // The aspect ratio that isn't kept follows the one typed; typing the other one changes the width.
    void set_device_aspect(double v) {
        device_aspect = v;
        if (keep_device) pixel_aspect = v * height / width;
        else width = limit(v * height / pixel_aspect);
    }
    void set_pixel_aspect(double v) {
        pixel_aspect = v;
        if (keep_device) width = limit(device_aspect * height / v);
        else device_aspect = width / height * v;
    }
    // A size in inches or the like stays that size, so its pixels change; a size in pixels stays as it is.
    void set_dpi(double v) {
        const double scale = v / dpi;
        dpi = v;
        if (units == 0) return;
        width = limit(width * scale);
        height = limit(height * scale);
    }

private:
    void fit_aspect() {
        if (keep_device) pixel_aspect = device_aspect * height / width;
        else device_aspect = width / height * pixel_aspect;
    }
};

} // namespace az
