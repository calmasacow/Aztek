#!/usr/bin/env python3
"""Manual Linux audio-device check: record the default output monitor while the app plays sounds.

Usage: python3 tools/ui_checks/audio_device_manual.py build/Aztek/AppRun

Requires PipeWire/PulseAudio with `parecord` available and an input named `@DEFAULT_MONITOR@`. It is not part of the
normal UI checks and never runs real hardware from tests; run it by hand on a Linux desktop to verify the shared
engine's actual output and animation sync: two tones mixed, a muted track silent, a source-range slice at the right
sample, keyed character motion following the playback clock, looping, scrubbing, stop silence, and `play -wait`
ending exactly at the range end with playback stopped. All generated files live in a temporary directory and the
batch scripts assert their own measured state so any failure sets a non-zero exit status.
"""
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import wave

if len(sys.argv) < 2:
    sys.exit("usage: python3 tools/ui_checks/audio_device_manual.py build/Aztek/AppRun")
BIN = os.path.abspath(sys.argv[1])
if not os.path.exists(BIN):
    sys.exit(f"app not found: {BIN}")
if not shutil.which("parecord"):
    sys.exit("parecord is not installed; install PulseAudio/PipeWire tools to run the manual device check")

work = tempfile.mkdtemp(prefix="aztek_audio_device_")


def make_wav(name, seconds, freq, rate=8000, amp=0.3, second_freq=None):
    path = os.path.join(work, name)
    w = wave.open(path, "wb")
    w.setnchannels(1)
    w.setsampwidth(2)
    w.setframerate(rate)
    frames = []
    for i in range(int(rate * seconds)):
        f = freq if second_freq is None or i < rate else second_freq
        frames.append(struct.pack("<h", int(math.sin(i * f * math.tau / rate) * amp * 32767)))
    w.writeframes(b"".join(frames))
    w.close()
    return path


A = make_wav("mix_a.wav", 2.0, 440.0)
B = make_wav("mix_b.wav", 2.0, 660.0)
SOURCE = make_wav("source_step.wav", 2.0, 440.0, second_freq=880.0)
STOP = make_wav("stop.wav", 2.0, 440.0)
WAIT = make_wav("wait.wav", 2.0, 440.0)

HERO = """
def keyed_hero():
    cmds.polyCube(name='hero')
    cmds.setKeyframe('hero.tx', time=1.0, value=0.0, inTangentType='linear', outTangentType='linear')
    cmds.setKeyframe('hero.tx', time=49.0, value=20.0, inTangentType='linear', outTangentType='linear')
    cmds.character('hero.tx', name='hero_c')
"""

