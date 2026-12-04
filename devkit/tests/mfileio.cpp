#include <maya/MFileIO.h>
#include <maya/MFnPlugin.h>
#include <maya/MPxCommand.h>

class FileIOProbe : public MPxCommand {
public:
    static void* creator() { return new FileIOProbe; }

    MStatus doIt(const MArgList& args) override {
        MStatus status;
        const MString path = args.asString(0, &status);
        if (!status) return status;
        const MString exportPath = args.asString(1, &status);
        if (!status) return status;
        if (MFileIO::isReadingFile() || MFileIO::isWritingFile()) return MS::kFailure;
        if (MFileIO::newFile() != MS::kFailure) return MS::kFailure;
        if (!MFileIO::saveAs(path, "mayaAscii", true)) return MS::kFailure;
        if (MFileIO::currentFile() != path || MFileIO::fileType() != "mayaAscii") return MS::kFailure;
        if (MFileIO::saveAs(path + "/missing.mb", "mayaBinary", true)) return MS::kFailure;
        if (MFileIO::currentFile() != path || MFileIO::fileType() != "mayaAscii") return MS::kFailure;
        MStringArray types;
        if (!MFileIO::getFileTypes(types) || types.length() < 2) return MS::kFailure;
        if (!MFileIO::exportAll(exportPath, "mayaBinary")) return MS::kFailure;
        if (MFileIO::currentFile() != path || MFileIO::fileType() != "mayaAscii") return MS::kFailure;
        if (!MFileIO::newFile(true)) return MS::kFailure;
        const MString untitled = MFileIO::currentFile();
        if (untitled.substring(untitled.length() - 8, untitled.length() - 1) != "untitled") return MS::kFailure;
        if (!MFileIO::open(path, "mayaAscii", true)) return MS::kFailure;
        if (MFileIO::currentFile() != path) return MS::kFailure;
        if (!MFileIO::importFile(exportPath, "mayaBinary", false, "copied")) return MS::kFailure;
        if (!MFileIO::reference(exportPath, false, true, "linked")) return MS::kFailure;
        MStringArray references;
        if (!MFileIO::getReferences(references) || references.length() != 1 || references[0] != exportPath) return MS::kFailure;
        MSelectionList nodes;
        if (!MFileIO::getReferenceNodes(exportPath, nodes) || nodes.length() < 2) return MS::kFailure;
        if (!MFileIO::removeReference(exportPath)) return MS::kFailure;
        if (!MFileIO::getReferences(references) || references.length() != 0) return MS::kFailure;
        if (MFileIO::isReadingFile() || MFileIO::isWritingFile()) return MS::kFailure;
        setResult(MFileIO::currentFile());
        return MS::kSuccess;
    }
};

MStatus initializePlugin(MObject object) {
    return MFnPlugin(object).registerCommand("azFileIOProbe", FileIOProbe::creator);
}

MStatus uninitializePlugin(MObject object) {
    return MFnPlugin(object).deregisterCommand("azFileIOProbe");
}
