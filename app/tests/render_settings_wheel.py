# Run in a fresh workspace with --script and a MEL file containing
# python("exec(open('app/tests/render_settings_wheel.py').read())");
# This changes render settings and exits the application.
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtGui import QAction
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QComboBox, QDoubleSpinBox, QScrollArea, QSpinBox, QTabWidget


def check_field(panel, tabs, page, kind):
    tabs.setCurrentIndex(page)
    tabs.setFocus()
    QTest.qWait(100)
    area = tabs.currentWidget()
    assert isinstance(area, QScrollArea)
    field = next(w for w in area.findChildren(kind) if w.isVisible() and w.isEnabled())
    bar = area.verticalScrollBar()
    bar.setValue(0)
    area.ensureWidgetVisible(field)
    start = bar.value()
    delta = QPoint(0, -120 if start < bar.maximum() else 120)
    pos = field.mapTo(panel, field.rect().center())
    value = field.currentIndex if kind is QComboBox else field.value
    before = value()
    assert not field.hasFocus()
    QTest.wheelEvent(panel.windowHandle(), pos, delta)
    assert value() == before, (kind, before, value())
    assert not field.hasFocus() and bar.value() != start
    bar.setValue(start)
    field.setFocus(Qt.TabFocusReason)
    assert field.hasFocus()
    QTest.wheelEvent(panel.windowHandle(), pos, delta)
    assert value() != before and bar.value() == start


def run():
    status = 1
    try:
        windows = QApplication.topLevelWidgets()
        actions = [a for w in windows for a in w.findChildren(QAction)]
        next(a for a in actions if a.text() == "Render Settings...").trigger()
        panel = next(w for w in QApplication.topLevelWidgets()
                     if w.objectName() == "renderSettingsWindow")
        panel.resize(520, 400)
        panel.activateWindow()
        QTest.qWait(200)
        tabs = panel.findChild(QTabWidget)
        check_field(panel, tabs, 1, QSpinBox)
        check_field(panel, tabs, 0, QComboBox)
        check_field(panel, tabs, 0, QDoubleSpinBox)
        status = 0
    finally:
        QApplication.exit(status)


QTimer.singleShot(1000, run)