SCRIPTS = {
    "mix": f"""
import os, time
import maya.cmds as cmds
cmds.file(new=True, force=True)
cmds.playbackOptions(minTime=1, maxTime=49, loop="continuous")
cmds.sound(file={A!r}, offset=1, track=0, name="a")
cmds.sound(file={B!r}, offset=1, track=1, name="b")
if os.environ.get("MUTE_B") == "1":
    cmds.sound("b", edit=True, mute=True)
cmds.currentTime(1)
cmds.play(state=True, forward=True)
time.sleep(1.3)
print("STATUS", cmds.aztekSoundEngineStatus())
cmds.play(state=False)
""",
    "source": f"""
import time
import maya.cmds as cmds
cmds.file(new=True, force=True)
cmds.playbackOptions(minTime=1, maxTime=49, loop="continuous")
# The file is 440 Hz for the first second and 880 Hz for the second: play the 1.0..1.5 s slice.
cmds.sound(file={SOURCE!r}, offset=1, sourceStart=24, sourceEnd=36, track=0, name="slice")
cmds.currentTime(1)
cmds.play(state=True, forward=True)
time.sleep(1.3)
print("STATUS", cmds.aztekSoundEngineStatus())
cmds.play(state=False)
""",
    "stop": f"""
import time
import maya.cmds as cmds
cmds.file(new=True, force=True)
cmds.playbackOptions(minTime=1, maxTime=200, loop="continuous")
cmds.sound(file={STOP!r}, offset=1, track=0, name="tone")
cmds.currentTime(1)
cmds.play(state=True, forward=True)
time.sleep(0.6)
print("before stop", cmds.currentTime(query=True), cmds.aztekSoundEngineStatus()["device"])
cmds.play(state=False)
stopped = cmds.currentTime(query=True)
time.sleep(0.7)
print("after stop", stopped, cmds.currentTime(query=True), cmds.aztekSoundEngineStatus())
""",
    "wait": f"""
import maya.cmds as cmds
cmds.file(new=True, force=True)
cmds.currentUnit(time='film', updateAnimation=False)
cmds.playbackOptions(minTime=1, maxTime=5, by=1, loop="continuous")
cmds.sound(file={WAIT!r}, offset=1, track=0, name="tone")
cmds.currentTime(1)
cmds.play(forward=True, wait=True)
now = float(cmds.currentTime(query=True))
playing = cmds.play(query=True, state=True)
engine_playing = cmds.aztekSoundEngineStatus()["playing"]
assert abs(now - 5.0) < 1e-9, now
assert playing is False, playing
assert engine_playing is False, engine_playing
print("WAITDONE", repr(now), repr(playing), repr(engine_playing), cmds.aztekSoundEngineStatus())
""",
    "motion": f"""
import time
import maya.cmds as cmds
{HERO}
cmds.file(new=True, force=True)
cmds.currentUnit(time='film', updateAnimation=False)
cmds.playbackOptions(minTime=1, maxTime=48, loop="continuous")
cmds.sound(file={A!r}, offset=1, track=0, name="tone")
keyed_hero()
cmds.currentTime(1)
cmds.play(state=True, forward=True)
samples = []
for _ in range(9):
    time.sleep(0.1)
    cmds.aztekAudioClock()
    now = float(cmds.currentTime(query=True))
    tx = float(cmds.getAttr("hero.tx"))
    status = cmds.aztekSoundEngineStatus()
    samples.append((now, tx, status["playing"]))
    assert abs(tx - (now - 1.0) * 10.0 / 24.0) < 1e-3, (now, tx)
assert samples[-1][0] > samples[0][0] + 0.5, samples
assert all(playing for _, _, playing in samples), samples
print("MOTIONDONE", repr(samples[-1][0]), repr(samples[-1][1]), repr(samples[-1][2]), cmds.aztekSoundEngineStatus())
cmds.play(state=False)
""",
    "loop": f"""
import time
import maya.cmds as cmds
{HERO}
cmds.file(new=True, force=True)
cmds.currentUnit(time='film', updateAnimation=False)
cmds.playbackOptions(minTime=1, maxTime=6, loop="continuous")
cmds.sound(file={A!r}, offset=1, track=0, name="tone")
keyed_hero()
cmds.currentTime(1)
cmds.play(state=True, forward=True)
previous = 1.0
wraps = 0
samples = []
for _ in range(30):
    time.sleep(0.05)
    cmds.aztekAudioClock()
    now = float(cmds.currentTime(query=True))
    tx = float(cmds.getAttr("hero.tx"))
    assert 1.0 <= now <= 6.0, now
    assert abs(tx - (now - 1.0) * 10.0 / 24.0) < 1e-3, (now, tx)
    if now < previous - 1.0:
        wraps += 1
    previous = now
    samples.append(now)
assert wraps >= 1, (wraps, samples)
assert samples[-1] > samples[-2], samples
print("LOOPDONE", wraps, len(samples), max(samples), cmds.aztekSoundEngineStatus())
cmds.play(state=False)
""",
    "scrub": f"""
import time
import maya.cmds as cmds
{HERO}
cmds.file(new=True, force=True)
cmds.currentUnit(time='film', updateAnimation=False)
cmds.playbackOptions(minTime=1, maxTime=48, loop="continuous")
cmds.sound(file={SOURCE!r}, offset=1, track=0, name="slice")
keyed_hero()
cmds.currentTime(1)
cmds.play(state=True, forward=True)
time.sleep(0.6)
cmds.aztekAudioClock()
before_now = float(cmds.currentTime(query=True))
before_tx = float(cmds.getAttr("hero.tx"))
assert 5.0 < before_now < 25.0, before_now
assert abs(before_tx - (before_now - 1.0) * 10.0 / 24.0) < 1e-3, (before_now, before_tx)
# Scrub while playing to frame 30 (the 880 Hz second of the source file).
cmds.currentTime(30)
time.sleep(0.05)
cmds.aztekAudioClock()
after_now = float(cmds.currentTime(query=True))
after_tx = float(cmds.getAttr("hero.tx"))
status = cmds.aztekSoundEngineStatus()
assert 29.5 <= after_now <= 36.0, after_now
assert abs(after_tx - (after_now - 1.0) * 10.0 / 24.0) < 1e-3, (after_now, after_tx)
assert status["playing"] is True, status
assert abs(float(status["frame"]) - after_now) < 2.0, (status["frame"], after_now)
time.sleep(0.6)
print("SCRUBDONE", repr(before_now), repr(before_tx), repr(after_now), repr(after_tx), status)
cmds.play(state=False)
""",
}
for name, body in SCRIPTS.items():
    open(os.path.join(work, name + ".py"), "w").write(body)


