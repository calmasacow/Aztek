#!/usr/bin/env python3
"""UV Editor rework regression check (issue #2027), driven through the built app's embedded Qt.

Usage: uv_editor.py build/aztek

Runs the app with a startup script that opens the UV Editor, then checks the toolkit hierarchy, Move U/V fields and
Step Snap, pivot presets/Modify > Rotate and selection replacement, Clear Selection, selection counter, Measure,
UV Sets multi-mesh edit/propagate, Auto-Load, disabled isolate/colour-management controls, toolbar reset and icon
distinctness. Exits 0 when all checks pass.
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
        exp = [(round(0.5 + factor * (p[0] - 0.5), 4), round(0.5 + factor * (p[1] - 0.5), 4)) for p in before]
        check("Scale Step Snap snaps a canvas scale drag", all_near(after, exp, 2e-3), (before, after, exp, factor, raw_s))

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

        # Shift+right marking menu: Rotate Shell > Rotate Counterclockwise turns about the edited pivot.
        cmds.polyCube(name="shellRot"); cmds.select("shellRot.map[0:3]", replace=True); QTest.qWait(250)
        canvas.setFocus(); QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, pos=piv25); QTest.qWait(100)
        QTest.keyClick(canvas, QtCore.Qt.Key_D); QTest.qWait(80)
        before = uvs("shellRot")
        click_pos = QtCore.QPoint(w // 2, 60)
        QTest.mousePress(canvas, QtCore.Qt.RightButton, QtCore.Qt.ShiftModifier, pos=click_pos); QTest.qWait(150)
        def visible_marking_menus():
            return [w for w in app.allWidgets() if w.isVisible() and "MarkingMenu" in w.metaObject().className()]
        menus = visible_marking_menus()
        check("Shift+right opens the shell marking menu", len(menus) >= 1, [m.metaObject().className() for m in menus])
        if menus:
            m1 = menus[0]
            c1 = canvas.mapToGlobal(click_pos) - m1.mapToGlobal(QtCore.QPoint(0, 0))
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

        # UvMenu option-box hover shows Not implemented yet for an unavailable option box.
        em = top_menu("Edit"); em.aboutToShow.emit()
        pin_act = next((a for a in em.actions() if a.text().replace("&", "") == "Pin Selection"), None)
        check("UvMenu unavailable option box is disabled",
              pin_act is not None and bool(pin_act.property("optionBox")) and not bool(pin_act.property("optionEnabled")),
              (pin_act is not None, bool(pin_act.property("optionBox")) if pin_act else None))
        if pin_act:
            em.popup(QtCore.QPoint(160, 160)); QTest.qWait(150)
            r = em.actionGeometry(pin_act)
            pos = QtCore.QPoint(int(r.right() - 16), int(r.center().y()))
            ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, QtCore.QPointF(pos), QtCore.QPointF(em.mapToGlobal(pos)),
                                   QtCore.Qt.NoButton, QtCore.Qt.NoButton, QtCore.Qt.NoModifier)
            QtWidgets.QApplication.sendEvent(em, ev); QTest.qWait(150)
            tip = QtWidgets.QToolTip.text()
            check("UvMenu unavailable option box shows Not implemented yet on hover",
                  QtWidgets.QToolTip.isVisible() and tip == "Not implemented yet", (QtWidgets.QToolTip.isVisible(), tip))
            em.hide(); QtWidgets.QToolTip.hideText(); QTest.qWait(80)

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
        subprocess.run([BIN, "--script", mel], env=env, stdout=log, stderr=log, timeout=60, check=False)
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
