# Run from MEL with python("exec(open('app/tests/bake_menu.py').read())");
# in a fresh Rigging workspace. The check exits the application.
from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication, QMenu, QWidgetAction


def check_bake_menu():
    result = 1
    try:
        menu = next(w for w in QApplication.allWidgets()
                    if isinstance(w, QMenu) and w.title().replace("&", "") == "Skin")
        actions = menu.actions()
        labels = [a.text().replace("&", "") for a in actions]
        index = labels.index("Substitute Geometry") + 1
        assert labels[index] == "Bake Deformers to Skin Weights"
        assert isinstance(actions[index], QWidgetAction)
        assert actions[index].property("melCommand") == "performBakeDeformer 0;"
        result = 0
    finally:
        QApplication.exit(result)


QTimer.singleShot(1000, check_bake_menu)
