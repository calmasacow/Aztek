"""Run with --script in an isolated Aztek session. Set CHECK_RESULT for the test log.

An imager's colour keeps its exact numbers: editing one channel, in the picker or in its field, leaves the others on the
plug as they were, past the three decimals the fields show.
"""
import os
import traceback
import maya.cmds as cmds
import maya.mel as mel
from PySide6.QtCore import QTimer, Qt, QPoint
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QComboBox, QDialog, QDoubleSpinBox, QPushButton, QSlider

HELD = (0.654321, 0.123456, 0.000412)


def near(got, want):
    assert all(abs(a - b) < 1e-7 for a, b in zip(got, want)), f"{got}, not {want}"


def widget(kind, tip):
    return next(w for w in QApplication.allWidgets() if isinstance(w, kind) and w.isVisible() and w.toolTip() == tip)


def pick(plug, edits, accept=True):
    """Opens the picker from the plug's swatch, types into its fields and closes it."""
    failed = []

    def drive():
        dialog = QApplication.activeModalWidget()
        try:
            dialog.findChild(QComboBox, "colorScale").setCurrentIndex(0)
            for name, value in edits.items():
                dialog.findChild(QDoubleSpinBox, "color" + name).setValue(value)
                channel = ("Red", "Green", "Blue").index(name)
                assert abs(cmds.getAttr(plug)[0][channel] - value) < 1e-7, (cmds.getAttr(plug), value)
        except Exception:
            failed.append(traceback.format_exc())
        dialog.done(QDialog.Accepted if accept and not failed else QDialog.Rejected)

    QTimer.singleShot(300, drive)
    widget(QPushButton, plug).click()
    assert not failed, failed[0]


def check():
    try:
        plug = grade + ".mainGain"

        def reset():
            cmds.setAttr(plug, *HELD)
            QTest.qWait(300)

        def held():
            return cmds.getAttr(plug)[0]

        reset()
        near(held(), HELD)

        pick(plug, {"Red": 0.234567})
        near(held(), (0.234567, HELD[1], HELD[2]))

        reset()
        pick(plug, {"Red": 0.0004})
        near(held(), (0.0004, HELD[1], HELD[2]))

        reset()
        pick(plug, {})
        near(held(), HELD)
        pick(plug, {"Green": 0.5}, accept=False)
        near(held(), HELD)

        # Typed in the red field beside the swatch.
        widget(QDoubleSpinBox, plug + "R").setValue(0.25)
        near(held(), (0.25, HELD[1], HELD[2]))

        # The slider scales all three alike.
        reset()
        slider = widget(QSlider, plug)
        middle = slider.height() // 2
        QTest.mousePress(slider, Qt.LeftButton, Qt.NoModifier, QPoint(slider.width() // 4, middle))
        QTest.mouseRelease(slider, Qt.LeftButton, Qt.NoModifier, QPoint(slider.width() // 4, middle))
        got = held()
        assert abs(got[0] - HELD[0]) > 1e-3, "the slider moved nothing"
        near([x / got[0] for x in got], [x / HELD[0] for x in HELD])
        message = "PASS"
    except Exception:
        message = traceback.format_exc()
    with open(os.environ["CHECK_RESULT"], "w") as stream:
        stream.write(message)
    QApplication.exit(0 if message == "PASS" else 1)


grade = cmds.createNode("aiImagerColorCorrect")
cmds.connectAttr(grade + ".message", "defaultHaroldRenderOptions.imagers[0]")
mel.eval("RenderViewWindow;")
QTimer.singleShot(1300, check)
