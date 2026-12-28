"""Run with AppRun --script tools/ui_checks/graph_marking_menu.py on an isolated display."""
import os
from traceback import format_exc

from maya import cmds, mel
from PySide6.QtCore import QPoint, Qt
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QWidget

app = QApplication.instance()
shift = Qt.ShiftModifier
left = Qt.LeftButton


def visible_menu():
    return [w for w in graph.findChildren(QWidget)
            if w.isVisible() and w.metaObject().className() == "az::MarkingMenu"]


def section(direction, labels):
    assert app.focusWidget() == canvas, "canvas lost keyboard focus"
    QTest.keyPress(app.focusWidget(), Qt.Key_S, shift)
    QTest.mousePress(canvas, left, shift, canvas.rect().center())
    QTest.qWait(80)
    menus = visible_menu()
    assert len(menus) == 1, "Shift+S did not open the graph marking menu"
    root = menus[0]
    assert root.property("azMenuLabels") == ["Keys", "Tangents"]
    QTest.mouseRelease(root, left, shift, root.rect().center() + QPoint(direction * 80, 0))
    QTest.keyRelease(canvas, Qt.Key_S, shift)
    QTest.qWait(80)
    menu, = visible_menu()
    assert menu.property("azMenuLabels") == labels, menu.property("azMenuLabels")
    return menu


try:
    QTest.qWait(400)
    cmds.polyCube(name="box")
    for t in (1, 11):
        cmds.setKeyframe("box.translateX", t=t, v=t)
    cmds.select("box")
    mel.eval("GraphEditor;")
    QTest.qWait(500)
    graph = next(w for w in app.topLevelWidgets() if w.windowTitle() == "Graph Editor")
    canvas = next(w for w in graph.findChildren(QWidget) if w.metaObject().className() == "az::CurveCanvas")
    panel = graph.findChild(QWidget, "graphChannelList")
    QTest.mouseClick(panel, left, pos=QPoint(100, 27))
    QTest.qWait(150)
    graph.activateWindow()
    QTest.qWait(100)
    canvas.setFocus()
    QTest.keyClick(canvas, Qt.Key_S, shift)
    QTest.mouseClick(canvas, left, shift, canvas.rect().center())
    assert not visible_menu(), "releasing S must disarm the menu"
    QTest.mousePress(canvas, left, pos=QPoint(5, 25))
    end = QPoint(canvas.width() - 5, canvas.height() - 25)
    QTest.mouseMove(canvas, end)
    QTest.mouseRelease(canvas, left, pos=end)
    menu = section(1, ["Spline", "Fixed", "Flat", "Plateau", "Linear", "Stepped Next", "Clamped", "Stepped"])
    QTest.mouseClick(menu, left, pos=menu.rect().center() + QPoint(0, 55))
    QTest.qWait(100)
    types = cmds.keyTangent("box.translateX", query=True, outTangentType=True)
    assert types == ["linear", "linear"], types
    keys = ["Delete Keys", "Convert to Key", "Paste Keys", "Add Inbetween",
            "Copy Keys", "Remove Inbetween", "Cut Keys", "Convert to Breakdown"]
    menu = section(-1, keys)
    QTest.keyClick(menu, Qt.Key_Escape)
    QTest.qWait(100)
    assert not visible_menu()
    menu = section(-1, keys)
    # Paste is the rightmost item. Its option box must open without changing the curve.
    QTest.mouseClick(menu, left, pos=QPoint(menu.width() - 15, menu.height() // 2))
    QTest.qWait(300)
    options = next(w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Paste Keys Options")
    options.close()
    QTest.qWait(100)
    assert cmds.keyframe("box.translateX", query=True, keyframeCount=True) == 2
    menu = section(-1, keys)
    QTest.mouseClick(menu, left, pos=menu.rect().center() - QPoint(0, 55))
    QTest.qWait(100)
    assert not cmds.keyframe("box.translateX", query=True, keyframeCount=True)
except Exception:
    os.write(2, format_exc().encode())
    os._exit(1)
os.write(1, b"Graph marking menu passed.\n")
os._exit(0)
