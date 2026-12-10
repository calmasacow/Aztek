//! The Python API 1.0 MFileIO: the scene name and type, reading and writing, references, and the state a file
//! operation leaves behind.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

#[test]
fn python_api_mfileio() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import os, tempfile
cmds.newScene()
# Paths as the reference gives them back on every system: with forward slashes.
d = tempfile.mkdtemp().replace("\\", "/")
a = d + "/one.ma"
b = d + "/two.ma"
print(om.MFileIO.kLoadDefault == 0, om.MFileIO.kLoadAllReferences, om.MFileIO.kLoadNoReferences)
print(om.MFileIO.kRemoveNamespaceIfEmpty, om.MFileIO.kMergeNamespaceWithRootNamespace, om.MFileIO.kMergeNamespaceWithParentNamespace, om.MFileIO.kForceDeleteNamespaceContent)
print(om.MFileIO.kExportTypeAll, om.MFileIO.kExportTypeSelected, om.MFileIO.kExportTypeAnim, om.MFileIO.kExportTypeAnimFromReference, om.MFileIO.kExportTypeAsReference, om.MFileIO.kExportTypeEdits, om.MFileIO.kExportTypePrefObjects)
print(om.MFileIO.kVersion2024, om.MFileIO.kVersion2026)
print(om.MFileIO.className(), om.MFileIO.latestMayaFileVersion(), om.MFileIO.currentlyReadingFileVersion(), om.MFileIO.fileCurrentlyLoading() == "")
print(om.MFileIO.isReadingFile(), om.MFileIO.isWritingFile(), om.MFileIO.isOpeningFile(), om.MFileIO.isNewingFile(), om.MFileIO.isSavingReference(), om.MFileIO.isImportingFile(), om.MFileIO.isReferencingFile())
cmds.polyCube(n="box")
print(om.MFileIO.saveAs(a) is None, om.MFileIO.currentFile() == a, om.MFileIO.fileType())
print(om.MFileIO.beforeSaveFilename() == a, om.MFileIO.exportType() == om.MFileIO.kExportTypeAll)
types = om.MStringArray()
print(om.MFileIO.getFileTypes(types) is None, types.length() >= 3, "mayaAscii" in list(types))
files = om.MStringArray()
print(om.MFileIO.getFiles(files) is None, a in list(files))
print(om.MFileIO.exportAll(b) is None, om.MFileIO.currentFile() == a, om.MFileIO.beforeExportFilename() == b, om.MFileIO.exportType() == om.MFileIO.kExportTypeAll)
print(os.path.isfile(b))
print(om.MFileIO.setMustRenameToSave(True) is None, om.MFileIO.mustRenameToSave())
print(om.MFileIO.setMustRenameToSaveMsg("name it first") is None, om.MFileIO.mustRenameToSaveMsg())
print(om.MFileIO.getErrorStatus(), om.MFileIO.setError() is None, om.MFileIO.getErrorStatus(), om.MFileIO.resetError() is None, om.MFileIO.getErrorStatus())
print(om.MFileIO.beforeOpenUserFileTranslator(), om.MFileIO.beforeImportUserFileTranslator(), om.MFileIO.beforeSaveUserFileTranslator(), om.MFileIO.beforeExportUserFileTranslator(), om.MFileIO.beforeReferenceUserFileTranslator())
print(om.MFileIO.newFile(True) is None, om.MFileIO.currentFile().endswith("untitled"))
print(om.MFileIO.open(a, "mayaAscii", True) is None, om.MFileIO.currentFile() == a, om.MFileIO.beforeOpenFilename() == a, cmds.objExists("box"))
print(om.MFileIO.importFile(b, "mayaBinary", False, "copied") is None, om.MFileIO.beforeImportFilename() == b)
print(om.MFileIO.reference(b, False, True, "linked") is None, om.MFileIO.beforeReferenceFilename() == b)
refs = om.MStringArray()
print(om.MFileIO.getReferences(refs) is None, list(refs) == [b])
nodes = om.MStringArray()
print(om.MFileIO.getReferenceNodes(b, nodes, True) is None, nodes.length() >= 2)
sel = om.MSelectionList()
print(om.MFileIO.getReferenceNodes(b, sel) is None, sel.length() >= 2)
made = om.MStringArray(); broken = om.MStringArray()
print(om.MFileIO.getReferenceConnectionsMade(b, made) is None, om.MFileIO.getReferenceConnectionsBroken(b, broken) is None)
selp = om.MPlugArray(); dstp = om.MPlugArray()
print(om.MFileIO.getReferenceConnectionsBroken(b, selp, dstp) is None, selp.length(), dstp.length())
rfn = om.MSelectionList(); rfn.add(cmds.referenceQuery(b, referenceNode=True))
robj = om.MObject(); rfn.getDependNode(0, robj)
print(om.MFileIO.getReferenceFileByNode(robj) == b, om.MFileIO.saveReference(cmds.referenceQuery(b, referenceNode=True)) is None)
rname = cmds.referenceQuery(b, referenceNode=True)
print(om.MFileIO.unloadReferenceByNode(rname) == rname, om.MFileIO.loadReferenceByNode(rname) == rname)
c = d + "/three.ma"
cmds.select("box")
print(om.MFileIO.exportSelected(c, "mayaAscii") is None, os.path.isfile(c), om.MFileIO.exportType() == om.MFileIO.kExportTypeSelected, om.MFileIO.beforeExportFilename() == c)
print(om.MFileIO.exportAnim(c) is None, om.MFileIO.exportType() == om.MFileIO.kExportTypeAnim)
print(om.MFileIO.exportSelectedAnimFromReference(c) is None, om.MFileIO.exportType() == om.MFileIO.kExportTypeAnimFromReference, om.MFileIO.beforeExportFilename() == c)
print(om.MFileIO.unloadReference(b) == b, om.MFileIO.cleanReference(cmds.referenceQuery(b, referenceNode=True)) is None, om.MFileIO.loadReference(b) == b)
try:
    om.MFileIO.removeReference(b, om.MFileIO.kForceDeleteNamespaceContent)
    print("no failure")
