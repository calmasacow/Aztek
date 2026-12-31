# Run in a fresh workspace at scale 1 via --script with a MEL file containing
# python("exec(open('app/tests/time_slider.py').read())");
from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication
import aztek.cmds as cmds


def check_ticks():
    status = 1
    try:
        slider = next(w for w in QApplication.allWidgets() if w.objectName() == "timeSlider")
        image = slider.grab().toImage()
        # Keys are always red and breakdowns light green, and their ticks span the whole ruler height.
        for frame, color in ((3, "#cc2828"), (6, "#cc2828"), (8, "#aac67a")):
            x = round((frame - 1) / 10.0 * image.width())
            for y in (1, image.height() // 2, image.height() - 2):
                ticks = sum(image.pixelColor(i, y).name() == color for i in range(x - 6, x + 7))
                assert 1 <= ticks <= 3, (frame, y, ticks)
        # The opaque bookmark band should stop at the playhead and resume after it.
        mid = image.width() // 2
        assert image.pixelColor(mid - 10, 2).name() == "#ff00ff"
        assert image.pixelColor(mid, 2).name() != "#ff00ff"
        assert image.pixelColor(mid + 10, 2).name() == "#ff00ff"
        cmds.currentTime(11)
        QTimer.singleShot(500, check_right_edge)
        status = 0
    finally:
        if status:
            QApplication.exit(status)


def check_right_edge():
    status = 1
    try:
        slider = next(w for w in QApplication.allWidgets() if w.objectName() == "timeSlider")
        image = slider.grab().toImage()
        # At the last frame the label fits only to the left of the marker.
        x = image.width() - 8
        background = image.pixelColor(x - 30, 8)
        assert any(image.pixelColor(i, y) != background
                   for i in range(x - 25, x - 4)
                   for y in range(7, image.height() - 11))
        status = 0
    finally:
        QApplication.exit(status)


def setup():
    cmds.playbackOptions(minTime=1, maxTime=11)
    bookmark = cmds.createNode("timeSliderBookmark")
    cmds.setAttr(bookmark + ".timeRangeStart", 5)
    cmds.setAttr(bookmark + ".timeRangeStop", 7)
    cmds.setAttr(bookmark + ".color", 1.0, 0.0, 1.0)
    node = cmds.createNode("transform")
    cmds.select(node)
    for frame in (3, 6):
        cmds.setKeyframe(node, attribute="translateX", time=frame, value=frame)
    cmds.setKeyframe(node, attribute="translateX", time=8, value=8, breakdown=True)
    cmds.currentTime(6)
    QTimer.singleShot(500, check_ticks)


QTimer.singleShot(1000, setup)
