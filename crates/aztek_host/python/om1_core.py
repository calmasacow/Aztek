# Python API 1.0: core file-name values, written for 1.0.
#
# MFileObject holds a name as written, as variables expand it, and as the workspace resolves it. The path list is the
# reference's: components separated by ":", with a Windows drive letter kept as part of its component. Nothing here
# comes from the 2.0 value module.

import os as _os


def _slashed(path):
    return str(path).replace("\\", "/")


def _base_of(path):
    return path.rsplit("/", 1)[-1] if path else ""


def _dir_of(path):
    if not path:
        return ""
    cut = path.rfind("/")
    return path[: cut + 1] if cut >= 0 else ""


def _split_paths(path):
    """The reference's path list: ":" separates components, but a drive's "C:" stays with its path."""
    parts = path.split(":")
    out = []
    i = 0
    while i < len(parts):
        if len(parts[i]) == 1 and parts[i].isalpha() and i + 1 < len(parts):
            out.append(parts[i] + ":" + parts[i + 1])
            i += 2
        else:
            out.append(parts[i])
            i += 1
    return out


class MFileObject:
    """A file name as the reference holds one: raw, expanded, and resolved."""

    kNone = 1
    kExact = 2
    kDirMap = 4
    kReferenceMappings = 8
    kRelative = 16
    kBaseName = 32
    kInputFile = 54
    kInputReference = 62
    kStrict = 6

    def __init__(self, src=None):
        self._path = ""
        self._name = ""
        self._resolved = ""
        self._method = self.kNone
        if isinstance(src, MFileObject):
            self._path, self._name, self._resolved, self._method = src._path, src._name, src._resolved, src._method

    def _join(self, path, name):
        if not path:
            return name
        return path + name if path.endswith("/") else path + "/" + name

    def _expanded(self, value):
        return _os.path.expandvars(value)

    def _project_path(self, path):
        try:
            import aztek.cmds as cmds

            return cmds.workspace(expandName=path)
        except Exception:
            return _os.path.abspath(path)

    def setRawName(self, name):
        self._name = _slashed(name)
        self._resolved = ""
        return self

    def setRawPath(self, path):
        p = _slashed(path)
        if p and not p.endswith("/"):
            p += "/"
        self._path = p
        self._resolved = ""
        return self

    def setRawFullName(self, fullName):
        p = _slashed(fullName)
        cut = p.rfind("/")
        if cut >= 0:
            self._path = p[: cut + 1]
            self._name = p[cut + 1 :]
        else:
            self._path = ""
            self._name = p
        self._resolved = ""
        return self

    def setRawURI(self, uri):
        u = str(uri)
        return self.setRawFullName(u[7:] if u.startswith("file://") else u)

    def overrideResolvedFullName(self, fullName, reresolveType=False):
        self._resolved = _slashed(fullName)
        return self

    def rawName(self):
        return self._name

    def rawPath(self):
        return self._path

    def rawFullName(self):
        return self._path + self._name

    def rawURI(self):
        return "file://" + self.expandedFullName()

    def expandedPath(self):
        parts = _split_paths(self._path) if self._path else [""]
        return self._expanded(parts[0])

    def expandedFullName(self):
        return self._join(self.expandedPath(), self._name)

    def resolvedFullName(self):
        if self._resolved:
            return self._resolved
        full = self.expandedFullName()
        if not full:
            return ""
        path = full if _os.path.isabs(full) else self._project_path(full)
        if self._method == self.kNone:
            return path
        return path if _os.path.isfile(path) else ""

    def resolvedName(self):
        return _base_of(self.resolvedFullName())

    def resolvedPath(self):
        return _dir_of(self.resolvedFullName())

    def pathCount(self):
        if self._path:
            return len(_split_paths(self._path))
        return 1 if self._name else 0

    def ithPath(self, index):
        parts = _split_paths(self._path) if self._path else [""]
        return self._expanded(parts[index]) if 0 <= index < len(parts) else ""

    def ithFullName(self, index):
        return self._join(self.ithPath(index), self._name)

    def exists(self, index=None):
        if index is None:
            return _os.path.isfile(self.resolvedFullName())
        return _os.path.isfile(self.ithFullName(index))

    def isSet(self):
        return bool(self._path or self._name)

    def setResolveMethod(self, method):
        self._method = int(method)
        return self

    def resolveMethod(self):
        return self._method

    def setName(self, fileName):
        return self.setRawName(fileName)

    def setFullName(self, fileName):
        return self.setRawFullName(fileName)

    def name(self):
        return self.resolvedName()

    def path(self):
        return self.expandedPath()

    def fullName(self):
        return self.expandedFullName()

    @staticmethod
    def isAbsolutePath(fileName):
        p = _slashed(fileName)
        return p.startswith("/") or (len(p) > 2 and p[0].isalpha() and p[1] == ":" and p[2] == "/") or p.startswith("//")

    @staticmethod
    def getResolvedFullName(rawFullName):
        f = MFileObject()
        f.setRawFullName(rawFullName)
        return f.resolvedFullName()

    def copy(self, src):
        self._path, self._name, self._resolved, self._method = src._path, src._name, src._resolved, src._method
        return self

    def __repr__(self):
        return "aztek.OpenAztek.MFileObject(%r)" % (self.rawFullName(),)
