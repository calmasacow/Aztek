#!/usr/bin/env python3
"""Check Render to Texture consolidated tree drag/drop, detach and UV compatibility.

Run offscreen: QT_QPA_PLATFORM=offscreen python3 tools/ui_checks/render_to_texture_tree.py build/Aztek/AppRun
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

PROBE = r'''
import json
import os
import time
import traceback
from aztek import cmds
import aztek.mel as mel
from PySide6 import QtWidgets, QtCore, QtGui

RESULT = '/tmp/aztek_rtt_tree_result.json'
MIME = 'application/x-qabstractitemmodeldatalist'

def finish(payload):
    with open(RESULT, 'w') as f:
        json.dump(payload, f)

def make_mime():
    m = QtCore.QMimeData()
    m.setData(MIME, QtCore.QByteArray(b'internal'))
    return m

def send_drop(widget, pos):
    pt = QtCore.QPoint(int(pos.x()), int(pos.y()))
    m = make_mime()
    target = widget.viewport() if isinstance(widget, QtWidgets.QAbstractScrollArea) else widget
    accepted = []
    for cls in (QtGui.QDragEnterEvent, QtGui.QDragMoveEvent, QtGui.QDropEvent):
        ev = cls(pt, QtCore.Qt.MoveAction, m, QtCore.Qt.NoButton, QtCore.Qt.NoModifier)
        QtWidgets.QApplication.sendEvent(target, ev)
        accepted.append(ev.isAccepted())
    QtWidgets.QApplication.processEvents()
    return accepted

def tree_of(dialog):
    return next(t for t in dialog.findChildren(QtWidgets.QTreeWidget) if t.columnCount() == 3)

def item(dialog, label):
    tree = tree_of(dialog)
    it = QtWidgets.QTreeWidgetItemIterator(tree)
    found = None
    while it.value():
        if it.value().text(0) == label:
            found = it.value()
        it += 1
    assert found is not None, 'item missing: ' + label
    return found

def top_names(dialog):
    tree = tree_of(dialog)
    return [tree.topLevelItem(i).text(0) for i in range(tree.topLevelItemCount())]

def children_of(dialog, label):
    parent = item(dialog, label)
    return [parent.child(i).text(0) for i in range(parent.childCount())]

def select(dialog, label):
    tree_of(dialog).setCurrentItem(item(dialog, label))
    QtWidgets.QApplication.processEvents()

def drag_drop(dialog, source, target, where='center'):
    select(dialog, source)
    tree = tree_of(dialog)
    r = tree.visualItemRect(item(dialog, target))
    if where == 'above':
        pt = QtCore.QPoint(r.left() + 30, r.top() + 2)
    elif where == 'below':
        pt = QtCore.QPoint(r.left() + 30, r.bottom() + 4)
    else:
        pt = QtCore.QPoint(r.left() + 30, r.top() + r.height() // 2)
    return send_drop(tree, pt)

def saved_objects(dialog):
    dialog.hide()
    QtWidgets.QApplication.processEvents()
    text = cmds.getAttr('haroldBakeSettings.objects')
    dialog.show()
    QtWidgets.QApplication.processEvents()
    return json.loads(text)

def find_saved(rows, shape):
    return next(r for r in rows if r['path'].endswith('|' + shape))

def compat(dialog):
    return [l.text() for l in dialog.findChildren(QtWidgets.QLabel)
            if 'Compatible' in l.text() or 'Incompatible' in l.text()]

def bake_enabled(dialog):
    return next(b for b in dialog.findChildren(QtWidgets.QPushButton) if b.text() == 'Bake').isEnabled()

def standalone_button(dialog):
    return next(b for b in dialog.findChildren(QtWidgets.QPushButton) if b.text() == 'Make Standalone')

def root_zone(dialog):
    return next(w for w in dialog.findChildren(QtWidgets.QLabel) if w.objectName() == 'rttRootDropZone')

def check():
    try:
        app = QtWidgets.QApplication.instance()
        dialog = next(w for w in app.topLevelWidgets() if w.objectName() == 'renderToTextureWindow')
        dialog.show()
        app.processEvents()
        tree = tree_of(dialog)
        assert tree.metaObject().indexOfMethod('beginDragForTest()') >= 0, 'drag test hook missing'
        assert top_names(dialog) == ['headShape1', 'childShape1', 'headShape2', 'standaloneShape',
                                     'extraChildShape', 'oddChildShape'], top_names(dialog)
        assert any('no compartments' in t for t in compat(dialog)), compat(dialog)

        # A child dropped under a head must stay in the tree and be saved with its parent.
        res = drag_drop(dialog, 'childShape1', 'headShape1')
        assert res == [True, True, True], res
        assert 'childShape1' in children_of(dialog, 'headShape1'), top_names(dialog)
        assert 'childShape1' not in top_names(dialog)
        assert tree.currentItem() is not None and tree.currentItem().text(0) == 'childShape1'
        rows = saved_objects(dialog)
        assert find_saved(rows, 'childShape1').get('parent') == find_saved(rows, 'headShape1')['path'], rows
        assert any('Compatible: 1 compartment' in t for t in compat(dialog)), compat(dialog)
        assert bake_enabled(dialog)

        # Running the custom startDrag path must not remove the newly moved and selected child.
        QtCore.QMetaObject.invokeMethod(tree, 'beginDragForTest', QtCore.Qt.DirectConnection)
        QtWidgets.QApplication.processEvents()
        assert 'childShape1' in children_of(dialog, 'headShape1'), 'post-drag path removed the moved child'
        rows = saved_objects(dialog)
        assert find_saved(rows, 'childShape1').get('parent') == find_saved(rows, 'headShape1')['path'], rows
        assert any('Compatible: 1 compartment' in t for t in compat(dialog))

        # Child to another head.
        drag_drop(dialog, 'childShape1', 'headShape2')
        assert 'childShape1' in children_of(dialog, 'headShape2') and 'childShape1' not in children_of(dialog, 'headShape1')
        rows = saved_objects(dialog)
        assert find_saved(rows, 'childShape1').get('parent') == find_saved(rows, 'headShape2')['path'], rows
        assert any('Compatible: 1 compartment' in t for t in compat(dialog))

        # Child to root by an inter-row drop above a top-level head.
        res = drag_drop(dialog, 'childShape1', 'headShape1', 'above')
        assert res == [True, True, True], res
        assert 'childShape1' in top_names(dialog), top_names(dialog)
        assert 'parent' not in find_saved(saved_objects(dialog), 'childShape1') or \
            find_saved(saved_objects(dialog), 'childShape1').get('parent', '') == ''

        # Child to root by the drop-zone strip, then by Make Standalone.
        drag_drop(dialog, 'childShape1', 'headShape1')
        assert 'childShape1' in children_of(dialog, 'headShape1')
        select(dialog, 'childShape1')
        z = root_zone(dialog)
        assert send_drop(z, QtCore.QPoint(z.width() // 2, z.height() // 2)) == [True, True, True]
        assert 'childShape1' in top_names(dialog), top_names(dialog)
        drag_drop(dialog, 'childShape1', 'headShape1')
        select(dialog, 'childShape1')
        standalone_button(dialog).click()
        QtWidgets.QApplication.processEvents()
        assert 'childShape1' in top_names(dialog), top_names(dialog)

        # UV map count mismatch: head has 2, child has 3.
        drag_drop(dialog, 'extraChildShape', 'headShape1')
        assert any('Incompatible compartments' in t and 'UV map number mismatch (head has 2, child has 3)' in t
                   for t in compat(dialog)), compat(dialog)
        assert not bake_enabled(dialog)
        rows = saved_objects(dialog)
        assert find_saved(rows, 'extraChildShape').get('parent') == find_saved(rows, 'headShape1')['path'], rows
        select(dialog, 'extraChildShape')
        standalone_button(dialog).click()
        QtWidgets.QApplication.processEvents()
        assert bake_enabled(dialog)

        # Same count but a different UV name list: fails at the first differing index.
        drag_drop(dialog, 'oddChildShape', 'headShape1')
        assert any('Incompatible compartments' in t and "UV name mismatch at index 1: head 'map2' vs child 'uvSet2'" in t
                   for t in compat(dialog)), compat(dialog)
        assert not bake_enabled(dialog)
        select(dialog, 'oddChildShape')
        standalone_button(dialog).click()
        QtWidgets.QApplication.processEvents()
        drag_drop(dialog, 'childShape1', 'headShape1')
        assert any('Compatible: 1 compartment' in t for t in compat(dialog)), compat(dialog)
        assert bake_enabled(dialog)

        # A head with children cannot become a child.
        drag_drop(dialog, 'childShape1', 'headShape2')
        res = drag_drop(dialog, 'headShape2', 'headShape1')
        assert res[2] is False and 'headShape2' in top_names(dialog), (res, top_names(dialog))
        assert any('Only one level' in l.text() for l in dialog.findChildren(QtWidgets.QLabel))

        # The UI consolidated bake sends the compartment as a head+children row and writes one image per pass.
        drag_drop(dialog, 'childShape1', 'headShape1')
        assert 'childShape1' in children_of(dialog, 'headShape1')
        out = os.environ['AZTEK_RTT_OUT']
        folder = next(e for e in dialog.findChildren(QtWidgets.QLineEdit) if e.text() == 'textures')
        spins = [s for s in dialog.findChildren(QtWidgets.QSpinBox) if s.toolTip() == '' and s.maximum() == 1000000]
        assert len(spins) >= 2, 'resolution spin boxes missing'
        spins[0].setValue(2)
        spins[1].setValue(2)
        next(s for s in dialog.findChildren(QtWidgets.QSpinBox) if s.toolTip().startswith('Total path samples')).setValue(1)
        folder.setText(os.path.join(out, 'consolidated'))
        bake_btn = next(b for b in dialog.findChildren(QtWidgets.QPushButton) if b.text() == 'Bake')
        bake_btn.click()
        for _ in range(300):
            QtWidgets.QApplication.processEvents()
            if bake_btn.isEnabled():
                break
            time.sleep(0.03)
        assert bake_btn.isEnabled(), 'consolidated bake did not finish'
        base = os.path.join(out, 'consolidated', 'headShape1')
        assert os.path.isfile(os.path.join(base, 'beauty.exr')), os.listdir(os.path.join(out, 'consolidated'))
        assert not os.path.exists(os.path.join(out, 'consolidated', 'childShape1')), 'child must not bake separately'
        with open(os.path.join(base, 'bake.json')) as f:
            manifest = json.load(f)
        assert manifest['object']['consolidated'] is True, manifest['object']
        assert [o['uv_set'] for o in manifest['object']['objects']] == ['map1', 'map1'], manifest['object']

        # Saving keeps the compartment parent, and reopening the window reads the tree back.
        dialog.hide()
        QtWidgets.QApplication.processEvents()
        saved = json.loads(cmds.getAttr('haroldBakeSettings.objects'))
        child_row = next(r for r in saved if r['path'].endswith('|childShape1'))
        head_row = next(r for r in saved if r['path'].endswith('|headShape1'))
        assert child_row.get('parent') == head_row['path'], saved
        assert cmds.getAttr('haroldBakeSettings.consolidated') == 1
        dialog.show()
        QtWidgets.QApplication.processEvents()

        # With consolidated baking off the same tree bakes each object on its own, as before.
        consolidated = next(c for c in dialog.findChildren(QtWidgets.QCheckBox) if c.text() == 'Consolidated baking')
        consolidated.setChecked(False)
        QtWidgets.QApplication.processEvents()
        folder.setText(os.path.join(out, 'standalone'))
        bake_btn.click()
        for _ in range(300):
            QtWidgets.QApplication.processEvents()
            if bake_btn.isEnabled():
                break
            time.sleep(0.03)
        assert bake_btn.isEnabled(), 'standalone bake did not finish'
        assert os.path.isfile(os.path.join(out, 'standalone', 'headShape1', 'beauty.exr'))
        assert os.path.isfile(os.path.join(out, 'standalone', 'childShape1', 'beauty.exr'))
        finish({'ok': True, 'compat': compat(dialog)})
    except Exception:
        finish({'error': traceback.format_exc()})
    QtWidgets.QApplication.instance().exit(0)

for n in ['head1', 'child1', 'head2']:
    cmds.polyCube(name=n)
    cmds.polyUVSet(n, copy=True, uvSet='map1', newUVSet='map2')
cmds.polyCube(name='standalone')
cmds.polyUVSet('standalone', copy=True, uvSet='map1', newUVSet='map2')
cmds.polyCube(name='extraChild')
cmds.polyUVSet('extraChild', copy=True, uvSet='map1', newUVSet='map2')
cmds.polyUVSet('extraChild', copy=True, uvSet='map1', newUVSet='map3')
cmds.polyCube(name='oddChild')
cmds.polyUVSet('oddChild', copy=True, uvSet='map1', newUVSet='uvSet2')

def shape_of(n):
    return cmds.listRelatives(n, shapes=True, fullPath=True)[0]

objects = [{'path': shape_of(n), 'sourceUvSet': 'map1', 'sourceUvIndex': 0, 'uvSet': 'map1', 'uvIndex': 0}
           for n in ['head1', 'child1', 'head2', 'standalone', 'extraChild', 'oddChild']]
cmds.setAttr('haroldBakeSettings.consolidated', 1)
cmds.setAttr('haroldBakeSettings.objects', json.dumps(objects, separators=(',', ':')), type='string')
mel.eval('RenderToTextureWindow')
QtCore.QTimer.singleShot(1200, check)
'''

with tempfile.TemporaryDirectory(prefix="aztek_rtt_tree_") as directory:
    work = Path(directory)
    probe = work / "probe.py"
    result = work / "result.json"
    probe.write_text(PROBE.replace("RESULT = '/tmp/aztek_rtt_tree_result.json'", "RESULT = %r" % str(result)))
    env = dict(os.environ, QT_QPA_PLATFORM="offscreen", XDG_CONFIG_HOME=str(work / "config"),
               AZTEK_PREFS=str(work / "prefs"), AZTEK_APP_DIR=str(work / "aztek"),
               XDG_DATA_HOME=str(work / "data"), AZTEK_RTT_OUT=str(work / "out"))
    subprocess.run([str(Path(sys.argv[1]).resolve()), "--script", str(probe)], env=env, check=True, timeout=40)
    payload = json.loads(result.read_text())
    assert "error" not in payload, payload.get("error")
    assert payload.get("ok"), payload
    print("Render to Texture tree drag/drop, detach and UV compatibility checks passed.")
