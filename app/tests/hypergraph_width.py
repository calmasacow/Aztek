# In a fresh scene with isolated preferences. This check exits the application.
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtGui import QFontMetricsF
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication
import aztek.cmds as cmds
import aztek.mel as mel


def check_width():
    result = 1
    graph = None
    try:
        graph = next(w for w in QApplication.allWidgets() if w.objectName() == "nodeEditor" and w.isVisible())
        # Beyond the old right port, still inside the long title. The next column must move too.
        title = graph.font()
        title.setBold(True)
        target_x = round(20 + QFontMetricsF(title, graph).horizontalAdvance(source) + 16 + 90)
        for x, expected in [(240, source), (300, source), (target_x + 220, target), (240, source)]:
            QTest.mouseClick(graph, Qt.LeftButton, Qt.NoModifier, QPoint(x, 31))
            QTest.qWait(100)
            assert cmds.ls(selection=True) == [expected]
        QTest.keyClick(graph, Qt.Key_F)
        QTest.qWait(100)
        cmds.select(clear=True)
        QTest.mouseClick(graph, Qt.LeftButton, Qt.NoModifier, graph.rect().center())
        assert cmds.ls(selection=True) == [source]
        result = 0
    finally:
        if graph is not None:
            graph.window().deleteLater()
        QTimer.singleShot(300, lambda: QApplication.exit(result))


source = cmds.createNode("multiplyDivide", name="reallyLongMultiplyDivideNodeNameForTheHypergraphWidthTest")
target = cmds.createNode("multiplyDivide", name="target")
attr = "aVeryLongConnectedInputAttributeForTheHypergraphWidthTest"
cmds.addAttr(target, longName=attr, attributeType="double")
cmds.connectAttr(source + ".outputX", target + "." + attr)
cmds.select(target)
mel.eval("HypergraphDGWindow;")
QTimer.singleShot(1200, check_width)
