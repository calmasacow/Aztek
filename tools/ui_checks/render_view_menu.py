"""Run with --script in an isolated Aztek session. Set MENU_RESULT for the test log."""
import os
import traceback
import maya.cmds as cmds
import maya.mel as mel
from PySide6.QtCore import QTimer, Qt, QPoint
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QComboBox


def menu():
    return next((w for w in QApplication.allWidgets()
                 if w.isVisible() and w.metaObject().className() == "az::MarkingMenu"), None)


def check():
    try:
        image = next(w for w in QApplication.allWidgets() if w.isVisible() and w.objectName() == "renderImage")
        center = image.rect().center()
        QTest.mousePress(image, Qt.RightButton, Qt.NoModifier, center)
        popup = menu()
        assert popup, "no menu while holding right"
        assert popup.property("azMenuLabels") == [
            "Render Region", "Render", "IPR Render", "Snapshot", "Frame Region",
            "Show Region Marquee", "Reset Region Marquee", "Render Settings..."]
        QTest.mouseRelease(popup, Qt.RightButton, Qt.NoModifier, popup.mapFromGlobal(image.mapToGlobal(center)))
        assert menu() is None, "quick release left a menu open"
        QTest.mousePress(image, Qt.RightButton, Qt.AltModifier, center)
        assert menu() is None, "Alt zoom opened the menu"
        QTest.mouseRelease(image, Qt.RightButton, Qt.AltModifier, center)

        def press():
            QTest.mousePress(image, Qt.RightButton, Qt.NoModifier, center)
            popup = menu()
            assert popup
            return popup, popup.mapFromGlobal(image.mapToGlobal(center))

        popup, origin = press()
        QTest.mouseMove(popup, origin + QPoint(0, 55))
        QTest.qWait(500)
        sub = menu()
        assert sub and sub != popup, "missing Snapshot camera list"
        QTest.mouseRelease(sub, Qt.RightButton, Qt.NoModifier,
                           sub.mapFromGlobal(image.mapToGlobal(center + QPoint(0, 79))))
        assert menu() is None
        camera = next(w for w in QApplication.allWidgets() if isinstance(w, QComboBox) and w.toolTip() == "The camera to render through")
        assert camera.currentIndex() > 0, "snapshot camera not selected"
        QTest.qWait(450)
        wire = image.grab().toImage()
        images = []
        # The four list rows begin 88 px below the centre at a 20 px pitch.
        for y in (138, 98, 118, 118):
            popup, origin = press()
            QTest.mouseMove(popup, origin + QPoint(0, y))
            QTest.mouseRelease(popup, Qt.RightButton, Qt.NoModifier, origin + QPoint(0, y))
            assert menu() is None
            QTest.qWait(100)
            images.append(image.grab().toImage())
        assert images[0] != wire, "reset did not show a marquee"
        assert images[1] != images[2] and images[1] == images[3], "marquee toggle"
        for x in (-85, 85):
            popup, origin = press()
            QTest.mouseMove(popup, origin + QPoint(x, 0))
            QTest.qWait(500)
            sub = menu()
            assert sub and sub != popup, "camera submenu"
            assert "persp" in sub.property("azMenuLabels")
            camera.setCurrentIndex(0)
            QTest.mouseRelease(sub, Qt.RightButton, Qt.NoModifier, sub.rect().center())
            assert camera.currentIndex() > 0, "render camera not selected"
            assert menu() is None
            QTest.qWait(450)

        message = "PASS"
    except Exception:
        message = traceback.format_exc()
    with open(os.environ["MENU_RESULT"], "w") as stream:
        stream.write(message)
    QApplication.quit()


cmds.setAttr("defaultResolution.width", 160)
cmds.setAttr("defaultResolution.height", 100)
cmds.polyCube()
mel.eval("RenderViewWindow;")
QTimer.singleShot(1300, check)
