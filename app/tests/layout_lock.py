# Run with --script app/tests/layout_lock.py and isolated preferences.
# Set workspaces_current to Animation and window/uiLocked to true, then repeat with false.
from PySide6.QtCore import QSettings, QTimer
from PySide6.QtWidgets import QApplication, QDockWidget, QMainWindow, QToolButton


def check():
    window = next(w for w in QApplication.topLevelWidgets()
                  if isinstance(w, QMainWindow) and w.findChild(QDockWidget, "channelDock"))
    lock = window.findChild(QToolButton, "uiLock")
    settings = QSettings()
    assert settings.contains("window/uiLocked")
    locked = settings.value("window/uiLocked", type=bool)
    features = QDockWidget.DockWidgetFeature
    for step, expected in enumerate((locked, not locked, locked)):
        if step:
            lock.click()
        assert lock.isChecked() == expected
        for name in ("channelDock", "workspace_graphEditor"):
            dock = window.findChild(QDockWidget, name)
            assert dock is not None, name
            flags = dock.features()
            assert flags & features.DockWidgetClosable, name
            assert bool(flags & features.DockWidgetMovable) != expected, name
            assert bool(flags & features.DockWidgetFloatable) != expected, name


def run():
    status = 1
    try:
        check()
        status = 0
    finally:
        QApplication.exit(status)


QTimer.singleShot(800, run)
