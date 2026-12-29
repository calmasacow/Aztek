# In a fresh default workspace, pass --script a MEL file containing
# python("exec(open('app/tests/right_dock.py').read())");
# Use isolated preferences. The test resizes both docks and exits the app.
from PySide6.QtCore import QEventLoop, QSettings, Qt, QTimer
from PySide6.QtWidgets import QApplication, QDockWidget, QMainWindow


def settle():
    loop = QEventLoop()
    QTimer.singleShot(250, loop.quit)
    loop.exec()


def check_right_dock():
    window = next(w for w in QApplication.topLevelWidgets()
                  if isinstance(w, QMainWindow) and w.findChild(QDockWidget, "channelDock"))
    channel = window.findChild(QDockWidget, "channelDock")
    editor = window.findChild(QDockWidget, "attrDock")
    if editor not in window.tabifiedDockWidgets(channel):
        return False

    width = max(300, channel.minimumSizeHint().width())
    window.resizeDocks([channel], [width], Qt.Horizontal)
    settle()
    narrow = channel.width()
    if narrow > width:
        return False

    editor.raise_()
    settle()
    if editor.width() <= narrow:
        return False
    window.resizeDocks([editor], [width + 50], Qt.Horizontal)
    settle()
    if editor.width() > width + 50 or editor.widget().horizontalScrollBar().maximum() <= 0:
        return False

    channel.raise_()
    settle()
    if channel.width() != narrow:
        return False

    # Restore a width less than one vertical tab bar above the group minimum.
    target = max(channel.minimumSizeHint().width(), editor.minimumSizeHint().width()) + 10
    settings = QSettings()
    key = "docks/attrDockWidth"
    settings.setValue(key, target)
    for _ in range(3):
        editor.raise_()
        settle()
        if editor.width() != target or int(settings.value(key)) != target:
            return False
        channel.raise_()
        settle()
        if channel.width() != narrow:
            return False

    window.showNormal()
    window.resize(window.minimumSizeHint().width() + 40, window.height())
    settle()
    settings.setValue(key, 900)
    editor.raise_()
    settle()
    if editor.width() >= 900 or int(settings.value(key)) != 900:
        return False

    # Beside the Channel Box the editor can be squeezed until the window grows.
    window.resize(950, window.height())
    settle()
    channel.raise_()
    settle()
    settings.setValue(key, 520)
    window.splitDockWidget(channel, editor, Qt.Horizontal)
    editor.show()
    settle()
    if editor.width() >= 520 or channel.visibleRegion().isEmpty():
        return False
    window.resize(1650, window.height() + 40)
    settle()
    if editor.width() != 520 or int(settings.value(key)) != 520:
        return False

    # A small squeeze can arrive after the window resize event.
    window.resize(1700, window.height())
    settle()
    window.resizeDocks([channel, editor], [300, 500], Qt.Horizontal)
    settle()
    if editor.width() != 500 or int(settings.value(key)) != 500:
        return False
    for size in (1400, 1300):
        window.resize(size, window.height())
        settle()
        if int(settings.value(key)) != 500:
            return False
        window.resize(1700, window.height())
        settle()
        if editor.width() != 500 or int(settings.value(key)) != 500:
            return False

    # A deliberate resize still wins.
    window.resizeDocks([editor], [360], Qt.Horizontal)
    settle()
    if editor.width() != 360 or int(settings.value(key)) != 360:
        return False
    window.resize(950, window.height())
    settle()
    if editor.width() >= 360 or int(settings.value(key)) != 360:
        return False
    window.resize(1650, window.height())
    settle()
    return editor.width() == 360 and int(settings.value(key)) == 360


def run():
    status = 1
    try:
        status = 0 if check_right_dock() else 1
    finally:
        QApplication.exit(status)


QTimer.singleShot(1000, run)
