# With isolated preferences in a fresh scene run python("exec(open('app/tests/uv_layout.py').read())");
# The check opens the UV Editor and exits the application.
from PySide6.QtCore import QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QDialog, QMenu, QLabel, QPushButton
import maya.cmds as cmds
import maya.mel as mel


def check_layout():
    result = 1
    try:
        menu, layout = next((m, a) for m in QApplication.allWidgets() if isinstance(m, QMenu)
                            for a in m.actions() if a.text() == "Layout" and a.shortcut().toString() == "Ctrl+L")
        assert layout.property("optionEnabled")
        menu.popup(QPoint(40, 40))
        QTest.qWait(100)
        rect = menu.actionGeometry(layout)
        QTest.mouseClick(menu, Qt.LeftButton, Qt.NoModifier, QPoint(rect.right() - 16, rect.center().y()))
        QTest.qWait(100)
        dialog = next(w for w in QApplication.topLevelWidgets() if isinstance(w, QDialog)
                      and w.isVisible() and "Layout" in w.windowTitle())
        fields = {w.text(): w.buddy() for w in dialog.findChildren(QLabel)}
        resolution = fields["Packing resolution:"]
        assert not resolution.isEnabled() and resolution.toolTip() == "Not implemented yet"
        fields["Shell padding (UV):"].setValue(0.1)
        fields["Tile padding (UV):"].setValue(0.02)
        fields["Rotation steps:"].setValue(0)
        next(b for b in dialog.findChildren(QPushButton) if b.text() == "Apply").click()
        coords = sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2])
        assert abs(coords[4] - coords[3] - 0.1) < 1e-5, coords
        dialog.close()
        cmds.undo()
        assert sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2]) != coords
        layout.trigger()
        assert sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2]) == coords
        result = 0
    finally:
        QApplication.exit(result)


cmds.polyPlane(name="layoutPlane", width=2, height=1, subdivisionsX=2, subdivisionsY=1)
cmds.polyMapCut("layoutPlane.f[0]")
cmds.select("layoutPlane")
mel.eval("UVEditor;")
QTimer.singleShot(1500, check_layout)
