#!/usr/bin/env python3
"""Pointer-context J hold-to-snap check (issue #2184).

Usage: context_aware_j_snap.py build/aztek [shots dir]

Runs the app under the offscreen Qt platform, puts the pointer over the viewport and over the UV Editor, presses and
releases J through the real hotkey path, and checks the active drag stepping, the Move/Rotate/Scale Tool Settings
controls, the UV Toolkit's dedicated controls, restoration of saved settings and isolation between editors.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
SHOTS = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[2] else None
if SHOTS:
    os.makedirs(SHOTS, exist_ok=True)

work = tempfile.mkdtemp(prefix="aztek_j_snap_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")

DRIVER = r'''
import os, math, traceback
from PySide6 import QtCore, QtGui, QtWidgets
from PySide6.QtTest import QTest
import aztek.cmds as cmds
import aztek.mel as mel

RESULT = os.environ["J_SNAP_RESULT"]
SHOTS = os.environ.get("J_SNAP_SHOTS", "")
failures = []
def log(s):
    open(RESULT, "a").write(str(s) + "\n")
def check(what, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(what)
    return ok
def app():
    return QtWidgets.QApplication.instance()
def wait(ms=160):
    QTest.qWait(ms)
def main_win():
    return next(w for w in app().topLevelWidgets() if w.inherits("az::MainWindow"))
def view():
    return next(w for w in app().allWidgets() if w.isVisible() and w.inherits("az::ViewportWidget"))
def visible(parent, cls, name):
    return next((w for w in parent.findChildren(cls, name) if w.isVisible()), None)
def pointer_at(w, local=None):
    if local is None:
        local = QtCore.QPoint(w.width() // 2, w.height() // 2)
    pt = w.mapToGlobal(local)
    QtGui.QCursor.setPos(pt)
    app().processEvents()
    # The offscreen platform has no widgetAt backend; the app walks the visible widget tree itself.
    return pt, w.isVisible() and w.rect().contains(local), w.metaObject().className()
def shot(name):
    if SHOTS:
        (app().activeWindow() or main_win()).grab().save(os.path.join(SHOTS, name + ".png"))
def j_down(target=None):
    QTest.keyPress(target or app().focusWidget() or main_win(), QtCore.Qt.Key_J)
    wait(160)
def j_up(target=None):
    QTest.keyRelease(target or app().focusWidget() or main_win(), QtCore.Qt.Key_J)
    wait(160)
def tool_dock():
    return next(w for w in app().allWidgets() if isinstance(w, QtWidgets.QDockWidget) and w.objectName() == "toolDock")
def transform_controls():
    dock = tool_dock()
    mode = visible(dock, QtWidgets.QComboBox, "stepSnapMode")
    size = visible(dock, QtWidgets.QDoubleSpinBox, "stepSnapSize")
    return mode, size
def switch_workspace(name, box, dock):
    idx = box.findText(name)
    if idx < 0:
        return False
    box.setCurrentIndex(idx)
    box.activated.emit(idx)
    wait(260)
    dock.show(); dock.raise_(); wait(140)
    return True
def cursor_state(win):
    # What the pointer is showing: the window's cursor shape and any application override cursor.
    wh = win.windowHandle() if win is not None else None
    ov = app().overrideCursor()
    return (wh.cursor().shape().value if wh else None, ov.shape().value if ov else None)
def field_cursor(field):
    edit = field.findChild(QtWidgets.QLineEdit) if field is not None else None
    return edit.cursor().shape().value if edit is not None else None
def uv_controls():
    # The UV Editor can be a floating window or docked in a workspace; find the editor widget in either.
    ed = next((w for w in app().allWidgets() if w.objectName() == "uvEditor" and w.isVisible()), None)
    if ed is None:
        return {}, None, None, None
    out = {
        "moveMode": ed.findChild(QtWidgets.QLineEdit, "uvTkMoveSnapMode"),
        "moveStep": ed.findChild(QtWidgets.QDoubleSpinBox, "uvTkMoveStep"),
        "rotMode": ed.findChild(QtWidgets.QLineEdit, "uvTkRotateSnapMode"),
        "rotStep": ed.findChild(QtWidgets.QDoubleSpinBox, "uvTkRotateStep"),
        "scaleMode": ed.findChild(QtWidgets.QLineEdit, "uvTkScaleSnapMode"),
        "scaleStep": ed.findChild(QtWidgets.QDoubleSpinBox, "uvTkScaleStep"),
    }
    canvas = ed.findChild(QtWidgets.QWidget, "uvCanvas")
    # Keep the widget and window wrappers alive: dropping them can release the editor on some Qt builds.
    return out, canvas, ed.window(), ed
def preferences_spin(dialog, page_name, label_prefix):
    cats = dialog.findChild(QtWidgets.QListWidget)
    if cats is None:
        return None
    for i in range(cats.count()):
        if cats.item(i).text() == page_name:
            cats.setCurrentRow(i); wait(80)
            break
    pages = dialog.findChild(QtWidgets.QStackedWidget)
    if pages is None:
        return None
    for form in pages.currentWidget().findChildren(QtWidgets.QFormLayout):
        for r in range(form.rowCount()):
            li = form.itemAt(r, QtWidgets.QFormLayout.LabelRole)
            fi = form.itemAt(r, QtWidgets.QFormLayout.FieldRole)
            if li and li.widget() and fi and fi.widget() and li.widget().text().startswith(label_prefix):
                return fi.widget()
    return None
def open_preferences():
    mel.eval("PreferencesWindow;")
    wait(350)
    return next((w for w in app().topLevelWidgets()
                 if isinstance(w, QtWidgets.QDialog) and w.windowTitle() == "Preferences" and w.isVisible()), None)
def save_preferences(dialog):
    box = dialog.findChild(QtWidgets.QDialogButtonBox)
    if box is None:
        dialog.reject()
        return
    box.button(QtWidgets.QDialogButtonBox.Save).click()
    wait(250)
def uv_snap_flags():
    return [bool(cmds.texMoveContext("texMoveContext", q=True, snap=True)),
            bool(cmds.texRotateContext("texRotateContext", q=True, snap=True)),
            bool(cmds.texScaleContext("texScaleContext", q=True, snap=True))]
def manip_flags():
    return [bool(cmds.manipMoveContext("Move", q=True, snap=True)),
            bool(cmds.manipRotateContext("Rotate", q=True, snap=True)),
            bool(cmds.manipScaleContext("Scale", q=True, snap=True))]
def middle_drag(v, dx, dy, offset=None):
    v = view()
    start = QtCore.QPoint(v.width() // 2, v.height() // 2) + QtCore.QPoint(*(offset or (0, 0)))
    end = start + QtCore.QPoint(dx, dy)
    QTest.mousePress(v, QtCore.Qt.MiddleButton, pos=start); wait(40)
    QTest.mouseMove(v, end); wait(40)
    QTest.mouseRelease(v, QtCore.Qt.MiddleButton, pos=end); wait(170)
def middle_arc(v):
    v = view()
    c = QtCore.QPoint(v.width() // 2, v.height() // 2)
    pts = [c + QtCore.QPoint(-200, 0), c + QtCore.QPoint(-140, -140), c + QtCore.QPoint(0, -200), c + QtCore.QPoint(140, -140)]
    QTest.mousePress(v, QtCore.Qt.MiddleButton, pos=pts[0]); wait(40)
    for p in pts[1:]:
        QTest.mouseMove(v, p); wait(40)
    QTest.mouseRelease(v, QtCore.Qt.MiddleButton, pos=pts[-1]); wait(170)
def multiple_of(v, step, tol=2e-4):
    return abs(v / step - round(v / step)) < tol
def translation():
    return cmds.xform("jBox", q=True, ws=True, t=True)
def rotation():
    return [cmds.getAttr("jBox.rotate" + a) for a in "XYZ"]
def matrix():
    return cmds.xform("jBox", q=True, ws=True, matrix=True)
def rot_angle_deg(m0, m1):
    a = [m0[0:3], m0[4:7], m0[8:11]]
    b = [m1[0:3], m1[4:7], m1[8:11]]
    tr = sum(a[r][c] * b[r][c] for r in range(3) for c in range(3))
    return math.degrees(math.acos(max(-1.0, min(1.0, (tr - 1.0) / 2.0))))
def scale():
    return [cmds.getAttr("jBox.scale" + a) for a in "XYZ"]

def main():
    try:
        cmds.file(new=True, force=True)
        cmds.currentUnit(linear="cm")
        cmds.polyCube(name="jBox")
        cmds.select("jBox", replace=True)
        wait(200)
        v = view()
        dock = tool_dock()
        main = main_win()
        box = main.findChild(QtWidgets.QComboBox, "workspaceBox")
        dock.show(); dock.raise_(); wait(200)
        v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_W); wait(180)
        mode, size = transform_controls()
        check("Tool Settings step-snap controls present", mode is not None and size is not None)
        if mode is None or size is None:
            log("DONE FAIL"); os._exit(1)
        pt, under_ok, under_name = pointer_at(v)
        check("pointer over viewport resolves to the view", under_ok, under_name)

        # Move tool: J drives both the drag and the Move Tool Settings step-snap controls.
        check("Move Step Snap starts Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value(), size.isEnabled()))

        # Pressing J must not change the pointer's cursor, even though it enables the disabled Step Snap fields.
        QTest.mouseMove(v, QtCore.QPoint(v.width() // 2, v.height() // 2)); wait(80)
        before_view = cursor_state(main)
        before_field_cur = field_cursor(size)
        pointer_at(v); j_down()
        check("J over viewport leaves the pointer cursor unchanged",
              cursor_state(main) == before_view and app().overrideCursor() is None,
              (before_view, cursor_state(main)))
        j_up()
        check("J release over viewport leaves the pointer cursor unchanged",
              cursor_state(main) == before_view, (before_view, cursor_state(main)))
        check("J release restores the step field's own cursor",
              field_cursor(size) == before_field_cur, (before_field_cur, field_cursor(size)))
        # Over the Tool Settings controls, including a disabled step field and the Step Snap list.
        QTest.mouseMove(mode, QtCore.QPoint(mode.width() // 2, mode.height() // 2)); wait(100)
        before_mode = cursor_state(main)
        j_down()
        check("J over Tool Settings controls leaves the pointer cursor unchanged",
              cursor_state(main) == before_mode and app().overrideCursor() is None,
              (before_mode, cursor_state(main)))
        j_up()
        check("J release over Tool Settings controls leaves the pointer cursor unchanged",
              cursor_state(main) == before_mode, (before_mode, cursor_state(main)))
        QTest.mouseMove(size, QtCore.QPoint(size.width() // 2, size.height() // 2)); wait(100)
        before_size = cursor_state(main)
        j_down()
        check("J over a disabled Tool Settings step field leaves the pointer cursor unchanged",
              cursor_state(main) == before_size and app().overrideCursor() is None,
              (before_size, cursor_state(main)))
        j_up()
        check("J release over a disabled Tool Settings step field leaves the pointer cursor unchanged",
              cursor_state(main) == before_size, (before_size, cursor_state(main)))
        t0 = translation()
        middle_drag(v, 70, 30)
        t1 = translation()
        moved = [abs(b - a) for a, b in zip(t0, t1)]
        check("Move drag without J is free", max(moved) > 0.05 and
              not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (t0, t1))
        pointer_at(v); j_down()
        check("J over viewport sets Move Step Snap to Relative 1.0",
              mode.currentText() == "Relative" and size.isEnabled() and abs(size.value() - 1.0) < 1e-6,
              (mode.currentText(), size.value(), size.isEnabled()))
        check("J over viewport leaves saved manipMoveContext snap off", manip_flags() == [False, False, False], manip_flags())
        u_early, _, _, _ = uv_controls()
        check("J over viewport does not touch UV contexts",
              all(not f for f in uv_snap_flags()) and
              all(u_early[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode") if k in u_early),
              uv_snap_flags())
        shot("2184-j-viewport-move")
        t2 = translation()
        middle_drag(v, 70, 30)
        t3 = translation()
        moved = [abs(b - a) for a, b in zip(t2, t3)]
        check("J steps the viewport Move drag in 1 unit",
              max(moved) > 0.05 and all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (t2, t3))
        j_up()
        check("J release restores Move Step Snap Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value(), size.isEnabled()))
        t4 = translation()
        middle_drag(v, 53, 17)
        t5 = translation()
        moved = [abs(b - a) for a, b in zip(t4, t5)]
        check("Move drag after J release is free again", max(moved) > 0.05 and
              not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (t4, t5))

        # A saved step size stays intact through the hold and wins over the J fallback.
        cmds.manipMoveContext("Move", e=True, snap=True, snapValue=2.5); wait(180)
        check("saved Move step shows in Tool Settings", mode.currentText() == "Relative" and abs(size.value() - 2.5) < 1e-6,
              (mode.currentText(), size.value()))
        pointer_at(v); j_down()
        check("J keeps saved Move step 2.5", mode.currentText() == "Relative" and abs(size.value() - 2.5) < 1e-6,
              (mode.currentText(), size.value()))
        t6 = translation()
        middle_drag(v, 70, 30)
        t7 = translation()
        moved = [abs(b - a) for a, b in zip(t6, t7)]
        check("saved Move step 2.5 drives the J stepped drag",
              max(moved) > 0.05 and all(multiple_of(d, 2.5) for d in moved if abs(d) > 1e-6), (t6, t7))
        j_up()
        check("J release leaves persistent Move step 2.5",
              mode.currentText() == "Relative" and abs(size.value() - 2.5) < 1e-6 and size.isEnabled() and
              cmds.manipMoveContext("Move", q=True, snap=True) is True, (mode.currentText(), size.value()))
        cmds.manipMoveContext("Move", e=True, snap=False, snapValue=1.0); wait(180)

        # Rotate tool: J steps the drag in 15 degrees and the Tool Settings section follows it.
        v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_E); wait(180)
        check("Rotate Step Snap starts Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value()))
        m_free0 = matrix()
        middle_arc(v)
        ang_free = rot_angle_deg(m_free0, matrix())
        check("Rotate drag without J is free", ang_free > 1.0 and not multiple_of(ang_free, 15.0, 0.02), ang_free)
        pointer_at(v); j_down()
        check("J over viewport sets Rotate Step Snap to Relative 15.0",
              mode.currentText() == "Relative" and size.isEnabled() and abs(size.value() - 15.0) < 1e-6,
              (mode.currentText(), size.value()))
        m0 = matrix()
        middle_arc(v)
        ang = rot_angle_deg(m0, matrix())
        check("J steps the viewport Rotate drag in 15 degrees",
              ang > 1.0 and abs(ang / 15.0 - round(ang / 15.0)) < 0.01, ang)
        j_up()
        check("J release restores Rotate Step Snap Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value()))

        # Scale tool: J steps the drag by 1.0 and the Tool Settings section follows it.
        v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_R); wait(180)
        check("Scale Step Snap starts Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value()))
        pointer_at(v); j_down()
        check("J over viewport sets Scale Step Snap to Relative 1.0",
              mode.currentText() == "Relative" and size.isEnabled() and abs(size.value() - 1.0) < 1e-6,
              (mode.currentText(), size.value()))
        s0 = scale()
        middle_drag(v, 90, 0)
        s1 = scale()
        changed = [abs(b - a) for a, b in zip(s0, s1) if abs(b - a) > 1e-4]
        check("J steps the viewport Scale drag in 1 unit",
              bool(changed) and all(multiple_of(d, 1.0) for d in changed), (s0, s1))
        j_up()
        check("J release restores Scale Step Snap Off and disabled", mode.currentText() == "Off" and not size.isEnabled(),
              (mode.currentText(), size.value()))

        # Regular Move tool: a real left-button drag on the translate handle (the centre handle at the pivot)
        # follows J, and the Move Tool Settings Step Snap page arms the same drag without J (#2184).
        def reset_box():
            cmds.selectMode("object")
            cmds.select("jBox", replace=True); wait(80)
            cmds.move(0, 0, 0, "jBox", absolute=True)
            cmds.rotate(0, 0, 0, "jBox", absolute=True)
            cmds.scale(1, 1, 1, "jBox", absolute=True)
            wait(100)
            cmds.select("jBox", replace=True); wait(80)
            vv = view(); vv.setFocus(); QTest.keyClick(vv, QtCore.Qt.Key_W); wait(140)
        def left_drag_at(p, dx=70, dy=35):
            vv = view(); e = p + QtCore.QPoint(dx, dy)
            QTest.mousePress(vv, QtCore.Qt.LeftButton, pos=p); wait(40)
            QTest.mouseMove(vv, e); wait(40)
            QTest.mouseRelease(vv, QtCore.Qt.LeftButton, pos=e); wait(160)
        def move_handle():
            vv = view()
            return QtCore.QPoint(vv.width() // 2, vv.height() // 2)
        def find_move_handle():
            vv = view()
            c = QtCore.QPoint(vv.width() // 2, vv.height() // 2)
            for radius in (0, 12, 24, 36, 48, 60, 72, 84, 96):
                for dx in (-radius, 0, radius):
                    for dy in (-radius, 0, radius):
                        if radius and abs(dx) != radius and abs(dy) != radius:
                            continue
                        p = c + QtCore.QPoint(dx, dy)
                        cmds.select("jBox", replace=True); wait(50)
                        a = translation(); left_drag_at(p, 40, 20); b = translation()
                        if max(abs(y - x) for x, y in zip(a, b)) > 1e-3:
                            cmds.undo(); wait(80)
                            cmds.select("jBox", replace=True); wait(50)
                            return p
            return None
        reset_box()
        f0 = translation(); left_drag_at(move_handle()); f1 = translation()
        moved = [abs(b - a) for a, b in zip(f0, f1)]
        check("Move handle left drag without J is free",
              max(moved) > 0.05 and not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (f0, f1))
        cmds.undo(); wait(100)

        # A saved step value left while Step Snap is Off must not defeat the held-J fallback.
        cmds.manipMoveContext("Move", e=True, snap=False); wait(120)
        cmds.manipMoveContext("Move", e=True, snapValue=0.001); wait(160)
        reset_box()
        pointer_at(view()); j_down()
        check("J over viewport shows Move Step Snap Relative 1.0 with a stale saved step",
              mode.currentText() == "Relative" and size.isEnabled() and abs(size.value() - 1.0) < 1e-6,
              (mode.currentText(), size.value(), size.isEnabled()))
        j0 = translation(); left_drag_at(move_handle()); j1 = translation()
        moved = [abs(b - a) for a, b in zip(j0, j1)]
        check("J steps the regular Move handle drag in 1 unit despite a stale saved step",
              max(moved) > 0.05 and all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (j0, j1))
        j_up()
        check("J release leaves the saved Move Step Snap off",
              mode.currentText() == "Off" and not size.isEnabled() and
              cmds.manipMoveContext("Move", q=True, snap=True) is False, (mode.currentText(), size.value()))
        reset_box()
        r0 = translation(); left_drag_at(move_handle(), 70, 35); r1 = translation()
        moved = [abs(b - a) for a, b in zip(r0, r1)]
        check("Move handle drag after J release is free",
              max(moved) > 0.05 and not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (r0, r1))
        cmds.undo(); wait(100)

        # Move Tool Settings Step Snap without J: Relative 2.5 arms the view; Off clears it; Absolute lands
        # the object on whole world steps.
        reset_box()
        mode.setCurrentIndex(1); mode.activated.emit(1); wait(100)
        size.setValue(2.5); wait(200)
        cmds.select("jBox", replace=True); wait(80)
        s0 = translation(); left_drag_at(move_handle(), 120, 0); s1 = translation()
        moved = [abs(b - a) for a, b in zip(s0, s1)]
        check("Move Tool Settings Step Snap Relative arms the drag without J",
              max(moved) > 0.05 and all(multiple_of(d, 2.5) for d in moved if abs(d) > 1e-6), (s0, s1))
        cmds.undo(); wait(100)

        # A step set in Preferences owns the views: refreshing Tool Settings must not put the saved context step
        # (2.5) back over the Preferences step (3).
        pref_dlg = open_preferences()
        pref_spin = preferences_spin(pref_dlg, "Snapping", "Move step") if pref_dlg is not None else None
        check("Preferences Snapping Move step field present", pref_spin is not None)
        if pref_spin is not None:
            pref_spin.setValue(3.0); wait(80)
            save_preferences(pref_dlg)
            reset_box()
            p0 = translation(); left_drag_at(move_handle(), 80, 0); p1 = translation()
            moved = [abs(b - a) for a, b in zip(p0, p1)]
            check("Preferences Move step stays armed over the saved context step",
                  max(moved) > 0.05 and all(multiple_of(d, 3.0, 0.02) for d in moved if abs(d) > 1e-6), (p0, p1))
            cmds.undo(); wait(100)
            pref_dlg = open_preferences()
            pref_spin = preferences_spin(pref_dlg, "Snapping", "Move step") if pref_dlg is not None else None
            if pref_spin is not None:
                pref_spin.setValue(0.0); wait(80)
            if pref_dlg is not None:
                save_preferences(pref_dlg)
            reset_box()
        elif pref_dlg is not None:
            pref_dlg.reject()

        mode.setCurrentIndex(0); mode.activated.emit(0); wait(200)
        check("Move Step Snap Off disables the field", mode.currentText() == "Off" and not size.isEnabled())
        cmds.select("jBox", replace=True); wait(80)
        o0 = translation(); left_drag_at(move_handle(), 120, 0); o1 = translation()
        moved = [abs(b - a) for a, b in zip(o0, o1)]
        check("Move Step Snap Off frees the drag",
              max(moved) > 0.05 and not all(multiple_of(d, 2.5) for d in moved if abs(d) > 1e-6), (o0, o1))
        cmds.undo(); wait(100)
        mode.setCurrentIndex(2); mode.activated.emit(2); wait(100)
        size.setValue(2.0); wait(200)
        reset_box()
        cmds.move(1.3, 0.7, 0.6, "jBox", absolute=True); wait(100)
        cmds.select("jBox", replace=True); wait(80)
        ap = find_move_handle()
        check("moved object's Move translate handle is reachable", ap is not None)
        if ap is not None:
            a0 = translation(); left_drag_at(ap, 55, 25); a1 = translation()
            changed_axes = [i for i, (a, b) in enumerate(zip(a0, a1)) if abs(b - a) > 1e-4]
            check("Move Step Snap Absolute lands the dragged axis on a whole world step",
                  bool(changed_axes) and
                  all(abs(a1[i] - round(a1[i] / 2.0) * 2.0) < 1e-3 for i in changed_axes) and
                  all(abs(a1[i] - a0[i]) < 1e-6 for i in range(3) if i not in changed_axes), (a0, a1))
            cmds.undo(); wait(80)
        cmds.manipMoveContext("Move", e=True, snap=False, snapRelative=True, snapValue=1.0); wait(160)
        mode.setCurrentIndex(0); mode.activated.emit(0); wait(160)
        reset_box()

        # Docked non-viewport editors share the main window: J over them must not arm the active viewport.
        def check_docked_editor(ws, dock_id, child_name):
            check(ws + " workspace available", switch_workspace(ws, box, dock))
            edock = next((w for w in main.findChildren(QtWidgets.QDockWidget, dock_id) if w.isVisible()), None)
            check(dock_id + " docked in the main window", edock is not None and not edock.isFloating())
            target = edock.findChild(QtWidgets.QWidget, child_name) if edock else None
            if target is None and edock:
                target = edock.widget()
            check(ws + " editor widget present", target is not None)
            if target is None:
                return
            v = view()
            v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_W); wait(120)
            pointer_at(target)
            j_down()
            check("J over docked " + ws + " leaves viewport Step Snap Off",
                  mode.currentText() == "Off" and not size.isEnabled() and manip_flags() == [False, False, False],
                  (mode.currentText(), size.value(), manip_flags()))
            t0 = translation()
            middle_drag(view(), 67, 29)
            t1 = translation()
            moved = [abs(b - a) for a, b in zip(t0, t1)]
            check("J over docked " + ws + " does not step viewport drags",
                  max(moved) > 0.05 and not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (t0, t1))
            j_up()
            check("J release over docked " + ws + " leaves viewport Step Snap Off",
                  mode.currentText() == "Off" and not size.isEnabled())

        check_docked_editor("Animation", "workspace_graphEditor", "graphCanvas")
        check_docked_editor("Rendering - Expert", "workspace_renderView", "renderImage")
        check_docked_editor("Rendering - Standard", "workspace_scriptEditor", "scriptEditor")
        check_docked_editor("Rigging", "workspace_nodeEditor", "nodeEditor")
        check("General workspace available", switch_workspace("General", box, dock))
        v = view()
        v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_W); wait(180)

        # UV Editor: J belongs to its own contexts and dedicated controls, with no viewport leakage.
        mel.eval("UVEditor;")
        wait(320)
        cmds.polyCube(name="jUvBox"); cmds.select("jUvBox.map[0:3]", replace=True); wait(250)
        u, canvas, uv_win, uv_ed = uv_controls()
        check("UV Editor and its toolkit controls are open", canvas is not None and all(u.values()), list(u))
        if canvas is None or not all(u.values()):
            log("DONE FAIL"); os._exit(1)
        pt, under_ok, under_name = pointer_at(canvas)
        check("pointer over UV canvas resolves to the canvas", under_ok, under_name)
        check("UV step snaps start Off", uv_snap_flags() == [False, False, False], uv_snap_flags())
        QTest.mouseMove(canvas, QtCore.QPoint(canvas.width() // 2, canvas.height() // 2)); wait(100)
        before_uv = cursor_state(uv_win)
        pointer_at(canvas); j_down()
        check("J over UV Editor leaves the pointer cursor unchanged",
              cursor_state(uv_win) == before_uv and app().overrideCursor() is None,
              (before_uv, cursor_state(uv_win)))
        check("J over UV Editor turns on all three dedicated Step Snap selectors",
              all(u[k].text() == "On" for k in ("moveMode", "rotMode", "scaleMode")) and
              all(u[k].isEnabled() for k in ("moveStep", "rotStep", "scaleStep")),
              [(k, u[k].text() if hasattr(u[k], "text") else u[k].value()) for k in u])
        check("J over UV Editor turns on the UV contexts only",
              uv_snap_flags() == [True, True, True] and manip_flags() == [False, False, False],
              (uv_snap_flags(), manip_flags()))
        check("J over UV Editor leaves viewport Tool Settings step controls untouched",
              mode.currentText() == "Off" and not size.isEnabled(), (mode.currentText(), size.value()))
        shot("2184-j-uv-editor")
        j_up()
        check("J release restores UV Toolkit selectors and UV contexts",
              all(u[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")) and
              all(not u[k].isEnabled() for k in ("moveStep", "rotStep", "scaleStep")) and
              uv_snap_flags() == [False, False, False],
              [(k, u[k].text()) for k in ("moveMode", "rotMode", "scaleMode")])
        check("J release over UV Editor leaves the pointer cursor unchanged",
              cursor_state(uv_win) == before_uv, (before_uv, cursor_state(uv_win)))
        QTest.mouseMove(u["moveStep"], QtCore.QPoint(u["moveStep"].width() // 2, u["moveStep"].height() // 2)); wait(100)
        before_uv_step = cursor_state(uv_win)
        canvas.setFocus(); wait(60)
        j_down()
        check("J over a UV Toolkit step field leaves the pointer cursor unchanged",
              cursor_state(uv_win) == before_uv_step and app().overrideCursor() is None,
              (before_uv_step, cursor_state(uv_win)))
        j_up()
        check("J release over a UV Toolkit step field leaves the pointer cursor unchanged",
              cursor_state(uv_win) == before_uv_step, (before_uv_step, cursor_state(uv_win)))
        QTest.mouseMove(canvas, QtCore.QPoint(canvas.width() // 2, canvas.height() // 2)); wait(80)

        # The main window has the keyboard while a raised UV Editor overlaps it: stacking order, not activeWindow,
        # decides which editor J belongs to.
        view().setFocus()
        main_win().activateWindow(); wait(100)
        uv_win.raise_(); app().processEvents(); wait(100)
        check("main window active while the UV Editor is raised over it",
              app().activeWindow() is main_win() and uv_win.geometry().intersects(main_win().geometry()))
        pointer_at(canvas); j_down()
        check("J over raised UV Editor follows stacking order rather than activeWindow",
              all(u[k].text() == "On" for k in ("moveMode", "rotMode", "scaleMode")) and
              uv_snap_flags() == [True, True, True] and mode.currentText() == "Off" and
              manip_flags() == [False, False, False],
              ([(k, u[k].text()) for k in ("moveMode", "rotMode", "scaleMode")], uv_snap_flags()))
        j_up()
        check("release restores the raised UV Editor",
              all(u[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")) and
              uv_snap_flags() == [False, False, False])

        # Press in one editor, move the pointer to the other and release: the first is restored, the second untouched.
        main.raise_(); main.activateWindow(); wait(100)
        pointer_at(view()); j_down()
        check("viewport press arms only the viewport",
              mode.currentText() == "Relative" and all(u[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")))
        pointer_at(canvas); j_up()
        check("viewport press released over UV restores viewport and leaves UV untouched",
              mode.currentText() == "Off" and not size.isEnabled() and
              all(u[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")) and
              uv_snap_flags() == [False, False, False] and manip_flags() == [False, False, False])
        cmds.selectMode("object")
        cmds.select("jBox", replace=True); wait(120)
        mel.eval("MoveTool;")
        v = view()
        v.setFocus(); QTest.keyClick(v, QtCore.Qt.Key_W); wait(120)
        t_a = translation()
        middle_drag(view(), 70, 30, offset=(0, -60))
        t_b = translation()
        moved = [abs(b - a) for a, b in zip(t_a, t_b)]
        check("viewport drag is free after release over UV",
              max(moved) > 0.05 and not all(multiple_of(d, 1.0) for d in moved if abs(d) > 1e-6), (t_a, t_b))
        uv_win.raise_(); app().processEvents(); wait(80)
        pointer_at(canvas); j_down()
        check("UV press arms only the UV Editor",
              all(u[k].text() == "On" for k in ("moveMode", "rotMode", "scaleMode")) and mode.currentText() == "Off")
        pointer_at(view()); j_up()
        check("UV press released over viewport restores UV and leaves viewport untouched",
              all(u[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")) and
              uv_snap_flags() == [False, False, False] and mode.currentText() == "Off" and
              not size.isEnabled() and manip_flags() == [False, False, False])

        # A persistent UV Rotate step snap survives a J hold and release.
        cmds.texRotateContext("texRotateContext", e=True, snap=True); wait(160)
        pointer_at(canvas); j_down()
        check("J overlays persistent UV Rotate step snap",
              u["rotMode"].text() == "On" and u["rotStep"].isEnabled() and uv_snap_flags() == [True, True, True])
        j_up()
        check("J release restores persistent UV Rotate step snap",
              u["moveMode"].text() == "Off" and u["rotMode"].text() == "On" and u["scaleMode"].text() == "Off" and
              not u["moveStep"].isEnabled() and u["rotStep"].isEnabled() and not u["scaleStep"].isEnabled() and
              uv_snap_flags() == [False, True, False], uv_snap_flags())
        cmds.texRotateContext("texRotateContext", e=True, snap=False); wait(160)

        # UV Scale tool: vertical pointer movement drives V, horizontal drives U, each with step snapping.
        cmds.texScaleContext("texScaleContext", e=True, snap=True, snapValue=0.5); wait(160)
        cmds.polyCube(name="jUvScale"); cmds.select("jUvScale.map[0:3]", replace=True); wait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_R); wait(100)
        w, h = canvas.width(), canvas.height(); sc = min(w, h) * 0.85
        def uv_screen(a, b):
            return QtCore.QPoint(int(round(w / 2 + (a - 0.5) * sc)), int(round(h / 2 - (b - 0.5) * sc)))
        def uvs(mesh, n=4):
            return [tuple(cmds.polyEditUV("%s.map[%d]" % (mesh, i), q=True)) for i in range(n)]
        def canvas_drag(from_pt, to_pt):
            QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=from_pt); wait(40)
            drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(to_pt),
                                        QtCore.QPointF(canvas.mapToGlobal(to_pt)),
                                        QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
            QtWidgets.QApplication.sendEvent(canvas, drag_ev); wait(50)
            QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=to_pt); wait(160)
        def expected_scaled(before, fu, fv):
            return [(round(0.5 + fu * (p[0] - 0.5), 4), round(0.5 + fv * (p[1] - 0.5), 4)) for p in before]
        def all_near(a, b, tol=2e-3):
            return all(abs(x[0] - y[0]) < tol and abs(x[1] - y[1]) < tol for x, y in zip(a, b))
        def set_manual_pivot(a, b):
            canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); wait(60)
            QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=uv_screen(a, b)); wait(80)
            QTest.keyClick(canvas, QtCore.Qt.Key_D); wait(60)
        factor = round(1.0 + math.floor((math.exp(30 * 0.01) - 1.0) / 0.5 + 0.5) * 0.5, 4)
        center = uv_screen(0.5, 0.5)
        set_manual_pivot(0.5, 0.5)
        before = uvs("jUvScale")
        canvas_drag(center, center + QtCore.QPoint(0, -30))
        after = uvs("jUvScale")
        exp = expected_scaled(before, 1.0, factor)
        check("UV Scale vertical drag changes V only with step snap", all_near(after, exp, 2e-3), (before, after, exp))
        # The Y handle sits above the pivot: dragging it vertically changes V, horizontal does not.
        y_handle = center + QtCore.QPoint(0, -20)
        before = uvs("jUvScale")
        canvas_drag(y_handle, y_handle + QtCore.QPoint(0, -30))
        after = uvs("jUvScale")
        exp = expected_scaled(before, 1.0, factor)
        check("UV Scale Y handle vertical drag changes V with step snap", all_near(after, exp, 2e-3), (before, after, exp))
        before = uvs("jUvScale")
        canvas_drag(y_handle, y_handle + QtCore.QPoint(30, 0))
        after = uvs("jUvScale")
        check("UV Scale Y handle horizontal drag leaves UVs alone", all_near(after, before, 2e-3), (before, after))
        # Horizontal movement on the centre handle changes U only.
        set_manual_pivot(0.5, 0.5)
        before = uvs("jUvScale")
        canvas_drag(center, center + QtCore.QPoint(30, 0))
        after = uvs("jUvScale")
        exp = expected_scaled(before, factor, 1.0)
        check("UV Scale horizontal drag changes U only with step snap", all_near(after, exp, 2e-3), (before, after, exp))
        cmds.texScaleContext("texScaleContext", e=True, snap=False, snapValue=1.0); wait(160)

        # Docked UV Editor in the UV Editing workspace: J over its canvas arms the UV contexts only; J over the
        # dock's own chrome arms neither editor (no viewport leakage).
        check("UV Editing workspace available", switch_workspace("UV Editing", box, dock))
        u_dock = next((w for w in main.findChildren(QtWidgets.QDockWidget, "workspace_uvEditor") if w.isVisible()), None)
        check("UV Editor docked in the UV Editing workspace", u_dock is not None and not u_dock.isFloating())
        u3, dcanvas, _, duv = uv_controls()
        check("docked UV Editor toolkit controls present", dcanvas is not None and all(u3.values()), list(u3))
        if u_dock is not None and dcanvas is not None:
            cmds.manipMoveContext("Move", e=True, snap=False, snapRelative=True, snapValue=1.0); wait(160)
            # A point on the dock title bar, outside the UV canvas.
            title_pt = u_dock.mapToGlobal(QtCore.QPoint(u_dock.width() // 2, 6))
            v = view(); v.setFocus(); wait(60)
            QtGui.QCursor.setPos(title_pt); app().processEvents(); wait(60)
            before_title = cursor_state(main)
            j_down()
            check("J over docked UV Editor chrome arms neither viewport nor UV Editor",
                  mode.currentText() == "Off" and not size.isEnabled() and manip_flags() == [False, False, False] and
                  uv_snap_flags() == [False, False, False],
                  (mode.currentText(), size.value(), manip_flags(), uv_snap_flags()))
            check("J over docked UV Editor chrome leaves the pointer cursor unchanged",
                  cursor_state(main) == before_title and app().overrideCursor() is None,
                  (before_title, cursor_state(main)))
            j_up()
            check("J release over docked UV Editor chrome leaves the pointer cursor unchanged",
                  cursor_state(main) == before_title, (before_title, cursor_state(main)))
            # A point on the docked canvas: J arms the UV contexts only.
            dcanvas.setFocus(); wait(80)
            dpt = dcanvas.mapToGlobal(QtCore.QPoint(dcanvas.width() // 2, dcanvas.height() // 2))
            QTest.mouseMove(dcanvas, QtCore.QPoint(dcanvas.width() // 2, dcanvas.height() // 2)); wait(100)
            before_dc = cursor_state(main)
            QtGui.QCursor.setPos(dpt); app().processEvents(); wait(60)
            j_down()
            check("J over docked UV Editor canvas arms the UV contexts only",
                  all(u3[k].text() == "On" for k in ("moveMode", "rotMode", "scaleMode")) and
                  uv_snap_flags() == [True, True, True] and
                  mode.currentText() == "Off" and not size.isEnabled() and manip_flags() == [False, False, False],
                  (uv_snap_flags(), mode.currentText(), manip_flags()))
            check("J over docked UV Editor canvas leaves the pointer cursor unchanged",
                  cursor_state(main) == before_dc and app().overrideCursor() is None,
                  (before_dc, cursor_state(main)))
            j_up()
            check("J release over docked UV Editor restores its controls and contexts",
                  all(u3[k].text() == "Off" for k in ("moveMode", "rotMode", "scaleMode")) and
                  all(not u3[k].isEnabled() for k in ("moveStep", "rotStep", "scaleStep")) and
                  uv_snap_flags() == [False, False, False],
                  [(k, u3[k].text()) for k in ("moveMode", "rotMode", "scaleMode")])
            check("J release over docked UV Editor leaves the pointer cursor unchanged",
                  cursor_state(main) == before_dc, (before_dc, cursor_state(main)))

        check("no check failures", not failures, failures)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    os._exit(0)

QtCore.QTimer.singleShot(900, main)
'''

open(driver, "w").write(DRIVER)
open(mel, "w").write('''python("exec(open('%s').read())");
''' % driver.replace("\\", "/"))
env = dict(os.environ, J_SNAP_RESULT=result, QT_QPA_PLATFORM="offscreen")
if SHOTS:
    env["J_SNAP_SHOTS"] = SHOTS
env["XDG_CONFIG_HOME"] = os.path.join(work, "config")
env["XDG_DATA_HOME"] = os.path.join(work, "data")
log_path = os.path.join(work, "app.log")
with open(log_path, "w") as log:
    try:
        subprocess.run([BIN, "--script", mel], env=env, stdout=log, stderr=log, timeout=180, check=False)
    except subprocess.TimeoutExpired:
        pass
try:
    lines = open(result).read().splitlines()
except OSError:
    lines = []
ok = bool(lines) and lines[-1] == "DONE PASS" and "FAIL" not in "\n".join(lines)
print("\n".join(lines) if lines else open(log_path).read()[-4000:])
print("context_aware_j_snap: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
