#!/usr/bin/env python3
"""Playback runtime checks: one-shot exact end sync, shell timer intervals and live playback option changes.

Usage: audio_playback.py build/Aztek/AppRun

Runs offscreen with no audio nodes, so the engine follows its fallback clock and never opens real hardware.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_audio_playback_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")

DRIVER = r"""
import os, traceback
from PySide6 import QtWidgets, QtCore
from PySide6.QtTest import QTest
import maya.cmds as cmds

RESULT = os.environ["AUDIO_PLAYBACK_RESULT"]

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

def near(a, b, eps=1e-6):
    return abs(a - b) <= eps

def window():
    app = QtWidgets.QApplication.instance()
    return next(w for w in app.topLevelWidgets() if w.metaObject().className() == "az::MainWindow")

def play_timer_status():
    w = window()
    for t in w.findChildren(QtCore.QTimer):
        try:
            if t.objectName() == "playTimer":
                return (bool(t.isActive()), int(t.interval()))
        except RuntimeError:
            pass
    return (False, None)

def finish():
    log("DONE " + ("FAIL" if failed else "PASS"))
    os._exit(1 if failed else 0)

def phase_once():
    try:
        # Query path: a fast one-shot finishes between shell refreshes; play -q -state must sync the exact end.
        cmds.file(new=True, force=True)
        cmds.playbackOptions(minTime=1, maxTime=3, loop="once", playbackSpeed=10, maxPlaybackSpeed=0)
        cmds.currentTime(1)
        cmds.play(state=True, forward=True)
        QTest.qWait(500)
        now = float(cmds.currentTime(query=True))
        status = cmds.aztekSoundEngineStatus()
        check("fast Once ends on the exact range end (query sync path)", near(now, 3.0, 1e-6) and status["playing"] is False and near(float(status["frame"]), 3.0, 1e-6), (now, status))

        # Timer path: the range lasts longer than a shell refresh so the playback timer drives it to the end.
        cmds.playbackOptions(playbackSpeed=1, maxPlaybackSpeed=0)
        cmds.currentTime(1)
        cmds.play(state=True, forward=True)
        QTest.qWait(800)
        now = float(cmds.currentTime(query=True))
        status = cmds.aztekSoundEngineStatus()
        check("timed Once ends on the exact range end (timer path)", near(now, 3.0, 1e-6) and status["playing"] is False and near(float(status["frame"]), 3.0, 1e-6), (now, status))
        timer = play_timer_status()
        check("playback timer stops after the settled Once end", not timer[0], timer)
        cmds.playbackOptions(minTime=1, maxTime=120, loop="continuous", playbackSpeed=1, maxPlaybackSpeed=0)
        QtCore.QTimer.singleShot(200, phase_timing)
    except Exception:
        global failed
        failed = True
        log("FAIL phase_once " + traceback.format_exc())
        finish()

