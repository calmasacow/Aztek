// Keeps the pointer cursor unchanged when a held key enables a disabled numeric field. Enabling a QDoubleSpinBox
// lets Qt put its inner line edit's I-beam cursor on the top-level window; the disabled field showed the arrow, so
// hold the field at the arrow for the duration of the hold and put its own cursors back afterwards.
#pragma once
#include <QCursor>
#include <QLineEdit>
#include <QVariant>
#include <QWidget>

namespace az {

inline void hold_step_field_cursor(QWidget* field) {
    if (!field || field->property("azStepCursorHeld").toBool() || field->isEnabled()) return;
    QVariantMap saved;
    saved.insert("field", QVariant::fromValue(field->cursor()));
    if (auto* edit = field->findChild<QLineEdit*>()) saved.insert("edit", QVariant::fromValue(edit->cursor()));
    field->setProperty("azStepCursorSaved", saved);
    field->setCursor(Qt::ArrowCursor);
    if (auto* edit = field->findChild<QLineEdit*>()) edit->setCursor(Qt::ArrowCursor);
    field->setProperty("azStepCursorHeld", true);
}

inline void release_step_field_cursor(QWidget* field) {
    if (!field || !field->property("azStepCursorHeld").toBool()) return;
    const QVariantMap saved = field->property("azStepCursorSaved").toMap();
    if (saved.contains("field")) field->setCursor(saved.value("field").value<QCursor>());
    if (auto* edit = field->findChild<QLineEdit*>())
        if (saved.contains("edit")) edit->setCursor(saved.value("edit").value<QCursor>());
    field->setProperty("azStepCursorHeld", false);
    field->setProperty("azStepCursorSaved", QVariant());
}

} // namespace az
