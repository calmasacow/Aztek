#!/usr/bin/env python3
"""Offscreen check for Character Sets in the Outliner, Attribute Editor and Relationship Editor (#2198).

Usage: character_sets.py build/Aztek/AppRun
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])

with tempfile.TemporaryDirectory(prefix="aztek_character_sets_") as folder:
    work = Path(folder)
    probe = work / "probe.py"
    result = work / "result.txt"
    probe.write_text(r'''
import json
import os
from pathlib import Path
import traceback
import maya.cmds as cmds
import maya.mel as mel
from PySide6.QtCore import QTimer
from PySide6.QtWidgets import (QApplication, QCheckBox, QComboBox, QDialog, QLabel, QLineEdit, QListWidget, QMenu,
                               QMenuBar, QPushButton, QRadioButton, QToolButton, QTreeWidget, QWidget)

app = QApplication.instance()
RESULT = Path(os.environ["CHARACTER_SETS_RESULT"])
lines = []

def log(s):
    lines.append(str(s))

def check(what, ok, detail=""):
    log(("ok " if ok else "FAIL ") + what + ((" " + str(detail)) if detail != "" else ""))
    return ok

def find_item(tree, text, contains=False):
    def walk(it):
        if (text in it.text(0)) if contains else (it.text(0) == text):
            return it
        for i in range(it.childCount()):
            hit = walk(it.child(i))
            if hit is not None:
                return hit
        return None
    for i in range(tree.topLevelItemCount()):
        hit = walk(tree.topLevelItem(i))
        if hit is not None:
            return hit
    return None

def menu_action(win, menu_title, action_text):
    for m in win.findChildren(QMenu):
        if m.title() == menu_title:
            for a in m.actions():
                if a.text() == action_text:
                    return a
    return None

def child_button(widget, text):
    for b in widget.findChildren(QToolButton):
        if b.text() == text and b.isVisible():
            return b
    return None

def finish(code):
    RESULT.write_text("\n".join(lines) + "\n")
    app.exit(code)

def run_checks():
    try:
        cmds.file(new=True, force=True)
        cmds.polyCube(name="ball")
        cmds.polySphere(name="skinnedBall")
        cmds.select(clear=True)
        cmds.joint(name="j1", position=(0, -1, 0))
        cmds.select(clear=True)
        cmds.skinCluster("j1", "skinnedBall")
        cmds.character("ball.translateX", "ball.rotateY", name="hero")
        cmds.select(clear=True)
        cmds.polyCube(name="widget")

        def after_scene():
            try:
                check_outliner()
                check_attribute_editor()
                check_relationship_editor()
            except Exception:
                log("FAIL exception\n" + traceback.format_exc())
                finish(1)

        QTimer.singleShot(900, after_scene)
    except Exception:
        log("FAIL setup\n" + traceback.format_exc())
        finish(1)

def check_outliner():
    main = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")
    trees = [w for w in main.findChildren(QTreeWidget, "outliner") if w.isVisible() and not w.visibleRegion().isEmpty()]
    outliner = trees[0] if trees else main.findChild(QTreeWidget, "outliner")
    check("Outliner is present", outliner is not None)
    if not outliner:
        return
    item = find_item(outliner, "hero")
    check("character set listed with DAG Objects Only on", item is not None)
    if item:
        icon = item.icon(0)
        check("character set has its own icon", not icon.isNull())
        if not icon.isNull():
            image = icon.pixmap(16, 16).toImage()
            orange = any(image.pixelColor(x, y).red() > 170 and image.pixelColor(x, y).green() > 70 and image.pixelColor(x, y).red() > image.pixelColor(x, y).blue() + 40
                         for y in range(image.height()) for x in range(image.width()))
            check("character icon is orange", orange)
        item.setExpanded(True)
    members = [item.child(i).text(0) for i in range(item.childCount())] if item else []
    check("character members listed under it", any("translateX" in m for m in members), members)
    # Hide In Outliner writes the attribute; the Outliner's Unhide All action must bring a character back too.
    from PySide6.QtTest import QTest
    from PySide6.QtCore import QPoint, QTimer, Qt
    cmds.setAttr("hero.hiddenInOutliner", 1)
    QTest.qWait(220)
    check("hidden character leaves the Outliner", find_item(outliner, "hero") is None)
    def pick_unhide():
        popup = app.activePopupWidget()
        if popup is None:
            popups = [w for w in app.topLevelWidgets() if isinstance(w, QMenu) and w.isVisible()]
            popup = popups[-1] if popups else None
        if popup:
            def find(menu):
                for act in menu.actions():
                    if act.text() == "Unhide All":
                        return act
                    if act.menu() is not None:
                        hit = find(act.menu())
                        if hit is not None:
                            return hit
                return None
            act = find(popup)
            if act is not None:
                act.trigger()
            popup.close()
    QTimer.singleShot(120, pick_unhide)
    outliner.customContextMenuRequested.emit(QPoint(10, 10))
    QTest.qWait(220)
    check("Unhide All restores a hidden character",
          cmds.getAttr("hero.hiddenInOutliner") == 0 and find_item(outliner, "hero") is not None,
          (cmds.getAttr("hero.hiddenInOutliner"), find_item(outliner, "hero") is not None))

def check_attribute_editor():
    from PySide6.QtTest import QTest
    from PySide6.QtWidgets import QTabWidget
    def ae():
        return next(w for w in app.allWidgets() if isinstance(w, QTabWidget) and w.objectName() == "aeTabs")
    def heads():
        return {w.property("title"): w for w in ae().findChildren(QWidget, "aeSectionHead")}
    def field(plug):
        return next((w for w in ae().findChildren(QLineEdit) if w.property("plugKey") == plug), None)
    cmds.select("hero")
    mel.eval("AttributeEditor")
    QTest.qWait(350)
    tabw = ae()
    hs = heads()
    for title in ["Character Set Attributes", "Node Behavior", "UUID", "Extra Attributes"]:
        check("Attribute Editor section " + title, title in hs)
    type_label = tabw.findChild(QLabel, "aeTypeLabel")
    check("character type label", type_label is not None and type_label.text() == "character:", type_label.text() if type_label else None)
    name = next((w for w in tabw.findChildren(QLineEdit) if w.property("nameField")), None)
    check("character name field", name is not None and name.text() == "hero")
    check("Focus, Presets, Show and Hide controls", all(find_text_button(tabw, t) for t in ["Focus", "Presets", "Show", "Hide"]),
          [t for t in ["Focus", "Presets", "Show", "Hide"] if not find_text_button(tabw, t)])
    check("Character Set Attributes starts collapsed", hs.get("Character Set Attributes") is not None and not hs["Character Set Attributes"].property("open"))
    check("Node Behavior starts expanded", "Node Behavior" in hs and bool(hs["Node Behavior"].property("open")))
    check("UUID starts expanded", "UUID" in hs and bool(hs["UUID"].property("open")))
    check("Extra Attributes starts expanded", "Extra Attributes" in hs and bool(hs["Extra Attributes"].property("open")))

    click_widget(hs["Character Set Attributes"])
    QTest.qWait(100)
    check("Character Set Attributes expands", bool(heads()["Character Set Attributes"].property("open")))
    tx = field("ball.translateX")
    ry = field("ball.rotateY")
    check("member channels have editable fields", tx is not None and ry is not None)
    sliders = [w for w in ae().findChildren(QWidget, "aeCharacterSlider") if w.isVisible()]
    check("member channels have sliders", len(sliders) >= 2, len(sliders))
    if tx:
        tx.setText("2.5")
        tx.textEdited.emit("2.5")
        tx.editingFinished.emit()
        QTest.qWait(180)
        check("editing a member field sets the channel", abs(cmds.getAttr("ball.translateX") - 2.5) < 1e-6, cmds.getAttr("ball.translateX"))

    cache = next((w for w in ae().findChildren(QCheckBox) if w.property("plugKey") == "hero.caching"), None)
    check("Caching checkbox", cache is not None and cache.isEnabled())
    if cache:
        cache.setChecked(True)
        QTest.qWait(160)
        check("Caching writes the node", cmds.getAttr("hero.caching") == 1)
    state = next((w for w in ae().findChildren(QComboBox) if w.property("plugKey") == "hero.nodeState"), None)
    check("Node State dropdown", state is not None and state.findText("Normal") >= 0 and state.isEnabled())
    if state:
        idx = state.findText("Blocking")
        state.setCurrentIndex(idx)
        state.activated.emit(idx)
        QTest.qWait(160)
        check("Node State writes the node", cmds.getAttr("hero.nodeState") == 2, cmds.getAttr("hero.nodeState"))

    uuid_field = next((w for w in ae().findChildren(QLineEdit) if w.property("uuidField")), None)
    check("UUID field shows the node's UUID", uuid_field is not None and uuid_field.text() == cmds.ls("hero", uuid=True)[0])

    hidden_check = next((w for w in ae().findChildren(QCheckBox) if "Hidden in Outliner" in w.text()), None)
    override_check = next((w for w in ae().findChildren(QCheckBox) if "Override" in w.text()), None)
    match_field = next((w for w in ae().findChildren(QLineEdit) if w.property("matchNodeField")), None)
    map_button = next((w for w in ae().findChildren(QToolButton) if w.objectName() == "mapButton" and match_field and w.parentWidget() is match_field.parentWidget()), None)
    check("Hidden in Outliner checkbox", hidden_check is not None)
    check("Override toggle", override_check is not None)
    check("Match Node field and map control", match_field is not None and map_button is not None)
    if map_button:
        cmds.select("ball")
        cmds.select("hero", add=True)
        QTest.qWait(150)
        map_button = next((w for w in ae().findChildren(QToolButton) if w.objectName() == "mapButton"
                           and w.parentWidget() and w.parentWidget().isAncestorOf(ae().currentWidget() if ae().currentWidget() else ae())), None)
        if map_button is None:
            map_button = next((w for w in ae().findChildren(QToolButton) if w.objectName() == "mapButton"), None)
        if map_button:
            map_button.click()
            QTest.qWait(220)
        ci = cmds.connectionInfo("hero.matchNode", sourceFromDestination=True)
        check("map control connects the match node", ci.startswith("ball."), ci)
    hidden_check = next((w for w in ae().findChildren(QCheckBox) if "Hidden in Outliner" in w.text()), None)
    if hidden_check:
        hidden_check.setChecked(True)
        QTest.qWait(180)
        check("Hidden in Outliner writes the node", cmds.getAttr("hero.hiddenInOutliner") == 1, cmds.getAttr("hero.hiddenInOutliner"))
        cmds.setAttr("hero.hiddenInOutliner", 0)
    cmds.select(clear=True)
    QTest.qWait(100)

def find_text_button(widget, text):
    for cls in (QPushButton, QToolButton):
        for b in widget.findChildren(cls):
            if b.text() == text:
                return b
    return None

def click_widget(w):
    from PySide6.QtTest import QTest
    from PySide6.QtCore import Qt
    QTest.mouseClick(w, Qt.LeftButton)

def check_relationship_editor():
    from PySide6.QtTest import QTest
    cmds.select("ball")
    menus = [w for w in app.allWidgets() if isinstance(w, QMenu) and w.title() == "Relationship Editors"]
    check("Relationship Editors menu exists", bool(menus))
    if not menus:
        return
    action = next((a for a in menus[0].actions() if a.text() == "Character Sets"), None)
    check("Character Sets entry exists", action is not None)
    if action:
        action.trigger()
    QTest.qWait(250)

    editor = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Relationship Editor"), None)
    check("Relationship Editor opens", editor is not None)
    if not editor:
        finish(1)
        return
    left = editor.findChild(QTreeWidget, "relationshipCharacterSets")
    objects = editor.findChild(QTreeWidget, "relationshipObjects")
    check("Character Sets panel and Objects panel", left is not None and objects is not None)
    if not left or not objects:
        finish(1)
        return
    check("Character Sets lists the character", find_item(left, "hero") is not None)
    char_search = editor.findChild(QLineEdit, "relationshipCharacterSearch")
    obj_search = editor.findChild(QLineEdit, "relationshipObjectSearch")
    check("Character Sets and Objects have search", char_search is not None and obj_search is not None)
    if char_search:
        from PySide6.QtCore import Qt
        ball_before = find_item(objects, "ball")
        active_before = ball_before.data(0, Qt.UserRole + 3) if ball_before else None
        check("active character highlights its member objects", bool(active_before), active_before)
        char_search.setText("zzz")
        QTest.qWait(120)
        check("character search filters", find_item(left, "hero") is None)
        ball_during = find_item(objects, "ball")
        check("no search match keeps the active character membership",
              ball_during is not None and ball_during.data(0, Qt.UserRole + 3) == active_before,
              (ball_during is not None, ball_during.data(0, Qt.UserRole + 3) if ball_during else None))
        char_search.setText("")
        QTest.qWait(120)
        check("clearing character search restores the list", find_item(left, "hero") is not None)
        check("clearing character search restores the active character", left.currentItem() is not None and left.currentItem().text(0) == "hero",
              left.currentItem().text(0) if left.currentItem() else None)
        ball_after = find_item(objects, "ball")
        check("clearing search restores membership highlights",
              ball_after is not None and ball_after.data(0, Qt.UserRole + 3) == active_before)

    menu_bar = editor.findChild(QMenuBar, "relationshipCharacterMenuBar")
    right_bar = editor.findChild(QMenuBar, "relationshipObjectMenuBar")
    check("List, Edit and Show are menu bar menus in both panels",
          menu_bar is not None and right_bar is not None and
          [a.text() for a in menu_bar.actions()] == ["List", "Edit", "Show"] and
          [a.text() for a in right_bar.actions()] == ["List", "Edit", "Show"],
          ([a.text() for a in menu_bar.actions()] if menu_bar else None,
           [a.text() for a in right_bar.actions()] if right_bar else None))
    menus = {m.title(): m for m in editor.findChildren(QMenu)
             if m.objectName() in ("relListMenu", "relEditMenu", "relShowMenu")}
    for name in ["List", "Edit", "Show"]:
        check("Character Sets " + name + " menu", name in menus)
        if name in menus:
            menus[name].aboutToShow.emit()
    def menu_actions(name):
        return menus[name].actions() if name in menus else []
    for name in ["List", "Edit", "Show"]:
        if name in menus:
            check("Character Sets " + name + " menu shows action tooltips", menus[name].toolTipsVisible())
    show_menu = menus.get("Show")
    if show_menu:
        for a in show_menu.actions():
            if a.menu() is not None:
                check("Show submenu " + a.text() + " shows action tooltips", a.menu().toolTipsVisible())
    list_labels = [a.text() for a in menu_actions("List")]
    for label in ["Auto Load All Character Sets", "Manual Load Character Sets", "Load Character Sets from Selection", "Add Character Set from Selection", "Remove Character Set from Selection"]:
        check("List menu: " + label, label in list_labels, list_labels)
    edit_labels = [a.text() for a in menu_actions("Edit")]
    for label in ["Delete Highlighted Character Sets", "Remove Highlighted Attributes", "Select Character Set", "Select Character Set Members",
                  "Add Objects to Character Set", "Remove Objects from Character Set", "Create Character Set", "Highlight Current Character Sets", "Make Highlighted Character Sets Current"]:
        check("Edit menu: " + label, label in edit_labels, edit_labels)
    show_labels = [a.text() for a in menu_actions("Show")]
    for label in ["Objects", "Attributes", "Invert Shown", "Show All", "Create Entry...", "Delete Entry...", "Show Auxiliary Nodes", "Auxiliary Nodes..."]:
        check("Show menu: " + label, label in show_labels, show_labels)
    for a in menu_actions("Show"):
        if a.text() in ("Create Entry...", "Delete Entry...", "Show Auxiliary Nodes", "Auxiliary Nodes..."):
            check("unsupported Show item greyed: " + a.text(), not a.isEnabled() and a.toolTip() == "Not implemented yet", (a.isEnabled(), a.toolTip()))

    def row_buttons(item):
        row = objects.itemWidget(item, 0)
        return row.findChildren(QToolButton) if row else []

    skin = find_item(objects, "skinCluster1")
    check("deformer node listed in Objects panel", skin is not None)
    if skin:
        bs = row_buttons(skin)
        check("deformer has circle expander only",
              len([b for b in bs if b.objectName() == "relCircleExpander"]) == 1 and
              len([b for b in bs if b.objectName() == "relSquareExpander"]) == 0,
              [b.objectName() for b in bs])
        circle = next((b for b in bs if b.objectName() == "relCircleExpander"), None)
        if circle:
            circle.click()
            QTest.qWait(220)
    skin = find_item(objects, "skinCluster1")
    attr_names = [skin.child(i).text(0) for i in range(skin.childCount())] if skin else []
    check("circle expands deformer attribute list", any("envelope" in a for a in attr_names), attr_names[:20])

    cmds.setAttr("ball.translateZ", lock=True)
    ball = find_item(objects, "ball")
    check("DAG object listed", ball is not None)
    if ball:
        from PySide6.QtGui import QPixmap
        row = objects.itemWidget(ball, 0)
        icon = next((l for l in row.findChildren(QLabel) if l.pixmap() is not None and not l.pixmap().isNull()), None) if row else None
        check("object rows get their Outliner icon", icon is not None)
        bs = row_buttons(ball)
        check("DAG object has circle and square expanders",
              len([b for b in bs if b.objectName() == "relCircleExpander"]) == 1 and
              len([b for b in bs if b.objectName() == "relSquareExpander"]) == 1,
              [b.objectName() for b in bs])
        square = next((b for b in bs if b.objectName() == "relSquareExpander"), None)
        if square:
            square.click()
            QTest.qWait(220)
    ball = find_item(objects, "ball")
    shape_names = [ball.child(i).text(0) for i in range(ball.childCount())] if ball else []
    check("square expands DAG hierarchy (shape under transform)", any("ballShape" in n for n in shape_names), shape_names)
    if ball:
        circle = next((b for b in row_buttons(ball) if b.objectName() == "relCircleExpander"), None)
        if circle:
            circle.click()
            QTest.qWait(220)
    ball = find_item(objects, "ball")
    ball_attrs = [ball.child(i).text(0) for i in range(ball.childCount())] if ball else []
    check("circle expands object attributes", any("translateX" in a for a in ball_attrs), ball_attrs[:20])
    # Clicking an attribute row adds its channel to the highlighted character and again takes it out.
    def attr_item(name):
        b = find_item(objects, "ball")
        if not b:
            return None
        for i in range(b.childCount()):
            c = b.child(i)
            if c.text(0) == name:
                return c
        return None
    ty = attr_item("translateY")
    check("attribute row for toggling found", ty is not None)
    if ty:
        from PySide6.QtCore import QPoint, Qt
        from PySide6.QtGui import QColor, QPalette
        row = objects.itemWidget(ty, 0)
        label = next((l for l in row.findChildren(QLabel) if l.text() == "translateY"), None) if row else None
        check("vector attribute components use their axis colour",
              label is not None and label.palette().color(QPalette.WindowText) == QColor(0, 230, 0),
              label.palette().color(QPalette.WindowText).name() if label else None)
        locked_item = attr_item("translateZ")
        locked_label = next((l for l in objects.itemWidget(locked_item, 0).findChildren(QLabel) if l.text() == "translateZ"), None) if locked_item else None
        check("locked attributes are greyed out",
              locked_label is not None and locked_label.palette().color(QPalette.WindowText) == QColor(122, 122, 122),
              locked_label.palette().color(QPalette.WindowText).name() if locked_label else None)
        QTest.mouseClick(row, Qt.LeftButton, Qt.NoModifier, QPoint(40, row.height() // 2))
        QTest.qWait(220)
        channels = cmds.character("hero", query=True)
        check("clicking an attribute row adds its channel", "ball.translateY" in channels, channels)

    skinset = find_item(objects, "skinCluster1Set")
    check("deformer set listed", skinset is not None)
    if skinset:
        sq = next((b for b in row_buttons(skinset) if b.objectName() == "relSquareExpander"), None)
        check("deformer set has square expander", sq is not None)
        if sq:
            sq.click()
            QTest.qWait(220)
        skinset = find_item(objects, "skinCluster1Set")
        ci = next((b for b in row_buttons(skinset) if b.objectName() == "relCircleExpander"), None) if skinset else None
        if ci:
            ci.click()
            QTest.qWait(220)
        skinset = find_item(objects, "skinCluster1Set")
        set_attr = next((skinset.child(i) for i in range(skinset.childCount()) if skinset.child(i).data(0, Qt.UserRole + 2) == "attribute"), None) if skinset else None
        if set_attr:
            srow = objects.itemWidget(set_attr, 0)
            slabel = next((l for l in srow.findChildren(QLabel) if l.text() == set_attr.text(0)), None) if srow else None
            check("attributes of sets use the darkish purple shade",
                  slabel is not None and slabel.palette().color(QPalette.WindowText) == QColor(153, 153, 255),
                  (set_attr.text(0), slabel.palette().color(QPalette.WindowText).name() if slabel else None))
    skinset = find_item(objects, "skinCluster1Set")
    members = [skinset.child(i).text(0) for i in range(skinset.childCount())] if skinset else []
    check("deformer set expands to its members", any(".vtx[" in m for m in members), members[:8])

    # Create Character Set Options from the Edit menu.
    edit = menus.get("Edit")
    if edit:
        edit.aboutToShow.emit()
        act = next((a for a in edit.actions() if a.text() == "Create Character Set"), None)
        check("Edit menu has Create Character Set", act is not None)
        if act:
            cmds.select("widget")
            act.trigger()
            QTest.qWait(150)
            dlg = next((w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Create Character Set Options"), None)
            check("Create Character Set Options window opens", dlg is not None)
            if dlg:
                name = dlg.findChild(QLineEdit, "createCharacterNameField")
                hierarchy = dlg.findChild(QCheckBox, "createCharacterHierarchyCheck")
                check("Create options Name field", name is not None)
                check("Create options Include Hierarchy checkbox", hierarchy is not None and "Include Hierarchy below selected node" in hierarchy.text())
                for label in ["All keyable", "From Channel Box", "All keyable except"]:
                    check("Create options attribute mode: " + label,
                          any(isinstance(r, QRadioButton) and r.text() == label for r in dlg.findChildren(QRadioButton)))
                for label in ["Translate", "Rotate", "Scale", "Visibility", "Dynamic"]:
                    check("Create options exclude: " + label,
                          any(isinstance(c, QCheckBox) and c.text() == label for c in dlg.findChildren(QCheckBox)))
                for label in ["Redirect character", "Rotation and translation", "Rotation only", "Translation only"]:
                    check("Create options redirection: " + label,
                          any(w.text() == label for w in dlg.findChildren(QCheckBox) + dlg.findChildren(QRadioButton)))
                for label in ["Create Character Set", "Apply", "Close"]:
                    check("Create options button: " + label,
                          any(isinstance(b, QPushButton) and b.text() == label for b in dlg.findChildren(QPushButton)),
                          [b.text() for b in dlg.findChildren(QPushButton)])
                if name:
                    name.setText("rigset")
                apply = next((b for b in dlg.findChildren(QPushButton) if b.text() == "Apply"), None)
                if apply:
                    apply.click()
                    QTest.qWait(200)
                    check("Apply makes the character set", cmds.objExists("rigset"))
                    check("new character set becomes current", cmds.currentCharacters(query=True) == ["rigset"],
                          cmds.currentCharacters(query=True))
                    dlg.close()
    # Runtime theme switches propagate to the Relationship Editor and its Character Sets page.
    from PySide6.QtGui import QPalette
    main = next((w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow"), None)
    theme_box = main.findChild(QComboBox, "themeBox") if main else None
    if theme_box:
        classic = theme_box.findData("classic")
        obsidian = theme_box.findData("obsidian")
        if classic >= 0 and obsidian >= 0:
            theme_box.setCurrentIndex(obsidian)
            theme_box.activated.emit(obsidian)
            QTest.qWait(180)
            dark = editor.palette().color(QPalette.Window).lightness()
            page_dark = editor.findChild(QWidget, "relationshipCharacterPage").palette().color(QPalette.Window).lightness() if editor.findChild(QWidget, "relationshipCharacterPage") else dark
            theme_box.setCurrentIndex(classic)
            theme_box.activated.emit(classic)
            QTest.qWait(180)
            light = editor.palette().color(QPalette.Window).lightness()
            check("runtime theme switch recolours the Relationship Editor", dark != light, (dark, light, page_dark))
    finish(0 if not any(l.startswith("FAIL") for l in lines) else 1)

try:
    run_checks()
except Exception:
    log("FAIL top\n" + traceback.format_exc())
    finish(1)
''')
    env = dict(os.environ)
    env.update({
        "QT_QPA_PLATFORM": "offscreen",
        "XDG_CONFIG_HOME": str(work / "config"),
        "XDG_DATA_HOME": str(work / "data"),
        "AZTEK_PREFS": str(work / "prefs"),
        "AZTEK_APP_DIR": str(work / "aztek"),
        "MAYA_APP_DIR": str(work / "maya"),
        "CHARACTER_SETS_RESULT": str(result),
    })
    (work / "maya").mkdir(parents=True, exist_ok=True)
    try:
        subprocess.run([BIN, "--script", str(probe)], env=env, check=False, timeout=90)
    except subprocess.TimeoutExpired:
        pass
    text = result.read_text() if result.exists() else "no result written\n"
    print(text)
    failed = "FAIL" in text or not result.exists()
    sys.exit(1 if failed else 0)
