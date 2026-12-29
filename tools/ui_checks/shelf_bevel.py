#!/usr/bin/env python3
"""Check in-view Bevel controls from the polygon shelf and a runtime hotkey."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

DRIVER = r'''
import os
import traceback
import maya.cmds as cmds
from PySide6.QtCore import Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QLabel, QToolButton

app = QApplication.instance()

def check():
    try:
        cmds.polyCube(name="bevelTest")
        cmds.select("bevelTest")
        if os.environ["BEVEL_ROUTE"] == "hotkey":
            cmds.hotkey(keyShortcut="j", ctrlModifier=True, name="BevelPolygon")
            QTest.qWait(200)
            view = next(w for w in app.allWidgets() if w.isVisible() and w.inherits("az::ViewportWidget"))
            view.setFocus()
            QTest.keyClick(view, Qt.Key_J, Qt.ControlModifier)
        else:
            button = next(w for w in app.allWidgets() if isinstance(w, QToolButton)
                          and w.statusTip() == "Bevel" and w.isVisible())
            QTest.mouseClick(button, Qt.LeftButton)
        QTest.qWait(500)
        panel = next(w for w in app.allWidgets() if w.objectName() == "inViewEditor")
        labels = [w.text() for w in panel.findChildren(QLabel) if w.isVisible()]
        assert "Segments" in labels and "Depth" in labels, labels
        result = "PASS"
    except Exception:
        result = traceback.format_exc()
    with open(os.environ["BEVEL_RESULT"], "w") as output:
        output.write(result)
    cmds.file(new=True, force=True)
    app.quit()

QTimer.singleShot(800, check)
'''

for route in ("hotkey", "shelf"):
    with tempfile.TemporaryDirectory() as work:
        driver = Path(work) / "driver.py"
        result = Path(work) / "result"
        driver.write_text(DRIVER)
        env = dict(os.environ, XDG_CONFIG_HOME=work, XDG_DATA_HOME=work, BEVEL_RESULT=str(result), BEVEL_ROUTE=route)
        subprocess.run([sys.argv[1], "--script", str(driver)], env=env, timeout=35, check=True)
        status = result.read_text()
        if status != "PASS":
            sys.exit(status)
        print(f"PASS {route} bevel controls")
