"""Check Theme Editor dismissal and reopening with the bundled Aztek launcher."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

if "AZTEK_THEME_REOPEN_PROBE" in os.environ:
    import traceback

    from PySide6.QtCore import QTimer, Qt
    from PySide6.QtGui import QPalette
    from PySide6.QtTest import QTest
    from PySide6.QtWidgets import QApplication, QComboBox, QListWidget, QPushButton

    app = QApplication.instance()

    def visible_editors():
        return [w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Theme Editor"]

    def check():
        box = next(w for w in app.allWidgets() if isinstance(w, QComboBox) and w.objectName() == "themeBox")
        index = box.findData("#editor")
        assert index >= 0
        highlight = lambda: app.palette().color(QPalette.Highlight).name()
        original = highlight()
        for dismiss in ("button", "Escape", "window"):
            box.setCurrentIndex(index)
            box.activated.emit(index)
            app.processEvents()
            editor, = visible_editors()
            themes = editor.findChild(QListWidget)
            for row in range(themes.count()):
                themes.setCurrentRow(row)
                if highlight() != original:
                    break
            assert highlight() != original, "Theme selection should preview a different palette"
            if dismiss == "button":
                button = next(b for b in editor.findChildren(QPushButton) if b.text() == "Close")
                QTest.mouseClick(button, Qt.LeftButton)
            elif dismiss == "Escape":
                QTest.keyClick(editor, Qt.Key_Escape)
            else:
                assert editor.close()
            app.processEvents()
            assert not visible_editors(), dismiss
            assert highlight() == original, dismiss
        box.activated.emit(index)
        assert len(visible_editors()) == 1

    def run():
        try:
            check()
        except BaseException:
            os.write(2, traceback.format_exc().encode())
            os._exit(1)
        os._exit(0)

    QTimer.singleShot(0, run)
else:
    with tempfile.TemporaryDirectory(prefix="aztek-theme-reopen-") as path:
        env = dict(os.environ, AZTEK_THEME_REOPEN_PROBE="1", XDG_CONFIG_HOME=path,
                   AZTEK_PREFS=path, AZTEK_APP_DIR=path, XDG_DATA_HOME=path)
        env.setdefault("QT_QPA_PLATFORM", "offscreen")
        subprocess.run([str(Path(sys.argv[1]).resolve()), "--script", str(Path(__file__).resolve())],
                       env=env, check=True, timeout=30)
        print("Theme Editor reopens and restores the preview after Close, Escape, and window close.")
