#!/usr/bin/env python3
"""UV Editor rework regression check (issue #2027), driven through the built app's embedded Qt.

Usage: uv_editor.py build/aztek

Runs the app with a startup script that opens the UV Editor, then checks the toolkit hierarchy, Move U/V fields and
Step Snap, pivot presets/Modify > Rotate and selection replacement, Clear Selection, selection counter, Measure,
UV Sets multi-mesh edit/propagate, Auto-Load, disabled isolate/colour-management controls, toolbar reset, UV Soft
Selection (toolkit linkage, B tap/drag guide, heat map, weighted edits, Pin Tool context) and icon distinctness.
Exits 0 when all checks pass.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_uv_editor_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")
open(driver, "w").write(r'''
from PySide6 import QtWidgets, QtCore, QtGui
from PySide6.QtTest import QTest
import maya.cmds as cmds, os, re, traceback, shiboken6, math

RESULT = os.environ["UV_EDITOR_RESULT"]
failures = []
def log(s):
    open(RESULT, "a").write(s + "\n")
def check(what, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail else ""))
    if not ok: failures.append(what)

def main():
    try:
        app = QtWidgets.QApplication.instance()
        win = next(w for w in app.topLevelWidgets() if w.windowTitle() == "UV Editor" and w.isVisible())
        keep = []
        def find(n):
            w = win.findChild(QtWidgets.QWidget, n)
            if w is not None: keep.append(w)
            return w
        def top_menu(name):
            for mb in win.findChildren(QtWidgets.QMenuBar):
                for act in mb.actions():
                    if act.text().replace("&", "") == name and act.menu():
                        m = act.menu(); keep.append((mb, act, m)); return m
            return None
        def items(name):
            m = top_menu(name); m.aboutToShow.emit(); acts = list(m.actions()); keep.extend(acts); return acts
        def find_action(menu_name, label):
            for a in items(menu_name):
                if a.text().replace("&", "") == label:
                    keep.append(a); return a
            return None
        canvas = find("uvCanvas")
        mu = find("uvTkMoveU"); mv = find("uvTkMoveV"); retain = find("uvTkRetainSpacing")
        step = find("uvTkMoveStep"); stepmode = find("uvTkMoveSnapMode"); steptoggle = find("uvTkMoveSnapToggle")
        cnt = find("uvTkSelectionCount")

        def manip_diff_pixels(tool_key=QtCore.Qt.Key_W):
            canvas.setFocus(); QTest.keyClick(canvas, tool_key); QTest.qWait(90)
            a = canvas.grab().toImage()
            QTest.keyClick(canvas, QtCore.Qt.Key_Q); QTest.qWait(90)
            b = canvas.grab().toImage()
            QTest.keyClick(canvas, QtCore.Qt.Key_W); QTest.qWait(90)
            return sum(1 for y in range(0, a.height(), 2) for x in range(0, a.width(), 2) if a.pixel(x, y) != b.pixel(x, y))

        # Hierarchy and default state.
        heads = {b.text(): b for b in win.findChildren(QtWidgets.QToolButton) if b.property("uvFold")}
        check("Selection expanded by default", heads.get("Selection") and heads["Selection"].isChecked())
        check("other top-level sections collapsed by default",
              all(not heads[k].isChecked() for k in ("Transform", "Create", "Cut and Sew", "Unfold", "Align and Snap", "Arrange and Layout") if k in heads))
        pin = heads.get("Pinning"); sbt = heads.get("Select By Type"); soft = heads.get("Soft Selection")
        body = pin.parentWidget() if pin else None
        if body is not None: keep.append(body)
        selCountInBody = body.findChild(QtWidgets.QLabel, "uvTkSelectionCount") if body else None
        if selCountInBody is not None: keep.append(selCountInBody)
        check("Pinning nested inside Selection", pin and selCountInBody is not None)
        check("Select By Type nested inside Selection", sbt and sbt.parentWidget() is body)
        check("Soft Selection nested inside Selection", soft and soft.parentWidget() is body)
        check("nested Selection subframes collapsed", pin and not pin.isChecked() and sbt and not sbt.isChecked() and soft and not soft.isChecked())

        # Move U/V fields track the selection bbox and edit one axis only.
        check("object-mode fields show all UV center", abs(mu.value() - 0.5) < 1e-4 and abs(mv.value() - 0.5) < 1e-4, (mu.value(), mv.value()))
        cmds.select("probeCube.map[0:3]", replace=True); QTest.qWait(250)
        check("range selection counts each UV", cnt.text() == "4 UVs selected", cnt.text())
        check("move fields refresh to selection bbox", abs(mu.value() - 0.5) < 1e-4 and abs(mv.value() - 0.125) < 1e-4, (mu.value(), mv.value()))
        before = [cmds.polyEditUV("probeCube.map[%d]" % i, query=True) for i in range(4)]
        mu.setValue(mu.value() + 0.25); mu.editingFinished.emit(); QTest.qWait(200)
        after = [cmds.polyEditUV("probeCube.map[%d]" % i, query=True) for i in range(4)]
        check("U field moves U only keeping spacing and V",
              all(abs((after[i][0] - before[i][0]) - 0.25) < 1e-4 and abs(after[i][1] - before[i][1]) < 1e-4 for i in range(4)),
              (before, after))

        # UV Position HUD follows the cursor.
        def move_event(p):
            return QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p), QtCore.QPointF(canvas.mapToGlobal(p)),
                                     QtCore.Qt.NoButton, QtCore.Qt.NoButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, move_event(QtCore.QPoint(100, 100))); QTest.qWait(80)
        hud1 = canvas.grab().toImage()
        QtWidgets.QApplication.sendEvent(canvas, move_event(QtCore.QPoint(300, 300))); QTest.qWait(80)
        hud2 = canvas.grab().toImage()
        hud_diff = sum(1 for y in range(hud1.height() - 24, hud1.height()) for x in range(min(200, hud1.width()))
                       if hud1.pixel(x, y) != hud2.pixel(x, y))
        check("UV Position HUD follows the cursor", hud_diff > 0, hud_diff)

        # Step Snap enables its field/context, but arrow nudges use polyNudgeUVFactor.
        for a in steptoggle.menu().actions():
            if a.text() == "On": a.trigger()
        QTest.qWait(120)
        check("Step Snap On enables field and context",
              step.isEnabled() and stepmode.text() == "On" and cmds.texMoveContext("texMoveContext", q=True, snap=True) is True)
        step.setValue(0.25); QTest.qWait(100)
        check("Step Snap value reaches context", abs(cmds.texMoveContext("texMoveContext", q=True, snapValue=True) - 0.25) < 1e-6)
        cmds.polyCube(name="moveProbe"); cmds.select("moveProbe.map[0:3]", replace=True); QTest.qWait(250)
        b = [cmds.polyEditUV("moveProbe.map[%d]" % i, query=True) for i in range(4)]
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_Right); QTest.qWait(250)
        a = [cmds.polyEditUV("moveProbe.map[%d]" % i, query=True) for i in range(4)]
        check("arrow nudge uses move factor, not Step Snap", all(abs((a[i][0] - b[i][0]) - 0.1) < 1e-4 for i in range(4)), (b, a))
        retain.setChecked(False); QTest.qWait(80)
        check("Retain component spacing updates context", cmds.texMoveContext("texMoveContext", q=True, snapComponentsRelative=True) is False)
        cur = find("uvTkMoveU").value()
        find("uvTkMoveU").setValue(cur + 0.1); find("uvTkMoveU").editingFinished.emit(); QTest.qWait(250)
        us = [round(cmds.polyEditUV("moveProbe.map[%d]" % i, query=True)[0], 4) for i in range(4)]
        check("Retain off collapses U to the absolute value", all(abs(u - round(cur + 0.1, 4)) < 1e-4 for u in us), us)
        retain.setChecked(True); QTest.qWait(80)

        # Pivot preset drives Modify > Rotate; D/Insert sync Edit Pivot; selection changes reset a manual pivot.
        def uvs(mesh, n=4):
            return [cmds.polyEditUV("%s.map[%d]" % (mesh, i), query=True) for i in range(n)]
        def expected_rotation(before, pu, pv):
            return [(round(pu - (p[1] - pv), 4), round(pv + (p[0] - pu), 4)) for p in before]
        def all_near(a, b, tol=1e-3):
            return len(a) == len(b) and all(abs(a[i][j] - b[i][j]) < tol for i in range(len(a)) for j in range(2))

        cmds.polyCube(name="rotProbe"); cmds.select("rotProbe.map[0:3]", replace=True); QTest.qWait(250)
        find("uvTkPivot0").click(); QTest.qWait(100)
        before = uvs("rotProbe")
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("rotProbe")
        pv = (min(p[0] for p in before), max(p[1] for p in before))
        exp = expected_rotation(before, pv[0], pv[1])
        check("Modify > Rotate turns about the top-left preset", all_near(after, exp), (before, after, exp))
        find("uvTkPivot4").click(); QTest.qWait(80)

        edit = find("uvTkEditPivot")
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        check("D syncs Edit Pivot button", edit.isChecked())
        QTest.keyClick(canvas, QtCore.Qt.Key_Insert); QTest.qWait(80)
        check("Insert exits Edit Pivot", not edit.isChecked())
        QTest.keyClick(canvas, QtCore.Qt.Key_Insert); QTest.qWait(80)
        check("Insert enters Edit Pivot", edit.isChecked())
        check("Edit Pivot keeps the regular arrow cursor",
              canvas.cursor().shape() == QtCore.Qt.CursorShape.ArrowCursor,
              canvas.cursor().shape())
        win.setCursor(QtCore.Qt.CursorShape.SizeHorCursor); QTest.qWait(60)
        check("UV Editor dock rejects the horizontal resize pointer",
              win.cursor().shape() == QtCore.Qt.CursorShape.ArrowCursor,
              win.cursor().shape())
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)

        w, h = canvas.width(), canvas.height(); sc = min(w, h) * 0.85
        def uv_screen(u, v):
            return QtCore.QPoint(int(round(w / 2 + (u - 0.5) * sc)), int(round(h / 2 - (v - 0.5) * sc)))
        def uv_at_screen(p):
            return (0.5 + (p.x() - w / 2) / sc, 0.5 - (p.y() - h / 2) / sc)

        # Step Snap: all three selectors share Move's triangle + On/Off field; Rotate and Scale apply their steps in
        # the toolkit and on canvas drags, and holding J holds Step Snap on with the toolkit following live.
        move_mode = find("uvTkMoveSnapMode")
        rot_mode = find("uvTkRotateSnapMode"); scale_mode = find("uvTkScaleSnapMode")
        rot_toggle = find("uvTkRotateSnapToggle"); scale_toggle = find("uvTkScaleSnapToggle")
        rot_step = find("uvTkRotateStep"); scale_step = find("uvTkScaleStep")
        def trigger_snap(toggle, label):
            for a in toggle.menu().actions():
                if a.text() == label:
                    a.trigger(); return True
            return False
        selectors_ok = all(isinstance(mode, QtWidgets.QLineEdit) and mode.isReadOnly() for mode in (move_mode, rot_mode, scale_mode))
        geometry_ok = all(toggle.geometry().right() < mode.geometry().left()
                          for toggle, mode in ((steptoggle, move_mode), (rot_toggle, rot_mode), (scale_toggle, scale_mode)))
        sizes_ok = all((toggle.width(), toggle.height()) == (16, 20) and (mode.width(), mode.height()) == (58, 18)
                       for toggle, mode in ((steptoggle, move_mode), (rot_toggle, rot_mode), (scale_toggle, scale_mode)))
        menus_ok = all([a.text() for a in toggle.menu().actions()] == ["Off", "On"]
                       for toggle in (steptoggle, rot_toggle, scale_toggle))
        check("Move/Rotate/Scale Step Snap selectors share triangle + On/Off field",
              selectors_ok and geometry_ok and sizes_ok and menus_ok,
              (selectors_ok, geometry_ok, sizes_ok, menus_ok))
        for toggle in (steptoggle, rot_toggle, scale_toggle):
            trigger_snap(toggle, "Off")
        QTest.qWait(100)
        check("Step Snap controls Off disable fields and contexts",
              all(mode.text() == "Off" for mode in (move_mode, rot_mode, scale_mode)) and
              all(not field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is False and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is False and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is False)
        canvas.setFocus(); QTest.keyPress(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J press holds Move/Rotate/Scale Step Snap on with controls synchronized",
              all(mode.text() == "On" for mode in (move_mode, rot_mode, scale_mode)) and
              all(field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is True and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True)
        QTest.keyRelease(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J release turns Move/Rotate/Scale Step Snap back off with controls synchronized",
              all(mode.text() == "Off" for mode in (move_mode, rot_mode, scale_mode)) and
              all(not field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is False and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is False and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is False)
        # Holding J enables every tool while held, then releasing restores each tool's prior state.
        trigger_snap(rot_toggle, "On"); QTest.qWait(80)
        canvas.setFocus(); QTest.keyPress(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J press temporarily holds all Step Snaps on",
              all(mode.text() == "On" for mode in (move_mode, rot_mode, scale_mode)) and
              all(field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is True and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True)
        QTest.keyRelease(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J release restores prior Step Snap states",
              move_mode.text() == "Off" and rot_mode.text() == "On" and scale_mode.text() == "Off" and
              not step.isEnabled() and rot_step.isEnabled() and not scale_step.isEnabled() and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is False and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is False)
        trigger_snap(rot_toggle, "Off"); QTest.qWait(80)

        def set_manual_pivot(u, v):
            canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(60)
            QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=uv_screen(u, v)); QTest.qWait(80)
            QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(60)
        def rotated(before, pu, pv, deg):
            r = math.radians(deg); c, s = math.cos(r), math.sin(r)
            return [(round(pu + (p[0] - pu) * c - (p[1] - pv) * s, 4),
                     round(pv + (p[0] - pu) * s + (p[1] - pv) * c, 4)) for p in before]

        # Move Step Snap applies its increment to a canvas manipulator drag.
        trigger_snap(steptoggle, "On"); step.setValue(0.25); QTest.qWait(80)
        check("Move Step Snap UI updates context",
              move_mode.text() == "On" and step.isEnabled() and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is True and
              abs(cmds.texMoveContext("texMoveContext", q=True, snapValue=True) - 0.25) < 1e-6)
        cmds.polyCube(name="snapMove"); cmds.select("snapMove.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_W); QTest.qWait(60)
        before = uvs("snapMove")
        p0 = uv_screen((min(p[0] for p in before) + max(p[0] for p in before)) / 2,
                       (min(p[1] for p in before) + max(p[1] for p in before)) / 2)
        p1 = p0 + QtCore.QPoint(int(round(0.37 * sc)), int(round(-0.31 * sc)))
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(150)
        after = uvs("snapMove")
        du = (p1.x() - p0.x()) / sc; dv = -(p1.y() - p0.y()) / sc
        ex = round(round(du / 0.25) * 0.25, 4); ey = round(round(dv / 0.25) * 0.25, 4)
        check("Move Step Snap snaps a canvas drag in increments",
              all_near([(round(p[0] + ex, 4), round(p[1] + ey, 4)) for p in before], after, 2e-3),
              (before, after, ex, ey, du, dv))

        # Rotate Step Snap rounds the toolkit turn and a canvas rotate drag to its increment.
        trigger_snap(rot_toggle, "On"); rot_step.setValue(30.0); QTest.qWait(80)
        check("Rotate Step Snap UI updates context",
              rot_mode.text() == "On" and rot_step.isEnabled() and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              abs(cmds.texRotateContext("texRotateContext", q=True, snapValue=True) - 30.0) < 1e-6)
        cmds.polyCube(name="snapRotTk"); cmds.select("snapRotTk.map[0:3]", replace=True); QTest.qWait(250)
        set_manual_pivot(0.5, 0.5)
        find("uvTkRotateValue").setValue(40.0); QTest.qWait(60)
        before = uvs("snapRotTk")
        find("uvTkRotateCcw").click(); QTest.qWait(250)
        after = uvs("snapRotTk")
        exp = rotated(before, 0.5, 0.5, 30.0)
        check("Rotate Step Snap snaps the toolkit Rotate action", all_near(after, exp, 2e-3), (before, after, exp))
        cmds.polyCube(name="snapRotDrag"); cmds.select("snapRotDrag.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_E); QTest.qWait(60)
        set_manual_pivot(0.5, 0.5)
        before = uvs("snapRotDrag")
        p0 = uv_screen(0.5, 0.5); p1 = p0 + QtCore.QPoint(-86, 0)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(150)
        after = uvs("snapRotDrag")
        exp = rotated(before, 0.5, 0.5, 30.0)
        check("Rotate Step Snap snaps a canvas rotate drag", all_near(after, exp, 2e-3), (before, after, exp))

        # Scale Step Snap rounds the toolkit Scale action and a canvas scale drag to its increment.
        trigger_snap(scale_toggle, "On"); scale_step.setValue(0.5); QTest.qWait(80)
        check("Scale Step Snap UI updates context",
              scale_mode.text() == "On" and scale_step.isEnabled() and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True and
              abs(cmds.texScaleContext("texScaleContext", q=True, snapValue=True) - 0.5) < 1e-6)
        cmds.polyCube(name="snapScaleTk"); cmds.select("snapScaleTk.map[0:3]", replace=True); QTest.qWait(250)
        set_manual_pivot(0.5, 0.5)
        find("uvTkScaleFactor").setValue(1.8); QTest.qWait(60)
        before = uvs("snapScaleTk")
        find("uvTkScaleBtn").click(); QTest.qWait(250)
        after = uvs("snapScaleTk")
        exp = [(round(0.5 + 2.0 * (p[0] - 0.5), 4), round(0.5 + 2.0 * (p[1] - 0.5), 4)) for p in before]
        check("Scale Step Snap snaps the toolkit Scale action", all_near(after, exp, 2e-3), (before, after, exp))
        cmds.polyCube(name="snapScaleDrag"); cmds.select("snapScaleDrag.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_R); QTest.qWait(60)
        set_manual_pivot(0.5, 0.5)
        before = uvs("snapScaleDrag")
        p0 = uv_screen(0.5, 0.5); p1 = p0 + QtCore.QPoint(30, 0)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(150)
        after = uvs("snapScaleDrag")
        raw_s = math.exp(30 * 0.01)
        factor = round(1.0 + math.floor((raw_s - 1.0) / 0.5 + 0.5) * 0.5, 4)
        exp = [(round(0.5 + factor * (p[0] - 0.5), 4), round(0.5 + 1.0 * (p[1] - 0.5), 4)) for p in before]
        check("Scale Step Snap snaps horizontal canvas movement to U only",
              all_near(after, exp, 2e-3), (before, after, exp, factor, raw_s))
        # Vertical movement drives V, with the same additive step snap on (factor - 1).
        cmds.polyCube(name="snapScaleDragV"); cmds.select("snapScaleDragV.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_R); QTest.qWait(60)
        set_manual_pivot(0.5, 0.5)
        before = uvs("snapScaleDragV")
        p0 = uv_screen(0.5, 0.5); p1 = p0 + QtCore.QPoint(0, -30)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(150)
        after = uvs("snapScaleDragV")
        exp = [(round(0.5 + 1.0 * (p[0] - 0.5), 4), round(0.5 + factor * (p[1] - 0.5), 4)) for p in before]
        check("Scale Step Snap snaps vertical canvas movement to V only",
              all_near(after, exp, 2e-3), (before, after, exp, factor, raw_s))

        # A return-to-origin scale drag is the identity even when the step does not divide 1.
        scale_step.setValue(2.0); QTest.qWait(80)
        cmds.polyCube(name="snapScaleReturn"); cmds.select("snapScaleReturn.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_R); QTest.qWait(60)
        set_manual_pivot(0.5, 0.5)
        before = uvs("snapScaleReturn")
        p0 = uv_screen(0.5, 0.5); p1 = p0 + QtCore.QPoint(80, 0)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        preview = uvs("snapScaleReturn")
        check("Scale Step Snap previews an outward snapped scale before returning",
              not all_near(preview, before, 1e-4), (before, preview))
        drag_back = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p0), QtCore.QPointF(canvas.mapToGlobal(p0)),
                                      QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_back); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(150)
        after = uvs("snapScaleReturn")
        check("Scale Step Snap keeps identity on a return-to-origin drag",
              abs(cmds.texScaleContext("texScaleContext", q=True, snapValue=True) - 2.0) < 1e-6 and
              all_near(after, before, 1e-4), (before, after))

        # A 1 px drag with Step Snap 2 snaps its additive delta (exp(0.01) - 1) to 0, staying at identity.
        cmds.polyCube(name="snapScaleOnePx"); cmds.select("snapScaleOnePx.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_R); QTest.qWait(60)
        set_manual_pivot(0.5, 0.5)
        before = uvs("snapScaleOnePx")
        p0 = uv_screen(0.5, 0.5); p1 = p0 + QtCore.QPoint(1, 0)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(150)
        after = uvs("snapScaleOnePx")
        check("Scale Step Snap keeps identity on a 1 px drag with step 2",
              abs(cmds.texScaleContext("texScaleContext", q=True, snapValue=True) - 2.0) < 1e-6 and
              all_near(after, before, 1e-4), (before, after))

        # Holding J while all three are already on keeps them on, and releasing leaves them on.
        canvas.setFocus(); QTest.keyPress(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J press keeps previously enabled Step Snaps on",
              all(mode.text() == "On" for mode in (move_mode, rot_mode, scale_mode)) and
              all(field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is True and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True)
        QTest.keyRelease(canvas, QtCore.Qt.Key_J); QTest.qWait(140)
        check("J release leaves previously enabled Step Snaps on",
              all(mode.text() == "On" for mode in (move_mode, rot_mode, scale_mode)) and
              all(field.isEnabled() for field in (step, rot_step, scale_step)) and
              cmds.texMoveContext("texMoveContext", q=True, snap=True) is True and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True)

        # Leave the toolkit at its defaults for the checks that follow.
        for toggle in (steptoggle, rot_toggle, scale_toggle):
            trigger_snap(toggle, "Off")
        step.setValue(0.10); rot_step.setValue(15.0); scale_step.setValue(1.0)
        find("uvTkRotateValue").setValue(90.0); find("uvTkScaleFactor").setValue(2.0)
        find("uvTkResetPivot").click(); QTest.qWait(100)

        # External selection replacement drops the manual pivot (multi-UV selection so rotation is not trivial).
        cmds.polyCube(name="pivProbe"); cmds.select("pivProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=uv_screen(0.5, 0.5)); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        cmds.select("pivProbe.map[0:1]", replace=True); QTest.qWait(250)
        before = uvs("pivProbe", 2)
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("pivProbe", 2)
        bx = (min(p[0] for p in before) + max(p[0] for p in before)) / 2
        by = (min(p[1] for p in before) + max(p[1] for p in before)) / 2
        exp = expected_rotation(before, bx, by)
        stale = expected_rotation(before, 0.5, 0.5)
        check("external selection replacement clears the edited pivot",
              all_near(after, exp) and not all_near(after, stale), (before, after, exp, stale))

        # Select All clears a stale edited pivot too.
        cmds.polyCube(name="allProbe"); cmds.select("allProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=uv_screen(0.75, 0.75)); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        find_action("Select", "All").trigger(); QTest.qWait(250)
        sel_all = cmds.ls(sl=True, flatten=True)
        before = uvs("allProbe")
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("allProbe")
        exp = expected_rotation(before, 0.5, 0.5)
        stale = expected_rotation(before, 0.75, 0.75)
        check("Select All clears the stale edited pivot", all_near(after, exp) and not all_near(after, stale),
              (before, after, exp, stale, sel_all, cnt.text()))

        # X snaps the pivot to the grid; V snaps it to the nearest UV.
        cmds.polyCube(name="snapX"); cmds.select("snapX.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.keyPress(canvas, QtCore.Qt.Key_X); QTest.qWait(40)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=uv_screen(0.34, 0.66)); QTest.qWait(100)
        QTest.keyRelease(canvas, QtCore.Qt.Key_X); QTest.qWait(40)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("snapX")
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("snapX")
        exp = expected_rotation(before, 0.3, 0.7)
        check("X snaps the edited pivot to the grid", all_near(after, exp), (before, after, exp))

        cmds.polyCube(name="snapV"); cmds.select("snapV.map[0:3]", replace=True); QTest.qWait(250)
        q0 = uvs("snapV", 1)[0]
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.keyPress(canvas, QtCore.Qt.Key_V); QTest.qWait(40)
        near_pt = uv_screen(q0[0], q0[1]) + QtCore.QPoint(4, -3)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=near_pt); QTest.qWait(100)
        QTest.keyRelease(canvas, QtCore.Qt.Key_V); QTest.qWait(40)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("snapV")
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("snapV")
        exp = expected_rotation(before, q0[0], q0[1])
        check("V snaps the edited pivot to the nearest UV", all_near(after, exp), (before, after, exp))

        # Dragging the pivot and the toolkit Scale action use the edited pivot.
        cmds.polyCube(name="dragProbe"); cmds.select("dragProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        p0 = uv_screen(0.5, 0.5); p1 = uv_screen(0.6, 0.4)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(50)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(50)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("dragProbe")
        find_action("Modify", "Rotate").trigger(); QTest.qWait(250)
        after = uvs("dragProbe")
        dpu, dpv = uv_at_screen(p1)
        exp = expected_rotation(before, dpu, dpv)
        check("dragging the edited pivot moves it", all_near(after, exp), (before, after, exp))

        cmds.polyCube(name="scaleProbe"); cmds.select("scaleProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        piv25 = uv_screen(0.25, 0.25)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=piv25); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        pu, pv = uv_at_screen(piv25)
        before = uvs("scaleProbe")
        find("uvTkScaleBtn").click(); QTest.qWait(250)
        after = uvs("scaleProbe")
        exp = [(round(pu + 2.0 * (p[0] - pu), 4), round(pv + 2.0 * (p[1] - pv), 4)) for p in before]
        check("toolkit Scale uses the edited pivot", all_near(after, exp), (before, after, exp))

        cmds.polyCube(name="rotTkProbe"); cmds.select("rotTkProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=piv25); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("rotTkProbe")
        find("uvTkRotateCcw").click(); QTest.qWait(250)
        after = uvs("rotTkProbe")
        exp = expected_rotation(before, pu, pv)
        check("toolkit Rotate uses the edited pivot", all_near(after, exp), (before, after, exp))

        cmds.polyCube(name="flipProbe"); cmds.select("flipProbe.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=piv25); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("flipProbe")
        find_action("Modify", "Flip").trigger(); QTest.qWait(250)
        after = uvs("flipProbe")
        exp = [(round(2.0 * pu - p[0], 4), round(p[1], 4)) for p in before]
        check("Modify > Flip mirrors about the edited pivot", all_near(after, exp), (before, after, exp))

        # Shift+right marking menus: per selection mode, checked for entries, option boxes, submenus and actions.
        def visible_marking_menus():
            return [w for w in app.allWidgets() if w.isVisible() and "MarkingMenu" in w.metaObject().className()]

        def close_marking_menus():
            for m in list(visible_marking_menus()):
                if shiboken6.isValid(m):
                    QTest.keyClick(m, QtCore.Qt.Key_Escape)
            QTest.qWait(60)

        def open_shift_menu(click_pos):
            close_marking_menus()
            canvas.setFocus()
            QTest.mousePress(canvas, QtCore.Qt.RightButton, QtCore.Qt.ShiftModifier, pos=click_pos)
            QTest.qWait(80)
            ms = [m for m in visible_marking_menus() if shiboken6.isValid(m)]
            return ms[-1] if ms else None

        def menu_center(m, click_pos):
            return canvas.mapToGlobal(click_pos) - m.mapToGlobal(QtCore.QPoint(0, 0))

        def send_menu_move(m, pt, buttons=QtCore.Qt.NoButton):
            g = m.mapToGlobal(pt)
            ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(pt), QtCore.QPointF(g),
                                   QtCore.Qt.NoButton, buttons, QtCore.Qt.ShiftModifier)
            QtWidgets.QApplication.sendEvent(m, ev)

        def pick_menu_point(m, local):
            g = m.mapToGlobal(local)
            ev = QtGui.QMouseEvent(QtCore.QEvent.Type.MouseButtonRelease, QtCore.QPointF(local), QtCore.QPointF(g),
                                   QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
            QtWidgets.QApplication.sendEvent(m, ev)

        def expected_menu_geometry(m, spec):
            fm = QtGui.QFontMetrics(m.font())
            compass = any(it[1] >= 0 for it in spec)
            list_w = 40
            for label, d, opt, sub, sep, w0, tip in spec:
                if d < 0:
                    w = 24 + fm.horizontalAdvance(label) + 24 + (12 if opt else 0) + (12 if sub else 0)
                    list_w = max(list_w, w)
            list_x = -(list_w // 2)
            list_y = 88 if compass else 14
            side_x = (0, 40, 56, 40, 0, -40, -56, -40)
            row_y = (-55, -29, 0, 29, 55, 29, 0, -29)
            rects = []
            for label, d, opt, sub, sep, w0, tip in spec:
                if d >= 0:
                    w = w0 if w0 > 0 else max(24, fm.horizontalAdvance(label) + 49)
                    cx, cy = side_x[d], row_y[d]
                    if d in (0, 4):
                        left = -(w // 2)
                    elif d < 4:
                        left = cx
                    else:
                        left = cx - w + 1
                    r = QtCore.QRect(left, cy - 9, w, 19)
                else:
                    if sep and rects:
                        list_y += 5
                    r = QtCore.QRect(list_x, list_y, list_w, 19)
                    list_y += 20
                rects.append(r)
            bound = QtCore.QRect(-6, -6, 12, 12)
            for r in rects:
                bound = bound.united(r)
            bound = bound.adjusted(-4, -4, 4, 4)
            return bound.size(), rects

        def set_menu_mode(key, mods=QtCore.Qt.NoModifier):
            close_marking_menus()
            canvas.setFocus()
            QTest.keyClick(canvas, key, mods)
            QTest.qWait(120)

        # Shift+right marking menu: Rotate Shell > Rotate Counterclockwise turns about the edited pivot.
        cmds.polyCube(name="shellRot"); cmds.select("shellRot.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=piv25); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        set_menu_mode(QtCore.Qt.Key_F12, QtCore.Qt.AltModifier)
        before = uvs("shellRot")
        click_pos = QtCore.QPoint(w // 2, 60)
        QTest.mousePress(canvas, QtCore.Qt.RightButton, QtCore.Qt.ShiftModifier, pos=click_pos); QTest.qWait(150)
        menus = [m for m in visible_marking_menus() if shiboken6.isValid(m)]
        check("Shift+right opens the shell marking menu", len(menus) >= 1, [m.metaObject().className() for m in menus])
        if menus:
            m1 = menus[0]
            c1 = menu_center(m1, click_pos)
            p_rot = c1 + QtCore.QPoint(0, 55)
            open_global = m1.mapToGlobal(p_rot)
            ev1 = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p_rot), QtCore.QPointF(open_global),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
            QtWidgets.QApplication.sendEvent(m1, ev1); QTest.qWait(500)
            all_menus = visible_marking_menus()
            menus2 = [m for m in all_menus if shiboken6.isValid(m)]
            check("Rotate Shell submenu opens", len(menus2) >= 1,
                  ([(m.size().width(), m.size().height()) for m in all_menus], c1, p_rot))
            if menus2:
                m2 = menus2[-1]
                c2 = open_global - m2.mapToGlobal(QtCore.QPoint(0, 0))
                p2 = c2 + QtCore.QPoint(0, 43)
                ev2 = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p2), QtCore.QPointF(m2.mapToGlobal(p2)),
                                        QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
                QtWidgets.QApplication.sendEvent(m2, ev2); QTest.qWait(120)
                evr = QtGui.QMouseEvent(QtCore.QEvent.Type.MouseButtonRelease, QtCore.QPointF(p2), QtCore.QPointF(m2.mapToGlobal(p2)),
                                        QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
                QtWidgets.QApplication.sendEvent(m2, evr); QTest.qWait(250)
        after = uvs("shellRot")
        exp = expected_rotation(before, pu, pv)
        check("Shift+right Rotate Shell uses the edited pivot", all_near(after, exp), (before, after, exp))

        # Per-mode Shift+right marking menu layouts: labels/order give the reference geometry, tooltips identify
        # each entry, option boxes show Not implemented yet, and every submenu opens with entries.
        # spec rows: (label, direction or -1 list, option box, submenu, separator, exact radial width, item tooltip)
        edge_spec = [
            ("Move and Sew Edges", 0, True, False, False, 162, "Merge and move UV shells together"),
            ("Straighten Shell", 1, False, False, False, 128, "Straighten a UV shell"),
            ("Optimize", 2, True, False, False, 98, "Automatically move UVs for better texture space distribution"),
            ("Sew", 3, False, False, False, 72, "Sew UVs along the selected edges"),
            ("Stitch Together", 4, True, False, False, 128, "Stitch neighboring UV shells together"),
            ("Cut", 5, False, False, False, 68, "Cut UVs along the selected edges"),
            ("Unfold", 6, False, True, False, 82, ""),
            ("Orient Shell to Edges", 7, False, False, False, 154, "Orient the selected UV shells using the selected edges"),
            ("Tools", -1, False, True, False, 0, ""),
            ("Pinning", -1, False, True, True, 0, "")]
        uv_spec = [
            ("Snap", 0, False, True, False, 76, ""),
            ("Straighten", 1, False, True, False, 100, ""),
            ("Optimize", 2, True, False, False, 98, "Automatically move UVs for better texture space distribution"),
            ("Align UVs", 3, False, True, False, 98, ""),
            ("Rotate UVs", 4, False, True, False, 106, ""),
            ("Layout", 5, False, True, False, 84, ""),
            ("Unfold", 6, False, True, False, 82, ""),
            ("Normalize", 7, True, False, False, 104, "Scale selected components to fit within 0-1 texture space"),
            ("Distribute", -1, True, False, False, 0, "Distribute the selected UVs evenly along U"),
            ("Flip", -1, True, False, False, 0, "Flip the selected UVs"),
            ("Map Border", -1, True, False, False, 0, "Map the selected border to the 0 to 1 UV space"),
            ("Symmetrize", -1, True, False, False, 0, "Mirror the selected UVs across an axis"),
            ("Unitize", -1, True, False, False, 0, "Place the UVs of the selected faces on the boundary of the 0 to 1 texture space"),
            ("Auto Seams", -1, True, False, True, 0, "Automatically select and cut seams for the selected objects or shells"),
            ("Create UV Shell", -1, False, False, True, 0, "Create a UV shell along the selected border"),
            ("Cut UVs", -1, False, False, True, 0, "Cut UVs along the selected edges"),
            ("Delete UVs", -1, False, False, False, 0, "Delete the selected UVs"),
            ("Merge UVs", -1, True, False, False, 0, "Merge UVs within a distance"),
            ("Sew UVs", -1, False, False, False, 0, "Sew UVs along the selected edges"),
            ("Measure Pixel Distance", -1, False, False, True, 0, "Measure the pixel distance between two selected UVs"),
            ("Tools", -1, False, True, True, 0, ""),
            ("Pinning", -1, False, True, True, 0, "")]
        face_spec = [
            ("Mapping", 0, False, True, False, 94, ""),
            ("Straighten UVs", 1, True, False, False, 128, "Straighten UV edge loops along U and/or V"),
            ("Optimize", 2, True, False, False, 98, "Automatically move UVs for better texture space distribution"),
            ("Create UV Shell", 3, False, False, False, 128, "Create a UV shell along the selected border"),
            ("Rotate Faces", 4, False, True, False, 116, ""),
            ("Layout", 5, False, True, False, 84, ""),
            ("Unfold", 6, False, True, False, 82, ""),
            ("Normalize", 7, True, False, False, 104, "Scale selected components to fit within 0-1 texture space"),
            ("Cycle", -1, False, False, False, 0, "Rotate the U and V values of the selected faces"),
            ("Flip", -1, True, False, False, 0, "Flip the selected UVs"),
            ("Match Grid", -1, True, False, False, 0, "Move selected components to the nearest grid intersection in texture space"),
            ("Match UVs", -1, True, False, False, 0, "Move selected UVs to their nearest neighbors"),
            ("Symmetrize", -1, True, False, False, 0, "Mirror the selected UVs across an axis"),
            ("Tools", -1, False, True, True, 0, ""),
            ("Pinning", -1, False, True, True, 0, "")]
        vertex_spec = [
            ("Optimize", 1, True, False, False, 98, "Automatically move UVs for better texture space distribution"),
            ("Create UV Shell", 2, False, False, False, 128, "Create a UV shell along the selected border"),
            ("Layout", 5, False, True, False, 84, ""),
            ("Unfold", 6, False, True, False, 82, ""),
            ("Normalize", 7, True, False, False, 104, "Scale selected components to fit within 0-1 texture space"),
            ("Tools", -1, False, True, False, 0, ""),
            ("Pinning", -1, False, True, True, 0, "")]
        shell_spec = [
            ("Mapping", 0, False, True, False, 94, ""),
            ("Flip Along V", 1, False, False, False, 112, "Flip the position of the selected components horizontally or vertically"),
            ("Optimize", 2, True, False, False, 98, "Automatically move UVs for better texture space distribution"),
            ("Align Shells", 3, False, True, False, 108, ""),
            ("Rotate Shell", 4, False, True, False, 110, ""),
            ("Layout", 5, False, True, False, 84, ""),
            ("Unfold", 6, False, True, False, 82, ""),
            ("Flip Along U", 7, False, False, False, 110, "Flip the position of the selected components horizontally or vertically"),
            ("Auto Seams", -1, True, False, False, 0, "Automatically select and cut seams for the selected objects or shells"),
            ("Match Grid", -1, True, False, True, 0, "Move selected components to the nearest grid intersection in texture space"),
            ("Match UVs", -1, True, False, False, 0, "Move selected UVs to their nearest neighbors"),
            ("Normalize", -1, True, False, False, 0, "Scale selected components to fit within 0-1 texture space"),
            ("Straighten Border", -1, True, False, False, 0, "Untangle the border of a UV texture shell, such as an edge that loops around itself; select two consecutive UVs and a third one to define the border to be straightened"),
            ("Straighten UVs", -1, True, False, False, 0, "Straighten UV edge loops along U and/or V"),
            ("Unitize", -1, True, False, False, 0, "Place the UVs of the selected faces on the boundary of the 0 to 1 texture space"),
            ("Distribute Shells", -1, False, True, True, 0, "Distribute the selected UV shells evenly"),
            ("Gather Shells", -1, False, False, False, 0, "Return all selected UV shells outside the default UV range (0-1) back to the default range"),
            ("Orient Shells", -1, False, False, False, 0, "Orient selected UV shells to run parallel with the most adjacent U or V axis"),
            ("Randomize Shells", -1, True, False, False, 0, "Randomize translation, rotation and/or scaling of UV shells"),
            ("Snap and Stack Shells", -1, False, False, False, 0, "Snap and stack multiple shells using selected components on each shell"),
            ("Stack Shells", -1, False, False, False, 0, "Stack selected UV shells on top of each other"),
            ("Stack and Orient Shells", -1, False, False, False, 0, "Stack and orient selected UV shells on top of each other"),
            ("Stack Similar Shells", -1, True, False, False, 0, "Stack only selected UV shells that are identical in topology and shape on top of each other (Shift + LMB: Options)"),
            ("Unstack Shells", -1, True, False, False, 0, "Unstack selected UV shells and pack them together"),
            ("Tools", -1, False, True, True, 0, ""),
            ("Pinning", -1, False, True, True, 0, "")]
        menu_modes = [
            ("Edge", QtCore.Qt.Key_F10, QtCore.Qt.NoModifier, edge_spec),
            ("UV", QtCore.Qt.Key_F12, QtCore.Qt.NoModifier, uv_spec),
            ("Face", QtCore.Qt.Key_F11, QtCore.Qt.NoModifier, face_spec),
            ("Vertex", QtCore.Qt.Key_F9, QtCore.Qt.NoModifier, vertex_spec),
            ("Shell", QtCore.Qt.Key_F12, QtCore.Qt.AltModifier, shell_spec)]
        specs_by_mode = {name: spec for name, key, mods, spec in menu_modes}
        menu_click = QtCore.QPoint(w // 2, 80)
        for mode_name, mode_key, mode_mods, spec in menu_modes:
            set_menu_mode(mode_key, mode_mods)
            m = open_shift_menu(menu_click)
            check(mode_name + " Shift+right opens its marking menu", m is not None)
            if m is None:
                continue
            exp_size, rects = expected_menu_geometry(m, spec)
            size = (m.width(), m.height())
            check(mode_name + " Shift+right menu geometry matches the reference layout",
                  size == (exp_size.width(), exp_size.height()), (size, (exp_size.width(), exp_size.height())))
            c = menu_center(m, menu_click)
            entries_ok = True
            detail = []
            for item, r in zip(spec, rects):
                label, d, opt, sub, sep, w0, tip = item
                send_menu_move(m, c + r.center()); QTest.qWait(4)
                if m.toolTip() != tip:
                    entries_ok = False; detail.append((label, "tip", m.toolTip(), tip))
                if opt:
                    send_menu_move(m, c + QtCore.QPoint(r.right() - 10, r.top() + 9)); QTest.qWait(4)
                    expected_tip = tip if label == "Auto Seams" else "Not implemented yet"
                    if m.toolTip() != expected_tip:
                        entries_ok = False; detail.append((label, "option", m.toolTip(), expected_tip))
                send_menu_move(m, c); QTest.qWait(2)
            check(mode_name + " Shift+right entries, option boxes and order", entries_ok, detail[:6])
            sub_ok = True
            sub_detail = []
            for item, r in zip(spec, rects):
                label, d, opt, sub, sep, w0, tip = item
                if not sub:
                    continue
                m = open_shift_menu(menu_click)
                if m is None:
                    sub_ok = False; sub_detail.append((label, "no menu")); continue
                c = menu_center(m, menu_click)
                pick_menu_point(m, c + r.center())
                QTest.qWait(80)
                kids = [w for w in visible_marking_menus() if shiboken6.isValid(w) and w.isVisible()]
                if not kids or kids[-1].height() < 40:
                    sub_ok = False; sub_detail.append((label, [k.size().height() for k in kids]))
                close_marking_menus()
            check(mode_name + " Shift+right submenus open non-empty", sub_ok, sub_detail)

        # Representative actions: Edge > Cut, UV > Rotate UVs > Rotate Counterclockwise, Face > Cycle,
        # and the disabled option box on UV > Normalize.
        find("uvTkResetPivot").click(); QTest.qWait(80)
        action_click = QtCore.QPoint(w // 2, 80)
        def click_spec_item(mode_name, label):
            m = open_shift_menu(action_click)
            if m is None:
                return None
            c = menu_center(m, action_click)
            _, rects = expected_menu_geometry(m, specs_by_mode[mode_name])
            spec = specs_by_mode[mode_name]
            idx = next(i for i, it in enumerate(spec) if it[0] == label)
            item_global = m.mapToGlobal(c + rects[idx].center())
            pick_menu_point(m, c + rects[idx].center())
            QTest.qWait(100)
            return item_global

        cmds.polyCube(name="mmEdge"); cmds.select("mmEdge.e[0]", replace=True); QTest.qWait(250)
        set_menu_mode(QtCore.Qt.Key_F10)
        cuts_before = len(cmds.ls(type="polyMapCut") or [])
        click_spec_item("Edge", "Cut"); QTest.qWait(250)
        cuts_after = len(cmds.ls(type="polyMapCut") or [])
        check("Edge marking menu Cut cuts UVs", cuts_after > cuts_before, (cuts_before, cuts_after))

        cmds.polyCube(name="mmUv"); cmds.select("mmUv.map[0:3]", replace=True); QTest.qWait(250)
        set_menu_mode(QtCore.Qt.Key_F12)
        before = uvs("mmUv")
        item_global = click_spec_item("UV", "Rotate UVs")
        menu_open = item_global is not None
        sub_ok = False
        if menu_open:
            QTest.qWait(80)
            kids = [w for w in visible_marking_menus() if shiboken6.isValid(w) and w.isVisible()]
            if kids:
                sub = kids[-1]
                c2 = item_global - sub.mapToGlobal(QtCore.QPoint(0, 0))
                p2 = c2 + QtCore.QPoint(0, 43)
                g2 = sub.mapToGlobal(p2)
                evm = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p2), QtCore.QPointF(g2),
                                        QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
                QtWidgets.QApplication.sendEvent(sub, evm); QTest.qWait(60)
                evr = QtGui.QMouseEvent(QtCore.QEvent.Type.MouseButtonRelease, QtCore.QPointF(p2), QtCore.QPointF(g2),
                                        QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
                QtWidgets.QApplication.sendEvent(sub, evr); QTest.qWait(250)
                sub_ok = True
        after = uvs("mmUv")
        mu = (min(p[0] for p in before) + max(p[0] for p in before)) / 2
        mv = (min(p[1] for p in before) + max(p[1] for p in before)) / 2
        exp = expected_rotation(before, mu, mv)
        check("UV Rotate UVs submenu rotates UVs about the selection center",
              sub_ok and all_near(after, exp), (item_global, before, after, exp))

        cmds.polyCube(name="mmFace"); cmds.select("mmFace.f[0]", replace=True); QTest.qWait(250)
        set_menu_mode(QtCore.Qt.Key_F11)
        before = uvs("mmFace")
        click_spec_item("Face", "Cycle"); QTest.qWait(250)
        after = uvs("mmFace")
        check("Face marking menu Cycle rotates the selected face's UVs",
              not all_near(after, before, 1e-6), (before, after))

        cmds.polyCube(name="mmOpt"); cmds.select("mmOpt.map[0:3]", replace=True); QTest.qWait(250)
        set_menu_mode(QtCore.Qt.Key_F12)
        before = uvs("mmOpt")
        m = open_shift_menu(action_click)
        opt_tip = False
        if m is not None:
            c = menu_center(m, action_click)
            _, rects = expected_menu_geometry(m, specs_by_mode["UV"])
            idx = next(i for i, it in enumerate(specs_by_mode["UV"]) if it[0] == "Normalize")
            r = rects[idx]
            ob = c + QtCore.QPoint(r.right() - 10, r.top() + 9)
            send_menu_move(m, ob); QTest.qWait(20)
            opt_tip = m.toolTip() == "Not implemented yet"
            pick_menu_point(m, ob); QTest.qWait(200)
        after = uvs("mmOpt")
        check("disabled option box shows Not implemented yet and leaves the UVs unchanged",
              opt_tip and all_near(after, before, 1e-6), (opt_tip, before, after))
        close_marking_menus()
        set_menu_mode(QtCore.Qt.Key_F12)

        find("uvTkResetPivot").click(); QTest.qWait(80)
        check("Reset pivot returns to center", find("uvTkPivot4").isChecked())

        # Clear Selection clears scene selection in component and object modes; selection counter follows.
        cmds.select("rotProbe.map[0:1]", replace=True); QTest.qWait(250)
        clear_btn = find("uvTkClearSelection")
        clear_btn.click(); QTest.qWait(250)
        check("Clear Selection clears scene selection in component mode", cmds.ls(sl=True, flatten=True) == [], cmds.ls(sl=True, flatten=True))
        cmds.selectMode(object=True); cmds.select("rotProbe", replace=True); QTest.qWait(250)
        clear_btn.click(); QTest.qWait(250)
        check("Clear Selection clears scene selection in object mode", cmds.ls(sl=True, flatten=True) == [], cmds.ls(sl=True, flatten=True))

        # Object Mode hides/deactivates only the on-canvas manipulator; toolkit and menu transforms still act on the
        # whole UV set, and returning to a UV/component mode brings the manipulator back.
        def yellow_manip_pixels():
            im = canvas.grab().toImage(); n = 0
            for y in range(0, im.height(), 2):
                for x in range(0, im.width(), 2):
                    c = im.pixelColor(x, y)
                    if c.red() > 185 and c.green() > 165 and c.blue() < 130 and abs(c.red() - c.green()) < 80:
                        n += 1
            return n
        def uv_of(mesh, map_id):
            return tuple(cmds.polyEditUV("%s.map[%d]" % (mesh, map_id), query=True))
        cmds.polyCube(name="objManip")
        cmds.select("objManip.map[0]", replace=True); QTest.qWait(250)
        single_manip = manip_diff_pixels()
        check("UV mode draws the canvas manipulator for a single selected UV", single_manip > 0, single_manip)
        cmds.select("objManip.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus()
        check("UV mode draws the canvas manipulator", yellow_manip_pixels() > 0, yellow_manip_pixels())
        cmds.selectMode(object=True); cmds.select("objManip", replace=True); QTest.qWait(250)
        check("Object Mode hides the on-canvas manipulator", yellow_manip_pixels() == 0, yellow_manip_pixels())
        old0 = uv_of("objManip", 0); old10 = uv_of("objManip", 10)
        old_pt = uv_screen(0.5, 0.125)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=old_pt); QTest.qWait(40)
        drag_old = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(old_pt + QtCore.QPoint(60, 0)),
                                     QtCore.QPointF(canvas.mapToGlobal(old_pt + QtCore.QPoint(60, 0))),
                                     QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_old); QTest.qWait(40)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=old_pt + QtCore.QPoint(60, 0)); QTest.qWait(150)
        check("Object Mode blocks dragging through the hidden manipulator",
              uv_of("objManip", 0) == old0 and uv_of("objManip", 10) == old10,
              (old0, uv_of("objManip", 0), old10, uv_of("objManip", 10)))
        check("Object Mode leaves object selection intact", "objManip" in (cmds.ls(sl=True) or []), cmds.ls(sl=True))
        cmds.select("objManip.map[0:3]", replace=True); QTest.qWait(250)
        check("UV/component mode re-enables the canvas manipulator", yellow_manip_pixels() > 0, yellow_manip_pixels())
        split = canvas.parentWidget()
        handles = [h for h in split.findChildren(QtWidgets.QSplitterHandle)
                   if h.isVisible() and h.parentWidget() == split]
        check("canvas/toolkit divider shows the resize pointer",
              len(handles) == 1 and handles[0].cursor().shape() == QtCore.Qt.CursorShape.SplitHCursor,
              [h.cursor().shape() for h in handles])
        check("returning to edit-mode selection keeps the regular arrow pointer",
              canvas.cursor().shape() == QtCore.Qt.CursorShape.ArrowCursor and
              QtWidgets.QApplication.overrideCursor() is None,
              (canvas.cursor().shape(), QtWidgets.QApplication.overrideCursor()))
        cmds.selectMode(object=True); cmds.select("objManip", replace=True); QTest.qWait(250)
        check("Object Mode hides the manipulator again for toolkit transforms", yellow_manip_pixels() == 0, yellow_manip_pixels())

        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        cur_u = find("uvTkMoveU").value()
        find("uvTkMoveU").setValue(cur_u + 0.25); find("uvTkMoveU").editingFinished.emit(); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode Move field moves the whole UV set",
              abs((a0[0] - b0[0]) - 0.25) < 1e-4 and abs(a0[1] - b0[1]) < 1e-4 and
              abs((a10[0] - b10[0]) - 0.25) < 1e-4 and abs(a10[1] - b10[1]) < 1e-4,
              (b0, a0, b10, a10))
        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_Right); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode arrow keys nudge the whole UV set",
              abs((a0[0] - b0[0]) - 0.1) < 1e-4 and abs(a0[1] - b0[1]) < 1e-4 and
              abs((a10[0] - b10[0]) - 0.1) < 1e-4 and abs(a10[1] - b10[1]) < 1e-4,
              (b0, a0, b10, a10))
        move_body = find("uvTkMoveBody")
        pad_right = next(b for b in move_body.findChildren(QtWidgets.QToolButton)
                         if b.toolTip().startswith("Move right along U"))
        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        pad_right.click(); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode nudge pad moves the whole UV set",
              abs((a0[0] - b0[0]) - 0.1) < 1e-4 and abs(a0[1] - b0[1]) < 1e-4 and
              abs((a10[0] - b10[0]) - 0.1) < 1e-4 and abs(a10[1] - b10[1]) < 1e-4,
              (b0, a0, b10, a10))
        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        find("uvTkRotateCcw").click(); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode Rotate button turns the whole UV set",
              any(abs(a0[k] - b0[k]) > 1e-4 for k in range(2)) and any(abs(a10[k] - b10[k]) > 1e-4 for k in range(2)),
              (b0, a0, b10, a10))
        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        find("uvTkScaleBtn").click(); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode Scale button scales the whole UV set",
              any(abs(a0[k] - b0[k]) > 1e-4 for k in range(2)) and any(abs(a10[k] - b10[k]) > 1e-4 for k in range(2)),
              (b0, a0, b10, a10))
        b0 = uv_of("objManip", 0); b10 = uv_of("objManip", 10)
        find_action("Modify", "Flip").trigger(); QTest.qWait(250)
        a0 = uv_of("objManip", 0); a10 = uv_of("objManip", 10)
        check("Object Mode menu Flip mirrors the whole UV set",
              any(abs(a0[k] - b0[k]) > 1e-4 for k in range(2)) and any(abs(a10[k] - b10[k]) > 1e-4 for k in range(2)),
              (b0, a0, b10, a10))
        check("Object Mode transforms leave the object selection intact",
              cmds.ls(sl=True, flatten=True) == ["objManip"], cmds.ls(sl=True, flatten=True))

        # UV Pinning: toolkit fold, Edit/Tools menus, canvas gradient, undo/redo and options.
        heads["Pinning"].setChecked(True); QTest.qWait(120)
        pin_btn = find("uvTkPin"); pin_tool = find("uvTkPinTool")
        invert_btn = find("uvTkInvertPin"); unpin_btn = find("uvTkUnpin"); unpin_all_btn = find("uvTkUnpinAll")
        check("Pinning fold has Pin, Pin Tool, Invert, Unpin and Unpin All",
              all(b is not None for b in (pin_btn, pin_tool, invert_btn, unpin_btn, unpin_all_btn)))
        check("Pin Tool hints Shift+LMB Tool Settings",
              pin_tool and "Shift + LMB" in pin_tool.toolTip() and "Tool Settings" in pin_tool.toolTip(),
              pin_tool.toolTip() if pin_tool else None)
        check("Pin hints Shift+LMB Options",
              pin_btn and "Shift + LMB" in pin_btn.toolTip() and "Options" in pin_btn.toolTip(),
              pin_btn.toolTip() if pin_btn else None)
        edit_pin_action = find_action("Edit", "Pin Selection")
        edit_invert_action = find_action("Edit", "Invert Pinning")
        edit_unpin_action = find_action("Edit", "Unpin Selection")
        edit_unpin_all_action = find_action("Edit", "Unpin All")
        tools_pin = find_action("Tools", "Pin"); tools_pin_tool = find_action("Tools", "Pin Tool")
        check("Edit > Pinning has all four actions",
              all(a is not None for a in (edit_pin_action, edit_invert_action, edit_unpin_action, edit_unpin_all_action)))
        check("Tools menu has Pin and Pin Tool", tools_pin is not None and tools_pin_tool is not None)

        cmds.polyPlane(name="pinProbe", subdivisionsX=4, subdivisionsY=4)
        patch = [6, 7, 8, 11, 12, 13, 16, 17, 18]
        cmds.select(*["pinProbe.map[%d]" % i for i in patch], replace=True)
        QTest.qWait(300)
        check("Pin enabled for an unpinned UV selection and Unpin/Unpin All disabled",
              pin_btn.isEnabled() and not unpin_btn.isEnabled() and invert_btn.isEnabled() and not unpin_all_btn.isEnabled(),
              (pin_btn.isEnabled(), unpin_btn.isEnabled(), invert_btn.isEnabled(), unpin_all_btn.isEnabled()))
        check("Edit Pinning actions track selection state",
              edit_pin_action.isEnabled() and not edit_unpin_action.isEnabled() and edit_invert_action.isEnabled(),
              (edit_pin_action.isEnabled(), edit_unpin_action.isEnabled(), edit_invert_action.isEnabled()))
        # Shift+LMB on Pin opens the Pin UVs options dialog and syncs its optionVar.
        pin_dialog_state = {}
        def close_pin_dialog():
            dlg = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Pin UVs Options"), None)
            pin_dialog_state["seen"] = dlg is not None
            if dlg:
                cb = dlg.findChild(QtWidgets.QCheckBox, "uvPinAllSelected")
                pin_dialog_state["checkbox"] = cb is not None and cb.isChecked()
                if cb: cb.setChecked(False)
                dlg.reject()
        QtCore.QTimer.singleShot(150, close_pin_dialog)
        QTest.mouseClick(pin_btn, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, pin_btn.rect().center())
        QTest.qWait(350)
        check("Pin options dialog opens from Shift+LMB and edits the optionVar",
              pin_dialog_state.get("seen") and pin_dialog_state.get("checkbox") and cmds.optionVar(query="polyPinUVAllSelected") == 0,
              pin_dialog_state)
        cmds.optionVar(intValue=("polyPinUVAllSelected", 1))

        pin_btn.click(); QTest.qWait(350)
        all_pins = []
        for i in range(25):
            v = cmds.polyPinUV("pinProbe.map[%d]" % i, query=True, value=True)
            if isinstance(v, (list, tuple)): v = v[0]
            all_pins.append(float(v))
        check("Pin pins the selected UVs",
              all(abs(all_pins[i] - 1.0) < 1e-4 for i in patch) and all(all_pins[i] == 0.0 for i in range(25) if i not in patch),
              all_pins)
        check("Pinning controls update after Pin",
              (not pin_btn.isEnabled()) and unpin_btn.isEnabled() and unpin_all_btn.isEnabled() and
              edit_unpin_action.isEnabled() and not edit_pin_action.isEnabled(),
              (pin_btn.isEnabled(), unpin_btn.isEnabled(), unpin_all_btn.isEnabled(), edit_unpin_action.isEnabled(), edit_pin_action.isEnabled()))

        def cyan_counts():
            im = canvas.grab().toImage()
            solid = grad = green = 0
            for y in range(0, im.height(), 2):
                for x in range(0, im.width(), 2):
                    c = im.pixelColor(x, y)
                    r, g, b = c.red(), c.green(), c.blue()
                    if r < 20 and g > 215 and b > 225:
                        solid += 1
                    elif r < 145 and g > 170 and b > 185 and b > r + 30:
                        grad += 1
                    if g > 200 and r < 130 and b < 130 and g > b + 60:
                        green += 1
            return solid, grad, green
        solid, grad, green = cyan_counts()
        check("Canvas shows solid and graded cyan pin overlay with selected markers",
              solid > 20 and grad > 20 and green > 10, (solid, grad, green))

        cmds.undo(); QTest.qWait(300)
        all_pins = []
        for i in range(25):
            v = cmds.polyPinUV("pinProbe.map[%d]" % i, query=True, value=True)
            if isinstance(v, (list, tuple)): v = v[0]
            all_pins.append(float(v))
        solid_u, grad_u, _ = cyan_counts()
        check("Undo clears pinning and the canvas overlay",
              all(v == 0.0 for v in all_pins) and solid_u < 5 and grad_u < 5 and pin_btn.isEnabled(),
              (all_pins, solid_u, grad_u, pin_btn.isEnabled()))
        cmds.redo(); QTest.qWait(300)
        solid_r, grad_r, _ = cyan_counts()
        check("Redo restores pinning and the canvas gradient", solid_r > 20 and grad_r > 20 and not pin_btn.isEnabled(), (solid_r, grad_r))

        # Pin Tool: tool action, weighted stroke, and one undo for the stroke.
        cmds.polyPlane(name="pinBrush", subdivisionsX=4, subdivisionsY=4)
        cmds.select("pinBrush.map[0:24]", replace=True); QTest.qWait(300)
        find_action("Tools", "Pin Tool").trigger(); QTest.qWait(120)
        check("Tools > Pin Tool activates Pin Tool and its checked state",
              tools_pin_tool.isChecked() and pin_tool.isChecked(), (tools_pin_tool.isChecked(), pin_tool.isChecked()))
        tool_dialog_state = {}
        def close_tool_dialog():
            dlg = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Pin Tool Settings"), None)
            tool_dialog_state["seen"] = dlg is not None
            if dlg:
                r = dlg.findChild(QtWidgets.QDoubleSpinBox, "uvPinToolRadius")
                s = dlg.findChild(QtWidgets.QDoubleSpinBox, "uvPinToolStrength")
                tool_dialog_state["fields"] = r is not None and s is not None
                if r: r.setValue(240.0)
                if s: s.setValue(0.5)
                dlg.reject()
        QtCore.QTimer.singleShot(150, close_tool_dialog)
        QTest.mouseClick(pin_tool, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, pin_tool.rect().center())
        QTest.qWait(350)
        check("Pin Tool settings dialog opens from Shift+LMB",
              tool_dialog_state.get("seen") and tool_dialog_state.get("fields") and
              abs(cmds.optionVar(query="uvTkPinToolRadius") - 240.0) < 1e-6 and
              abs(cmds.optionVar(query="uvTkPinToolStrength") - 0.5) < 1e-6, tool_dialog_state)
        w, h = canvas.width(), canvas.height(); sc = min(w, h) * 0.85
        def uv_screen2(u, v):
            return QtCore.QPoint(int(round(w / 2 + (u - 0.5) * sc)), int(round(h / 2 - (v - 0.5) * sc)))
        p0 = uv_screen2(0.5, 0.5); p1 = p0 + QtCore.QPoint(28, -18)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(50)
        ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                               QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, ev); QTest.qWait(60)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.qWait(300)
        brush_pins = []
        for i in range(25):
            v = cmds.polyPinUV("pinBrush.map[%d]" % i, query=True, value=True)
            if isinstance(v, (list, tuple)): v = v[0]
            brush_pins.append(float(v))
        check("Pin Tool paints pin weights with a gradient",
              any(v > 0.0 for v in brush_pins) and any(0.0 < v < 0.999 for v in brush_pins), brush_pins)
        cmds.undo(); QTest.qWait(300)
        brush_after = []
        for i in range(25):
            v = cmds.polyPinUV("pinBrush.map[%d]" % i, query=True, value=True)
            if isinstance(v, (list, tuple)): v = v[0]
            brush_after.append(float(v))
        check("One undo removes the Pin Tool stroke", all(v == 0.0 for v in brush_after), brush_after)
        # Right-click marking menu has a Pinning submenu.
        canvas.clearFocus(); canvas.setFocus()
        QTest.mousePress(canvas, QtCore.Qt.RightButton, QtCore.Qt.NoModifier, pos=QtCore.QPoint(w // 2, 60)); QTest.qWait(180)
        rmenus = visible_marking_menus()
        check("Right-click marking menu opens", len(rmenus) >= 1)
        for m in rmenus:
            m.close()
        QTest.qWait(80)
        cmds.selectMode(object=True); cmds.select("pinProbe", replace=True); QTest.qWait(200)

        # Object Mode draws the UVs of the selected objects only: clearing the object selection empties the canvas
        # even though the previous UV component selection is still remembered, and a newly created object replaces the
        # old UVs instead of overlapping them.
        def white_uv_pixels():
            im = canvas.grab().toImage(); n = 0
            for y in range(20, max(21, im.height() - 36), 2):
                for x in range(0, im.width(), 2):
                    c = im.pixelColor(x, y)
                    if c.red() > 225 and c.green() > 225 and c.blue() > 225: n += 1
            return n
        cmds.polyCube(name="objVisA")
        cmds.select("objVisA.map[0:3]", replace=True); QTest.qWait(250)
        check("edit mode shows the selected object's UV borders", white_uv_pixels() > 0, white_uv_pixels())
        cmds.selectMode(object=True); cmds.select("objVisA", replace=True); QTest.qWait(250)
        check("Object Mode shows the selected object's UV borders", white_uv_pixels() > 0, white_uv_pixels())
        objList = find("uvTkObjectList")
        cmds.select(clear=True); QTest.qWait(250)
        check("Object Mode with no selection empties the UV canvas",
              white_uv_pixels() == 0 and objList.count() == 0,
              (white_uv_pixels(), [objList.item(i).text() for i in range(objList.count())]))
        cmds.polyCube(name="objVisB"); QTest.qWait(300)
        obj_names = [objList.item(i).text() for i in range(objList.count())]
        check("creating an object shows only the new object's UVs",
              cmds.ls(sl=True, flatten=True) == ["objVisB"] and obj_names == ["objVisBShape"] and white_uv_pixels() > 0,
              (cmds.ls(sl=True, flatten=True), obj_names, white_uv_pixels()))

        # Measure: U/V distance from selection bbox, angle from exactly two UVs.
        cmds.polyCube(name="measProbe")
        cmds.polyEditUV("measProbe.map[0]", relative=False, u=0.2, v=0.3)
        cmds.polyEditUV("measProbe.map[1]", relative=False, u=0.7, v=0.9)
        cmds.select("measProbe.map[0]", "measProbe.map[1]", replace=True); QTest.qWait(250)
        mt = find("uvTkMeasureType"); mout = find("uvTkMeasureResult"); mbtn = find("uvTkMeasureBtn")
        mt.setCurrentIndex(0); mbtn.click(); QTest.qWait(60); ures = mout.text()
        mt.setCurrentIndex(1); mbtn.click(); QTest.qWait(60); vres = mout.text()
        mt.setCurrentIndex(3); mbtn.click(); QTest.qWait(60); ares = mout.text()
        check("Measure U/V bounding-box distances", ures == "0.5000" and vres == "0.6000", (ures, vres))
        check("Measure angle from two UVs", ares.startswith("50.1944"), ares)

        # UV Sets multi-mesh pane switch/rename and Propagate actual UV contents while preserving history.
        cmds.polyCube(name="uvA"); cmds.polyCube(name="uvB")
        cmds.polyUVSet("uvA", create=True, uvSet="lightmap")
        cmds.polyUVSet("uvA", currentUVSet=True, uvSet="lightmap")
        cmds.polyEditUV("uvA.map[0]", relative=False, u=0.25, v=0.75)
        cmds.polyEditUV("uvB.map[0]", relative=False, u=0.11, v=0.22)
        cmds.polyUVSet("uvB", create=True, uvSet="second")
        cmds.polyUVSet("uvB", currentUVSet=True, uvSet="second")
        cmds.polyUVSet("uvB", currentUVSet=True, uvSet="map1")
        uvB_hist = cmds.listHistory("uvB")
        cmds.selectMode(object=True); cmds.select("uvA", "uvB", replace=True); QTest.qWait(250)
        objList = find("uvTkObjectList"); setList = find("uvTkUVSetList")
        objList.clearSelection()
        for i in range(objList.count()):
            if objList.item(i).text() == "uvAShape": objList.item(i).setSelected(True)
        QTest.qWait(150)
        setList.clearSelection()
        for i in range(setList.count()):
            if setList.item(i).text() == "lightmap": setList.item(i).setSelected(True)
        QTest.qWait(80)
        prop = find("uvTkUVSetPropagateBtn")
        check("Propagate enabled for one source object", prop.isEnabled())
        prop.click(); QTest.qWait(300)
        check("Propagate copies actual UV values and current set",
              cmds.polyUVSet("uvB", query=True, currentUVSet=True) == ["lightmap"],
              cmds.polyUVSet("uvB", query=True, currentUVSet=True))
        uv0 = cmds.polyEditUV("uvB.map[0]", query=True)
        check("Propagate target UV matches source", abs(uv0[0] - 0.25) < 1e-4 and abs(uv0[1] - 0.75) < 1e-4, uv0)
        uvB_hist_after = cmds.listHistory("uvB")
        check("Propagate preserves target history and does not bake",
              all(h in uvB_hist_after for h in uvB_hist) and not cmds.ls(type="meshSource"),
              (uvB_hist, uvB_hist_after, cmds.ls(type="meshSource")))
        cmds.polyUVSet("uvB", currentUVSet=True, uvSet="map1")
        old_uv = cmds.polyEditUV("uvB.map[0]", query=True)
        check("Propagate keeps the target's original UV edit",
              abs(old_uv[0] - 0.11) < 1e-4 and abs(old_uv[1] - 0.22) < 1e-4, old_uv)
        cmds.polyUVSet("uvB", currentUVSet=True, uvSet="lightmap"); QTest.qWait(150)

        # Direct propagation keeps history and undo restores it; differing topology is skipped safely.
        cmds.polyCube(name="uvUndo")
        cmds.selectMode(object=True); cmds.select(clear=True); QTest.qWait(100)
        undo_hist_before = cmds.listHistory("uvUndo")
        cmds.texPropagateUVSet("uvUndo", uvSet="lightmap", source="uvA")
        check("direct Propagate adds the set", cmds.polyUVSet("uvUndo", query=True, currentUVSet=True) == ["lightmap"])
        cmds.undo(); QTest.qWait(150)
        check("undo Propagate restores target history",
              "lightmap" not in (cmds.polyUVSet("uvUndo", query=True, allUVSets=True) or []) and
              cmds.listHistory("uvUndo") == undo_hist_before,
              (cmds.polyUVSet("uvUndo", query=True, allUVSets=True), cmds.listHistory("uvUndo")))
        cmds.redo(); QTest.qWait(150)
        check("redo Propagate restores the set", cmds.polyUVSet("uvUndo", query=True, currentUVSet=True) == ["lightmap"])

        cmds.polyPlane(name="uvPlane")
        cmds.selectMode(object=True); cmds.select(clear=True)
        plane_uv = cmds.polyEditUV("uvPlane.map[0]", query=True)
        changed = cmds.texPropagateUVSet("uvPlane", uvSet="lightmap", source="uvA")
        check("Propagate skips differing topology",
              not changed and "lightmap" not in (cmds.polyUVSet("uvPlane", query=True, allUVSets=True) or []) and
              cmds.polyEditUV("uvPlane.map[0]", query=True) == plane_uv,
              (changed, cmds.polyUVSet("uvPlane", query=True, allUVSets=True)))

        cmds.selectMode(object=True); cmds.select("uvA", "uvB", replace=True); QTest.qWait(250)
        objList.selectAll(); QTest.qWait(200)
        for i in range(setList.count()):
            if setList.item(i).text() == "lightmap": setList.item(i).setText("renamedLM")
        QTest.qWait(250)
        check("pane rename applies to every selected object",
              "renamedLM" in cmds.polyUVSet("uvA", query=True, allUVSets=True) and
              "renamedLM" in cmds.polyUVSet("uvB", query=True, allUVSets=True))

        # UV Sets pane collapses to a visible title when the vertical splitter is dragged closed.
        pane = find("uvTkUVSetsPane"); split = find("uvTkSplitter"); title = find("uvTkUVSetsTitle")
        if split and pane and title:
            total = split.height()
            split.setSizes([max(100, total - 30), 30]); QTest.qWait(150)
            check("UV Sets splitter collapses to a visible title", title.isVisible() and pane.height() <= 35,
                  (pane.height(), title.isVisible()))
            split.setSizes([max(100, total - 330), 330]); QTest.qWait(150)

        # UV Sets context menu delete policy: the default row is disabled alone and with another row selected.
        setList.clearSelection()
        for i in range(setList.count()):
            if setList.item(i).text() in ("map1", "second"): setList.item(i).setSelected(True)
        QTest.qWait(100)
        def uvset_delete_enabled():
            r = setList.visualItemRect(setList.item(0))
            setList.customContextMenuRequested.emit(r.center())
            QTest.qWait(120)
            menus = [w for w in app.topLevelWidgets() if isinstance(w, QtWidgets.QMenu) and w.isVisible()]
            m = menus[-1] if menus else None
            if m is None: return None, None
            act = next((a for a in m.actions() if a.text() == "Delete"), None)
            res = (act.isEnabled() if act else None, act.toolTip() if act else None)
            m.hide(); keep.append(m)
            return res
        del_single, tip_single = uvset_delete_enabled()
        check("UV Sets context Delete disables default set (single/multi)",
              del_single is False and tip_single == "The default UV set cannot be deleted", (del_single, tip_single))
        setList.clearSelection()
        for i in range(setList.count()):
            if setList.item(i).text() == "map1": setList.item(i).setSelected(True)
        QTest.qWait(100)
        del_multi, tip_multi = uvset_delete_enabled()
        check("UV Sets context Delete remains disabled when default is multiselected",
              del_multi is False and tip_multi == "The default UV set cannot be deleted", (del_multi, tip_multi))

        # Stitch Together A-to-B / B-to-A order moves the smaller / larger shell through the toolkit.
        heads["Cut and Sew"].setChecked(True); QTest.qWait(80)
        stitch_btn = next(b for b in win.findChildren(QtWidgets.QToolButton) if b.text() == "Stitch Together")
        ab_btn = next(b for b in win.findChildren(QtWidgets.QToolButton) if b.property("uvStitch") == 0)
        ba_btn = next(b for b in win.findChildren(QtWidgets.QToolButton) if b.property("uvStitch") == 1)
        def flat_nums(v):
            if isinstance(v, (list, tuple)):
                out = []
                for x in v: out += flat_nums(x)
                return out
            return [float(v)]
        def stitch_setup(name):
            cmds.polyCube(name=name)
            cmds.polyMapCut("%s.f[0]" % name)
            cmds.polyEditUV("%s.f[0]" % name, su=0.5, sv=0.5)
            e = cmds.polyListComponentConversion("%s.f[0]" % name, fromFace=True, toEdge=True)
            edge_id = first_id2(e)
            faces = cmds.polyListComponentConversion("%s.e[%s]" % (name, edge_id), fromEdge=True, toFace=True)
            ids = []
            for s in (faces if isinstance(faces, (list, tuple)) else [faces]):
                m = re.search(r"\.f\[(.*?)\]", str(s))
                if m:
                    for part in m.group(1).split(","):
                        if ":" in part:
                            a, b = part.split(":"); ids.extend(range(int(a), int(b) + 1))
                        else:
                            ids.append(int(part))
            other = next(f for f in ids if f != 0)
            return edge_id, other
        def first_id2(v):
            if isinstance(v, (list, tuple)):
                for x in v:
                    r = first_id2(x)
                    if r is not None: return r
                return None
            m = re.search(r"\[([0-9]+)", str(v))
            return int(m.group(1)) if m else None
        def face_bounds(name, fid):
            return flat_nums(cmds.polyEvaluate("%s.f[%d]" % (name, fid), boundingBoxComponent2d=True))
        def differs(a, b):
            return len(a) == len(b) and any(abs(x - y) > 1e-4 for x, y in zip(a, b))

        eid, other = stitch_setup("stitchA")
        small0 = face_bounds("stitchA", 0); large0 = face_bounds("stitchA", other)
        cmds.selectMode(object=True)
        cmds.select("stitchA.e[%d]" % eid, replace=True); QTest.qWait(250)
        ab_btn.click(); QTest.qWait(80)
        check("Stitch A to B sets the option", cmds.optionVar(query="uvTkStitchType") == 0)
        stitch_btn.click(); QTest.qWait(300)
        small1 = face_bounds("stitchA", 0); large1 = face_bounds("stitchA", other)
        check("Stitch A to B moves the smaller shell only", differs(small0, small1) and not differs(large0, large1),
              (small0, small1, large0, large1))

        eid, other = stitch_setup("stitchB")
        small0 = face_bounds("stitchB", 0); large0 = face_bounds("stitchB", other)
        cmds.selectMode(object=True)
        cmds.select("stitchB.e[%d]" % eid, replace=True); QTest.qWait(250)
        ba_btn.click(); QTest.qWait(80)
        check("Stitch B to A sets the option", cmds.optionVar(query="uvTkStitchType") == 1)
        stitch_btn.click(); QTest.qWait(300)
        small1 = face_bounds("stitchB", 0); large1 = face_bounds("stitchB", other)
        check("Stitch B to A moves the larger shell only", not differs(small0, small1) and differs(large0, large1),
              (small0, small1, large0, large1))

        # Auto-Load uses the host option and leaves Display Image alone.
        disp = find("uvTbDisplayImage")
        old = cmds.optionVar(query="textureWindowAutoLoadTextures")
        find_action("UV Sets", "Auto-Load Textures").trigger(); QTest.qWait(100)
        new = cmds.optionVar(query="textureWindowAutoLoadTextures")
        check("Auto-Load toggles host option, not image display", new != old and disp.isChecked(), (old, new, disp.isChecked()))

        # Unavailable isolate/colour-management controls are disabled with the required tooltip.
        for name in ("uvTbIsolate", "uvTbPipeline", "uvTbViewTransform"):
            w = find(name)
            check(name + " disabled with tooltip", w and not w.isEnabled() and w.toolTip() == "Not implemented yet",
                  (w.isEnabled() if w else None, w.toolTip() if w else None))
        iso = find_action("View", "View Selected")
        check("Isolate Select unavailable", iso is None or (not iso.isEnabled() and iso.toolTip() == "Not implemented yet"))

        # UvMenu Pin Selection option box is available now and opens the Pin UVs options.
        em = top_menu("Edit"); em.aboutToShow.emit()
        pin_act = next((a for a in em.actions() if a.text().replace("&", "") == "Pin Selection"), None)
        check("UvMenu Pin Selection option box is available",
              pin_act is not None and bool(pin_act.property("optionBox")) and bool(pin_act.property("optionEnabled")),
              (pin_act is not None, bool(pin_act.property("optionBox")) if pin_act else None,
               bool(pin_act.property("optionEnabled")) if pin_act else None))

        # Toolbar defaults and reset; Checker off, loaded texture kept, toolkit fields/folds reset.
        toolbar = find("uvTopToolbar")
        slider = toolbar.findChildren(QtWidgets.QSlider)[0]
        check("dim slider matches opacity default", slider.value() == 100)
        chans = [a.text() for a in items("Image") if a.isCheckable() and a.text() in ("RGB", "RGBA", "Alpha") and a.isChecked()]
        check("toolbar channel defaults to RGB", chans == ["RGB"], chans)
        expw = find("uvTbExposure"); gamw = find("uvTbGamma"); chbtn = find("uvTbChannel")
        img_path = os.path.join(os.environ.get("UV_EDITOR_WORK", ""), "tex.png")
        qim = QtGui.QImage(32, 32, QtGui.QImage.Format_RGBA8888)
        qim.fill(QtGui.QColor(220, 40, 40)); qim.save(img_path)
        cmds.polyCube(name="texMesh")
        mat = cmds.shadingNode("lambert", asShader=True, name="texMat")
        sg = cmds.sets(renderable=True, noSurfaceShader=True, empty=True, name="texMatSG")
        cmds.connectAttr(mat + ".outColor", sg + ".surfaceShader", force=True)
        ft = cmds.shadingNode("file", asTexture=True, name="texFile")
        cmds.setAttr(ft + ".fileTextureName", img_path, type="string")
        cmds.connectAttr(ft + ".outColor", mat + ".color", force=True)
        cmds.sets("texMesh", edit=True, forceElement=sg)
        cmds.selectMode(object=True); cmds.select("texMesh", replace=True); QTest.qWait(300)
        chkbtn = find("uvTbChecker"); chkbtn.click(); QTest.qWait(120)
        check("Checker Map turns on", chkbtn.isChecked())
        def red_pixels():
            im = canvas.grab().toImage(); n = 0
            for y in range(0, im.height(), 8):
                for x in range(0, im.width(), 8):
                    c = im.pixelColor(x, y)
                    if c.red() > 160 and c.green() < 100 and c.blue() < 100: n += 1
            return n
        red_before = red_pixels()
        check("loaded material texture shows before reset", red_before > 0, red_before)
        find("uvTkMoveFactor").setValue(0.25)
        find("uvTkRotateValue").setValue(30.0)
        find("uvTkScaleFactor").setValue(4.0)
        for toggle in (find("uvTkRotateSnapToggle"), find("uvTkScaleSnapToggle")):
            for a in toggle.menu().actions():
                if a.text() == "On": a.trigger()
        find("uvTkRetainSpacing").setChecked(False)
        find("uvTkSnapMinU").setValue(2); find("uvTkSnapMaxU").setValue(5)
        heads["Transform"].setChecked(True)
        check("Move/Rotate/Scale options persist to host state",
              abs(cmds.optionVar(query="polyNudgeUVFactor") - 0.25) < 1e-9 and
              abs(cmds.optionVar(query="polyRotateUVAngle") - 30.0) < 1e-9 and
              abs(cmds.optionVar(query="polyScaleUVFactor") - 4.0) < 1e-9 and
              cmds.texRotateContext("texRotateContext", q=True, snap=True) is True and
              cmds.texScaleContext("texScaleContext", q=True, snap=True) is True,
              (cmds.optionVar(query="polyNudgeUVFactor"), cmds.optionVar(query="polyRotateUVAngle"),
               cmds.optionVar(query="polyScaleUVFactor")))
        slider.setValue(30); expw.setValue(1.5); gamw.setValue(2.0)
        disp.setChecked(False); chbtn.click(); QTest.qWait(80)
        find_action("Edit", "Reset UV Editor UI").trigger(); QTest.qWait(250)
        chans = [a.text() for a in items("Image") if a.isCheckable() and a.text() in ("RGB", "RGBA", "Alpha") and a.isChecked()]
        check("Reset UV Editor UI restores toolbar and image defaults",
              slider.value() == 100 and abs(expw.value()) < 1e-9 and abs(gamw.value() - 1.0) < 1e-9
              and disp.isChecked() and chans == ["RGB"] and toolbar.isVisible())
        check("Reset UV Editor UI turns Checker Map off",
              not chkbtn.isChecked() and not cmds.uiPref("uvChecker"),
              (chkbtn.isChecked(), cmds.uiPref("uvChecker")))
        red_after = red_pixels()
        check("Reset UV Editor UI keeps the loaded texture", red_after > 0, red_after)
        reset_detail = (
            find("uvTkMoveFactor").value(), find("uvTkRotateValue").value(), find("uvTkScaleFactor").value(),
            cmds.texMoveContext("texMoveContext", q=True, snap=True),
            cmds.texRotateContext("texRotateContext", q=True, snap=True),
            cmds.texScaleContext("texScaleContext", q=True, snap=True),
            find("uvTkRetainSpacing").isChecked(), find("uvTkRotateStep").isEnabled(), find("uvTkScaleStep").isEnabled(),
            find("uvTkSnapMinU").value(), find("uvTkSnapMaxU").value())
        check("Reset UV Editor UI restores Move/Rotate/Scale options",
              abs(reset_detail[0] - 0.1) < 1e-9 and abs(reset_detail[1] - 90.0) < 1e-9 and
              abs(reset_detail[2] - 2.0) < 1e-9 and reset_detail[3] is False and reset_detail[4] is False and
              reset_detail[5] is False and reset_detail[6] and not reset_detail[7] and not reset_detail[8] and
              reset_detail[9] == 0 and reset_detail[10] == 1, reset_detail)
        check("Reset UV Editor UI restores toolkit fold and pivot state",
              heads["Selection"].isChecked() and not heads["Transform"].isChecked() and
              all(not heads[k].isChecked() for k in ("Cut and Sew", "Create") if k in heads) and
              find("uvTkPivot4").isChecked() and not find("uvTkEditPivot").isChecked())

        # UV Soft Selection: toolkit linkage, B tap/drag, heat map, weighted UV edits and Pin Tool context.
        if not heads["Soft Selection"].isChecked():
            heads["Soft Selection"].click(); QTest.qWait(100)
        soft_chk = find("uvTkSoftSelect"); soft_mode = find("uvTkSoftFalloffMode")
        soft_rad = find("uvTkSoftRadius"); soft_curve = find("uvTkSoftCurve"); soft_reset = find("uvTkSoftResetCurve")
        check("UV Toolkit Soft Selection controls exist",
              soft_chk is not None and soft_mode is not None and soft_rad is not None and
              soft_curve is not None and soft_reset is not None)
        cmds.softSelect(softSelectEnabled=0, softSelectDistance=5.0, softSelectUVDistance=0.5, softSelectFalloff=0)
        cmds.softSelectCurve(preset="Smooth")
        cmds.polyPlane(name="softProbe", width=4.0, height=4.0, subdivisionsX=4, subdivisionsY=4)
        cmds.select("softProbe", replace=True); QTest.qWait(300)
        check("toolkit soft controls load the UV radius and state",
              not soft_chk.isChecked() and abs(soft_rad.value() - 0.5) < 1e-4 and soft_mode.currentIndex() == 0 and
              not soft_rad.isEnabled() and not soft_curve.isEnabled() and not soft_reset.isEnabled(),
              (soft_chk.isChecked(), soft_rad.value(), soft_mode.currentIndex(), soft_rad.isEnabled()))
        def soft_map_uv(mesh, i):
            v = cmds.polyEditUV("%s.map[%d]" % (mesh, i), query=True)
            return (v[0], v[1])
        def soft_all_uvs(mesh, count):
            return [soft_map_uv(mesh, i) for i in range(count)]
        def soft_map_near(mesh, count, u, v):
            return min(range(count), key=lambda i: (soft_map_uv(mesh, i)[0] - u) ** 2 + (soft_map_uv(mesh, i)[1] - v) ** 2)
        soft_count = 25
        soft_sel = soft_map_near("softProbe", soft_count, 0.0, 0.0)
        soft_near = soft_map_near("softProbe", soft_count, 0.25, 0.0)
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(250)

        # Toolkit -> state: checkbox enables controls, mode sets the falloff, and the radius is the UV radius only.
        soft_chk.click(); QTest.qWait(150)
        check("toolkit checkbox turns UV soft selection on",
              cmds.softSelect(q=True, softSelectEnabled=True) != 0 and soft_rad.isEnabled() and soft_curve.isEnabled())
        soft_rad.setValue(0.75); soft_rad.editingFinished.emit(); QTest.qWait(150)
        check("toolkit radius edits softSelectUVDistance, not the 3D radius",
              abs(cmds.softSelect(q=True, softSelectUVDistance=True) - 0.75) < 1e-4 and
              abs(cmds.softSelect(q=True, softSelectDistance=True) - 5.0) < 1e-4)
        soft_mode.setCurrentIndex(1); soft_mode.activated.emit(1); QTest.qWait(120)
        check("toolkit falloff mode reaches the host",
              cmds.softSelect(q=True, softSelectFalloff=True) == 1)
        soft_mode.setCurrentIndex(0); soft_mode.activated.emit(0); QTest.qWait(120)
        # Curve widget follows an external curve change and Reset Curve restores Smooth in both places.
        smooth_img = soft_curve.grab().toImage()
        cmds.softSelectCurve(preset="Linear")
        soft_mode.setCurrentIndex(0); soft_mode.activated.emit(0); QTest.qWait(120)
        linear_img = soft_curve.grab().toImage()
        check("falloff curve widget follows curve changes", smooth_img != linear_img)
        soft_reset.click(); QTest.qWait(150)
        reset_curve_img = soft_curve.grab().toImage()
        check("Reset Curve restores Smooth and refreshes the widget",
              cmds.softSelect(q=True, softSelectCurve=True) == "1,0,2,0,1,2" and reset_curve_img == smooth_img)
        soft_rad.setValue(0.5); soft_rad.editingFinished.emit(); QTest.qWait(120)

        # B tap toggles soft selection in the UV Editor and updates the toolkit checkbox.
        soft_chk.click(); QTest.qWait(120)
        check("toolkit checkbox turns UV soft selection back off",
              cmds.softSelect(q=True, softSelectEnabled=True) == 0)
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(250)
        soft_off_img = canvas.grab().toImage()
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_B); QTest.qWait(180)
        check("B tap toggles UV Soft Selection and syncs the toolkit",
              cmds.softSelect(q=True, softSelectEnabled=True) != 0 and soft_chk.isChecked() and soft_rad.isEnabled())
        # B pressed while a UV Toolkit field has focus still routes to the canvas, without recursing in the key filter.
        win.activateWindow(); canvas.setFocus(); QTest.qWait(80)
        soft_rad.setFocus(); QTest.qWait(60)
        QTest.keyClick(soft_rad, QtCore.Qt.Key_B); QTest.qWait(180)
        check("B from a UV toolkit field toggles UV Soft Selection and syncs the toolkit",
              cmds.softSelect(q=True, softSelectEnabled=True) == 0 and not soft_chk.isChecked(),
              (cmds.softSelect(q=True, softSelectEnabled=True), soft_chk.isChecked(), soft_rad.isVisible(),
               soft_rad.hasFocus(), app.focusWidget().objectName() if app.focusWidget() else None,
               app.activeWindow().windowTitle() if app.activeWindow() else None))
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_B); QTest.qWait(180)
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(250)
        soft_manips = [manip_diff_pixels(key) for key in (QtCore.Qt.Key_W, QtCore.Qt.Key_E, QtCore.Qt.Key_R)]
        check("Move/Rotate/Scale manipulators show for a single UV with soft selection enabled",
              all(c > 0 for c in soft_manips), soft_manips)

        # Heat map: selected UV is yellow, a falloff neighbour red at the default ramp.
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(300)
        cw, ch = canvas.width(), canvas.height(); csc = min(cw, ch) * 0.85
        def soft_screen(u, v):
            return QtCore.QPoint(int(round(cw / 2 + (u - 0.5) * csc)), int(round(ch / 2 - (v - 0.5) * csc)))
        heat = canvas.grab().toImage()
        def pixels_near(im, p, radius, pred):
            n = 0
            for yy in range(max(0, p.y() - radius), min(im.height(), p.y() + radius + 1)):
                for xx in range(max(0, p.x() - radius), min(im.width(), p.x() + radius + 1)):
                    c = im.pixelColor(xx, yy)
                    if pred(c): n += 1
            return n
        sel_uv = soft_map_uv("softProbe", soft_sel)
        near_uv = soft_map_uv("softProbe", soft_near)
        sel_yellow = pixels_near(heat, soft_screen(*sel_uv), 5, lambda c: c.red() > 180 and c.green() > 180 and c.blue() < 120)
        near_red = pixels_near(heat, soft_screen(*near_uv), 5, lambda c: c.red() > 170 and c.green() < 80 and c.blue() < 80)
        check("soft selection draws the falloff heat map on affected UVs",
              sel_yellow > 0 and near_red > 0 and heat != soft_off_img, (sel_yellow, near_red, heat != soft_off_img))
        # A curve change updates the heat map too.
        cmds.softSelectCurve(preset="Linear")
        soft_mode.setCurrentIndex(0); soft_mode.activated.emit(0); QTest.qWait(180)
        check("falloff heat map follows the curve", canvas.grab().toImage() != heat)
        cmds.softSelectCurve(preset="Smooth")
        soft_mode.setCurrentIndex(0); soft_mode.activated.emit(0); QTest.qWait(180)

        # Weighted UV edit follows the curve and undoes as one step.
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(250)
        before_all = soft_all_uvs("softProbe", soft_count)
        before_sel = soft_map_uv("softProbe", soft_sel)
        before_near = soft_map_uv("softProbe", soft_near)
        cmds.polyEditUV("softProbe.map[%d]" % soft_sel, u=0.2, v=0.0)
        after_sel = soft_map_uv("softProbe", soft_sel)
        after_near = soft_map_uv("softProbe", soft_near)
        check("weighted UV edit moves the selection fully and the neighbour by the curve",
              abs((after_sel[0] - before_sel[0]) - 0.2) < 2e-3 and
              abs((after_near[0] - before_near[0]) - 0.1) < 2e-3,
              (before_sel, after_sel, before_near, after_near))
        cmds.undo(); QTest.qWait(200)
        check("weighted UV edit is one undo step", soft_all_uvs("softProbe", soft_count) == before_all)

        # B held and dragged sizes the UV radius with a canvas guide and no UV edit.
        cmds.select("softProbe.map[%d]" % soft_sel, replace=True); QTest.qWait(250)
        cmds.softSelect(softSelectUVDistance=0.5)
        soft_rad.setValue(0.5); soft_rad.editingFinished.emit(); QTest.qWait(120)
        canvas.setFocus(); QTest.qWait(60)
        guide_off = canvas.grab().toImage()
        QTest.keyPress(canvas, QtCore.Qt.Key_B); QTest.qWait(100)
        guide_on = canvas.grab().toImage()
        check("holding B shows the UV falloff radius guide", guide_on != guide_off)
        start_uvs = soft_all_uvs("softProbe", soft_count)
        p0 = QtCore.QPoint(cw // 2, ch // 2); p1 = p0 + QtCore.QPoint(80, 0)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(50)
        drag_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                    QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, drag_ev); QTest.qWait(120)
        new_radius = cmds.softSelect(q=True, softSelectUVDistance=True)
        check("B drag changes the UV radius and live toolkit value without touching 3D radius",
              abs(new_radius - (0.5 + 80.0 / csc)) < 0.05 and
              abs(cmds.softSelect(q=True, softSelectDistance=True) - 5.0) < 1e-4 and
              abs(soft_rad.value() - new_radius) < 1e-3,
              (new_radius, 0.5 + 80.0 / csc, soft_rad.value()))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.keyRelease(canvas, QtCore.Qt.Key_B); QTest.qWait(180)
        check("B drag does not edit UVs and does not toggle soft selection",
              soft_all_uvs("softProbe", soft_count) == start_uvs and
              cmds.softSelect(q=True, softSelectEnabled=True) != 0)
        cmds.softSelect(softSelectUVDistance=0.5); soft_rad.setValue(0.5); soft_rad.editingFinished.emit(); QTest.qWait(150)

        # Pin Tool keeps its B-held brush sizing instead of changing the UV soft radius or toggling soft selection.
        if not heads["Pinning"].isChecked():
            heads["Pinning"].click(); QTest.qWait(100)
        pin_btns = [b for b in win.findChildren(QtWidgets.QToolButton) if b.text() == "Pin Tool" and b.isVisible()]
        if pin_btns:
            pin_btns[0].click(); QTest.qWait(120)
        radius_before_pin = cmds.softSelect(q=True, softSelectUVDistance=True)
        enabled_before_pin = cmds.softSelect(q=True, softSelectEnabled=True)
        pin_uvs_before = soft_all_uvs("softProbe", soft_count)
        hover_at = QtCore.QPoint(cw // 2, ch // 2)
        hover_ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(hover_at), QtCore.QPointF(canvas.mapToGlobal(hover_at)),
                                     QtCore.Qt.NoButton, QtCore.Qt.NoButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, hover_ev); QTest.qWait(80)
        brush_before = canvas.grab().toImage()
        canvas.setFocus(); QTest.qWait(40)
        QTest.keyPress(canvas, QtCore.Qt.Key_B); QTest.qWait(60)
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, pos=p0); QTest.qWait(40)
        pin_move = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(p1), QtCore.QPointF(canvas.mapToGlobal(p1)),
                                     QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(canvas, pin_move); QTest.qWait(100)
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, pos=p1); QTest.keyRelease(canvas, QtCore.Qt.Key_B); QTest.qWait(150)
        QtWidgets.QApplication.sendEvent(canvas, hover_ev); QTest.qWait(80)
        brush_after = canvas.grab().toImage()
        brush_changed = sum(1 for yy in range(0, brush_before.height(), 2) for xx in range(0, brush_before.width(), 2)
                            if brush_before.pixel(xx, yy) != brush_after.pixel(xx, yy))
        check("Pin Tool B drag sizes its brush, not the UV soft radius or switch",
              brush_changed > 0 and
              abs(cmds.softSelect(q=True, softSelectUVDistance=True) - radius_before_pin) < 1e-6 and
              cmds.softSelect(q=True, softSelectEnabled=True) == enabled_before_pin and
              soft_all_uvs("softProbe", soft_count) == pin_uvs_before,
              (brush_changed, cmds.softSelect(q=True, softSelectUVDistance=True), radius_before_pin))
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_W); QTest.qWait(100)
        cmds.softSelect(softSelectEnabled=0)

        # Shift-left click: an available options window opens without running the normal action; a button without
        # one logs a Script Editor warning and leaves its normal action alone. Disabled buttons are not force-fired.
        history_file = os.path.join(os.environ.get("UV_EDITOR_WORK", ""), "history.txt")
        cmds.scriptEditorInfo(historyFilename=history_file, writeHistory=True)
        def clear_history():
            open(history_file, "w").close()
        def history_text():
            try:
                return open(history_file).read()
            except OSError:
                return ""
        def ensure_fold(name):
            head = heads.get(name)
            if head is not None and not head.isChecked():
                head.click(); QTest.qWait(120)
        def shift_click(widget):
            QTest.mouseClick(widget, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, widget.rect().center())
            QTest.qWait(220)
        def close_option_dialog(predicate):
            dlg = next((x for x in app.topLevelWidgets() if x.isVisible() and predicate(x)), None)
            if dlg is not None:
                keep_dialog = dlg
                keep.append(keep_dialog)
                QTest.qWait(80)
                dlg.close()
                QTest.qWait(120)
            return dlg
        def click_menu_row(menu_name, label, mods):
            m = top_menu(menu_name)
            if m is None: return None
            m.aboutToShow.emit()
            act = next((a for a in m.actions() if a.text().replace("&", "").split("\t")[0] == label), None)
            if act is None: return None
            m.popup(QtCore.QPoint(140, 140)); QTest.qWait(100)
            r = m.actionGeometry(act)
            QTest.mouseClick(m, QtCore.Qt.LeftButton, mods, r.center())
            QTest.qWait(220)
            if m.isVisible(): m.close()
            return act
        def shift_press_release_menu_row(menu_name, label):
            m = top_menu(menu_name)
            if m is None: return None
            m.aboutToShow.emit()
            act = next((a for a in m.actions() if a.text().replace("&", "").split("\t")[0] == label), None)
            if act is None: return None
            m.popup(QtCore.QPoint(140, 140)); QTest.qWait(100)
            r = m.actionGeometry(act)
            QTest.mousePress(m, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, r.center())
            QTest.mouseRelease(m, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, r.center())
            QTest.qWait(220)
            if m.isVisible(): m.close()
            return act

        # Available mapping button opens its mapping options window without running the projection.
        ensure_fold("Create")
        planar_btn = next((b for b in win.findChildren(QtWidgets.QToolButton)
                           if b.text() == "Planar" and b.objectName() == "uvTkToolButton" and b.isVisible()), None)
        cmds.polyCube(name="shiftPlanar"); cmds.select("shiftPlanar.f[*]", replace=True); QTest.qWait(200)
        planar_before = len(cmds.ls(type="polyPlanarProj") or [])
        planar_uv_before = cmds.polyEditUV("shiftPlanar.map[*]", query=True)
        shift_click(planar_btn)
        planar_dialog = close_option_dialog(lambda x: x.property("uvMappingOptionKind") == "planar")
        check("Shift+LMB on Planar opens Planar Mapping Options without projecting",
              planar_btn is not None and planar_dialog is not None and
              len(cmds.ls(type="polyPlanarProj") or []) == planar_before and
              cmds.polyEditUV("shiftPlanar.map[*]", query=True) == planar_uv_before,
              (planar_btn.text() if planar_btn else None, planar_dialog is not None,
               len(cmds.ls(type="polyPlanarProj") or []), planar_before))

        # Auto-Seams opens its option window without running the seam command.
        ensure_fold("Cut and Sew")
        autoseam_btn = next((b for b in win.findChildren(QtWidgets.QToolButton)
                             if b.text() == "Auto-Seams" and b.objectName() == "uvTkToolButton" and b.isVisible()), None)
        cmds.polyCube(name="shiftSeam"); cmds.select("shiftSeam.f[*]", replace=True); QTest.qWait(200)
        seam_uv_before = cmds.polyEditUV("shiftSeam.map[*]", query=True)
        shift_click(autoseam_btn)
        autoseam_dialog = close_option_dialog(lambda x: x.property("uvMappingOptionKind") == "autoseam")
        check("Shift+LMB on Auto-Seams opens Auto Seam UVs Options without cutting seams",
              autoseam_btn is not None and autoseam_dialog is not None and
              cmds.polyEditUV("shiftSeam.map[*]", query=True) == seam_uv_before,
              (autoseam_btn is not None, autoseam_dialog is not None))

        # Layout opens the existing Layout Options dialog without running Layout.
        ensure_fold("Arrange and Layout")
        layout_btn = find("uvTkLayoutBtn")
        cmds.polyCube(name="shiftLayout"); cmds.polyMapCut("shiftLayout.f[0]")
        cmds.select("shiftLayout", replace=True); QTest.qWait(200)
        layout_uv_before = cmds.polyEditUV("shiftLayout.map[*]", query=True)
        shift_click(layout_btn)
        layout_dialog = close_option_dialog(lambda x: x.windowTitle() == "Layout Options")
        check("Shift+LMB on Layout opens Layout Options without laying out UVs",
              layout_dialog is not None and
              cmds.polyEditUV("shiftLayout.map[*]", query=True) == layout_uv_before,
              (layout_dialog is not None, cmds.polyEditUV("shiftLayout.map[*]", query=True) == layout_uv_before))

        # Unfold opens its existing Unfold Options dialog without running Unfold.
        ensure_fold("Unfold")
        unfold_btn = next((b for b in win.findChildren(QtWidgets.QToolButton)
                           if b.text() == "Unfold" and b.objectName() == "uvTkToolButton" and b.isVisible()), None)
        cmds.polyCube(name="shiftUnfold"); cmds.polyMapCut("shiftUnfold.f[0]")
        cmds.select("shiftUnfold", replace=True); QTest.qWait(200)
        unfold_uv_before = cmds.polyEditUV("shiftUnfold.map[*]", query=True)
        shift_click(unfold_btn)
        unfold_dialog = close_option_dialog(lambda x: x.windowTitle() == "Unfold Options")
        check("Shift+LMB on Unfold opens Unfold Options without unfolding",
              unfold_btn is not None and unfold_dialog is not None and
              cmds.polyEditUV("shiftUnfold.map[*]", query=True) == unfold_uv_before,
              (unfold_btn is not None, unfold_dialog is not None))

        # A toolbar QToolButton without options warns and keeps its toggle and action untouched.
        grid_btn = find("uvTbGrid")
        grid_before = grid_btn.isChecked()
        clear_history()
        shift_click(grid_btn)
        grid_after_history = history_text()
        check("Shift+LMB on a toolbar button without options warns and does not toggle",
              grid_btn.isChecked() == grid_before and
              "// Warning: Grid: no options window available //" in grid_after_history,
              (grid_before, grid_btn.isChecked(), grid_after_history[-200:]))

        # Other button kinds are covered too: QPushButton, QRadioButton and QCheckBox.
        ensure_fold("Selection")
        cmds.polyCube(name="shiftWarn"); cmds.select("shiftWarn.map[0:3]", replace=True); QTest.qWait(200)
        sel_before = cmds.ls(selection=True, flatten=True)
        clear_btn = find("uvTkClearSelection")
        clear_history()
        shift_click(clear_btn)
        clear_after_history = history_text()
        check("Shift+LMB on Clear warns and does not clear the selection",
              cmds.ls(selection=True, flatten=True) == sel_before and
              "// Warning: Clear: no options window available //" in clear_after_history,
              (cmds.ls(selection=True, flatten=True), clear_after_history[-200:]))

        ensure_fold("Transform")
        if not find("uvTkPivot4").isChecked():
            find("uvTkPivot4").click(); QTest.qWait(80)
        pivot0 = find("uvTkPivot0")
        clear_history()
        shift_click(pivot0)
        pivot_after_history = history_text()
        check("Shift+LMB on a pivot radio button warns and keeps the pivot",
              not pivot0.isChecked() and find("uvTkPivot4").isChecked() and
              "// Warning: uvTkPivot0: no options window available //" in pivot_after_history,
              (pivot0.isChecked(), find("uvTkPivot4").isChecked(), pivot_after_history[-200:]))

        retain = find("uvTkRetainSpacing")
        retain_before = retain.isChecked()
        clear_history()
        shift_click(retain)
        retain_after_history = history_text()
        check("Shift+LMB on a check box warns and does not toggle",
              retain.isChecked() == retain_before and
              "// Warning: Retain component spacing: no options window available //" in retain_after_history,
              (retain_before, retain.isChecked(), retain_after_history[-200:]))

        # Disabled controls are not force-fired and do not log a warning.
        iso_btn = find("uvTbIsolate")
        clear_history()
        shift_click(iso_btn)
        iso_after_history = history_text()
        check("Shift+LMB on a disabled button does nothing",
              not iso_btn.isEnabled() and "no options window available" not in iso_after_history,
              (iso_btn.isEnabled(), iso_after_history[-200:]))

        # Menu rows: available option boxes open on Shift+LMB; plain rows warn instead of running.
        cmds.polyCube(name="menuShiftPlanar"); cmds.select("menuShiftPlanar.f[*]", replace=True); QTest.qWait(200)
        menu_planar_before = len(cmds.ls(type="polyPlanarProj") or [])
        menu_planar_uv_before = cmds.polyEditUV("menuShiftPlanar.map[*]", query=True)
        click_menu_row("Create", "Planar", QtCore.Qt.ShiftModifier)
        menu_planar_dialog = close_option_dialog(lambda x: x.property("uvMappingOptionKind") == "planar")
        check("Shift+LMB on a menu option box opens its options window without running the item",
              menu_planar_dialog is not None and
              len(cmds.ls(type="polyPlanarProj") or []) == menu_planar_before and
              cmds.polyEditUV("menuShiftPlanar.map[*]", query=True) == menu_planar_uv_before,
              (menu_planar_dialog is not None, len(cmds.ls(type="polyPlanarProj") or [])))

        cmds.polyCube(name="menuShiftFlip"); cmds.select("menuShiftFlip.map[0:3]", replace=True); QTest.qWait(200)
        menu_flip_before = uvs("menuShiftFlip")
        clear_history()
        click_menu_row("Modify", "Flip", QtCore.Qt.ShiftModifier)
        menu_flip_history = history_text()
        check("Shift+LMB on a menu row without options warns and does not run",
              all_near(uvs("menuShiftFlip"), menu_flip_before) and
              "// Warning: Flip: no options window available //" in menu_flip_history,
              (menu_flip_history[-200:], uvs("menuShiftFlip"), menu_flip_before))

        cmds.polyCube(name="menuShiftCut"); cmds.select("menuShiftCut.f[*]", replace=True); QTest.qWait(200)
        cut_nodes_before = len(cmds.ls(type="polyMapCut") or [])
        cut_uv_before = uvs("menuShiftCut")
        clear_history()
        shift_press_release_menu_row("Cut/Sew", "Cut")
        menu_cut_history = history_text()
        check("Shift press then release without Shift on a menu row is consumed",
              len(cmds.ls(type="polyMapCut") or []) == cut_nodes_before and
              all_near(uvs("menuShiftCut"), cut_uv_before) and
              "// Warning: Cut: no options window available //" in menu_cut_history,
              (len(cmds.ls(type="polyMapCut") or []), cut_nodes_before, menu_cut_history[-200:]))

        # Rapid Shift double-click on a toolkit button without options must not run its normal action.
        ensure_fold("Cut and Sew")
        cut_tool = next((b for b in win.findChildren(QtWidgets.QToolButton)
                         if b.text() == "Cut" and b.objectName() == "uvTkToolButton" and b.isVisible()), None)
        cmds.polyCube(name="shiftDoubleCut"); cmds.select("shiftDoubleCut.f[*]", replace=True); QTest.qWait(200)
        double_nodes_before = len(cmds.ls(type="polyMapCut") or [])
        double_uv_before = uvs("shiftDoubleCut")
        clear_history()
        if cut_tool is not None:
            center = cut_tool.rect().center()
            global_center = cut_tool.mapToGlobal(center)
            QTest.mousePress(cut_tool, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, center)
            QTest.mouseRelease(cut_tool, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, center)
            dbl = QtGui.QMouseEvent(QtCore.QEvent.MouseButtonDblClick, QtCore.QPointF(center), QtCore.QPointF(global_center),
                                    QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
            QtWidgets.QApplication.sendEvent(cut_tool, dbl)
            QTest.mouseRelease(cut_tool, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, center)
            QTest.qWait(220)
        double_history = history_text()
        check("Shift double-click on a toolkit button without options warns and does not run",
              cut_tool is not None and
              len(cmds.ls(type="polyMapCut") or []) == double_nodes_before and
              all_near(uvs("shiftDoubleCut"), double_uv_before) and
              double_history.count("// Warning: Cut: no options window available //") >= 2,
              (cut_tool is not None, len(cmds.ls(type="polyMapCut") or []), double_nodes_before,
               double_history.count("// Warning: Cut: no options window available //")))

        # Distinct rendered icons for toolkit buttons.
        imgs = {}
        for b in win.findChildren(QtWidgets.QToolButton):
            if b.text() and not b.icon().isNull():
                im = b.icon().pixmap(16, 16).toImage()
                imgs.setdefault(bytes(im.constBits()), set()).add(b.text())
        dups = [sorted(v) for v in imgs.values() if len(v) > 1]
        check("toolkit icons are distinct", not dups, dups)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    import os as _os; _os._exit(0)

QtCore.QTimer.singleShot(800, main)
''')
open(mel, "w").write('''polyCube -n probeCube;
select -r probeCube;
UVEditor;
python("exec(open('%s').read())");
''' % driver.replace("\\", "/"))
env = dict(os.environ, UV_EDITOR_RESULT=result, UV_EDITOR_WORK=work)
log_path = os.path.join(work, "app.log")
with open(log_path, "w") as log:
    try:
        subprocess.run([BIN, "--script", mel], env=env, stdout=log, stderr=log, timeout=120, check=False)
    except subprocess.TimeoutExpired:
        pass
try:
    lines = open(result).read().splitlines()
except OSError:
    lines = []
ok = bool(lines) and lines[-1] == "DONE PASS" and "FAIL" not in "\n".join(lines)
print("\n".join(lines) if lines else open(log_path).read()[-4000:])
print("uv_editor: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
