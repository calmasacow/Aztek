# With isolated preferences in a fresh scene run python("exec(open('app/tests/uv_layout.py').read())");
# The check opens the UV Editor and exits the application.
from PySide6.QtCore import QSettings, QPoint, Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QDialog, QMenu, QLabel, QPushButton, QRadioButton, QCheckBox, QComboBox, QSpinBox, QDoubleSpinBox
import aztek.cmds as cmds
import aztek.mel as mel


def check_layout():
    result = 1
    try:
        before = cmds.polyEditUV("layoutPlane.map[*]", q=True)
        selection = cmds.ls(selection=True)
        menu, layout = next((m, a) for m in QApplication.allWidgets() if isinstance(m, QMenu)
                            for a in m.actions() if a.text() == "Layout" and a.shortcut().toString() == "Ctrl+L")
        assert layout.property("optionEnabled")
        menu.popup(QPoint(40, 40))
        QTest.qWait(100)
        rect = menu.actionGeometry(layout)
        QTest.mouseClick(menu, Qt.LeftButton, Qt.NoModifier, QPoint(rect.right() - 16, rect.center().y()))
        QTest.qWait(150)
        dialog = next(w for w in QApplication.topLevelWidgets() if isinstance(w, QDialog)
                      and w.isVisible() and w.windowTitle() == "Layout UVs Options")
        def widget(cls, name):
            w = dialog.findChild(cls, "uvOpt_layout_" + name)
            assert w is not None, name
            return w
        assert widget(QRadioButton, "methodUnfold3D").isChecked()
        assert widget(QSpinBox, "resolution").value() == 256
        assert widget(QSpinBox, "iterations").value() == 1
        assert widget(QRadioButton, "packTogether").isChecked()
        assert widget(QComboBox, "preRotateMode").currentText() == "Off"
        assert widget(QComboBox, "preScaleMode").currentText() == "Preserve 3D Ratios"
        assert widget(QCheckBox, "translate").isChecked()
        rotate = widget(QCheckBox, "rotate")
        assert not rotate.isChecked()
        step = widget(QDoubleSpinBox, "rotateStep")
        assert not step.isEnabled()
        rotate.setChecked(True)
        QTest.qWait(50)
        assert step.isEnabled() and widget(QDoubleSpinBox, "rotateMin").isEnabled() and widget(QDoubleSpinBox, "rotateMax").isEnabled()
        rotate.setChecked(False)
        assert widget(QComboBox, "textureMapSize").currentText() == "1024"
        assert widget(QRadioButton, "paddingPixels").isChecked()
        region = widget(QComboBox, "packingRegion")
        assert region.currentText() == "Full square"
        assert not widget(QDoubleSpinBox, "uMin").isEnabled()
        region.setCurrentIndex(region.findText("Custom"))
        QTest.qWait(50)
        assert widget(QDoubleSpinBox, "uMin").isEnabled() and widget(QDoubleSpinBox, "vMax").isEnabled()
        region.setCurrentIndex(region.findText("Full square"))
        widget(QRadioButton, "paddingUv").setChecked(True)
        widget(QDoubleSpinBox, "shellPadding").setValue(0.1)
        widget(QDoubleSpinBox, "tilePadding").setValue(0.02)
        step.setValue(0)
        next(b for b in dialog.findChildren(QPushButton) if b.text() == "Apply").click()
        coords = sorted(cmds.polyEditUV("layoutPlane.map[*]", q=True)[::2])
        assert abs(coords[4] - coords[3] - 0.1) < 1e-5, coords
        settings = QSettings()
        assert settings.value("options/u3dLayout/resolution") is not None
        assert abs(float(settings.value("options/u3dLayout/shellPadding")) - 0.1) < 1e-9
        dialog.close()
        QTest.qWait(80)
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