def phase_timing():
    try:
        # Max Real-time (Play Every Frame capped at the scene rate) must not skip alternate timer ticks.
        cmds.file(new=True, force=True)
        cmds.playbackOptions(minTime=1, maxTime=1000000, loop="continuous", playbackSpeed=0, maxPlaybackSpeed=24)
        cmds.currentTime(1)
        cmds.play(state=True, forward=True)
        QTest.qWait(250)
        timer = play_timer_status()
        status = cmds.aztekSoundEngineStatus()
        check("Max Real-time timer interval rounds up to 42 ms at 24 fps", timer[0] and timer[1] == 42 and status.get("perFrame") is True, (timer, status.get("perFrame")))
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(700)
        t1 = float(cmds.currentTime(query=True))
        delta_cap = t1 - t0
        check("Max Real-time advances about 24 frames a second without half-tick skipping", 11.0 <= delta_cap <= 30.0, delta_cap)

        # maxPlaybackSpeed is frames per second: 12 caps at 12 fps even in a 24 fps scene.
        cmds.playbackOptions(maxPlaybackSpeed=12)
        QTest.qWait(250)
        timer = play_timer_status()
        check("maxPlaybackSpeed 12 gives an 84 ms timer", timer[0] and timer[1] == 84, timer)
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(600)
        t1 = float(cmds.currentTime(query=True))
        delta_12 = t1 - t0
        check("maxPlaybackSpeed 12 advances about 12 frames a second", 3.0 <= delta_12 <= 12.0, delta_12)

        # Live transition to Free: timer must become 0 ms and advance every frame as fast as possible.
        cmds.playbackOptions(playbackSpeed=0, maxPlaybackSpeed=0)
        QTest.qWait(250)
        timer = play_timer_status()
        check("live change to Play Every Frame sets a 0 ms timer", timer[0] and timer[1] == 0, timer)
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(300)
        t1 = float(cmds.currentTime(query=True))
        delta_free = t1 - t0
        check("live Free playback advances with every event-loop tick", delta_free > 20.0, delta_free)

        # Live transition back to real time: stale 0 ms timer must be replaced with the 42 ms poll interval.
        cmds.playbackOptions(playbackSpeed=1, maxPlaybackSpeed=0)
        QTest.qWait(250)
        timer = play_timer_status()
        check("live change back to real time clears the 0 ms spin timer", timer[0] and timer[1] == 42, timer)
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(300)
        t1 = float(cmds.currentTime(query=True))
        delta_rt = t1 - t0
        check("live real-time playback advances at the scene rate", 1.5 <= delta_rt <= 30.0, delta_rt)

        # Fractional real-time speed 0.25 is NOT Play Every Frame: it keeps a 167 ms real-time timer, not a 0 ms spin.
        cmds.playbackOptions(playbackSpeed=0.25, maxPlaybackSpeed=0)
        QTest.qWait(250)
        timer = play_timer_status()
        status = cmds.aztekSoundEngineStatus()
        check("speed 0.25 keeps a real-time 167 ms timer and perFrame false",
              timer[0] and timer[1] == 167 and status.get("perFrame") is False, (timer, status.get("perFrame")))
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(800)
        t1 = float(cmds.currentTime(query=True))
        delta_quarter = t1 - t0
        check("speed 0.25 advances at a quarter of the scene rate", 1.5 <= delta_quarter <= 9.0, delta_quarter)

        cmds.playbackOptions(playbackSpeed=1, maxPlaybackSpeed=0)
        QTest.qWait(250)

        # Live frame-rate change: interval and engine both follow the new fps while playing.
        cmds.playbackOptions(framesPerSecond=48)
        QTest.qWait(250)
        timer = play_timer_status()
        check("live frame-rate change updates the timer to 21 ms at 48 fps", timer[0] and timer[1] == 21, timer)
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(300)
        t1 = float(cmds.currentTime(query=True))
        delta_48 = t1 - t0
        check("live 48 fps playback advances at the new rate", delta_48 >= 7.0, delta_48)

        cmds.play(state=False)
        QTest.qWait(150)
        timer = play_timer_status()
        check("stop leaves no active playback timer", not timer[0], timer)
        cmds.playbackOptions(framesPerSecond=24, minTime=1, maxTime=120, loop="continuous", playbackSpeed=1, maxPlaybackSpeed=0)
        cmds.currentTime(1)

        # Fractional current times use the same rounding for the current-frame spin box as the Time Slider (10.6 -> 11,
        # not truncation to 10).
        cmds.currentTime(10.6)
        QTest.qWait(150)
        spin = [x for x in QtWidgets.QApplication.instance().allWidgets() if x.objectName() == "timeCurrentSpin"][0]
        check("fractional current time rounds the spin box consistently with the Time Slider", spin.value() == 11, spin.value())
        cmds.currentTime(1)
        QTest.qWait(100)

        # The Playback Speed menu preference "Max Real-time" passes the scene frame rate (24 fps), not 1 fps.
        w = window()
        invoked = w.metaObject().invokeMethod(w, "make_time_slider_menu")
        popup = w.property("timeSliderMenu") if invoked else None
        def find_action(menu, label):
            for a in menu.actions():
                if a.text() == label:
                    return a
                if a.menu():
                    hit = find_action(a.menu(), label)
                    if hit is not None:
                        return hit
            return None
        max_real = find_action(popup, "Play Every Frame, Max Real-time") if popup is not None else None
        if max_real is not None:
            max_real.trigger()
            QTest.qWait(200)
            sp = float(cmds.playbackOptions(query=True, playbackSpeed=True))
            mp = float(cmds.playbackOptions(query=True, maxPlaybackSpeed=True))
            check("Max Real-time preference passes the scene frame rate as maxPlaybackSpeed", near(sp, 0.0, 1e-9) and near(mp, 24.0, 1e-9), (sp, mp))
        else:
            check("Max Real-time preference passes the scene frame rate as maxPlaybackSpeed", False, invoked)
        if popup is not None:
            popup.hide()

        # Max Real-time cap follows a Time Unit change 24 -> 25 fps instead of staying at the old 24 fps cap, and
        # the menu marks Max Real-time only when the cap matches the scene rate.
        fps = [x for x in QtWidgets.QApplication.instance().allWidgets() if x.objectName() == "fpsBox"][0]
        i25 = fps.findData(25.0)
        if i25 < 0:
            i25 = 1
        fps.setCurrentIndex(i25)
        fps.activated.emit(i25)
        QTest.qWait(250)
        fps_now = float(cmds.playbackOptions(query=True, framesPerSecond=True))
        sp = float(cmds.playbackOptions(query=True, playbackSpeed=True))
        mp = float(cmds.playbackOptions(query=True, maxPlaybackSpeed=True))
        invoked = w.metaObject().invokeMethod(w, "make_time_slider_menu")
        popup2 = w.property("timeSliderMenu") if invoked else None
        mr2 = find_action(popup2, "Play Every Frame, Max Real-time") if popup2 is not None else None
        check("Time Unit 24->25 moves the Max Real-time cap to 25 and keeps the menu checked",
              near(fps_now, 25.0) and near(sp, 0.0) and near(mp, 25.0, 1e-9) and mr2 is not None and mr2.isChecked(),
              (fps_now, sp, mp, bool(mr2 and mr2.isChecked())))
        if popup2 is not None:
            popup2.hide()
        cmds.currentTime(1)
        cmds.play(state=True, forward=True)
        QTest.qWait(250)
        timer = play_timer_status()
        status = cmds.aztekSoundEngineStatus()
        check("25 fps Max Real-time timer is 40 ms and per-frame capped",
              timer[0] and timer[1] == 40 and status.get("perFrame") is True and near(float(status.get("fps", 0)), 25.0),
              (timer, status.get("perFrame"), status.get("fps")))
        t0 = float(cmds.currentTime(query=True))
        QTest.qWait(600)
        t1 = float(cmds.currentTime(query=True))
        delta_25 = t1 - t0
        check("25 fps Max Real-time advances near 25 frames a second", 8.0 <= delta_25 <= 25.0, delta_25)
        cmds.play(state=False)
        QTest.qWait(150)
        # Restore 24 fps and the Real-time preference; the cap and menu follow back.
        fps.setCurrentIndex(0)
        fps.activated.emit(0)
        QTest.qWait(200)
        invoked = w.metaObject().invokeMethod(w, "make_time_slider_menu")
        popup3 = w.property("timeSliderMenu") if invoked else None
        real = find_action(popup3, "Real-time") if popup3 is not None else None
        if real is not None:
            real.trigger()
        if popup3 is not None:
            popup3.hide()
        QTest.qWait(150)
        sp = float(cmds.playbackOptions(query=True, playbackSpeed=True))
        mp = float(cmds.playbackOptions(query=True, maxPlaybackSpeed=True))
        check("restoring 24 fps and Real-time restores playback speed 1 and an unlimited cap", near(sp, 1.0, 1e-9) and near(mp, 0.0, 1e-9), (sp, mp))
        cmds.playbackOptions(playbackSpeed=1, maxPlaybackSpeed=0)
        QTest.qWait(100)
        finish()
    except Exception:
        failed = True
        log("FAIL phase_timing " + traceback.format_exc())
        finish()

QtCore.QTimer.singleShot(500, phase_once)
"""

open(driver, "w").write(DRIVER)
env = dict(os.environ)
env["XDG_CONFIG_HOME"] = work
env["XDG_DATA_HOME"] = work
env["AZTEK_PREFS"] = os.path.join(work, "prefs")
env["AZTEK_APP_DIR"] = os.path.join(work, "app")
env["AUDIO_PLAYBACK_RESULT"] = result
env["QT_QPA_PLATFORM"] = "offscreen"
r = subprocess.run([BIN, "--script", driver], env=env, timeout=90)
try:
    text = open(result).read()
except FileNotFoundError:
    sys.exit("the app wrote no result")
print(text)
if "DONE PASS" not in text:
    sys.exit(1)
