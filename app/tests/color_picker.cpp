// The colour picker's fields on both scales, 0 to 1.0 and 0 to 255. tools/check_app.sh builds and runs it, through
// CMake's AZTEK_TEST_COLOR_PICKER. By hand, on Linux:
// g++ -std=c++20 -fPIC -Iapp/src app/tests/color_picker.cpp app/src/colorchooser.cpp $(pkg-config --cflags --libs Qt6Widgets) -o color_picker
// QT_QPA_PLATFORM=offscreen ./color_picker [0-to-1.png [0-to-255.png]]
#include "colorchooser.h"
#include "host.h"
#include "aztek.h"
#include <QJsonDocument>
#include <QTimer>
#include <QApplication>
#include <QComboBox>
#include <QDoubleSpinBox>
#include <QKeyEvent>
#include <QLabel>
#include <QLineEdit>
#include <QMouseEvent>
#include <QSettings>
#include <QSpinBox>
#include <QTemporaryDir>
#include <cmath>
#include <source_location>

static void require(bool ok, std::source_location at = std::source_location::current()) {
    if (!ok) qFatal("Colour picker check failed at line %u", unsigned(at.line()));
}

// Observe the picker at the host boundary without a scene.
static QJsonArray preview, committed;
static int edits = 0;
extern "C" void aztek_edit_color(const char* plug, const char* rgb, int finish) {
    require(QByteArray(plug) == "material.color");
    if (finish) {
        preview = {};
        if (rgb) {
            ++edits;
            committed = QJsonDocument::fromJson(rgb).array();
        }
    } else {
        preview = QJsonDocument::fromJson(rgb).array();
    }
}

namespace az {
QJsonValue ask(const QString&, const QJsonObject&) { return {}; }
QJsonValue exec(const QString&, const QJsonObject&) { return {}; }
QJsonObject state() { return {}; }
}

// A click at a point of Qt's square of hues and saturations, found by its class.
static void pick(QColorDialog& d, QPoint at) {
    // Laid out, so the square has its size.
    d.show();
    QApplication::processEvents();
    QWidget* square = nullptr;
    for (QWidget* w : d.findChildren<QWidget*>())
        if (QByteArray(w->metaObject()->className()).endsWith("QColorPicker")) square = w;
    require(square);
    const QPointF p(at), g = square->mapToGlobal(p);
    QMouseEvent press(QEvent::MouseButtonPress, p, g, Qt::LeftButton, Qt::LeftButton, Qt::NoModifier);
    QMouseEvent release(QEvent::MouseButtonRelease, p, g, Qt::LeftButton, Qt::NoButton, Qt::NoModifier);
    QApplication::sendEvent(square, &press);
    QApplication::sendEvent(square, &release);
}

