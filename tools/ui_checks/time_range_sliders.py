#!/usr/bin/env python3
"""Time Slider and Range Slider check (issue #2175), driven through the built app's embedded Qt.

Usage: time_range_sliders.py build/aztek

Exercises the compact Classic layout, two outer range fields, transport controls, scrubbing, range dragging,
inline MinTime/MaxTime editing, right-click menus (including disabled entries with "Not implemented yet"), Time
Display, full-height fixed red and light green key ticks, theme propagation for Classic, custom and system-font
preferences, the Character Set and Anim Layer selectors with their editors and create paths, and the Time Slider
selection overlay, handles and badges, live move and proportional scaling with fractional dashed ticks, and Snap.
Runs with QT_QPA_PLATFORM=offscreen when no window manager is available. Exits 0 when every check passes.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = Path(tempfile.mkdtemp(prefix="aztek_time_sliders_"))
prefs = work / "prefs"
config = work / "config/aztek/Aztek.conf"
config.parent.mkdir(parents=True)
config.write_text("[prefs]\ntheme=classic\nfontSize=12\nplaybackLoop=Once\nplaybackSpeed=Play every frame\nkeyTicks=Selected\n")
themes_dir = prefs / "themes"
themes_dir.mkdir(parents=True)
custom = {
    "id": "user-slider-check",
    "name": "Slider Check",
    "colours": {
        "window": "#243648", "chrome": "#1c2b38", "base": "#101e2c", "alt": "#23384c",
        "menu": "#2c4054", "button": "#3a5268", "hover": "#4a6379", "hi": "#ff2299",
        "hitext": "#ffffff", "text": "#d8e8f5", "bright": "#ffffff", "dim": "#9ab2c6",
        "disabled": "#62788c", "border": "#07121d", "handle": "#4a6379",
        "light": "#688096", "shadow": "#0a1622",
    },
    "font": ["DejaVu Serif"],
    "pointSize": 11,
    "menuItalic": False,
    "menuBold": False,
    "fill": "flat",
    "bevel": "single",
    "radius": 7,
    "border": 2,
    "tabs": "boxed",
    "arrows": "triangle",
    "scrollbar": "standard",
    "padding": 5,
    "buttons": "soft",
    "frames": "line",
    "titles": "auto",
}
(themes_dir / "user-slider-check.json").write_text(json.dumps(custom))
result = work / "result.json"
driver = work / "driver.py"
mel = work / "driver.mel"

driver.write_text(r'''
import json
import os
import traceback
from PySide6 import QtCore, QtGui, QtWidgets
from PySide6.QtGui import QAction
from PySide6.QtTest import QTest
import aztek.mel as mel

RESULT = os.environ["AZTEK_SLIDER_RESULT"]
open(RESULT, "w").close()
app = QtWidgets.QApplication.instance()
failures = []
report = {}
menus = []
keep = []

def check(name, ok, detail=""):
    if not ok:
        failures.append(name + ((" " + str(detail)) if detail else ""))
    with open(RESULT, "a") as f:
        f.write(("ok   " if ok else "FAIL ") + name + ((" " + str(detail)) if detail else "") + "\n")

def finish():
    with open(RESULT, "a") as f:
        f.write("DONE " + ("PASS" if not failures else "FAIL") + "\n")
    app.exit(0)

def mel_q(expr):
    return mel.eval(expr + ";")

def window():
    return next(w for w in app.topLevelWidgets() if w.metaObject().className() == "az::MainWindow")

def find_menu_actions(menu, out=None):
    out = [] if out is None else out
    for a in menu.actions():
        out.append(a)
        if a.menu():
            find_menu_actions(a.menu(), out)
    return out

def pixel(widget, x, y):
    img = widget.grab().toImage()
    return img.pixelColor(min(max(0, x), img.width() - 1), min(max(0, y), img.height() - 1)).name().lower()

def step_through(stages, i=0):
    if i >= len(stages):
        finish()
        return
    with open(RESULT, "a") as f:
        f.write("STAGE " + stages[i].__name__ + "\n")
    try:
        stages[i](lambda: QtCore.QTimer.singleShot(60, lambda: step_through(stages, i + 1)))
    except Exception:
        failures.append("stage " + stages[i].__name__ + " exception")
        with open(RESULT, "a") as f:
            f.write("FAIL stage " + stages[i].__name__ + " " + traceback.format_exc() + "\n")
        finish()

def open_menu(w, method, prop, inspect, done):
    # The slot builds the same menu the right-click handler pops; inspecting it directly avoids a modal loop under
    # offscreen. The built menu is stored on a Q_PROPERTY so Python can inspect it.
    try:
        invoked = w.metaObject().invokeMethod(w, method)
        popup = w.property(prop)
        menus.append(popup)
        check("menu builder " + method, bool(invoked and popup is not None))
        if popup is not None:
            inspect(popup)
            popup.hide()
    except Exception:
        failures.append("menu exception " + traceback.format_exc())
        with open(RESULT, "a") as f:
            f.write("FAIL menu exception " + traceback.format_exc() + "\n")
    QtCore.QTimer.singleShot(50, done)

def setup(done):
    w = window()
    w.resize(2560, 1440)
    app.processEvents()
    import shiboken6
    state = {"cur": None, "stable": 0}
    def poll():
        cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
        if cur is not None and shiboken6.isValid(cur):
            ptr = shiboken6.getCppPointer(cur)[0]
            state["stable"] = state["stable"] + 1 if state["cur"] == ptr else 0
            state["cur"] = ptr
            if state["stable"] >= 25:
                done()
                return
        else:
            state["cur"] = None
            state["stable"] = 0
        QtCore.QTimer.singleShot(100, poll)
    QtCore.QTimer.singleShot(300, poll)

def layout(done):
    w = window()
    tr = w.findChild(QtWidgets.QWidget, "timeSliderRow")
    rr = w.findChild(QtWidgets.QWidget, "rangeSliderRow")
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    rs = w.findChild(QtWidgets.QWidget, "rangeSlider")
    cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
    play = w.findChild(QtWidgets.QToolBar, "playback")
    check("rows and sliders exist", all([tr, rr, ts, rs, cur, play]))
    def rel_x(widget):
        return widget.mapTo(tr, QtCore.QPoint(0, 0)).x()
    check("ruler spans the left, current field then transport on the right",
          rel_x(ts) < rel_x(cur) < rel_x(play),
          (rel_x(ts), rel_x(cur), rel_x(play)))
    check("Time Slider is the compact reference row height",
          ts.height() == 34 and tr.height() == 34 and
          ts.width() == 2226 and cur.width() == 51 and abs(play.width() - 215) <= 2 and
          rel_x(cur) == 2235 and rel_x(play) == 2321 and rel_x(play) + play.width() == 2536 and
          cur.mapTo(tr, QtCore.QPoint(0, 0)).y() == 7 and play.mapTo(tr, QtCore.QPoint(0, 0)).y() == 7,
          (ts.height(), ts.width(), cur.width(), rel_x(cur), rel_x(play), play.width(),
           cur.mapTo(tr, QtCore.QPoint(0, 0)).y(), play.mapTo(tr, QtCore.QPoint(0, 0)).y()))
    toolbox = w.findChild(QtWidgets.QDockWidget, "toolboxDock")
    toolbar = w.findChild(QtWidgets.QToolBar, "toolbox")
    check("Tool Box is a vertical dock column",
          toolbox is not None and toolbar is not None and toolbox.width() == 34 and
          toolbar.height() > 500 and toolbar.height() > toolbar.width() * 4,
          (toolbox.width(), toolbar.width(), toolbar.height()) if toolbox and toolbar else None)
    tips = [a.toolTip() for a in play.actions()]
    check("eight transport controls in reference order", tips == [
        "Go to Start of Playback Range", "Step Back One Frame", "Step Back One Key",
        "Play Backwards", "Play Forwards", "Step Forward One Key", "Step Forward One Frame",
        "Go to End of Playback Range"], tips)
    check("transport icons are drawn", all(not a.icon().isNull() and
          not a.icon().pixmap(16, 16).isNull() for a in play.actions()))
    fields = w.findChildren(QtWidgets.QSpinBox, "rangeField")
    check("only the two outer animation-range fields exist",
          len(fields) == 2 and [f.toolTip() for f in fields] == [
              "Animation Start Time", "Animation End Time"],
          [(f.toolTip(), f.isVisible()) for f in fields])
    check("range field values match playbackOptions",
          len(fields) == 2 and
          [f.value() for f in fields] == [int(float(mel_q('playbackOptions -q -ast'))),
                                          int(float(mel_q('playbackOptions -q -aet')))],
          [f.value() for f in fields])
    settings = QtCore.QSettings()
    # No playback range fields show with the preference absent, and no extra fields are created.
    check("absent playback-range-fields preference adds no extra fields",
          all(f.isVisible() for f in fields) and
          not settings.value("prefs/rangePlaybackFields", False) and
          [f.toolTip() for f in fields] == ["Animation Start Time", "Animation End Time"],
          [(f.toolTip(), f.isVisible()) for f in fields])
    def check_no_fields_toggle(popup):
        check("Range Slider menu has no Playback Range Fields toggle",
              find_action(popup, "Playback Range Fields") is None,
              [a.text() for a in find_menu_actions(popup)])
    def after_fields_hidden():
        check("only two range fields remain in order",
              len(fields) == 2 and all(f.isVisible() and f.width() == 51 and f.height() == 20 for f in fields) and
              fields[0].x() < fields[1].x() and
              fields[0].x() < rs.x() and fields[1].x() > rs.x() + rs.width(),
              [(f.x(), f.width(), f.height(), f.isVisible()) for f in fields])
        order = [(c.objectName(), c.x()) for c in rr.children()
                 if isinstance(c, QtWidgets.QWidget) and c.isVisible() and c.objectName() in
                 ("rangeSlider", "rangeField", "sliderBookmark", "characterSetBox", "animLayerBox", "fpsBox", "sliderLoopButton")]
        check("range bar and controls in order", [o[0] for o in sorted(order, key=lambda o: o[1])] ==
              ["rangeField", "rangeSlider", "rangeField", "sliderBookmark", "characterSetBox",
               "animLayerBox", "fpsBox", "sliderLoopButton"], order)
        check("Range Slider geometry at 2560 width",
              len(fields) == 2 and fields[0].width() == 51 and abs(rs.width() - 1706) <= 2 and
              fields[1].width() == 51 and fields[0].x() == 1 and
              fields[1].x() + fields[1].width() == 1825 and
              rs.x() == 60 and rs.x() + rs.width() == 1766,
              (fields[0].width(), fields[0].x(), rs.width(), rs.x(), fields[1].x(), fields[1].width()))
        bm = w.findChild(QtWidgets.QToolButton, "sliderBookmark")
        check("bookmark button carries a drawn icon", bm is not None and not bm.icon().isNull() and bm.width() == 22)
        check("key tick and auto key controls exist",
              w.findChild(QAction, "autoKey") is not None)
        char_box = w.findChild(QtWidgets.QComboBox, "characterSetBox")
        layer_box = w.findChild(QtWidgets.QComboBox, "animLayerBox")
        right_buttons = [w.findChild(QtWidgets.QToolButton, n) for n in
                         ("sliderCutView", "sliderSound", "sliderClock", "sliderRightButton")]
        check("character and animation-layer selectors match reference widths",
              char_box is not None and layer_box is not None and
              all(x.isEnabled() and x.width() == 98 and x.height() == 20 for x in (char_box, layer_box)) and
              char_box.currentText() == "No Character Set" and layer_box.currentText() == "No Anim Layer" and
              all(x.toolTip() != "Not implemented yet" for x in (char_box, layer_box)) and
              all(x.font().family() == app.font().family() and x.font().pointSizeF() <= app.font().pointSizeF()
                  for x in (char_box, layer_box)),
              [(x.objectName(), x.currentText(), x.width(), x.height(), x.font().family(), x.font().pointSizeF(),
                x.toolTip()) for x in (char_box, layer_box) if x is not None])
        check("unimplemented range controls present, greyed out and drawn",
              all(b is not None and not b.isEnabled() and b.toolTip() == "Not implemented yet" and
                  not b.icon().isNull() for b in right_buttons),
              [(b.objectName(), b.icon().isNull()) for b in right_buttons if b is not None])
        loop_button = w.findChild(QtWidgets.QToolButton, "sliderLoopButton")
        check("looping button carries a drawn icon", loop_button is not None and not loop_button.icon().isNull())
        check("fields use theme font", cur.font() == app.font(), (cur.font().family(), app.font().family()))
        check("startup playbackLoop=Once survives refresh",
              mel_q("playbackOptions -q -loop").lower() == "once" and
              w.findChild(QtWidgets.QComboBox, "loopBox").currentText() == "Once" and
              settings.value("prefs/playbackLoop") == "Once",
              (mel_q("playbackOptions -q -loop"), w.findChild(QtWidgets.QComboBox, "loopBox").currentText(),
               settings.value("prefs/playbackLoop")))
        check("startup playbackSpeed=Play every frame reaches host and combo",
              float(mel_q("playbackOptions -q -playbackSpeed")) == 0 and
              w.findChild(QtWidgets.QComboBox, "speedBox").currentText() == "Play every frame" and
              settings.value("prefs/playbackSpeed") == "Play every frame",
              (mel_q("playbackOptions -q -playbackSpeed"), w.findChild(QtWidgets.QComboBox, "speedBox").currentText(),
               settings.value("prefs/playbackSpeed")))
        check("startup keyTicks=Selected reaches host as mainChannelBox and preference",
              mel_q("timeControl -q -showKeys") == "mainChannelBox" and
              settings.value("prefs/keyTicks") == "Selected",
              (mel_q("timeControl -q -showKeys"), settings.value("prefs/keyTicks")))
        done()

    open_menu(w, "make_range_slider_menu", "rangeSliderMenu", check_no_fields_toggle, after_fields_hidden)

def interaction(done):
    w = window()
    rs = w.findChild(QtWidgets.QWidget, "rangeSlider")
    def host(flag):
        return float(mel_q("playbackOptions -q -" + flag))
    def x_of_frame(f):
        ast, aet = host("ast"), host("aet")
        return (f - ast) / max(1.0, aet - ast) * rs.width()
    def label_x(frame, start):
        # Anywhere inside the painted inner range label: left opens min, right opens max.
        x = x_of_frame(frame)
        return int(x + 18) if start else int(x - 20)
    def editor():
        return rs.findChild(QtWidgets.QDoubleSpinBox, "rangeValueEdit")
    def edit_line():
        ed = editor()
        return ed.findChild(QtWidgets.QLineEdit) if ed else None
    def edit_selected():
        le = edit_line()
        return le.selectedText() if le else ""
    state = {}
    def check_scrub():
        cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
        play = w.findChild(QtWidgets.QToolBar, "playback")
        t = int(float(mel_q("currentTime -q")))
        check("scrubbing on the ruler sets the scene time", t > 1 and cur.value() == t, (t, cur.value()))
        play.actions()[7].trigger()  # Go to End of Playback Range
        check("last-frame button goes to playback end",
              abs(int(float(mel_q("currentTime -q"))) - int(float(mel_q("playbackOptions -q -max")))) <= 1)
        play.actions()[0].trigger()  # Go to Start of Playback Range
        check("first-frame button goes to playback start",
              abs(int(float(mel_q("currentTime -q"))) - int(float(mel_q("playbackOptions -q -min")))) <= 1)
        play.actions()[1].trigger()  # Step Back One Frame
        check("step back stops playback and moves by one frame",
              int(float(mel_q("play -q -state"))) == 0 and
              w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin").value() == int(float(mel_q("playbackOptions -q -min"))))
        play.actions()[6].trigger()  # Step Forward One Frame
        check("step forward moves by one frame",
              w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin").value() == int(float(mel_q("playbackOptions -q -min"))) + 1)
        before = float(mel_q("playbackOptions -q -min"))
        ast = float(mel_q("playbackOptions -q -ast"))
        aet = float(mel_q("playbackOptions -q -aet"))
        left_x = max(5.0, (before - ast) / max(1.0, aet - ast) * rs.width())
        QTest.mousePress(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(left_x), rs.height() // 2))
        QtCore.QTimer.singleShot(60, lambda: QTest.mouseMove(rs, QtCore.QPoint(int(left_x) + 40, rs.height() // 2)))
        QtCore.QTimer.singleShot(120, lambda: QTest.mouseRelease(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(int(left_x) + 40, rs.height() // 2)))
        QtCore.QTimer.singleShot(200, lambda: check_drag(before))
    def check_drag(before):
        after = float(mel_q("playbackOptions -q -min"))
        check("dragging the range grip changes minTime", after > before, (before, after))
        state["min_after_drag"] = after
        mx = host("max")
        rx = label_x(mx, False)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(rx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        check("double-click inner right range number opens inline editor on the right",
              ed is not None and ed.isVisible() and ed.value() == int(mx) and
              edit_selected() == str(int(mx)) and ed.x() > rs.width() // 2,
              (ed.isVisible() if ed else None, ed.value() if ed else None, edit_selected(),
               ed.x() if ed else None, rx))
        if ed is not None and ed.isVisible():
            QTest.keyClicks(ed, "120")
            app.processEvents()
            QTest.keyClick(ed, QtCore.Qt.Key_Return)
            app.processEvents()
        QtCore.QTimer.singleShot(150, after_max_enter)
    def after_max_enter():
        ed = editor()
        check("Enter commits edited maxTime to playbackOptions and syncs",
              abs(host("max") - 120.0) < 0.01 and
              abs(host("min") - state.get("min_after_drag", -1)) < 0.01 and
              ed is not None and not ed.isVisible(),
              (host("min"), host("max"), ed.isVisible() if ed else None))
        mn = host("min")
        lx = label_x(mn, True)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(lx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        check("double-click inner left range number opens inline editor on the left",
              ed is not None and ed.isVisible() and ed.value() == int(mn) and
              edit_selected() == str(int(mn)) and ed.x() < rs.width() // 2,
              (ed.isVisible() if ed else None, ed.value() if ed else None, edit_selected(),
               ed.x() if ed else None, lx))
        if ed is not None and ed.isVisible():
            QTest.keyClicks(ed, "15")
            QTest.keyClick(ed, QtCore.Qt.Key_Return)
            app.processEvents()
        QtCore.QTimer.singleShot(150, after_min_enter)
    def after_min_enter():
        ed = editor()
        check("Enter commits edited minTime to playbackOptions and syncs",
              abs(host("min") - 15.0) < 0.01 and abs(host("max") - 120.0) < 0.01 and
              ed is not None and not ed.isVisible(),
              (host("min"), host("max"), ed.isVisible() if ed else None))
        lx = label_x(15, True)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(lx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        if ed is not None and ed.isVisible():
            QTest.keyClicks(ed, "99")
            QTest.keyClick(ed, QtCore.Qt.Key_Escape)
            app.processEvents()
        check("Escape cancels an inline range edit without changing playbackOptions",
              abs(host("min") - 15.0) < 0.01 and abs(host("max") - 120.0) < 0.01 and
              ed is not None and not ed.isVisible(),
              (host("min"), host("max"), ed.isVisible() if ed else None))
        rx = label_x(host("max"), False)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(rx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        check("second right double-click reopens the inline editor",
              ed is not None and ed.isVisible() and ed.value() == 120 and edit_selected() == "120",
              (ed.isVisible() if ed else None, ed.value() if ed else None, edit_selected()))
        if ed is not None and ed.isVisible():
            QTest.keyClicks(ed, "130")
            app.processEvents()
            other = next((f for f in w.findChildren(QtWidgets.QSpinBox, "rangeField")
                          if f.toolTip() == "Animation End Time"), None)
            if other is not None:
                other.setFocus()
            app.processEvents()
        QtCore.QTimer.singleShot(150, after_focusout)
    def after_focusout():
        ed = editor()
        check("focus out commits the inline range edit",
              abs(host("max") - 130.0) < 0.01 and abs(host("min") - 15.0) < 0.01 and
              ed is not None and not ed.isVisible(),
              (host("min"), host("max"), ed.isVisible() if ed else None))
        before = (host("min"), host("max"))
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier,
                          QtCore.QPoint(rs.width() // 2, rs.height() // 2))
        app.processEvents()
        check("double-click in the middle of the range bar does not toggle the full range",
              (host("min"), host("max")) == before and
              (ed is None or not ed.isVisible()),
              (before, host("min"), host("max")))
        mel.eval("playbackOptions -e -min 1 -max 200;")
        QtCore.QTimer.singleShot(300, after_restore)
    def after_restore():
        fields = w.findChildren(QtWidgets.QSpinBox, "rangeField")
        check("two outer range fields remain after inline edits",
              len(fields) == 2 and all(f.isVisible() for f in fields) and
              [f.toolTip() for f in fields] == ["Animation Start Time", "Animation End Time"],
              [(f.toolTip(), f.isVisible()) for f in fields])
        mel.eval("playbackOptions -e -min 15.5 -max 130.25;")
        QtCore.QTimer.singleShot(300, open_fractional_right)
    def open_fractional_right():
        rx = label_x(host("max"), False)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(rx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        check("fractional right bound opens in the inline editor with its full value",
              ed is not None and ed.isVisible() and abs(float(ed.value()) - 130.25) < 1e-6 and
              edit_selected() == "130.25",
              (ed.isVisible() if ed else None, float(ed.value()) if ed else None, edit_selected()))
        if ed is not None and ed.isVisible():
            QTest.keyClick(ed, QtCore.Qt.Key_Return)
            app.processEvents()
        QtCore.QTimer.singleShot(160, after_fractional_close)
    def after_fractional_close():
        ed = editor()
        check("opening and closing a fractional range editor without edits preserves its bounds",
              abs(host("min") - 15.5) < 1e-6 and abs(host("max") - 130.25) < 1e-6 and
              ed is not None and not ed.isVisible(),
              (host("min"), host("max"), ed.isVisible() if ed else None))
        lx = label_x(host("min"), True)
        QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(lx, rs.height() // 2))
        app.processEvents()
        ed = editor()
        if ed is not None and ed.isVisible():
            QTest.keyClicks(ed, "20.75")
            QTest.keyClick(ed, QtCore.Qt.Key_Return)
            app.processEvents()
        QtCore.QTimer.singleShot(160, after_fractional_edit)
    def after_fractional_edit():
        check("fractional inline input round-trips to playbackOptions",
              abs(host("min") - 20.75) < 1e-6 and abs(host("max") - 130.25) < 1e-6,
              (host("min"), host("max")))
        mel.eval("playbackOptions -e -min 1 -max 200;")
        QtCore.QTimer.singleShot(250, done)
    def do_click():
        try:
            ts = w.findChild(QtWidgets.QWidget, "timeSlider")
            QTest.mouseClick(ts, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(ts.width() // 2, 15))
            QtCore.QTimer.singleShot(120, check_scrub)
        except BaseException:
            with open(RESULT, "a") as f:
                f.write("FAIL interaction exception " + traceback.format_exc() + "\n")
            failures.append("interaction exception")
            done()
    QtCore.QTimer.singleShot(0, do_click)

def time_menu(done):
    w = window()
    def inspect(popup):
        check("Time Slider right-click menu opens", popup is not None)
        if not popup:
            return
        actions = find_menu_actions(popup)
        labels = [a.text() for a in actions]
        expected = ["Cut", "Copy", "Paste", "Delete", "Snap", "Keys", "Tangents", "Blue Pencil",
                    "Create Shot", "Show Key Channels", "Playback Speed", "Display Key Ticks",
                    "Playback Looping", "Set Range To", "Time Display", "Stepped Preview", "Auto Snap",
                    "Sound", "Playback Cache", "Playblast", "Playblast Options..."]
        check("full Time Slider menu present", all(x in labels for x in expected),
              [x for x in expected if x not in labels])
        disabled = [a for a in actions if not a.isEnabled()]
        check("missing features disabled with the required tooltip",
              len(disabled) >= 10 and all(a.toolTip() == "Not implemented yet" for a in disabled),
              [(a.text(), a.toolTip()) for a in disabled if a.toolTip() != "Not implemented yet"])
    open_menu(w, "make_time_slider_menu", "timeSliderMenu", inspect, done)

def range_menu(done):
    w = window()
    def inspect(popup):
        check("Range Slider right-click menu opens", popup is not None)
        if not popup:
            return
        labels = [a.text() for a in popup.actions()]
        check("Range Slider menu items",
              all(x in labels for x in ["Set Range To", "Frame Playback Range",
                                        "Playback Range Lock", "Cut View"]) and
              "Playback Range Fields" not in labels, labels)
        disabled = [a for a in popup.actions() if not a.isEnabled()]
        check("Range Slider unimplemented entries greyed out",
              len(disabled) >= 2 and all(a.toolTip() == "Not implemented yet" for a in disabled))
    open_menu(w, "make_range_slider_menu", "rangeSliderMenu", inspect, done)

def find_action(popup, label, parent_label=None):
    acts = find_menu_actions(popup)
    if parent_label is None:
        return next((a for a in acts if a.text() == label), None)
    parent = next((a for a in acts if a.text() == parent_label), None)
    return next((a for a in parent.menu().actions() if a.text() == label), None) if parent and parent.menu() else None

def options_sync(done):
    w = window()
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    loop = w.findChild(QtWidgets.QComboBox, "loopBox")
    speed = w.findChild(QtWidgets.QComboBox, "speedBox")
    settings = QtCore.QSettings()
    # Loop combo writes the host, the preference and the menu check state.
    loop.setCurrentText("Once")
    loop.activated.emit(loop.currentIndex())
    check("loop combo sets playbackOptions and preference",
          mel_q("playbackOptions -q -loop").lower() == "once" and settings.value("prefs/playbackLoop") == "Once")
    def check_loop_menu(popup):
        once = find_action(popup, "Once", "Playback Looping")
        check("loop menu follows the combo", once is not None and once.isChecked())
        continuous = find_action(popup, "Continuous", "Playback Looping")
        if continuous:
            continuous.trigger()
    open_menu(w, "make_time_slider_menu", "timeSliderMenu", check_loop_menu, lambda: QtCore.QTimer.singleShot(60, loop_menu_done))
    def loop_menu_done():
        check("loop menu action updates combo and host",
              loop.currentText() == "Continuous" and mel_q("playbackOptions -q -loop").lower() == "continuous"
              and settings.value("prefs/playbackLoop") == "Continuous",
              (loop.currentText(), mel_q("playbackOptions -q -loop")))
        # Speed combo writes playbackOptions, preference and menu check state.
        speed.setCurrentText("Play every frame")
        speed.activated.emit(speed.currentIndex())
        check("speed combo sets playbackOptions and preference",
              float(mel_q("playbackOptions -q -playbackSpeed")) == 0 and
              settings.value("prefs/playbackSpeed") == "Play every frame")
        def check_speed_menu(popup):
            free = find_action(popup, "Play Every Frame, Free", "Playback Speed")
            check("speed menu follows the combo", free is not None and free.isChecked())
            realtime = find_action(popup, "Real-time", "Playback Speed")
            if realtime:
                realtime.trigger()
        open_menu(w, "make_time_slider_menu", "timeSliderMenu", check_speed_menu, lambda: QtCore.QTimer.singleShot(60, speed_menu_done))
    def speed_menu_done():
        check("speed menu action updates combo and host",
              speed.currentText() == "Real-time" and float(mel_q("playbackOptions -q -playbackSpeed")) == 1
              and settings.value("prefs/playbackSpeed") == "Real-time",
              (speed.currentText(), mel_q("playbackOptions -q -playbackSpeed")))
        # Key tick menu updates the host's showKeys and the key-tick preference.
        def key_ticks_menu(popup):
            channel_box = find_action(popup, "Channel Box", "Display Key Ticks")
            check("key tick menu reflects startup keyTicks preference",
                  channel_box is not None and channel_box.isChecked())
            none = find_action(popup, "None", "Display Key Ticks")
            if none:
                none.trigger()
        open_menu(w, "make_time_slider_menu", "timeSliderMenu", key_ticks_menu, lambda: QtCore.QTimer.singleShot(60, ticks_done))
    def ticks_done():
        check("key tick menu reaches host and preference",
              mel_q("timeControl -q -showKeys") == "none" and settings.value("prefs/keyTicks") == "None",
              (mel_q("timeControl -q -showKeys"), settings.value("prefs/keyTicks")))
        def restore_ticks(popup):
            mel.eval("timeControl -edit -showKeys active;")
            settings.setValue("prefs/keyTicks", "Active")
        open_menu(w, "make_time_slider_menu", "timeSliderMenu", restore_ticks, lambda: QtCore.QTimer.singleShot(60, ticks_restored))
    def ticks_restored():
        check("key ticks restored to Active", mel_q("timeControl -q -showKeys") == "active")
        done()

def view_zoom_pan(done):
    w = window()
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    state = {}
    before = ts.grab().toImage().copy()
    pos = QtCore.QPointF(ts.width() // 2, 15.0)
    gpos = QtCore.QPointF(ts.mapToGlobal(QtCore.QPoint(int(pos.x()), int(pos.y()))))
    ev = QtGui.QWheelEvent(pos, gpos, QtCore.QPoint(0, 0), QtCore.QPoint(0, 120),
                           QtCore.Qt.NoButton, QtCore.Qt.NoModifier, QtCore.Qt.ScrollUpdate, False)
    QtWidgets.QApplication.sendEvent(ts, ev)
    app.processEvents()
    zoomed = ts.grab().toImage().copy()
    check("wheel zooms the Time Slider ruler",
          any(zoomed.pixel(x, 30) != before.pixel(x, 30) for x in range(20, ts.width() - 20, 5)))
    def check_pan():
        panned = ts.grab().toImage().copy()
        diff = sum(1 for x in range(0, ts.width(), 4) for y in (4, 16, 30)
                   if panned.pixel(x, y) != zoomed.pixel(x, y))
        check("middle-drag pans the Time Slider ruler", diff > 10, diff)
        start_v, end_v = state["pan_start_v"], state["pan_end_v"]
        width = ts.width()
        span = end_v - start_v
        want1 = start_v - 80.0 / max(1, width) * span
        want2 = start_v - 140.0 / max(1, width) * span
        check("middle-drag panning accumulates across multiple moves",
              abs(state["after_move1"] - want1) < 1e-6 and
              abs(state["after_move2"] - want2) < 1e-6 and
              abs(state["after_move2"] - state["after_move1"]) > 1e-3 and
              ts.viewStart() == state["after_move2"],
              (state["pan_start_v"], state["after_move1"], want1, state["after_move2"], want2))
        QTest.mouseDClick(ts, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(ts.width() // 2, 15))
        QtCore.QTimer.singleShot(120, check_reset)
    def check_reset():
        check("double-click resets the Time Slider view", ts.grab().toImage() == before)
        def pan_no_zoom():
            pan_event(QtCore.QEvent.MouseButtonPress, 420, QtCore.Qt.MiddleButton, QtCore.Qt.MiddleButton)
            pan_event(QtCore.QEvent.MouseMove, 520, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
            pan_event(QtCore.QEvent.MouseButtonRelease, 520, QtCore.Qt.MiddleButton, QtCore.Qt.NoButton)
        def after_plain_pan():
            state["view"] = ts.viewStart()
            check("middle-drag alone pans the view", state["view"] != 1.0, state["view"])
            mel.eval("currentTime 55;")
            QtCore.QTimer.singleShot(250, after_refresh)
        def after_refresh():
            check("panned view survives a scene refresh", ts.viewStart() == state["view"],
                  (state["view"], ts.viewStart()))
            QTest.mouseDClick(ts, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(ts.width() // 2, 15))
            QtCore.QTimer.singleShot(150, after_final_reset)
        def after_final_reset():
            check("double-click resets a plain pan too", ts.viewStart() == 1.0, ts.viewStart())
            done()
        QtCore.QTimer.singleShot(60, lambda: safe(pan_no_zoom, "plain pan"))
        QtCore.QTimer.singleShot(180, after_plain_pan)
    def safe(fn, label):
        try:
            fn()
        except Exception:
            with open(RESULT, "a") as f:
                f.write("FAIL " + label + " " + traceback.format_exc() + "\n")
            failures.append(label)
    def pan_event(kind, x, button, buttons):
        pos = QtCore.QPointF(x, 15)
        gpos = QtCore.QPointF(ts.mapToGlobal(QtCore.QPoint(x, 15)))
        ev = QtGui.QMouseEvent(kind, pos, gpos, button, buttons, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(ts, ev)
    def do_pan():
        state["pan_start_v"], state["pan_end_v"] = ts.viewStart(), ts.viewEnd()
        pan_event(QtCore.QEvent.MouseButtonPress, 420, QtCore.Qt.MiddleButton, QtCore.Qt.MiddleButton)
        pan_event(QtCore.QEvent.MouseMove, 500, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
        state["after_move1"] = ts.viewStart()
        pan_event(QtCore.QEvent.MouseMove, 560, QtCore.Qt.NoButton, QtCore.Qt.MiddleButton)
        state["after_move2"] = ts.viewStart()
        pan_event(QtCore.QEvent.MouseButtonRelease, 560, QtCore.Qt.MiddleButton, QtCore.Qt.NoButton)
    QtCore.QTimer.singleShot(60, lambda: safe(do_pan, "pan"))
    QtCore.QTimer.singleShot(180, check_pan)

def time_display(done):
    w = window()
    cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
    fields = w.findChildren(QtWidgets.QSpinBox, "rangeField")
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    rs = w.findChild(QtWidgets.QWidget, "rangeSlider")
    def fields_tc():
        return ":" in cur.text() and all(":" in f.text() for f in fields)
    def fields_frames():
        return cur.text().isdigit() and all(f.text().isdigit() for f in fields)
    def sliders_tc():
        return bool(ts.timecode()) and bool(rs.timecode())
    def check_menu(label, mode):
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        act = find_action(popup, label, "Time Display") if popup else None
        check("Time Display menu marks " + label,
              popup is not None and act is not None and act.isChecked(),
              (act.isChecked() if act else None, [a.text() for a in popup.actions()] if popup else None))
        if popup:
            popup.hide()
    try:
        mel.eval("currentTime 26;")
        ok = w.metaObject().invokeMethod(w, "apply_time_display", QtCore.Qt.DirectConnection,
                                         QtCore.Q_ARG(str, "timecode"))
        check("Time Code on Slider and Playback Range puts timecode on sliders only",
              bool(ok) and mel_q("animDisplay -q -timeCode") == "timecode" and fields_frames() and sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        check_menu("Time Code on Slider and Playback Range", "timecode")
        ok = w.metaObject().invokeMethod(w, "apply_time_display", QtCore.Qt.DirectConnection,
                                         QtCore.Q_ARG(str, "fulltimecode"))
        check("Time Code puts timecode on fields and sliders",
              bool(ok) and mel_q("animDisplay -q -timeCode") == "fulltimecode" and fields_tc() and sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        check_menu("Time Code", "fulltimecode")
        mel.eval("animDisplay -e -timeCode timecode;")
        QTest.qWait(280)
        check("scene animDisplay timecode drives sliders without timecoding fields",
              mel_q("animDisplay -q -timeCode") == "timecode" and fields_frames() and sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        mel.eval("animDisplay -e -timeCode fulltimecode;")
        QTest.qWait(280)
        check("scene animDisplay fulltimecode drives fields and sliders",
              mel_q("animDisplay -q -timeCode") == "fulltimecode" and fields_tc() and sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        ok = w.metaObject().invokeMethod(w, "apply_time_display", QtCore.Qt.DirectConnection,
                                         QtCore.Q_ARG(str, "frame"))
        check("Frame display returns fields and sliders to frames",
              bool(ok) and mel_q("animDisplay -q -timeCode") == "frame" and fields_frames() and not sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        check_menu("Frame", "frame")
        mel.eval("animDisplay -e -timeCode timecode;")
        QTest.qWait(280)
        check("scene animDisplay timecode from frame mode restores slider timecode",
              mel_q("animDisplay -q -timeCode") == "timecode" and fields_frames() and sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
        mel.eval("animDisplay -e -timeCode frame;")
        QTest.qWait(280)
        check("frame display restored", mel_q("animDisplay -q -timeCode") == "frame" and
              fields_frames() and not sliders_tc(),
              (mel_q("animDisplay -q -timeCode"), cur.text(), [f.text() for f in fields], sliders_tc()))
    except Exception:
        failures.append("time_display exception")
        with open(RESULT, "a") as f:
            f.write("FAIL time_display exception " + traceback.format_exc() + "\n")
    done()

def timecode_rates(done):
    w = window()
    cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
    def set_rate(fps):
        mel.eval("playbackOptions -e -framesPerSecond %s;" % fps)
        w.metaObject().invokeMethod(w, "apply_time_display", QtCore.Qt.DirectConnection,
                                     QtCore.Q_ARG(str, "fulltimecode"))
        app.processEvents()
    try:
        mel.eval("playbackOptions -e -min -5000 -max 5000 -ast -5000 -aet 5000;")
        QTest.qWait(120)
        cases = [
            (29.97, 1800, "00:01:00:00"),
            (29.97, 1799, "00:00:59:29"),
            (29.97, -1800, "-00:01:00:00"),
            (23.976, 1800, "00:01:15:00"),
            (23.976, 1799, "00:01:14:23"),
            (24, 1800, "00:01:15:00"),
            (23.98, 1800, "00:01:15:00"),
            (29.976, 1800, "00:01:00:00"),
            (29.5, 1800, "00:01:00:00"),
            (23.5, 1800, "00:01:15:00"),
            (23.4, 1800, "00:01:18:06"),
            (23, 1800, "00:01:18:06"),
            (25, 1800, "00:01:12:00"),
            (29, 1800, "00:01:02:02"),
            (30, 1800, "00:01:00:00"),
            (59.94, 1800, "00:00:30:00"),
            (60, 1800, "00:00:30:00"),
            (120, 119, "00:00:00:119"),
            (120, 120, "00:00:01:00"),
            (125, 119, "00:00:00:119"),
            (125, 124, "00:00:00:124"),
            (125, 125, "00:00:01:00"),
        ]
        for fps, frame, label in cases:
            set_rate(fps)
            mel.eval("currentTime %d;" % frame)
            QTest.qWait(60)
            if cur.value() != frame:
                cur.setValue(frame)
                QTest.qWait(40)
            check("timecode %s fps frame %d formats as %s" % (fps, frame, label),
                  cur.text() == label and cur.value() == frame, (cur.text(), cur.value()))
            # Parse the shown timecode from another frame to prove the reverse conversion.
            cur.setValue(0)
            QTest.qWait(30)
            line = cur.lineEdit()
            line.setText(label)
            acceptable = line.hasAcceptableInput()
            check("timecode %s fps text %s is accepted by the validator" % (fps, label),
                  acceptable, (acceptable, line.text()))
            QTest.keyClick(line, QtCore.Qt.Key_Return)
            QTest.qWait(80)
            host_frame = int(round(float(mel_q("currentTime -q"))))
            check("timecode %s fps text %s parses back to frame %d" % (fps, label, frame),
                  cur.value() == frame and host_frame == frame,
                  (cur.value(), host_frame, cur.text()))
        # The hour/minute/second fields keep their widths while the frame field grows with the rate.
        set_rate(120)
        mel.eval("currentTime 0;")
        QTest.qWait(60)
        line = cur.lineEdit()
        line.setText("00:00:00:1199")
        check("120 fps rejects a frame field past its three digits", not line.hasAcceptableInput(),
              line.text())
        line.setText("00:000:00:119")
        check("timecode validator keeps the minute field at two digits", not line.hasAcceptableInput(),
              line.text())
        # Range Slider inline editor shares the same timecode digit rule.
        rs = w.findChild(QtWidgets.QWidget, "rangeSlider")
        for fps, frame, label in [(120, 119, "00:00:00:119"), (125, 124, "00:00:00:124")]:
            mel.eval("playbackOptions -e -min 1 -max 200 -ast 1 -aet 200 -framesPerSecond %s;" % fps)
            w.metaObject().invokeMethod(w, "apply_time_display", QtCore.Qt.DirectConnection,
                                        QtCore.Q_ARG(str, "fulltimecode"))
            QTest.qWait(220)
            ast = float(mel_q("playbackOptions -q -ast"))
            aet = float(mel_q("playbackOptions -q -aet"))
            x = int((1.0 - ast) / max(1.0, aet - ast) * rs.width()) + 18
            QTest.mouseDClick(rs, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier,
                              QtCore.QPoint(x, rs.height() // 2))
            app.processEvents()
            ed = rs.findChild(QtWidgets.QDoubleSpinBox, "rangeValueEdit")
            le = ed.findChild(QtWidgets.QLineEdit) if ed else None
            if ed is not None and ed.isVisible() and le is not None:
                le.setText(label)
                acceptable = le.hasAcceptableInput()
                QTest.keyClick(le, QtCore.Qt.Key_Return)
                app.processEvents()
                QTest.qWait(180)
                host_min = float(mel_q("playbackOptions -q -min"))
                check("Range Slider editor accepts %s at %s fps and commits frame %d" % (label, fps, frame),
                      acceptable and abs(host_min - frame) < 1e-6,
                      (acceptable, host_min, frame))
            else:
                check("Range Slider editor accepts %s at %s fps and commits frame %d" % (label, fps, frame),
                      False, (ed.isVisible() if ed else None, le is not None))
        mel.eval("animDisplay -e -timeCode frame;")
        mel.eval("playbackOptions -e -min 1 -max 200 -ast 1 -aet 200 -framesPerSecond 24; currentTime 34;")
        QTest.qWait(180)
    except Exception:
        failures.append("timecode_rates exception")
        with open(RESULT, "a") as f:
            f.write("FAIL timecode_rates exception " + traceback.format_exc() + "\n")
    done()

def prefs_loop(done):
    w = window()
    settings = QtCore.QSettings()
    def prefs_dialog():
        return next((d for d in app.topLevelWidgets()
                     if isinstance(d, QtWidgets.QDialog) and d.isVisible() and d.windowTitle() == "Preferences"), None)
    def open_dialog():
        mel.eval('preferencesWnd "animation";')
        QtCore.QTimer.singleShot(120, edit_prefs)
    def edit_prefs():
        d = prefs_dialog()
        check("Preferences opens for the loop preference", d is not None)
        if d is None:
            done()
            return
        combos = d.findChildren(QtWidgets.QComboBox)
        combo = next((c for c in combos
                      if [c.itemText(i) for i in range(c.count())] == ["Once", "Oscillate", "Continuous"]), None)
        speed = next((c for c in combos
                      if [c.itemText(i) for i in range(c.count())] == ["Play every frame", "Real-time", "Half", "Twice"]), None)
        ticks = next((c for c in combos
                      if [c.itemText(i) for i in range(c.count())] == ["Active", "Selected", "None"]), None)
        check("Preferences has the Looping, playback speed and key tick choices",
              combo is not None and speed is not None and ticks is not None)
        if combo is not None:
            combo.setCurrentText("Oscillate")
        if speed is not None:
            speed.setCurrentText("Half")
        if ticks is not None:
            ticks.setCurrentText("Active")
        box = d.findChild(QtWidgets.QDialogButtonBox)
        save = box.button(QtWidgets.QDialogButtonBox.Save) if box else None
        if save is not None:
            save.click()
        QtCore.QTimer.singleShot(120, verify)
    def verify():
        host_loop = mel_q("playbackOptions -q -loop")
        loop = w.findChild(QtWidgets.QComboBox, "loopBox")
        speed = w.findChild(QtWidgets.QComboBox, "speedBox")
        combo_loop = loop.currentText()
        pref_loop = settings.value("prefs/playbackLoop")
        check("changing Looping in Preferences persists",
              host_loop.lower() == "oscillate" and combo_loop == "Oscillate" and pref_loop == "Oscillate",
              (host_loop, combo_loop, pref_loop))
        check("changing Playback speed in Preferences persists",
              float(mel_q("playbackOptions -q -playbackSpeed")) == 1 and speed.currentText() == "Half" and
              settings.value("prefs/playbackSpeed") == "Half",
              (mel_q("playbackOptions -q -playbackSpeed"), speed.currentText(), settings.value("prefs/playbackSpeed")))
        check("changing Key ticks in Preferences persists",
              mel_q("timeControl -q -showKeys") == "active" and settings.value("prefs/keyTicks") == "Active",
              (mel_q("timeControl -q -showKeys"), settings.value("prefs/keyTicks")))
        loop.setCurrentText("Continuous")
        loop.activated.emit(loop.currentIndex())
        check("Looping restored to Continuous", mel_q("playbackOptions -q -loop").lower() == "continuous")
        speed.setCurrentText("Real-time")
        speed.activated.emit(speed.currentIndex())
        check("Playback speed restored to Real-time",
              speed.currentText() == "Real-time" and float(mel_q("playbackOptions -q -playbackSpeed")) == 1)
        done()
    QtCore.QTimer.singleShot(60, open_dialog)

def theme_fields(done):
    w = window()
    settings = QtCore.QSettings()
    fields = w.findChildren(QtWidgets.QSpinBox, "rangeField")
    check("range slider keeps only two outer fields after theme cycle",
          len(fields) == 2 and all(f.isVisible() and f.width() == 51 and f.height() == 20 for f in fields) and
          [f.toolTip() for f in fields] == ["Animation Start Time", "Animation End Time"],
          [(f.toolTip(), f.x(), f.width(), f.height(), f.isVisible()) for f in fields])
    settings.setValue("prefs/rangePlaybackFields", False)
    settings.sync()
    def inspect(popup):
        check("Range Slider menu still has no Playback Range Fields toggle",
              find_action(popup, "Playback Range Fields") is None,
              [a.text() for a in find_menu_actions(popup)])
        after = w.findChildren(QtWidgets.QSpinBox, "rangeField")
        check("false playback-range-fields preference adds no extra fields",
              len(after) == 2 and all(f.isVisible() for f in after),
              [(f.toolTip(), f.isVisible()) for f in after])
    open_menu(w, "make_range_slider_menu", "rangeSliderMenu", inspect, done)

def key_ticks(done):
    w = window()
    def after_scene():
        ts = w.findChild(QtWidgets.QWidget, "timeSlider")
        img = ts.grab().toImage()
        v0, v1 = ts.viewStart(), ts.viewEnd()
        def full_height(frame, color):
            x = int((frame - v0) / max(1.0, v1 - v0) * ts.width())
            rows = (0, ts.height() // 2, ts.height() - 1)
            return all(any(img.pixelColor(X, y).name() == color for X in range(x - 6, x + 7))
                       for y in rows)
        check("regular keyframe ticks span the whole Time Slider height and stay red",
              full_height(20, "#cc2828") and full_height(60, "#cc2828") and full_height(150, "#cc2828"),
              (full_height(20, "#cc2828"), full_height(60, "#cc2828"), full_height(150, "#cc2828")))
        check("breakdown ticks span the whole Time Slider height in light green and are distinct from red keys",
              full_height(90, "#aac67a") and not full_height(90, "#cc2828") and
              full_height(20, "#cc2828") and not full_height(20, "#aac67a"),
              (full_height(90, "#aac67a"), full_height(90, "#cc2828")))
        done()
    try:
        mel.eval("polyCube -n sliderKeyBox;")
        mel.eval("setKeyframe -t 20 -v 0 -at tx sliderKeyBox; setKeyframe -t 60 -v 10 -at tx sliderKeyBox; "
                 "setKeyframe -t 90 -v 10 -at tx sliderKeyBox; setKeyframe -t 150 -v 5 -at tx sliderKeyBox; "
                 "setKeyframe -e -bd 1 -t 90 sliderKeyBox.tx;")
        mel.eval("timeControl -e -showKeys active;")
        mel.eval("playbackOptions -e -min 1 -max 200; currentTime 34;")
    except Exception:
        with open(RESULT, "a") as f:
            f.write("FAIL key_ticks setup " + traceback.format_exc() + "\n")
        failures.append("key_ticks setup")
    QtCore.QTimer.singleShot(350, after_scene)

def time_slider_menu_modes(done):
    w = window()
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    try:
        mel_q("polyCube -n modeBox; setKeyframe -t 20.5 -v 0 -at tx modeBox; setKeyframe -t 90.5 -v 2 -at tx modeBox; setKeyframe -t 80.5 -v 1 -at ty modeBox; select -r modeBox; playbackOptions -e -min 1 -max 200; currentTime 34;")
        mel_q("timeControl -e -showKeys active;")
        QTest.qWait(280)
        def red_pixels(frame):
            img = ts.grab().toImage()
            v0, v1 = ts.viewStart(), ts.viewEnd()
            x = int(round((frame - v0) / max(1.0, v1 - v0) * ts.width()))
            n = 0
            for xx in range(max(0, x - 5), min(img.width(), x + 6)):
                for y in range(img.height()):
                    c = img.pixelColor(xx, y)
                    if c.red() > 140 and c.green() < 120 and c.blue() < 120:
                        n += 1
            return n
        check("active mode draws ticks for both active channels",
              red_pixels(20.5) > 4 and red_pixels(80.5) > 4 and red_pixels(90.5) > 4,
              (red_pixels(20.5), red_pixels(80.5), red_pixels(90.5)))
        # None mode: actions disabled and procedures leave the keys alone.
        mel_q("timeControl -e -showKeys none;")
        QTest.qWait(220)
        check("None mode hides the key ticks", red_pixels(20.5) < 2 and red_pixels(80.5) < 2)
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        top_labels = ["Cut", "Copy", "Delete", "Snap"]
        child_labels = ["Convert to Key", "Convert to Breakdown", "Add Inbetween", "Remove Inbetween",
                        "Spline", "Linear", "Clamped", "Stepped"]
        paste_menu = next((a for a in find_menu_actions(popup) if a.text() == "Paste" and a.menu()), None) if popup else None
        keys_menu = next((a for a in find_menu_actions(popup) if a.text() == "Keys" and a.menu()), None) if popup else None
        tan_menu = next((a for a in find_menu_actions(popup) if a.text() == "Tangents" and a.menu()), None) if popup else None
        check("showKeys none disables every key editing action and submenu",
              popup is not None and
              all((a := find_action(popup, l)) is not None and not a.isEnabled() for l in top_labels) and
              all((a := find_action(popup, l)) is not None and not a.isEnabled() for l in child_labels) and
              paste_menu is not None and keys_menu is not None and tan_menu is not None and
              not keys_menu.isEnabled() and not tan_menu.isEnabled() and
              (not paste_menu.isEnabled() or all(not a.isEnabled() for a in paste_menu.menu().actions())),
              [(l, find_action(popup, l).isEnabled() if popup and find_action(popup, l) else None)
               for l in top_labels + child_labels])
        if popup:
            popup.hide()
        before_tx = sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.tx;"))
        before_ty = sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.ty;"))
        mel_q('source "TimeSliderMenu"; timeSliderCutKey; timeSliderCopyKey; timeSliderClearKey; timeSliderSnapKey; timeSliderSetTangent spline; timeSliderEditKeys addInbetween;')
        QTest.qWait(120)
        check("showKeys none key procedures are safe no-ops",
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.tx;")) == before_tx and
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.ty;")) == before_ty,
              (before_tx, before_ty, mel_q("keyframe -q -tc modeBox.tx;"), mel_q("keyframe -q -tc modeBox.ty;")))
        # Channel Box mode stores mainChannelBox and follows its picked channel only.
        mel_q("timeControl -e -showKeys mainChannelBox;")
        check("Channel Box tick mode stores mainChannelBox", mel_q("timeControl -q -showKeys") == "mainChannelBox",
              mel_q("timeControl -q -showKeys"))
        mel_q("channelBox -e -select modeBox.ty mainChannelBox;")
        QTest.qWait(320)
        check("animCurveNames in Channel Box mode lists only the picked channel",
              mel_q("timeControl -q -animCurveNames") == ["modeBox_translateY"],
              mel_q("timeControl -q -animCurveNames"))
        check("Channel Box ticks show the picked channel's key and not the other channel's keys",
              red_pixels(80.5) > 4 and red_pixels(20.5) < 2 and red_pixels(90.5) < 2,
              (red_pixels(20.5), red_pixels(80.5), red_pixels(90.5)))
        mel_q("timeControl -e -rangeArray 20 100;")
        QTest.qWait(120)
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        cb = find_action(popup, "Channel Box", "Display Key Ticks") if popup else None
        check("Channel Box tick menu is checked from mainChannelBox", cb is not None and cb.isChecked(),
              cb.isChecked() if cb else None)
        snap = find_action(popup, "Snap") if popup else None
        check("key actions are enabled in Channel Box mode", snap is not None and snap.isEnabled())
        if snap is not None:
            snap.trigger()
        QTest.qWait(240)
        check("Channel Box Snap targets only its picked curve",
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.tx;")) == [20.5, 90.5] and
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.ty;")) == [81.0],
              (mel_q("keyframe -q -tc modeBox.tx;"), mel_q("keyframe -q -tc modeBox.ty;")))
        mel_q("currentTime 30;")
        add = find_action(popup, "Add Inbetween") if popup else None
        if add is not None:
            add.trigger()
        QTest.qWait(240)
        check("Channel Box Add Inbetween targets only its picked curve",
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.tx;")) == [20.5, 90.5] and
              sorted(float(v) for v in mel_q("keyframe -q -tc modeBox.ty;")) == [82.0],
              (mel_q("keyframe -q -tc modeBox.tx;"), mel_q("keyframe -q -tc modeBox.ty;")))
        if popup:
            popup.hide()
        mel_q("timeControl -e -showKeys selected;")
        check("legacy selected tick mode reads back as mainChannelBox",
              mel_q("timeControl -q -showKeys") == "mainChannelBox", mel_q("timeControl -q -showKeys"))
        mel_q("timeControl -e -showKeys active; timeControl -e -rangeArray 1 1; select -r sliderKeyBox; currentTime 34;")
        QTest.qWait(220)
    except Exception:
        failures.append("time_slider_menu_modes exception")
        with open(RESULT, "a") as f:
            f.write("FAIL time_slider_menu_modes exception " + traceback.format_exc() + "\n")
    done()

def sample(w):
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    rs = w.findChild(QtWidgets.QWidget, "rangeSlider")
    cur = w.findChild(QtWidgets.QSpinBox, "timeCurrentSpin")
    play = w.findChild(QtWidgets.QToolBar, "playback")
    char_box = w.findChild(QtWidgets.QComboBox, "characterSetBox")
    layer_box = w.findChild(QtWidgets.QComboBox, "animLayerBox")
    ph_x = int((cur.value() - ts.viewStart()) / max(1.0, ts.viewEnd() - ts.viewStart()) * ts.width())
    return {
        "ts_bg": pixel(ts, ts.width() - 20, 1),
        "sel_bg": pixel(char_box, char_box.width() // 2, 2),
        "sel_layer_bg": pixel(layer_box, layer_box.width() // 2, 2),
        "sel_font": [char_box.font().family(), char_box.font().pointSizeF()],
        "sel_geom": [char_box.width(), char_box.height(), layer_box.width(), layer_box.height()],
        "ts_box": pixel(ts, min(ts.width() - 1, ph_x + 3), 1),
        "ts_alt": app.palette().color(QtGui.QPalette.AlternateBase).name().lower(),
        "ts_h": ts.height(),
        "rs_bg": pixel(rs, rs.width() - 4, 20),
        "rs_bar": pixel(rs, 250, 15),
        "app_base": app.palette().color(QtGui.QPalette.Base).name().lower(),
        "field": cur.palette().color(QtGui.QPalette.Base).name().lower(),
        "field_text": cur.palette().color(QtGui.QPalette.Text).name().lower(),
        "font": cur.font().family(),
        "point_size": cur.font().pointSize(),
        "radius_rule": "border-radius: 6px" in app.styleSheet(),
        "padding_rule": "padding: 3px 2px" in app.styleSheet(),
        "cur_w": cur.width(), "cur_h": cur.height(), "ts_w": ts.width(), "rs_w": rs.width(), "play_w": play.width(),
        "field_w": [f.width() for f in w.findChildren(QtWidgets.QSpinBox, "rangeField") if f.isVisible()],
    }

def themes(done):
    w = window()
    box = w.findChild(QtWidgets.QComboBox, "themeBox")
    def select(theme_id):
        i = box.findData(theme_id)
        check("theme available: " + theme_id, i >= 0)
        box.setCurrentIndex(i)
        box.activated.emit(i)
        app.processEvents()
        return sample(w)
    def verify_ticks(label):
        ts = w.findChild(QtWidgets.QWidget, "timeSlider")
        img = ts.grab().toImage()
        v0, v1 = ts.viewStart(), ts.viewEnd()
        def full_height(frame, color):
            x = int((frame - v0) / max(1.0, v1 - v0) * ts.width())
            return all(any(img.pixelColor(X, y).name() == color for X in range(x - 6, x + 7))
                       for y in (0, ts.height() // 2, ts.height() - 1))
        check(label + " key ticks stay red and full height in this theme",
              full_height(20, "#cc2828") and full_height(60, "#cc2828"))
        check(label + " breakdown ticks stay light green and full height in this theme",
              full_height(90, "#aac67a"))
    report["classic"] = sample(w)
    check("Classic time slider well", report["classic"]["ts_bg"] == "#2b2b2b", report["classic"]["ts_bg"])
    check("Classic playhead is a lighter shaded column", report["classic"]["ts_box"] == "#393939",
          report["classic"]["ts_box"])
    check("Classic shaded playhead uses the alternate theme token",
          report["classic"]["ts_box"] == report["classic"]["ts_alt"],
          (report["classic"]["ts_box"], report["classic"]["ts_alt"]))
    check("Classic range bar", report["classic"]["rs_bar"] == "#444444", report["classic"]["rs_bar"])
    check("Classic font size follows system font preference at startup", report["classic"]["point_size"] == 12,
          report["classic"]["point_size"])
    check("Classic selectors are themed and fit the 98 px fields",
          report["classic"]["sel_bg"] == "#393939" and report["classic"]["sel_layer_bg"] == "#393939" and
          report["classic"]["sel_font"][0] == report["classic"]["font"] and
          6.5 <= report["classic"]["sel_font"][1] <= report["classic"]["point_size"] and
          report["classic"]["sel_geom"] == [98, 20, 98, 20],
          (report["classic"]["sel_bg"], report["classic"]["sel_font"], report["classic"]["sel_geom"]))
    verify_ticks("Classic")
    report["obsidian"] = select("obsidian")
    verify_ticks("obsidian")
    check("obsidian theme keeps its own point size", report["obsidian"]["point_size"] == 9,
          report["obsidian"]["point_size"])
    check("obsidian shaded playhead follows its theme tokens",
          report["obsidian"]["ts_box"] == report["obsidian"]["ts_alt"] and
          report["obsidian"]["ts_box"] != report["classic"]["ts_box"],
          (report["obsidian"]["ts_box"], report["obsidian"]["ts_alt"]))
    check("obsidian repaints slider and fields",
          report["obsidian"]["ts_bg"] != report["classic"]["ts_bg"] and
          report["obsidian"]["app_base"] != report["classic"]["app_base"], report["obsidian"])
    check("obsidian theme font applied", report["obsidian"]["font"] != report["classic"]["font"],
          (report["obsidian"]["font"], report["classic"]["font"]))
    check("obsidian selectors follow the theme",
          report["obsidian"]["sel_bg"] != report["classic"]["sel_bg"] and
          report["obsidian"]["sel_font"][0] == report["obsidian"]["font"] and
          report["obsidian"]["sel_font"][1] <= report["obsidian"]["point_size"] and
          report["obsidian"]["sel_geom"][0] == 98 and report["obsidian"]["sel_geom"][2] == 98 and
          report["obsidian"]["sel_geom"][1] >= 20 and report["obsidian"]["sel_geom"][3] >= 20,
          (report["obsidian"]["sel_bg"], report["obsidian"]["sel_font"], report["obsidian"]["sel_geom"]))
    report["custom"] = select("user-slider-check")
    verify_ticks("custom")
    check("custom theme base and highlight propagate",
          report["custom"]["ts_bg"] == "#101e2c" and report["custom"]["app_base"] == "#101e2c" and
          report["custom"]["rs_bar"] == "#3a5268", report["custom"])
    check("custom theme shaded playhead uses its alt token",
          report["custom"]["ts_box"] == "#23384c", report["custom"]["ts_box"])
    check("custom theme font and size propagate",
          report["custom"]["font"] == "DejaVu Serif" and report["custom"]["point_size"] == 11,
          (report["custom"]["font"], report["custom"]["point_size"]))
    check("custom theme QSS radius and padding propagate",
          report["custom"]["radius_rule"] and report["custom"]["padding_rule"], report["custom"])
    check("custom theme selectors use their alt token and font",
          report["custom"]["sel_bg"] == "#23384c" and report["custom"]["sel_font"][0] == "DejaVu Serif" and
          report["custom"]["sel_geom"][0] == 98 and report["custom"]["sel_geom"][2] == 98 and
          report["custom"]["sel_geom"][1] >= 20 and report["custom"]["sel_geom"][3] >= 20,
          (report["custom"]["sel_bg"], report["custom"]["sel_font"], report["custom"]["sel_geom"]))
    report["paper"] = select("paper")
    verify_ticks("paper")
    check("light theme changes painted slider and fields",
          report["paper"]["ts_bg"] != report["obsidian"]["ts_bg"] and
          report["paper"]["app_base"] != report["obsidian"]["app_base"], report["paper"])
    check("paper shaded playhead uses its theme token",
          report["paper"]["ts_box"] == report["paper"]["ts_alt"],
          (report["paper"]["ts_box"], report["paper"]["ts_alt"]))
    check("paper selectors follow the light theme",
          report["paper"]["sel_bg"] == report["paper"]["ts_alt"] and
          report["paper"]["sel_font"][0] == report["paper"]["font"] and
          report["paper"]["sel_geom"][0] == 98 and report["paper"]["sel_geom"][2] == 98 and
          report["paper"]["sel_geom"][1] >= 20 and report["paper"]["sel_geom"][3] >= 20,
          (report["paper"]["sel_bg"], report["paper"]["sel_font"], report["paper"]["sel_geom"]))
    check("theme switches keep the Slider column widths and propagate padding",
          report["custom"]["cur_w"] == 51 and report["custom"]["field_w"] == [51, 51] and
          report["obsidian"]["cur_w"] == 51 and report["paper"]["cur_w"] == 51 and
          report["obsidian"]["cur_h"] >= 20 and report["custom"]["cur_h"] > 20,
          {k: (report[k]["cur_w"], report[k]["cur_h"], report[k]["field_w"]) for k in ("obsidian", "custom", "paper")})
    report["classic_again"] = select("classic")
    verify_ticks("classic again")
    check("switching back to Classic restores the look and geometry",
          report["classic_again"]["ts_bg"] == report["classic"]["ts_bg"] and
          report["classic_again"]["ts_box"] == report["classic"]["ts_box"] and
          report["classic_again"]["rs_bar"] == report["classic"]["rs_bar"] and
          report["classic_again"]["font"] == report["classic"]["font"] and
          report["classic_again"]["point_size"] == 12 and
          report["classic_again"]["ts_w"] == 2226 and report["classic_again"]["rs_w"] == 1706 and
          report["classic_again"]["play_w"] == 215 and report["classic_again"]["ts_h"] == 34 and
          report["classic_again"]["field_w"] == [51, 51] and
          report["classic_again"]["sel_bg"] == report["classic"]["sel_bg"] and
          report["classic_again"]["sel_font"] == report["classic"]["sel_font"] and
          report["classic_again"]["cur_h"] == 20,
          {k: report["classic_again"][k] for k in ("ts_w", "ts_box", "ts_h", "rs_w", "play_w", "field_w", "cur_h",
                                                   "sel_bg", "sel_font")})
    check("no check failures", not failures, failures)
    done()

def range_selectors(done):
    w = window()
    al = w.findChild(QtWidgets.QComboBox, "animLayerBox")
    def items(c):
        return [c.itemText(i) for i in range(c.count())]
    def pick(c, text):
        i = c.findText(text)
        check("selector lists " + text, i >= 0, items(c))
        if i >= 0:
            c.setCurrentIndex(i)
            c.activated.emit(i)
        QTest.qWait(200)
    def anim_editor():
        return next((x for x in w.findChildren(QtWidgets.QWidget)
                     if x.metaObject().className() == "az::AnimLayerEditor"), None)
    def layer_tree():
        ed = anim_editor()
        return ed.findChild(QtWidgets.QTreeWidget) if ed else None
    def tree_state():
        tr = layer_tree()
        out = {}
        if tr is None:
            return out
        def walk(it):
            out[it.data(0, QtCore.Qt.UserRole)] = it.isSelected()
            for k in range(it.childCount()):
                walk(it.child(k))
        for i in range(tr.topLevelItemCount()):
            walk(tr.topLevelItem(i))
        return out
    def tree_select(names):
        tr = layer_tree()
        if tr is None:
            return False
        tr.clearSelection()
        def walk(it):
            for k in range(it.childCount()):
                walk(it.child(k))
            if it.data(0, QtCore.Qt.UserRole) in names:
                it.setSelected(True)
        for i in range(tr.topLevelItemCount()):
            walk(tr.topLevelItem(i))
        QTest.qWait(280)
        return True
    try:
        check("Anim Layer selector starts at No Anim Layer",
              al.currentText() == "No Anim Layer" and items(al) == ["No Anim Layer"], items(al))
        mel_q("animLayer L1; animLayer L2;")
        QTest.qWait(350)
        check("Anim Layer selector lists BaseAnimation and created layers",
              items(al)[:4] == ["No Anim Layer", "BaseAnimation", "L1", "L2"] and
              al.currentText() == "No Anim Layer", items(al))
        pick(al, "L1")
        check("choosing a layer in the selector selects it in the editor and host",
              al.currentText() == "L1" and al.currentData() == "L1" and
              mel_q("animLayer -q -selected L1") is True and
              mel_q("animLayer -q -preferred L1") is True and
              mel_q("animLayer -q -selected BaseAnimation") is False,
              (al.currentText(), al.currentData(), mel_q("animLayerOptions")))
        st = tree_state()
        check("Anim Layer Editor reflects the selector choice",
              st.get("L1") is True and st.get("L2") is False and st.get("BaseAnimation") is False, st)
        tree_select(["BaseAnimation"])
        check("choosing BaseAnimation in the Anim Layer Editor updates the selector live",
              al.currentText() == "BaseAnimation" and
              mel_q("animLayer -q -selected BaseAnimation") is True and
              mel_q("animLayer -q -selected L1") is False, (al.currentText(), tree_state()))
        pick(al, "L1")
        st = tree_state()
        check("selector choice updates the Anim Layer Editor back",
              st.get("L1") is True and st.get("BaseAnimation") is False and
              mel_q("animLayer -q -selected L1") is True, st)
        tree_select(["L1", "L2"])
        check("multiple layer selection shows live in the selector",
              al.currentText().endswith(" ++") and al.currentData() == "__multiple__" and
              mel_q("animLayer -q -selected L1") is True and mel_q("animLayer -q -selected L2") is True,
              (al.currentText(), al.currentData(), items(al), tree_state()))
        pick(al, "L2")
        check("picking one layer from a multiple selection makes it sole selected",
              al.currentText() == "L2" and mel_q("animLayer -q -selected L1") is False and
              mel_q("animLayer -q -selected L2") is True and tree_state().get("L2") is True,
              (al.currentText(), tree_state()))
        ed = anim_editor()
        new_btn = next((b for b in ed.findChildren(QtWidgets.QToolButton)
                        if b.toolTip() == "Create Empty Layer"), None) if ed else None
        check("Anim Layer Editor create button exists", new_btn is not None)
        if new_btn is not None:
            new_btn.click()
            QTest.qWait(350)
            created = [n for n in items(al) if n not in ("No Anim Layer", "BaseAnimation", "L1", "L2")]
            check("creating a layer in the editor updates the selector and makes it current",
                  len(created) >= 1 and al.currentText() == created[-1] and
                  mel_q("animLayer -q -selected " + created[-1]) is True,
                  (created, al.currentText()))
            if created:
                old = created[-1]
                mel_q("rename " + old + " L3;")
                QTest.qWait(320)
                check("renaming a layer updates the selector live",
                      "L3" in items(al) and old not in items(al) and al.currentText() == "L3",
                      (items(al), al.currentText()))
                mel_q("delete L3;")
                QTest.qWait(320)
                check("deleting a layer updates the selector live",
                      "L3" not in items(al) and al.currentText() not in ("L3", ""),
                      (items(al), al.currentText()))
        pick(al, "BaseAnimation")
        check("BaseAnimation can be chosen in the selector",
              al.currentText() == "BaseAnimation" and
              mel_q("animLayer -q -selected BaseAnimation") is True, al.currentText())
        pick(al, "No Anim Layer")
        check("No Anim Layer clears the selected layers in the editor and host",
              al.currentText() == "No Anim Layer" and al.currentData() == "" and
              mel_q("animLayer -q -selected L1") is False and
              mel_q("animLayer -q -selected L2") is False and
              mel_q("animLayer -q -selected BaseAnimation") is False, tree_state())
        pick(al, "L1")
        check("Anim Layer selector final selection", al.currentText() == "L1" and
              mel_q("animLayer -q -selected L1") is True)
    except Exception:
        failures.append("range_selectors exception")
        with open(RESULT, "a") as f:
            f.write("FAIL range_selectors exception " + traceback.format_exc() + "\n")
    done()

def character_sets(done):
    w = window()
    ch = w.findChild(QtWidgets.QComboBox, "characterSetBox")
    def items(c):
        return [c.itemText(i) for i in range(c.count())]
    def pick(c, text):
        i = c.findText(text)
        check("character selector lists " + text, i >= 0, items(c))
        if i >= 0:
            c.setCurrentIndex(i)
            c.activated.emit(i)
        QTest.qWait(260)
    def editor():
        return next((x for x in app.topLevelWidgets()
                     if isinstance(x, QtWidgets.QDialog) and x.isVisible() and
                     x.windowTitle() == "Relationship Editor"), None)
    def char_lists(ed):
        return (ed.findChild(QtWidgets.QTreeWidget, "relationshipCharacterSets"),
                ed.findChild(QtWidgets.QTreeWidget, "relationshipObjects"))
    def find_item(tree, text):
        def walk(it):
            if it.text(0) == text:
                return it
            for i in range(it.childCount()):
                hit = walk(it.child(i))
                if hit is not None:
                    return hit
            return None
        if tree is None:
            return None
        if hasattr(tree, "topLevelItemCount"):
            for i in range(tree.topLevelItemCount()):
                hit = walk(tree.topLevelItem(i))
                if hit is not None:
                    return hit
            return None
        return walk(tree)
    def click_row(tree, item):
        row = tree.itemWidget(item, 0)
        if row is None:
            return False
        QTest.mouseClick(row, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(80, row.height() // 2))
        return True
    def objects_buttons(tree, item):
        row = tree.itemWidget(item, 0)
        return row.findChildren(QtWidgets.QToolButton) if row else []
    def select_character_row(ed, text):
        left, _ = char_lists(ed)
        item = find_item(left, text)
        if item is not None:
            left.setCurrentItem(item)
            QTest.qWait(320)
            return True
        return False
    find_menu = lambda title: next((m for m in w.findChildren(QtWidgets.QMenu) if m.title().replace("&", "") == title), None)
    try:
        check("Character Set selector starts at No Character Set",
              ch.currentText() == "No Character Set" and items(ch) == ["No Character Set"], items(ch))
        mel_q("polyCube -n selBox; addAttr -ln custom -at double -k 1 selBox; select -r selBox; character -n hero selBox;")
        QTest.qWait(350)
        check("Character Set selector lists character nodes without choosing current",
              items(ch) == ["No Character Set", "hero"] and ch.currentText() == "No Character Set",
              (items(ch), ch.currentText()))
        pick(ch, "hero")
        check("choosing a character set writes currentCharacters",
              ch.currentText() == "hero" and ch.currentData() == "hero" and
              mel_q("currentCharacters -q") == ["hero"],
              (ch.currentText(), ch.currentData(), mel_q("currentCharacters -q")))
        mel_q("currentCharacters -clear;")
        QTest.qWait(300)
        check("clearing currentCharacters updates the Character Set selector live",
              ch.currentText() == "No Character Set" and ch.currentData() == "",
              (ch.currentText(), ch.currentData()))
        mel_q("currentCharacters hero;")
        QTest.qWait(300)
        check("setting currentCharacters by command updates the selector live",
              ch.currentText() == "hero", ch.currentText())
        mel_q("select -r selBox; performCreateSubcharacter 0;")
        QTest.qWait(350)
        check("subcharacters are listed and can be current",
              "subCharacter1" in items(ch) and ch.currentText() == "subCharacter1",
              (items(ch), ch.currentText()))
        mel_q("delete subCharacter1; currentCharacters hero; polyCube -n altBox; character -n alt altBox;")
        QTest.qWait(350)
        check("deleting a subcharacter updates the Character Set selector",
              "subCharacter1" not in items(ch) and "alt" in items(ch) and ch.currentText() == "hero" and
              ch.currentData() == "hero",
              (items(ch), ch.currentText(), ch.currentData()))
        mel_q("currentCharacters hero alt;")
        QTest.qWait(300)
        check("multiple current characters select by data, not label",
              ch.currentText() == "Multiple Character Sets" and ch.currentData() == "__multiple__",
              (ch.currentText(), ch.currentData()))
        mel_q("currentCharacters hero;")
        QTest.qWait(300)
        check("returning to one character selects by data",
              ch.currentText() == "hero" and ch.currentData() == "hero",
              (ch.currentText(), ch.currentData()))
        rel_menu = find_menu("Relationship Editors")
        rel_act = next((a for a in rel_menu.actions() if a.text() == "Character Sets"), None) if rel_menu else None
        check("Relationship Editor Character Sets entry exists", rel_act is not None)
        if rel_act is not None:
            rel_act.trigger()
        QTest.qWait(300)
        ed = editor()
        check("Relationship Editor opens for character sets", ed is not None)
        if ed is not None:
            left, right = char_lists(ed)
            left_names = [left.topLevelItem(i).text(0) for i in range(left.topLevelItemCount())] if left else []
            check("Relationship Editor lists character sets", "hero" in left_names and "alt" in left_names, left_names)
            hero_item = find_item(left, "hero")
            alt_item = find_item(left, "alt")
            check("Relationship Editor marks the current character set",
                  hero_item is not None and hero_item.font(0).bold() and
                  alt_item is not None and not alt_item.font(0).bold(), left_names)
            if select_character_row(ed, "alt"):
                check("selecting a character in the Relationship Editor sets currentCharacters and selector",
                      mel_q("currentCharacters -q") == ["alt"] and ch.currentText() == "alt",
                      (mel_q("currentCharacters -q"), ch.currentText()))
            if select_character_row(ed, "hero"):
                check("selecting another character updates currentCharacters back",
                      mel_q("currentCharacters -q") == ["hero"] and ch.currentText() == "hero",
                      (mel_q("currentCharacters -q"), ch.currentText()))
            mode = ed.findChild(QtWidgets.QComboBox, "relationshipCharacterMode")
            check("Relationship Editor Character Editing mode exists", mode is not None)
            if mode is not None:
                mel_q("select -r selBox;")
                mode.setCurrentText("Character editing")
                QTest.qWait(320)
                left, right = char_lists(ed)
                sel = find_item(right, "selBox")
                check("Character editing lists selBox", sel is not None)
                if sel is not None:
                    buttons = objects_buttons(right, sel)
                    circle = next((b for b in buttons if b.objectName() == "relCircleExpander"), None)
                    if circle is not None:
                        circle.click()
                        QTest.qWait(220)
                    sel = find_item(right, "selBox")
                    attr = find_item(sel, "scaleX") if sel else None
                    check("Character editing exposes individual member attributes", attr is not None)
                    if attr is not None and click_row(right, attr):
                        QTest.qWait(320)
                        check("clicking an attribute in Character editing removes that plug from the set",
                              mel_q("character -im hero selBox.scaleX") is False)
                        sel = find_item(right, "selBox")
                        attr = find_item(sel, "scaleX") if sel else None
                        if attr is not None and click_row(right, attr):
                            QTest.qWait(320)
                            check("clicking the attribute again adds that plug back",
                                  mel_q("character -im hero selBox.scaleX") is True)
                mode.setCurrentText("Character membership")
                QTest.qWait(320)
                _, right = char_lists(ed)
                sel = find_item(right, "selBox")
                check("Character membership lists selBox", sel is not None)
                if sel is not None and click_row(right, sel):
                    QTest.qWait(320)
                    check("clicking an object in Character membership removes the whole object",
                          mel_q("character -im hero selBox.translateX") is False)
                    sel = find_item(right, "selBox")
                    if sel is not None and click_row(right, sel):
                        QTest.qWait(320)
                        check("clicking the object again adds its whole membership back",
                              mel_q("character -im hero selBox.translateX") is True)
                mode.setCurrentText("Character editing")
                QTest.qWait(250)
            mel_q("polyCube -n rootSel; polyCube -n childSel; addAttr -ln custom -at double -k 1 childSel; parent childSel rootSel; select -r rootSel;")
            QTest.qWait(280)
            edit_menu = next((m for m in ed.findChildren(QtWidgets.QMenu)
                              if m.objectName() == "relEditMenu"), None)
            create_act = None
            if edit_menu is not None:
                edit_menu.aboutToShow.emit()
                create_act = next((a for a in edit_menu.actions() if a.text() == "Create Character Set"), None)
            check("Relationship Editor Edit menu has Create Character Set", create_act is not None)
            if create_act is not None:
                create_act.trigger()
                dlg = None
                for _ in range(20):
                    QTest.qWait(50)
                    dlg = next((x for x in app.topLevelWidgets()
                                if isinstance(x, QtWidgets.QDialog) and x.isVisible() and
                                x.windowTitle() == "Create Character Set Options"), None)
                    if dlg is not None:
                        break
                check("Create Character Set Options opens", dlg is not None)
                if dlg is not None:
                    name_field = dlg.findChild(QtWidgets.QLineEdit, "createCharacterNameField")
                    below = dlg.findChild(QtWidgets.QCheckBox, "createCharacterHierarchyCheck")
                    except_mode = dlg.findChild(QtWidgets.QRadioButton, "createCharacterAllKeyableExcept")
                    ex_t = dlg.findChild(QtWidgets.QCheckBox, "createCharacterExcludeTranslate")
                    ex_r = dlg.findChild(QtWidgets.QCheckBox, "createCharacterExcludeRotate")
                    ex_s = dlg.findChild(QtWidgets.QCheckBox, "createCharacterExcludeScale")
                    ex_v = dlg.findChild(QtWidgets.QCheckBox, "createCharacterExcludeVisibility")
                    ex_d = dlg.findChild(QtWidgets.QCheckBox, "createCharacterExcludeDynamic")
                    check("Create Character Set Options has the reference rows",
                          all(x is not None for x in (name_field, below, except_mode, ex_t, ex_r, ex_s, ex_v, ex_d)),
                          [x is not None for x in (name_field, below, except_mode, ex_t, ex_r, ex_s, ex_v, ex_d)])
                    if all(x is not None for x in (name_field, below, except_mode, ex_t, ex_r, ex_s, ex_v, ex_d)):
                        check("Create Character Set Options defaults Visibility exclusion only when applicable",
                              ex_v.isChecked())
                        name_field.setText("optionRig")
                        below.setChecked(True)
                        except_mode.setChecked(True)
                        ex_t.setChecked(True)
                        ex_r.setChecked(False)
                        ex_s.setChecked(True)
                        ex_v.setChecked(True)
                        ex_d.setChecked(True)
                        check("Create Character Set Options enables the exclusions in All keyable except mode",
                              ex_d.isEnabled())
                        create = next((b for b in dlg.findChildren(QtWidgets.QPushButton) if b.text() == "Create Character Set"), None)
                        check("Create Character Set Options Create button exists", create is not None)
                        if create is not None:
                            create.click()
                            QTest.qWait(380)
                            check("Create Character Set creates the named set with hierarchy and exclusions",
                                  mel_q("currentCharacters -q") == ["optionRig"] and
                                  mel_q("ls -type character;").count("optionRig") == 1 and
                                  ch.currentText() == "optionRig",
                                  (mel_q("ls -type character;"), mel_q("currentCharacters -q"), ch.currentText()))
                            rig_members = mel_q("character -q optionRig;")
                            check("Create Character Set includes hierarchy below and applies exclusions",
                                  any("rootSel.rotateX" in str(x) for x in rig_members) and
                                  any("childSel.rotateX" in str(x) for x in rig_members) and
                                  not any("rootSel.translateX" in str(x) for x in rig_members) and
                                  not any("childSel.scaleX" in str(x) for x in rig_members) and
                                  not any("childSel.custom" in str(x) for x in rig_members) and
                                  not any("childSel.visibility" in str(x) for x in rig_members), rig_members)
            mel_q("currentCharacters hero;")
            QTest.qWait(300)
            mel_q("character -remove hero selBox.translateY;")
            QTest.qWait(300)
            mel_q("select -r selBox; channelBox -e -select selBox.translateY mainChannelBox;")
            QTest.qWait(350)
            key_menu = find_menu("Key")
            add_act = next((a for a in find_menu_actions(key_menu) if a.text() == "Add to Character Set"), None) if key_menu else None
            rem_act = next((a for a in find_menu_actions(key_menu) if a.text() == "Remove from Character Set"), None) if key_menu else None
            check("Key menu has Create Character Set, Add and Remove actions",
                  key_menu is not None and find_action(key_menu, "Create Character Set") is not None and
                  add_act is not None and rem_act is not None)
            if add_act is not None:
                add_act.trigger()
                QTest.qWait(300)
                check("Key > Add to Character Set adds the picked Channel Box channels",
                      mel_q("character -im hero selBox.translateY") is True,
                      mel_q("character -q hero;"))
            if rem_act is not None:
                rem_act.trigger()
                QTest.qWait(300)
                check("Key > Remove from Character Set removes the picked Channel Box channels",
                      mel_q("character -im hero selBox.translateY") is False,
                      mel_q("character -q hero;"))
            mel_q("polyCube -n traxCharBox; select -r traxCharBox;")
            mel_q("TraxEditor;")
            QTest.qWait(320)
            trax = next((x for x in app.topLevelWidgets()
                         if isinstance(x, QtWidgets.QWidget) and x.isVisible() and
                         x.windowTitle() == "Trax Editor"), None)
            check("Trax Editor window opens for character creation", trax is not None)
            if trax is not None:
                menus_keep = trax.findChildren(QtWidgets.QMenu)
                create_menu = next((m for m in menus_keep if m.title().replace("&", "") == "Create"), None)
                check("Trax Editor has the Create menu", create_menu is not None,
                      [m.title() for m in menus_keep])
                if create_menu is not None:
                    char_set_act = next((a for a in create_menu.actions() if a.text() == "Character Set..."), None)
                    check("Trax Editor Create menu has Character Set...", char_set_act is not None,
                          [a.text() for a in create_menu.actions()])
                    if char_set_act is not None:
                        def fill_trax_name():
                            dlg = next((x for x in app.topLevelWidgets()
                                        if isinstance(x, QtWidgets.QInputDialog) and x.isVisible()), None)
                            if dlg is None:
                                QtCore.QTimer.singleShot(40, fill_trax_name)
                                return
                            le = dlg.findChild(QtWidgets.QLineEdit)
                            if le is not None:
                                le.setText("traxChar")
                            dlg.accept()
                        QtCore.QTimer.singleShot(60, fill_trax_name)
                        char_set_act.trigger()
                        QTest.qWait(350)
                        check("Trax Editor Character Set... creates and makes current the named character",
                              "traxChar" in items(ch) and mel_q("currentCharacters -q") == ["traxChar"] and
                              ch.currentText() == "traxChar" and
                              mel_q("ls -type character;").count("traxChar") == 1,
                              (items(ch), mel_q("currentCharacters -q"), ch.currentText()))
            ed.hide()
    except Exception:
        failures.append("character_sets exception")
        with open(RESULT, "a") as f:
            f.write("FAIL character_sets exception " + traceback.format_exc() + "\n")
    done()


def scripted_character_boxes(done):
    expected = ["Translate", "Rotate", "Scale", "Visibility", "Dynamic"]
    def script_window(title):
        return next((x for x in app.topLevelWidgets()
                     if isinstance(x, QtWidgets.QWidget) and not isinstance(x, QtWidgets.QDialog) and
                     x.isVisible() and x.windowTitle() == title), None)
    def wait_window(title):
        for _ in range(40):
            QTest.qWait(50)
            found = script_window(title)
            if found is not None:
                QTest.qWait(100)
                return found
        return None
    def exclusion_checks(dlg):
        boxes = dlg.findChildren(QtWidgets.QCheckBox)
        by_label = {c.text(): c for c in boxes if c.text() in expected}
        return boxes, by_label
    def set_option_vars(pairs):
        for var, val in pairs:
            if isinstance(val, str):
                mel_q('optionVar -stringValue %s "%s";' % (var, val))
            else:
                mel_q("optionVar -intValue %s %d;" % (var, val))
    try:
        mel_q("if (`exists hideOptionBoxNow`) hideOptionBoxNow();")
        QTest.qWait(120)

        # Create Character Set options from the bundled script.
        mel_q("polyCube -n scriptBox; addAttr -ln custom -at double -k 1 scriptBox; select -r scriptBox;")
        set_option_vars([
            ("createCharacterName", "scriptRig"), ("createCharacterHierarchy", 1),
            ("createCharacterAttributes", 3), ("createCharacterExcludeTranslate", 0),
            ("createCharacterExcludeRotate", 0), ("createCharacterExcludeScale", 0),
            ("createCharacterExcludeVisibility", 0), ("createCharacterExcludeDynamic", 0),
        ])
        mel_q("performCreateCharacter 1;")
        dlg = wait_window("Create Character Set Options")
        check("scripted Create Character Set Options opens", dlg is not None)
        if dlg is not None:
            boxes, by_label = exclusion_checks(dlg)
            check("scripted Create Character Set Options shows all five exclusion checkboxes",
                  [l for l in expected if l in by_label] == expected and len(by_label) == 5 and
                  all(by_label[l].isVisible() for l in expected),
                  [c.text() for c in boxes])
            dynamic = by_label.get("Dynamic")
            check("scripted character Dynamic checkbox is clickable",
                  dynamic is not None and dynamic.isEnabled(),
                  dynamic.isEnabled() if dynamic is not None else None)
            if dynamic is not None:
                check("scripted character Dynamic starts from optionVar state",
                      not dynamic.isChecked() and mel_q("checkBoxGrp -q -v5 createCharacterExclude;") is False,
                      (dynamic.isChecked(), mel_q("checkBoxGrp -q -v5 createCharacterExclude;")))
                QTest.mouseClick(dynamic, QtCore.Qt.LeftButton)
                QTest.qWait(180)
                check("clicking Dynamic in the scripted character dialog updates host value5",
                      dynamic.isChecked() and mel_q("checkBoxGrp -q -v5 createCharacterExclude;") is True,
                      (dynamic.isChecked(), mel_q("checkBoxGrp -q -v5 createCharacterExclude;")))
                mel_q("checkBoxGrp -e -v5 0 createCharacterExclude;")
                QTest.qWait(120)
                check("host value5 edit unchecks the scripted character Dynamic checkbox",
                      not dynamic.isChecked(), dynamic.isChecked())
                QTest.mouseClick(dynamic, QtCore.Qt.LeftButton)
                QTest.qWait(120)
                create = next((b for b in dlg.findChildren(QtWidgets.QPushButton)
                               if b.text() == "Create Character Set"), None)
                check("scripted Create Character Set button exists", create is not None)
                if create is not None:
                    create.click()
                    QTest.qWait(380)
                    rig = mel_q("character -q scriptRig;")
                    if not isinstance(rig, (list, tuple)):
                        rig = [rig]
                    check("scripted Create Character Set applies the clicked Dynamic exclusion",
                          mel_q("currentCharacters -q") == ["scriptRig"] and
                          any("translateX" in str(x) for x in rig) and
                          not any("scriptBox.custom" in str(x) for x in rig),
                          (mel_q("currentCharacters -q"), rig))
        mel_q("if (`exists hideOptionBoxNow`) hideOptionBoxNow();")
        QTest.qWait(180)

        # Create Subcharacter Set options from the bundled script.
        mel_q("polyCube -n subScriptBox; addAttr -ln custom -at double -k 1 subScriptBox; select -r subScriptBox;")
        set_option_vars([
            ("createSubCharacterName", "scriptSub"), ("createSubCharacterAttributes", 3),
            ("createSubCharacterExcludeTranslate", 0), ("createSubCharacterExcludeRotate", 0),
            ("createSubCharacterExcludeScale", 0), ("createSubCharacterExcludeVisibility", 0),
            ("createSubCharacterExcludeDynamic", 0),
        ])
        mel_q("performCreateSubcharacter 1;")
        sdlg = wait_window("Create Subcharacter Set Options")
        check("scripted Create Subcharacter Set Options opens", sdlg is not None)
        if sdlg is not None:
            boxes, by_label = exclusion_checks(sdlg)
            check("scripted Create Subcharacter Set Options shows all five exclusion checkboxes",
                  [l for l in expected if l in by_label] == expected and len(by_label) == 5 and
                  all(by_label[l].isVisible() for l in expected),
                  [c.text() for c in boxes])
            dynamic = by_label.get("Dynamic")
            check("scripted subcharacter Dynamic checkbox is clickable",
                  dynamic is not None and dynamic.isEnabled(),
                  dynamic.isEnabled() if dynamic is not None else None)
            if dynamic is not None:
                check("scripted subcharacter Dynamic starts from optionVar state",
                      not dynamic.isChecked() and mel_q("checkBoxGrp -q -v5 createSubCharacterExclude;") is False,
                      (dynamic.isChecked(), mel_q("checkBoxGrp -q -v5 createSubCharacterExclude;")))
                QTest.mouseClick(dynamic, QtCore.Qt.LeftButton)
                QTest.qWait(180)
                check("clicking Dynamic in the scripted subcharacter dialog updates host value5",
                      dynamic.isChecked() and mel_q("checkBoxGrp -q -v5 createSubCharacterExclude;") is True,
                      (dynamic.isChecked(), mel_q("checkBoxGrp -q -v5 createSubCharacterExclude;")))
                mel_q("checkBoxGrp -e -v5 0 createSubCharacterExclude;")
                QTest.qWait(120)
                check("host value5 edit unchecks the scripted subcharacter Dynamic checkbox",
                      not dynamic.isChecked(), dynamic.isChecked())
                QTest.mouseClick(dynamic, QtCore.Qt.LeftButton)
                QTest.qWait(120)
                create = next((b for b in sdlg.findChildren(QtWidgets.QPushButton)
                               if b.text() == "Create Subcharacter Set"), None)
                check("scripted Create Subcharacter Set button exists", create is not None)
                if create is not None:
                    create.click()
                    QTest.qWait(380)
                    sub = mel_q("character -q scriptSub;")
                    if not isinstance(sub, (list, tuple)):
                        sub = [sub]
                    check("scripted Create Subcharacter Set applies the clicked Dynamic exclusion",
                          mel_q("currentCharacters -q") == ["scriptSub"] and
                          any("translateX" in str(x) for x in sub) and
                          not any("subScriptBox.custom" in str(x) for x in sub),
                          (mel_q("currentCharacters -q"), sub))
        mel_q("if (`exists hideOptionBoxNow`) hideOptionBoxNow();")
        QTest.qWait(120)
    except Exception:
        failures.append("scripted_character_boxes exception")
        with open(RESULT, "a") as f:
            f.write("FAIL scripted_character_boxes exception " + traceback.format_exc() + "\n")
    done()

def timeline_selection(done):
    w = window()
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    state = {}

    def key_times(name):
        vals = mel_q("keyframe -q -tc %s.tx" % name)
        if not isinstance(vals, (list, tuple)):
            vals = [vals]
        return sorted(float(v) for v in vals)

    def near(a, b, eps=1e-4):
        return abs(float(a) - float(b)) <= eps

    def near_list(got, want, eps=1e-4):
        return len(got) == len(want) and all(near(a, b, eps) for a, b in zip(got, want))

    def undo_pos():
        h = mel_q("undoInfo -history true")
        if isinstance(h, dict):
            return int(h.get("position", 0))
        if isinstance(h, str) and "'position':" in h:
            try:
                return int(h.split("'position':")[1].split(",")[0].strip())
            except Exception:
                return 0
        return 0

    def fx(frame):
        return (frame - ts.viewStart()) / max(1.0, ts.viewEnd() - ts.viewStart()) * ts.width()

    def send(kind, x, y, button, buttons, mods=QtCore.Qt.NoModifier):
        pos = QtCore.QPointF(float(x), float(y))
        gpos = QtCore.QPointF(ts.mapToGlobal(QtCore.QPoint(int(x), int(y))))
        ev = QtGui.QMouseEvent(kind, pos, gpos, button, buttons, mods)
        QtWidgets.QApplication.sendEvent(ts, ev)
        app.processEvents()

    def bounds():
        return (ts.selectionStart(), ts.selectionEnd())

    def label():
        return ts.selectionLabel()

    def image():
        return ts.grab().toImage()

    def is_light(c):
        return c.red() > 195 and c.green() > 210 and c.blue() > 220

    def light_column(img, cx, rows=(2, 32)):
        x = int(round(cx))
        best = None
        for xx in range(max(0, x - 3), min(img.width(), x + 4)):
            seq = [is_light(img.pixelColor(xx, y)) for y in range(rows[0], rows[1] + 1)]
            n = sum(seq)
            trans = sum(1 for a, b in zip(seq, seq[1:]) if a != b)
            if best is None or n > best[0]:
                best = (n, trans, xx, seq)
        return best or (0, 0, x, [])

    def red_dash_column(img, cx, rows=(16, 32)):
        x = int(round(cx))
        best = (0, 0, x, [])
        for xx in range(max(0, x - 3), min(img.width(), x + 4)):
            seq = []
            for y in range(rows[0], rows[1] + 1):
                c = img.pixelColor(xx, y)
                seq.append(c.red() > 145 and c.green() < 125 and c.blue() < 135)
            n = sum(seq)
            trans = sum(1 for a, b in zip(seq, seq[1:]) if a != b)
            if n > best[0]:
                best = (n, trans, xx, seq)
        return best

    def full_height_red(img, frame, color="#cc2828"):
        x = int(round(fx(frame)))
        rows = (0, ts.height() // 2, ts.height() - 1)
        return all(any(img.pixelColor(xx, y).name() == color for xx in range(max(0, x - 5), min(img.width(), x + 6)))
                   for y in rows)

    def white_boxes(img, y=1):
        xs = [x for x in range(img.width()) if all(c > 225 for c in img.pixelColor(x, y).getRgb()[:3])]
        runs = []
        for x in xs:
            if runs and x - runs[-1][-1] <= 2:
                runs[-1].append(x)
            else:
                runs.append([x])
        return [(r[0], r[-1], len(r)) for r in runs if len(r) >= 12]

    def handle_white(img, cx):
        x = int(round(cx))
        n = 0
        for xx in range(max(0, x - 7), min(img.width(), x + 8)):
            for y in range(13, 27):
                c = img.pixelColor(xx, y)
                if c.red() > 215 and c.green() > 215 and c.blue() > 215:
                    n += 1
        return n

    def blue_pixels(img, x, y):
        c = img.pixelColor(min(max(0, int(x)), img.width() - 1), min(max(0, int(y)), img.height() - 1))
        return abs(c.red() - 48) <= 12 and abs(c.green() - 77) <= 12 and abs(c.blue() - 93) <= 12

    def blue_over_height(img, frame):
        x = int(round(fx(frame)))
        for xx in range(max(0, x - 4), min(img.width(), x + 5)):
            if all(blue_pixels(img, xx, y) for y in (2, 17, 30)):
                return True
        return False

    try:
        # Fresh object and a clean view.
        mel_q("polyCube -n tlSel;")
        for i, t in enumerate((20, 41, 53, 57, 60, 70, 90, 114, 150)):
            mel_q("setKeyframe -t %d -v %d -at tx tlSel;" % (t, i))
        mel_q("select -r tlSel; timeControl -e -showKeys active; playbackOptions -e -min 1 -max 200; currentTime 34;")
        QTest.qWait(280)
        if abs(ts.viewStart() - 1.0) > 1e-6 or abs(ts.viewEnd() - 200.0) > 1e-6:
            QTest.mouseDClick(ts, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier, QtCore.QPoint(8, 15))
            QTest.qWait(160)
        # Shift-drag 41..90: live blue selection, two badges and all three handles.
        p0 = QtCore.QPointF(fx(41), 18.0)
        p1 = QtCore.QPointF(fx(90), 18.0)
        send(QtCore.QEvent.MouseButtonPress, p0.x(), p0.y(), QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, p1.x(), p1.y(), QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(80)
        live = image()
        check("Shift-drag selects the live 41 to 90 range",
              ts.hasSelection() and near(ts.selectionStart(), 41.0) and near(ts.selectionEnd(), 91.0) and
              label() == "41 — 90", (ts.hasSelection(), bounds(), label()))
        check("selection fill is translucent Classic blue over the whole Time Slider height",
              blue_over_height(live, 64.5),
              [live.pixelColor(int(fx(64.5)), y).name() for y in (2, 17, 30)])
        boxes = white_boxes(live, 1)
        check("Shift-drag creation shows both live frame badges",
              len(boxes) >= 2 and any(abs((a + b) / 2 - (fx(41) + 8)) <= 16 for a, b, n in boxes) and
              any(abs((a + b) / 2 - (fx(91) - 8)) <= 16 for a, b, n in boxes), boxes)
        check("selection shows left, centre and right handles",
              handle_white(live, fx(41) + 8) >= 3 and handle_white(live, (fx(41) + fx(91)) / 2) >= 3 and
              handle_white(live, fx(91) - 8) >= 3,
              (handle_white(live, fx(41) + 8), handle_white(live, (fx(41) + fx(91)) / 2), handle_white(live, fx(91) - 8)))
        sel_col = light_column(live, fx(60), (17, 32))
        red_out = full_height_red(live, 20)
        check("selected integer key ticks turn white while outside key ticks stay red",
              sel_col[0] >= 10 and red_out, (sel_col[:3], red_out))
        send(QtCore.QEvent.MouseButtonRelease, p1.x(), p1.y(), QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(180)
        check("releasing Shift-drag keeps the selected range and host range state",
              ts.hasSelection() and label() == "41 — 90" and mel_q("timeControl -q -rv") is True,
              (bounds(), label(), mel_q("timeControl -q -rv")))
        after_select = image()
        check("selection blue overlay remains after releasing Shift",
              blue_over_height(after_select, 64.5))
        # Clicking outside deselects and scrubs; Shift-drag reselects.
        send(QtCore.QEvent.MouseButtonPress, fx(6), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseButtonRelease, fx(6), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(180)
        cleared = image()
        check("clicking outside clears the blue selection and badge state",
              not ts.hasSelection() and mel_q("timeControl -q -rv") is False and
              not blue_over_height(cleared, 64.5) and len(white_boxes(cleared, 1)) == 0,
              (ts.hasSelection(), mel_q("timeControl -q -rv")))
        send(QtCore.QEvent.MouseButtonPress, fx(41), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(90), 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(90), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        check("reselecting with Shift-drag restores the range and blue fill",
              ts.hasSelection() and label() == "41 — 90" and blue_over_height(image(), 64.5),
              (bounds(), label()))
        # Hovering the centre handle shows the single range badge.
        mid_x = (fx(41) + fx(91)) / 2
        send(QtCore.QEvent.MouseMove, mid_x, 20.0, QtCore.Qt.NoButton, QtCore.Qt.NoButton)
        QTest.qWait(80)
        hover = image()
        hbox = white_boxes(hover, 1)
        check("hovering the centre handle shows one start-end badge",
              len(hbox) >= 1 and any(abs((a + b) / 2 - mid_x) <= 40 for a, b, n in hbox), hbox)
        # Move the selected range six frames right live and release.
        before_move = key_times("tlSel")
        undo_before = undo_pos()
        send(QtCore.QEvent.MouseButtonPress, mid_x, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseMove, mid_x + 6.0 * (fx(1) - fx(0)), 20.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(120)
        moving = image()
        moved_live = key_times("tlSel")
        check("dragging inside the selection moves bounds and keys live by six frames",
              near(ts.selectionStart(), 47.0) and near(ts.selectionEnd(), 97.0) and
              label() == "47 — 96" and near_list(moved_live, [20, 47, 59, 63, 66, 76, 96, 114, 150]),
              (bounds(), label(), moved_live))
        check("move drag shows the updating start-end centre badge",
              blue_over_height(moving, 84.5) and len(white_boxes(moving, 1)) >= 1,
              white_boxes(moving, 1))
        send(QtCore.QEvent.MouseButtonRelease, mid_x + 6.0 * (fx(1) - fx(0)), 20.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(220)
        check("releasing the move commits the shifted selection and a single undo step",
              near_list(key_times("tlSel"), [20, 47, 59, 63, 66, 76, 96, 114, 150]) and
              label() == "47 — 96" and undo_pos() == undo_before + 1,
              (key_times("tlSel"), label(), undo_before, undo_pos()))
        # Fresh keyed object for scaling and Snap.
        mel_q("polyCube -n tlScale;")
        for i, t in enumerate((20, 53, 57, 60, 70, 90, 106, 150)):
            mel_q("setKeyframe -t %d -v %d -at tx tlScale;" % (t, i))
        mel_q("select -r tlScale; timeControl -e -showKeys active; currentTime 34;")
        QTest.qWait(220)
        send(QtCore.QEvent.MouseButtonPress, fx(53), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(106), 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(106), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        check("range 53 to 106 selected for scaling",
              ts.hasSelection() and near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), 107.0) and
              label() == "53 — 106", (bounds(), label()))
        old_hi = ts.selectionEnd()
        new_hi = 115.0
        scale_undo_before = undo_pos()
        x_handle = fx(old_hi) - 8
        x_new = fx(new_hi) - 8
        send(QtCore.QEvent.MouseButtonPress, x_handle, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseMove, x_new, 20.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(140)
        scaling = image()
        scaled_live = key_times("tlScale")
        want_live = [20.0, 53.0, 53.0 + (57.0 - 53.0) * 62.0 / 54.0, 53.0 + (60.0 - 53.0) * 62.0 / 54.0,
                     53.0 + (70.0 - 53.0) * 62.0 / 54.0, 53.0 + (90.0 - 53.0) * 62.0 / 54.0,
                     53.0 + (106.0 - 53.0) * 62.0 / 54.0, 150.0]
        check("dragging the right handle scales selected keys live and creates fractional times",
              near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), new_hi) and
              near_list(scaled_live, want_live), (bounds(), scaled_live, want_live))
        sbox = white_boxes(scaling, 1)
        check("right boundary drag shows its frame badge",
              len(sbox) >= 1 and any(abs((a + b) / 2 - (fx(new_hi) - 8)) <= 16 for a, b, n in sbox), sbox)
        frac_sel = want_live[4]
        sel_dash = light_column(scaling, fx(frac_sel), (16, 32))
        int_sel = light_column(scaling, fx(53), (16, 32))
        check("selected fractional key tick draws dashed while an integer selected tick is solid",
              sel_dash[0] >= 5 and sel_dash[1] >= 3 and int_sel[0] >= 10,
              (frac_sel, sel_dash[:3], int_sel[:3]))
        send(QtCore.QEvent.MouseButtonRelease, x_new, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(240)
        check("scaling commits fractional key times and one undo step",
              near_list(key_times("tlScale"), want_live) and label() == "53 — 114" and
              undo_pos() == scale_undo_before + 1,
              (key_times("tlScale"), want_live, label(), scale_undo_before, undo_pos()))
        check("selected fractional tick stays dashed after release",
              light_column(image(), fx(frac_sel), (16, 32))[1] >= 3)
        # Deselect: fractional keys turn red and dashed, then reselect for Snap.
        send(QtCore.QEvent.MouseButtonPress, fx(8), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseButtonRelease, fx(8), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(160)
        unselected = image()
        red_dash = red_dash_column(unselected, fx(frac_sel), (16, 32))
        check("unselected fractional key ticks draw red dashes",
              not ts.hasSelection() and red_dash[0] >= 4 and red_dash[1] >= 3,
              (red_dash[:3], red_dash[1]))
        send(QtCore.QEvent.MouseButtonPress, fx(53), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(114), 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(114), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        check("reselecting the scaled range enables Snap",
              ts.hasSelection() and near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), 115.0) and
              label() == "53 — 114", (bounds(), label()))
        # Right-click menu Snap action snaps the selected fractional keys to nearest frames and clears selection.
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        snap_act = find_action(popup, "Snap") if popup else None
        check("Time Slider menu Snap action is available for the selected range", snap_act is not None)
        if snap_act is not None:
            snap_act.trigger()
        QTest.qWait(260)
        snapped = key_times("tlScale")
        want_snap = [20.0, 53.0, 58.0, 61.0, 73.0, 95.0, 114.0, 150.0]
        check("Snap moves the selected fractional keys to the nearest whole frames",
              near_list(snapped, want_snap), (snapped, want_snap))
        check("Snap clears the blue selection and host range",
              not ts.hasSelection() and mel_q("timeControl -q -rv") is False,
              (ts.hasSelection(), mel_q("timeControl -q -rv")))
        snap_img = image()
        check("after Snap fractional dashes become solid red ticks over the whole slider height",
              not blue_over_height(snap_img, 64.5) and
              full_height_red(snap_img, 61) and full_height_red(snap_img, 73) and full_height_red(snap_img, 114) and
              not light_column(snap_img, fx(61), (16, 32))[0] >= 4 and
              red_dash_column(snap_img, fx(72.5185), (16, 32))[0] < 2,
              (red_dash_column(snap_img, fx(72.5185), (16, 32))[:3],
               light_column(snap_img, fx(61), (16, 32))[:3]))
        if popup:
            popup.hide()
        # Left boundary scaling anchors the opposite (right) edge.
        mel_q("polyCube -n tlLeft;")
        for i, t in enumerate((20, 53, 57, 60, 70, 90, 106, 150)):
            mel_q("setKeyframe -t %d -v %d -at tx tlLeft;" % (t, i))
        mel_q("select -r tlLeft; timeControl -e -showKeys active; currentTime 34;")
        QTest.qWait(220)
        send(QtCore.QEvent.MouseButtonPress, fx(53), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(106), 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(106), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        left_undo_before = undo_pos()
        xl0 = fx(53) + 8
        xl1 = fx(60) + 8
        send(QtCore.QEvent.MouseButtonPress, xl0, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseMove, xl1, 20.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(140)
        left_live = image()
        place_left = lambda t: 107.0 + (t - 107.0) * 47.0 / 54.0
        want_left = [20.0, place_left(53.0), place_left(57.0), place_left(60.0), place_left(70.0), place_left(90.0),
                     place_left(106.0), 150.0]
        check("dragging the left handle scales selected keys live with the right edge anchored",
              near(ts.selectionStart(), 60.0) and near(ts.selectionEnd(), 107.0) and label() == "60 — 106" and
              near_list(key_times("tlLeft"), want_left),
              (bounds(), label(), key_times("tlLeft"), want_left))
        lbox = white_boxes(left_live, 1)
        check("left boundary drag shows its frame badge",
              len(lbox) >= 1 and any(abs((a + b) / 2 - (fx(60.0) + 8)) <= 16 for a, b, n in lbox), lbox)
        check("left boundary scaling creates a dashed white fractional tick",
              light_column(left_live, fx(place_left(57.0)), (16, 32))[1] >= 3)
        send(QtCore.QEvent.MouseButtonRelease, xl1, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(220)
        check("left boundary scaling commits with one undo step",
              near_list(key_times("tlLeft"), want_left) and undo_pos() == left_undo_before + 1,
              (key_times("tlLeft"), left_undo_before, undo_pos()))
        # Fractional range text keeps more precision than the old 6-digit format.
        mel_q("select -r tlLeft; timeControl -e -snap 0;")
        QTest.qWait(140)
        send(QtCore.QEvent.MouseButtonPress, 123.25, 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, 456.75, 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, 456.75, 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        lo_frac, hi_frac = ts.selectionStart(), ts.selectionEnd()
        range_txt = ts.rangeText()
        parts = range_txt.split(":")
        check("fractional selection range_text keeps full precision",
              len(parts) == 2 and abs(float(parts[0]) - lo_frac) < 1e-9 and
              abs(float(parts[1]) - hi_frac) < 1e-9 and
              (abs(lo_frac - round(lo_frac)) > 1e-6 or abs(hi_frac - round(hi_frac)) > 1e-6),
              (range_txt, lo_frac, hi_frac, parts))
        mel_q("timeControl -e -snap 1;")
        QTest.qWait(140)
        # Narrow one-frame selection: the right handle must scale the right edge, not hit the left handle.
        mel_q("polyCube -n tlNarrow; setKeyframe -t 53 -v 0 -at tx tlNarrow; setKeyframe -t 53.5 -v 1 -at tx tlNarrow; select -r tlNarrow; currentTime 34;")
        QTest.qWait(240)
        send(QtCore.QEvent.MouseButtonPress, fx(53), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(53) + 0.2, 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(53) + 0.2, 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        na, nb = fx(ts.selectionStart()), fx(ts.selectionEnd())
        narrow_inset = min(4.0, (nb - na) * 0.25)
        right_handle_x = nb - narrow_inset
        check("narrow one-frame selection is selected",
              near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), 54.0) and nb - na < 44.0,
              (bounds(), nb - na))
        drag_dx = fx(55) - fx(54)
        send(QtCore.QEvent.MouseButtonPress, right_handle_x, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseMove, right_handle_x + drag_dx, 20.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(140)
        check("dragging the visible right handle of a narrow selection scales its right edge",
              near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), 55.0),
              (bounds(), right_handle_x, drag_dx))
        send(QtCore.QEvent.MouseButtonRelease, right_handle_x + drag_dx, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(220)
        narrow_keys = sorted(float(v) for v in mel_q("keyframe -q -tc tlNarrow.tx;"))
        check("narrow right-edge scaling moves the interior key and keeps the left edge",
              near(ts.selectionStart(), 53.0) and near(ts.selectionEnd(), 55.0) and
              near_list(narrow_keys, [53.0, 54.0]),
              (bounds(), narrow_keys))
        # Cancel restores the range even when no key preview undo was added.
        mel_q("polyCube -n tlCancel; setKeyframe -t 150 -v 0 -at tx tlCancel; select -r tlCancel; currentTime 34;")
        QTest.qWait(240)
        send(QtCore.QEvent.MouseButtonPress, fx(10), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseMove, fx(20), 18.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.ShiftModifier)
        send(QtCore.QEvent.MouseButtonRelease, fx(20), 18.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton, QtCore.Qt.ShiftModifier)
        QTest.qWait(160)
        mid_cancel = (fx(10) + fx(21)) / 2
        send(QtCore.QEvent.MouseButtonPress, mid_cancel, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.LeftButton)
        send(QtCore.QEvent.MouseMove, mid_cancel + 5.0 * (fx(1) - fx(0)), 20.0, QtCore.Qt.NoButton, QtCore.Qt.LeftButton)
        QTest.qWait(140)
        check("move drag without keys in range changes the selection live",
              near(ts.selectionStart(), 15.0) and near(ts.selectionEnd(), 26.0), bounds())
        ts.cancelDrag()
        QTest.qWait(120)
        host_range = mel_q("timeControl -q -rangeArray")
        check("cancelling a drag restores the original range and host range state",
              near(ts.selectionStart(), 10.0) and near(ts.selectionEnd(), 21.0) and
              len(host_range) == 2 and near(host_range[0], 10.0) and near(host_range[1], 21.0),
              (bounds(), host_range))
        send(QtCore.QEvent.MouseButtonRelease, mid_cancel, 20.0, QtCore.Qt.LeftButton, QtCore.Qt.NoButton)
        QTest.qWait(80)
    except Exception:
        failures.append("timeline_selection exception")
        with open(RESULT, "a") as f:
            f.write("FAIL timeline_selection exception " + traceback.format_exc() + "\n")
    done()

def custom_time_control_colors(done):
    w = window()
    ts = w.findChild(QtWidgets.QWidget, "timeSlider")
    try:
        mel_q("playbackOptions -e -min 1 -max 200; currentTime 34; timeControl -e -cfc 1 0 0 1 -fgc 1 0 1;")
        QTest.qWait(280)
        def red_count(img, frame=None, tol=2):
            if frame is not None:
                v0, v1 = ts.viewStart(), ts.viewEnd()
                cx = int(round((frame - v0) / max(1.0, v1 - v0) * ts.width()))
                xs = range(max(0, cx - 14), min(img.width(), cx + 15))
            else:
                xs = range(img.width())
            n = 0
            for x in xs:
                for y in range(img.height()):
                    c = img.pixelColor(x, y)
                    if c.red() > 220 and c.green() < 40 and c.blue() < 40:
                        n += 1
            return n
        def magenta_count(img):
            n = 0
            for x in range(img.width()):
                for y in range(img.height()):
                    c = img.pixelColor(x, y)
                    if c.red() > 200 and c.green() < 80 and c.blue() > 200:
                        n += 1
            return n
        first = ts.grab().toImage()
        check("custom current-frame color paints the playhead column",
              red_count(first, 34) > 25, red_count(first, 34))
        check("custom foreground color paints ruler and current-frame labels",
              magenta_count(first) > 20, magenta_count(first))
        mel_q("currentTime 120;")
        QTest.qWait(280)
        second = ts.grab().toImage()
        check("custom current-frame color follows the moved playhead",
              red_count(second, 34) < 5 and red_count(second, 120) > 25,
              (red_count(second, 34), red_count(second, 120)))
    except Exception:
        failures.append("custom_time_control_colors exception")
        with open(RESULT, "a") as f:
            f.write("FAIL custom_time_control_colors exception " + traceback.format_exc() + "\n")
    done()

def saved_playback_range(done):
    w = window()
    path = os.path.join(os.path.dirname(RESULT), "saved_range.ma")
    try:
        mel_q("playbackOptions -e -min 10 -max 50 -ast 1 -aet 120; currentTime 15;")
        mel_q('file -rename "%s"; file -save;' % path)
        mel_q('file -open -force "%s";' % path)
        QTest.qWait(350)
        saved = mel_q("aztekSavedPlaybackRange")
        check("saved scene playback range is loaded from the file",
              isinstance(saved, (list, tuple)) and len(saved) == 4 and
              all(abs(float(a) - b) < 0.01 for a, b in zip(saved, [10, 50, 1, 120])), saved)
        mel_q("playbackOptions -e -min 1 -max 200;")
        QTest.qWait(160)
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        act = find_action(popup, "Start/End", "Set Range To") if popup else None
        check("Time Slider Set Range To Start/End has the saved-range tooltip",
              act is not None and act.toolTip() == "The range the scene was saved with",
              act.toolTip() if act else None)
        if act is not None:
            act.trigger()
        QTest.qWait(260)
        check("Time Slider Start/End restores the saved playback range",
              abs(float(mel_q("playbackOptions -q -min")) - 10) < 0.01 and
              abs(float(mel_q("playbackOptions -q -max")) - 50) < 0.01,
              (mel_q("playbackOptions -q -min"), mel_q("playbackOptions -q -max")))
        if popup:
            popup.hide()
        mel_q("playbackOptions -e -min 1 -max 200;")
        QTest.qWait(120)
        w.make_range_slider_menu()
        rpop = w.property("rangeSliderMenu")
        menus.append(rpop)
        ract = find_action(rpop, "Start/End", "Set Range To") if rpop else None
        check("Range Slider Set Range To Start/End has the saved-range tooltip",
              ract is not None and ract.toolTip() == "The range the scene was saved with",
              ract.toolTip() if ract else None)
        if ract is not None:
            ract.trigger()
        QTest.qWait(260)
        check("Range Slider Start/End restores the saved playback range",
              abs(float(mel_q("playbackOptions -q -min")) - 10) < 0.01 and
              abs(float(mel_q("playbackOptions -q -max")) - 50) < 0.01,
              (mel_q("playbackOptions -q -min"), mel_q("playbackOptions -q -max")))
        if rpop:
            rpop.hide()
        mel_q("file -new -force; playbackOptions -e -min 3 -max 30;")
        QTest.qWait(200)
        w.make_time_slider_menu()
        popup = w.property("timeSliderMenu")
        menus.append(popup)
        act = find_action(popup, "Start/End", "Set Range To") if popup else None
        if act is not None:
            act.trigger()
        QTest.qWait(180)
        check("Start/End with no saved configuration leaves the playback range safely",
              abs(float(mel_q("playbackOptions -q -min")) - 3) < 0.01 and
              abs(float(mel_q("playbackOptions -q -max")) - 30) < 0.01,
              (mel_q("playbackOptions -q -min"), mel_q("playbackOptions -q -max")))
        if popup:
            popup.hide()
    except Exception:
        failures.append("saved_playback_range exception")
        with open(RESULT, "a") as f:
            f.write("FAIL saved_playback_range exception " + traceback.format_exc() + "\n")
    done()

stages = [setup, layout, interaction, time_menu, range_menu, options_sync, view_zoom_pan, time_display, timecode_rates, prefs_loop, key_ticks, time_slider_menu_modes, themes, theme_fields, range_selectors, character_sets, scripted_character_boxes, timeline_selection, custom_time_control_colors, saved_playback_range]

QtCore.QTimer.singleShot(1000, lambda: step_through(stages))
''')

mel.write_text('python("exec(open(\'%s\').read())");\n' % driver.as_posix())
env = dict(os.environ, AZTEK_SLIDER_RESULT=str(result), QT_QPA_PLATFORM="offscreen",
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
    print("app log:", (log_path.read_text())[-1500:])
print("time_range_sliders: " + ("PASS" if lines and lines[-1] == "DONE PASS" else "FAIL") + " (" + str(work) + ")")
sys.exit(0 if lines and lines[-1] == "DONE PASS" else 1)
