"""HAPPY NEW YEAR in blinking lights, with fireworks over it: run it, then play or drag the time slider.
The fireworks are Effects > Fireworks; the rest is keyed. Nothing is simulated, so it plays the same forwards, backwards
and in a Harold render, where a lens effects imager makes it glow. It goes in a group of its own, happyNewYear, beside
what the scene holds; run again, it replaces it. The views light with at most 16
lights, so there are 16. To render a frame: hrender("newYearCam")."""
import colorsys
import math
import random

from aztek import cmds

LINES = ["HAPPY", "NEW YEAR", "2027"]
FRAMES = 240          # one loop: ten seconds at 24 frames a second
BEAT = 6              # frames between blinks
BLINKERS = 11         # lights in front of the words
FLASHES = 4           # lights the fireworks take in turns; the moon is the sixteenth
BURSTS = 14
TOP = "happyNewYear"

rnd = random.Random(2027)


def rgb(hue, sat=0.9, val=1.0):
    return colorsys.hsv_to_rgb(hue % 1.0, sat, val)


def key(plug, frame, value, tangent="linear"):
    cmds.setKeyframe(plug, t=frame, v=value, itt="linear" if tangent == "step" else tangent, ott=tangent)


def key_color(plug, frame, color, tangent="linear"):
    for axis, c in zip("RGB", color):
        key(plug + axis, frame, c, tangent)


def material(name, base=(0.02, 0.02, 0.02), glow=None, rough=0.3, metal=0.0):
    """A standard surface and its shading group."""
    m = cmds.shadingNode("standardSurface", asShader=True, name=name)
    sg = cmds.sets(renderable=True, noSurfaceShader=True, empty=True, name=name + "SG")
    cmds.connectAttr(m + ".outColor", sg + ".surfaceShader")
    cmds.setAttr(m + ".baseColor", *base, type="double3")
    cmds.setAttr(m + ".specularRoughness", rough)
    cmds.setAttr(m + ".metalness", metal)
    if glow:
        cmds.setAttr(m + ".emission", 1.0)
        cmds.setAttr(m + ".emissionColor", *glow, type="double3")
    return m, sg


def paint(obj, sg):
    cmds.sets(obj, edit=True, forceElement=sg)


