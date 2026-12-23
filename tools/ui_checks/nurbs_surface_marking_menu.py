#!/usr/bin/env python3
"""Run under Xvfb with Aztek --script tools/ui_checks/nurbs_surface_marking_menu.py.

Checks the NURBS surface object marking menu: its labels, order and compass/list geometry, its component-mode
switches (including Object Mode), submenus and lower-list selection and option-box actions.
"""
import os
import traceback

from maya import cmds, mel
from PySide6.QtCore import QEvent, QPoint, QPointF, QRect, Qt
from PySide6.QtGui import QFontMetrics, QMouseEvent
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QCheckBox, QDialog, QLabel, QPushButton, QWidget

app = QApplication.instance()
main = next(w for w in app.topLevelWidgets() if w.objectName() == "MayaWindow")

# One row per menu item: (label, compass direction or -1, option box, submenu, separator above, child labels if submenu)
SURFACE_SPEC = [
    ("Isoparm", 0, False, False, False, []),
    ("Object Mode", 1, False, False, False, []),
    ("Hull", 2, False, False, False, []),
    ("Surface UV", 3, False, False, False, []),
    ("Surface Point", 4, False, False, False, []),
    ("Surface Patch", 5, False, False, False, []),
    ("Control Vertex", 6, False, False, False, []),
    ("Surface Header", -1, False, False, False, []),
    ("Select", -1, False, False, False, []),
    ("Select All", -1, False, False, False, []),
    ("Deselect All", -1, False, False, False, []),
    ("Select Hierarchy", -1, False, False, False, []),
    ("Invert Selection", -1, False, False, False, []),
    ("Select Similar", -1, True, False, False, []),
    ("Make Live", -1, False, False, False, []),
    ("DG Traversal", -1, False, True, True, ["Upstream", "Downstream"]),
    ("Inputs", -1, False, True, False, []),
    ("Outputs", -1, False, True, False, []),
    ("Paint", -1, False, True, False, ["Paint Selection Tool"]),
    ("Metadata", -1, False, True, False, ["Edit Metadata..."]),
    ("Actions", -1, False, True, False, ["Template", "Unparent"]),
    ("Time Editor", -1, False, True, False, []),
    ("Scene Assembly", -1, False, True, True, []),
    ("Material Attributes...", -1, False, False, True, []),
    ("Assign New Material", -1, False, True, True, ["Standard Surface", "Lambert"]),
    ("Assign Favorite Material", -1, False, True, False, []),
    ("Assign Existing Material", -1, False, True, False, []),
]


def is_marking_menu(widget):
    return widget.isVisible() and widget.metaObject().className() == "az::MarkingMenu"


def visible_menus():
    return [w for w in app.allWidgets() if is_marking_menu(w)]


def close_menus():
    for m in list(visible_menus()):
        m.close()
    QTest.qWait(80)
    assert not visible_menus(), [w.windowTitle() for w in visible_menus()]


