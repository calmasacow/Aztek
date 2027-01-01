#!/usr/bin/env python3
"""The Trax Editor Soundtrack and the frame-rate path: multi-track drawing and edits, mute, bounded trim, delete,
shift-marquee selection, scene reset and the Time Unit control.

Usage: trax_soundtrack.py build/Aztek/AppRun

Runs the built app offscreen, drives drag/trim/mute/delete/marquee actions on the Soundtrack and checks the scene
results and the engine clock. Exits 0 when every check passes.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_trax_soundtrack_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")

DRIVER = r'''
import math, os, struct, traceback, wave
from PySide6 import QtWidgets, QtCore
from PySide6.QtTest import QTest
import maya.cmds as cmds
import maya.mel as mel

WORK = os.environ["TRAX_SOUND_WORK"]
RESULT = os.environ["TRAX_SOUND_RESULT"]

def log(s):
    with open(RESULT, "a") as f:
        f.write(str(s) + "\n")
    print(s, flush=True)

failed = False
def check(what, ok, detail=""):
    global failed
    if not ok:
        failed = True
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail != "" else ""))

def wav(name, freq, seconds=1.0, rate=8000, amp=0.3):
    path = os.path.join(WORK, name)
    w = wave.open(path, "wb")
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate)
    w.writeframes(b"".join(struct.pack("<h", int(math.sin(i * freq * math.tau / rate) * amp * 32767)) for i in range(int(rate * seconds))))
    w.close()
    return path

def near(a, b, eps=1e-6):
    return abs(a - b) <= eps

def setup():
    try:
        a = wav("trax_a.wav", 330.0)
        b = wav("trax_b.wav", 550.0)
        cmds.file(new=True, force=True)
        cmds.playbackOptions(minTime=1, maxTime=48, loop="continuous")
        cmds.sound(file=a, offset=1, track=0, name="lead")
        cmds.sound(file=b, offset=3, track=1, name="step")
        cmds.currentTime(1)
        mel.eval("TraxEditor;")
        cmds.clipEditor("clipEditor1", edit=True, frameRange=[0, 40])
        QtCore.QTimer.singleShot(500, phase_trax)
    except Exception:
        log("FAIL setup " + traceback.format_exc())
        QtWidgets.QApplication.exit(1)

def geometry(canvas):
    # clipEditor frameRange 0..40 frames across the canvas right of the 110 px label margin.
    width = max(400.0, float(canvas.width()))
    tpp = max(400.0, width) * 0.9 / 40.0
    t0 = 0.0 - 40.0 * 0.05
    return tpp, (lambda frame: 110.0 + (frame - t0) * tpp)

def phase_trax():
    try:
        app = QtWidgets.QApplication.instance()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        edit_sound = None
        for bar in app.allWidgets():
            if not isinstance(bar, QtWidgets.QMenuBar):
                continue
            for act in bar.actions():
                if act.text() == "Edit" and act.menu():
                    hit = next((x for x in act.menu().actions() if x.text() == "Sound" and x.menu()), None)
                    if hit is not None:
                        edit_sound = hit.menu()
        check("Trax top Edit menu has a Sound submenu at startup", edit_sound is not None)
        tpp, x_of = geometry(canvas)
        # Rows: no character, so track 0 is y 0..26, track 1 is 26..52, track 2 is 52..78.
        before_shot = os.path.join(WORK, "trax_soundtrack.png")
        canvas.grab().save(before_shot)
        # Drag lead from track 0 frame 10 to track 2, five frames later.
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(10)), 12))
        QTest.mouseMove(canvas, QtCore.QPoint(int(x_of(15)), 64))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(15)), 64))
        QTest.qWait(250)
        track = cmds.sound("lead", query=True, track=True)
        offset = cmds.sound("lead", query=True, offset=True)
        check("dragging moves a sound in time and to another track", track == 2 and near(offset, 6.0, 0.01), (track, offset))

        # Select and toggle mute with M.
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(offset + 2)), 64))
        QTest.keyClick(canvas, QtCore.Qt.Key_M)
        QTest.qWait(200)
        check("M mutes the selected sound", cmds.sound("lead", query=True, mute=True) is True)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(offset + 2)), 64))
        QTest.keyClick(canvas, QtCore.Qt.Key_M)
        QTest.qWait(200)
        check("M unmutes it again", cmds.sound("lead", query=True, mute=True) is False)

        # Set a short source range, then drag its right edge past the WAV's 24-frame length: sourceEnd grows from
        # 20 to the file's 24 and length from 8 to 12 (an actual change, not just a pass-through bound).
        app.processEvents()
        cmds.sound("lead", edit=True, sourceStart=12, sourceEnd=20)
        QTest.qWait(200)
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        off = cmds.sound("lead", query=True, offset=True)
        length_before = cmds.sound("lead", query=True, length=True)
        end = off + length_before
        right = int(x_of(end)) - 3
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right, 56))
        QTest.mouseMove(canvas, QtCore.QPoint(right + 220, 56))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right + 220, 56))
        QTest.qWait(250)
        se = cmds.sound("lead", query=True, sourceEnd=True)
        length = cmds.sound("lead", query=True, length=True)
        check("right trim grows sourceEnd to the WAV length and actually changes it",
              near(length_before, 8.0, 1e-4) and near(se, 24.0, 0.05) and near(length, 12.0, 0.05), (length_before, se, length))

        # Drag the right edge left again: sourceEnd and length shrink.
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        end = off + length
        right = int(x_of(end)) - 3
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right, 56))
        QTest.mouseMove(canvas, QtCore.QPoint(right - 120, 56))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right - 120, 56))
        QTest.qWait(250)
        se2 = cmds.sound("lead", query=True, sourceEnd=True)
        length2 = cmds.sound("lead", query=True, length=True)
        check("right trim shorter changes sourceEnd and length", se2 < 23.5 and length2 < 11.5 and length2 >= 1.0 - 1e-6, (se2, length2))

        # Drag far past the start: a sound keeps at least one source frame, never an empty or inverted range.
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        end = off + length2
        right = int(x_of(end)) - 3
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right, 56))
        QTest.mouseMove(canvas, QtCore.QPoint(right - 1200, 56))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right - 1200, 56))
        QTest.qWait(250)
        se3 = cmds.sound("lead", query=True, sourceEnd=True)
        length3 = cmds.sound("lead", query=True, length=True)
        ss3 = cmds.sound("lead", query=True, sourceStart=True)
        check("right trim refuses an empty source range", near(se3, ss3 + 1.0, 1e-4) and near(length3, 1.0, 1e-4), (ss3, se3, length3))

        # A raw negative sourceStart is clamped by the Trax query to the file start; right trim must grow from the
        # effective end (12), not from sourceStart + length = 0.
        app.processEvents()
        cmds.sound("lead", edit=True, sourceStart=-12, sourceEnd=12)
        QTest.qWait(250)
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        off_neg = float(cmds.sound("lead", query=True, offset=True))
        right = int(x_of(off_neg + 12.0)) - 3
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right, 56))
        QTest.mouseMove(canvas, QtCore.QPoint(right + 120, 56))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right + 120, 56))
        QTest.qWait(250)
        se_neg = float(cmds.sound("lead", query=True, sourceEnd=True))
        off_after = float(cmds.sound("lead", query=True, offset=True))
        length_neg = float(cmds.sound("lead", query=True, length=True))
        check("negative sourceStart is clamped so right trim grows from the effective end",
              se_neg > 12.5 and near(off_after, off_neg, 0.05) and near(length_neg, se_neg, 0.05),
              (off_neg, off_after, se_neg, length_neg))

        # Delete the selected sound.
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(off + 0.5)), 64))
        QTest.keyClick(canvas, QtCore.Qt.Key_Delete)
        QTest.qWait(250)
        check("Delete removes the selected sound", "lead" not in cmds.ls(type="audio") and "step" in cmds.ls(type="audio"), cmds.ls(type="audio"))
        QtCore.QTimer.singleShot(200, phase_marquee)
    except Exception:
        log("FAIL phase_trax " + traceback.format_exc())
        QtWidgets.QApplication.exit(1)

def phase_marquee():
    try:
        app = QtWidgets.QApplication.instance()
        b = os.path.join(WORK, "trax_b.wav")
        cmds.sound(file=b, offset=5, track=0, name="ghost")
        cmds.polyCube(name="hero")
        cmds.setKeyframe("hero.tx", time=1, value=0)
        cmds.setKeyframe("hero.tx", time=24, value=10)
        cmds.character("hero.tx", name="hero_c")
        cmds.clip("hero_c", name="walk", startTime=1, endTime=24)
        cmds.clipEditor("clipEditor1", edit=True, frameRange=[0, 40])
        QTest.qWait(300)
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        # Select the Soundtrack sound on row 0 (below the character header and its one track row: y 44..70).
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(8)), 58))
        QTest.qWait(150)
        scheduler = cmds.ls(type="clipScheduler")[0]
        # Shift-marquee the character clip on its track row (y 19..41), which must take selection away from the sound.
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, QtCore.QPoint(int(x_of(0)), 22))
        QTest.mouseMove(canvas, QtCore.QPoint(int(x_of(26)), 40))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier, QtCore.QPoint(int(x_of(26)), 40))
        QTest.qWait(200)
        QTest.keyClick(canvas, QtCore.Qt.Key_Delete)
        QTest.qWait(250)
        rows = cmds.clipSchedule(scheduler, query=True)
        check("shift-marquee clip selection clears the sound selection so Delete removes the clip",
              "ghost" in cmds.ls(type="audio") and len(rows) == 0, (cmds.ls(type="audio"), rows))

        # Re-add a character clip, select the sound, then press A (select all clips). Delete must remove the
        # selected clips, not the sound that was selected before A.
        cmds.clip("hero_c", name="walk2", startTime=1, endTime=24)
        QTest.qWait(300)
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        QTest.mouseClick(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(8)), 58))
        QTest.qWait(150)
        QTest.keyClick(canvas, QtCore.Qt.Key_A)
        QTest.qWait(150)
        QTest.keyClick(canvas, QtCore.Qt.Key_Delete)
        QTest.qWait(250)
        rows = cmds.clipSchedule(scheduler, query=True)
        check("Key_A select-all clears the sound selection so Delete removes clips, not the sound",
              "ghost" in cmds.ls(type="audio") and len(rows) == 0, (cmds.ls(type="audio"), rows))

        # A press on a character clip must not leave grabbed_ set for the next Soundtrack trim: a stale clip scale
        # would otherwise halve the drag distance used by Soundtrack source-end trimming.
        cmds.clip("hero_c", name="walk3", startTime=1, endTime=24)
        cmds.clipSchedule("hero_c", edit=True, name="walk3", scale=2.0)
        QTest.qWait(300)
        app.processEvents()
        canvas = [w for w in app.allWidgets() if w.objectName() == "traxCanvas"][0]
        tpp, x_of = geometry(canvas)
        before_len = float(cmds.sound("ghost", query=True, length=True))
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(x_of(5)), 22))
        right = int(x_of(29)) - 3
        QTest.mousePress(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right, 58))
        QTest.mouseMove(canvas, QtCore.QPoint(right - 120, 58))
        QTest.mouseRelease(canvas, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(right - 120, 58))
        QTest.qWait(250)
        after_se = float(cmds.sound("ghost", query=True, sourceEnd=True))
        check("sound trim starts with a fresh grabbed state after a character clip press", after_se < before_len - 4.0, (before_len, after_se))
        QtCore.QTimer.singleShot(200, phase_fps)
    except Exception:
        log("FAIL phase_marquee " + traceback.format_exc())
        QtWidgets.QApplication.exit(1)

def phase_fps():
    try:
        app = QtWidgets.QApplication.instance()
        a = os.path.join(WORK, "trax_a.wav")
        cmds.file(new=True, force=True)
        cmds.playbackOptions(minTime=1, maxTime=48, loop="continuous")
        cmds.sound(file=a, offset=10, sourceStart=12, sourceEnd=24, track=0, name="tone")
        cmds.polyCube(name="retimeHero")
        cmds.setKeyframe("retimeHero.tx", time=1.0, value=0.0, inTangentType="linear", outTangentType="linear")
        cmds.setKeyframe("retimeHero.tx", time=24.0, value=10.0, inTangentType="linear", outTangentType="linear")
        cmds.character("retimeHero.tx", name="retimeChar")
        cmds.clip("retimeChar", name="walk", startTime=1.0, endTime=24.0)
        cmds.currentTime(12.0)
        pose_before = float(cmds.getAttr("retimeHero.tx"))
        QTest.qWait(150)
        fps = [w for w in app.allWidgets() if w.objectName() == "fpsBox"][0]
        fps.setCurrentIndex(1)
        fps.activated.emit(1)
        QTest.qWait(250)
        rate = float(cmds.playbackOptions(query=True, framesPerSecond=True))
        off = float(cmds.sound("tone", query=True, offset=True))
        ss = float(cmds.sound("tone", query=True, sourceStart=True))
        se = float(cmds.sound("tone", query=True, sourceEnd=True))
        check("Time Unit change retimes sounds with the timeline", near(rate, 25.0) and near(off, 10.0 * 25.0 / 24.0, 1e-4) and near(ss, 12.0 * 25.0 / 24.0, 1e-4) and near(se, 25.0, 1e-4), (rate, off, ss, se))
        row = cmds.clipSchedule("retimeChar", query=True)[0].split(",")
        clip_start, clip_ss, clip_se = float(row[2]), float(row[3]), float(row[4])
        check("Time Unit change retimes scheduled character clips with the timeline",
              near(clip_start, 1.0 * 25.0 / 24.0, 1e-4) and near(clip_ss, 1.0 * 25.0 / 24.0, 1e-4) and near(clip_se, 24.0 * 25.0 / 24.0, 1e-4),
              (clip_start, clip_ss, clip_se))
        now_after = float(cmds.currentTime(query=True))
        pose_after = float(cmds.getAttr("retimeHero.tx"))
        check("retimed character clip still plays the same pose at the same seconds",
              near(now_after, 12.0 * 25.0 / 24.0, 1e-4) and near(pose_after, pose_before, 1e-4), (now_after, pose_before, pose_after))
        status = cmds.aztekSoundEngineStatus()
        check("engine transport follows the frame rate", near(float(status["fps"]), 25.0, 1e-6), status)
        fps.setCurrentIndex(0)
        fps.activated.emit(0)
        QTest.qWait(250)
        off2 = float(cmds.sound("tone", query=True, offset=True))
        row2 = cmds.clipSchedule("retimeChar", query=True)[0].split(",")
        check("changing the Time Unit back restores the frame position and clip times",
              near(float(cmds.playbackOptions(query=True, framesPerSecond=True)), 24.0) and near(off2, 10.0, 1e-4) and near(float(row2[2]), 1.0, 1e-4) and near(float(row2[4]), 24.0, 1e-4),
              (off2, row2))
        log("DONE " + ("FAIL" if failed else "PASS"))
        os._exit(1 if failed else 0)
    except Exception:
        log("FAIL phase_fps " + traceback.format_exc())
        os._exit(1)

QtCore.QTimer.singleShot(400, setup)
'''

open(driver, "w").write(DRIVER)
env = dict(os.environ)
env["XDG_CONFIG_HOME"] = work
env["XDG_DATA_HOME"] = work
env["AZTEK_PREFS"] = os.path.join(work, "prefs")
env["AZTEK_APP_DIR"] = os.path.join(work, "app")
env["TRAX_SOUND_RESULT"] = result
env["TRAX_SOUND_WORK"] = work
env["QT_QPA_PLATFORM"] = "offscreen"
r = subprocess.run([BIN, "--script", driver], env=env, timeout=90)
try:
    text = open(result).read()
except FileNotFoundError:
    sys.exit("the app wrote no result")
print(text)
if "DONE PASS" not in text:
    sys.exit(1)
