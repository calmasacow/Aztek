# Run from MEL with python("exec(open('app/tests/copy_weights_menu.py').read())");
# in a fresh Rigging workspace. The check exits the application.
from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication, QMenu, QWidgetAction


def check_copy_weights_menu():
    result = 1
    try:
        menu = next(w for w in QApplication.allWidgets()
                    if isinstance(w, QMenu) and w.title().replace("&", "") == "Skin")
        actions = menu.actions()
        labels = [a.text().replace("&", "") for a in actions]
        index = labels.index("Paste Vertex Weights") + 1
        assert labels[index] == "Copy Skin Weights"
        assert isinstance(actions[index], QWidgetAction)
        assert actions[index].property("melCommand") == "performCopySkinWeights 0;"
        result = 0
    finally:
        QApplication.exit(result)


QTimer.singleShot(1000, check_copy_weights_menu)
