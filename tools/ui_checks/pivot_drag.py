"""Run with AppRun --script tools/ui_checks/pivot_drag.py on an isolated display."""
import os
import traceback

import maya.cmds as cmds
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QLabel


def check():
    try:
        widgets = QApplication.allWidgets()
        view = next(w for w in widgets if w.isVisible() and w.inherits("az::ViewportWidget"))
        view.setFocus()
        QTest.keyClick(view, Qt.Key_R)
        label = next(w for w in widgets if isinstance(w, QLabel) and w.isVisible()
                     and w.property("attr") in ("scaleX", "sx"))
        QTest.mouseClick(label, Qt.LeftButton)
        view.setFocus()

        def drag():
            start = QPoint(view.width() // 4, view.height() // 3)
            end = start + QPoint(60, 0)
            QTest.mousePress(view, Qt.MiddleButton, pos=start)
            QTest.mouseMove(view, end)
            QTest.mouseRelease(view, Qt.MiddleButton, pos=end)
            QTest.qWait(100)

        QTest.keyClick(view, Qt.Key_D)
        drag()
        scale = cmds.getAttr("box.sx")
        rotate = cmds.xform("box", q=True, rp=True)
        pivot = cmds.xform("box", q=True, sp=True)
        os.write(2, f"Edit Pivot {scale} {rotate} {pivot}\n".encode())
        assert scale == 1.0 and rotate == pivot and any(pivot)
        QTest.keyClick(view, Qt.Key_D)
        QTest.keyPress(view, Qt.Key_D)
        QTest.qWait(320)
        drag()
        QTest.keyRelease(view, Qt.Key_D)
        assert cmds.getAttr("box.sx") == scale
        moved = cmds.xform("box", q=True, sp=True)
        assert moved != pivot and moved == cmds.xform("box", q=True, rp=True)

        # The selected channel takes middle drags again after D is released.
        drag()
        assert cmds.getAttr("box.sx") != scale
        assert cmds.xform("box", q=True, sp=True) == moved
        os.write(2, b"PASS pivot drag\n")
        QApplication.exit(0)
    except Exception:
        os.write(2, traceback.format_exc().encode())
        QApplication.exit(1)


cmds.polyCube(name="box")
cmds.select("box")
QTimer.singleShot(900, check)
