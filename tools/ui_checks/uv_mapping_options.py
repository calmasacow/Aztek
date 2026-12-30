#!/usr/bin/env python3
"""UV mapping option windows regression check (issue #2102), driven through the built app's embedded Qt.

Usage: uv_mapping_options.py build/aztek

Opens each of the eight UV mapping options windows from the UV Editor's menu-bar option boxes and checks its
sections, labels, controls, defaults, states, button labels and wiring to the UV commands.
Exits 0 when all checks pass.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_uv_mapping_options_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")
open(driver, "w").write(r'''
from PySide6 import QtWidgets, QtCore
from PySide6.QtTest import QTest
import aztek.cmds as cmds, aztek.mel as mel, os, traceback

RESULT = os.environ["UV_OPTIONS_RESULT"]
SHOTS = os.environ.get("UV_OPTIONS_SHOTS", "")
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
        win = next(w for w in app.topLevelWidgets()
                   if w.windowTitle() == "UV Editor" and w.isVisible())
        def top_menu(name):
            for mb in win.findChildren(QtWidgets.QMenuBar):
                for act in mb.actions():
                    if act.text().replace("&", "") == name and act.menu():
                        m = act.menu()
                        keep.extend([mb, act, m])
                        return m
            return None
        def find_option_action(menu_name, label):
            m = top_menu(menu_name)
            if m is None:
                return None, None
            m.aboutToShow.emit()
            for a in m.actions():
                if a.text().replace("&", "") == label:
                    keep.append(a)
                    return m, a
            return m, None
        def open_option(menu_name, label, kind):
            m, a = find_option_action(menu_name, label)
            if m is None or a is None:
                check("menu action %s > %s exists" % (menu_name, label), False)
                return None
            m.popup(QtCore.QPoint(120, 120))
            QTest.qWait(120)
            r = m.actionGeometry(a)
            pt = QtCore.QPoint(r.right() - 17, r.center().y())
            QTest.mouseClick(m, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, pt)
            QTest.qWait(220)
            if m.isVisible():
                m.close()
            d = next((w for w in app.topLevelWidgets()
                      if w.isVisible() and w.property("uvMappingOptionKind") == kind), None)
            if d is not None:
                keep.append(d)
            check("option box opens %s window" % kind, d is not None)
            return d

        def sections(d):
            return [w.text() for w in d.findChildren(QtWidgets.QLabel, "uvOptionSectionHeader")]

        def labels(d):
            return [w.text() for w in d.findChildren(QtWidgets.QLabel)]

        def radio(d, name):
            w = d.findChild(QtWidgets.QRadioButton, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def check_box(d, name):
            w = d.findChild(QtWidgets.QCheckBox, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def field(d, name):
            w = d.findChild(QtWidgets.QDoubleSpinBox, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def text(d, name):
            w = d.findChild(QtWidgets.QLineEdit, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def combo(d, name):
            w = d.findChild(QtWidgets.QComboBox, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def slider(d, name):
            w = d.findChild(QtWidgets.QSlider, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def button(d, name):
            w = d.findChild(QtWidgets.QPushButton, "uvOpt_%s_%s" % (kind, name)); keep.append(w); return w
        def dialogs_visible(kind):
            return [w for w in app.topLevelWidgets() if w.isVisible() and w.property("uvMappingOptionKind") == kind]
        def count_nodes(ty):
            return len(cmds.ls(type=ty) or [])
        def snapshot(d, kind):
            if SHOTS:
                QTest.qWait(80)
                d.grab().save(os.path.join(SHOTS, kind + ".png"))
        def has_menus(d):
            for mb in d.findChildren(QtWidgets.QMenuBar):
                acts = [a.text().replace("&", "") for a in mb.actions()]
                if acts == ["Edit", "Help"]:
                    for a in mb.actions():
                        g = mb.actionGeometry(a)
                        if not g.isValid() or g.width() <= 0:
                            return False
                    return True
            return False

        cmds.polyCube(name="probeCube")
        cmds.select("probeCube", replace=True)
        QTest.qWait(150)

        # Fresh preferences: direct Camera-based mapping must use the active view camera, matching the option window.
        def uv_of(mesh):
            r = cmds.polyEditUV(mesh + ".map[*]", query=True)
            return [round(x, 5) for x in (r or [])]

        mel.eval("lookThru front;")
        QTest.qWait(150)
        check("active view looks through front", str(mel.eval("lookThru")).strip() == "front", mel.eval("lookThru"))
        cmds.polyCube(name="camDirect")
        cmds.select("camDirect.f[*]", replace=True)
        QTest.qWait(100)
        mel.eval("UVCameraBasedProjection;")
        QTest.qWait(220)
        direct_uvs = uv_of("camDirect")
        check("fresh direct camera projection has UVs", len(direct_uvs) > 0, len(direct_uvs))
        cmds.polyCube(name="camPersp")
        cmds.polyProjection("camPersp.f[*]", type="planar", md="c", cam="persp")
        check("front view UVs differ from persp", direct_uvs != uv_of("camPersp"))
        kind = "camera"
        d = open_option("Create", "Camera-based", kind)
        if d:
            cmds.polyCube(name="camOption")
            cmds.select("camOption.f[*]", replace=True)
            QTest.qWait(100)
            button(d, "primary").click()
            QTest.qWait(350)
            check("fresh direct and option-window camera projections match on the same faces",
                  direct_uvs == uv_of("camOption"), (direct_uvs, uv_of("camOption")))
        mel.eval("lookThru persp;")
        mel.eval("selectMode -object;")
        cmds.select("probeCube", replace=True)
        QTest.qWait(120)

        # 1. Automatic Mapping
        kind = "auto"
        d = open_option("Create", "Automatic", kind)
        if d:
            check("auto title", d.windowTitle() == "Automatic Mapping Options", d.windowTitle())
            check("auto menus", has_menus(d))
            check("auto sections", sections(d) == ["Mapping Settings", "Projection", "Layout", "Shell Spacing", "UV Set"], sections(d))
            labs = labels(d)
            for t in ["Planes:", "Optimize for:", "Projection object:", "Shell layout:", "Scale mode:",
                      "Shell stacking:", "Spacing presets:", "Percentage space:", "UV set name:"]:
                check("auto label " + t, t in labs, labs)
            planes = combo(d, "planes")
            check("auto planes default 6", planes.currentText() == "6", planes.currentText())
            check("auto less/fewer default Fewer pieces",
                  not radio(d, "optimizeLess").isChecked() and radio(d, "optimizeFewer").isChecked())
            insert = check_box(d, "insertBefore")
            check("auto insert before deformers checked", insert.isChecked() and insert.isEnabled())
            load = check_box(d, "loadProjection")
            obj = text(d, "projectionObject")
            both = check_box(d, "projectBoth")
            load_btn = d.findChild(QtWidgets.QPushButton, "uvOpt_auto_loadSelected"); keep.append(load_btn)
            check("auto projection controls default unchecked/disabled",
                  not load.isChecked() and load.isEnabled() and not obj.isEnabled() and not both.isEnabled() and not load_btn.isEnabled())
            load.setChecked(True); QTest.qWait(60)
            check("auto Load projection enables object/project both/Load Selected",
                  obj.isEnabled() and both.isEnabled() and load_btn.isEnabled())
            load.setChecked(False); QTest.qWait(60)
            check("auto Shell layout Into square", combo(d, "shellLayout").currentText() == "Into square")
            check("auto Scale mode Uniform", not radio(d, "scaleNone").isChecked() and radio(d, "scaleUniform").isChecked()
                  and not radio(d, "scaleStretch").isChecked())
            check("auto Shell stacking Bounding box", radio(d, "stackBox").isChecked() and not radio(d, "stackShape").isChecked())
            check("auto Spacing presets 512 Map", combo(d, "spacingPreset").currentText() == "512 Map")
            pf = field(d, "percentageSpace"); ps = slider(d, "percentageSlider")
            check("auto Percentage space 0.2000 and slider range 0..5",
                  abs(pf.value() - 0.2) < 1e-6 and ps.minimum() == 0 and ps.maximum() == 500 and ps.value() == 20,
                  (pf.value(), ps.minimum(), ps.maximum(), ps.value()))
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check("auto Create new UV set unchecked and name disabled uvSet1",
                  not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet1")
            create.setChecked(True); QTest.qWait(50)
            check("auto Create new UV set enables name field", uname.isEnabled())
            uname.setText("autoNew")
            check("auto button labels",
                  button(d, "primary").text() == "Project" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("auto size approximate", abs(d.width() - 685) <= 20 and abs(d.height() - 688) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = set(cmds.polyUVSet("probeCube", q=True, allUVSets=True) or [])
            button(d, "apply").click(); QTest.qWait(350)
            after = set(cmds.polyUVSet("probeCube", q=True, allUVSets=True) or [])
            check("auto Apply keeps window open", bool(dialogs_visible(kind)))
            check("auto Apply creates chosen UV set", "autoNew" in after and "autoNew" not in before, (before, after))
            button(d, "close").click(); QTest.qWait(120)
            check("auto Close closes window", not dialogs_visible(kind))

        # 2. Create UVs Based On Camera
        kind = "camera"
        cmds.select("probeCube", replace=True)
        d = open_option("Create", "Camera-based", kind)
        if d:
            check("camera title", d.windowTitle() == "Camera-Based UV Options", d.windowTitle())
            check("camera menus", has_menus(d))
            check("camera sections", sections(d) == ["Settings"], sections(d))
            check("camera labels", "UV Set name:" in labels(d), labels(d))
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check("camera Create new UV Set unchecked and name disabled uvSet1",
                  not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet1")
            check("camera button labels",
                  button(d, "primary").text() == "Apply and Close" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("camera size approximate", abs(d.width() - 547) <= 20 and abs(d.height() - 352) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = count_nodes("polyPlanarProj")
            button(d, "primary").click(); QTest.qWait(350)
            after = count_nodes("polyPlanarProj")
            check("camera Apply and Close applies and closes", not dialogs_visible(kind) and after > before, (before, after))

        # 3. Contour Stretch Mapping
        kind = "contour"
        cmds.select("probeCube.f[*]", replace=True)
        d = open_option("Create", "Contour Stretch", kind)
        if d:
            check("contour title", d.windowTitle() == "Contour Stretch Projection Options", d.windowTitle())
            check("contour menus", has_menus(d))
            check("contour sections", sections(d) == ["Projection Manipulator", "UV Set"], sections(d))
            labs = labels(d)
            for t in ["Method:", "Smoothness 0:", "Smoothness 1:", "Smoothness 2:", "Smoothness 3:",
                      "Offset 0:", "Offset 1:", "Offset 2:", "Offset 3:", "UV Set name:"]:
                check("contour label " + t, t in labs, labs)
            check("contour Method Walk Contours", radio(d, "methodWalk").isChecked() and not radio(d, "methodNurbs").isChecked())
            check("contour fields 0.0000", all(abs(field(d, "smoothness%d" % i).value()) < 1e-9 and
                                               abs(field(d, "offset%d" % i).value()) < 1e-9 for i in range(4)))
            check("contour checkboxes", not check_box(d, "userCorners").isChecked() and check_box(d, "insertBefore").isChecked())
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check("contour UV set default", not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet1")
            check("contour button labels",
                  button(d, "primary").text() == "Project" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("contour size approximate", abs(d.width() - 624) <= 20 and abs(d.height() - 464) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = count_nodes("polyContourProj")
            button(d, "apply").click(); QTest.qWait(350)
            check("contour Apply keeps open and runs", bool(dialogs_visible(kind)) and count_nodes("polyContourProj") > before)
            button(d, "close").click(); QTest.qWait(120)
            check("contour Close closes window", not dialogs_visible(kind))

        # 4. Normal Based Projection
        kind = "normal"
        cmds.select("probeCube.f[*]", replace=True)
        d = open_option("Create", "Normal-based", kind)
        if d:
            check("normal title", d.windowTitle() == "Normal-Based Projection Options", d.windowTitle())
            check("normal menus", has_menus(d))
            check("normal sections", sections(d) == ["Settings", "UV Set"], sections(d))
            desc = d.findChild(QtWidgets.QLabel, "uvOpt_normal_description")
            check("normal description", desc is not None and "Creates a planar projection based on the average" in desc.text()
                  and "Avoid backface selections for best results" in desc.text(), desc.text() if desc else None)
            check("normal labels", "UV Set name:" in labels(d), labels(d))
            check("normal checkboxes", check_box(d, "keepRatio").isChecked() and check_box(d, "insertBefore").isChecked())
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check("normal UV set default uvSet disabled", not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet")
            check("normal button labels",
                  button(d, "primary").text() == "Apply and Close" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("normal size approximate", abs(d.width() - 545) <= 20 and abs(d.height() - 348) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = count_nodes("polyPlanarProj")
            button(d, "primary").click(); QTest.qWait(350)
            check("normal Apply and Close applies and closes", not dialogs_visible(kind) and count_nodes("polyPlanarProj") > before)

        # 5 & 7. Cylindrical and Spherical Mapping
        for kind, label, title, node_ty, w, h in [
            ("cylindrical", "Cylindrical", "Cylindrical Projection Options", "polyCylProj", 551, 345),
            ("spherical", "Spherical", "Spherical Projection Options", "polySphProj", 542, 347)]:
            cmds.select("probeCube.f[*]", replace=True)
            d = open_option("Create", label, kind)
            if not d:
                continue
            check(kind + " title", d.windowTitle() == title, d.windowTitle())
            check(kind + " menus", has_menus(d))
            check(kind + " sections", sections(d) == ["Projection Manipulator", "UV Set"], sections(d))
            check(kind + " labels", "UV Set name:" in labels(d), labels(d))
            check(kind + " insert before deformers checked", check_box(d, "insertBefore").isChecked())
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check(kind + " UV set default", not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet1")
            check(kind + " button labels",
                  button(d, "primary").text() == "Project" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check(kind + " size approximate", abs(d.width() - w) <= 20 and abs(d.height() - h) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = count_nodes(node_ty)
            button(d, "apply").click(); QTest.qWait(350)
            check(kind + " Apply keeps open and runs", bool(dialogs_visible(kind)) and count_nodes(node_ty) > before)
            button(d, "close").click(); QTest.qWait(120)
            check(kind + " Close closes window", not dialogs_visible(kind))

        # 6. Planar Mapping
        kind = "planar"
        cmds.select("probeCube.f[*]", replace=True)
        d = open_option("Create", "Planar", kind)
        if d:
            check("planar title", d.windowTitle() == "Planar Projection Options", d.windowTitle())
            check("planar menus", has_menus(d))
            check("planar sections", sections(d) == ["Projection Manipulator", "UV Set"], sections(d))
            labs = labels(d)
            for t in ["Fit projection to:", "Project from:", "UV Set name:"]:
                check("planar label " + t, t in labs, labs)
            check("planar Fit projection to Bounding box default",
                  not radio(d, "fitBestPlane").isChecked() and radio(d, "fitBoundingBox").isChecked())
            check("planar Project from X axis default",
                  radio(d, "dirX").isChecked() and not radio(d, "dirY").isChecked() and
                  not radio(d, "dirZ").isChecked() and not radio(d, "dirCamera").isChecked())
            check("planar checkboxes", not check_box(d, "keepRatio").isChecked() and check_box(d, "insertBefore").isChecked())
            create = check_box(d, "createNew"); uname = text(d, "uvSetName")
            check("planar UV set default", not create.isChecked() and not uname.isEnabled() and uname.text() == "uvSet1")
            check("planar button labels",
                  button(d, "primary").text() == "Project" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("planar size approximate", abs(d.width() - 545) <= 20 and abs(d.height() - 397) <= 40, (d.width(), d.height()))
            radio(d, "fitBestPlane").click(); QTest.qWait(60)
            check("planar Best plane disables Project from", not radio(d, "dirX").isEnabled() and not radio(d, "dirCamera").isEnabled())
            radio(d, "fitBoundingBox").click(); QTest.qWait(60)
            check("planar Bounding box re-enables Project from", radio(d, "dirX").isEnabled() and radio(d, "dirCamera").isEnabled())
            snapshot(d, kind)
            before = count_nodes("polyPlanarProj")
            button(d, "primary").click(); QTest.qWait(350)
            check("planar Apply and Close applies and closes", not dialogs_visible(kind) and count_nodes("polyPlanarProj") > before)

        # 8. Auto Seams
        kind = "autoseam"
        cmds.select("probeCube.f[*]", replace=True)
        d = open_option("Cut/Sew", "Auto Seams", kind)
        if d:
            check("autoseam title", d.windowTitle() == "Auto Seam Options", d.windowTitle())
            check("autoseam menus", has_menus(d))
            check("autoseam sections", sections(d) == ["Settings", "Auto Seams Settings"], sections(d))
            labs = labels(d)
            for t in ["Seams:", "Method:", "Shell Splitting Tolerance:", "Connect Holes:"]:
                check("autoseam label " + t, t in labs, labs)
            check("autoseam Fix non-manifold unchecked", not check_box(d, "fixNonManifold").isChecked())
            check("autoseam Seams Cut default", radio(d, "seamsCut").isChecked() and not radio(d, "seamsSelect").isChecked())
            check("autoseam Method Automatic default", radio(d, "methodAutomatic").isChecked() and not radio(d, "methodHardEdges").isChecked())
            tf = field(d, "splitShells"); ts = slider(d, "splitShellsSlider")
            check("autoseam tolerance 0.0000 slider 0..1",
                  abs(tf.value()) < 1e-9 and ts.minimum() == 0 and ts.maximum() == 10000 and ts.value() == 0,
                  (tf.value(), ts.minimum(), ts.maximum(), ts.value()))
            check("autoseam Connect Holes checked", check_box(d, "connectHoles").isChecked())
            check("autoseam button labels",
                  button(d, "primary").text() == "Auto Seams" and button(d, "apply").text() == "Apply" and button(d, "close").text() == "Close")
            check("autoseam size approximate", abs(d.width() - 547) <= 20 and abs(d.height() - 346) <= 40, (d.width(), d.height()))
            snapshot(d, kind)
            before = count_nodes("polyMapCut")
            button(d, "apply").click(); QTest.qWait(350)
            check("autoseam Apply keeps open and runs", bool(dialogs_visible(kind)) and count_nodes("polyMapCut") > before,
                  (count_nodes("polyMapCut"), before))
            button(d, "close").click(); QTest.qWait(120)
            check("autoseam Close closes window", not dialogs_visible(kind))

        # The runtime names shared by shelves, menus and the UV Toolkit: every projection runs the central command and
        # every matching Options name opens the central option window.
        cmds.polyCube(name="runtimeCube")
        cmds.select("runtimeCube.f[*]", replace=True)
        QTest.qWait(150)
        for base, kind, node_ty in [
            ("UVPlanarProjection", "planar", "polyPlanarProj"),
            ("UVAutomaticProjection", "auto", "polyAutoProj"),
            ("UVCylindricProjection", "cylindrical", "polyCylProj"),
            ("UVSphericalProjection", "spherical", "polySphProj"),
            ("UVCameraBasedProjection", "camera", "polyPlanarProj"),
            ("UVNormalBasedProjection", "normal", "polyPlanarProj"),
            ("UVContourStretchProjection", "contour", "polyContourProj")]:
            check("runtime name exists " + base, bool(mel.eval("exists " + base)))
            check("runtime option name exists " + base + "Options", bool(mel.eval("exists " + base + "Options")))
            before = count_nodes(node_ty)
            mel.eval(base + ";")
            QTest.qWait(220)
            check("runtime " + base + " runs central command", count_nodes(node_ty) > before,
                  (before, count_nodes(node_ty)))
            mel.eval(base + "Options;")
            QTest.qWait(220)
            d = next((w for w in app.topLevelWidgets()
                      if w.isVisible() and w.property("uvMappingOptionKind") == kind), None)
            check("runtime " + base + "Options opens central window", d is not None)
            if d is not None:
                keep.append(d)
                d.close()
                QTest.qWait(100)

        # Theme Editor preview with Classic saved: the open options' custom controls must follow the preview and
        # restore when the preview is cancelled.
        kind = "auto"
        cmds.select("probeCube.f[*]", replace=True)
        d = open_option("Create", "Automatic", "auto")
        if d:
            def pixel(w, fx, fy):
                im = w.grab().toImage()
                x = max(0, min(im.width() - 1, int(im.width() * fx)))
                y = max(0, min(im.height() - 1, int(im.height() * fy)))
                c = im.pixelColor(x, y)
                return (c.red(), c.green(), c.blue())

            def dominant(w):
                im = w.grab().toImage()
                counts = {}
                for y in range(0, im.height(), 4):
                    for x in range(0, im.width(), 4):
                        c = im.pixelColor(x, y)
                        key = (c.red(), c.green(), c.blue())
                        counts[key] = counts.get(key, 0) + 1
                return max(counts.items(), key=lambda kv: kv[1])[0]

            chk = check_box(d, "insertBefore")
            cmb = combo(d, "planes")
            def option_look():
                return (pixel(chk, 0.04, 0.5), dominant(cmb))
            classic_pixels = option_look()
            theme_box = next(w for w in app.allWidgets()
                             if isinstance(w, QtWidgets.QComboBox) and w.objectName() == "themeBox")
            editor_index = theme_box.findData("#editor")
            theme_box.setCurrentIndex(editor_index)
            theme_box.activated.emit(editor_index)
            QTest.qWait(200)
            editor = next((w for w in app.topLevelWidgets()
                           if w.isVisible() and w.windowTitle() == "Theme Editor"), None)
            check("theme editor opens for UV options preview", editor is not None)
            if editor:
                themes = editor.findChild(QtWidgets.QListWidget)
                row = next((i for i in range(themes.count()) if themes.item(i).text().startswith("Macintosh")), -1)
                check("Macintosh listed in theme editor", row >= 0)
                if row >= 0:
                    themes.setCurrentRow(row); QTest.qWait(350)
                    preview = option_look()
                    check("UV options controls follow theme preview", preview != classic_pixels, (classic_pixels, preview))
                    close = next((b for b in editor.findChildren(QtWidgets.QPushButton) if b.text() == "Close"), None)
                    if close:
                        QTest.mouseClick(close, QtCore.Qt.LeftButton)
                    else:
                        editor.close()
                    QTest.qWait(350)
                    check("UV options controls restore after preview cancel", option_look() == classic_pixels,
                          (classic_pixels, option_look()))
                    check("Classic saved theme remains after preview cancel", theme_box.currentData() == "classic", theme_box.currentData())
            button(d, "close").click(); QTest.qWait(120)
            check("auto Close closes window after theme preview", not dialogs_visible("auto"))
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    os._exit(0)

QtCore.QTimer.singleShot(900, main)
''')
open(mel, "w").write('''polyCube -n probeCube;
select -r probeCube;
UVEditor;
python("exec(open('%s').read())");
''' % driver.replace("\\", "/"))
env = dict(os.environ, UV_OPTIONS_RESULT=result)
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
print("uv_mapping_options: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
