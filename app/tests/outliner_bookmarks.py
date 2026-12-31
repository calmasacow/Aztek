# Run in a fresh scene with isolated preferences. Exits after checking the Outliner.
from PySide6.QtCore import Qt, QTimer
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QLineEdit, QToolButton
import aztek.cmds as cmds
import aztek.mel as mel


def check_bookmarks():
    result = 1
    try:
        tree = next(w for w in QApplication.allWidgets() if w.objectName() == "outliner" and w.isVisible())
        panel = tree.parentWidget()
        search = panel.findChild(QLineEdit, "outlinerSearch")
        show = next(w.menu() for w in panel.findChildren(QToolButton) if w.text() == "Show")
        show.aboutToShow.emit()
        objects = next(a.menu() for a in show.actions() if a.text() == "Objects")
        next(a for a in objects.actions() if a.text() == "Time Slider Bookmarks").trigger()

        def visible():
            return {item.text(0): item for item in (tree.topLevelItem(i) for i in range(tree.topLevelItemCount()))
                    if not item.isHidden()}

        assert set(visible()) == {"cue", "emptyCue"}
        assert visible()["emptyCue"].toolTip(0) == "Time Slider Bookmark"
        for text in ("walk", "*cycle*", "[", "Walk [cycle]*?"):
            search.setText(text)
            assert set(visible()) == {"cue"}, text
        assert "Walk [cycle]*?" in visible()["cue"].toolTip(0)
        tree.setCurrentItem(visible()["cue"])
        hide_enabled = []

        def inspect_hide():
            menu = QApplication.activePopupWidget()
            try:
                hide = next(a.menu() for a in menu.actions() if a.text() == "Hide In Outliner")
                hide_enabled.append(next(a.isEnabled() for a in hide.actions() if a.text() == "Hide Selected"))
            finally:
                menu.close()

        QTimer.singleShot(50, inspect_hide)
        tree.customContextMenuRequested.emit(tree.visualItemRect(tree.currentItem()).center())
        assert hide_enabled == [False]
        tree.editItem(tree.currentItem(), 0)
        editor = next(e for e in tree.findChildren(QLineEdit) if e.isVisible())
        editor.selectAll()
        QTest.keyClicks(editor, "stride")
        QTest.keyClick(editor, Qt.Key_Return)
        QTest.qWait(250)
        assert set(visible()) == {"stride"} and cmds.objExists("stride")
        tree.setFocus()
        tree.setCurrentItem(visible()["stride"])
        QTest.keyClick(tree, Qt.Key_Delete)
        QTest.qWait(250)
        assert not visible() and not cmds.objExists("stride") and cmds.objExists("emptyCue")
        result = 0
    finally:
        QApplication.exit(result)


mel.eval('createNode timeSliderBookmark -n cue; setAttr cue.name -type "string" "Walk [cycle]*?";'
         'createNode timeSliderBookmark -n emptyCue; select -cl; OutlinerWindow;')
QTimer.singleShot(1500, check_bookmarks)
