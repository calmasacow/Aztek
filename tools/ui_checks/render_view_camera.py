"""Choosing a camera in the Render View's toolbar. Run with --script in an isolated Aztek session. Set CAMERA_RESULT for
the test log.

The camera is chosen as a user does, with the keyboard: setCurrentIndex alone doesn't tell the window it was chosen."""
import os
import time
import traceback
import maya.cmds as cmds
import maya.mel as mel
from PySide6.QtCore import QTimer, Qt
from PySide6.QtGui import QAction
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QComboBox, QLabel


def visible(kind, test):
    return next(w for w in QApplication.allWidgets() if isinstance(w, kind) and w.isVisible() and test(w))


def check():
    try:
        combo = visible(QComboBox, lambda w: w.toolTip() == "The camera to render through")
        window = combo.window()
        status = visible(QLabel, lambda w: "   |   " in w.text() or w.text() == "Idle")
        actions = {a.toolTip() or a.text(): a for a in window.findChildren(QAction)}
        render = actions["Render the current frame"]
        stop = actions["Stop rendering"]
        ipr = actions["IPR: keep rendering as the scene changes"]

        def parts():
            return status.text().split("   |   ")

        def wait(camera, state, why):
            end = time.time() + 30
            while time.time() < end:
                QTest.qWait(40)
                if camera + "Shape" in parts() and parts()[0].startswith(state):
                    return
            raise AssertionError(f"{why}: {status.text()}")

        def choose(camera):
            target = combo.findText(camera)
            assert target >= 0, f"no {camera} in the list"
            chosen = []
            combo.activated.connect(chosen.append)
            while combo.currentIndex() != target:
                before = combo.currentIndex()
                QTest.keyClick(combo, Qt.Key_Down if before < target else Qt.Key_Up)
                assert combo.currentIndex() != before, "the key didn't move the list"
            combo.activated.disconnect(chosen.append)
            assert chosen and chosen[-1] == target, "not chosen as by a user"

        # The list's neighbours, so that each choice is one key press.
        names = [combo.itemText(i) for i in range(1, combo.count())]
        a, b = names[0], names[1]

        # Nothing rendered yet: choosing a camera starts nothing.
        choose(a)
        QTest.qWait(300)
        assert parts()[0] == "Idle", f"a choice rendered on its own: {status.text()}"

        # A finished render starts again through the camera chosen.
        render.trigger()
        wait(a, "Done", "render")
        choose(b)
        wait(b, "Done", "another camera after a finished render")

        # Not after Stop, and Redo goes through the camera chosen last.
        stop.trigger()
        choose(a)
        QTest.qWait(400)
        assert b + "Shape" in parts(), f"a choice after Stop rendered: {status.text()}"
        mel.eval("RedoPreviousRender;")
        wait(a, "Done", "Redo after a choice that didn't render")

        # Interactive: the choice restarts it, and Redo keeps to it.
        ipr.trigger()
        assert ipr.isChecked()
        wait(a, "", "IPR")
        choose(b)
        wait(b, "", "another camera in IPR")
        assert ipr.isChecked(), "the choice ended IPR"
        mel.eval("RedoPreviousRender;")
        QTest.qWait(400)
        wait(b, "", "Redo in IPR")
        ipr.trigger()
        assert not ipr.isChecked()
        choose(a)
        QTest.qWait(400)
        assert b + "Shape" in parts(), f"a choice after IPR ended rendered: {status.text()}"

        message = "PASS"
    except Exception:
        message = traceback.format_exc()
    with open(os.environ["CAMERA_RESULT"], "w") as stream:
        stream.write(message)
    QApplication.quit()


cmds.setAttr("defaultResolution.width", 160)
cmds.setAttr("defaultResolution.height", 100)
cmds.polyCube()
mel.eval("RenderViewWindow;")
QTimer.singleShot(1300, check)