static bool near(double a, double b) { return std::abs(a - b) < 1e-6; }

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    QTemporaryDir prefs;
    require(prefs.isValid());
    QSettings::setDefaultFormat(QSettings::IniFormat);
    QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, prefs.path());
    app.setOrganizationName("ColorPickerTest");

    az::ColorDialog d(QColor(255, 128, 0), nullptr, "Color", true);
    auto field = [&](const char* n) {
        auto* f = d.findChild<QDoubleSpinBox*>(QString("color") + n);
        require(f);
        return f;
    };
    auto* scale = d.findChild<QComboBox*>("colorScale");
    // From 0 to 255 until the other is chosen.
    require(scale && scale->currentIndex() == 1);
    require(field("Red")->value() == 255 && field("Green")->value() == 128 && field("Sat")->value() == 255);
    scale->setCurrentIndex(0);
    // One set of fields: of Qt's own, only hue is left.
    int shown = 0;
    for (auto* s : d.findChildren<QSpinBox*>()) shown += !s->isHidden();
    require(shown == 1);
    require(near(field("Red")->value(), 1.0) && near(field("Green")->value(), 0.501961) && near(field("Blue")->value(), 0.0));
    require(near(field("Sat")->value(), 1.0) && near(field("Val")->value(), 1.0) && near(d.alpha(), 1.0));

    // Typed from 0 to 1: the colour follows, and the value is the one typed, not the nearest of 256.
    field("Red")->setValue(0.5);
    field("Blue")->setValue(0.002);
    require(d.currentColor().red() == 128 && d.currentColor().green() == 128);
    require(d.rgb().at(0).toDouble() == 0.5 && d.rgb().at(2).toDouble() == 0.002);

    // Neighbouring 16-bit values stay apart, shown and kept.
    field("Green")->setValue(0.123456);
    require(near(field("Green")->value(), 0.123456) && field("Green")->text().endsWith("123456"));
    require(near(d.rgb().at(1).toDouble(), 0.123456));
    field("Green")->setValue(8091 / 65535.0);
    require(std::lround(d.rgb().at(1).toDouble() * 65535.0) == 8091);
    field("Green")->setValue(128 / 255.0);

    // The other scale shows the same colour and changes nothing.
    scale->setCurrentIndex(1);
    require(field("Red")->value() == 128 && field("Green")->value() == 128 && field("Blue")->value() == 1 && field("Alpha")->value() == 255);
    require(d.rgb().at(0).toDouble() == 0.5 && d.rgb().at(2).toDouble() == 0.002);
    field("Green")->setValue(51);
    require(near(d.rgb().at(1).toDouble(), 0.2) && d.rgb().at(0).toDouble() == 0.5);
    require(d.currentColor().green() == 51);
    if (argc > 2) {
        d.show();
        app.processEvents();
        require(d.grab().save(argv[2]));
    }
    scale->setCurrentIndex(0);
    require(near(field("Green")->value(), 0.2) && near(field("Red")->value(), 0.5));

    // Picked in Qt's part: the channels left alone keep what was typed.
    QColor c = d.currentColor();
    c.setGreen(102);
    d.setCurrentColor(c);
    require(near(field("Green")->value(), 0.4) && d.rgb().at(0).toDouble() == 0.5 && d.rgb().at(2).toDouble() == 0.002);
    field("Alpha")->setValue(0.25);
    require(d.alpha() == 0.25 && d.rgb().at(0).toDouble() == 0.5);

    // Saturation and value: down to grey and black and back, the hue and saturation are still there.
    field("Red")->setValue(0.0);
    field("Green")->setValue(0.5);
    field("Blue")->setValue(0.25);
    field("Sat")->setValue(0.0);
    require(near(d.rgb().at(0).toDouble(), 0.5) && near(d.rgb().at(2).toDouble(), 0.5));
    field("Sat")->setValue(1.0);
    field("Val")->setValue(0.0);
    require(near(d.rgb().at(1).toDouble(), 0.0));
    field("Val")->setValue(1.0);
    require(near(d.rgb().at(0).toDouble(), 0.0) && near(d.rgb().at(1).toDouble(), 1.0) && near(d.rgb().at(2).toDouble(), 0.5));
    if (argc > 1) {
        d.show();
        app.processEvents();
        require(d.grab().save(argv[1]));
    }

    // Picked on black or a grey: Qt's square moves the hue and saturation, which don't show in the colour, and the
    // fields go on from there.
    auto qt_hue = [](az::ColorDialog& p) {
        for (auto* s : p.findChildren<QSpinBox*>())
            if (!s->isHidden()) return s->value();
        return -1;
    };
    auto set = [](az::ColorDialog& p, const char* n, double v) { p.findChild<QDoubleSpinBox*>(QString("color") + n)->setValue(v); };
    auto shown_as = [](az::ColorDialog& p, const char* n) { return p.findChild<QDoubleSpinBox*>(QString("color") + n)->value(); };
    {
        az::ColorDialog black(QColor(0, 0, 0), nullptr, "Color");
        pick(black, QPoint(180, 30));
        const int hue = qt_hue(black);
        require(hue > 0 && black.currentColor() == QColor(0, 0, 0));
        app.processEvents();
        const double sat = shown_as(black, "Sat");
        require(sat > 0.5);
        set(black, "Val", 1.0);
        const QColor got = black.color();
        require(std::abs(got.hue() - hue) <= 1 && std::abs(got.saturationF() - sat) < 0.01 && got.value() == 255);
        // Down to black and picked again: the last pick is the one that counts.
        set(black, "Val", 0.0);
        pick(black, QPoint(60, 30));
        const int next = qt_hue(black);
        require(next != hue);
        set(black, "Val", 1.0);
        require(std::abs(black.color().hue() - next) <= 1);
    }
    {
        az::ColorDialog grey(QColor(128, 128, 128), nullptr, "Color");
        pick(grey, QPoint(180, 10000));
        const int hue = qt_hue(grey);
        require(hue > 0 && grey.currentColor() == QColor(128, 128, 128));
        // Straight away, before the event loop comes round.
        set(grey, "Sat", 1.0);
        require(std::abs(grey.color().hue() - hue) <= 1 && grey.color().value() == 128 && grey.color().saturation() == 255);
        // Our own way down to a grey keeps the hue, though Qt shows none for it.
        set(grey, "Sat", 0.0);
        set(grey, "Val", 0.25);
        set(grey, "Sat", 1.0);
        require(std::abs(grey.color().hue() - hue) <= 2);
        // Down to black by the red, green and blue fields and picked there.
        for (const char* n : {"Red", "Green", "Blue"}) set(grey, n, 0.0);
        pick(grey, QPoint(100, 20));
        const int next = qt_hue(grey);
        set(grey, "Val", 1.0);
        require(std::abs(grey.color().hue() - next) <= 1);
    }

    // The red edge of the square, where Qt's hue reads 0 as it does for any black or white: still a pick.
    for (const bool wait : {false, true}) {
        az::ColorDialog dark(QColor(0, 0, 255), nullptr, "Color");
        set(dark, "Val", 0.0);
        pick(dark, QPoint(10000, 0));
        if (wait) app.processEvents();
        set(dark, "Val", 1.0);
        require(dark.color() == QColor(255, 0, 0));
        az::ColorDialog white(QColor(0, 0, 255), nullptr, "Color");
        set(white, "Sat", 0.0);
        pick(white, QPoint(10000, 10000));
        if (wait) app.processEvents();
        set(white, "Sat", 1.0);
        require(white.color() == QColor(255, 0, 0));
    }

    // Over what an attribute holds: a small step counts, and a channel left alone keeps its own number.
    {
        const QJsonArray held{0.1235, 0.3, 0.7};
        const auto same = [](const QJsonArray& a, const QJsonArray& b) { return a.at(0) == b.at(0) && a.at(1) == b.at(1) && a.at(2) == b.at(2); };
        az::ColorDialog fine(az::picker_start(held, true), nullptr, "Color");
        require(same(fine.over(held, true), held));
        set(fine, "Red", 0.123456);
        require(same(fine.over(held, true), QJsonArray{0.123456, 0.3, 0.7}));
        // One step of the last decimal, and back to the number held.
        set(fine, "Red", 0.123501);
        require(near(fine.over(held, true).at(0).toDouble(), 0.123501) && fine.over(held, true).at(0) != held.at(0));
        set(fine, "Red", 0.1235);
        require(near(fine.over(held, true).at(0).toDouble(), 0.1235));

        // Held linear: the same, through the display's curve.
        az::ColorDialog linear(az::picker_start(held, false), nullptr, "Color");
        require(same(linear.over(held, false), held));
        set(linear, "Red", shown_as(linear, "Red") - 0.00004);
        const QJsonArray darker = linear.over(held, false);
        require(darker.at(0).toDouble() < 0.1235 && darker.at(0).toDouble() > 0.1234 && darker.at(1) == held.at(1) && darker.at(2) == held.at(2));
    }
    // Past 1: kept until its field is used, and then it can go to exactly 1, typed over the 1 shown too.
    for (const bool display : {true, false}) {
        const QJsonArray bright{2.5, 0.5, -0.25};
        az::ColorDialog down(az::picker_start(bright, display), nullptr, "Color");
        set(down, "Green", 0.25);
        require(down.over(bright, display).at(0) == bright.at(0) && down.over(bright, display).at(2) == bright.at(2));
        set(down, "Red", 0.5);
        set(down, "Red", 1.0);
        require(down.over(bright, display).at(0).toDouble() == 1.0 && down.over(bright, display).at(2) == bright.at(2));
        az::ColorDialog typed(az::picker_start(bright, display), nullptr, "Color");
        auto* line = typed.findChild<QDoubleSpinBox*>("colorRed")->findChild<QLineEdit*>();
        line->selectAll();
        QKeyEvent one(QEvent::KeyPress, Qt::Key_1, Qt::NoModifier, "1");
        QApplication::sendEvent(line, &one);
        require(typed.over(bright, display).at(0).toDouble() == 1.0 && typed.over(bright, display).at(1) == bright.at(1));
    }

    // The scale is remembered. Without alpha there is no field for it, and the colour is opaque.
    scale->setCurrentIndex(1);
    az::ColorDialog plain(QColor(10, 20, 30, 40), nullptr, "Color");
    require(plain.findChild<QComboBox*>("colorScale")->currentIndex() == 1);
    require(plain.findChild<QDoubleSpinBox*>("colorBlue")->value() == 30);
    require(!plain.findChild<QDoubleSpinBox*>("colorAlpha") && plain.color().alpha() == 255);
    for (bool accept : {false, true}) {
        az::ColorDialog picker(Qt::red, nullptr, "Color");
        QTimer::singleShot(0, &picker, [&] {
            picker.setCurrentColor(Qt::green);
            require(preview == QJsonArray{0, 1, 0});
            picker.findChild<QDoubleSpinBox*>("colorBlue")->setValue(255);
            require(preview == QJsonArray{0, 1, 1} && edits == 0);
            if (accept) picker.accept();
            else picker.reject();
        });
        require(picker.edit_attribute("material.color", {1, 0, 0}, true) == accept);
        require(preview.isEmpty() && edits == int(accept));
    }
    require(committed == QJsonArray{0, 1, 1});
    return 0;
}
