# Run in a fresh scene with isolated preferences. This check exits the application.
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication
import aztek.cmds as cmds
import aztek.mel as mel


def check_selection():
    result = 1
    graph = None
    try:
        graph = next(w for w in QApplication.allWidgets() if w.objectName() == "nodeEditor" and w.isVisible())
        tabs = next(w for w in QApplication.allWidgets() if w.objectName() == "aeTabs" and w.isVisible())
        # The cube history puts the shape in column two and its shading group in three.
        QTest.mouseClick(graph, Qt.LeftButton, Qt.NoModifier, QPoint(610, 31))
        QTest.qWait(300)
        assert cmds.ls(selection=True) == ["initialShadingGroup"]
        assert tabs.tabText(tabs.currentIndex()) == "initialShadingGroup"
        assert "lambert1" in [tabs.tabText(i) for i in range(tabs.count())]
        QTest.mouseClick(graph, Qt.LeftButton, Qt.NoModifier, QPoint(350, 31))
        QTest.qWait(300)
        assert tabs.tabText(tabs.currentIndex()) == "pCubeShape1"
        assert "initialShadingGroup" in [tabs.tabText(i) for i in range(tabs.count())]
        result = 0
    finally:
        if graph is not None:
            graph.window().deleteLater()
        QTimer.singleShot(300, lambda: QApplication.exit(result))


cmds.polyCube(name="pCube1")
cmds.select("initialShadingGroup", noExpand=True)
mel.eval("HypergraphDGWindow;")
cmds.select("pCube1")
mel.eval("AttributeEditor;")
QTimer.singleShot(1200, check_selection)
