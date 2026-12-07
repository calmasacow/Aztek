#!/usr/bin/env python3
"""Run under Xvfb with Aztek --script tools/ui_checks/panel_divider.py."""
import os
import subprocess
from traceback import format_exc

from PySide6.QtCore import QPoint
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QWidget


app = QApplication.instance()
main = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")


def drag(*args):
    subprocess.run(["xdotool", *map(str, args)], check=True)
    QTest.qWait(220)


try:
    layout = next(w for w in main.findChildren(QWidget)
                  if w.metaObject().className() == "az::PanelLayout")
    view = next(w for w in layout.findChildren(QWidget)
                if w.isVisible() and w.metaObject().className() == "az::ViewportWidget")
    view.setFocus()
    center = view.mapToGlobal(view.rect().center())
    drag("windowfocus", int(main.winId()), "mousemove", center.x(), center.y(), "keydown", "space")
    north = center - QPoint(0, 200)
    drag("mousemove", north.x(), north.y(), "mousedown", 1)
    drag("mousemove", north.x() + 115, north.y())
    drag("mouseup", 1, "keyup", "space")

    panes = sorted(
        (w for w in layout.findChildren(QWidget)
         if w.isVisible() and w.metaObject().className() == "az::ModelPanel"),
        key=lambda w: w.x(),
    )
    assert len(panes) == 2 and panes[0].y() == panes[1].y(), "Hypershade/Persp did not open"
    left, right = panes
    assert left.findChild(QWidget, "hypershadeSwatches") is not None
    main.resize(main.screen().availableGeometry().width() - 90, 950)
    main.layout().activate()
    QTest.qWait(260)
    before = left.width()
    seam = (left.geometry().right() + right.geometry().left()) // 2
    at = layout.mapToGlobal(QPoint(seam, layout.height() // 2))
    drag("mousemove", at.x(), at.y(), "mousedown", 1)
    drag("mousemove", at.x() + 160, at.y())
    drag("mouseup", 1)
    after = left.width()
    assert after > before + 60, ("Dragging the Hypershade seam did not resize it", before, after)

    # The same ratio follows the pane layout through a Space tap and back.
    view = next(w for w in right.findChildren(QWidget)
                if w.isVisible() and w.metaObject().className() == "az::ViewportWidget")
    view.setFocus()
    center = view.mapToGlobal(view.rect().center())
    drag("mousemove", center.x(), center.y(), "key", "space")
    assert not left.isVisible()
    center = view.mapToGlobal(view.rect().center())
    drag("mousemove", center.x(), center.y(), "key", "space")
    assert left.isVisible() and abs(left.width() - after) <= 2, ("Split size lost", after, left.width())
except Exception:
    os.write(2, format_exc().encode())
    app.exit(1)
else:
    os.write(1, b"Hypershade/Persp divider drag and split-size restoration passed.\n")
    os._exit(0)
