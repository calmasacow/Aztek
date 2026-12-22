#!/usr/bin/env python3
"""Check Ctrl+Shift+right-click on the viewport for Move, Rotate, Scale and the no-selection fallback.

Run with the built app:
    aztek --script tools/ui_checks/manip_marking_menu.py
(or under xvfb-run when no display is available).
"""
import os
from traceback import format_exc

from maya import cmds, mel
from PySide6.QtCore import QEvent, QPoint, QPointF, Qt
from PySide6.QtGui import QMouseEvent
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QWidget


app = QApplication.instance()
main = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")

MOVE_MENU = {
    "Symmetry", "Component", "Snap", "Select", "Axis", "World", "Object", "Keep Spacing",
    "Selection Constraints", "Transform Constraints", "Shift Extrude", "Shift Duplicate",
    "Preserve UVs", "Preserve Children", "Tweak Mode", "Update Triad", "Move Options",
}
ROTATE_MENU = {
    "Symmetry", "Component", "Snap", "Select", "Axis", "World", "Object",
    "Selection Constraints", "Transform Constraints", "Shift Extrude", "Shift Duplicate",
    "Preserve UVs", "Preserve Children", "Tweak Mode", "Rotate Options",
}
SCALE_MENU = {
    "Symmetry", "Component", "Snap", "Select", "Axis", "World", "Object",
    "Selection Constraints", "Transform Constraints", "Shift Extrude", "Shift Duplicate",
    "Preserve UVs", "Preserve Children", "Tweak Mode", "Prevent Negative Scale", "Scale Options",
}
SELECTION_MENU = {
    "Symmetry", "Lasso", "Select", "Paint Select", "Selection Constraints", "Transform Constraints",
}


def visible_menu():
    return [w for w in main.findChildren(QWidget)
            if w.isVisible() and w.metaObject().className() == "az::MarkingMenu"]


def open_ctrl_shift_menu(view):
    main.raise_()
    main.activateWindow()
    view.setFocus()
    local = QPointF(view.width() / 2, view.height() / 2)
    global_pos = QPointF(view.mapToGlobal(local.toPoint()))
    press = QMouseEvent(QEvent.MouseButtonPress, local, global_pos, Qt.RightButton, Qt.RightButton,
                        Qt.ControlModifier | Qt.ShiftModifier)
    QApplication.sendEvent(view, press)
    QTest.qWait(200)
    menus = visible_menu()
    assert len(menus) == 1, f"expected one MarkingMenu, found {len(menus)}"
    labels = set(menus[0].property("azMenuLabels") or [])
    menus[0].close()
    QTest.qWait(120)
    assert not visible_menu(), "MarkingMenu did not close"
    return labels


def check(name, actual, expected):
    missing = sorted(expected - actual)
    extra = sorted(actual - expected)
    assert not missing and not extra, f"{name}: missing {missing}, unexpected {extra}"


try:
    QTest.qWait(500)
    cmds.file(new=True, force=True)
    cmds.polyCube(name="pCube1")
    view = next(w for w in main.findChildren(QWidget)
                if w.isVisible() and w.metaObject().className() == "az::ViewportWidget")

    for command, expected in (("MoveTool", MOVE_MENU), ("RotateTool", ROTATE_MENU), ("ScaleTool", SCALE_MENU)):
        cmds.select("pCube1", replace=True)
        mel.eval(command + ";")
        QTest.qWait(150)
        check(command + " Ctrl+Shift+right-click", open_ctrl_shift_menu(view), expected)

    # No selection, with a transform tool active: the reduced selection menu.
    cmds.select(clear=True)
    mel.eval("MoveTool;")
    QTest.qWait(150)
    check("Move with no selection", open_ctrl_shift_menu(view), SELECTION_MENU)

    # A non-transform tool with a selection: the reduced selection menu too.
    cmds.select("pCube1", replace=True)
    mel.eval("SelectTool;")
    QTest.qWait(150)
    check("Select tool with selection", open_ctrl_shift_menu(view), SELECTION_MENU)
except Exception:
    os.write(2, format_exc().encode())
    app.exit(1)
else:
    os.write(1, b"Ctrl+Shift+right-click Move, Rotate, Scale and selection fallback menus passed.\n")
    os._exit(0)