def record_and_run(name, extra_env=None, seconds=2.6):
    raw = os.path.join(work, "mon_" + name + ".raw")
    rec_env = dict(os.environ)
    rec_env.update({"XDG_CONFIG_HOME": work + "/cfg", "XDG_DATA_HOME": work + "/data", "AZTEK_PREFS": work + "/prefs", "AZTEK_APP_DIR": work + "/app"})
    rec = subprocess.Popen(
        ["parecord", "--device=@DEFAULT_MONITOR@", "--rate=48000", "--channels=2", "--format=s16le", "--raw", "--latency-msec=20", raw],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        env=rec_env,
    )
    time.sleep(0.4)
    run_env = dict(rec_env)
    if extra_env:
        run_env.update(extra_env)
    out = subprocess.run([BIN, "--batch", "--script", os.path.join(work, name + ".py")], env=run_env, capture_output=True, text=True, timeout=15)
    time.sleep(max(0.0, seconds - (0.4 + 1.0)))
    rec.terminate()
    try:
        rec.wait(timeout=2)
    except subprocess.TimeoutExpired:
        rec.kill()
    data = open(raw, "rb").read()
    frames = len(data) // 4
    left = struct.unpack("<%dh" % (frames * 2), data)[0::2]
    return out.returncode, out.stdout.strip(), out.stderr.strip(), left, frames


def active_windows(left, frames, win=2400, threshold=0.005):
    out = []
    for i in range(0, frames - win, win):
        segment = left[i : i + win]
        rms = math.sqrt(sum(x * x for x in segment) / len(segment)) / 32768.0
        if rms > threshold:
            out.append((i / 48000.0, rms))
    return out


def magnitude(segment, freq, rate=48000):
    re = im = 0.0
    for i, x in enumerate(segment):
        angle = 2 * math.pi * freq * i / rate
        re += x * math.cos(angle)
        im -= x * math.sin(angle)
    return math.sqrt(re * re + im * im) / len(segment) / 32768.0


