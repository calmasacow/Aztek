# With isolated preferences in a fresh scene run python("exec(open('app/tests/uv_layout.py').read())");
# The check opens the UV Editor and exits the application.
from PySide6.QtCore import QSettings, QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QDialog, QMenu, QLabel, QPushButton
import aztek.cmds as cmds
import aztek.mel as mel


def check_layout():
    result = 1
    try:
        before = cmds.polyEditUV("layoutPlane.map[*]", q=True)
        selection = cmds.ls(selection=True)
        settings = QSettings()
        settings.setValue("options/u3dLayout/resolution", "4096")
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
        for label in ("Packing resolution", "Shell pre-rotation", "Minimum rotation", "Maximum rotation",
                      "Pack together", "Mutations"):
            field = fields[label + ":"]
            assert not field.isEnabled() and field.toolTip() == "Not implemented yet", label
        fields["Shell padding (UV):"].setValue(0.1)
        fields["Tile padding (UV):"].setValue(0.02)
        fields["Rotation steps:"].setValue(0)
        next(b for b in dialog.findChildren(QPushButton) if b.text() == "Apply").click()
        coords = sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2])
        assert abs(coords[4] - coords[3] - 0.1) < 1e-5, coords
        assert not settings.contains("options/u3dLayout/resolution")
        dialog.close()
        cmds.undo()
        assert cmds.polyEditUV("layoutPlane.map[*]", q=True) == before
        assert cmds.ls(selection=True) == selection
        layout.trigger()
        assert sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2]) == coords
        cmds.undo()
        assert cmds.polyEditUV("layoutPlane.map[*]", q=True) == before
        next(w for w in QApplication.allWidgets() if w.objectName() == "uvTkLayoutBtn").click()
        assert sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2]) == coords
        result = 0
    finally:
        QApplication.exit(result)


cmds.polyPlane(name="layoutPlane", width=2, height=1, subdivisionsX=2, subdivisionsY=1)
cmds.polyMapCut("layoutPlane.f[0]")
cmds.select("layoutPlane")
mel.eval("UVEditor;")
QTimer.singleShot(1500, check_layout)
