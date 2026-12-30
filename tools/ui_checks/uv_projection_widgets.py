#!/usr/bin/env python3
"""UV projection widget and manipulator check (issue #2155), driven through the built app's embedded Qt.

Usage: uv_projection_widgets.py build/aztek

Checks the Planar, Cylindrical, Spherical and Automatic widgets' labels/roles/colours, the floating red T switch and
its generous hit target, the transform manipulator and rotation rings, local rotation without camera orbit, live UV
recalculation including an open UV Editor, parametric Automatic Mapping plane counts (4, 6 and 12) and camera
invariance. Exits 0 when every check passes.
"""
import os
import subprocess
import sys
import tempfile

BIN = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp(prefix="aztek_uv_projection_widgets_")
result = os.path.join(work, "result.txt")
driver = os.path.join(work, "driver.py")
mel = os.path.join(work, "driver.mel")
open(driver, "w").write(r'''
import os, json, traceback, math
from PySide6 import QtWidgets, QtCore, QtGui
from PySide6.QtTest import QTest
import aztek.cmds as cmds
import aztek.mel as mel
import _aztek

RESULT = os.environ["UV_WIDGETS_RESULT"]
SHOTS = os.environ.get("UV_WIDGETS_SHOTS", "")
failures = []
keep = []
def log(s):
    open(RESULT, "a").write(s + "\n")
def check(what, ok, detail=""):
    log(("ok   " if ok else "FAIL ") + what + ((" " + str(detail)) if detail else ""))
    if not ok:
        failures.append(what)

def app():
    return QtWidgets.QApplication.instance()

def view():
    v = next(w for w in app().allWidgets() if w.isVisible() and w.inherits("az::ViewportWidget"))
    keep.append(v)
    return v

def info():
    v = view()
    return json.loads(_aztek.node_manip_widget(int(v.property("viewId"))))

def wait(ms=180):
    QTest.qWait(ms)

def handle(data, role):
    for h in data.get("handles", []):
        if h.get("role") == role:
            return h
    return None

def handle_attr(data, attr):
    for h in data.get("handles", []):
        if h.get("attr") == attr:
            return h
    return None

def mouse(kind, pos, button=QtCore.Qt.LeftButton):
    v = view()
    local = QtCore.QPointF(float(pos[0]), float(pos[1]))
    glob = QtCore.QPointF(v.mapToGlobal(local.toPoint()))
    if kind == 0:
        ev = QtGui.QMouseEvent(QtCore.QEvent.MouseButtonPress, local, glob, button, button, QtCore.Qt.NoModifier)
    elif kind == 1:
        ev = QtGui.QMouseEvent(QtCore.QEvent.MouseMove, local, glob, QtCore.Qt.NoButton, QtCore.Qt.LeftButton, QtCore.Qt.NoModifier)
    else:
        ev = QtGui.QMouseEvent(QtCore.QEvent.MouseButtonRelease, local, glob, button, QtCore.Qt.NoButton, QtCore.Qt.NoModifier)
    QtWidgets.QApplication.sendEvent(v, ev)
    QTest.qWait(45)

def click(pos, button=QtCore.Qt.LeftButton):
    mouse(0, pos, button)
    mouse(2, pos, button)
    wait(120)

def click_role(role):
    data = info()
    h = handle(data, role)
    if h is None:
        check("handle %s exists" % role, False, [x["role"] for x in data.get("handles", [])])
        return False
    p = h["screenLogical"]
    click(p)
    return True

def drag_role(role, by, steps=4):
    data = info()
    h = handle(data, role)
    if h is None:
        check("handle %s exists for drag" % role, False, [x["role"] for x in data.get("handles", [])])
        return
    p = h["screenLogical"]
    mouse(0, p)
    for k in range(1, steps + 1):
        mouse(1, [p[0] + by[0] * k / steps, p[1] + by[1] * k / steps])
    mouse(2, [p[0] + by[0], p[1] + by[1]])
    wait(160)

def cam(data):
    c = data["camera"]
    return (c["yaw"], c["pitch"], c["roll"], tuple(c["coi"]), tuple(c["eye"]))

def same_cam(a, b):
    return all(abs(x - y) < 1e-9 for x, y in zip(a[:3], b[:3])) and a[3] == b[3] and a[4] == b[4]

def dot(a, b):
    return sum(x * y for x, y in zip(a, b))

def sub(a, b):
    return [x - y for x, y in zip(a, b)]

def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]

def norm(a):
    l = math.sqrt(dot(a, a))
    return [x / l for x in a] if l > 1e-12 else [0.0, 0.0, 0.0]

def check_visible_arcs(data, where):
    cam = data["camera"]
    for r in data["widget"]["rings"]:
        form = r["form"]
        c, a, radius = form["centre"], form["axis"], form["radius"]
        arc = form.get("arc", [])
        on_circle = len(arc) >= 24 and all(
            abs(math.sqrt(dot(sub(p, c), sub(p, c))) - radius) < 1e-4 * radius for p in arc)
        u = norm(cross(a, [0.0, 1.0, 0.0]) if abs(a[1]) < 0.9 else cross(a, [1.0, 0.0, 0.0]))
        if form.get("fullCircle"):
            # View-aligned rings stay whole whatever the eye-to-pivot ray in perspective.
            vals = [dot(sub(p, c), u) / radius for p in arc]
            closed = on_circle and bool(arc) and all(
                abs(x - y) < 1e-4 * radius for x, y in zip(arc[0], arc[-1]))
            ok = closed and max(vals) > 0.9 and min(vals) < -0.9
        else:
            eye = cam["dirToEye"] if cam.get("ortho") else norm(sub(cam["eye"], c))
            if dot(cross(a, eye), cross(a, eye)) < 1e-12:
                vals = [dot(sub(p, c), u) / radius for p in arc]
                ok = on_circle and bool(vals) and max(vals) > 0.9 and min(vals) < -0.9
            else:
                vals = [dot(sub(p, c), eye) / radius for p in arc]
                opposite = [2.0 * x - y for x, y in zip(c, arc[-1])]
                ok = on_circle and bool(vals) and min(vals) >= -1e-5 and all(
                    abs(x - y) < 1e-4 * radius for x, y in zip(arc[0], opposite))
        check("%s ring %s draws only the camera-facing arc" % (where, r["role"]), ok,
              (len(arc), min(vals) if vals else None, max(vals) if vals else None))

def uv_of(mesh, what="map[*]"):
    r = cmds.polyEditUV("%s.%s" % (mesh, what), query=True)
    return [round(x, 5) for x in (r or [])]

def verts(mesh):
    r = cmds.xform(mesh + ".vtx[*]", query=True, worldSpace=True, translation=True)
    return [round(x, 5) for x in (r or [])]

def setup(mesh_cmd, mesh, faces, proj_cmd):
    mel.eval("file -f -new;")
    mel.eval(mesh_cmd)
    mel.eval("select -r %s;" % faces)
    mel.eval(proj_cmd)
    mel.eval("select -r %s;" % mesh)
    mel.eval("ShowManipulators;")
    mel.eval("FrameSelected;")
    wait(380)

def check_color(data, role, rgb, what):
    h = handle(data, role)
    check(what, h is not None and h["color"][:3] == list(rgb), h["color"] if h else None)

def open_uv_editor():
    mel.eval("UVEditor;")
    wait(350)
    win = next((w for w in app().topLevelWidgets() if w.isVisible() and w.windowTitle() == "UV Editor"), None)
    if win:
        keep.append(win)
    return win

def uv_canvas(win):
    c = win.findChild(QtWidgets.QWidget, "uvCanvas") if win else None
    if c:
        keep.append(c)
    return c

def main():
    try:
        check("main window visible", any(w.isVisible() and w.inherits("QMainWindow") for w in app().topLevelWidgets()))
        mel.eval("file -f -new;")
        wait(200)

        # ---- Planar mapping widget ----
        setup("polyCube -n cube;", "cube", "cube.f[*]", "polyPlanarProjection -md y cube.f[*];")
        data = info()
        w = data.get("widget") or {}
        check("planar widget active", data.get("active") and w.get("kind") == "planar" and w.get("mode") == "mapping", w)
        rd = w.get("rotationDeg") or []
        check("planar widget reads its rotation in stored-radian degrees", len(rd) == 3 and abs(rd[0] + 90.0) < 1e-3 and abs(rd[1]) < 1e-3 and abs(rd[2]) < 1e-3, rd)
        check("planar rotation status shows three degrees", w.get("rotationStatus", "").startswith("Rotation(deg): -90.00 0.00"), w.get("rotationStatus"))
        roles = {h["role"]: h for h in data.get("handles", [])}
        for r in ["uniform_scale_nw", "uniform_scale_ne", "uniform_scale_se", "uniform_scale_sw",
                  "u_scale_left", "u_scale_right", "v_scale_bottom", "v_scale_top",
                  "pivot", "move_x", "move_y", "move_z", "toggle_mode"]:
            check("planar handle role " + r, r in roles, sorted(roles))
        labels = {h["role"]: h.get("label") for h in data.get("handles", [])}
        check("planar handle labels", labels.get("toggle_mode") and "switch" in labels["toggle_mode"].lower() and
              labels.get("u_scale_right") and "scale" in labels["u_scale_right"].lower() and
              labels.get("v_scale_top") and "scale" in labels["v_scale_top"].lower(), labels)
        check_color(data, "uniform_scale_nw", (88, 201, 239), "planar cyan corner colour")
        check_color(data, "u_scale_right", (255, 59, 59), "planar red U handle colour")
        check_color(data, "v_scale_top", (74, 226, 80), "planar green V handle colour")
        check_color(data, "toggle_mode", (255, 59, 59), "red T colour")
        t = roles.get("toggle_mode")
        check("red T form and generous hit target", t and t["form"]["type"] == "toggle" and t["hitRadiusPx"] >= 20, t)
        check("red T floats off the corner", (w.get("toggleGapPx") or 0) > 2.0, w.get("toggleGapPx"))
        check("planar white plane outline", data.get("lineColors", {}).get("#e7edf2", 0) >= 4, data.get("lineColors"))
        check("planar pivot anchored at projection centre",
              abs(roles["pivot"]["world"][0] - float(cmds.getAttr("polyPlanarProj1.projectionCenterX"))) < 1e-6)

        # Open the UV Editor for live refresh checks.
        uvwin = open_uv_editor()
        canvas = uv_canvas(uvwin)
        check("UV Editor opens beside the widget", uvwin is not None and canvas is not None)
        data = info()
        cam0 = cam(data)
        vert0 = verts("cube")
        uv0 = uv_of("cube")
        cx0 = cmds.getAttr("polyPlanarProj1.projectionCenterX")
        w0 = cmds.getAttr("polyPlanarProj1.projectionWidth")
        h0 = cmds.getAttr("polyPlanarProj1.projectionHeight")

        # Move the projection centre: live UVs (and the UV Editor canvas) follow while the camera and mesh stay put.
        before_img = canvas.grab().toImage() if canvas else None
        h = handle(data, "move_x")
        p = h["screenLogical"]
        mouse(0, p)
        mouse(1, [p[0] + 20, p[1]])
        mouse(1, [p[0] + 45, p[1]])
        wait(180)
        mid_uv = uv_of("cube")
        mid_attr = cmds.getAttr("polyPlanarProj1.projectionCenterX")
        mid_img = canvas.grab().toImage() if canvas else None
        check("planar centre moves during drag", abs(mid_attr - cx0) > 1e-5, (cx0, mid_attr))
        check("planar UVs recompute live during drag", mid_uv != uv0)
        check("UV Editor refreshes live during drag", before_img is not None and mid_img is not None and before_img != mid_img)
        mouse(2, [p[0] + 45, p[1]])
        wait(160)
        check("planar move keeps vertices fixed", verts("cube") == vert0)
        check("planar move keeps the viewport camera fixed", same_cam(cam(info()), cam0))
        uv1 = uv_of("cube")
        drag_role("u_scale_right", (55, 0))
        check("planar U scale writes projectionWidth", abs(cmds.getAttr("polyPlanarProj1.projectionWidth") - w0) > 1e-5)
        check("planar U scale updates UVs live", uv_of("cube") != uv1)
        uv2 = uv_of("cube")
        drag_role("v_scale_top", (0, -45))
        check("planar V scale writes projectionHeight", abs(cmds.getAttr("polyPlanarProj1.projectionHeight") - h0) > 1e-5)
        check("planar V scale updates UVs live", uv_of("cube") != uv2)
        uv3 = uv_of("cube")
        w1 = cmds.getAttr("polyPlanarProj1.projectionWidth")
        h1 = cmds.getAttr("polyPlanarProj1.projectionHeight")
        drag_role("uniform_scale_ne", (42, -32))
        check("planar corner scales both sides", abs(cmds.getAttr("polyPlanarProj1.projectionWidth") - w1) > 1e-5 and
              abs(cmds.getAttr("polyPlanarProj1.projectionHeight") - h1) > 1e-5)
        check("planar corner scale updates UVs live", uv_of("cube") != uv3)
        check("planar mapping keeps camera fixed", same_cam(cam(info()), cam0))

        # ---- Mode switch, pivot anchoring, rotation rings and local rotation ----
        data = info()
        centre_before = [cmds.getAttr("polyPlanarProj1.projectionCenter" + a) for a in "XYZ"]
        rot_before = [cmds.getAttr("polyPlanarProj1.rotate" + a) for a in "XYZ"]
        uv_before = uv_of("cube")
        t = handle(data, "toggle_mode")
        # Click inside the generous target radius but away from the T's exact centre.
        tp = t["screenLogical"]
        click([tp[0] + 15, tp[1] + 14])
        data = info()
        w = data.get("widget") or {}
        check("red T switches planar mapping to transform mode", w.get("mode") == "transform", w.get("mode"))
        check("red T remains in transform mode", handle(data, "toggle_mode") is not None)
        check("plane/cage remains dimmed and dashed in transform mode",
              data.get("lineColors", {}).get("#808a94", 0) >= 4 and data.get("lineColors", {}).get("#e7edf2", 0) == 0,
              data.get("lineColors"))
        check("transform mode has RGB move arrows and scale cubes",
              all(handle(data, r) is not None for r in ["move_x", "move_y", "move_z", "scale_x", "scale_y", "scale_z"]))
        check("transform mode has light-blue rotation circle",
              handle(data, "rotation_circle") is not None and handle(data, "rotation_circle")["color"][:3] == [120, 215, 255])
        check("rotation rings hidden until light-blue circle clicked", handle(data, "rotate_x") is None)
        check("mode switch keeps projection centre", [cmds.getAttr("polyPlanarProj1.projectionCenter" + a) for a in "XYZ"] == centre_before)
        check("mode switch keeps rotation", [cmds.getAttr("polyPlanarProj1.rotate" + a) for a in "XYZ"] == rot_before)
        check("mode switch keeps UVs", uv_of("cube") == uv_before)
        check("mode switch keeps camera fixed", same_cam(cam(data), cam0))
        click_role("rotation_circle")
        data = info()
        for r in ["rotate_x", "rotate_y", "rotate_z", "screen_roll"]:
            check("rotation ring " + r, handle(data, r) is not None)
        check_color(data, "rotate_x", (255, 59, 59), "rotation X ring red")
        check_color(data, "rotate_y", (74, 226, 80), "rotation Y ring green")
        check_color(data, "rotate_z", (77, 91, 222), "rotation Z ring blue")
        check_color(data, "screen_roll", (255, 230, 60), "screen roll ring yellow")
        check_visible_arcs(data, "planar rotation")
        check("rotation status is three projection degrees",
              isinstance(data["widget"].get("rotationStatus"), str) and data["widget"]["rotationStatus"].startswith("Rotation(deg): ") and
              len(data["widget"].get("rotationDeg", [])) == 3, data["widget"].get("rotationStatus"))
        check("camera rotation status stays two values", len(data["camera"].get("rotation", [])) == 2 and
              data["camera"].get("status", "").startswith("Rotation: ") and
              len(data["camera"]["status"].split()) == 3, data["camera"].get("status"))
        uv4 = uv_of("cube")
        drag_role("rotate_y", (48, -18))
        data = info()
        check("rotation ring changes projection rotation", any(abs(cmds.getAttr("polyPlanarProj1.rotate" + a) - rot_before[i]) > 1e-4 for i, a in enumerate("XYZ")),
              [cmds.getAttr("polyPlanarProj1.rotate" + a) for a in "XYZ"])
        check("rotation ring updates UVs live", uv_of("cube") != uv4)
        check("rotation keeps pivot anchored", [cmds.getAttr("polyPlanarProj1.projectionCenter" + a) for a in "XYZ"] == centre_before)
        check("rotation keeps vertices fixed", verts("cube") == vert0)
        check("rotation never orbits or moves the camera", same_cam(cam(data), cam0))
        # The screen-roll ring also rotates locally without camera motion.
        r_before = [cmds.getAttr("polyPlanarProj1.rotate" + a) for a in "XYZ"]
        uv5 = uv_of("cube")
        drag_role("screen_roll", (40, 36))
        check("yellow screen-roll ring changes projection rotation", [cmds.getAttr("polyPlanarProj1.rotate" + a) for a in "XYZ"] != r_before)
        check("screen-roll ring updates UVs live", uv_of("cube") != uv5)
        check("screen-roll ring leaves the camera fixed", same_cam(cam(info()), cam0))
        # Transform scale keeps the same projection transform.
        sw0 = cmds.getAttr("polyPlanarProj1.projectionWidth")
        uv6 = uv_of("cube")
        drag_role("scale_x", (42, 0))
        check("transform scale edits projection width", cmds.getAttr("polyPlanarProj1.projectionWidth") != sw0)
        check("transform scale updates UVs live", uv_of("cube") != uv6)
        click_role("toggle_mode")
        data = info()
        check("red T toggles back to the mapping widget", data["widget"]["mode"] == "mapping")
        check("mapping widget returns with plane + pivot", handle(data, "uniform_scale_nw") is not None and
              handle(data, "u_scale_right") is not None and
              [cmds.getAttr("polyPlanarProj1.projectionCenter" + a) for a in "XYZ"] == centre_before)
        check("toggle back keeps camera fixed", same_cam(cam(data), cam0))

        # ---- Cylindrical mapping widget ----
        setup("polyCylinder -n tube;", "tube", "tube.f[*]", "polyCylindricalProjection -md y tube.f[*];")
        data = info()
        w = data.get("widget") or {}
        check("cylindrical widget active", w.get("kind") == "cylindrical" and w.get("mode") == "mapping", w)
        roles = {h["role"]: h for h in data.get("handles", [])}
        for r in ["corner_nw", "corner_ne", "corner_sw", "corner_se", "horizontal_sweep_left", "horizontal_sweep_right",
                  "height_bottom", "height_top", "radius_scale", "roll", "move_x", "move_y", "move_z", "toggle_mode"]:
            check("cylindrical handle role " + r, r in roles, sorted(roles))
        check_color(data, "horizontal_sweep_right", (255, 59, 59), "cylindrical red sweep handle")
        check_color(data, "height_top", (74, 226, 80), "cylindrical green height handle")
        check_color(data, "radius_scale", (88, 201, 239), "cylindrical cyan scale handle")
        check_color(data, "roll", (88, 201, 239), "cylindrical larger cyan roll cube")
        check("cylindrical white cage and seam", data.get("lineColors", {}).get("#e7edf2", 0) > 10, data.get("lineColors"))
        check("cylindrical red T floats off corner", (w.get("toggleGapPx") or 0) > 2.0 and handle(data, "toggle_mode")["hitRadiusPx"] >= 20)
        c0 = cam(data)
        v0 = verts("tube")
        s0 = cmds.getAttr("polyCylProj1.projectionHorizontalSweep")
        hh0 = cmds.getAttr("polyCylProj1.projectionHeight")
        uv0 = uv_of("tube")
        drag_role("horizontal_sweep_right", (-46, 0))
        s1 = cmds.getAttr("polyCylProj1.projectionHorizontalSweep")
        check("cylindrical sweep writes a reduced sweep inside a full turn", abs(s1 - s0) > 1e-4 and 0.0 < s1 < 360.0, (s0, s1))
        check("cylindrical sweep updates UVs live", uv_of("tube") != uv0)
        uv1 = uv_of("tube")
        drag_role("height_top", (0, -40))
        check("cylindrical height writes height", abs(cmds.getAttr("polyCylProj1.projectionHeight") - hh0) > 1e-4)
        check("cylindrical height updates UVs live", uv_of("tube") != uv1)
        uv2 = uv_of("tube")
        r0 = [cmds.getAttr("polyCylProj1.rotate" + a) for a in "XYZ"]
        drag_role("roll", (34, 24))
        check("cylindrical roll turns the frame and cage seam", [cmds.getAttr("polyCylProj1.rotate" + a) for a in "XYZ"] != r0)
        check("cylindrical roll updates UVs live", uv_of("tube") != uv2)
        check("cylindrical handles keep vertices fixed", verts("tube") == v0)
        check("cylindrical handles keep the camera fixed", same_cam(cam(info()), c0))

        # ---- Spherical mapping widget ----
        setup("polySphere -n ball;", "ball", "ball.f[*]", "polySphericalProjection -md y ball.f[*];")
        data = info()
        w = data.get("widget") or {}
        check("spherical widget active", w.get("kind") == "spherical" and w.get("mode") == "mapping", w)
        roles = {h["role"]: h for h in data.get("handles", [])}
        for r in ["sweep_corner_nw", "sweep_corner_ne", "sweep_corner_sw", "sweep_corner_se",
                  "horizontal_sweep_left", "horizontal_sweep_right", "vertical_sweep_bottom", "vertical_sweep_top",
                  "radius_scale", "roll", "move_x", "move_y", "move_z", "toggle_mode"]:
            check("spherical handle role " + r, r in roles, sorted(roles))
        check_color(data, "horizontal_sweep_right", (255, 59, 59), "spherical red sweep handle")
        check_color(data, "vertical_sweep_top", (74, 226, 80), "spherical green sweep handle")
        check_color(data, "radius_scale", (88, 201, 239), "spherical cyan scale handle")
        check_color(data, "roll", (88, 201, 239), "spherical larger cyan roll cube")
        check("spherical white shell and seam", data.get("lineColors", {}).get("#e7edf2", 0) > 10, data.get("lineColors"))
        c0 = cam(data)
        v0 = verts("ball")
        hs0 = cmds.getAttr("polySphProj1.projectionHorizontalSweep")
        vs0 = cmds.getAttr("polySphProj1.projectionScaleV")
        uv0 = uv_of("ball")
        drag_role("horizontal_sweep_right", (-44, 0))
        hs1 = cmds.getAttr("polySphProj1.projectionHorizontalSweep")
        check("spherical horizontal sweep writes sweep", abs(hs1 - hs0) > 1e-4 and 0.0 < hs1 < 360.0, (hs0, hs1))
        check("spherical horizontal sweep updates UVs live", uv_of("ball") != uv0)
        uv1 = uv_of("ball")
        drag_role("vertical_sweep_top", (0, 38))
        vs1 = cmds.getAttr("polySphProj1.projectionScaleV")
        check("spherical vertical sweep writes vertical aperture", abs(vs1 - vs0) > 1e-4 and 0.0 < vs1 < 90.0, (vs0, vs1))
        check("spherical vertical sweep updates UVs live", uv_of("ball") != uv1)
        uv2 = uv_of("ball")
        r0 = [cmds.getAttr("polySphProj1.rotate" + a) for a in "XYZ"]
        drag_role("roll", (32, 22))
        check("spherical roll turns pole/seam", [cmds.getAttr("polySphProj1.rotate" + a) for a in "XYZ"] != r0)
        check("spherical roll updates UVs live", uv_of("ball") != uv2)
        check("spherical handles keep vertices fixed", verts("ball") == v0)
        check("spherical handles keep the camera fixed", same_cam(cam(info()), c0))

        # ---- Automatic Mapping widget: parametric planes and all-in-one manipulator ----
        shells = {}
        uvs = {}
        for n in (4, 6, 12):
            mel.eval("file -f -new;")
            mel.eval("polySphere -n ball -sx 16 -sy 16;")
            mel.eval("select -r ball.f[*];")
            mel.eval("polyAutoProjection -planes %d -layout 2 ball.f[*];" % n)
            mel.eval("select -r ball;")
            mel.eval("ShowManipulators;")
            mel.eval("FrameSelected;")
            wait(380)
            data = info()
            w = data.get("widget") or {}
            check("automatic %d widget active in transform mode" % n,
                  w.get("kind") == "automatic" and w.get("mode") == "transform" and w.get("automatic") is True, w)
            check("automatic %d displays exactly N planes" % n, w.get("planeCount") == n and len(w.get("planes", [])) == n,
                  (w.get("planeCount"), len(w.get("planes", []))))
            check("automatic %d has no red T" % n, handle(data, "toggle_mode") is None)
            for r in ["move_x", "move_y", "move_z", "scale_x", "scale_y", "scale_z", "pivot", "rotation_circle"]:
                check("automatic %d handle %s" % (n, r), handle(data, r) is not None)
            planes = w.get("planes", [])
            check("automatic %d planes have unit normals and facing colours" % n,
                  all(abs(math.sqrt(sum(x * x for x in p["normal"])) - 1.0) < 1e-3 and
                      p["color"][:3] in ([114, 207, 238], [62, 76, 194]) and p["facing"] in ("away", "toward") for p in planes))
            check("automatic %d planes show red U and green V lines" % n,
                  data.get("lineColors", {}).get("#ff3b3b", 0) >= n and data.get("lineColors", {}).get("#4ae250", 0) >= n,
                  data.get("lineColors"))
            check("automatic %d planes have translucent face fills" % n,
                  data.get("fillCount") == n and sum(data.get("fillColors", {}).values()) == n, data.get("fillColors"))
            if n == 6:
                check("automatic planes show both light blue and dark indigo sides",
                      data.get("lineColors", {}).get("#72cfee", 0) > 0 and data.get("lineColors", {}).get("#3e4cc2", 0) > 0,
                      data.get("lineColors"))
            shells[n] = cmds.polyEvaluate("ball", uvShell=True)
            uvs[n] = uv_of("ball")
            if n == 6:
                c0 = cam(data)
                v0 = verts("ball")
                t0 = cmds.getAttr("polyAutoProj1.translateX")
                uv0 = uv_of("ball")
                drag_role("move_x", (48, 0))
                check("automatic move shifts translate and all planes", abs(cmds.getAttr("polyAutoProj1.translateX") - t0) > 1e-4 and
                      handle(info(), "pivot")["world"] != handle(data, "pivot")["world"])
                check("automatic move updates UVs live", uv_of("ball") != uv0)
                uv1 = uv_of("ball")
                drag_role("scale_x", (40, 0))
                check("automatic scale updates UVs live", uv_of("ball") != uv1)
                uv2 = uv_of("ball")
                click_role("rotation_circle")
                data6 = info()
                for r in ["rotate_x", "rotate_y", "rotate_z", "screen_roll"]:
                    check("automatic rotation ring " + r, handle(data6, r) is not None)
                check_visible_arcs(data6, "automatic rotation")
                r_before = list(cmds.getAttr("polyAutoProj1.rotate") or [])
                drag_role("rotate_y", (36, 10))
                r_after = list(cmds.getAttr("polyAutoProj1.rotate") or [])
                check("automatic rotation changes rotate and UVs live",
                      r_after != r_before and uv_of("ball") != uv2, (r_before, r_after))
                check("automatic transform keeps vertices fixed", verts("ball") == v0)
                check("automatic transform keeps the camera fixed", same_cam(cam(info()), c0))
        check("automatic 4, 6 and 12 planes generate different shell layouts",
              len({shells[4], shells[6], shells[12]}) == 3, shells)
        check("automatic 4, 6 and 12 plane UV layouts differ", len({tuple(uvs[4]), tuple(uvs[6]), tuple(uvs[12])}) == 3)

        # The runtime names used by shelves, menus and the UV Toolkit drive the same projection nodes and widgets.
        mel.eval("file -f -new;")
        wait(200)
        cmds.polyCube(name="centralCube")
        cmds.select("centralCube.f[*]", replace=True)
        wait(150)
        for name, kind in [("UVPlanarProjection", "planar"), ("UVCylindricProjection", "cylindrical"),
                           ("UVSphericalProjection", "spherical"), ("UVAutomaticProjection", "automatic")]:
            mel.eval(name + ";")
            wait(220)
            w = info().get("widget") or {}
            check("central runtime " + name + " activates " + kind + " widget",
                  info().get("active") and w.get("kind") == kind, w.get("kind"))
        mel.eval("UVContourStretchProjection;")
        wait(220)
        check("central runtime UVContourStretchProjection makes a contour node",
              len(cmds.ls(type="polyContourProj") or []) > 0)

        check("no check failures", not failures, failures)
    except Exception:
        log("FAIL exception\n" + traceback.format_exc())
        failures.append("exception")
    log("DONE PASS" if not failures else "DONE FAIL")
    os._exit(0)

QtCore.QTimer.singleShot(900, main)
''')
open(mel, "w").write('''python("exec(open('%s').read())");
''' % driver.replace("\\", "/"))
env = dict(os.environ, UV_WIDGETS_RESULT=result)
env["XDG_CONFIG_HOME"] = os.path.join(work, "config")
env["XDG_DATA_HOME"] = os.path.join(work, "data")
log_path = os.path.join(work, "app.log")
with open(log_path, "w") as log:
    try:
        subprocess.run([BIN, "--script", mel], env=env, stdout=log, stderr=log, timeout=180, check=False)
    except subprocess.TimeoutExpired:
        pass
try:
    lines = open(result).read().splitlines()
except OSError:
    lines = []
ok = bool(lines) and lines[-1] == "DONE PASS" and "FAIL" not in "\n".join(lines)
print("\n".join(lines) if lines else open(log_path).read()[-4000:])
print("uv_projection_widgets: " + ("PASS" if ok else "FAIL") + " (" + work + ")")
sys.exit(0 if ok else 1)
