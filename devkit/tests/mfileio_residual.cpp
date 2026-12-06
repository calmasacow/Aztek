// MFileIO: callbacks, error state, export kind, reference accessors and file metadata.

#include <maya/MFileIO.h>
#include <cassert>
#include <cstring>

int main() {
    assert(std::strcmp(MFileIO::className(), "MFileIO") == 0);

    assert(MFileIO::setMustRenameToSaveMsg(MString("rename first")) == MS::kSuccess);
    MStatus status = MS::kFailure;
    assert(MFileIO::mustRenameToSaveMsg(&status) == "rename first");
    assert(status == MS::kSuccess);

    assert(!MFileIO::getErrorStatus(&status));
    assert(status == MS::kSuccess);
    assert(MFileIO::setError() == MS::kSuccess);
    assert(MFileIO::getErrorStatus(&status));
    assert(MFileIO::resetError() == MS::kSuccess);
    assert(!MFileIO::getErrorStatus(&status));

    status = MS::kFailure;
    assert(MFileIO::beforeOpenUserFileTranslator(&status) == 0);
    assert(status == MS::kSuccess);
    status = MS::kFailure;
    assert(MFileIO::beforeImportUserFileTranslator(&status) == 0);
    assert(status == MS::kSuccess);
    status = MS::kFailure;
    assert(MFileIO::beforeSaveUserFileTranslator(&status) == 0);
    assert(status == MS::kSuccess);
    status = MS::kFailure;
    assert(MFileIO::beforeExportUserFileTranslator(&status) == 0);
    assert(status == MS::kSuccess);
    status = MS::kFailure;
    assert(MFileIO::beforeReferenceUserFileTranslator(&status) == 0);
    assert(status == MS::kSuccess);

    MFileIO::open(MString("missing-open.ma"), "mayaAscii");
    assert(MFileIO::beforeOpenFilename(&status) == "missing-open.ma");
    assert(status == MS::kSuccess);

    MFileIO::importFile(MString("missing-import.ma"), "mayaAscii");
    assert(MFileIO::beforeImportFilename(&status) == "missing-import.ma");
    assert(status == MS::kSuccess);

    MFileIO::saveAs(MString("missing-save.ma"), "mayaAscii");
    assert(MFileIO::beforeSaveFilename(&status) == "missing-save.ma");
    assert(status == MS::kSuccess);

    MFileIO::exportAnim(MString("missing-export.ma"), "mayaAscii");
    assert(MFileIO::beforeExportFilename(&status) == "missing-export.ma");
    assert(status == MS::kSuccess);
    assert(MFileIO::exportType(&status) == MFileIO::kExportTypeAnim);
    assert(status == MS::kSuccess);

    MFileIO::reference(MString("missing-reference.ma"));
    assert(MFileIO::beforeReferenceFilename(&status) == "missing-reference.ma");
    assert(status == MS::kSuccess);

    assert(MFileIO::latestMayaFileVersion() == 2026);
    assert(MFileIO::currentlyReadingFileVersion() == 0);
    assert(MFileIO::fileCurrentlyLoading().length() == 0);

    status = MS::kFailure;
    assert(MFileIO::metadata(&status) == 0);
    assert(status == MS::kSuccess);
    assert(MFileIO::deleteMetadata() == MS::kSuccess);
    return 0;
}
