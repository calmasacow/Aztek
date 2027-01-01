#!/usr/bin/env python3
"""Channel Box pick, tool-change and middle-drag regression check (issue #2236).

Usage: channel_box_middle_mouse.py build/Aztek/AppRun

Runs on an X display; without one, run with QT_QPA_PLATFORM=offscreen and AZTEK_VIEWPORT=opengl.
Edits an attribute in the Channel Box, clicks in the viewport, and checks that a same-object click keeps the picked
channel and its highlight so the next middle drag still slides it, while a click, marquee or double-click that changes
the selection lets the pick go. Changing the active tool deselects the picked channel so the active manipulator takes
the next middle drag. Locked and non-holdable channels do not take the middle-drag slider, and the Channel Box slider
itself still works while its channel stays picked.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = Path(tempfile.mkdtemp(prefix="aztek_channel_box_middle_"))
result = work / "result.txt"
driver = work / "driver.py"
mel = work / "driver.mel"

driver.write_text(r'''
import json
import os
import time
import traceback
import _aztek
from PySide6 import QtCore, QtGui, QtWidgets
from PySide6.QtTest import QTest
import maya.cmds as cmds
import maya.mel as mel

RESULT = os.environ["CHANNEL_MIDDLE_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []


def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")


def check(name, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(name)


def wait(ms=160):
    QTest.qWait(ms)
    app.processEvents()


def mel_q(expr):
    return mel.eval(expr + ";")


def main_window():
    return next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")


def viewport(w):
    return next(v for v in w.findChildren(QtWidgets.QWidget)
                if v.isVisible() and v.metaObject().className() == "az::ViewportWidget")


def channel_label(w, attr):
    return next(l for l in w.findChildren(QtWidgets.QLabel)
                if l.isVisible() and l.objectName() == "channelName" and l.property("attr") == attr)


def channel_field(w, attr):
    return next(f for f in w.findChildren(QtWidgets.QLineEdit)
                if f.isVisible() and f.property("attr") == attr and f.objectName().startswith("channel"))


def input_node_button(w, node):
    return next((b for b in w.findChildren(QtWidgets.QPushButton)
                 if b.isVisible() and b.objectName() == "channelNodeButton" and b.text() == node), None)


def input_label(w, attr):
    return next((l for l in w.findChildren(QtWidgets.QLabel)
                 if l.isVisible() and l.objectName() == "channelName"
                 and l.property("attr") == attr and l.property("inputPlug")), None)


def picks():
    return list(mel_q("channelBox -q -selectedMainAttributes mainChannelBox") or [])


def history_picks():
    return list(mel_q("channelBox -q -selectedHistoryAttributes mainChannelBox") or [])


def output_picks():
    return list(mel_q("channelBox -q -selectedOutputAttributes mainChannelBox") or [])


def edit_field(w, attr, text):
    f = channel_field(w, attr)
    QTest.mouseClick(f, QtCore.Qt.LeftButton)
    wait(160)
    f.selectAll()
    QTest.keyClicks(f, text)
    QTest.keyClick(f, QtCore.Qt.Key_Return)
    wait(360)


def click_view(v, pos=None, mods=QtCore.Qt.NoModifier):
    if pos is None:
        pos = v.rect().center()
    QTest.mouseClick(v, QtCore.Qt.LeftButton, mods, pos)
    wait(260)


def send(view, kind, x, y, button, buttons, mods=QtCore.Qt.NoModifier):
    local = QtCore.QPointF(float(x), float(y))
    glob = QtCore.QPointF(view.mapToGlobal(QtCore.QPoint(int(x), int(y))))
    ev = QtGui.QMouseEvent(kind, local, glob, button, buttons, mods)
    QtWidgets.QApplication.sendEvent(view, ev)
    app.processEvents()


def alive(widget):
    try:
        return widget is not None and widget.isVisible()
    except RuntimeError:
        return False


def activate(w):
    w.activateWindow()
    w.raise_()
    QtWidgets.QApplication.setActiveWindow(w)
    wait(120)


def ensure_visible(widget):
    parent = widget.parentWidget() if widget is not None else None
    while parent is not None:
        if isinstance(parent, QtWidgets.QScrollArea):
            parent.ensureWidgetVisible(widget, 0, 0)
            wait(140)
            return
        parent = parent.parentWidget()


def drag_label(w, start_label, end_label, hold_ms=180):
    start = start_label.rect().center()
    end_global = QtCore.QPointF(end_label.mapToGlobal(end_label.rect().center()))
    QTest.mousePress(start_label, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, start)
    wait(hold_ms)
    if alive(start_label):
        local = QtCore.QPointF(start_label.mapFromGlobal(end_global.toPoint()))
        move = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, local, end_global,
                                 QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(start_label, move)
        app.processEvents()
    if alive(start_label):
        QTest.mouseRelease(start_label, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, start)
    wait(240)


def drag_middle(w, dx, dy, start=None):
    v = viewport(w)
    v.setFocus()
    wait(80)
    if start is None:
        x0, y0 = v.width() * 0.25, v.height() * 0.25
    else:
        x0, y0 = start
    send(v, QtCore.QEvent.MouseButtonPress, x0, y0, QtCore.Qt.MiddleButton, QtCore.Qt.MiddleButton)
    for i in range(1, 5):
        send(v, QtCore.QEvent.MouseMove, x0 + dx * i / 4, y0 + dy * i / 4, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
    send(v, QtCore.QEvent.MouseButtonRelease, x0 + dx, y0 + dy, QtCore.Qt.MiddleButton, QtCore.Qt.NoButton)
    wait(240)


def drag_rotate(w, dx=120):
    v = viewport(w)
    drag_middle(w, dx, 0, (v.width() * 0.5, v.height() * 0.5 + 140.0))


def manip_handle(w, attr):
    v = viewport(w)
    data = json.loads(_aztek.node_manip_widget(int(v.property("viewId"))))
    return next((h for h in data.get("handles", [])
                 if h.get("attr") == attr and h.get("screenLogical")), None)


def menu_action(menu, label):
    for action in menu.actions():
        if action.text().replace("&", "") == label:
            return action
        if action.menu() is not None:
            found = menu_action(action.menu(), label)
            if found is not None:
                return found
    return None


def main_channel_box(w):
    return next((x for x in w.findChildren(QtWidgets.QWidget)
                 if x.isVisible() and x.objectName() == "channelBox" and
                 x.property("azControl") == "mainChannelBox"), None)


def channel_box_button(cb, object_name):
    return next((b for b in cb.findChildren(QtWidgets.QToolButton)
                 if b.objectName() == object_name), None)


def channel_menu_action(w, label):
    cb = main_channel_box(w)
    if cb is None:
        return None
    edit = next((m for m in cb.findChildren(QtWidgets.QMenu)
                 if m.title().replace("&", "") == "Edit"), None)
    if edit is None:
        return None
    edit.aboutToShow.emit()
    wait(120)
    return menu_action(edit, label)


def channel_edit_action(w, label):
    return channel_menu_action(w, label)


def rename_in_dialog(name):
    for top in app.topLevelWidgets():
        if isinstance(top, QtWidgets.QInputDialog) and top.isVisible():
            top.setTextValue(name)
            top.accept()
            return


def drag_left(w, dx, dy, start=None):
    v = viewport(w)
    v.setFocus()
    wait(80)
    if start is None:
        x0, y0 = v.width() * 0.5, v.height() * 0.5
    else:
        x0, y0 = start
    send(v, QtCore.QEvent.MouseButtonPress, x0, y0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
    for i in range(1, 5):
        send(v, QtCore.QEvent.MouseMove, x0 + dx * i / 4, y0 + dy * i / 4, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
    send(v, QtCore.QEvent.MouseButtonRelease, x0 + dx, y0 + dy, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
    wait(280)


def drag_rect(w, start, end):
    v = viewport(w)
    v.setFocus()
    wait(80)
    x0, y0 = (start.x(), start.y()) if hasattr(start, "x") else start
    x1, y1 = (end.x(), end.y()) if hasattr(end, "x") else end
    send(v, QtCore.QEvent.MouseButtonPress, x0, y0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
    for i in range(1, 5):
        send(v, QtCore.QEvent.MouseMove, x0 + (x1 - x0) * i / 4, y0 + (y1 - y0) * i / 4,
             QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
    send(v, QtCore.QEvent.MouseButtonRelease, x1, y1, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
    wait(280)


def ortho_screen(v, wx, wy, width=20.0):
    aspect = max(1, v.width()) / max(1, v.height())
    px = (wx / width + 0.5) * v.width()
    py = (0.5 - wy / (width / aspect)) * v.height()
    return QtCore.QPoint(int(round(px)), int(round(py)))


def ten_left_moves(v):
    v.setFocus()
    wait(80)
    x0, y0 = v.width() * 0.25, v.height() * 0.25
    start = time.perf_counter()
    for i in range(10):
        send(v, QtCore.QEvent.MouseMove, x0 + i * 2.0, y0 + i, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(1)
    return (time.perf_counter() - start) * 1000.0


def run():
    try:
        w = main_window()
        w.resize(1700, 1050)
        w.show()
        wait(500)
        cmds.file(new=True, force=True)
        cmds.polyCube(name="box", width=8, height=8, depth=8)
        cmds.select("box", replace=True)
        mel_q("viewFit -all")
        mel_q("manipRotateContext -e -ah 1 Rotate")
        wait(420)

        # Edit Translate X in the Channel Box, as in the report: the value commits and the channel stays picked.
        edit_field(w, "translateX", "2.5")
        check("typed Channel Box value commits", abs(float(cmds.getAttr("box.translateX")) - 2.5) < 1e-4,
              cmds.getAttr("box.translateX"))
        check("edited channel is picked", picks() == ["tx"], picks())
        check("edited channel is highlighted", bool(channel_label(w, "translateX").property("picked")))

        # A normal left click in the viewport keeps the picked channel and its highlight, and middle drag still slides it.
        v = viewport(w)
        click_view(v)
        check("viewport left click keeps the object selected", list(cmds.ls(selection=True) or []) == ["box"],
              cmds.ls(selection=True))
        check("viewport left click keeps the Channel Box pick", picks() == ["tx"], picks())
        check("viewport left click keeps the highlight",
              bool(channel_label(w, "translateX").property("picked")))
        rotate_before = float(cmds.getAttr("box.rotateY"))
        drag_middle(w, 80, 0)
        slid_after_click = float(cmds.getAttr("box.translateX"))
        check("middle drag after viewport left click still slides the picked channel",
              abs(slid_after_click - 2.5) > 0.1 and
              abs(float(cmds.getAttr("box.rotateY")) - rotate_before) < 1e-4,
              (slid_after_click, cmds.getAttr("box.rotateY")))
        cmds.undo()
        wait(260)
        check("one undo restores the channel after the post-click slide",
              abs(float(cmds.getAttr("box.translateX")) - 2.5) < 1e-4,
              cmds.getAttr("box.translateX"))

        # A viewport click that changes the object selection or clears it lets the pick go; a click on the same object
        # keeps it, so the middle drag still slides. Alt, middle and right navigation leave the selection and pick alone.
        cmds.polyCube(name="selOther", width=3, height=3, depth=3)
        mel_q("move 10 0 0 selOther;")
        mel_q("viewPlace -eye 0 0 20 -lookAt 0 0 0 -up 0 1 0 -o -ow 40 persp;")
        wait(420)
        v = viewport(w)
        other_pos = ortho_screen(v, 10.0, 0.0, 40.0)
        center_pos = ortho_screen(v, 0.0, 0.0, 40.0)
        box_surface_pos = ortho_screen(v, 0.0, -3.0, 40.0)
        empty_pos = ortho_screen(v, 16.0, 0.0, 40.0)
        check("orthographic check view places the other cube", other_pos.x() > v.width() * 0.65 and
              center_pos.x() > v.width() * 0.45 and center_pos.x() < v.width() * 0.55,
              (other_pos.x(), center_pos.x(), v.width(), v.height()))

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        click_view(v, other_pos)
        check("viewport click on another object selects it", list(cmds.ls(selection=True) or []) == ["selOther"],
              cmds.ls(selection=True))
        check("viewport click on another object clears the Channel Box pick", picks() == [], picks())
        check("viewport click on another object clears the label highlight",
              not bool(channel_label(w, "translateX").property("picked")))

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        click_view(v, box_surface_pos)
        check("viewport click on the same object keeps it selected", list(cmds.ls(selection=True) or []) == ["box"],
              cmds.ls(selection=True))
        check("viewport click on the same object keeps the Channel Box pick", picks() == ["tx"], picks())
        check("viewport click on the same object keeps the label highlight",
              bool(channel_label(w, "translateX").property("picked")))
        before_tx = float(cmds.getAttr("box.translateX"))
        drag_middle(w, 80, 0)
        check("middle drag after a same-object click still slides the pick",
              abs(float(cmds.getAttr("box.translateX")) - before_tx) > 0.1, cmds.getAttr("box.translateX"))
        cmds.undo()
        wait(220)

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        click_view(v, empty_pos)
        check("viewport click on empty space clears the selection", list(cmds.ls(selection=True) or []) == [],
              cmds.ls(selection=True))
        check("viewport click on empty space clears the Channel Box pick", picks() == [], picks())
        check("viewport click on empty space removes the picked channel row",
              not any(l.isVisible() for l in w.findChildren(QtWidgets.QLabel) if l.objectName() == "channelName"))

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        click_view(v, other_pos, QtCore.Qt.ShiftModifier)
        check("Shift+click adds another object to the selection",
              set(cmds.ls(selection=True) or []) == {"box", "selOther"}, cmds.ls(selection=True))
        check("Shift+click adding another object clears the Channel Box pick", picks() == [], picks())

        cmds.select("box", "selOther", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        click_view(v, center_pos, QtCore.Qt.ControlModifier)
        check("Ctrl+click removes an object from the selection",
              list(cmds.ls(selection=True) or []) == ["selOther"], cmds.ls(selection=True))
        check("Ctrl+click removing an object clears the Channel Box pick", picks() == [], picks())

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        drag_rect(w, ortho_screen(v, 8.0, 2.2, 40.0), ortho_screen(v, 12.2, -2.2, 40.0))
        check("marquee selects the other object", list(cmds.ls(selection=True) or []) == ["selOther"],
              cmds.ls(selection=True))
        check("marquee changing the selection clears the Channel Box pick", picks() == [], picks())

        cmds.select("box", replace=True)
        wait(220)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        QTest.mouseDClick(v, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, box_surface_pos)
        wait(260)
        check("double click on the same object keeps the pick", picks() == ["tx"], picks())
        send(v, QtCore.QEvent.MouseButtonPress, other_pos.x(), other_pos.y(),
             QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(v, QtCore.QEvent.MouseButtonRelease, other_pos.x(), other_pos.y(),
             QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        send(v, QtCore.QEvent.MouseButtonDblClick, other_pos.x(), other_pos.y(),
             QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(v, QtCore.QEvent.MouseButtonRelease, other_pos.x(), other_pos.y(),
             QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        wait(260)
        check("double click selecting another object clears the pick", picks() == [], picks())
        check("double click selects the other object", list(cmds.ls(selection=True) or []) == ["selOther"],
              cmds.ls(selection=True))

        mel_q("delete selOther;")
        cmds.select("box", replace=True)
        mel_q("viewSet -home persp; viewPlace -p persp; viewFit -all;")
        wait(420)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("same-object pick restored before the tool checks", picks() == ["tx"], picks())

        # Activating Rotate from its tool button deselects the picked channel and lets the active tool take over.
        toolbox = w.findChild(QtWidgets.QToolBar, "toolbox")
        rotate_action = next((a for a in toolbox.actions()
                              if a.toolTip().startswith("Rotate Tool") or a.text().startswith("Rotate Tool")), None) if toolbox is not None else None
        check("Rotate tool button is listed", rotate_action is not None)
        rotate_widget = toolbox.widgetForAction(rotate_action) if rotate_action is not None else None
        if rotate_widget is not None:
            QTest.mouseClick(rotate_widget, QtCore.Qt.LeftButton)
        elif rotate_action is not None:
            rotate_action.trigger()
        wait(320)
        check("activating Rotate deselects the Channel Box pick", picks() == [], picks())
        check("activating Rotate clears the label highlight",
              not bool(channel_label(w, "translateX").property("picked")))
        before_tx = float(cmds.getAttr("box.translateX"))
        before_ry = float(cmds.getAttr("box.rotateY"))
        drag_rotate(w)
        after_tx = float(cmds.getAttr("box.translateX"))
        after_ry = float(cmds.getAttr("box.rotateY"))
        check("Rotate middle drag rotates the object", abs(after_ry - before_ry) > 1e-3,
              (before_ry, after_ry))
        check("Rotate middle drag leaves the old channel alone", abs(after_tx - before_tx) < 1e-4,
              (before_tx, after_tx))

        # Press W switches to Move; the pick stays deselected and middle drag moves with the Move tool.
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(200)
        check("channel picked before pressing W", picks() == ["tx"], picks())
        v = viewport(w)
        v.setFocus()
        QTest.keyClick(v, QtCore.Qt.Key_W)
        wait(320)
        check("W hotkey deselects the Channel Box pick", picks() == [], picks())
        check("W hotkey clears the label highlight",
              not bool(channel_label(w, "translateX").property("picked")))
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateY", 0)
        drag_middle(w, 80, 0)
        moved_after_w = (abs(float(cmds.getAttr("box.translateX")) - 2.0) +
                         abs(float(cmds.getAttr("box.translateY"))) +
                         abs(float(cmds.getAttr("box.translateZ"))))
        check("Move tool middle drag moves the object after W", moved_after_w > 1e-3, moved_after_w)
        check("Move tool middle drag does not rotate after W",
              abs(float(cmds.getAttr("box.rotateY"))) < 1e-4, cmds.getAttr("box.rotateY"))

        # A locked picked channel does not take the virtual slider: middle drag still turns the manipulator.
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.translateX", lock=True)
        mel_q("manipMoveContext -e -ah 2 Move")
        wait(320)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(240)
        check("locked channel can still be picked", picks() == ["tx"], picks())
        drag_middle(w, 80, 0)
        check("middle drag with a locked picked channel moves with the manipulator",
              abs(float(cmds.getAttr("box.translateZ"))) > 1e-3,
              (cmds.getAttr("box.translateY"), cmds.getAttr("box.translateZ")))
        check("locked channel keeps its value", abs(float(cmds.getAttr("box.translateX")) - 2.0) < 1e-4,
              cmds.getAttr("box.translateX"))
        click_view(viewport(w))
        check("viewport click keeps a locked picked channel", picks() == ["tx"], picks())
        check("viewport click keeps the locked highlight",
              bool(channel_label(w, "translateX").property("picked")))
        cmds.setAttr("box.translateX", lock=False)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateY", 0)
        wait(260)

        # The Channel Box's own virtual slider still works while its channel is picked.
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        check("channel picked for the slider", picks() == ["tx"], picks())
        drag_middle(w, 80, 0)
        slid = float(cmds.getAttr("box.translateX"))
        check("middle drag with a picked channel slides it", abs(slid - 2.0) > 0.1, slid)
        check("slider drag leaves rotation alone", abs(float(cmds.getAttr("box.rotateY"))) < 1e-4,
              cmds.getAttr("box.rotateY"))
        cmds.undo()
        wait(260)
        check("one undo restores the slid channel", abs(float(cmds.getAttr("box.translateX")) - 2.0) < 1e-4,
              cmds.getAttr("box.translateX"))

        # A left drag on the temporary channel manipulator uses its displayed tool and keeps the pick.
        mel_q("SelectTool")
        cmds.setAttr("box.translateX", 0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        cmds.select("box", replace=True)
        mel_q("viewFit -all")
        wait(380)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        check("translateX picked for the temporary manipulator", picks() == ["tx"], picks())
        v = viewport(w)
        drag_left(w, 60, 40, (v.width() * 0.5, v.height() * 0.5))
        moved = (abs(float(cmds.getAttr("box.translateX"))) + abs(float(cmds.getAttr("box.translateY"))) +
                 abs(float(cmds.getAttr("box.translateZ"))))
        check("left drag on the temporary channel manipulator moves the object", moved > 1e-2, moved)
        check("left drag on the temporary channel manipulator keeps the pick", picks() == ["tx"], picks())
        click_view(viewport(w))
        check("plain viewport click keeps the pick after the drag", picks() == ["tx"], picks())

        # A keyed channel still slides at the current frame, where setAttr holds the value.
        cmds.polyCube(name="keyed", width=4, height=4, depth=4)
        cmds.select("keyed", replace=True)
        cmds.currentTime(1)
        cmds.setKeyframe("keyed.translateX", time=1, value=2)
        wait(520)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        check("keyed channel is picked", picks() == ["tx"], picks())
        drag_middle(w, 80, 0)
        keyed_tx = float(cmds.getAttr("keyed.translateX"))
        check("middle drag slides a keyed channel at the current frame", abs(keyed_tx - 2.0) > 0.1, keyed_tx)
        cmds.undo()
        wait(260)
        check("one undo restores the keyed channel",
              abs(float(cmds.getAttr("keyed.translateX")) - 2.0) < 1e-4,
              cmds.getAttr("keyed.translateX"))

        # A picked INPUTS channel lights its Show Manipulator handle; dragging it keeps the pick, and a viewport click
        # keeps both so middle drag still takes the picked handle.
        cmds.select("box", replace=True)
        wait(220)
        mel_q("viewFit")
        wait(300)
        mel_q("ShowManipulators")
        wait(280)
        button = input_node_button(w, "polyCube1")
        check("INPUTS node button is listed", button is not None)
        if button is not None:
            QTest.mouseClick(button, QtCore.Qt.LeftButton)
            wait(360)
            label = input_label(w, "width")
            check("INPUTS width channel is listed", label is not None)
            if label is not None:
                QTest.mouseClick(label, QtCore.Qt.LeftButton)
                wait(220)
                check("INPUTS channel is picked", history_picks() == ["width"], history_picks())
                handle = manip_handle(w, "width")
                check("INPUTS Show Manipulator width handle is shown", handle is not None)
                if handle is not None:
                    v = viewport(w)
                    hx, hy = handle["screenLogical"]
                    cx, cy = v.width() * 0.5, v.height() * 0.5
                    ux, uy = hx - cx, hy - cy
                    length = max((ux * ux + uy * uy) ** 0.5, 1.0)
                    width_before = float(cmds.getAttr("polyCube1.width"))
                    drag_left(w, 60 * ux / length, 60 * uy / length, (hx, hy))
                    check("left drag on the INPUTS Show Manipulator handle changes width",
                          abs(float(cmds.getAttr("polyCube1.width")) - width_before) > 0.05,
                          (width_before, cmds.getAttr("polyCube1.width")))
                    check("INPUTS handle drag keeps the picked channel", history_picks() == ["width"], history_picks())
                width_before = float(cmds.getAttr("polyCube1.width"))
                v = viewport(w)
                drag_point = (v.width() * 0.12, v.height() * 0.88)
                drag_middle(w, 80, 0, drag_point)
                check("middle drag while INPUTS width is picked manipulates it",
                      abs(float(cmds.getAttr("polyCube1.width")) - width_before) > 0.1,
                      (width_before, cmds.getAttr("polyCube1.width")))
                click_view(viewport(w))
                check("viewport click keeps the INPUTS channel pick", history_picks() == ["width"], history_picks())
                label = input_label(w, "width")
                check("viewport click keeps the INPUTS highlight",
                      label is not None and bool(label.property("picked")))
                check("viewport click keeps the INPUTS Show Manipulator handle", manip_handle(w, "width") is not None)
                width_before = float(cmds.getAttr("polyCube1.width"))
                drag_middle(w, 80, 0, drag_point)
                check("middle drag after viewport click still takes the picked INPUTS handle",
                      abs(float(cmds.getAttr("polyCube1.width")) - width_before) > 0.1,
                      (width_before, cmds.getAttr("polyCube1.width")))

        # Picking a main channel after INPUTS, a script pick replacement and No Manipulators all let the side handle go.
        cmds.select("box", replace=True)
        wait(220)
        if input_label(w, "width") is None:
            btn = input_node_button(w, "polyCube1")
            if btn is not None:
                QTest.mouseClick(btn, QtCore.Qt.LeftButton)
                wait(320)
        lab = input_label(w, "width")
        check("INPUTS width available for stale-handle checks", lab is not None)
        if lab is not None:
            QTest.mouseClick(lab, QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS width picked again", history_picks() == ["width"], history_picks())
            QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
            wait(180)
            check("main channel replaces the INPUTS pick",
                  picks() == ["tx"] and history_picks() == [], (picks(), history_picks()))
            cmds.setAttr("box.translateX", lock=True)
            wait(140)
            v = viewport(w)
            drag_point = (v.width() * 0.12, v.height() * 0.88)
            width_before = float(cmds.getAttr("polyCube1.width"))
            drag_middle(w, 80, 0, drag_point)
            check("main pick clears the stale INPUTS Show Manipulator handle",
                  abs(float(cmds.getAttr("polyCube1.width")) - width_before) < 1e-4,
                  (width_before, cmds.getAttr("polyCube1.width")))
            cmds.setAttr("box.translateX", lock=False)
            wait(140)
            QTest.mouseClick(input_label(w, "width"), QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS width picked before script replacement", history_picks() == ["width"], history_picks())
            mel_q("channelBox -e -select box.translateX mainChannelBox;")
            wait(160)
            check("script pick selects the main channel", picks() == ["tx"], picks())
            cmds.setAttr("box.translateX", lock=True)
            wait(140)
            width_before = float(cmds.getAttr("polyCube1.width"))
            drag_middle(w, 80, 0, drag_point)
            check("script pick replacement clears the stale INPUTS handle",
                  abs(float(cmds.getAttr("polyCube1.width")) - width_before) < 1e-4,
                  (width_before, cmds.getAttr("polyCube1.width")))
            cmds.setAttr("box.translateX", lock=False)
            QTest.mouseClick(input_label(w, "width"), QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS width picked before No Manipulators", history_picks() == ["width"], history_picks())
            width_before = float(cmds.getAttr("polyCube1.width"))
            mel_q("channelBox -e -useManips none mainChannelBox;")
            check("No Manipulators is set live", mel_q("channelBox -q -useManips mainChannelBox") == "none",
                  mel_q("channelBox -q -useManips mainChannelBox"))
            drag_middle(w, 80, 0, drag_point)
            check("No Manipulators clears the INPUTS Show Manipulator handle at once",
                  abs(float(cmds.getAttr("polyCube1.width")) - width_before) < 1e-4,
                  (width_before, cmds.getAttr("polyCube1.width")))
            mel_q("channelBox -e -useManips standard mainChannelBox;")
            wait(200)

        # The picked side plugs follow another object's expanded INPUTS hierarchy without ever pointing at the old node.
        cmds.select("keyed", replace=True)
        wait(340)
        check("selecting another object clears the old side pick", history_picks() == [], history_picks())
        next_button = next((b for b in w.findChildren(QtWidgets.QPushButton)
                            if b.isVisible() and b.objectName() == "channelNodeButton"), None)
        check("second object's INPUTS node button is listed", next_button is not None)
        second_name = next_button.text() if next_button is not None else ""
        if next_button is not None:
            QTest.mouseClick(next_button, QtCore.Qt.LeftButton)
            wait(380)
            check("expanded second INPUTS lists its width channel", input_label(w, "width") is not None)
            check("expanded INPUTS hierarchy updates host side plugs", history_picks() == ["width"], history_picks())
            collapse = input_node_button(w, second_name)
            check("second object's INPUTS node button is back", collapse is not None)
            if collapse is not None:
                QTest.mouseClick(collapse, QtCore.Qt.LeftButton)
                wait(360)
                check("collapsing the other INPUTS clears its side pick", history_picks() == [], history_picks())

        # A collapsed side pick never lets Edit or Delete fall back to the previous object's node.
        cmds.select("box", replace=True)
        wait(320)
        if input_label(w, "staleA") is None:
            mel_q("addAttr -ln staleA -at double -k 1 polyCube1;")
            wait(360)
        stale = input_label(w, "staleA")
        check("INPUTS stale attribute is listed", stale is not None)
        if stale is not None:
            QTest.mouseClick(stale, QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS stale attribute picked", history_picks() == ["staleA"], history_picks())
            cmds.select("keyed", replace=True)
            wait(360)
            check("collapsed other object reports no stale side pick", history_picks() == [], history_picks())
            action = channel_edit_action(w, "Edit Attribute")
            check("Edit Attribute available with a collapsed stale pick", action is not None)
            if action is not None:
                QtCore.QTimer.singleShot(140, lambda: rename_in_dialog("renamedStale"))
                action.trigger()
                wait(320)
                check("collapsed stale Edit Attribute leaves the previous object alone",
                      bool(cmds.attributeQuery("staleA", node="polyCube1", exists=True)) and
                      not bool(cmds.attributeQuery("renamedStale", node="polyCube1", exists=True)))
            action = channel_edit_action(w, "Delete Attributes")
            check("Delete Attributes available with a collapsed stale pick", action is not None)
            if action is not None:
                action.trigger()
                wait(360)
                check("collapsed stale Delete Attributes leaves the previous object alone",
                      bool(cmds.attributeQuery("staleA", node="polyCube1", exists=True)))
            mel_q("deleteAttr polyCube1.staleA;")
            wait(200)

        # No Manipulators from a live channelBox command clears the temporary override and tool at once.
        cmds.select("box", replace=True)
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        mel_q("manipRotateContext -e -ah 1 Rotate")
        mel_q("RotateTool")
        wait(200)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("translateX picked before No Manipulators", picks() == ["tx"], picks())
        mel_q("channelBox -e -useManips none mainChannelBox")
        check("No Manipulators is live at once", mel_q("channelBox -q -useManips mainChannelBox") == "none")
        drag_rotate(w)
        check("middle drag immediately after No Manipulators follows Rotate, not the picked axis",
              abs(float(cmds.getAttr("box.rotateY"))) > 1e-3 and
              abs(float(cmds.getAttr("box.translateX")) - 2.0) < 1e-4,
              (cmds.getAttr("box.translateX"), cmds.getAttr("box.rotateY")))
        check("translateX stays picked under No Manipulators", picks() == ["tx"], picks())

        mel_q("channelBox -e -useManips standard mainChannelBox")
        check("Standard Manipulators is restored live",
              mel_q("channelBox -q -useManips mainChannelBox") == "standard")
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.rotateY", 0)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        drag_middle(w, 80, 0)
        check("middle drag slides again after Standard Manipulators returns",
              abs(float(cmds.getAttr("box.translateX")) - 2.0) > 0.1,
              cmds.getAttr("box.translateX"))

        # Invisible Manipulators keeps the middle-drag slider but hides and does not use the temporary manipulator.
        click_view(viewport(w))
        cmds.select("box", replace=True)
        mel_q("SelectTool")
        wait(240)
        cmds.setAttr("box.translateX", 0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        mel_q("channelBox -e -useManips invisible mainChannelBox")
        check("Invisible Manipulators is live at once",
              mel_q("channelBox -q -useManips mainChannelBox") == "invisible")
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("translateX picked under Invisible Manipulators", picks() == ["tx"], picks())
        v = viewport(w)
        drag_left(w, 60, 40, (v.width() * 0.5, v.height() * 0.5))
        moved_invisible = (abs(float(cmds.getAttr("box.translateX"))) + abs(float(cmds.getAttr("box.translateY"))) +
                           abs(float(cmds.getAttr("box.translateZ"))))
        check("Invisible Manipulators does not use a temporary channel manipulator",
              moved_invisible < 1e-4, moved_invisible)
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.rotateY", 0)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("translateX picked again under Invisible Manipulators", picks() == ["tx"], picks())
        drag_middle(w, 80, 0)
        check("middle drag slides under Invisible Manipulators",
              abs(float(cmds.getAttr("box.translateX")) - 2.0) > 0.1 and
              abs(float(cmds.getAttr("box.rotateY"))) < 1e-4,
              (cmds.getAttr("box.translateX"), cmds.getAttr("box.rotateY")))
        cmds.undo()
        wait(220)

        mel_q("channelBox -e -useManips standard mainChannelBox")
        check("Standard Manipulators returns after Invisible",
              mel_q("channelBox -q -useManips mainChannelBox") == "standard")
        click_view(viewport(w))
        cmds.select("box", replace=True)
        mel_q("SelectTool")
        cmds.setAttr("box.translateX", 0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        mel_q("viewFit -all")
        wait(320)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        v = viewport(w)
        drag_left(w, 60, 40, (v.width() * 0.5, v.height() * 0.5))
        moved_standard = (abs(float(cmds.getAttr("box.translateX"))) + abs(float(cmds.getAttr("box.translateY"))) +
                          abs(float(cmds.getAttr("box.translateZ"))))
        check("Standard Manipulators uses the temporary channel manipulator again live",
              moved_standard > 1e-2, moved_standard)

        # Activating Rotate while a channel is picked deselects it and lets Rotate take the drag; a fresh pick
        # re-enables channel interaction.
        click_view(viewport(w))
        mel_q("SelectTool")
        cmds.select("box", replace=True)
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        cmds.setAttr("box.translateX", lock=True)
        mel_q("manipRotateContext -e -ah 1 Rotate")
        mel_q("manipMoveContext -e -ah 2 Move")
        wait(360)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        check("locked translateX picked before activating Rotate", picks() == ["tx"], picks())
        mel_q("RotateTool")
        wait(560)
        check("tool activation deselects the picked channel", picks() == [], picks())
        check("tool activation clears the picked label highlight",
              not bool(channel_label(w, "translateX").property("picked")))
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.translateZ", 0)
        drag_rotate(w)
        check("activated Rotate stays active across the refresh",
              abs(float(cmds.getAttr("box.rotateY"))) > 1e-3 and
              abs(float(cmds.getAttr("box.translateZ"))) < 1e-4 and
              abs(float(cmds.getAttr("box.translateX")) - 2.0) < 1e-4,
              (cmds.getAttr("box.translateX"), cmds.getAttr("box.translateZ"), cmds.getAttr("box.rotateY")))
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.translateZ", 0)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        drag_rotate(w)
        check("fresh pick re-enables the channel override",
              abs(float(cmds.getAttr("box.translateZ"))) > 1e-3 and
              abs(float(cmds.getAttr("box.rotateY"))) < 1e-4,
              (cmds.getAttr("box.translateZ"), cmds.getAttr("box.rotateY")))

        # Alt+click navigation leaves the picked channel alone.
        QTest.mouseClick(viewport(w), QtCore.Qt.LeftButton, QtCore.Qt.AltModifier, QtCore.QPoint(60, 60))
        wait(260)
        check("Alt+click in the view keeps the picked channel", picks() == ["tx"], picks())
        cmds.setAttr("box.translateX", lock=False)

        # A keyed pairBlend-driven channel does not swallow the drag: it falls through to the manipulator. A second
        # selected object whose translateX is locked keeps the slide off both channels, so the Move handle's Z drag
        # has to change that object's Z to prove the drag reached the manipulator.
        mel_q("SelectTool")
        mel_q("manipMoveContext -e -ah 2 Move")
        mel_q("polyCube -n pbOther; setAttr -lock true pbOther.tx; "
              "polyCube -n pbBox; pairBlend -n pbBlend -node pbBox -attribute translate; "
              "setAttr pbBlend.weight 0; setKeyframe -t 1 -v 2 pbBox.tx; currentTime 1; select -r pbOther pbBox;")
        wait(420)
        check("keyed pairBlend channel has its keyed value",
              abs(float(cmds.getAttr("pbBox.translateX")) - 2.0) < 1e-4, cmds.getAttr("pbBox.translateX"))
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(220)
        check("pairBlend translateX picked", picks() == ["tx"], picks())
        other_z_before = float(cmds.getAttr("pbOther.translateZ"))
        drag_middle(w, 80, 0)
        check("keyed pairBlend channel does not slide",
              abs(float(cmds.getAttr("pbBox.translateX")) - 2.0) < 1e-4,
              cmds.getAttr("pbBox.translateX"))
        check("pairBlend fall-through drags the Move manipulator",
              abs(float(cmds.getAttr("pbOther.translateZ")) - other_z_before) > 1e-3,
              (other_z_before, cmds.getAttr("pbOther.translateZ")))
        mel_q("delete pbOther;")

        # Edit Attribute on an INPUTS channel keeps its host plug; a failed rename keeps the old pick.
        cmds.select("box", replace=True)
        wait(300)
        if input_label(w, "width") is None:
            btn = input_node_button(w, "polyCube1")
            if btn is not None:
                QTest.mouseClick(btn, QtCore.Qt.LeftButton)
                wait(320)
        mel_q("addAttr -ln inputA -at double -k 1 polyCube1;")
        wait(360)
        input_a = input_label(w, "inputA")
        check("INPUTS added attribute is listed", input_a is not None)
        if input_a is not None:
            QTest.mouseClick(input_a, QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS added attribute is picked", history_picks() == ["inputA"], history_picks())
            action = channel_edit_action(w, "Edit Attribute")
            check("Edit Attribute is available for an INPUTS channel", action is not None)
            if action is not None:
                QtCore.QTimer.singleShot(140, lambda: rename_in_dialog("renamedInput"))
                action.trigger()
                wait(420)
                check("INPUTS attribute is renamed",
                      bool(cmds.attributeQuery("renamedInput", node="polyCube1", exists=True)))
                check("INPUTS rename keeps the host side plug", history_picks() == ["renamedInput"], history_picks())
                label = input_label(w, "renamedInput")
                check("INPUTS renamed channel stays picked",
                      label is not None and bool(label.property("picked")))
        mel_q("addAttr -ln inputB -at double -k 1 polyCube1;")
        wait(360)
        input_b = input_label(w, "inputB")
        check("second INPUTS added attribute is listed", input_b is not None)
        if input_b is not None:
            QTest.mouseClick(input_b, QtCore.Qt.LeftButton)
            wait(180)
            check("second INPUTS added attribute is picked", history_picks() == ["inputB"], history_picks())
            action = channel_edit_action(w, "Edit Attribute")
            if action is not None:
                QtCore.QTimer.singleShot(140, lambda: rename_in_dialog("height"))
                action.trigger()
                wait(320)
                check("failed INPUTS rename keeps the attribute",
                      bool(cmds.attributeQuery("inputB", node="polyCube1", exists=True)))
                check("failed rename keeps the old pick", history_picks() == ["inputB"], history_picks())
                label = input_label(w, "inputB")
                check("failed rename keeps the old highlight",
                      label is not None and bool(label.property("picked")))

        # Edit Attribute and Delete Attributes resync the host picks.
        cmds.select("box", replace=True)
        mel_q("addAttr -ln customA -at double -k 1 -dv 1 box;")
        wait(360)
        QTest.mouseClick(channel_label(w, "customA"), QtCore.Qt.LeftButton)
        wait(220)
        check("added custom attribute picked", picks() == ["customA"], picks())
        action = channel_edit_action(w, "Edit Attribute")
        check("Edit Attribute action is available", action is not None)
        if action is not None:
            QtCore.QTimer.singleShot(140, lambda: rename_in_dialog("renamedA"))
            action.trigger()
            wait(420)
            check("Edit Attribute renames the attribute",
                  bool(cmds.attributeQuery("renamedA", node="box", exists=True)))
            check("Edit Attribute resyncs the host picks", picks() == ["renamedA"], picks())
            label = channel_label(w, "renamedA")
            check("Edit Attribute keeps the renamed channel picked",
                  label is not None and bool(label.property("picked")))
        mel_q("polyCube -n box2; addAttr -ln doomedA -at double -k 1 box box2; select -r box;")
        wait(460)
        QTest.mouseClick(channel_label(w, "doomedA"), QtCore.Qt.LeftButton)
        wait(220)
        check("attribute to delete picked", picks() == ["doomedA"], picks())
        action = channel_edit_action(w, "Delete Attributes")
        check("Delete Attributes action is available", action is not None)
        if action is not None:
            action.trigger()
            wait(460)
            check("Delete Attributes removes the attribute",
                  not bool(cmds.attributeQuery("doomedA", node="box", exists=True)))
            check("Delete Attributes clears the host picks", picks() == [], picks())
            cmds.select("box2", replace=True)
            wait(360)
            check("deleted pick does not carry to another object with that attribute", picks() == [], picks())

        # Pressing and holding then dragging across INPUTS labels must not rebuild them mid-press.
        cmds.select("box", replace=True)
        wait(320)
        if input_label(w, "width") is None:
            btn = input_node_button(w, "polyCube1")
            if btn is not None:
                QTest.mouseClick(btn, QtCore.Qt.LeftButton)
                wait(320)
        width_label = input_label(w, "width")
        height_label = input_label(w, "height")
        check("INPUTS width and height labels listed for a label drag",
              width_label is not None and height_label is not None)
        if width_label is not None and height_label is not None:
            ensure_visible(height_label)
            width_label = input_label(w, "width")
            height_label = input_label(w, "height")
            drag_label(w, width_label, height_label, 180)
            check("held INPUTS label stays alive across the drag",
                  alive(width_label) and input_label(w, "width") is width_label)
            check("drag across INPUTS labels selects the run",
                  history_picks() == ["width", "height"], history_picks())

        # OUTPUTS labels behave the same, and deleting several side channels targets their own output node.
        mel_q("createNode polyCube -n outNode; connectAttr box.tx outNode.width; "
              "addAttr -ln outA -at double -k 1 outNode; addAttr -ln outB -at double -k 1 outNode;")
        cmds.select("box", replace=True)
        wait(400)
        out_btn = input_node_button(w, "outNode")
        check("OUTPUTS node button is listed", out_btn is not None)
        if out_btn is not None:
            QTest.mouseClick(out_btn, QtCore.Qt.LeftButton)
            wait(380)
            out_a = input_label(w, "outA")
            out_b = input_label(w, "outB")
            check("OUTPUTS channels are listed", out_a is not None and out_b is not None)
            if out_a is not None and out_b is not None:
                ensure_visible(out_b)
                out_a = input_label(w, "outA")
                out_b = input_label(w, "outB")
                drag_label(w, out_a, out_b, 180)
                check("held OUTPUTS label stays alive across the drag",
                      alive(out_a) and input_label(w, "outA") is out_a)
                check("drag across OUTPUTS labels selects the run",
                      output_picks() == ["outA", "outB"], output_picks())
                action = channel_edit_action(w, "Delete Attributes")
                check("Delete Attributes available for multiple OUTPUTS channels", action is not None)
                if action is not None:
                    action.trigger()
                    wait(420)
                    check("Delete Attributes removes both OUTPUTS channels",
                          not bool(cmds.attributeQuery("outA", node="outNode", exists=True)) and
                          not bool(cmds.attributeQuery("outB", node="outNode", exists=True)))
                    check("Delete Attributes clears OUTPUTS picks", output_picks() == [], output_picks())
                    check("Delete Attributes leaves the object channels alone",
                          bool(cmds.attributeQuery("width", node="polyCube1", exists=True)) and
                          bool(cmds.attributeQuery("translateX", node="box", exists=True)))
        mel_q("delete outNode;")
        cmds.select("box", replace=True)
        wait(360)

        # Deleting several INPUTS channels also targets their input node.
        mel_q("addAttr -ln multiA -at double -k 1 polyCube1; addAttr -ln multiB -at double -k 1 polyCube1;")
        cmds.select("box", replace=True)
        wait(360)
        if input_label(w, "multiA") is None:
            btn = input_node_button(w, "polyCube1")
            if btn is not None:
                QTest.mouseClick(btn, QtCore.Qt.LeftButton)
                wait(320)
        multi_a = input_label(w, "multiA")
        multi_b = input_label(w, "multiB")
        check("INPUTS multi attributes are listed", multi_a is not None and multi_b is not None)
        if multi_a is not None and multi_b is not None:
            QTest.mouseClick(multi_a, QtCore.Qt.LeftButton)
            wait(160)
            QTest.mouseClick(multi_b, QtCore.Qt.LeftButton, QtCore.Qt.ControlModifier)
            wait(180)
            check("two INPUTS channels are selected", history_picks() == ["multiA", "multiB"], history_picks())
            action = channel_edit_action(w, "Delete Attributes")
            check("Delete Attributes available for multiple INPUTS channels", action is not None)
            if action is not None:
                action.trigger()
                wait(400)
                check("Delete Attributes removes both INPUTS channels",
                      not bool(cmds.attributeQuery("multiA", node="polyCube1", exists=True)) and
                      not bool(cmds.attributeQuery("multiB", node="polyCube1", exists=True)))
                check("Delete Attributes clears INPUTS picks", history_picks() == [], history_picks())

        # A Channel Box value field keeps keyboard focus across the restyle that changes the side handle.
        cmds.select("box", replace=True)
        wait(320)
        if input_label(w, "width") is None:
            btn = input_node_button(w, "polyCube1")
            if btn is not None:
                QTest.mouseClick(btn, QtCore.Qt.LeftButton)
                wait(320)
        width_for_focus = input_label(w, "width")
        if width_for_focus is not None:
            QTest.mouseClick(width_for_focus, QtCore.Qt.LeftButton)
            wait(180)
            check("INPUTS width picked before field focus check", history_picks() == ["width"], history_picks())
        field = channel_field(w, "translateX")
        ensure_visible(field)
        field = channel_field(w, "translateX")
        activate(w)
        QTest.mouseClick(field, QtCore.Qt.LeftButton)
        wait(240)
        check("Channel Box field keeps keyboard focus across a pick change",
              alive(field) and app.focusWidget() is field,
              (alive(field), type(app.focusWidget()).__name__ if app.focusWidget() else None,
               field.objectName() if alive(field) else None))
        if alive(field) and app.focusWidget() is field:
            field.selectAll()
            QTest.keyClicks(field, "3.25")
            QTest.keyClick(field, QtCore.Qt.Key_Return)
            wait(260)
        check("focused Channel Box field still commits its value",
              abs(float(cmds.getAttr("box.translateX")) - 3.25) < 1e-4,
              cmds.getAttr("box.translateX"))

        # A Layer Editor color swatch also keeps keyboard focus across the same restyle.
        mel_q("createDisplayLayer -n focusLayer;")
        wait(360)
        dock = w.findChild(QtWidgets.QWidget, "channelDock")
        if dock is not None:
            for tabs_widget in dock.findChildren(QtWidgets.QTabWidget):
                for i in range(tabs_widget.count()):
                    if tabs_widget.tabText(i) == "Display":
                        tabs_widget.setCurrentIndex(i)
            wait(240)
        swatch = next((b for b in w.findChildren(QtWidgets.QToolButton)
                       if b.property("layerSwatch") and b.isVisible()), None)
        check("Layer Editor displays a color swatch", swatch is not None)
        if swatch is not None:
            click_view(viewport(w))
            wait(220)
            swatch = next((b for b in w.findChildren(QtWidgets.QToolButton)
                           if b.property("layerSwatch") and b.isVisible()), swatch)
            activate(w)
            swatch.setFocus(QtCore.Qt.TabFocusReason)
            wait(100)
            check("Layer Editor swatch takes keyboard focus", app.focusWidget() is swatch,
                  type(app.focusWidget()).__name__ if app.focusWidget() else None)
            width_now = input_label(w, "width")
            if width_now is not None:
                QTest.mouseClick(width_now, QtCore.Qt.LeftButton)
                wait(240)
            check("Layer Editor swatch keeps keyboard focus across a side pick",
                  alive(swatch) and app.focusWidget() is swatch,
                  (alive(swatch), type(app.focusWidget()).__name__ if app.focusWidget() else None))

        # A script-created Channel Box does not re-enable an override cancelled by activating a tool.
        cmds.select("box", replace=True)
        cmds.setAttr("box.translateX", 2.0)
        cmds.setAttr("box.translateX", lock=True)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        mel_q("SelectTool")
        wait(200)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("locked translateX picked before script box", picks() == ["tx"], picks())
        mel_q("RotateTool")
        wait(420)
        check("tool activation deselects the locked pick before the script box", picks() == [], picks())
        check("tool activation clears the locked label highlight",
              not bool(channel_label(w, "translateX").property("picked")))
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.translateZ", 0)
        drag_rotate(w)
        check("Rotate is active before the script-created box",
              abs(float(cmds.getAttr("box.rotateY"))) > 1e-3 and
              abs(float(cmds.getAttr("box.translateZ"))) < 1e-4,
              (cmds.getAttr("box.rotateY"), cmds.getAttr("box.translateZ")))
        mel_q("window cbTestWin; formLayout cbTestForm; channelBox cb1; showWindow cbTestWin;")
        wait(500)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.translateZ", 0)
        drag_rotate(w)
        check("script-created Channel Box leaves Rotate active",
              abs(float(cmds.getAttr("box.rotateY"))) > 1e-3 and
              abs(float(cmds.getAttr("box.translateZ"))) < 1e-4 and
              abs(float(cmds.getAttr("box.translateX")) - 2.0) < 1e-4,
              (cmds.getAttr("box.rotateY"), cmds.getAttr("box.translateZ"), cmds.getAttr("box.translateX")))

        # A script-created Channel Box reads and changes its own live settings and keeps its own top buttons, icons and
        # Show filters; it never drives the main Channel Box or its saved Qt settings.
        mel_q("channelBox -e -useManips standard -speed 1.0 -hyperbolic 0 mainChannelBox; "
              "channelBox -e -useManips none cb1;")
        wait(420)
        main_cb = main_channel_box(w)
        cb1_cb = next((x for x in app.allWidgets()
                       if x.isVisible() and x.objectName() == "channelBox" and x is not main_cb), None)
        check("script-created Channel Box widget is listed", main_cb is not None and cb1_cb is not None)
        if main_cb is not None and cb1_cb is not None:
            cb1_manip = channel_box_button(cb1_cb, "cbManipsButton")
            cb1_speed = channel_box_button(cb1_cb, "cbSpeedButton")
            cb1_hyper = channel_box_button(cb1_cb, "cbHyperbolicButton")
            main_manip = channel_box_button(main_cb, "cbManipsButton")
            main_speed = channel_box_button(main_cb, "cbSpeedButton")
            main_hyper = channel_box_button(main_cb, "cbHyperbolicButton")
            check("both Channel Boxes list their setting buttons",
                  None not in (cb1_manip, cb1_speed, cb1_hyper, main_manip, main_speed, main_hyper))
            if None not in (cb1_manip, cb1_speed, cb1_hyper, main_manip, main_speed, main_hyper):
                check("cb1 shows No Manipulators while main stays Standard",
                      mel_q("channelBox -q -useManips cb1") == "none" and
                      mel_q("channelBox -q -useManips mainChannelBox") == "standard" and
                      cb1_manip.property("manipulators") == 0 and
                      main_manip.property("manipulators") == 2,
                      (mel_q("channelBox -q -useManips cb1"), mel_q("channelBox -q -useManips mainChannelBox"),
                       cb1_manip.property("manipulators"), main_manip.property("manipulators")))
                check("cb1 No Manipulators shows its own icon",
                      cb1_manip.icon().cacheKey() != main_manip.icon().cacheKey())
                check("cb1 No Manipulators disables only cb1's speed and hyperbolic buttons",
                      not cb1_speed.isEnabled() and not cb1_hyper.isEnabled() and
                      main_speed.isEnabled() and main_hyper.isEnabled(),
                      (cb1_speed.isEnabled(), cb1_hyper.isEnabled(), main_speed.isEnabled(), main_hyper.isEnabled()))
                QTest.mouseClick(cb1_manip, QtCore.Qt.LeftButton)
                wait(300)
                check("cb1 manipulator button advances cb1 only",
                      mel_q("channelBox -q -useManips cb1") == "invisible" and
                      mel_q("channelBox -q -useManips mainChannelBox") == "standard" and
                      cb1_manip.property("manipulators") == 1 and
                      main_manip.property("manipulators") == 2 and
                      cb1_speed.isEnabled() and cb1_hyper.isEnabled())
                QTest.mouseClick(cb1_speed, QtCore.Qt.LeftButton)
                wait(300)
                check("cb1 speed button changes cb1 only",
                      abs(float(mel_q("channelBox -q -speed cb1")) - 10.0) < 1e-6 and
                      abs(float(mel_q("channelBox -q -speed mainChannelBox")) - 1.0) < 1e-6 and
                      cb1_speed.property("speed") == 3 and main_speed.property("speed") == 2,
                      (mel_q("channelBox -q -speed cb1"), mel_q("channelBox -q -speed mainChannelBox")))
                QTest.mouseClick(cb1_manip, QtCore.Qt.LeftButton)
                wait(300)
                check("cb1 manipulator button returns cb1 to Standard only",
                      mel_q("channelBox -q -useManips cb1") == "standard" and
                      mel_q("channelBox -q -useManips mainChannelBox") == "standard" and
                      cb1_manip.property("manipulators") == 2)
        mel_q("deleteUI -window cbTestWin;")
        wait(220)
        cmds.setAttr("box.translateX", lock=False)

        # Returning to Standard in one event-loop tick restores the picked transform channel's temporary tool.
        cmds.select("box", replace=True)
        cmds.setAttr("box.translateX", 0)
        cmds.setAttr("box.translateY", 0)
        cmds.setAttr("box.translateZ", 0)
        cmds.setAttr("box.rotateX", 0)
        cmds.setAttr("box.rotateY", 0)
        cmds.setAttr("box.rotateZ", 0)
        mel_q("SelectTool")
        mel_q("channelBox -e -useManips standard mainChannelBox;")
        mel_q("viewFit -all")
        wait(340)
        QTest.mouseClick(channel_label(w, "translateX"), QtCore.Qt.LeftButton)
        wait(180)
        check("translateX picked for one-tick Standard return", picks() == ["tx"], picks())
        mel_q("channelBox -e -useManips none mainChannelBox; channelBox -e -useManips standard mainChannelBox;")
        wait(180)
        check("one-tick Standard return keeps the pick", picks() == ["tx"], picks())
        v = viewport(w)
        drag_left(w, 60, 40, (v.width() * 0.5, v.height() * 0.5))
        moved = (abs(float(cmds.getAttr("box.translateX"))) + abs(float(cmds.getAttr("box.translateY"))) +
                 abs(float(cmds.getAttr("box.translateZ"))))
        check("one-tick Standard return restores the temporary channel manipulator", moved > 1e-2, moved)

        # A script side-channel pick shows that side node's handles even with newer handle-bearing history.
        mel_q("SelectTool")
        cmds.select("box", replace=True)
        mel_q("select box.f[0]; polyExtrudeFacet -ltz 1; select -cl;")
        wait(220)
        json.loads(_aztek.node_manip_widget(int(viewport(w).property("viewId"))))
        mel_q("select -r box;")
        wait(160)
        mel_q("ShowManipulators")
        wait(300)
        mel_q("channelBox -e -select polyCube1.width mainChannelBox;")
        wait(240)
        data = json.loads(_aztek.node_manip_widget(int(viewport(w).property("viewId"))))
        check("script side pick targets the picked input node", data.get("node") == "polyCube1", data.get("node"))
        check("script side pick shows the side channel handle", manip_handle(w, "width") is not None)
        check("script side pick keeps the history pick", history_picks() == ["width"], history_picks())
        mel_q("SelectTool")
        wait(180)

        # Channel Box setting controls read and write the live values, persist script changes and reset the live control.
        mel_q("channelBox -e -useManips standard mainChannelBox; channelBox -e -speed 1.0 mainChannelBox; "
              "channelBox -e -hyperbolic 0 mainChannelBox;")
        wait(320)
        manip_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbManipsButton"), None)
        speed_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbSpeedButton"), None)
        hyper_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbHyperbolicButton"), None)
        check("Channel Box setting buttons are listed",
              manip_btn is not None and speed_btn is not None and hyper_btn is not None)
        if manip_btn is not None and speed_btn is not None and hyper_btn is not None:
            mel_q("channelBox -e -useManips none mainChannelBox;")
            wait(300)
            check("script sets No Manipulators live", mel_q("channelBox -q -useManips mainChannelBox") == "none",
                  mel_q("channelBox -q -useManips mainChannelBox"))
            check("No Manipulators disables speed and hyperbolic buttons",
                  not speed_btn.isEnabled() and not hyper_btn.isEnabled(),
                  (speed_btn.isEnabled(), hyper_btn.isEnabled()))
            action = channel_menu_action(w, "No Manipulators")
            check("Settings menu checks live No Manipulators", action is not None and action.isChecked())
            hyper_setting = channel_menu_action(w, "Hyperbolic")
            fast_setting = channel_menu_action(w, "Fast")
            check("No Manipulators disables speed and hyperbolic menu entries",
                  hyper_setting is not None and not hyper_setting.isEnabled() and
                  fast_setting is not None and not fast_setting.isEnabled(),
                  (hyper_setting.isEnabled() if hyper_setting is not None else None,
                   fast_setting.isEnabled() if fast_setting is not None else None))
            QTest.mouseClick(manip_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("manipulator button advances from live No Manipulators to Invisible",
                  mel_q("channelBox -q -useManips mainChannelBox") == "invisible",
                  mel_q("channelBox -q -useManips mainChannelBox"))
            check("Invisible Manipulators enables speed and hyperbolic buttons",
                  speed_btn.isEnabled() and hyper_btn.isEnabled(),
                  (speed_btn.isEnabled(), hyper_btn.isEnabled()))
            QTest.mouseClick(manip_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("manipulator button continues live to Standard",
                  mel_q("channelBox -q -useManips mainChannelBox") == "standard",
                  mel_q("channelBox -q -useManips mainChannelBox"))
            mel_q("channelBox -e -speed 10.0 mainChannelBox;")
            wait(300)
            QTest.mouseClick(speed_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("speed button cycles from live Fast to Slowest",
                  abs(float(mel_q("channelBox -q -speed mainChannelBox")) - 0.01) < 1e-6,
                  mel_q("channelBox -q -speed mainChannelBox"))
            mel_q("channelBox -e -hyperbolic 1 mainChannelBox;")
            wait(300)
            check("hyperbolic button reflects script-enabled live Hyperbolic", hyper_btn.isChecked())
            QTest.mouseClick(hyper_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("hyperbolic button toggles the live setting off",
                  not bool(mel_q("channelBox -q -hyperbolic mainChannelBox")),
                  mel_q("channelBox -q -hyperbolic mainChannelBox"))
            mel_q("channelBox -e -useManips none mainChannelBox; channelBox -e -speed 10.0 mainChannelBox; "
                  "channelBox -e -hyperbolic 1 mainChannelBox; channelBox -e -precision 5 mainChannelBox; "
                  "channelBox -e -showNamespace 0 mainChannelBox;")
            wait(360)
            reset = channel_menu_action(w, "Reset to Default")
            check("Reset to Default action is listed", reset is not None)
            if reset is not None:
                reset.trigger()
                wait(360)
                check("Reset restores Standard Manipulators live",
                      mel_q("channelBox -q -useManips mainChannelBox") == "standard",
                      mel_q("channelBox -q -useManips mainChannelBox"))
                check("Reset restores Medium speed live",
                      abs(float(mel_q("channelBox -q -speed mainChannelBox")) - 1.0) < 1e-6,
                      mel_q("channelBox -q -speed mainChannelBox"))
                check("Reset restores Hyperbolic off live",
                      not bool(mel_q("channelBox -q -hyperbolic mainChannelBox")),
                      mel_q("channelBox -q -hyperbolic mainChannelBox"))
                check("Reset restores precision live",
                      int(mel_q("channelBox -q -precision mainChannelBox")) == 3,
                      mel_q("channelBox -q -precision mainChannelBox"))
                check("Reset restores Show Namespace live",
                      bool(mel_q("channelBox -q -showNamespace mainChannelBox")),
                      mel_q("channelBox -q -showNamespace mainChannelBox"))
                check("Reset re-enables speed and hyperbolic buttons",
                      speed_btn.isEnabled() and hyper_btn.isEnabled())

        # Leave a known live state persisted for the next process to seed from saved settings.
        mel_q("channelBox -e -useManips invisible mainChannelBox; channelBox -e -speed 10.0 mainChannelBox; "
              "channelBox -e -hyperbolic 1 mainChannelBox; channelBox -e -precision 5 mainChannelBox; "
              "channelBox -e -showNamespace 0 mainChannelBox; channelBox -e -niceNames 0 -longNames 1 mainChannelBox;")
        wait(480)
        QtCore.QSettings().sync()

        # Huge component selections are never flattened for selection-change tracking: viewport moves stay fast both
        # with no Channel Box pick and with one, and the same selection keeps the pick.
        mel_q("polyPlane -n perfPlane -w 10 -h 10 -sx 1000 -sy 100; select -r perfPlane.f[0:99999];")
        wait(460)
        mel_q("channelBox -e -select nosuch.tx mainChannelBox;")
        wait(320)
        check("huge component selection starts without a Channel Box pick", picks() == [], picks())
        check("huge component selection has no highlighted pick",
              not bool(channel_label(w, "translateX").property("picked")))
        v = viewport(w)
        no_pick_ms = ten_left_moves(v)
        check("ten left moves over 100000 faces without a pick stay fast", no_pick_ms < 200.0,
              f"{no_pick_ms:.1f}ms")
        mel_q("channelBox -e -select perfPlane.tx mainChannelBox;")
        wait(360)
        check("huge component selection picks a Channel Box channel", picks() == ["tx"], picks())
        check("huge component selection highlights the picked channel",
              bool(channel_label(w, "translateX").property("picked")))
        pick_ms = ten_left_moves(v)
        check("ten left moves over 100000 faces with a pick stay fast", pick_ms < 200.0,
              f"{pick_ms:.1f}ms")
        check("same selection after the moves keeps the Channel Box pick", picks() == ["tx"], picks())
        mel_q("channelBox -e -select nosuch.tx mainChannelBox; delete perfPlane; select -cl;")
        wait(280)
        QtCore.QSettings().sync()

        check("no check failures", not failures, failures)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    app.quit()


QtCore.QTimer.singleShot(900, run)
''')

mel.write_text('python("exec(open(\'%s\').read())");\n' % driver.as_posix())
env = dict(os.environ, CHANNEL_MIDDLE_RESULT=str(result),
           XDG_CONFIG_HOME=str(work / "config"), XDG_DATA_HOME=str(work / "data"),
           AZTEK_PREFS=str(work / "prefs"), AZTEK_APP_DIR=str(work / "app"))
env.setdefault("QT_QPA_PLATFORM", "xcb" if os.environ.get("DISPLAY") else "offscreen")
log_path = work / "app.log"
ok = False
try:
    with open(log_path, "w") as log:
        try:
            subprocess.run([BIN, "--script", str(mel)], env=env, stdout=log, stderr=log, timeout=90, check=False)
        except subprocess.TimeoutExpired:
            pass
    try:
        lines = result.read_text().splitlines()
    except OSError:
        lines = []
    if not lines or lines[-1] != "DONE PASS" or any(line.startswith("FAIL") for line in lines):
        print("\n".join(lines))
        print("app log:", log_path.read_text()[-3000:])
    ok = bool(lines) and lines[-1] == "DONE PASS" and not any(line.startswith("FAIL") for line in lines)
    if ok:
        persist_result = work / "persist_result.txt"
        persist_driver = work / "persist_driver.py"
        persist_mel = work / "persist.mel"
        persist_driver.write_text(r'''
import os
from pathlib import Path
import traceback
from PySide6 import QtCore, QtWidgets
from PySide6.QtTest import QTest
import maya.mel as mel

RESULT = os.environ["CHANNEL_PERSIST_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []


def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")


def check(name, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(name)


def wait(ms=160):
    QTest.qWait(ms)
    app.processEvents()


def mel_q(expr):
    return mel.eval(expr + ";")


def run():
    try:
        w = next(x for x in app.topLevelWidgets() if x.objectName() == "MayaWindow")
        w.resize(1700, 1050)
        w.show()
        wait(600)
        check("persisted Invisible Manipulators seeded",
              mel_q("channelBox -q -useManips mainChannelBox") == "invisible",
              mel_q("channelBox -q -useManips mainChannelBox"))
        check("persisted Fast speed seeded",
              abs(float(mel_q("channelBox -q -speed mainChannelBox")) - 10.0) < 1e-6,
              mel_q("channelBox -q -speed mainChannelBox"))
        check("persisted Hyperbolic seeded", bool(mel_q("channelBox -q -hyperbolic mainChannelBox")))
        check("persisted precision seeded",
              int(mel_q("channelBox -q -precision mainChannelBox")) == 5,
              mel_q("channelBox -q -precision mainChannelBox"))
        check("persisted Show Namespace seeded", not bool(mel_q("channelBox -q -showNamespace mainChannelBox")))
        check("persisted Channel Names seeded",
              bool(mel_q("channelBox -q -longNames mainChannelBox")) and
              not bool(mel_q("channelBox -q -niceNames mainChannelBox")))
        manip_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbManipsButton"), None)
        speed_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbSpeedButton"), None)
        hyper_btn = next((b for b in w.findChildren(QtWidgets.QToolButton)
                          if b.isVisible() and b.objectName() == "cbHyperbolicButton"), None)
        check("seeded Channel Box buttons are listed",
              manip_btn is not None and speed_btn is not None and hyper_btn is not None)
        if manip_btn is not None and speed_btn is not None and hyper_btn is not None:
            check("seeded Invisible Manipulators enables speed and hyperbolic buttons",
                  speed_btn.isEnabled() and hyper_btn.isEnabled(),
                  (speed_btn.isEnabled(), hyper_btn.isEnabled()))
            check("seeded Hyperbolic button is checked", hyper_btn.isChecked())
            QTest.mouseClick(manip_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("seeded manipulator button advances Invisible to Standard",
                  mel_q("channelBox -q -useManips mainChannelBox") == "standard",
                  mel_q("channelBox -q -useManips mainChannelBox"))
            QTest.mouseClick(speed_btn, QtCore.Qt.LeftButton)
            wait(300)
            check("seeded speed button cycles Fast to Slowest",
                  abs(float(mel_q("channelBox -q -speed mainChannelBox")) - 0.01) < 1e-6,
                  mel_q("channelBox -q -speed mainChannelBox"))
        check("no persisted startup failures", not failures, failures)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    app.exit(0)


QtCore.QTimer.singleShot(900, run)
''')
        persist_mel.write_text('python("exec(open(\'%s\').read())");\n' % persist_driver.as_posix())
        penv = dict(env, CHANNEL_PERSIST_RESULT=str(persist_result))
        persist_log = work / "persist.log"
        with open(persist_log, "w") as plog:
            try:
                subprocess.run([BIN, "--script", str(persist_mel)], env=penv, stdout=plog, stderr=plog, timeout=60, check=False)
            except subprocess.TimeoutExpired:
                pass
        try:
            plines = persist_result.read_text().splitlines()
        except OSError:
            plines = []
        if not plines or plines[-1] != "DONE PASS" or any(line.startswith("FAIL") for line in plines):
            print("persisted startup check:")
            print("\n".join(plines))
            print("persisted app log:", persist_log.read_text()[-2000:])
            ok = False
    if ok:
        # Fresh profile: a script change with no selection persists to the next startup.
        fresh_result = work / "fresh_result.txt"
        fresh_set_driver = work / "fresh_set_driver.py"
        fresh_set_mel = work / "fresh_set.mel"
        fresh_check_driver = work / "fresh_check_driver.py"
        fresh_check_mel = work / "fresh_check.mel"
        fresh_set_driver.write_text(r'''
import os
from PySide6 import QtCore, QtWidgets
from PySide6.QtTest import QTest
import maya.cmds as cmds
import maya.mel as mel

RESULT = os.environ["CHANNEL_FRESH_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []


def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")


def check(name, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(name)


def wait(ms=160):
    QTest.qWait(ms)
    app.processEvents()


def mel_q(expr):
    return mel.eval(expr + ";")


def run():
    try:
        w = next(x for x in app.topLevelWidgets() if x.objectName() == "MayaWindow")
        w.resize(1700, 1050)
        w.show()
        wait(600)
        cmds.file(new=True, force=True)
        wait(160)
        check("fresh profile starts with no selection", list(cmds.ls(selection=True) or []) == [],
              cmds.ls(selection=True))
        mel_q("channelBox -e -useManips none mainChannelBox;")
        wait(500)
        check("script change with no selection is live",
              mel_q("channelBox -q -useManips mainChannelBox") == "none",
              mel_q("channelBox -q -useManips mainChannelBox"))
        QtCore.QSettings().sync()
        check("no fresh script failures", not failures, failures)
    except Exception:
        import traceback
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    app.exit(0)


QtCore.QTimer.singleShot(900, run)
''')
        fresh_check_driver.write_text(r'''
import os
from PySide6 import QtCore, QtWidgets
from PySide6.QtTest import QTest
import maya.mel as mel

RESULT = os.environ["CHANNEL_FRESH_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []


def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")


def check(name, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(name)


def wait(ms=160):
    QTest.qWait(ms)
    app.processEvents()


def mel_q(expr):
    return mel.eval(expr + ";")


def run():
    try:
        w = next(x for x in app.topLevelWidgets() if x.objectName() == "MayaWindow")
        w.resize(1700, 1050)
        w.show()
        wait(700)
        check("no-selection script change seeded on restart",
              mel_q("channelBox -q -useManips mainChannelBox") == "none",
              mel_q("channelBox -q -useManips mainChannelBox"))
        check("no-selection script change still has no selection",
              list(__import__("maya.cmds").cmds.ls(selection=True) or []) == [])
        check("no fresh restart failures", not failures, failures)
    except Exception:
        import traceback
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    app.exit(0)


QtCore.QTimer.singleShot(900, run)
''')
        fresh_set_mel.write_text('python("exec(open(\'%s\').read())");\n' % fresh_set_driver.as_posix())
        fresh_check_mel.write_text('python("exec(open(\'%s\').read())");\n' % fresh_check_driver.as_posix())
        fresh_env = dict(env, CHANNEL_FRESH_RESULT=str(fresh_result),
                         XDG_CONFIG_HOME=str(work / "fresh_config"), XDG_DATA_HOME=str(work / "fresh_data"),
                         AZTEK_PREFS=str(work / "fresh_prefs"), AZTEK_APP_DIR=str(work / "fresh_app"))
        for label, mel_file in (("fresh set", fresh_set_mel), ("fresh restart", fresh_check_mel)):
            fresh_log = work / (mel_file.stem + ".log")
            with open(fresh_log, "w") as flog:
                try:
                    subprocess.run([BIN, "--script", str(mel_file)], env=fresh_env, stdout=flog, stderr=flog, timeout=60, check=False)
                except subprocess.TimeoutExpired:
                    pass
            try:
                flines = fresh_result.read_text().splitlines()
            except OSError:
                flines = []
            if not flines or flines[-1] != "DONE PASS" or any(line.startswith("FAIL") for line in flines):
                print(label + " check:")
                print("\n".join(flines))
                print(label + " app log:", fresh_log.read_text()[-2000:])
                ok = False
                break
    print("channel_box_middle_mouse: " + ("PASS" if ok else "FAIL") + " (" + str(work) + ")")
finally:
    if ok:
        shutil.rmtree(work, ignore_errors=True)
sys.exit(0 if ok else 1)
