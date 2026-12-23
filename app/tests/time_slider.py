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
        # A key at the playhead and a key away from it should both be narrow.
        for frame in (3, 6):
            x = round(8 + (frame - 1) * (image.width() - 16) / 10)
            red = sum(image.pixelColor(i, image.height() - 6).name() == "#cc2828"
                      for i in range(x - 10, x + 10))
            assert 1 <= red <= 3, (frame, red)
        status = 0
    finally:
        QApplication.exit(status)


def setup():
    cmds.playbackOptions(minTime=1, maxTime=11)
    node = cmds.createNode("transform")
    cmds.select(node)
    for frame in (3, 6):
        cmds.setKeyframe(node, attribute="translateX", time=frame, value=frame)
    cmds.currentTime(6)
    QTimer.singleShot(500, check_ticks)


QTimer.singleShot(1000, setup)
