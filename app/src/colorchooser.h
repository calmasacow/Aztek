// The display colour palette as swatches: the chooser layers and drawing overrides use, and Display > Wireframe Color.
#pragma once

#include <QColor>
#include <QColorDialog>
#include <QJsonArray>
#include <QString>
#include <functional>

class QDoubleSpinBox;
class QSpinBox;
class QWidget;

namespace az {

// The colour picker everything opens: Qt's, its number fields swapped for ones that run 0 to 1.0 or 0 to 255 as the
// list under them says, which is remembered. Hue stays in degrees. Qt's rounds a colour to 8 bits, so what the fields
// are given is kept here and read back from here.
class ColorDialog : public QColorDialog {
public:
    ColorDialog(const QColor& start, QWidget* parent, const QString& title, bool alpha = false);
    QColor color() const;
    // Preview an attribute while the picker is open. Only OK adds an undo step.
    bool edit_attribute(QString plug, QJsonArray held, bool display);
    // Red, green and blue from 0 to 1, as typed.
    QJsonArray rgb() const { return QJsonArray{value_[0], value_[1], value_[2]}; }
    double alpha() const { return value_[3]; }
    // What an attribute that holds `held` becomes: the channels left alone keep what they hold, more exact than the
    // picker's or past 0 to 1, and the others take the picker's. `display`: held as shown, not linear.
    QJsonArray over(const QJsonArray& held, bool display) const;

protected:
    bool eventFilter(QObject* o, QEvent* e) override;

private:
    void swap_fields(bool alpha);
    void set_scale(bool bytes);
    void edited(int field, double v);
    void show_values();
    // Takes the hue and saturation picked in Qt's part since they were last read. On black or a grey they change without
    // changing the colour, and Qt says nothing.
    bool take_picked();
    void note_picked();
    void move_channel(int i, double v);
    double value_[4] = {0, 0, 0, 1};
    // Red, green and blue as opened, and which were changed or typed over since.
    double start_[3] = {0, 0, 0};
    bool touched_[3] = {};
    // Hue, saturation and value, each kept where the colour no longer says it (a grey's hue, black's saturation).
    double hsv_[3] = {0, 0, 0};
    // Saturation, value, red, green, blue, alpha.
    QDoubleSpinBox* field_[6] = {};
    // Qt's own hue and saturation fields, which its square of colours keeps in step, and what they last read.
    QSpinBox* qt_[2] = {};
    int noted_[2] = {0, 0};
    // The mouse was used in Qt's square since then.
    bool picked_ = false;
    double top_ = 1.0;
    bool syncing_ = false;
    std::function<void()> preview_;
};

// The colour to open the picker with for an attribute's red, green and blue: each kept in 0 to 1.
QColor picker_start(const QJsonArray& held, bool display);

// Opens it: the colour picked, or an invalid one when cancelled, `rgb` then left as it is.
QColor pick_color(const QColor& start, QWidget* parent, const QString& title, bool alpha = false, QJsonArray* rgb = nullptr);

// A palette entry as the core holds it, so colorIndex edits show.
QColor palette_color(int index);

struct ColorChoice {
    bool accepted = false;
    bool use_rgb = false;
    int index = 0;
    QColor rgb;
};

// Modal: the 32 entries, where 0 is no colour, or an RGB colour.
ColorChoice choose_display_color(QWidget* parent, const QString& title, int index, bool use_rgb, const QColor& rgb);

// Display > Wireframe Color: acts on the selection when Apply is pressed.
void show_wireframe_color_window(QWidget* parent);

} // namespace az
