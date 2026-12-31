# In a fresh scene run python("exec(open('app/tests/graph_filter_selection.py').read())");
# The check opens the Graph Editor and exits the application.
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QMenu
import aztek.cmds as cmds
import aztek.mel as mel


def check_filter_selection():
    result = 1
    try:
        widgets = QApplication.allWidgets()
        canvas = next(w for w in widgets if w.objectName() == "graphCanvas" and w.isVisible())
        channels = next(w for w in widgets if w.objectName() == "graphChannelList" and w.isVisible())
        remove = next(a for w in widgets if isinstance(w, QMenu) for a in w.actions()
                      if a.text() == "Peak Removal Filter")
        QTest.mouseClick(channels, Qt.LeftButton, Qt.NoModifier, QPoint(70, 12))
        QTest.keyClick(canvas, Qt.Key_A)
        # Frame All centres frame 5 and adds 12% above and below the range under the ruler.
        peak = QPoint(canvas.width() // 2, round(20 + (canvas.height() - 20) * 0.12 / 1.24))
        QTest.mouseClick(canvas, Qt.LeftButton, Qt.NoModifier, peak)
        remove.trigger()
        assert cmds.keyframe("filterBox.tx", q=True, timeChange=True) == [i for i in range(11) if i != 5]
        assert cmds.keyframe("filterBox.ty", q=True, timeChange=True) == list(range(11))
        cmds.undo()
        QTest.qWait(100)
        QTest.mouseClick(canvas, Qt.LeftButton, Qt.NoModifier, peak)
        # The second curve has its low point at frame 8, three frames to the right.
        low = QPoint(round(canvas.width() * 8.8 / 11.6), round(20 + (canvas.height() - 20) * 1.12 / 1.24))
        QTest.mouseClick(canvas, Qt.LeftButton, Qt.ShiftModifier, low)
        remove.trigger()
        times = cmds.keyframe("filterBox.tx", q=True, timeChange=True)
        assert times == [i for i in range(11) if i != 5], times
        times = cmds.keyframe("filterBox.ty", q=True, timeChange=True)
        assert times == [i for i in range(11) if i != 8], times
        cmds.undo()
        assert cmds.keyframe("filterBox.ty", q=True, timeChange=True) == list(range(11))
        assert cmds.keyframe("filterBox.tx", q=True, timeChange=True) == list(range(11))
        QTest.qWait(100)
        QTest.mouseClick(canvas, Qt.LeftButton, Qt.NoModifier, peak)
        QTest.mouseClick(canvas, Qt.LeftButton, Qt.NoModifier, QPoint(canvas.width() // 3, canvas.height() // 3))
        remove.trigger()
        times = cmds.keyframe("filterBox.tx", q=True, timeChange=True)
        # The two neighbours between each pair of spikes also exceed the median tolerance.
        assert times == [0, 1, 9, 10], times
        assert cmds.keyframe("filterBox.ty", q=True, timeChange=True) == [0, 1, 9, 10]
        result = 0
    finally:
        QApplication.exit(result)


cmds.polyCube(name="filterBox")
for frame in range(11):
    cmds.setKeyframe("filterBox.tx", time=frame, value=10 if frame in (2, 5, 8) else 0)
    cmds.setKeyframe("filterBox.ty", time=frame, value=-10 if frame in (2, 5, 8) else 0)
cmds.select("filterBox")
mel.eval("GraphEditor;")
QTimer.singleShot(1500, check_filter_selection)