except RuntimeError:
    print("force delete refused")
try:
    om.MFileIO.saveAs("")
    print("no failure")
except RuntimeError:
    print("empty save refused")
try:
    om.MFileIO.open(b, "mayaAscii", False, 99)
    print("no failure")
except RuntimeError:
    print("bad ref mode refused")
print(om.MFileIO.removeReference(b) is None)
refs2 = om.MStringArray()
om.MFileIO.getReferences(refs2)
print(refs2.length())
print(getattr(om.MFileIO, "import")(c, "mayaAscii") is None, om.MFileIO.beforeImportFilename() == c)
print(om.MFileIO.metadata() is None, om.MFileIO.setMetadata("payload") is None, om.MFileIO.metadata() == "payload", om.MFileIO.deleteMetadata() is None, om.MFileIO.metadata() is None)
print(om.MFileIO(b) is not None, om.MFileIO.currentFile() == b)
"#,
        &[
            "True 1 2",
            "0 1 2 3",
            "0 1 2 3 4 5 6",
            "29 31",
            "MFileIO 2026 0 True",
            "False False False False False False False",
            "True True mayaAscii",
            "True True",
            "True True True",
            "True True",
            "True True True True",
            "True",
            "True True",
            "True name it first",
            "False True True True False",
            "None None None None None",
            "True True",
            "True True True True",
            "True True",
            "True True",
            "True True",
            "True True",
            "True True",
            "True True",
            "True 0 0",
            "True True",
            "True True",
            "True True True True",
            "True True",
            "True True True",
            "True True True",
            "force delete refused",
            "empty save refused",
            "bad ref mode refused",
            "True",
            "0",
            "True True",
            "True True True True True",
            "True True",
        ],
    );
}
