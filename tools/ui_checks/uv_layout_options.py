#!/usr/bin/env python3
"""Layout UVs Options window regression check (issue #2226), driven through the built app's embedded Qt.

Usage: uv_layout_options.py build/Aztek/AppRun

Checks the window's sections, labels, controls, defaults, dependent states, validation, apply/close behavior,
Pack Together and Pack Separately on separate objects, padding conversion, custom packing region, saved settings,
and runtime theme propagation. Exits 0 when all checks pass.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_uv_layout_options_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")
open(driver, "w").write(r'''
from PySide6 import QtWidgets, QtCore
from PySide6.QtTest import QTest
import aztek.cmds as cmds, aztek.mel as mel, os, traceback

RESULT = os.environ["UV_LAYOUT_RESULT"]
failures = []
keep = []
def log(s):
    open(RESULT, "a").write(s + "\n")
def check(what, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail else ""))
    if not ok:
        failures.append(what)

def main():
    try:
        app = QtWidgets.QApplication.instance()
        win = next(w for w in app.topLevelWidgets() if w.windowTitle() == "UV Editor" and w.isVisible())
        def find(cls, name, owner):
            w = owner.findChild(cls, "uvOpt_layout_" + name)
            keep.append(w)
            return w
        def find_action(menu_name, label):
            for mb in win.findChildren(QtWidgets.QMenuBar):
                for act in mb.actions():
                    if act.text().replace("&", "") == menu_name and act.menu():
                        m = act.menu(); m.aboutToShow.emit(); keep.extend([mb, act, m])
                        for a in m.actions():
                            if a.text().replace("&", "") == label:
                                keep.append(a); return m, a
            return None, None
        def open_layout():
            # The UV Editor's Modify > Layout row's options box.
            menu, action = find_action("Modify", "Layout")
            m = menu
            while m is None:
                m, action = next(((mm, aa) for mm in app.allWidgets() if isinstance(mm, QtWidgets.QMenu)
                                  for aa in mm.actions() if aa.text() == "Layout" and aa.shortcut().toString() == "Ctrl+L"), (None, None))
                if m is None: break
            if m is None:
                check("Layout menu action exists", False)
                return None
            m.popup(QtCore.QPoint(120, 120)); QTest.qWait(120)
            r = m.actionGeometry(action)
            QTest.mouseClick(m, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(r.right() - 16, r.center().y()))
            QTest.qWait(220)
            if m.isVisible(): m.close()
            d = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Layout UVs Options"), None)
            if d is not None: keep.append(d)
            check("Layout UVs Options window opens", d is not None)
            return d
        def sections(d):
            return [w.text() for w in d.findChildren(QtWidgets.QLabel, "uvOptionSectionHeader")]
        def labels(d):
            return [w.text() for w in d.findChildren(QtWidgets.QLabel)]
        def button(d, name):
            return find(QtWidgets.QPushButton, name, d)
        def combo(d, name):
            return find(QtWidgets.QComboBox, name, d)
        def spin(d, name):
            return find(QtWidgets.QSpinBox, name, d)
        def field(d, name):
            return find(QtWidgets.QDoubleSpinBox, name, d)
        def check_box(d, name):
            return find(QtWidgets.QCheckBox, name, d)
        def radio(d, name):
            return find(QtWidgets.QRadioButton, name, d)
        def slider(d, name):
            return find(QtWidgets.QSlider, name, d)
        def dialogs():
            return [w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Layout UVs Options"]
        def bbox(mesh):
            x = cmds.polyEditUV(mesh + ".map[*]", q=True)
            us, vs = x[::2], x[1::2]
            return (min(us), max(us), min(vs), max(vs))
        def disjoint(a, b):
            return a[1] <= b[0] + 1e-6 or b[1] <= a[0] + 1e-6 or a[3] <= b[2] + 1e-6 or b[3] <= a[2] + 1e-6

        cmds.polyPlane(name="layoutPlane", width=2, height=1, subdivisionsX=2, subdivisionsY=1)
        cmds.polyMapCut("layoutPlane.f[0]")
        cmds.select("layoutPlane", replace=True)
        QTest.qWait(150)

        d = open_layout()
        if not d:
            raise RuntimeError("no layout window")
        check("title", d.windowTitle() == "Layout UVs Options")
        check("kind property", d.property("uvMappingOptionKind") == "layout", d.property("uvMappingOptionKind"))
        check("sections", sections(d) == ["Settings", "Pack Settings", "Shell Pre-Transform Settings",
                                          "Shell Transform Settings", "Layout Settings"], sections(d))
        menus = []
        for mb in d.findChildren(QtWidgets.QMenuBar):
            menus = [a.text().replace("&", "") for a in mb.actions()]
            check("menus have geometry", all(mb.actionGeometry(a).width() > 0 for a in mb.actions()))
        check("Edit and Help menus", menus == ["Edit", "Help"], menus)
        for mb in d.findChildren(QtWidgets.QMenuBar):
            for act in mb.actions():
                if act.text().replace("&", "") == "Edit":
                    check("Edit menu actions", [a.text() for a in act.menu().actions()][:2] == ["Save Settings", "Reset Settings"],
                          [a.text() for a in act.menu().actions()])
                if act.text().replace("&", "") == "Help":
                    check("Help menu action", any("Layout UVs" in a.text() for a in act.menu().actions()),
                          [a.text() for a in act.menu().actions()])
        labs = labels(d)
        for t in ["Packing Resolution:", "Packing Iterations:", "Multiple Objects:", "Stack Similar:",
                  "Shell Pre-Rotation:", "Shell Pre-Scaling:", "Translate Shells:", "Rotate Shells:",
                  "Rotation Steps:", "Minimum Shell Rotation:", "Maximum Shell Rotation:",
                  "Warning: A small step value will significantly increase packing time.",
                  "Texture Map Size:", "Padding Units:", "Shell Padding:", "Tile Padding:",
                  "Shell Distribution:", "Tiles U:", "V:", "Packing Region:", "U:", "V:", "Scale Mode:"]:
            check("label " + t, t in labs, labs)
        check("No Not implemented yet tooltips",
              all("Not implemented" not in (w.toolTip() or "") for w in d.findChildren(QtWidgets.QWidget)))
        check("method Unfold3D default", radio(d, "methodUnfold3D").isChecked() and not radio(d, "methodLegacy").isChecked())
        check("fix non-manifold default", not check_box(d, "fixNonManifold").isChecked() and check_box(d, "fixNonManifold").isEnabled())
        res = spin(d, "resolution"); rs = slider(d, "resolutionSlider")
        check("Packing Resolution 256 and slider 32..8192",
              res.value() == 256 and res.isEnabled() and rs.minimum() == 32 and rs.maximum() == 8192 and rs.value() == 256,
              (res.value(), rs.minimum(), rs.maximum(), rs.value()))
        it = spin(d, "iterations"); its = slider(d, "iterationsSlider")
        check("Packing Iterations 1 and slider 1..10",
              it.value() == 1 and it.isEnabled() and its.minimum() == 1 and its.maximum() == 10 and its.value() == 1,
              (it.value(), its.minimum(), its.maximum(), its.value()))
        rs.setValue(512); QTest.qWait(40)
        check("Resolution slider updates field", res.value() == 512, res.value())
        res.setValue(256); QTest.qWait(40)
        check("Resolution field updates slider", rs.value() == 256, rs.value())
        check("Multiple Objects Pack Together default",
              radio(d, "packTogether").isChecked() and not radio(d, "packSeparate").isChecked())
        check("Stack Similar unchecked", not check_box(d, "stackSimilar").isChecked() and check_box(d, "stackSimilar").isEnabled())
        pre = combo(d, "preRotateMode")
        check("Shell Pre-Rotation Off and six choices",
              pre.currentText() == "Off" and pre.count() == 6 and
              [pre.itemText(i) for i in range(pre.count())] == ["Off", "Horizontal", "Vertical", "Align X to V", "Align Y to V", "Align Z to V"],
              [pre.itemText(i) for i in range(pre.count())])
        psc = combo(d, "preScaleMode")
        check("Shell Pre-Scaling Preserve 3D Ratios",
              psc.currentText() == "Preserve 3D Ratios" and psc.count() == 3, psc.currentText())
        check("Translate Shells checked", check_box(d, "translate").isChecked())
        rot = check_box(d, "rotate")
        step, rmin, rmax = field(d, "rotateStep"), field(d, "rotateMin"), field(d, "rotateMax")
        check("Rotate Shells unchecked, rotation controls disabled at defaults",
              not rot.isChecked() and abs(step.value() - 90.0) < 1e-6 and abs(rmin.value()) < 1e-6 and abs(rmax.value() - 360.0) < 1e-6
              and not step.isEnabled() and not rmin.isEnabled() and not rmax.isEnabled(),
              (rot.isChecked(), step.value(), rmin.value(), rmax.value()))
        rot.setChecked(True); QTest.qWait(50)
        check("Rotate Shells enables rotation controls", step.isEnabled() and rmin.isEnabled() and rmax.isEnabled())
        rot.setChecked(False); QTest.qWait(50)
        check("Rotate Shells off disables rotation controls", not step.isEnabled() and not rmin.isEnabled() and not rmax.isEnabled())
        tms = combo(d, "textureMapSize")
        check("Texture Map Size 1024", tms.currentText() == "1024" and tms.count() >= 9, tms.currentText())
        check("Padding Units Pixels default", radio(d, "paddingPixels").isChecked() and not radio(d, "paddingUv").isChecked())
        sp, tp = field(d, "shellPadding"), field(d, "tilePadding")
        check("Shell and Tile Padding 0.0000",
              abs(sp.value()) < 1e-9 and abs(tp.value()) < 1e-9 and sp.isEnabled() and tp.isEnabled())
        sd = combo(d, "tileAssignMode")
        check("Shell Distribution Distribute", sd.currentText() == "Distribute" and sd.count() == 2, sd.currentText())
        check("Tiles U and V default 1", spin(d, "tileU").value() == 1 and spin(d, "tileV").value() == 1)
        pr = combo(d, "packingRegion")
        check("Packing Region Full square", pr.currentText() == "Full square" and pr.count() == 10, (pr.currentText(), pr.count()))
        check("Region U/V fields disabled and 0,1",
              not field(d, "uMin").isEnabled() and not field(d, "uMax").isEnabled() and
              not field(d, "vMin").isEnabled() and not field(d, "vMax").isEnabled() and
              abs(field(d, "uMin").value()) < 1e-9 and abs(field(d, "uMax").value() - 1.0) < 1e-9 and
              abs(field(d, "vMin").value()) < 1e-9 and abs(field(d, "vMax").value() - 1.0) < 1e-9)
        pr.setCurrentIndex(pr.findText("Top half")); QTest.qWait(50)
        check("Top half preset fills fields and keeps them disabled",
              not field(d, "uMin").isEnabled() and abs(field(d, "vMin").value() - 0.5) < 1e-6 and abs(field(d, "vMax").value() - 1.0) < 1e-6,
              (field(d, "uMin").isEnabled(), field(d, "vMin").value(), field(d, "vMax").value()))
        pr.setCurrentIndex(pr.findText("Custom")); QTest.qWait(50)
        check("Custom region enables U/V fields",
              field(d, "uMin").isEnabled() and field(d, "uMax").isEnabled() and field(d, "vMin").isEnabled() and field(d, "vMax").isEnabled())
        sm = combo(d, "scaleMode")
        check("Scale Mode Uniform", sm.currentText() == "Uniform" and sm.count() == 3, sm.currentText())
        check("button labels",
              button(d, "primary").text() == "Layout UVs" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
        check("window size approximate", abs(d.width() - 567) <= 20 and abs(d.height() - 879) <= 40, (d.width(), d.height()))

        # Padding units convert pixels through Texture Map Size and Pack Together glues separate objects without overlap.
        cmds.polyPlane(name="objA", subdivisionsX=1, subdivisionsY=1)
        cmds.polyPlane(name="objB", subdivisionsX=1, subdivisionsY=1)
        cmds.select("objA", "objB", replace=True)
        QTest.qWait(100)
        pr.setCurrentIndex(pr.findText("Full square"))
        radio(d, "paddingPixels").setChecked(True)
        tms.setCurrentIndex(tms.findData(1024))
        sp.setValue(102.4); tp.setValue(20.48)
        radio(d, "packTogether").setChecked(True)
        button(d, "apply").click(); QTest.qWait(350)
        check("Pack Together Apply keeps window open", bool(dialogs()))
        a, b = bbox("objA"), bbox("objB")
        check("Pack Together separates selected objects without overlap", disjoint(a, b), (a, b))
        check("Pack Together keeps objects within tile margins",
              all(0.02 - 1e-4 <= v <= 0.98 + 1e-4 for v in a + b), (a, b))
        radio(d, "packSeparate").setChecked(True)
        sp.setValue(0.0); tp.setValue(0.0)
        button(d, "apply").click(); QTest.qWait(350)
        a, b = bbox("objA"), bbox("objB")
        check("Pack Separately overlaps selected objects in the same region",
              abs(a[0] - b[0]) < 1e-4 and abs(a[1] - b[1]) < 1e-4 and abs(a[2] - b[2]) < 1e-4 and abs(a[3] - b[3]) < 1e-4, (a, b))
        check("Pack Separately fills the tile", abs(a[0]) < 1e-3 and abs(a[1] - 1.0) < 1e-3 and abs(a[2]) < 1e-3 and abs(a[3] - 1.0) < 1e-3, a)
        radio(d, "packTogether").setChecked(True)

        # UV padding in UV units keeps its final spacing on two shells.
        cmds.select("layoutPlane", replace=True)
        QTest.qWait(250)
        radio(d, "paddingUv").setChecked(True)
        sp.setValue(0.1); tp.setValue(0.02)
        button(d, "apply").click(); QTest.qWait(350)
        us = sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2])
        check("UV shell padding reaches layout", abs(us[4] - us[3] - 0.1) < 1e-4, us)

        # Packing region Custom validates the ranges and then bounds every UV.
        pr.setCurrentIndex(pr.findText("Custom")); QTest.qWait(40)
        sp.setValue(0.0); tp.setValue(0.0)
        field(d, "uMin").setValue(0.9); field(d, "uMax").setValue(0.2)
        field(d, "vMin").setValue(0.3); field(d, "vMax").setValue(0.7)
        before_invalid = bbox("layoutPlane")
        seen_warning = []
        def close_warning():
            box = app.activeModalWidget()
            if box is not None:
                seen_warning.append(box.text() if hasattr(box, "text") else type(box).__name__)
                box.accept()
        QtCore.QTimer.singleShot(180, close_warning)
        button(d, "apply").click(); QTest.qWait(120)
        check("Custom packing region validates its U/V ranges", bool(seen_warning) and bbox("layoutPlane") == before_invalid,
              (seen_warning, before_invalid, bbox("layoutPlane")))
        field(d, "uMin").setValue(0.2); field(d, "uMax").setValue(0.8)
        field(d, "vMin").setValue(0.3); field(d, "vMax").setValue(0.7)
        button(d, "apply").click(); QTest.qWait(350)
        bb = bbox("layoutPlane")
        check("Custom packing region bounds the shells",
              bb[0] >= 0.2 - 1e-4 and bb[1] <= 0.8 + 1e-4 and bb[2] >= 0.3 - 1e-4 and bb[3] <= 0.7 + 1e-4, bb)
        saved = sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True))
        button(d, "close").click(); QTest.qWait(120)
        check("Close closes the window", not dialogs())
        settings = QtCore.QSettings()
        check("settings saved under options/u3dLayout",
              settings.contains("options/u3dLayout/packingRegion") and settings.contains("options/u3dLayout/shellPadding"))
        _, act = next(((mm, aa) for mm in app.allWidgets() if isinstance(mm, QtWidgets.QMenu)
                       for aa in mm.actions() if aa.text() == "Layout" and aa.shortcut().toString() == "Ctrl+L"))
        act.trigger(); QTest.qWait(350)
        check("plain Layout action reuses the saved options", sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)) == saved)

        # Theme propagation at runtime while the window stays open.
        d = open_layout()
        if d:
            def dominant(w):
                im = w.grab().toImage()
                counts = {}
                for y in range(0, im.height(), 4):
                    for x in range(0, im.width(), 4):
                        c = im.pixelColor(x, y)
                        key = (c.red(), c.green(), c.blue())
                        counts[key] = counts.get(key, 0) + 1
                return max(counts.items(), key=lambda kv: kv[1])[0]
            combo_tms = combo(d, "textureMapSize")
            before = dominant(combo_tms)
            box = next(w for w in app.allWidgets() if isinstance(w, QtWidgets.QComboBox) and w.objectName() == "themeBox")
            idx = box.findData("obsidian")
            check("theme box offers a dark theme", idx >= 0)
            box.setCurrentIndex(idx); box.activated.emit(idx); QTest.qWait(250)
            after = dominant(combo_tms)
            check("Layout window follows runtime theme change", before != after, (before, after))
            check("Layout window stays open through theme change", bool(dialogs()))
            idx = box.findData("classic")
            box.setCurrentIndex(idx); box.activated.emit(idx); QTest.qWait(250)
            check("Layout window restores Classic colours", dominant(combo_tms) == before)
            button(d, "close").click(); QTest.qWait(100)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    os._exit(0)

QtCore.QTimer.singleShot(1100, main)
''')
open(mel, "w").write('''polyPlane -n layoutProbe -sx 1 -sy 1;
select -r layoutProbe;
UVEditor;
python("exec(open('%s').read())");
''' % driver.replace("\\", "/"))
env = dict(os.environ, UV_LAYOUT_RESULT=result)
env["XDG_CONFIG_HOME"] = os.path.join(work, "config")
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
print("uv_layout_options: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