def words(parent):
    """A mesh to each letter, each blinking on its own: a wave of colour goes through them, and the beat lights them."""
    n = 0
    y = 30.0
    for line in LINES:
        row, x = [], 0.0
        for ch in line:
            if ch == " ":
                x += 5.0
                continue
            letter = cmds.aztekType(text=ch, size=11, depth=2.2, name="letter%02d" % n)[0]
            box = cmds.exactWorldBoundingBox(letter)
            cmds.move(x - box[0], y, 0, letter)
            x += box[3] - box[0] + 1.3
            row.append(letter)
            m, sg = material("letterMat%02d" % n, glow=(1, 1, 1), rough=0.2)
            paint(letter, sg)
            for k, f in enumerate(range(1, FRAMES + 2, BEAT)):
                beat = k % (FRAMES // BEAT)
                on = 1.0 if (beat + n) % 4 < 2 else 0.12
                if beat % 20 >= 17:   # all together, twice a loop
                    on = 1.0 if beat % 2 else 0.05
                key(m + ".emission", f, on, "step")
                key_color(m + ".emissionColor", f, rgb(n / 16.0 + beat / 40.0))
            n += 1
        for letter in row:
            cmds.move(-(x - 1.3) / 2.0, 0, 0, letter, relative=True)
            cmds.parent(letter, parent)
        y -= 13.0


def lamp(name, parent, pos):
    shape = cmds.pointLight(name=name)
    tr = cmds.listRelatives(shape, parent=True)[0] if cmds.nodeType(shape) == "pointLight" else shape
    shape = cmds.listRelatives(tr, shapes=True)[0]
    cmds.setAttr(shape + ".decayRate", 2)   # new lights have none; Harold's always fall off so
    cmds.move(pos[0], pos[1], pos[2], tr)
    cmds.parent(tr, parent)
    return tr, shape


def blinkers(parent):
    """Coloured lights in an arc before the words, a chase running through them."""
    for i in range(BLINKERS):
        a = i / (BLINKERS - 1.0) * 2 - 1
        tr, shape = lamp("blink%02d" % i, parent, (a * 40, 3 + 5 * (i % 2), 17 - 7 * a * a))
        for k, f in enumerate(range(1, FRAMES + 2, BEAT)):
            beat = k % (FRAMES // BEAT)
            key(shape + ".intensity", f, 900 if (beat + i) % 3 == 0 else 60, "step")
            key_color(shape + ".color", f, rgb(i / float(BLINKERS) - beat / 20.0), "step")


def fireworks(parent):
    """Effects > Fireworks over the words, and a light for each burst: four lights take the bursts in turns."""
    top, effect = cmds.aztekFireworks(
        name="newYearFireworks", rockets=BURSTS, seed=27, sparkColors=24, trailColors=2, launchPosition=(0, -1, -30),
        burstCenter=(0, 58, -34), burstExtent=(104, 18, 22), firstLaunchFrame=1, launchRate=BURSTS * 24.0 / 170,
        minFlightTime=16, maxFlightTime=26, maxBurstSpeed=46, sparksColorSpread=2, minSparksCount=160, maxSparksCount=260,
        sparksMinTailSize=1.2, sparksMaxTailSize=3.5, trailEmitRate=90, trailMinTailSize=1, trailMaxTailSize=3,
        sparksIncandescence=5, trailIncandescence=3)
    cmds.parent(top, parent)
    flashes = [lamp("flash%d" % i, parent, (0, 50, -10)) for i in range(FLASHES)]
    for _, shape in flashes:
        key(shape + ".intensity", 1, 0, "step")
    for b in range(BURSTS):
        start = cmds.getAttr("%s.burstFrame[%d]" % (effect, b))
        x, y, z = cmds.getAttr("%s.burstPosition[%d]" % (effect, b))[0]
        tr, shape = flashes[b % FLASHES]
        for axis, v in zip("XYZ", (x * 0.8, y - 6, z + 14)):
            key(tr + ".translate" + axis, start - 2, v, "step")
        key_color(shape + ".color", start - 2, rgb(cmds.getAttr("%s.burstColorIndex[%d]" % (effect, b)) / 23.0, 0.85), "step")
        key(shape + ".intensity", start - 1, 0)
        key(shape + ".intensity", start + 1, 9000)
        key(shape + ".intensity", start + 24, 0)


def glow():
    """Harold's lens effects: what is bright blooms in a render."""
    lens = cmds.createNode("aiImagerLensEffects", name="newYearLens")
    for attr, v in (("bloomThreshold", 1.0), ("bloomRadius", 6), ("bloomStrength", 0.35), ("vignetting", 0.4)):
        cmds.setAttr(lens + "." + attr, v)
    used = cmds.getAttr("defaultHaroldRenderOptions.imagers", multiIndices=True) or []
    cmds.connectAttr(lens + ".message", "defaultHaroldRenderOptions.imagers[%d]" % (max(used) + 1 if used else 0))


def rings(parent):
    """Three rings of beads behind the words, turning against each other, their colour going once round the wheel."""
    for r, (radius, count, turns) in enumerate(((30, 40, 1), (37, 52, -1), (44, 64, 1))):
        ring = cmds.group(empty=True, name="ring%d" % r, parent=parent)
        m, sg = material("ringMat%d" % r, glow=(1, 1, 1))
        for i in range(count):
            a = i * 2 * math.pi / count
            bead = cmds.polySphere(name="bead%d_%02d" % (r, i), radius=0.38 if i % 4 else 0.8, sx=8, sy=6, ch=False)[0]
            cmds.move(math.cos(a) * radius, math.sin(a) * radius, 0, bead)
            cmds.parent(bead, ring)
            paint(bead, sg)
        cmds.move(0, 21, -14 - 3 * r, ring)
        key(ring + ".rotateZ", 1, 0)
        key(ring + ".rotateZ", FRAMES + 1, 90 * turns)
        for k in range(0, 13):
            f = 1 + k * FRAMES / 12.0
            key_color(m + ".emissionColor", f, rgb(k / 12.0 + r / 3.0))
            key(m + ".emission", f, 1.1 if (k + r) % 3 == 0 else 0.35)


def stage(parent):
    floor = cmds.polyPlane(name="floor", w=400, h=260, sx=1, sy=1)[0]
    cmds.move(0, -1, -30, floor)
    cmds.parent(floor, parent)
    _, sg = material("floorMat", base=(0.05, 0.05, 0.07), rough=0.18)
    paint(floor, sg)
    night = cmds.polyPlane(name="night", w=900, h=600, sx=1, sy=1, axis=(0, 0, 1))[0]
    cmds.move(0, 100, -110, night)
    cmds.parent(night, parent)
    m, sg = material("nightMat", base=(0, 0, 0), rough=1.0)
    cmds.setAttr(m + ".specular", 0)
    paint(night, sg)
    moon = cmds.directionalLight(name="moon", intensity=0.06, rgb=(0.45, 0.55, 1.0))
    tr = cmds.listRelatives(moon, parent=True)[0] if cmds.nodeType(moon) == "directionalLight" else moon
    cmds.rotate(-50, 30, 0, tr)
    cmds.parent(tr, parent)


def camera(parent):
    cam = cmds.camera(name="newYearCam", focalLength=24)[0]
    cam = cmds.rename(cam, "newYearCam")
    cmds.parent(cam, parent)
    for k in range(0, 9):
        a = math.radians(math.sin(k * math.pi / 4) * 13)
        f = 1 + k * FRAMES / 8.0
        key(cam + ".translateX", f, math.sin(a) * 104, "auto")
        key(cam + ".translateZ", f, math.cos(a) * 104, "auto")
        key(cam + ".rotateY", f, math.degrees(a), "auto")
    cmds.setAttr(cam + ".translateY", 17)
    cmds.setAttr(cam + ".rotateX", 10)
    return cam


def default_renderer():
    """The Default renderer draws glowing materials and the scene's lights; Legacy, which views start in, does not."""
    try:
        from PySide6 import QtWidgets
    except ImportError:
        return
    for menu in QtWidgets.QApplication.instance().allWidgets():
        if isinstance(menu, QtWidgets.QMenu) and menu.title().replace("&", "") == "Renderer":
            for action in menu.actions():
                if action.text().replace("&", "") == "Default" and action.isEnabled():
                    action.trigger()


def show(cam):
    """The view looks through the camera, lit by the scene's lights, with nothing drawn over it, and plays."""
    panel = cmds.getPanel(withFocus=True)
    if not panel or cmds.getPanel(typeOf=panel) != "modelPanel":
        panel = (cmds.getPanel(visiblePanels=True) and [p for p in cmds.getPanel(visiblePanels=True) if cmds.getPanel(typeOf=p) == "modelPanel"] or ["modelPanel4"])[0]
    cmds.lookThru(cam, panel)
    cmds.modelEditor(panel, edit=True, displayAppearance="smoothShaded", displayLights="all", grid=False, lights=False, cameras=False)
    default_renderer()
    cmds.play(forward=True)


def main():
    cmds.undoInfo(openChunk=True, chunkName="Happy New Year")
    try:
        for old in cmds.ls(TOP, "letterMat*", "newYearFireworks*", "newYearLens", "ringMat*", "floorMat*", "nightMat*"):
            if cmds.objExists(old):
                cmds.delete(old)
        cmds.currentUnit(time="film")
        cmds.playbackOptions(min=1, max=FRAMES, ast=1, aet=FRAMES, loop="continuous", playbackSpeed=1)
        cmds.currentTime(1)
        top = cmds.group(empty=True, name=TOP)
        part = {n: cmds.group(empty=True, name=n, parent=top) for n in ("words", "blinkers", "fireworks", "rings", "stage")}
        words(part["words"])
        blinkers(part["blinkers"])
        fireworks(part["fireworks"])
        rings(part["rings"])
        stage(part["stage"])
        glow()
        cam = camera(top)
        cmds.select(clear=True)
    finally:
        cmds.undoInfo(closeChunk=True)
    if not cmds.about(batch=True):
        show(cam)
    print("Happy New Year! Play, or drag the time slider. %d lights, %d fireworks." % (len(cmds.ls(type=("pointLight", "directionalLight"))), BURSTS))


main()
