#!/usr/bin/env python3
"""Check saved theme fonts at startup, in fresh menus, new windows and after runtime theme switches (#2159)."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory(prefix="aztek_theme_fonts_") as directory:
    work = Path(directory)
    themes = work / "prefs/themes"
    themes.mkdir(parents=True)
    saved_family = "DejaVu Serif"
    saved_point_size = 13
    saved_theme = {
        "id": "user-serif",
        "name": "Test Serif",
        "colours": {},
        "font": [saved_family],
        "pointSize": saved_point_size,
        "menuItalic": True,
        "menuBold": True,
        "fill": "classic",
        "bevel": "none",
        "radius": 0,
        "border": 1,
        "tabs": "boxed",
        "arrows": "triangle",
        "scrollbar": "standard",
        "padding": 3,
        "buttons": "auto",
        "frames": "none",
        "titles": "auto",
    }
    (themes / "user-serif.json").write_text(json.dumps(saved_theme))
    config = work / "config/aztek/Aztek.conf"
    config.parent.mkdir(parents=True)
    config.write_text("[prefs]\ntheme=user-serif\nfontSize=9\n")
    result = work / "result.json"
    probe = work / "probe.py"
    probe.write_text(r'''
import json
import os
from pathlib import Path
import traceback
import aztek.mel as mel
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QComboBox, QDockWidget, QMenu, QMenuBar

app = QApplication.instance()
result_path = Path(os.environ["AZTEK_THEME_FONT_RESULT"])
saved_family = os.environ["AZTEK_THEME_FONT_FAMILY"]
saved_point_size = float(os.environ["AZTEK_THEME_FONT_POINT_SIZE"])


def info(font):
    return {
        "family": font.family(),
        "families": list(font.families()),
        "pointSize": round(font.pointSizeF(), 2),
        "pixelSize": font.pixelSize(),
        "bold": font.bold(),
        "italic": font.italic(),
    }


def matches(font, family, point_size, bold=False, italic=False):
    return (font["family"] == family and abs(font["pointSize"] - point_size) < 0.05
            and font["pixelSize"] <= 0 and font["bold"] == bold and font["italic"] == italic)


def menu_for(root, title):
    for menu in root.findChildren(QMenu):
        if menu.title().replace("&", "") == title and menu.actions():
            menu.ensurePolished()
            return menu
    for menu in root.findChildren(QMenu):
        if menu.actions():
            menu.ensurePolished()
            return menu
    return None


def visible_menu_bar(root):
    return next((bar for bar in root.findChildren(QMenuBar) if bar.isVisible()), None)


def main():
    main_window = next(w for w in app.topLevelWidgets() if w.metaObject().className() == "az::MainWindow")
    box = main_window.findChild(QComboBox, "themeBox")
    menu_bar = main_window.menuBar()
    panel_menus = main_window.findChild(QMenuBar, "panelMenus")
    file_menu = menu_for(main_window, "File")
    workspace = main_window.findChild(QComboBox, "workspaceBox")
    dock = main_window.findChild(QDockWidget, "outlinerDock")
    if dock is None or not dock.isVisible():
        dock = next((d for d in main_window.findChildren(QDockWidget) if d.isVisible()), None)
    if file_menu is None or panel_menus is None or workspace is None:
        raise AssertionError(("missing main widgets", file_menu, panel_menus, workspace))

    def main_fonts():
        return {
            "app": info(app.font()),
            "window": info(main_window.font()),
            "menubar": info(menu_bar.font()),
            "panelMenus": info(panel_menus.font()),
            "menu": info(file_menu.font()),
            "workspace": info(workspace.font()),
            "dock": info(dock.font()) if dock is not None else None,
        }

    # Fresh new session: the saved theme is restored in full before the window is shown.
    if box.currentData() != "user-serif":
        raise AssertionError(("saved theme not active", box.currentData()))
    startup = main_fonts()
    menu_roles = ("menubar", "panelMenus", "menu")
    for role, font in startup.items():
        if font is not None and not matches(font, saved_family, saved_point_size,
                                            bold=role in menu_roles, italic=role in menu_roles):
            raise AssertionError(("startup font", role, font))
    font_info = os.environ.get("AZTEK_FONT_INFO", "")
    if saved_family not in font_info or f"{saved_point_size:g}pt" not in font_info:
        raise AssertionError(("startup font env", font_info))

    # A window opened after startup uses the saved theme's fonts too.
    mel.eval("GraphEditor;")
    QTest.qWait(450)
    graph = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Graph Editor"), None)
    if graph is None:
        raise AssertionError("Graph Editor did not open")
    graph_bar = visible_menu_bar(graph)
    graph_menu = menu_for(graph, "")
    if graph_bar is None or graph_menu is None:
        raise AssertionError(("missing Graph Editor menus", graph_bar, graph_menu))

    def graph_fonts():
        return {
            "window": info(graph.font()),
            "menubar": info(graph_bar.font()),
            "menu": info(graph_menu.font()),
        }

    opened = graph_fonts()
    for role, font in opened.items():
        menu = role in ("menubar", "menu")
        if not matches(font, saved_family, saved_point_size, bold=menu, italic=menu):
            raise AssertionError(("new window font", role, font))

    def switch(theme_id):
        index = box.findData(theme_id)
        if index < 0:
            raise AssertionError(("theme missing", theme_id))
        box.setCurrentIndex(index)
        box.activated.emit(index)
        QTest.qWait(400)
        if box.currentData() != theme_id:
            raise AssertionError(("theme switch failed", theme_id, box.currentData()))

    # Switching themes updates every open window and menu immediately.
    switch("midnight")
    midnight = {"main": main_fonts(), "graph": graph_fonts()}
    for section, fonts in midnight.items():
        for role, font in fonts.items():
            if font is not None and not matches(font, "Georgia", 10, italic=(role in ("menubar", "panelMenus", "menu"))):
                raise AssertionError(("midnight font", section, role, font))

    # Switching back restores exactly what startup rendered.
    switch("user-serif")
    restored = {"main": main_fonts(), "graph": graph_fonts()}
    if restored["main"] != startup:
        raise AssertionError(("startup/runtime mismatch", startup, restored["main"]))
    if restored["graph"] != opened:
        raise AssertionError(("new window startup/runtime mismatch", opened, restored["graph"]))

    # A window opened after a runtime switch follows the current theme.
    mel.eval("DopeSheetEditor;")
    QTest.qWait(450)
    dope = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Dope Sheet"), None)
    if dope is None:
        raise AssertionError("Dope Sheet did not open")
    dope_bar = visible_menu_bar(dope)
    if dope_bar is None:
        raise AssertionError("Dope Sheet has no menu bar")
    if not matches(info(dope.font()), saved_family, saved_point_size):
        raise AssertionError(("runtime new window font", info(dope.font())))
    if not matches(info(dope_bar.font()), saved_family, saved_point_size, bold=True, italic=True):
        raise AssertionError(("runtime new window menu font", info(dope_bar.font())))

    # Classic clears the menu font rules and returns to the system font at the interface size.
    switch("classic")
    classic = main_fonts()
    for role in ("menubar", "panelMenus", "menu"):
        if classic[role]["bold"] or classic[role]["italic"]:
            raise AssertionError(("classic menu font rule", role, classic[role]))
    if classic["menubar"]["family"] != classic["app"]["family"]:
        raise AssertionError(("classic system font", classic["app"], classic["menubar"]))
    if abs(classic["menubar"]["pointSize"] - 9.0) > 0.05:
        raise AssertionError(("classic interface size", classic["menubar"]))

    result_path.write_text(json.dumps({"ok": True, "startup": startup, "midnight": midnight}))


try:
    main()
except Exception:
    result_path.write_text(json.dumps({"error": traceback.format_exc()}))
os._exit(0)
''')
    env = dict(os.environ, XDG_CONFIG_HOME=str(work / "config"), XDG_DATA_HOME=str(work / "data"),
               AZTEK_PREFS=str(work / "prefs"), AZTEK_APP_DIR=str(work / "aztek"),
               AZTEK_THEME_FONT_RESULT=str(result), AZTEK_THEME_FONT_FAMILY=saved_family,
               AZTEK_THEME_FONT_POINT_SIZE=str(saved_point_size))
    if "QT_QPA_PLATFORM" not in env:
        env["QT_QPA_PLATFORM"] = "xcb" if os.environ.get("DISPLAY") else "offscreen"
    subprocess.run([str(Path(sys.argv[1]).resolve()), "--script", str(probe)], env=env, check=True, timeout=60)
    observed = json.loads(result.read_text())
    assert "error" not in observed, observed.get("error")
    assert observed.get("ok"), observed
    print("Saved theme fonts restore at startup, follow new windows and update on runtime theme switches.")
