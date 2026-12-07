"""Run with python tools/ui_checks/follow_omarchy.py /path/to/AppRun on Omarchy."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

slug = "follow-omarchy"
dark, light = "tokyo-night", "flexoki-light"
current = Path(os.environ.get("XDG_STATE_HOME", Path.home() / ".local/state")) / "omarchy/current"


def palette_file(name):
    return Path("/usr/share/omarchy/themes") / name / "colors.toml"


def switch(name):
    staged = current / "next-theme"
    staged.mkdir()
    shutil.copyfile(palette_file(name), staged / "colors.toml")
    if (current / "theme").exists():
        shutil.rmtree(current / "theme")
    staged.rename(current / "theme")


def probe():
    from PySide6.QtCore import QEventLoop, QTimer
    from PySide6.QtGui import QPalette
    from PySide6.QtWidgets import QApplication, QComboBox

    app = QApplication.instance()
    widgets = app.allWidgets()
    picker = next(w for w in widgets if w.objectName() == "themeBox" and isinstance(w, QComboBox))
    timeline, slider = (next(w for w in widgets if w.metaObject().className().split("::")[-1] == name)
                        for name in ("TimeSlider", "RangeSlider"))

    def settle():
        loop = QEventLoop()
        QTimer.singleShot(150, loop.quit)
        loop.exec()

    def select(theme):
        i = picker.findData(theme)
        assert i >= 0, theme
        picker.setCurrentIndex(i)
        picker.activated.emit(i)
        settle()

    def check(name):
        p = tomllib.loads(palette_file(name).read_text())
        assert app.palette().color(QPalette.Highlight).name() == p["accent"].lower()
        track = timeline.grab().toImage()
        playback = slider.grab().toImage()
        assert track.pixelColor(track.width() // 2, 2).name() == p["background"].lower()
        assert any(track.pixelColor(x, 2).name() == p["accent"].lower() for x in range(track.width()))
        assert playback.pixelColor(playback.width() // 4, playback.height() // 2).name() == p["muted"].lower()
        assert picker.currentData() == slug

    select(slug)
    check(dark)
    for name in (light, dark):
        switch(name)
        settle()
        check(name)
    # Omarchy may replace the current directory as well as the palette beneath it.
    current.rename(current.with_name("previous"))
    current.mkdir()
    switch(light)
    settle()
    check(light)
    select("classic")
    old = app.palette()
    switch(dark)
    settle()
    assert app.palette() == old
    Path(os.environ["RESULT"]).touch()


if "RESULT" in os.environ:
    import traceback
    try:
        probe()
    except BaseException:
        os.write(2, traceback.format_exc().encode())
        os._exit(1)
    os._exit(0)

with tempfile.TemporaryDirectory() as temp:
    home = Path(temp)
    state = home / "state"
    current = state / "omarchy/current"
    current.mkdir(parents=True)
    switch(dark)
    result = home / "pass"
    env = dict(os.environ, HOME=temp, XDG_STATE_HOME=str(state), XDG_CONFIG_HOME=str(home / ".config"), AZTEK_PREFS=str(home / "prefs"),
               AZTEK_APP_DIR=str(home / "app"), RESULT=str(result), QT_QPA_PLATFORM="offscreen")
    subprocess.run([sys.argv[1], "--script", str(Path(__file__).resolve())], env=env, check=True, timeout=45)
    assert result.exists()
    print("Verified live palette, timeline, range, repeated theme swaps, and manual theme selection.")
