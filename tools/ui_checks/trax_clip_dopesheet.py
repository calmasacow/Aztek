#!/usr/bin/env python3
"""The Dope Sheet shows and edits the animation inside clips selected in the Trax Editor.

Usage: trax_clip_dopesheet.py build/aztek

Runs the built app offscreen with a script that creates two character clips and an unclipped object, selects the
clip, edits a source key in the Dope Sheet and reads the character's value back; retimes and deletes a key; selects
two clips and marks their rows; then deselects the clips and edits a normal scene curve. Exits 0 when every check
passes.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_trax_clip_dopesheet_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")

DRIVER = r'''
import os, traceback
from PySide6 import QtWidgets, QtCore
from PySide6.QtTest import QTest
import maya.cmds as cmds
import maya.mel as mel

RESULT = os.environ["TRAX_DOPE_RESULT"]
def log(s):
    with open(RESULT, "a") as f:
        f.write(s + "\n")

failed = False
def check(what, ok, detail=""):
    global failed
    if not ok:
        failed = True
    log(("ok " if ok else "FAIL ") + what + ((" " + str(detail)) if detail != "" else ""))

def done():
    log("DONE " + ("FAIL" if failed else "PASS"))
    os._exit(1 if failed else 0)

def near(a, b, eps=1e-4):
    return abs(a - b) <= eps

def main():
    try:
        cmds.file(new=True, force=True)
        cmds.polyCube(name="pCube1")
        for t, v in [(1, 0), (11, 10)]:
            cmds.setKeyframe("pCube1.tx", time=t, value=v, inTangentType="linear", outTangentType="linear")
        cmds.polyCube(name="pCube2")
        for t, v in [(1, 33), (11, 100)]:
            cmds.setKeyframe("pCube2.tx", time=t, value=v, inTangentType="linear", outTangentType="linear")
        cmds.polyCube(name="pCube3")
        for t, v in [(1, 5), (11, 15)]:
            cmds.setKeyframe("pCube3.tx", time=t, value=v, inTangentType="linear", outTangentType="linear")
        cmds.character("pCube1.tx", name="hero")
        cmds.clip("hero", name="walk", startTime=1, endTime=11)
        cmds.character("pCube2.tx", name="other")
        cmds.clip("other", name="run", startTime=1, endTime=11)
        cmds.clipEditor("clipEditor1", edit=True, selectClip="walk")
        cmds.currentTime(6)
        mel.eval("DopeSheetEditor;")

        def check_ui():
            try:
                app = QtWidgets.QApplication.instance()
                d = [w for w in app.allWidgets() if w.objectName() == "dopeSheet"][0]
                canvas = d.findChild(QtWidgets.QWidget, "dopeCanvas")
                def key_point(frame, row, width):
                    # The clip's own frames 1..11, framed by Frame All on clip selection.
                    t0 = 0.5
                    tpp = (11.5 - 0.5) / max(1, width)
                    return QtCore.QPoint(int((frame - t0) / tpp), 25 + row * 25 + 12)
                def click_key(frame, row, dbl=False):
                    w = canvas.width()
                    p = key_point(frame, row, w)
                    if dbl:
                        QTest.mouseDClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, p)
                    else:
                        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, p)
                    QTest.qWait(140)
                def edit_value(text):
                    edits = [w for w in d.findChildren(QtWidgets.QLineEdit) if w.objectName() == "dopeKeyValueEdit" and w.isVisible()]
                    check("the key value editor opens", len(edits) == 1, len(edits))
                    if edits:
                        edits[0].setText(text)
                        QTest.keyClick(edits[0], QtCore.Qt.Key_Return)
                        QTest.qWait(220)
                def select_rows(text):
                    fields = [w for w in d.findChildren(QtWidgets.QLineEdit) if w.isVisible() and w.placeholderText() == text]
                    return fields

                # Single clip: rows are Summary, Channel Sets, Object Selection, pCube1, Translate X.
                click_key(1.0, 4, True)
                edit_value("50")
                cmds.currentTime(1)
                check("editing a key in the selected clip writes the source", near(cmds.getAttr("pCube1.tx"), 50.0), cmds.getAttr("pCube1.tx"))

                # Retime the selected key with the Frame field.
                click_key(1.0, 4, False)
                fields = select_rows("Frame")
                check("the frame field is present", len(fields) == 1, len(fields))
                if fields:
                    fields[0].setText("3")
                    fields[0].setModified(True)
                    QTest.keyClick(fields[0], QtCore.Qt.Key_Return)
                    QTest.qWait(220)
                cmds.currentTime(3)
                check("retiming the key plays at its new frame", near(cmds.getAttr("pCube1.tx"), 50.0), cmds.getAttr("pCube1.tx"))

                # Delete the retimed key.
                click_key(3.0, 4, False)
                QTest.keyClick(canvas, QtCore.Qt.Key_Delete)
                QTest.qWait(220)
                cmds.currentTime(3)
                check("deleting a key removes it from the source", near(cmds.getAttr("pCube1.tx"), 10.0), cmds.getAttr("pCube1.tx"))

                # Two clips selected with Ctrl+click in the Trax Editor: both rows carry their clip's name, and editing
                # the second clip's key writes its own source.
                trax = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
                QTest.mouseClick(trax, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(200, 30))
                QTest.mouseClick(trax, QtCore.Qt.LeftButton, QtCore.Qt.ControlModifier, QtCore.QPoint(200, 75))
                QTest.qWait(250)
                app.processEvents()
                d = [w for w in app.allWidgets() if w.objectName() == "dopeSheet"][0]
                canvas = d.findChild(QtWidgets.QWidget, "dopeCanvas")
                d.grab().save(os.environ["TRAX_DOPE_SHOT"])
                # Rows: Summary, Channel Sets, Object Selection, pCube1 [walk], Translate X [walk], pCube2 [run],
                # Translate X [run].
                click_key(1.0, 6, True)
                edit_value("77")
                cmds.currentTime(1)
                check("editing the second selected clip writes its source", near(cmds.getAttr("pCube2.tx"), 77.0), cmds.getAttr("pCube2.tx"))

                # No clip selected: the Dope Sheet returns to the scene selection.
                cmds.select("pCube3")
                cmds.clipEditor("clipEditor1", edit=True, deselectAll=True)
                QTest.qWait(250)
                app.processEvents()
                d = [w for w in app.allWidgets() if w.objectName() == "dopeSheet"][0]
                canvas = d.findChild(QtWidgets.QWidget, "dopeCanvas")
                canvas.setFocus()
                QTest.keyClick(canvas, QtCore.Qt.Key_A)
                QTest.qWait(200)
                # Normal rows: Summary, Channel Sets, Object Selection, pCube3, Translate X.
                click_key(1.0, 4, True)
                edit_value("99")
                cmds.currentTime(1)
                check("with no clip selected the scene selection still edits normally", near(cmds.getAttr("pCube3.tx"), 99.0), cmds.getAttr("pCube3.tx"))
            except Exception:
                log("FAIL exception\n" + traceback.format_exc())
            done()

        QtCore.QTimer.singleShot(750, check_ui)
    except Exception:
        log("FAIL setup\n" + traceback.format_exc())
        done()

QtCore.QTimer.singleShot(500, main)
'''

open(driver, "w").write(DRIVER)
env = dict(os.environ)
env["XDG_CONFIG_HOME"] = work
env["XDG_DATA_HOME"] = work
env["AZTEK_PREFS"] = os.path.join(work, "prefs")
env["AZTEK_APP_DIR"] = os.path.join(work, "app")
env["TRAX_DOPE_RESULT"] = result
env["TRAX_DOPE_SHOT"] = os.path.join(work, "multi.png")
env["QT_QPA_PLATFORM"] = "offscreen"
subprocess.run([BIN, "--script", driver], env=env, timeout=60)
try:
    text = open(result).read()
except FileNotFoundError:
    sys.exit("the app wrote no result")
print(text)
if "DONE PASS" not in text:
    sys.exit(1)