def spectrum(left, active, freqs, index=None):
    if not active:
        return {f: 0.0 for f in freqs}
    at = active[len(active) // 2] if index is None else active[index]
    start = int(at[0] * 48000)
    return {f: round(magnitude(left[start : start + 4800], f), 4) for f in freqs}


failed = False


def report(what, ok, detail):
    global failed
    if not ok:
        failed = True
    print(("ok   " if ok else "FAIL ") + what + ": " + detail, flush=True)


def line_value(out, prefix):
    return next((line for line in out.splitlines() if line.startswith(prefix)), "")


code, out, err, left, frames = record_and_run("mix")
active = active_windows(left, frames)
peaks = spectrum(left, active, [440, 660])
report("two tracks mixed", code == 0 and peaks[440] > 0.02 and peaks[660] > 0.02, f"active={len(active) * 0.05:.2f}s peaks={peaks} rc={code} err={err[-120:]}")

code, out, err, left, frames = record_and_run("mix", extra_env={"MUTE_B": "1"})
active = active_windows(left, frames)
peaks = spectrum(left, active, [440, 660])
report("muted track silent", code == 0 and peaks[440] > 0.02 and peaks[660] < 0.01, f"active={len(active) * 0.05:.2f}s peaks={peaks} rc={code}")

code, out, err, left, frames = record_and_run("source")
active = active_windows(left, frames)
peaks = spectrum(left, active, [440, 880])
report("source-range slice", code == 0 and peaks[880] > 0.02 and peaks[440] < 0.01, f"active={len(active) * 0.05:.2f}s peaks={peaks} rc={code}")

code, out, err, left, frames = record_and_run("motion")
active = active_windows(left, frames)
peaks = spectrum(left, active, [440])
motion = line_value(out, "MOTIONDONE")
report("keyed character moves with playback", code == 0 and motion.startswith("MOTIONDONE") and peaks[440] > 0.02, f"{motion} active={len(active) * 0.05:.2f}s peaks={peaks} rc={code} err={err[-120:]}")

code, out, err, left, frames = record_and_run("loop")
active = active_windows(left, frames)
peaks = spectrum(left, active, [440])
looped = line_value(out, "LOOPDONE")
wraps = int(looped.split()[1]) if looped.startswith("LOOPDONE") and len(looped.split()) > 1 else 0
report("looping wraps the range and keeps keyed motion", code == 0 and wraps >= 1 and peaks[440] > 0.02, f"{looped} active={len(active) * 0.05:.2f}s peaks={peaks} rc={code} err={err[-120:]}")

code, out, err, left, frames = record_and_run("scrub", seconds=2.8)
active = active_windows(left, frames)
scrub = line_value(out, "SCRUBDONE")
early = spectrum(left, active, [440, 880], index=max(0, len(active) // 4)) if active else {440: 0.0, 880: 0.0}
late = spectrum(left, active, [440, 880], index=max(0, 3 * len(active) // 4)) if active else {440: 0.0, 880: 0.0}
report("scrubbing during playback repositions audio and keys", code == 0 and scrub.startswith("SCRUBDONE") and early[440] > 0.02 and early[880] < 0.01 and late[880] > 0.02 and late[440] < 0.01, f"{scrub} early={early} late={late} active={len(active) * 0.05:.2f}s rc={code} err={err[-120:]}")

code, out, err, left, frames = record_and_run("stop")
active = active_windows(left, frames)
after = [a for a in active if a[0] > (active[0][0] + 0.8)] if active else []
report("stop leaves silence", code == 0 and bool(active) and len(after) == 0, f"active={len(active) * 0.05:.2f}s windows_after_stop={len(after)} rc={code}")

code, out, err, left, frames = record_and_run("wait")
active = active_windows(left, frames)
peaks = spectrum(left, active, [440])
waitline = line_value(out, "WAITDONE")
parts = waitline.split()
wait_ok = code == 0 and waitline.startswith("WAITDONE") and len(parts) >= 4 and abs(float(parts[1]) - 5.0) < 1e-9 and parts[2] == "False" and parts[3] == "False"
report("play -wait audible and ends exactly at frame 5 stopped", wait_ok and peaks[440] > 0.02, f"{waitline} active={len(active) * 0.05:.2f}s peaks={peaks} rc={code} err={err[-120:]}")

shutil.rmtree(work, ignore_errors=True)
sys.exit(1 if failed else 0)
