#!/usr/bin/env python3
"""Move, Rotate and Scale Step Snap regression check (issue #2175).

Usage: move_step_snap.py build/aztek

Creates a cube, drives Tool Settings' Step Snap controls and middle-drags the viewport manipulator. A non-zero
Preferences step value and a stale context step value must leave all three tools free while Step Snap is Off.
Relative and Absolute snapping must reach the drags, and toggling Off again releases them.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = Path(tempfile.mkdtemp(prefix="aztek_move_step_snap_"))
prefs = work / "prefs"
config = work / "config/aztek/Aztek.conf"
config.parent.mkdir(parents=True)
config.write_text("[prefs]\ntheme=classic\nfontSize=12\nstepMove=3.0\nstepRotate=20.0\nstepScale=2.0\n")
result = work / "result.txt"
driver = work / "driver.py"
mel = work / "driver.mel"

driver.write_text(r'''
import os
import traceback
from PySide6 import QtCore, QtGui, QtWidgets
from PySide6.QtTest import QTest
import aztek.mel as mel

RESULT = os.environ["STEP_SNAP_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []

def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")

def check(name, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail != "" else ""))
    if not ok:
        failures.append(name)

def mel_q(expr):
    return mel.eval(expr + ";")

def window():
    return next(w for w in app.topLevelWidgets() if w.metaObject().className() == "az::MainWindow")

def viewport(w):
    return next(v for v in w.findChildren(QtWidgets.QWidget)
                if v.isVisible() and v.metaObject().className() == "az::ViewportWidget")

def multiple_of(v, step, tol=1e-3):
    return abs(v / step - round(v / step)) < tol

def cube_vals():
    return (float(mel_q("getAttr cube.tx")), float(mel_q("getAttr cube.ty")), float(mel_q("getAttr cube.tz")),
            float(mel_q("getAttr cube.rx")), float(mel_q("getAttr cube.ry")), float(mel_q("getAttr cube.rz")),
            float(mel_q("getAttr cube.sx")), float(mel_q("getAttr cube.sy")), float(mel_q("getAttr cube.sz")))

def reset_cube():
    mel_q("setAttr cube.tx 0; setAttr cube.ty 0; setAttr cube.tz 0; "
          "setAttr cube.rx 0; setAttr cube.ry 0; setAttr cube.rz 0; "
          "setAttr cube.sx 1; setAttr cube.sy 1; setAttr cube.sz 1; select -r cube;")
    app.processEvents()

def send(view, kind, x, y, button, buttons):
    local = QtCore.QPointF(float(x), float(y))
    glob = QtCore.QPointF(view.mapToGlobal(QtCore.QPoint(int(x), int(y))))
    ev = QtGui.QMouseEvent(kind, local, glob, button, buttons, QtCore.Qt.NoModifier)
    QtWidgets.QApplication.sendEvent(view, ev)
    app.processEvents()

def drag_middle(w, dx, dy, steps=4):
    v = viewport(w)
    v.setFocus()
    app.processEvents()
    x0, y0 = v.width() * 0.22, v.height() * 0.22
    send(v, QtCore.QEvent.MouseButtonPress, x0, y0, QtCore.Qt.MiddleButton, QtCore.Qt.MiddleButton)
    for i in range(1, steps + 1):
        send(v, QtCore.QEvent.MouseMove, x0 + dx * i / steps, y0 + dy * i / steps, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
    send(v, QtCore.QEvent.MouseButtonRelease, x0 + dx, y0 + dy, QtCore.Qt.MiddleButton, QtCore.Qt.NoButton)
    QTest.qWait(180)

def drag_rotate(w, dx=120, dy=0, steps=4):
    v = viewport(w)
    v.setFocus()
    app.processEvents()
    x0, y0 = v.width() * 0.5, v.height() * 0.5 + 140.0
    send(v, QtCore.QEvent.MouseButtonPress, x0, y0, QtCore.Qt.MiddleButton, QtCore.Qt.MiddleButton)
    for i in range(1, steps + 1):
        send(v, QtCore.QEvent.MouseMove, x0 + dx * i / steps, y0 + dy * i / steps, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
    send(v, QtCore.QEvent.MouseButtonRelease, x0 + dx, y0 + dy, QtCore.Qt.MiddleButton, QtCore.Qt.NoButton)
    QTest.qWait(180)

def tool(name):
    mel.eval(name + "Tool;")
    QTest.qWait(180)

def widgets(w):
    mode = w.findChild(QtWidgets.QComboBox, "stepSnapMode")
    size = w.findChild(QtWidgets.QDoubleSpinBox, "stepSnapSize")
    return mode, size

def ui_mode(w, text):
    mode, _ = widgets(w)
    check("Step Snap mode selector has " + text, mode is not None and mode.findText(text) >= 0,
          [mode.itemText(i) for i in range(mode.count())] if mode else None)
    if mode is not None:
        mode.setCurrentIndex(mode.findText(text))
        mode.activated.emit(mode.currentIndex())
    QTest.qWait(140)

def ui_size(w, value):
    _, size = widgets(w)
    if size is not None:
        size.setValue(value)
    QTest.qWait(140)

def start(w):
    w.resize(2560, 1440)
    app.processEvents()
    w.show()
    for _ in range(30):
        app.processEvents()
        QTest.qWait(50)
    mel_q("file -new")
    mel_q("polyCube -n cube; select -r cube;")
    mel_q("manipMoveContext -e -ah 0 Move; manipRotateContext -e -ah 1 Rotate; manipScaleContext -e -ah 0 Scale;")
    QTest.qWait(200)

try:
    w = window()
    start(w)
    mode, size = widgets(w)
    check("Tool Settings Step Snap controls exist",
          mode is not None and size is not None and
          [mode.itemText(i) for i in range(mode.count())] == ["Off", "Relative", "Absolute"],
          [mode.itemText(i) for i in range(mode.count())] if mode else None)

    # Saved non-zero Preferences steps must not arm snapping while the context says Off.
    check("saved Preferences step values are present",
          float(QtCore.QSettings().value("prefs/stepMove", 0.0)) == 3.0 and
          float(QtCore.QSettings().value("prefs/stepRotate", 0.0)) == 20.0 and
          float(QtCore.QSettings().value("prefs/stepScale", 0.0)) == 2.0)

    # ---- Move ----
    tool("Move")
    mode, size = widgets(w)
    ui_mode(w, "Relative")
    ui_size(w, 2.5)
    check("Move Relative mode reaches the context",
          mel_q("manipMoveContext -q -snap Move") is True and
          mel_q("manipMoveContext -q -snapRelative Move") is True and
          abs(float(mel_q("manipMoveContext -q -snapValue Move")) - 2.5) < 1e-6,
          (mel_q("manipMoveContext -q -snap Move"), mel_q("manipMoveContext -q -snapRelative Move"),
           mel_q("manipMoveContext -q -snapValue Move")))
    reset_cube()
    drag_middle(w, 137, 0)
    x = cube_vals()[0]
    check("Move Relative drag steps by 2.5", abs(x) > 1e-4 and multiple_of(x, 2.5), x)

    ui_mode(w, "Absolute")
    check("Move Absolute mode clears Relative in the context",
          mel_q("manipMoveContext -q -snap Move") is True and
          mel_q("manipMoveContext -q -snapRelative Move") is False)
    reset_cube()
    mel_q("setAttr cube.tx 0.3;")
    drag_middle(w, 137, 0)
    x = cube_vals()[0]
    check("Move Absolute drag lands on a 2.5 world step",
          multiple_of(x, 2.5) and not multiple_of(x - 0.3, 2.5), x)

    # Off with a stale saved context step and a non-zero Preferences step leaves the drag free.
    ui_mode(w, "Off")
    check("Move Off mode keeps the saved step but turns snapping off",
          mel_q("manipMoveContext -q -snap Move") is False and
          abs(float(mel_q("manipMoveContext -q -snapValue Move")) - 2.5) < 1e-6 and
          abs(float(QtCore.QSettings().value("prefs/stepMove", 0.0)) - 3.0) < 1e-6)
    mel_q("manipMoveContext -e -snapValue 2.5 Move;")
    QTest.qWait(120)
    reset_cube()
    drag_middle(w, 173, 0)
    x = cube_vals()[0]
    check("Move drag stays free with Step Snap Off despite saved steps",
          abs(x) > 1e-4 and not multiple_of(x, 2.5) and not multiple_of(x, 3.0), x)
    # Re-showing the Move page must not re-arm the saved step while Off.
    tool("Rotate")
    tool("Move")
    reset_cube()
    drag_middle(w, 173, 0)
    x = cube_vals()[0]
    check("Move stays free after leaving and returning to its page while Off",
          abs(x) > 1e-4 and not multiple_of(x, 2.5) and not multiple_of(x, 3.0), x)

    # ---- Rotate ----
    tool("Rotate")
    ui_mode(w, "Relative")
    ui_size(w, 30)
    check("Rotate Relative mode reaches the context",
          mel_q("manipRotateContext -q -snap Rotate") is True and
          mel_q("manipRotateContext -q -snapRelative Rotate") is True and
          abs(float(mel_q("manipRotateContext -q -snapValue Rotate")) - 30) < 1e-6,
          (mel_q("manipRotateContext -q -snap Rotate"), mel_q("manipRotateContext -q -snapRelative Rotate"),
           mel_q("manipRotateContext -q -snapValue Rotate")))
    reset_cube()
    drag_rotate(w, 120, 0)
    ry = cube_vals()[4]
    check("Rotate Relative drag steps by 30 degrees", abs(ry) > 1e-3 and multiple_of(ry, 30), ry)
    ui_mode(w, "Absolute")
    check("Rotate Absolute mode clears Relative", mel_q("manipRotateContext -q -snapRelative Rotate") is False)
    ui_mode(w, "Off")
    mel_q("manipRotateContext -e -snapValue 30 Rotate;")
    QTest.qWait(100)
    check("Rotate Off leaves the saved step and saves off",
          mel_q("manipRotateContext -q -snap Rotate") is False and
          abs(float(mel_q("manipRotateContext -q -snapValue Rotate")) - 30) < 1e-6 and
          abs(float(QtCore.QSettings().value("prefs/stepRotate", 0.0)) - 20.0) < 1e-6)
    reset_cube()
    drag_rotate(w, 120, 0)
    ry = cube_vals()[4]
    check("Rotate drag stays free with Step Snap Off despite saved steps",
          abs(ry) > 1e-3 and not multiple_of(ry, 30) and not multiple_of(ry, 20), ry)

    # ---- Scale ----
    tool("Scale")
    ui_mode(w, "Relative")
    ui_size(w, 0.5)
    check("Scale Relative mode reaches the context",
          mel_q("manipScaleContext -q -snap Scale") is True and
          mel_q("manipScaleContext -q -snapRelative Scale") is True and
          abs(float(mel_q("manipScaleContext -q -snapValue Scale")) - 0.5) < 1e-6,
          (mel_q("manipScaleContext -q -snap Scale"), mel_q("manipScaleContext -q -snapRelative Scale"),
           mel_q("manipScaleContext -q -snapValue Scale")))
    reset_cube()
    drag_middle(w, 90, 0)
    sx = cube_vals()[6]
    check("Scale Relative drag snaps to 0.5 steps", abs(sx - 1.0) > 1e-4 and multiple_of(sx, 0.5), sx)
    ui_mode(w, "Absolute")
    check("Scale Absolute mode clears Relative", mel_q("manipScaleContext -q -snapRelative Scale") is False)
    ui_mode(w, "Off")
    mel_q("manipScaleContext -e -snapValue 0.5 Scale;")
    QTest.qWait(100)
    check("Scale Off leaves the saved step and saves off",
          mel_q("manipScaleContext -q -snap Scale") is False and
          abs(float(mel_q("manipScaleContext -q -snapValue Scale")) - 0.5) < 1e-6 and
          abs(float(QtCore.QSettings().value("prefs/stepScale", 0.0)) - 2.0) < 1e-6)
    reset_cube()
    drag_middle(w, 90, 0)
    sx = cube_vals()[6]
    check("Scale drag stays free with Step Snap Off despite saved steps",
          abs(sx - 1.0) > 1e-4 and not multiple_of(sx, 0.5) and not multiple_of(sx, 2.0), sx)

    check("no check failures", not failures, failures)
except Exception:
    log("FAIL exception " + traceback.format_exc())
finally:
    log("DONE " + ("PASS" if not failures else "FAIL"))
    app.quit()

QtCore.QTimer.singleShot(700, lambda: None)
''')

mel.write_text('python("exec(open(\'%s\').read())");\n' % driver.as_posix())
env = dict(os.environ, STEP_SNAP_RESULT=str(result), QT_QPA_PLATFORM="offscreen",
           XDG_CONFIG_HOME=str(work / "config"), XDG_DATA_HOME=str(work / "data"),
           AZTEK_PREFS=str(prefs), AZTEK_APP_DIR=str(work / "app"))
log_path = work / "app.log"
with open(log_path, "w") as log:
    try:
        subprocess.run([BIN, "--script", str(mel)], env=env, stdout=log, stderr=log, timeout=60, check=False)
    except subprocess.TimeoutExpired:
        pass
try:
    lines = result.read_text().splitlines()
except OSError:
    lines = []
print("\n".join(lines))
if not lines or lines[-1] != "DONE PASS":
    print("app log:", (log_path.read_text())[-2000:])
print("move_step_snap: " + ("PASS" if lines and lines[-1] == "DONE PASS" else "FAIL") + " (" + str(work) + ")")
sys.exit(0 if lines and lines[-1] == "DONE PASS" else 1)
