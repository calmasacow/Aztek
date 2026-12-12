#!/usr/bin/env python3
"""preferencesWnd opens the native Preferences window on the category it was asked for.

Usage: preferences_category.py build/aztek [shots dir]

Runs the built app on the current display with a script that opens Preferences on ViewCube, closes it, then asks
preferencesWnd for Animation and reads the category list the window selected. The window's own page is left on a
different category, so a handler that ignores the requested category (or reads the boolean answer as an int) shows
ViewCube/Interface instead of Animation. No xdotool: the script drives the widgets itself. Exits 0 when the window
lands on Animation.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
SHOTS = sys.argv[2] if len(sys.argv) > 2 else None
work = tempfile.mkdtemp(prefix="aztek_prefs_category_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
shot = os.path.join(SHOTS or work, "preferences_category.png")
os.makedirs(os.path.dirname(shot), exist_ok=True)

DRIVER = r'''
import maya.cmds as cmds
import maya.mel as mel
import os, traceback
RESULT = os.environ["PREFS_CATEGORY_RESULT"]
SHOT = os.environ["PREFS_CATEGORY_SHOT"]
open(RESULT, "w").write("RUNNING\n")

def log(s):
    with open(RESULT, "a") as f:
        f.write(s + "\n")

def check(what, ok, detail=""):
    log(("ok " if ok else "FAIL ") + what + ((" " + str(detail)) if detail else ""))

try:
    from PySide6.QtCore import QTimer
    from PySide6.QtWidgets import QApplication, QDialog, QListWidget

    def prefs_dialog():
        for w in QApplication.instance().topLevelWidgets():
            if isinstance(w, QDialog) and w.isVisible() and w.windowTitle() == "Preferences":
                return w
        return None

    def selected(d):
        cats = d.findChild(QListWidget)
        item = cats.currentItem() if cats is not None else None
        return item.text() if item is not None else ""

    state = {"dialog": None}

    def poll(cond, then, fail_what, tries=40):
        if cond():
            then()
        elif tries <= 0:
            check(fail_what, False)
            log("DONE FAIL")
            QApplication.instance().quit()
        else:
            QTimer.singleShot(50, lambda: poll(cond, then, fail_what, tries - 1))

    def second():
        try:
            d = prefs_dialog()
            check("a Preferences window is open", d is not None)
            if d is not None:
                state["page"] = selected(d)
                d.grab().save(SHOT)
                d.close()
        except Exception:
            log("FAIL second\n" + traceback.format_exc())
        poll(lambda: prefs_dialog() is None, third, "the first Preferences window closes")

    def third():
        try:
            check("the requested optionVar is consumed", cmds.optionVar(exists="preferencesRequestedCategory") == 0)
            mel.eval('preferencesWnd "animation";')
        except Exception:
            log("FAIL third\n" + traceback.format_exc())
        poll(lambda: prefs_dialog() is not None, fourth, "preferencesWnd opens the window again")

    def fourth():
        try:
            d = prefs_dialog()
            page = selected(d) if d is not None else ""
            check("the window opened on the saved page first", state.get("page") == "ViewCube", state.get("page"))
            check("preferencesWnd animation selects Animation", page == "Animation", page)
            if d is not None:
                d.grab().save(SHOT)
                d.close()
        except Exception:
            log("FAIL fourth\n" + traceback.format_exc())
        failed = "FAIL" in open(RESULT).read()
        with open(RESULT, "a") as f:
            f.write("DONE " + ("FAIL" if failed else "PASS") + "\n")
        QApplication.instance().quit()

    def first():
        try:
            mel.eval('preferencesWnd "viewcube";')
        except Exception:
            log("FAIL first\n" + traceback.format_exc())
        poll(lambda: prefs_dialog() is not None, second, "preferencesWnd opens Preferences on ViewCube")

    QTimer.singleShot(600, first)
    QTimer.singleShot(25000, QApplication.instance().quit)
except Exception:
    with open(RESULT, "a") as f:
        f.write("FAIL setup\n" + traceback.format_exc() + "\nDONE FAIL\n")
'''

open(driver, "w").write(DRIVER)
env = dict(os.environ)
env["XDG_CONFIG_HOME"] = work
env["XDG_DATA_HOME"] = work
env["PREFS_CATEGORY_RESULT"] = result
env["PREFS_CATEGORY_SHOT"] = shot
if "DISPLAY" not in env and "WAYLAND_DISPLAY" not in env:
    # No X server: the offscreen platform still shows the widgets and their selection to the script.
    env["QT_QPA_PLATFORM"] = "offscreen"
else:
    env["QT_QPA_PLATFORM"] = "xcb"
subprocess.run([BIN, "-geometry", "1200x800+0+0", "--script", driver], env=env, timeout=90)
try:
    text = open(result).read()
except FileNotFoundError:
    sys.exit("the app wrote no result")
print(text)
if "DONE PASS" not in text:
    sys.exit(1)
