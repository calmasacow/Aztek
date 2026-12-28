"""Run with AppRun --script tools/ui_checks/relationship_sets.py on an isolated display."""
import os
import tempfile
import traceback

from maya import cmds
from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication, QComboBox, QListWidget, QMenu


def check():
    try:
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "sets.ma")
            with open(path, "w") as scene:
                scene.write("""//Maya ASCII
createNode transform -n "key";
createNode areaLight -n "keyShape" -p "key";
connectAttr "key.iog" ":defaultLightSet.dsm" -na;
""")
            cmds.file(path, open=True, force=True)
            menu = next(w for w in QApplication.allWidgets()
                        if isinstance(w, QMenu) and w.title() == "Relationship Editors")
            next(a for a in menu.actions() if a.text() == "Sets").trigger()
            editor = next(w for w in QApplication.topLevelWidgets()
                          if w.isVisible() and w.windowTitle() == "Relationship Editor")
            left = min(editor.findChildren(QListWidget), key=lambda w: w.x())

            def names():
                return {left.item(i).text() for i in range(left.count())}

            defaults = {"defaultLightSet", "defaultObjectSet"}
            assert defaults <= names(), names()
            assert "initialShadingGroup" not in names()
            kind = editor.findChild(QComboBox)
            kind.setCurrentIndex(kind.findData("deformerSets"))
            assert not defaults.intersection(names())
            kind.setCurrentIndex(kind.findData("sets"))
            assert defaults <= names()
    except Exception:
        os.write(2, traceback.format_exc().encode())
        QApplication.exit(1)
    else:
        os.write(1, b"Relationship Editor default sets passed.\n")
        QApplication.exit(0)


QTimer.singleShot(900, check)
