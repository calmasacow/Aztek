#!/usr/bin/env python3
"""Run under Xvfb with Aztek --script tools/ui_checks/window_menus.py."""
import os
import subprocess
from traceback import format_exc

from maya import cmds, mel
from PySide6.QtCore import QPoint, QRect, Qt
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QDockWidget, QLabel, QListWidget, QWidget


app = QApplication.instance()
main = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")


def input_event(*args):
    subprocess.run(["xdotool", *map(str, args)], check=True)
    QTest.qWait(180)


def aim(widget, local=None):
    owner = widget.window()
    owner.raise_()
    owner.activateWindow()
    widget.setFocus()
    if local is None:
        visible = QRect(widget.mapToGlobal(QPoint()), widget.size()).intersected(owner.screen().geometry())
        assert not visible.isEmpty()
        at = visible.center()
    else:
        at = widget.mapToGlobal(local)
    input_event("windowfocus", int(owner.winId()), "mousemove", at.x(), at.y())
    return at


def overlay(owner, name):
    menu = next(
        w for w in owner.findChildren(QWidget)
        if w.isVisible() and w.metaObject().className() == "az::" + name
    )
    assert menu.window() is owner and not menu.testAttribute(Qt.WidgetAttribute.WA_NativeWindow)
    return menu


def key_hotbox(widget):
    aim(widget)
    input_event("keydown", "space")
    return overlay(widget.window(), "Hotbox")


def right_menu(widget, at=None):
    point = aim(widget, at)
    target = QApplication.widgetAt(point)
    assert target is widget or widget.isAncestorOf(target), (
        widget.metaObject().className(), widget.window().windowTitle(), point, target
    )
    input_event("mousedown", 3)
    try:
        overlay(widget.window(), "MarkingMenu")
    except StopIteration:
        raise AssertionError((widget.metaObject().className(), widget.window().windowTitle(),
                              widget.window() is main, point, QWidget.mouseGrabber()))
    input_event("mouseup", 3, "key", "Escape")


try:
    cmds.polyCube()
    cmds.select(clear=True)
    view = next(w for w in main.findChildren(QWidget)
                if w.isVisible() and w.metaObject().className() == "az::ViewportWidget")
    at = aim(view)
    before = app.primaryScreen().grabWindow(0).toImage()
    hotbox = key_hotbox(view)
    label = hotbox.findChild(QLabel, "hotboxCenter")
    center = label.mapToGlobal(label.rect().center())
    assert view.rect().contains(view.mapFromGlobal(center))
    after = app.primaryScreen().grabWindow(0).toImage()
    assert before.pixelColor(center) != after.pixelColor(center), "Hotbox missing from the native viewport"
    north = QPoint(at.x(), at.y() - 170)
    input_event("mousemove", north.x(), north.y(), "mousedown", 1)
    overlay(main, "MarkingMenu")
    input_event("keyup", "space", "mouseup", 1)
    assert not hotbox.isVisible()
    right_menu(view)

    for command, dock_name in (("HypershadeWindow", "workspace_hypershade"),
                               ("NodeEditorWindow", "workspace_nodeEditor")):
        mel.eval(command + ";")
        QTest.qWait(200)
        dock = main.findChild(QDockWidget, dock_name)
        assert dock is not None and dock.isVisible()
        for floating in (True, False):
            dock.setFloating(floating)
            QTest.qWait(200)
            graph = next(w for w in dock.findChildren(QWidget)
                         if w.isVisible() and w.metaObject().className() == "az::NodeEditor")
            hotbox = key_hotbox(graph)
            assert hotbox.window() is (dock if floating else main)
            input_event("keyup", "space")
            assert not hotbox.isVisible()
            right_menu(graph)
            if command == "HypershadeWindow":
                browser = next(w for w in dock.findChildren(QListWidget, "hypershadeSwatches")
                               if w.isVisible() and w.count())
                right_menu(browser.viewport(), browser.visualItemRect(browser.item(0)).center())
        dock.close()
except Exception:
    os.write(2, format_exc().encode())
    app.exit(1)
else:
    os.write(1, b"Native viewport, floating editors, docked editors and stacked menus passed.\n")
    os._exit(0)
