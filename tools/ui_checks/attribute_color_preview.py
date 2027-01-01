"""Set AZTEK_COLOR_RESULT to an output path and run with AppRun --script under Xvfb with fresh preferences."""
import os
from pathlib import Path
import traceback

import maya.cmds as cmds
import maya.mel as mel
from PySide6.QtCore import QTimer
from PySide6.QtTest import QTest
from PySide6.QtGui import QColor
from PySide6.QtWidgets import QApplication, QColorDialog, QDoubleSpinBox, QTabWidget, QWidget

app = QApplication.instance()
result = Path(os.environ["AZTEK_COLOR_RESULT"])
plug = "lambert1.color"
errors = []


def check(red, green, blue):
    actual = cmds.getAttr(plug)[0]
    assert all(abs(a - b) < 1e-5 for a, b in zip(actual, (red, green, blue))), actual


def edit(accept, button):
    dialog = app.activeModalWidget()
    try:
        assert isinstance(dialog, QColorDialog)
        dialog.setCurrentColor(QColor(0, 255, 0))
        check(0, 1, 0)
        QTest.qWait(150)
        assert button.isVisible(), "editor rebuilt during preview"
        check(0, 1, 0)
        blue = dialog.findChild(QDoubleSpinBox, "colorBlue")
        blue.setValue(blue.maximum())
        check(0, 1, 1)
        if accept:
            dialog.accept()
            return
    except Exception:
        errors.append(traceback.format_exc())
    dialog.reject()


def run():
    try:
        window = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")
        def keys():
            return cmds.keyframe("lambert1.colorR", query=True, timeChange=True)

        for animated in (False, True):
            if animated:
                cmds.setKeyframe("lambert1.colorR", time=1, value=1)
                cmds.currentTime(5)
                cmds.autoKeyframe(state=True)
                QTest.qWait(150)
            for enabled, accept in ((True, False), (False, False), (True, True)):
                cmds.undoInfo(stateWithoutFlush=enabled)
                depth = cmds.undoInfo(query=True, length=True)
                tabs = window.findChild(QTabWidget, "aeTabs")
                tabs.setCurrentIndex(next(i for i in range(tabs.count()) if tabs.tabText(i) == "lambert1"))
                button = next(w for w in tabs.currentWidget().findChildren(QWidget, "colorSwatch")
                              if "#ff0000" in w.styleSheet().lower())
                QTimer.singleShot(100, lambda: edit(accept, button))
                button.click()
                assert not errors, errors
                assert cmds.undoInfo(query=True, state=True) == enabled
                assert cmds.undoInfo(query=True, length=True) == depth + int(accept)
                if accept:
                    check(0, 1, 1)
                    if animated:
                        assert keys() == [1, 5], keys()
                    cmds.undo()
                    check(1, 0, 0)
                    cmds.redo()
                    check(0, 1, 1)
                    if animated:
                        assert keys() == [1, 5], keys()
                    cmds.undo()
                check(1, 0, 0)
                if animated:
                    assert keys() == [1], keys()
                QTest.qWait(150)
        result.write_text("Live color, Cancel and one-step undo passed")
        app.exit(0)
    except Exception:
        result.write_text(traceback.format_exc())
        app.exit(1)


cmds.polyCube(name="testCube")
cmds.setAttr(plug, 1, 0, 0, type="double3")
cmds.select("testCube")
mel.eval("AttributeEditor")
QTimer.singleShot(500, run)
