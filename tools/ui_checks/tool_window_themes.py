#!/usr/bin/env python3
"""Check every listed tool window follows the active Aztek theme at runtime (#2104).

Usage: tool_window_themes.py build/aztek [shots dir]

Opens the Graph Editor, Dope Sheet, Trax Editor, UV Editor, Script Editor, Node Editor, Hypergraph Hierarchy and
Connections, UberShade, Humanoid IK, Render View, Tool Settings / UV Toolkit soft falloff, Modeling Toolkit and the
Channel Box / Layer Editor while switching through Classic, Macintosh, Brinsmead and Kovacs (and back to Classic).
Samples the custom-painted areas and theme palette, checks readability contrast and that text controls are not
clipped, and verifies view/preset wiring is intact.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
SHOTS = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[2] else None
if SHOTS:
    os.makedirs(SHOTS, exist_ok=True)

work = tempfile.mkdtemp(prefix="aztek_tool_window_themes_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")

DRIVER = r'''
import os, traceback, collections
import maya.cmds as cmds
import maya.mel as mel
from PySide6 import QtCore, QtGui, QtWidgets, QtTest

RESULT = os.environ["TOOL_THEME_RESULT"]
SHOTS = os.environ.get("TOOL_THEME_SHOTS", "")

def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")

failures = []
def check(what, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(what)
    return ok

def finish():
    log("DONE " + ("PASS" if not failures else "FAIL"))
    os._exit(0 if not failures else 1)

def lin(v):
    x = v / 255.0
    return x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4

def lum(c):
    return 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])

def contrast(a, b):
    la, lb = lum(a), lum(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)

def rgb(qc):
    return (qc.red(), qc.green(), qc.blue())

def grab_pixel(w, fx=0.5, fy=0.5):
    im = w.grab().toImage()
    x = max(0, min(im.width() - 1, int(im.width() * fx)))
    y = max(0, min(im.height() - 1, int(im.height() * fy)))
    return rgb(im.pixelColor(x, y))

def dominant(w, step=6):
    im = w.grab().toImage()
    counts = collections.Counter()
    for y in range(0, im.height(), step):
        for x in range(0, im.width(), step):
            counts[rgb(im.pixelColor(x, y))] += 1
    return counts.most_common(1)[0][0]

def find_widget(owner, name):
    ws = [w for w in owner.findChildren(QtWidgets.QWidget, name) if w.isVisible()]
    return ws[0] if ws else None

def main():
    app = QtWidgets.QApplication.instance()
    main_window = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")
    box = next(w for w in app.allWidgets() if isinstance(w, QtWidgets.QComboBox) and w.objectName() == "themeBox")
    if not box:
        check("theme box present", False)
        return finish()

    # Scene with animation and a material so every window paints actual content.
    cmds.file(new=True, force=True)
    cmds.polyCube(name="themeCube")
    for attr, vals in (("translateX", (0, 10)), ("translateY", (2, 6))):
        cmds.setKeyframe("themeCube." + attr, time=1, value=vals[0])
        cmds.setKeyframe("themeCube." + attr, time=11, value=vals[1])
    cmds.select("themeCube")
    try:
        cmds.sets(renderable=True, noSurfaceShader=True, empty=True, name="themeSG")
        cmds.shadingNode("lambert", asShader=True, name="themeMat")
        cmds.connectAttr("themeMat.outColor", "themeSG.surfaceShader", force=True)
        cmds.sets("themeCube", edit=True, forceElement="themeSG")
    except Exception:
        pass
    try:
        cmds.character("themeCube.translateX", "themeCube.translateY", name="themeHero")
        cmds.clip("themeHero", name="themeWalk", startTime=1, endTime=11)
    except Exception:
        pass

    commands = [
        ("Graph Editor", "GraphEditor", "GraphEditor;"),
        ("Dope Sheet", "DopeSheetEditor", "DopeSheetEditor;"),
        ("Trax Editor", "TraxEditor", "TraxEditor;"),
        ("UV Editor", "TextureViewWindow", "TextureViewWindow;"),
        ("Script Editor", "ScriptEditor", "ScriptEditor;"),
        ("Node Editor", "NodeEditorWindow", "NodeEditorWindow;"),
        ("Hypergraph Hierarchy", "HypergraphHierarchyWindow", "HypergraphHierarchyWindow;"),
        ("Hypergraph Connections", "HypergraphDGWindow", "HypergraphDGWindow;"),
        ("UberShade", "HypershadeWindow", "HypershadeWindow;"),
        ("Humanoid IK", "HumanIK", "HumanIK;"),
        ("Render View", "RenderViewWindow", "RenderViewWindow;"),
        ("Modeling Toolkit", "ModelingToolkitWindow", "ModelingToolkitWindow;"),
    ]
    for title, cmd, melcmd in commands:
        try:
            mel.eval(melcmd)
        except Exception as e:
            check("open " + title, False, str(e))
        QtTest.QTest.qWait(120)
    # Raise the docked panels so their rows and custom widgets are visible/current.
    for dock_name in ("humanIKDock", "modelingToolkitDock", "toolDock", "channelDock"):
        d = main_window.findChild(QtWidgets.QDockWidget, dock_name)
        if d is not None:
            d.show()
            getattr(d, "raise")()
    QtTest.QTest.qWait(900)

    def window(title):
        for w in app.topLevelWidgets():
            if w.isVisible() and w.windowTitle() == title:
                return w
        return None

    win_map = {}
    for title, _, _ in commands:
        w = window(title)
        if w is not None:
            win_map[title] = w
    # Humanoid IK and Modeling Toolkit are docks inside the main window.
    for title, dock_name in (("Humanoid IK", "humanIKDock"), ("Modeling Toolkit", "modelingToolkitDock")):
        d = main_window.findChild(QtWidgets.QDockWidget, dock_name)
        if d is not None:
            win_map[title] = d
    for title in ("Graph Editor", "Dope Sheet", "Trax Editor", "UV Editor", "Script Editor", "Node Editor",
                  "Hypergraph Hierarchy", "Hypergraph Connections", "UberShade", "Humanoid IK", "Render View",
                  "Modeling Toolkit"):
        check("window open: " + title, title in win_map and win_map[title].isVisible())

    # Locate the custom-painted widgets.
    graph_win = win_map.get("Graph Editor")
    dope_win = win_map.get("Dope Sheet")
    trax_win = win_map.get("Trax Editor")
    uv_win = win_map.get("UV Editor")
    script_win = win_map.get("Script Editor")
    node_win = win_map.get("Node Editor")
    hyp_win = win_map.get("UberShade")
    hik_dock = win_map.get("Humanoid IK")
    rv_win = win_map.get("Render View")
    mtk_dock = win_map.get("Modeling Toolkit")
    hg_win = win_map.get("Hypergraph Hierarchy")

    graph_canvas = find_widget(graph_win, "graphCanvas") if graph_win else None
    graph_outliner = find_widget(graph_win, "graphChannelList") if graph_win else None
    dope_canvas = find_widget(dope_win, "dopeCanvas") if dope_win else None
    dope_outliner = find_widget(dope_win, "dopeOutliner") if dope_win else None
    trax_canvas = find_widget(trax_win, "traxCanvas") if trax_win else None
    trax_ruler = find_widget(trax_win, "traxRuler") if trax_win else None
    uv_canvas = find_widget(uv_win, "uvCanvas") if uv_win else None
    uv_toolkit = find_widget(uv_win, "uvToolkit") if uv_win else None
    node_editors = [w for w in app.allWidgets() if w.objectName() == "nodeEditor" and w.isVisible()]
    node_editor = node_editors[0] if node_editors else None
    hierarchy = find_widget(hg_win, "hierarchyGraph") if hg_win else None
    material_viewer = find_widget(hyp_win, "materialViewer") if hyp_win else None
    hik_figure = find_widget(hik_dock, "hikFigure") if hik_dock else None
    image_view = find_widget(rv_win, "renderImage") if rv_win else None
    script_history = find_widget(script_win, "scriptHistory") if script_win else None
    script_input = find_widget(script_win, "scriptInput") if script_win else None
    completion = script_win.findChild(QtWidgets.QWidget, "scriptCompletion") if script_win else None

    # Expand UV Toolkit > Selection > Soft Selection so the shared FalloffCurve is visible.
    uv_curve = None
    if uv_toolkit:
        def expand(head):
            heads = [b for b in uv_toolkit.findChildren(QtWidgets.QToolButton) if b.property("uvFold") and b.text() == head]
            if heads and not heads[0].isChecked():
                heads[0].click()
                QtTest.QTest.qWait(100)
        expand("Selection"); expand("Soft Selection")
        uv_curve = find_widget(uv_toolkit, "uvTkSoftCurve")

    channel_dock = main_window.findChild(QtWidgets.QDockWidget, "channelDock")
    if channel_dock:
        # Show the Display layer tab so its V/P/T and colour buttons are laid out and visible.
        all_tabs = channel_dock.findChildren(QtWidgets.QTabWidget)
        tabs = [t for t in all_tabs if t.count() >= 2 and t.tabText(0) == "Display"]
        if tabs:
            tabs[0].setCurrentIndex(0)
            try:
                cmds.createDisplayLayer("themeCube", name="themeLayer")
            except Exception:
                pass
            QtTest.QTest.qWait(500)
            app.processEvents()

    def layer_button_now():
        if not channel_dock:
            return None
        bs = [b for b in channel_dock.findChildren(QtWidgets.QToolButton) if b.property("layerToggle") and b.isVisible()]
        return bs[0] if bs else None

    def channel_node_now():
        if not channel_dock:
            return None
        ws = [w for w in channel_dock.findChildren(QtWidgets.QLabel, "channelNode") if w.isVisible()]
        return ws[0] if ws else None

    layer_button = layer_button_now()
    channel_node = channel_node_now()
    mtk_button = None
    if mtk_dock:
        for b in mtk_dock.findChildren(QtWidgets.QPushButton):
            if b.property("mtkToolButton") and b.text() == "Quad Draw":
                mtk_button = b
                break
        if mtk_button:
            mtk_button.click()
            QtTest.QTest.qWait(200)

    widgets = {
        "graphCanvas": graph_canvas, "graphOutliner": graph_outliner,
        "dopeCanvas": dope_canvas, "dopeOutliner": dope_outliner,
        "traxCanvas": trax_canvas, "traxRuler": trax_ruler, "uvCanvas": uv_canvas, "uvToolkit": uv_toolkit,
        "nodeEditor": node_editor, "hierarchyGraph": hierarchy, "materialViewer": material_viewer,
        "hikFigure": hik_figure, "imageView": image_view,
        "scriptHistory": script_history, "scriptInput": script_input, "uvFalloffCurve": uv_curve,
    }
    if channel_node is not None:
        widgets["channelNode"] = channel_node
    check("Display Layer Editor buttons present", layer_button is not None)
    for name, w in widgets.items():
        check("custom widget present: " + name, w is not None)

    def sample_widget(name, w):
        if w is None:
            return None
        if name in ("graphCanvas", "dopeCanvas", "traxCanvas", "uvCanvas", "nodeEditor", "hierarchyGraph",
                    "materialViewer", "imageView", "uvFalloffCurve", "graphOutliner", "dopeOutliner"):
            return dominant(w)
        if name == "traxRuler":
            return grab_pixel(w, 0.5, 0.5)
        if name == "uvToolkit":
            return grab_pixel(w, 0.02, 0.02)
        if name == "hikFigure":
            return grab_pixel(w, 0.03, 0.03)
        if name in ("scriptHistory", "scriptInput"):
            return dominant(w)
        if name == "channelNode":
            return grab_pixel(w, 0.92, 0.15)
        return grab_pixel(w, 0.5, 0.5)

    def switch_theme(theme_id):
        idx = box.findData(theme_id)
        if idx < 0:
            check("theme available: " + theme_id, False)
            return False
        box.setCurrentIndex(idx)
        box.activated.emit(idx)
        QtTest.QTest.qWait(350)
        return box.currentData() == theme_id

    expected = {
        "classic": {"window": (68, 68, 68), "base": (43, 43, 43), "text": (200, 200, 200), "hi": (82, 133, 166), "hitext": (255, 255, 255)},
        "macos": {"window": (236, 236, 236), "base": (255, 255, 255), "text": (29, 29, 31), "hi": (0, 122, 255), "hitext": (255, 255, 255)},
        "obsidian": {"window": (8, 8, 8), "base": (5, 5, 5), "text": (214, 214, 214), "hi": (0, 229, 255), "hitext": (0, 0, 0)},
        "midnight": {"window": (17, 24, 50), "base": (11, 16, 33), "text": (207, 210, 221), "hi": (242, 193, 78), "hitext": (20, 26, 51)},
    }
    # Theme token checks use the palette the application applied.
    def app_palette_rgb(theme_id):
        p = app.palette()
        return {
            "window": rgb(p.color(QtGui.QPalette.Window)),
            "base": rgb(p.color(QtGui.QPalette.Base)),
            "text": rgb(p.color(QtGui.QPalette.Text)),
            "hi": rgb(p.color(QtGui.QPalette.Highlight)),
            "hitext": rgb(p.color(QtGui.QPalette.HighlightedText)),
        }

    def near(a, b, tol=3):
        return a is not None and b is not None and max(abs(a[i] - b[i]) for i in range(3)) <= tol

    samples = {}
    final_classic = {}
    record_theme = {}
    # Make the completion popup visible once for sampling its own painting.
    if completion is not None:
        completion.resize(240, 160)
    for theme_pass, theme_id in enumerate(("classic", "macos", "obsidian", "midnight", "classic")):
        ok = switch_theme(theme_id)
        check("switch to " + theme_id, ok)
        if not ok:
            continue
        pal = app_palette_rgb(theme_id)
        exp = expected[theme_id]
        for role, want in exp.items():
            check(f"{theme_id} palette {role} follows the theme", near(pal[role], want, 4), (pal[role], want))
        check(f"{theme_id} text contrast readable",
              contrast(pal["text"], pal["base"]) >= 4.0 and contrast(pal["window"], exp["text"]) >= 3.0
              and contrast(exp["hitext"], exp["hi"]) >= 3.0,
              (contrast(pal["text"], pal["base"]), contrast(pal["window"], exp["text"]), contrast(exp["hitext"], exp["hi"])))
        current = {}
        if completion is not None:
            completion.show()
            QtTest.QTest.qWait(60)
            current["completion"] = dominant(completion)
            completion.hide()
        lb = layer_button_now()
        if lb is not None:
            current["layerButton"] = grab_pixel(lb, 0.15, 0.15)
        if mtk_button is not None:
            try:
                current["mtkToolButton"] = grab_pixel(mtk_button, 0.06, 0.12)
            except RuntimeError:
                pass
        for name, w in widgets.items():
            if name == "channelNode":
                cn = channel_node_now()
                current[name] = grab_pixel(cn, 0.92, 0.15) if cn is not None else None
            else:
                try:
                    current[name] = sample_widget(name, w)
                except RuntimeError:
                    current[name] = None
        if theme_pass == 0:
            samples[theme_id] = current
            record_theme[theme_id] = (set(win_map.keys()), {t: w.isVisible() for t, w in win_map.items()})
            if SHOTS:
                for title, w in win_map.items():
                    safe = title.replace(":", "").replace(" ", "_")
                    try:
                        w.grab().save(os.path.join(SHOTS, f"{theme_id}_{safe}.png"))
                    except Exception:
                        pass
        elif theme_pass == 4:
            final_classic = current
        else:
            samples[theme_id] = current
            if SHOTS:
                for title, w in win_map.items():
                    safe = title.replace(":", "").replace(" ", "_")
                    try:
                        w.grab().save(os.path.join(SHOTS, f"{theme_id}_{safe}.png"))
                    except Exception:
                        pass

        # Palette contrast/readability for every open top-level window and dock.
        for title, w in win_map.items():
            if not w.isVisible():
                continue
            p = w.palette()
            wc, wt = rgb(p.color(QtGui.QPalette.Window)), rgb(p.color(QtGui.QPalette.WindowText))
            bc, bt = rgb(p.color(QtGui.QPalette.Base)), rgb(p.color(QtGui.QPalette.Text))
            hc, ht = rgb(p.color(QtGui.QPalette.Highlight)), rgb(p.color(QtGui.QPalette.HighlightedText))
            check(f"{theme_id} {title} window/base/selection text readable",
                  contrast(wc, wt) >= 2.8 and contrast(bc, bt) >= 2.8 and contrast(hc, ht) >= 2.5,
                  (contrast(wc, wt), contrast(bc, bt), contrast(hc, ht)))
            # Visible text controls keep their text inside their height.
            clipped = []
            for cls in (QtWidgets.QPushButton, QtWidgets.QToolButton, QtWidgets.QLineEdit, QtWidgets.QComboBox):
                for b in w.findChildren(cls):
                    if not b.isVisible():
                        continue
                    label = b.currentText() if cls is QtWidgets.QComboBox else b.text()
                    if cls is QtWidgets.QComboBox:
                        label = b.currentText()
                    if not label:
                        continue
                    if cls is QtWidgets.QToolButton and b.toolButtonStyle() == QtCore.Qt.ToolButtonIconOnly:
                        continue
                    need = b.fontMetrics().height()
                    if b.height() < need:
                        clipped.append((b.metaObject().className(), label[:24], b.height(), need))
            check(f"{theme_id} {title} text controls not vertically clipped", not clipped, clipped[:3])

    # Compare the themes: each custom paint area changed and follows light/dark.
    base_theme = "classic"
    light_theme = "macos"
    dark_theme = "obsidian"
    if all(t in samples for t in (base_theme, light_theme, dark_theme, "midnight")):
        for name in list(samples[base_theme].keys()):
            c = samples[base_theme][name]
            m = samples[light_theme].get(name)
            b = samples[dark_theme].get(name)
            check("custom widget changes with theme: " + name,
                  c != m and c != b and m != b, (c, m, b))
            if name in ("graphCanvas", "dopeCanvas", "traxCanvas", "uvCanvas", "nodeEditor", "hierarchyGraph",
                        "materialViewer", "imageView", "uvFalloffCurve", "scriptHistory", "scriptInput",
                        "graphOutliner", "dopeOutliner", "completion", "channelNode"):
                check("light theme canvas lighter than dark: " + name,
                      lum(m) > lum(b) + 0.2, (m, b))
            if name in ("layerButton", "mtkToolButton"):
                check("themed control changes colour: " + name, c != m and c != b and m != b, (c, m, b))
        # Classic restored exactly after the round trip.
        for name in samples[base_theme]:
            check("classic restored: " + name, final_classic.get(name) == samples[base_theme][name],
                  (samples[base_theme][name], final_classic.get(name)))
    # Classic reference backgrounds in the custom-painted editors.
    if "classic" in samples:
        c = samples["classic"]
        check("Classic graph canvas keeps reference dark", near(c.get("graphCanvas"), (64, 64, 64), 8), c.get("graphCanvas"))
        check("Classic UV canvas keeps reference light grey", near(c.get("uvCanvas"), (161, 161, 161), 8), c.get("uvCanvas"))
        check("Classic node editor canvas keeps reference dark", near(c.get("nodeEditor"), (50, 50, 52), 8), c.get("nodeEditor"))
        check("Classic render view backdrop keeps reference dark", near(c.get("imageView"), (38, 38, 38), 8), c.get("imageView"))
        check("Classic UV falloff curve keeps reference dark", near(c.get("uvFalloffCurve"), (42, 42, 42), 8), c.get("uvFalloffCurve"))

    # Graph Editor View > Theme stays functional: Classic presets change the reference canvas; non-Classic keeps the
    # active Aztek theme's base canvas while the preset still works on the curves.
    if graph_win and graph_canvas:
        actions = [a for a in graph_win.findChildren(QtGui.QAction) if a.text().replace("&", "") == "Theme" and a.menu()]
        theme_menu = actions[0].menu() if actions else None
        names = [a.text() for a in theme_menu.actions() if a.isEnabled()] if theme_menu else []
        check("Graph Editor View > Theme presets are present",
              all(n in names for n in ("Dark", "Light", "TRS Distinct", "Colorblind Compatible", "Classic")), names)
        if theme_menu:
            def trigger(label):
                for a in theme_menu.actions():
                    if a.text() == label:
                        a.trigger()
                        QtTest.QTest.qWait(120)
                        return True
                return False
            switch_theme("classic")
            before = dominant(graph_canvas)
            ok_light = trigger("Light")
            after = dominant(graph_canvas)
            check("Graph Editor Classic View > Theme Light changes the reference canvas", ok_light and after != before, (before, after))
            trigger("Dark")
            check("Graph Editor Classic View > Theme Dark restores the reference canvas", dominant(graph_canvas) == before, (dominant(graph_canvas), before))
            switch_theme("macos")
            mac_before = dominant(graph_canvas)
            ok_trs = trigger("TRS Distinct")
            mac_after = dominant(graph_canvas)
            check("Graph Editor non-Classic View > Theme stays on the active theme canvas", ok_trs and mac_after == mac_before, (mac_before, mac_after))
            trigger("Dark")
            switch_theme("classic")

    # No window closed or reopened during theme switching.
    for theme_id, (titles, vis) in record_theme.items():
        check("windows stay open through theme switch", all(win_map[t].isVisible() for t in win_map), (theme_id, [t for t, w in win_map.items() if not w.isVisible()]))
    finish()

def run():
    try:
        main()
    except Exception:
        log(traceback.format_exc())
        os._exit(1)

try:
    QtCore.QTimer.singleShot(1400, run)
except Exception:
    open(RESULT, "a").write(traceback.format_exc())
    os._exit(1)
'''

open(driver, "w").write(DRIVER)
open(mel, "w").write("python(\"exec(open('%s').read())\");\n" % driver.replace("\\", "/"))

env = dict(os.environ, TOOL_THEME_RESULT=result, AZTEK_APP_DIR=work,
           XDG_CONFIG_HOME=os.path.join(work, "config"), AZTEK_PREFS=os.path.join(work, "prefs"),
           XDG_DATA_HOME=os.path.join(work, "data"))
if SHOTS:
    env["TOOL_THEME_SHOTS"] = SHOTS
env.setdefault("QT_QPA_PLATFORM", "offscreen")
log_path = os.path.join(work, "app.log")
with open(log_path, "w") as logf:
    try:
        subprocess.run([BIN, "--script", mel], env=env, stdout=logf, stderr=logf, timeout=150, check=False)
    except subprocess.TimeoutExpired:
        pass
try:
    lines = open(result).read().splitlines()
except OSError:
    lines = []
print("\n".join(lines) if lines else open(log_path).read()[-4000:])
ok = bool(lines) and lines[-1] == "DONE PASS" and "FAIL" not in "\n".join(lines)
print("tool_window_themes: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