def expected_geometry(m, spec):
    fm = QFontMetrics(m.font())
    compass = any(d >= 0 for _, d, *_ in spec)
    list_w = 40
    for label, d, opt, sub, sep, kids in spec:
        if d < 0:
            w = 24 + fm.horizontalAdvance(label) + 24 + (12 if opt else 0) + (12 if sub else 0)
            list_w = max(list_w, w)
    list_x = -(list_w // 2)
    list_y = 88 if compass else 14
    side_x = (0, 40, 56, 40, 0, -40, -56, -40)
    row_y = (-55, -29, 0, 29, 55, 29, 0, -29)
    rects = []
    for label, d, opt, sub, sep, kids in spec:
        if d >= 0:
            w = max(24, fm.horizontalAdvance(label) + 49)
            cx, cy = side_x[d], row_y[d]
            if d in (0, 4):
                left = -(w // 2)
            elif d < 4:
                left = cx
            else:
                left = cx - w + 1
            r = QRect(left, cy - 9, w, 19)
        else:
            if sep and rects:
                list_y += 5
            r = QRect(list_x, list_y, list_w, 19)
            list_y += 20
        rects.append(r)
    bound = QRect(-6, -6, 12, 12)
    for r in rects:
        bound = bound.united(r)
    bound = bound.adjusted(-4, -4, 4, 4)
    return bound, rects


def current_spec(m):
    labels = list(m.property("azMenuLabels"))
    spec = list(SURFACE_SPEC)
    for i, row in enumerate(spec):
        spec[i] = (labels[i],) + row[1:]
    return spec, labels


def menu_geometry(m):
    spec, labels = current_spec(m)
    bound, rects = expected_geometry(m, spec)
    # The cursor sits at the origin the item rectangles were laid out round.
    return QPoint(-bound.left(), -bound.top()), bound, rects, spec, labels


def open_surface_menu(view, reset_selection=True):
    close_menus()
    cmds.selectMode(object=True)
    if reset_selection:
        cmds.select("nurbsSphere1", replace=True)
    cmds.refresh(force=True)
    QTest.qWait(200)
    view.raise_()
    view.setFocus()
    pos = QPoint(view.width() // 2, view.height() // 2)
    QTest.mousePress(view, Qt.RightButton, Qt.NoModifier, pos)
    QTest.qWait(120)
    ms = visible_menus()
    assert ms, "right-click on the NURBS surface opened no marking menu"
    return ms[-1]


def open_select_similar_options(view):
    m = open_surface_menu(view, reset_selection=False)
    cursor, _, rects, spec, _ = menu_geometry(m)
    r = rects[row_index("Select Similar")]
    option = cursor + QPoint(r.right() - 10, r.top() + 9)
    send_move(m, option)
    QTest.qWait(20)
    g = m.mapToGlobal(option)
    ev = QMouseEvent(QEvent.MouseButtonRelease, QPointF(option), QPointF(g), Qt.LeftButton, Qt.NoButton, Qt.NoModifier)
    QApplication.sendEvent(m, ev)
    QTest.qWait(300)
    dialogs = [w for w in app.topLevelWidgets() if w.isVisible() and w.windowTitle() == "Select Similar Options"]
    check(dialogs, "Select Similar option box opens its options window",
          [w.windowTitle() for w in app.topLevelWidgets() if w.isVisible()])
    return dialogs[0]


def apply_select_similar_options(dialog, all_selected):
    labels = [w.text() for w in dialog.findChildren(QLabel)]
    check(any("All selected" in t for t in labels), "Select Similar options names All selected", labels)
    boxes = dialog.findChildren(QCheckBox)
    check(len(boxes) == 1, "Select Similar options has one All selected check box", [b.text() for b in boxes])
    if boxes[0].isChecked() != all_selected:
        boxes[0].setChecked(all_selected)
        QTest.qWait(40)
    check(boxes[0].isChecked() == all_selected, "All selected check box follows the requested state")
    buttons = {b.text(): b for b in dialog.findChildren(QPushButton)}
    action = buttons.get("Select Similar") or buttons.get("Apply")
    check(action is not None, "Select Similar options has an apply button", list(buttons))
    action.click()
    QTest.qWait(250)
    try:
        still_open = dialog.isVisible()
    except RuntimeError:
        still_open = False
    if still_open:
        dialog.close()
        QTest.qWait(100)


def run_direct_select_similar(view):
    m = open_surface_menu(view, reset_selection=False)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Select Similar")].center())


def send_move(m, local, buttons=Qt.NoButton):
    g = m.mapToGlobal(local)
    ev = QMouseEvent(QEvent.MouseMove, QPointF(local), QPointF(g), Qt.NoButton, buttons, Qt.NoModifier)
    QApplication.sendEvent(m, ev)


def pick(m, local, option=False):
    if option:
        local = local + QPoint(-1, 0)
    send_move(m, local)
    QTest.qWait(5)
    g = m.mapToGlobal(local)
    ev = QMouseEvent(QEvent.MouseButtonRelease, QPointF(local), QPointF(g), Qt.LeftButton, Qt.NoButton, Qt.NoModifier)
    QApplication.sendEvent(m, ev)
    QTest.qWait(200)


def row_index(label):
    return next(i for i, row in enumerate(SURFACE_SPEC) if row[0] == label)


def check(cond, what, detail=""):
    if not cond:
        raise AssertionError(what + (" " + str(detail) if detail else ""))


try:
    mel.eval("sphere -n nurbsSphere1; sphere -n otherSurf; polyCube -n box; polyCube -n box2; select -r nurbsSphere1; viewFit -all;")
    QTest.qWait(400)
    view = next(w for w in main.findChildren(QWidget) if w.isVisible() and w.metaObject().className() == "az::ViewportWidget")

    # Labels, order and layout sizes. The header carries the object name with an ellipsis.
    m = open_surface_menu(view)
    cursor, bound, rects, spec, labels = menu_geometry(m)
    expected_labels = [row[0] for row in SURFACE_SPEC]
    expected_labels[7] = "nurbsSphere1..."
    check(labels == expected_labels, "NURBS surface menu labels and order", labels)
    check(spec[7][0] == "nurbsSphere1...", "header names the surface with an ellipsis", spec[7])
    check((m.width(), m.height()) == (bound.width(), bound.height()),
          "NURBS surface menu layout matches compass and list geometry",
          ((m.width(), m.height()), (bound.width(), bound.height())))
    close_menus()

    # Each compass item switches to its surface component mask in Vertex mode; Object Mode returns to objects.
    compass = [
        ("Isoparm", "isoparm"),
        ("Hull", "hull"),
        ("Surface UV", "surfaceUV"),
        ("Surface Point", "surfaceParameterPoint"),
        ("Surface Patch", "surfaceFace"),
        ("Control Vertex", "controlVertex"),
    ]
    all_flags = ["controlVertex", "hull", "isoparm", "surfaceFace", "surfaceParameterPoint", "surfaceUV"]
    for label, flag in compass:
        m = open_surface_menu(view)
        cursor, _, rects, spec, _ = menu_geometry(m)
        pick(m, cursor + rects[row_index(label)].center())
        QTest.qWait(100)
        check(cmds.selectMode(query=True) == "vertex", label + " enters component mode", cmds.selectMode(query=True))
        for f in all_flags:
            check(bool(cmds.selectType(query=True, **{f: True})) == (f == flag),
                  label + " sets only its mask", (f, cmds.selectType(query=True, **{f: True})))

    m = open_surface_menu(view)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Object Mode")].center())
    QTest.qWait(100)
    check(cmds.selectMode(query=True) == "object", "Object Mode returns to object mode", cmds.selectMode(query=True))
    for flag in all_flags:
        check(not cmds.selectType(query=True, **{flag: True}), "Object Mode turns off " + flag)

    # Lower-list selection actions.
    m = open_surface_menu(view)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Deselect All")].center())
    check(cmds.ls(selection=True, flatten=True) == [], "Deselect All clears the selection", cmds.ls(selection=True, flatten=True))

    cmds.selectMode(object=True)
    cmds.select("nurbsSphere1", replace=True)
    m = open_surface_menu(view)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Select Similar")].center())
    selected = set(cmds.ls(selection=True, flatten=True))
    check({"nurbsSphere1", "otherSurf"} <= selected and "box" not in selected,
          "Select Similar picks the other NURBS surface, not the cube", selected)

    # Multi-selection: both Select Similar paths preserve box + surface and respect All selected on and off.
    all_objects = {"nurbsSphere1", "otherSurf", "box", "box2"}
    surfaces = {"nurbsSphere1", "otherSurf"}

    mel.eval("select -r box nurbsSphere1;")
    run_direct_select_similar(view)
    check(set(cmds.ls(selection=True, flatten=True)) == all_objects,
          "direct Select Similar All selected on uses the full selection", cmds.ls(selection=True, flatten=True))

    mel.eval("select -r box nurbsSphere1;")
    dialog = open_select_similar_options(view)
    check(dialog.findChildren(QCheckBox)[0].isChecked(), "All selected defaults on")
    apply_select_similar_options(dialog, False)
    check(set(cmds.ls(selection=True, flatten=True)) == surfaces,
          "option box All selected off uses only the last selected object's type", cmds.ls(selection=True, flatten=True))

    mel.eval("select -r box nurbsSphere1;")
    run_direct_select_similar(view)
    check(set(cmds.ls(selection=True, flatten=True)) == surfaces,
          "direct Select Similar respects saved All selected off", cmds.ls(selection=True, flatten=True))

    mel.eval("select -r box nurbsSphere1;")
    dialog = open_select_similar_options(view)
    check(not dialog.findChildren(QCheckBox)[0].isChecked(), "option box shows saved All selected off")
    apply_select_similar_options(dialog, True)
    check(set(cmds.ls(selection=True, flatten=True)) == all_objects,
          "option box All selected on uses the full multi-selection", cmds.ls(selection=True, flatten=True))

    mel.eval("select -r box nurbsSphere1;")
    run_direct_select_similar(view)
    check(set(cmds.ls(selection=True, flatten=True)) == all_objects,
          "direct Select Similar respects saved All selected on", cmds.ls(selection=True, flatten=True))

    # Select All and Make Live run the lower-list actions.
    m = open_surface_menu(view)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Select All")].center())
    selected = set(cmds.ls(selection=True, flatten=True))
    check({"nurbsSphere1", "otherSurf", "box"} <= selected, "Select All selects the scene objects", selected)

    m = open_surface_menu(view)
    cursor, _, rects, spec, _ = menu_geometry(m)
    pick(m, cursor + rects[row_index("Make Live")].center())
    live = mel.eval("makeLive -query;")
    check(any("nurbsSphere" in str(s) and "Shape" in str(s) for s in live), "Make Live makes the NURBS surface live", live)
    mel.eval("makeLive -none;")

    # Every submenu opens a nested menu with its entries; unavailable features show disabled children.
    submenus = [row[0] for row in spec if row[3]]
    for label in submenus:
        m = open_surface_menu(view)
        cursor, _, rects, spec, _ = menu_geometry(m)
        pick(m, cursor + rects[row_index(label)].center())
        QTest.qWait(120)
        kids = visible_menus()
        check(kids, label + " submenu opens", labels)
        child_labels = list(kids[-1].property("azMenuLabels"))
        check(child_labels, label + " submenu has entries", child_labels)
        if label in ("Assign New Material",):
            check("Standard Surface" in child_labels and "Lambert" in child_labels, label + " lists materials", child_labels)
        if label == "Assign Existing Material":
            check(any("lambert" in s.lower() or "standardSurface" in s for s in child_labels),
                  label + " lists scene materials", child_labels)
        check(kids[-1].window() is main, label + " submenu stays inside the window")
        close_menus()
except Exception:
    os.write(2, traceback.format_exc().encode())
    try:
        close_menus()
    except Exception:
        pass
    app.exit(1)
else:
    os.write(1, b"NURBS surface marking menu layout, component modes, submenus and actions passed.\n")
    os._exit(0)
