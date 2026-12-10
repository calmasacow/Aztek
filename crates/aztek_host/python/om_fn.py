# aztek.api.OpenAztek, function sets: nodes, transforms, meshes, curves, sets, attributes, data, components.
import _aztek_main as _main
import array as _array
import math as _math


class _CInt(int):
    """A number that can also be called: the reference has some of these as properties, scripts write them as methods too."""

    def __call__(self):
        return int(self)


class _CBool(int):
    def __call__(self):
        return bool(self)

    def __bool__(self):
        return int(self) != 0

    def __repr__(self):
        return repr(bool(int(self)))

    __str__ = __repr__


class _CStr(str):
    def __call__(self):
        return str(self)


class _CBox(MBoundingBox):
    def __call__(self):
        return self


# ---------------------------------------------------------------------------------------------------------------------
# Mesh data

# Point edits held back so that a loop of setPoint or setPosition makes one edit: {shape: {index: (x, y, z)}}.
_pending_points = {}
_mesh_cache = {}


def _flush_points():
    # A compute can't write: what's held waits for the thread that holds the host.
    if not _pending_points or getattr(_compute_local, "ctx", None) is not None:
        return
    work = dict(_pending_points)
    _pending_points.clear()
    for shape, moves in work.items():
        if not _api("node.exists", id=shape):
            continue
        p = _numbers("d", _az.mesh_arrays(shape)["points"])
        for i, v in moves.items():
            p[i * 3], p[i * 3 + 1], p[i * 3 + 2] = v
        _write_points(shape, p)


_main._before_call[:] = [_flush_points]


def _write_points(shape, flat):
    name = _api("node.info", id=shape)["path"]
    pts = [list(flat[i : i + 3]) for i in range(0, len(flat), 3)]
    _json_ok = _az.call("setMeshPoints", _json.dumps([name]), _json.dumps({"points": pts}))
    r = _json.loads(_json_ok)
    if isinstance(r, dict) and "__error__" in r:
        raise RuntimeError(r["__error__"])


def _numbers(code, raw):
    """An array the host sent as bytes (or, from older callers, a list)."""
    if isinstance(raw, (bytes, bytearray)):
        a = _array.array(code)
        a.frombytes(raw)
        return a
    return raw


class _MeshData:
    """A mesh's arrays at one scene version, with the adjacency worked out when first asked for."""

    def __init__(self, d):
        self.shape = d["shape"]
        self.points = _numbers("d", d["points"])
        self.counts = _numbers("q", d["counts"])
        self.connects = _numbers("q", d["connects"])
        self.corner_edges = _numbers("q", d["corner_edges"])
        self.edges = _numbers("q", d["edges"])
        self.corner_normals = _numbers("d", d["corner_normals"])
        self.point_normals = _numbers("d", d["point_normals"])
        self.has_uvs = d["has_uvs"]
        self.corner_maps = _numbers("q", d["corner_maps"])
        self.map_uvs = _numbers("d", d["map_uvs"])
        self.num_vertices = len(self.points) // 3
        self.num_edges = len(self.edges) // 2
        self.num_faces = len(self.counts)
        self.num_corners = len(self.connects)
        self.num_uvs = len(self.map_uvs) // 2 if self.has_uvs else 0
        self.offsets = [0] * (self.num_faces + 1)
        for i, c in enumerate(self.counts):
            self.offsets[i + 1] = self.offsets[i] + c
        self.point_at = {v: i for i, v in enumerate(d["point_ids"])} if d["point_ids"] else None
        self.edge_at = {v: i for i, v in enumerate(d["edge_ids"])} if d["edge_ids"] else None
        self.face_at = {v: i for i, v in enumerate(d["face_ids"])} if d["face_ids"] else None
        self._world = None
        self._vf = None
        self._ve = None
        self._ef = None
        self._nid = None
        self._tangents = {}
        self._tid = {}
        self._colors = {}

    def compact(self, fn, ids):
        at = {MFn.kMeshVertComponent: self.point_at, MFn.kMeshEdgeComponent: self.edge_at, MFn.kMeshPolygonComponent: self.face_at}.get(fn)
        return [at[i] for i in ids if i in at] if at else list(ids)

    def world(self):
        if self._world is None:
            self._world = MMatrix(_api("dag.matrices", id=self.shape)["world"])
        return self._world

    def point(self, i, space=MSpace.kObject):
        if not 0 <= i < self.num_vertices:
            _fail(message="Vertex index out of range")
        p = MPoint(self.points[i * 3], self.points[i * 3 + 1], self.points[i * 3 + 2])
        return p * self.world() if space == MSpace.kWorld else p

    def to_object(self, p, space):
        return MPoint(p) * self.world().inverse() if space == MSpace.kWorld else MPoint(p)

    def dir_out(self, x, y, z, space):
        v = MVector(x, y, z)
        if space == MSpace.kWorld:
            v = v.transformAsNormal(self.world()).normal()
        return v

    def face(self, f):
        if not 0 <= f < self.num_faces:
            _fail(message="Polygon index out of range")
        return self.offsets[f], self.offsets[f + 1]

    def face_vertices(self, f):
        a, b = self.face(f)
        return list(self.connects[a:b])

    def face_edges(self, f):
        a, b = self.face(f)
        return list(self.corner_edges[a:b])

    def edge_ends(self, e):
        if not 0 <= e < self.num_edges:
            _fail(message="Edge index out of range")
        return self.edges[e * 2], self.edges[e * 2 + 1]

    def vertex_faces(self):
        if self._vf is None:
            vf = [[] for _ in range(self.num_vertices)]
            for f in range(self.num_faces):
                for v in self.face_vertices(f):
                    vf[v].append(f)
            self._vf = vf
        return self._vf

    def vertex_edges(self):
        if self._ve is None:
            ve = [[] for _ in range(self.num_vertices)]
            for e in range(self.num_edges):
                ve[self.edges[e * 2]].append(e)
                ve[self.edges[e * 2 + 1]].append(e)
            self._ve = ve
        return self._ve

    def edge_faces(self):
        if self._ef is None:
            ef = [[] for _ in range(self.num_edges)]
            for f in range(self.num_faces):
                for e in self.face_edges(f):
                    ef[e].append(f)
            self._ef = ef
        return self._ef

    def corner(self, f, v):
        a, b = self.face(f)
        for c in range(a, b):
            if self.connects[c] == v:
                return c
        _fail(message="Vertex is not on that polygon")

    def corner_normal(self, c, space=MSpace.kObject):
        n = self.corner_normals
        return self.dir_out(n[c * 3], n[c * 3 + 1], n[c * 3 + 2], space)

    def vertex_normal(self, v, space=MSpace.kObject):
        if not 0 <= v < self.num_vertices:
            _fail(message="Vertex index out of range")
        n = self.point_normals
        return self.dir_out(n[v * 3], n[v * 3 + 1], n[v * 3 + 2], space)

    def face_normal(self, f, space=MSpace.kObject):
        nx = ny = nz = 0.0
        vs = self.face_vertices(f)
        p = self.points
        for i, a in enumerate(vs):
            b = vs[(i + 1) % len(vs)]
            ax, ay, az, bx, by, bz = p[a * 3], p[a * 3 + 1], p[a * 3 + 2], p[b * 3], p[b * 3 + 1], p[b * 3 + 2]
            nx += ay * bz - az * by
            ny += az * bx - ax * bz
            nz += ax * by - ay * bx
        return self.dir_out(*MVector(nx, ny, nz).normal(), space)

    def face_center(self, f, space=MSpace.kObject):
        vs = self.face_vertices(f)
        x = y = z = 0.0
        for v in vs:
            x += self.points[v * 3]
            y += self.points[v * 3 + 1]
            z += self.points[v * 3 + 2]
        c = MPoint(x / len(vs), y / len(vs), z / len(vs))
        return c * self.world() if space == MSpace.kWorld else c

    def face_area(self, f, space=MSpace.kObject):
        vs = [self.point(v, space) for v in self.face_vertices(f)]
        total = MVector()
        for i in range(1, len(vs) - 1):
            total = total + ((vs[i] - vs[0]) ^ (vs[i + 1] - vs[0]))
        return total.length() * 0.5

    def normal_ids(self):
        """Per corner its normal's id, and the normals: corners of a point sharing a normal share an id."""
        if self._nid is None:
            ids = [0] * self.num_corners
            normals = []
            seen = {}
            n = self.corner_normals
            for c in range(self.num_corners):
                key = (self.connects[c], round(n[c * 3], 5), round(n[c * 3 + 1], 5), round(n[c * 3 + 2], 5))
                i = seen.get(key)
                if i is None:
                    i = seen[key] = len(normals)
                    normals.append((n[c * 3], n[c * 3 + 1], n[c * 3 + 2]))
                ids[c] = i
            self._nid = (ids, normals)
        return self._nid

    def uv_of_corner(self, c):
        m = self.corner_maps[c]
        return self.map_uvs[m * 2], self.map_uvs[m * 2 + 1]

    def uv_set(self):
        return (_cmds.polyUVSet(self.shape, q=True, currentUVSet=True) or ["map1"])[0]

    def tangents(self, uv_set=None):
        """Four numbers per corner: the tangent xyz and the bitangent sign, for one UV set."""
        name = uv_set or self.uv_set()
        if name not in self._tangents:
            try:
                self._tangents[name] = _api("mesh.tangents", id=self.shape, set=name)["tangents"]
            except RuntimeError:
                self._tangents[name] = []
        return self._tangents[name]

    def tangent_at(self, c, uv_set=None):
        t = self.tangents(uv_set)
        if not t:
            return None
        return t[c * 4], t[c * 4 + 1], t[c * 4 + 2], t[c * 4 + 3]

    def tangent_ids(self, uv_set=None):
        """Per corner the id of its tangent: corners of a point with the same tangent share one."""
        name = uv_set or self.uv_set()
        if name not in self._tid:
            t = self.tangents(name)
            ids = [-1] * self.num_corners
            seen = {}
            if t:
                for c in range(self.num_corners):
                    key = (self.connects[c], round(t[c * 4], 5), round(t[c * 4 + 1], 5), round(t[c * 4 + 2], 5), round(t[c * 4 + 3], 5))
                    i = seen.get(key)
                    if i is None:
                        i = seen[key] = len(seen)
                    ids[c] = i
            self._tid[name] = ids
        return self._tid[name]

    def colors(self, color_set=None):
        """A colour set's names, current name, and four numbers per corner in face order."""
        key = color_set or ""
        if key not in self._colors:
            self._colors[key] = _api("mesh.colors", id=self.shape, set=color_set or "")
        return self._colors[key]

    def color_at(self, c, color_set=None):
        d = self.colors(color_set)
        v = d["values"]
        if not v:
            return None
        return v[c * 4], v[c * 4 + 1], v[c * 4 + 2], v[c * 4 + 3]


def _mesh_data(shape):
    v = _az.scene_version()
    e = _mesh_cache.get(shape)
    if e is not None and e[0] == v:
        return e[1]
    if _pending_points:
        _flush_points()
        v = _az.scene_version()
    m = _MeshData(_az.mesh_arrays(shape))
    _mesh_cache[shape] = (v, m)
    if len(_mesh_cache) > 16:
        for k in list(_mesh_cache):
            if k != shape:
                del _mesh_cache[k]
    return m


# ---------------------------------------------------------------------------------------------------------------------
# Base and dependency nodes


class MFnBase:
    def __init__(self, obj=None):
        self._obj = MObject()
        self._path = None
        if obj is not None:
            self.setObject(obj)

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            self._path = MDagPath(obj)
            obj = obj.node()
        if not isinstance(obj, MObject):
            _fail()
        self._check(obj)
        self._obj = MObject(obj)
        return self

    def _check(self, obj):
        pass

    def object(self):
        return MObject(self._obj)

    def type(self):
        return self._obj.apiType()

    def hasObj(self, obj):
        return True

    @classmethod
    def className(cls):
        return cls.__name__

    def _id(self):
        return _check_node(self._obj)

    def _nm(self):
        return _api("node.info", id=self._id())["path"]


class MFnDependencyNode(MFnBase):
    kLocalDynamicAttr = 0
    kNormalAttr = 1
    kExtensionAttr = 2
    kInvalidAttr = 3
    kTimerOff = 0
    kTimerOn = 1

    def _check(self, obj):
        if obj._kind != "node":
            _fail()

    def create(self, type_name, name=None):
        if isinstance(type_name, MTypeId):
            type_name = _node_type_of_id(type_name)
        kw = {"skipSelect": True}
        if name:
            kw["name"] = name
        self._obj = _node_object(_node_id_named(_cmds.createNode(type_name, **kw)))
        return self.object()

    def name(self):
        return _api("node.info", id=self._id())["name"]

    def absoluteName(self):
        return ":" + self.name()

    def setName(self, name, createNamespace=False):
        return _cmds.rename(self._nm(), name)

    @property
    def typeName(self):
        return _CStr(_api("node.info", id=self._id())["type"])

    @property
    def typeId(self):
        return _type_id_of(_api("node.info", id=self._id())["type"])

    @property
    def namespace(self):
        n = self.name()
        return n.rsplit(":", 1)[0] if ":" in n else ""

    @property
    def pluginName(self):
        return _api("node.info", id=self._id())["owner"]

    @property
    def isDefaultNode(self):
        return _CBool(False)

    @property
    def isFromReferencedFile(self):
        return _CBool(False)

    @property
    def isLocked(self):
        return _CBool(_api("node.info", id=self._id())["locked"])

    @property
    def isShared(self):
        return _CBool(False)

    def userNode(self):
        return _plugin_instance(self._id())

    def _attrs(self):
        return _api("node.attrs", id=self._id())

    def attributeCount(self):
        return len(self._attrs())

    def attribute(self, a):
        attrs = self._attrs()
        if isinstance(a, int):
            if not 0 <= a < len(attrs):
                raise IndexError("MFnDependencyNode attribute index out of range")
            return _attr_object(self._id(), attrs[a]["long"], attrs[a]["type"])
        for d in attrs:
            if a in (d["long"], d["short"]):
                return _attr_object(self._id(), d["long"], d["type"])
            if a in d["children"] or a in d["childShort"]:
                i = d["children"].index(a) if a in d["children"] else d["childShort"].index(a)
                return _attr_object(self._id(), d["children"][i], "float")
        # An array of compounds (a ramp's, a plug-in's): held as its children, group.child.
        for d in attrs:
            for key in ("long", "short"):
                head, dot, _ = d[key].partition(".")
                if dot and head == a:
                    return _attr_object(self._id(), d["long"].partition(".")[0], "compound")
        _fail(message="Cannot find attribute named '%s'" % (a,))

    def hasAttribute(self, name):
        try:
            _api("plug.info", name=self._nm() + "." + name)
            return True
        except RuntimeError:
            return False

    def findPlug(self, attr, wantNetworked=False):
        name = _attr_name(attr)
        if name is None:
            _fail()
        p = MPlug._of(self._id(), name)
        p._info()
        return p

    def findAlias(self, alias):
        return self.attribute(alias)

    def addAttribute(self, attr):
        spec = attr._attr
        if not isinstance(spec, dict):
            _fail()
        _add_dynamic(self._nm(), spec)
        return self

    def removeAttribute(self, attr):
        n = _attr_name(attr)
        if n is None:
            _fail()
        spec = attr._attr if isinstance(attr._attr, dict) else None
        names = [k["name"] for k in spec.get("children", [])] if spec and spec["type"] != "vec3" else []
        for x in names + [n]:
            _cmds.deleteAttr(self._nm() + "." + x)
        return self

    def getConnections(self):
        id = self._id()
        out = MPlugArray()
        seen = set()
        name = self._nm()
        for s, d in _api("node.connections", id=id):
            for side in (s, d):
                if side.split(".", 1)[0] == name and side not in seen:
                    seen.add(side)
                    out.append(MPlug._named(side))
        return out

    def getAffectedAttributes(self, attr):
        return MObjectArray()


_ATTR_TYPE_FLAGS = {
    "float": {"attributeType": "double"},
    "int": {"attributeType": "long"},
    "bool": {"attributeType": "bool"},
    "enum": {"attributeType": "enum"},
    "vec3": {"attributeType": "double3"},
    "matrix": {"attributeType": "matrix"},
    "string": {"dataType": "string"},
}


def _add_dynamic(node, spec, parent=None):
    t = spec["type"]
    if t == "compound":
        _cmds.addAttr(node, longName=spec["name"], shortName=spec["short"] or spec["name"], attributeType="compound", multi=bool(spec.get("array")))
        for k in spec["children"]:
            _add_dynamic(node, k, spec["name"])
        return
    if t not in _ATTR_TYPE_FLAGS:
        _fail(status="kNotImplemented", message="Attributes of type %s can't be added to a node" % (t,))
    kw = dict(_ATTR_TYPE_FLAGS[t])
    kw["longName"] = spec["name"]
    if spec["short"]:
        kw["shortName"] = spec["short"]
    if parent:
        kw["parent"] = parent
    if spec.get("keyable"):
        kw["keyable"] = True
    if spec.get("hidden"):
        kw["hidden"] = True
    if spec.get("array"):
        kw["multi"] = True
    if spec.get("nice"):
        kw["niceName"] = spec["nice"]
    if spec.get("categories"):
        kw["category"] = list(spec["categories"])
    if spec.get("default") is not None and t in ("float", "int", "bool", "enum"):
        kw["defaultValue"] = spec["default"]
    for k, f in (("min", "minValue"), ("max", "maxValue"), ("softMin", "softMinValue"), ("softMax", "softMaxValue")):
        if spec.get(k) is not None:
            kw[f] = spec[k]
    if t == "enum":
        kw["enumName"] = ":".join(spec.get("enum") or ["none"])
    if t == "vec3" and spec.get("color"):
        kw["usedAsColor"] = True
    _cmds.addAttr(node, **kw)
    if t == "vec3":
        for i, axis in enumerate("XYZ"):
            kids = spec.get("children") or []
            long = kids[i]["name"] if kids else spec["name"] + axis
            short = kids[i]["short"] if kids else spec["short"] + axis.lower()
            if not _node_has_attr(node, long):
                _cmds.addAttr(node, longName=long, shortName=short, attributeType="double", parent=spec["name"])


def _node_has_attr(node, attr):
    try:
        _api("plug.info", name=node + "." + attr)
        return True
    except RuntimeError:
        return False


def _make_dag(type_name, name, parent):
    """A DAG node as the reference's API makes one: a shape with no parent gets a transform, and that is what comes back."""
    kw = {"skipSelect": True}
    if name:
        kw["name"] = name
    if parent:
        kw["parent"] = _api("node.info", id=parent)["path"]
    id = _node_id_named(_cmds.createNode(type_name, **kw))
    info = _api("node.info", id=id)
    if "shape" in info["chain"] and not parent:
        return info["parent"]
    return id


class MEvaluationNodeIterator:
    """Walks the dirty plugs of an evaluation node. The host evaluates its dependency graph directly, so there is
    nothing to walk and every iterator starts finished."""

    def __init__(self, node=None, status=None):
        self._node = node._node if isinstance(node, MEvaluationNodeIterator) else node

    def plug(self):
        return MPlug()

    def isDone(self):
        return True

    def next(self):
        return None

    def reset(self):
        return None

    @staticmethod
    def className():
        return "MEvaluationNodeIterator"


class MEvaluationNode:
    """One node of an evaluation graph. The host has no separate evaluation graph, so a node is an empty placeholder:
    counts are zero, relations come back empty and the queries answer false."""

    __slots__ = ("_source",)

    def __init__(self, src=None):
        self._source = src if isinstance(src, MEvaluationNode) else None

    def parentCount(self):
        return 0

    def childCount(self):
        return 0

    def parent(self, index):
        return MEvaluationNode()

    def child(self, index):
        return MEvaluationNode()

    def iterator(self, status=None):
        return MEvaluationNodeIterator(self)

    def dirtyPlugExists(self, attribute, status=None):
        return False

    def dirtyPlug(self, attribute, status=None):
        return MPlug()

    def dependencyNode(self, status=None):
        return MObject()

    def datablock(self, status=None):
        return MDataBlock({}, {}, {}, MTime())

    def connect(self, child, status=None):
        return None

    def skipEvaluation(self, attribute, allowSingleDownstreamDependency=False, status=None):
        return None

    def skippingEvaluation(self, attribute, status=None):
        return False

    @staticmethod
    def className():
        return "MEvaluationNode"


def _copy_object(dst, src):
    """Puts what one MObject names into another, as an out argument is filled."""
    if dst is None or src is None:
        return
    for slot in ("_kind", "_id", "_attr", "_comp", "_data", "_fn", "_source"):
        setattr(dst, slot, getattr(src, slot, None))


class MFnExpression(MFnDependencyNode):
    """The expression node's function set. The node keeps its source, the object bare attribute names belong to and
    its unit conversion mode; the host's expression evaluator does the rest."""

    kAll = 0
    kNone = 1
    kAngularOnly = 2

    def _check(self, obj):
        super()._check(obj)
        if obj._kind == "node" and obj.apiType() != MFn.kExpression:
            _fail(message="Object is incompatible with this method")

    def _object_name(self, obj):
        if obj is None or not isinstance(obj, MObject) or obj.isNull():
            return ""
        return _api("node.info", id=_check_node(obj))["path"]

    def create(self, expression, object=None, status=None):
        kw = {"s": str(expression)}
        name = self._object_name(object)
        if name:
            kw["o"] = name
        made = _cmds.expression(**kw)
        self._obj = _node_object(_node_id_named(made))
        return MObject(self._obj)

    def expression(self, status=None):
        return _cmds.expression(self._nm(), q=True)

    def setExpression(self, expression, status=None):
        _cmds.expression(self._nm(), e=True, s=str(expression))
        return None

    def getExpression(self, expression, status=None):
        text = self.expression()
        if expression is not None:
            if hasattr(expression, "set"):
                expression.set(text)
            elif isinstance(expression, list):
                expression[:] = [text]
        return None

    def getDefaultObject(self, object, status=None):
        name = _cmds.expression(self._nm(), q=True, object=True)
        if name:
            try:
                _copy_object(object, _node_object(_node_id_named(name)))
            except RuntimeError:
                pass
        return None

    def setDefaultObject(self, object, status=None):
        if object is None or not isinstance(object, MObject) or object.isNull():
            _fail(status="kInvalidParameter", message="Unexpected Internal Failure")
        _cmds.expression(self._nm(), e=True, o=self._object_name(object))
        return None

    def isAnimated(self, status=None):
        return bool(_cmds.expression(self._nm(), q=True, animated=True))

    def setAnimated(self, value=False, status=None):
        _cmds.expression(self._nm(), e=True, animated=1 if value else 0)
        return None

    def evaluate(self, result, status=None):
        values = _cmds.getAttr(self._nm() + ".output")
        if not isinstance(values, (list, tuple)):
            values = [values]
        numbers = [float(v) for v in values]
        if result is not None:
            if hasattr(result, "setLength"):
                result.setLength(len(numbers))
                for i, v in enumerate(numbers):
                    result.set(v, i)
            elif isinstance(result, list):
                result[:] = numbers
        return None

    _UNIT_NAMES = ("all", "none", "angularOnly")

    def unitConversion(self, status=None):
        name = _cmds.expression(self._nm(), q=True, unitConversion=True)
        try:
            return self._UNIT_NAMES.index(name)
        except ValueError:
            return MFnExpression.kAll

    def setUnitConversion(self, conversion, status=None):
        _cmds.expression(self._nm(), e=True, unitConversion=self._UNIT_NAMES[int(conversion) % 3])
        return None


class MFnDagNode(MFnDependencyNode):
    kNextPos = 0xFF
    kUseDefaultColor = 0
    kUseIndexColor = 1
    kUseRGBColor = 2

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            self._path = MDagPath(obj)
            self._obj = obj.node()
            return self
        return MFnDependencyNode.setObject(self, obj)

    def _check(self, obj):
        # The world is a DAG node too: the parent of every top-level node.
        if obj._kind == "world":
            return
        if obj._kind != "node" or not _api("node.info", id=obj._id) or not _api("node.info", id=obj._id)["dag"]:
            _fail()

    def _is_world(self):
        return self._obj is not None and self._obj._kind == "world"

    def _world_info(self):
        return {"name": "world", "type": "world", "path": "", "full": "", "parent": None, "children": _api("node.roots"), "dag": True, "intermediate": False}

    def name(self):
        return "world" if self._is_world() else MFnDependencyNode.name(self)

    @property
    def typeName(self):
        return _CStr("world") if self._is_world() else MFnDependencyNode.typeName.fget(self)

    def create(self, type_name, name=None, parent=None):
        if isinstance(type_name, MTypeId):
            type_name = _node_type_of_id(type_name)
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _check_node(parent)
        self._obj = _node_object(_make_dag(type_name, name, p))
        self._path = None
        return self.object()

    def _info(self):
        if self._is_world():
            return self._world_info()
        return _api("node.info", id=self._id())

    def getPath(self):
        return MDagPath(self._path) if self._path else MDagPath._of(self._id())

    dagPath = getPath

    def fullPathName(self):
        return self._info()["full"]

    def partialPathName(self):
        return self._info()["path"]

    def parentCount(self):
        return 0 if self._is_world() else 1

    def parent(self, index=0):
        if index != 0 or self._is_world():
            raise IndexError("MFnDagNode parent index out of range")
        p = self._info()["parent"]
        return _node_object(p) if p else _world_object()

    def childCount(self):
        return len(self._info()["children"])

    def child(self, index):
        kids = self._info()["children"]
        if not 0 <= index < len(kids):
            raise IndexError("MFnDagNode child index out of range")
        return _node_object(kids[index])

    def hasChild(self, obj):
        return obj._id in self._info()["children"]

    def hasParent(self, obj):
        return obj._id == self._info()["parent"]

    def isChildOf(self, obj):
        return self.hasParent(obj)

    def isParentOf(self, obj):
        return self.hasChild(obj)

    def addChild(self, obj, index=kNextPos, keepExistingParents=False):
        _cmds.parent(_api("node.info", id=_check_node(obj))["path"], self._nm())
        return self

    def removeChild(self, obj):
        _cmds.parent(_api("node.info", id=_check_node(obj))["path"], world=True)
        return self

    def removeChildAt(self, index):
        kids = self._info()["children"]
        if not 0 <= int(index) < len(kids):
            raise IndexError("MFnDagNode child index out of range")
        _cmds.parent(_api("node.info", id=kids[int(index)])["path"], world=True)
        return self

    def duplicate(self, instance=False, instanceLeaf=False):
        return _node_object(_node_id_named(_cmds.duplicate(self._nm())[0]))

    def instanceCount(self, indirect=False):
        return 1

    def _shapes(self):
        """The shape nodes this node is or carries: itself when it is a shape, else the shapes below it."""
        info = self._info()
        if "shape" in info["chain"]:
            return [self._id()]
        out = []
        for kid in info["children"]:
            child = _api("node.info", id=kid)
            if child and "shape" in child["chain"]:
                out.append(kid)
        return out

    def isInstanced(self, indirect=True):
        for shape in self._shapes():
            path = _api("node.info", id=shape)["path"]
            try:
                around = _cmds.listConnections(path + ".outMesh", source=False, destination=True, shapes=True) or []
            except RuntimeError:
                around = []
            if any(name != path for name in around):
                return True
        return False

    def isInstancedAttribute(self, attr):
        name = _attr_name(attr)
        if name is None:
            _fail()
        if not _node_has_attr(self._nm(), name):
            _fail(message="Cannot find attribute named '%s'" % (name,))
        # Every attribute of a node here is shared by its instances.
        return False

    def setInstanceable(self, how):
        _cmds.instanceable(self._nm(), allow=bool(how))
        return self

    def model(self):
        # The scene has no model node above the DAG, so the call reports the reference's failure for a node outside one.
        _fail(status="kFailure", message="Unexpected Internal Failure")

    def objectColorRGB(self):
        name = self._nm()
        try:
            return _color_attr(_cmds.getAttr(name + ".objectColorRGB"))
        except RuntimeError:
            pass
        parent = self._info().get("parent")
        if parent:
            try:
                return _color_attr(_cmds.getAttr(_api("node.info", id=parent)["path"] + ".objectColorRGB"))
            except RuntimeError:
                pass
        return MColor()

    def getAllPaths(self):
        return MDagPathArray([self.getPath()])

    def dagRoot(self):
        return _node_object(self.getPath()._nodes[0])

    def transformationMatrix(self):
        return MMatrix(_api("dag.matrices", id=self._id())["local"])

    @property
    def boundingBox(self):
        b = _api("dag.bounds", id=self._id())
        return _CBox(MPoint(b[0], b[1], b[2]), MPoint(b[3], b[4], b[5])) if b else _CBox()

    @property
    def isIntermediateObject(self):
        return _CBool(self._info()["intermediate"])

    @isIntermediateObject.setter
    def isIntermediateObject(self, on):
        _cmds.setAttr(self._nm() + ".intermediateObject", bool(on))

    @property
    def inModel(self):
        return _CBool(True)

    @property
    def inUnderWorld(self):
        return _CBool(False)

    @property
    def isInstanceable(self):
        try:
            got = _cmds.instanceable(self._nm(), q=True) or [True]
            return _CBool(bool(got[0]))
        except RuntimeError:
            return _CBool(True)

    # Object colour and drawing overrides. The attribute names are the reference's; the colour itself is an index into
    # the eight user colours, or an RGB value when objectColorType says so. The Python 1.0 names sit on top of these.

    def _attr(self, name):
        return self._nm() + "." + name

    def _get(self, name, default=0):
        try:
            return _cmds.getAttr(self._attr(name))
        except RuntimeError:
            return default

    def _set(self, name, value):
        _cmds.setAttr(self._attr(name), value)

    def objectColorIndex(self):
        return _CInt(self._get("objectColor"))

    @property
    def objectColor(self):
        return _CInt(self.objectColorIndex())

    def setObjectColor(self, color):
        if isinstance(color, MColor):
            _set_vec_attr(self._attr("objectColorRGB"), color)
        else:
            self._set("objectColor", int(color))
        return self

    def objectColorType(self):
        return _CInt(self._get("useObjectColor"))

    def setObjectColorType(self, type):
        self._set("useObjectColor", int(type))
        return self

    def usingObjectColor(self):
        return self.objectColorType() != self.kUseDefaultColor

    def setUseObjectColor(self, useObjectColor):
        return self.setObjectColorType(self.kUseIndexColor if useObjectColor else self.kUseDefaultColor)

    def _colors(self):
        return _api("dag.colors", id=self._id())

    def hiliteColor(self):
        return MColor(*self._colors()["hilite"])

    def usingHiliteColor(self):
        return bool(self._colors()["usingHilite"])

    def dormantColor(self):
        return MColor(*self._colors()["dormant"])

    def activeColor(self):
        return MColor(*self._colors()["active"])

    def _override(self):
        return _api("dag.override", id=self._id())

    def drawOverrideEnabled(self):
        return bool(self._override()["enabled"])

    def drawOverrideIsReference(self):
        o = self._override()
        return bool(o["enabled"] and o["displayType"] == 2)

    def drawOverrideIsTemplate(self):
        o = self._override()
        return bool(o["enabled"] and o["displayType"] == 1)

    def drawOverrideColor(self):
        o = self._override()
        return (True, MColor(*o["color"])) if o["hasColor"] else (False, MColor())

    def getConnectedSetsAndMembers(self, instanceNumber=0, renderableSetsOnly=False):
        got = _api("dag.sets", id=self._id(), instance=int(instanceNumber), renderable=bool(renderableSetsOnly))
        sets = MObjectArray()
        comps = MObjectArray()
        kinds = {"vertex": MFn.kMeshVertComponent, "edge": MFn.kMeshEdgeComponent, "face": MFn.kMeshPolygonComponent, "vtxFace": MFn.kMeshVtxFaceComponent}
        for item in got:
            sets.append(_node_object(item["set"]))
            if item["kind"] is None:
                comps.append(MObject())
            elif item["kind"] in kinds:
                comps.append(_component_object(kinds[item["kind"]], item["ids"]))
            else:
                comps.append(MObject())
        return sets, comps


# ---------------------------------------------------------------------------------------------------------------------
# Transforms


def _vec_attr(name):
    v = _cmds.getAttr(name)
    if isinstance(v, list) and len(v) == 1:
        return list(v[0])
    return list(v)


def _set_vec_attr(name, v):
    _cmds.setAttr(name, float(v[0]), float(v[1]), float(v[2]))


def _shader_colour(fn, attr, index=None):
    """A shader's colour attribute as an MColor; arrays take the element index."""
    name = fn._nm() + "." + attr
    if index is not None:
        name = "%s[%d]" % (name, index)
    got = _cmds.getAttr(name)
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got if isinstance(got, (list, tuple)) else [got, got, got])


def _shader_set_colour(fn, attr, colour, index=None):
    name = fn._nm() + "." + attr
    if index is not None:
        name = "%s[%d]" % (name, index)
    c = MColor(colour)
    _cmds.setAttr(name, c.r, c.g, c.b, type="double3")


def _shader_number(fn, attr):
    return _cmds.getAttr(fn._nm() + "." + attr)


def _shader_set_number(fn, attr, value):
    _cmds.setAttr(fn._nm() + "." + attr, value)


def _shader_flag(fn, attr):
    return bool(_cmds.getAttr(fn._nm() + "." + attr))


class MFnLambertShader(MFnDependencyNode):
    """The lambert material: its colour, transparency, ambient and incandescent colours, refraction and glow."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kLambert):
            _fail(message="The object is not a lambert shader")

    def type(self):
        return MFn.kLambert

    def create(self, UIvisible=True):
        self._obj = _node_object(_node_id_named(_cmds.shadingNode("lambert", asShader=True)))
        return self.object()

    def refractedRayDepthLimit(self, status=None):
        return int(_shader_number(self, "refractionLimit"))

    def setRefractedRayDepthLimit(self, limit):
        _shader_set_number(self, "refractionLimit", int(limit))

    def refractiveIndex(self, status=None):
        return float(_shader_number(self, "refractiveIndex"))

    def setRefractiveIndex(self, index):
        _shader_set_number(self, "refractiveIndex", float(index))

    def rtRefractedColor(self, status=None):
        return _shader_flag(self, "refractions")

    def setRtRefractedColor(self, on):
        _shader_set_number(self, "refractions", bool(on))

    def diffuseCoeff(self, status=None):
        return float(_shader_number(self, "diffuse"))

    def setDiffuseCoeff(self, coefficient):
        _shader_set_number(self, "diffuse", float(coefficient))

    def color(self, status=None):
        return _shader_colour(self, "color")

    def setColor(self, colour):
        _shader_set_colour(self, "color", colour)

    def transparency(self, status=None):
        return _shader_colour(self, "transparency")

    def setTransparency(self, colour):
        _shader_set_colour(self, "transparency", colour)

    def ambientColor(self, status=None):
        return _shader_colour(self, "ambientColor")

    def setAmbientColor(self, colour):
        _shader_set_colour(self, "ambientColor", colour)

    def incandescence(self, status=None):
        return _shader_colour(self, "incandescence")

    def setIncandescence(self, colour):
        _shader_set_colour(self, "incandescence", colour)

    def translucenceCoeff(self, status=None):
        return float(_shader_number(self, "translucence"))

    def setTranslucenceCoeff(self, coefficient):
        _shader_set_number(self, "translucence", float(coefficient))

    def glowIntensity(self, status=None):
        return float(_shader_number(self, "glowIntensity"))

    def setGlowIntensity(self, intensity):
        _shader_set_number(self, "glowIntensity", float(intensity))

    def hideSource(self, status=None):
        return _shader_flag(self, "hideSource")

    def setHideSource(self, on):
        _shader_set_number(self, "hideSource", bool(on))


class MFnReflectShader(MFnLambertShader):
    """A lambert with a highlight and reflections: its specular colour, reflectivity and reflection map."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kReflect):
            _fail(message="The object is not a reflective shader")

    def type(self):
        return MFn.kReflect

    def reflectedRayDepthLimit(self, status=None):
        return int(_shader_number(self, "reflectionLimit"))

    def setReflectedRayDepthLimit(self, limit):
        _shader_set_number(self, "reflectionLimit", int(limit))

    def specularColor(self, status=None):
        return _shader_colour(self, "specularColor")

    def setSpecularColor(self, colour):
        _shader_set_colour(self, "specularColor", colour)

    def reflectivity(self, status=None):
        return float(_shader_number(self, "reflectivity"))

    def setReflectivity(self, value):
        _shader_set_number(self, "reflectivity", float(value))

    def reflectedColor(self, status=None):
        return _shader_colour(self, "reflectedColor")

    def setReflectedColor(self, colour):
        _shader_set_colour(self, "reflectedColor", colour)


class MFnPhongEShader(MFnDependencyNode):
    """The phong E material: its roughness, its highlight size and the colour of its highlight."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kPhongExplorer):
            _fail(message="The object is not a phong E shader")

    def type(self):
        return MFn.kPhongExplorer

    def create(self, UIvisible=True):
        self._obj = _node_object(_node_id_named(_cmds.shadingNode("phongE", asShader=True)))
        return self.object()

    def roughness(self, status=None):
        return float(_shader_number(self, "roughness"))

    def setRoughness(self, value):
        _shader_set_number(self, "roughness", float(value))

    def highlightSize(self, status=None):
        return float(_shader_number(self, "highlightSize"))

    def setHighlightSize(self, value):
        _shader_set_number(self, "highlightSize", float(value))

    def whiteness(self, status=None):
        return _shader_colour(self, "whiteness")

    def setWhiteness(self, colour):
        _shader_set_colour(self, "whiteness", colour)


def _light_shape(name):
    """The shape of a light command's answer, whether it named the shape or its transform."""
    id = _node_id_named(name)
    info = _api("node.info", id=id)
    if "shape" in info["chain"]:
        return id
    return _shape_below(id)


def _light_parent(shape_id, parent, wantTransform):
    """Puts a new light under `parent`, with its transform or with the shape alone."""
    if parent is None or parent.isNull():
        return
    pname = _api("node.info", id=_check_node(parent))["path"]
    path = _api("node.info", id=shape_id)["path"]
    if wantTransform:
        tr = _api("node.info", id=shape_id)["parent"]
        _cmds.parent(_api("node.info", id=tr)["path"], pname)
    else:
        _cmds.parent(path, pname, shape=True, relative=True)


class MFnSpotLight(MFnDagNode):
    """A spot light: its cone and penumbra, drop-off, barn doors and the three decay regions."""

    kLeft = 0
    kRight = 1
    kTop = 2
    kBottom = 3
    kFirst = 0
    kSecond = 1
    kThird = 2

    _doorAttrs = ("leftBarnDoor", "rightBarnDoor", "topBarnDoor", "bottomBarnDoor")

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kSpotLight):
            _fail(message="The object is not a spot light")

    def type(self):
        return MFn.kSpotLight

    def create(self, *args):
        parent, UIvisible, wantTransform = None, True, False
        if args:
            if isinstance(args[0], bool):
                UIvisible = args[0]
            else:
                parent = args[0]
                if len(args) > 1:
                    UIvisible = args[1]
                if len(args) > 2:
                    wantTransform = args[2]
        shape = _light_shape(_cmds.spotLight())
        _light_parent(shape, parent, wantTransform)
        self._obj = _node_object(shape)
        self._path = None
        return self.object()

    def coneAngle(self, status=None):
        return float(_shader_number(self, "coneAngle"))

    def setConeAngle(self, angle):
        _shader_set_number(self, "coneAngle", float(angle))

    def penumbraAngle(self, status=None):
        return float(_shader_number(self, "penumbraAngle"))

    def setPenumbraAngle(self, angle):
        _shader_set_number(self, "penumbraAngle", float(angle))

    def dropOff(self, status=None):
        return float(_shader_number(self, "dropoff"))

    def setDropOff(self, value):
        _shader_set_number(self, "dropoff", float(value))

    def barnDoors(self, status=None):
        return _shader_flag(self, "barnDoors")

    def setBarnDoors(self, on):
        _shader_set_number(self, "barnDoors", bool(on))

    def _door(self, which):
        if not isinstance(which, int) or not 0 <= which < len(self._doorAttrs):
            _fail(message="Unknown barn door")
        return self._doorAttrs[which]

    def barnDoorAngle(self, which, status=None):
        return float(_shader_number(self, self._door(which)))

    def setBarnDoorAngle(self, which, angle):
        _shader_set_number(self, self._door(which), float(angle))

    def useDecayRegions(self, status=None):
        return _shader_flag(self, "useDecayRegions")

    def setUseDecayRegions(self, on):
        _shader_set_number(self, "useDecayRegions", bool(on))

    @staticmethod
    def _region(which):
        if not isinstance(which, int) or not 0 <= which <= 2:
            _fail(message="Unknown decay region")
        return which + 1

    def startDistance(self, region, status=None):
        return float(_shader_number(self, "startDistance%d" % self._region(region)))

    def setStartDistance(self, region, distance):
        _shader_set_number(self, "startDistance%d" % self._region(region), float(distance))

    def endDistance(self, region, status=None):
        return float(_shader_number(self, "endDistance%d" % self._region(region)))

    def setEndDistance(self, region, distance):
        _shader_set_number(self, "endDistance%d" % self._region(region), float(distance))


def _ramp_attr(node, name, short, colour):
    """A volume light's ramp, added to the shape the first time it is asked for, with one entry at the start."""
    node_name = _api("node.info", id=_check_node(node))["path"]
    if not _cmds.attributeQuery(name, node=node_name, exists=True):
        if colour:
            kids = [("Position", "float", 0.0), ("Color", "double3", None), ("Interp", "enum", 1)]
        else:
            kids = [("Position", "float", 0.0), ("FloatValue", "float", 0.0), ("Interp", "enum", 1)]
        _cmds.addAttr(node_name, longName=name, shortName=short, attributeType="compound", multi=True)
        for suffix, kind, default in kids:
            kw = {"longName": name + "_" + suffix, "shortName": short + suffix[:1].lower(), "parent": name, "attributeType": kind}
            if kind == "enum":
                kw["enumName"] = "None:Linear:Smooth:Spline"
            else:
                kw["defaultValue"] = default
                if kind == "double3":
                    kw["usedAsColor"] = True
            _cmds.addAttr(node_name, **kw)
        _cmds.setAttr("%s.%s[0].%s_Position" % (node_name, name, name), 0.0)
        if colour:
            _cmds.setAttr("%s.%s[0].%s_Color" % (node_name, name, name), 1.0, 1.0, 1.0, type="double3")
        else:
            _cmds.setAttr("%s.%s[0].%s_FloatValue" % (node_name, name, name), 1.0)
        _cmds.setAttr("%s.%s[0].%s_Interp" % (node_name, name, name), 1)
    return MRampAttribute(node, name)


def _ensure_dynamic(node, long, short, kind, default=None, enum=None):
    """An attribute a host node type does not carry: added on the shape when a function set first needs it."""
    name = _api("node.info", id=node)["path"]
    if _cmds.attributeQuery(long, node=name, exists=True):
        return
    kw = {"longName": long, "shortName": short, "attributeType": kind}
    if enum:
        kw["enumName"] = enum
    if default is not None:
        kw["defaultValue"] = default
    _cmds.addAttr(name, **kw)


class MFnVolumeLight(MFnDagNode):
    """A volume light: its shape and direction, the cone and arc, ambient emission, its two ramps and shadow angle."""

    kXaxis = 0
    kYaxis = 1
    kZaxis = 2
    kBoxVolume = 0
    kSphereVolume = 1
    kCylinderVolume = 2
    kConeVolume = 3
    kOutward = 0
    kInward = 1
    kDownAxis = 2

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kVolumeLight):
            _fail(message="The object is not a volume light")

    def type(self):
        return MFn.kVolumeLight

    def create(self, *args):
        parent, UIvisible, wantTransform = None, True, False
        if args:
            if isinstance(args[0], bool):
                UIvisible = args[0]
            else:
                parent = args[0]
                if len(args) > 1:
                    UIvisible = args[1]
                if len(args) > 2:
                    wantTransform = args[2]
        tr = _node_id_named(_cmds.shadingNode("volumeLight", asLight=True))
        shape = _shape_below(tr)
        _light_parent(shape, parent, wantTransform)
        self._obj = _node_object(shape)
        self._path = None
        return self.object()

    def lightShape(self, status=None):
        return int(_shader_number(self, "lightShape"))

    def setLightShape(self, shape):
        _shader_set_number(self, "lightShape", int(shape))

    def volumeLightDirection(self, status=None):
        return int(_shader_number(self, "volumeLightDir"))

    def setVolumeLightDirection(self, direction):
        _shader_set_number(self, "volumeLightDir", int(direction))

    def setFaceAxis(self, axis):
        if axis not in (MFnVolumeLight.kXaxis, MFnVolumeLight.kYaxis, MFnVolumeLight.kZaxis):
            _fail(message="Unknown face axis")
        _ensure_dynamic(self._id(), "faceAxis", "fax", "enum", 0, "X:Y:Z")
        _shader_set_number(self, "faceAxis", int(axis))

    def arc(self, status=None):
        return float(_shader_number(self, "arc"))

    def setArc(self, value):
        _shader_set_number(self, "arc", float(value))

    def coneEndRadius(self, status=None):
        return float(_shader_number(self, "coneEndRadius"))

    def setConeEndRadius(self, radius):
        _shader_set_number(self, "coneEndRadius", float(radius))

    def emitAmbient(self, status=None):
        return _shader_flag(self, "emitAmbient")

    def setEmitAmbient(self, on):
        _shader_set_number(self, "emitAmbient", bool(on))

    def colorRamp(self, status=None):
        return _ramp_attr(self._obj, "colorRamp", "crg", True)

    def penumbraRamp(self, status=None):
        return _ramp_attr(self._obj, "penumbraRamp", "pen", False)

    def shadowAngle(self, status=None):
        _ensure_dynamic(self._id(), "shadowAngle", "sha", "double", 0.0)
        return float(_shader_number(self, "shadowAngle"))

    def setShadowAngle(self, angle):
        _ensure_dynamic(self._id(), "shadowAngle", "sha", "double", 0.0)
        _shader_set_number(self, "shadowAngle", float(angle))
def _layer_plug(fn, which, index):
    """A layered shader's per-layer colour plug: inputs[<index>].color and its neighbours."""
    return "%s.inputs[%d].%s" % (fn._nm(), int(index), which)


def _layer_colour(fn, which, index):
    got = _cmds.getAttr(_layer_plug(fn, which, index))
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got)


def _layer_set_colour(fn, which, colour, index):
    c = MColor(colour)
    _cmds.setAttr(_layer_plug(fn, which, index), c.r, c.g, c.b, type="double3")


def _layered_hardware(fn, long):
    _ensure_dynamic(fn._id(), long, "hc" if long == "hardwareColor" else "hs", "double3", [0.0, 0.0, 0.0])
    name = "%s.%s" % (fn._nm(), long)
    got = _cmds.getAttr(name)
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got)


def _layered_set_hardware(fn, long, colour):
    _ensure_dynamic(fn._id(), long, "hc" if long == "hardwareColor" else "hs", "double3", [0.0, 0.0, 0.0])
    c = MColor(colour)
    _cmds.setAttr("%s.%s" % (fn._nm(), long), c.r, c.g, c.b, type="double3")


class MFnLayeredShader(MFnDependencyNode):
    """A layered material: a stack of colour, transparency and glow layers, its compositing flag and hardware colours."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kLayeredShader):
            _fail(message="The object is not a layered shader")

    def type(self):
        return MFn.kLayeredShader

    def create(self, UIvisible=True):
        self._obj = _node_object(_node_id_named(_cmds.shadingNode("layeredShader", asShader=True)))
        _ensure_dynamic(self._id(), "hardwareColor", "hc", "double3", [0.0, 0.0, 0.0])
        _ensure_dynamic(self._id(), "hardwareShader", "hs", "double3", [0.0, 0.0, 0.0])
        return self.object()

    def compositingFlag(self, status=None):
        return int(_shader_number(self, "compositingFlag"))

    def setCompositingFlag(self, flag):
        _shader_set_number(self, "compositingFlag", int(flag))

    def color(self, lIndex=0, status=None):
        return _layer_colour(self, "color", lIndex)

    def setColor(self, colour, lIndex=0):
        _layer_set_colour(self, "color", colour, lIndex)

    def transparency(self, lIndex=0, status=None):
        return _layer_colour(self, "transparency", lIndex)

    def setTransparency(self, colour, lIndex=0):
        _layer_set_colour(self, "transparency", colour, lIndex)

    def glowColor(self, lIndex=0, status=None):
        return _layer_colour(self, "glowColor", lIndex)

    def setGlowColor(self, colour, lIndex=0):
        _layer_set_colour(self, "glowColor", colour, lIndex)

    def hardwareColor(self, status=None):
        return _layered_hardware(self, "hardwareColor")

    def setHardwareColor(self, colour):
        _layered_set_hardware(self, "hardwareColor", colour)

    def hardwareShader(self, status=None):
        return _layered_hardware(self, "hardwareShader")

    def setHardwareShader(self, colour):
        _layered_set_hardware(self, "hardwareShader", colour)


class MFnTransform(MFnDagNode):
    kScaleMinLimit = 0
    kScaleMinX = 0
    kScaleMaxX = 1
    kScaleMinY = 2
    kScaleMaxY = 3
    kScaleMinZ = 4
    kScaleMaxZ = 5
    kShearMinXY = 6
    kShearMaxXY = 7
    kShearMinXZ = 8
    kShearMaxXZ = 9
    kShearMinYZ = 10
    kShearMaxYZ = 11
    kRotateMinX = 12
    kRotateMaxX = 13
    kRotateMinY = 14
    kRotateMaxY = 15
    kRotateMinZ = 16
    kRotateMaxZ = 17
    kTranslateMinX = 18
    kTranslateMaxX = 19
    kTranslateMinY = 20
    kTranslateMaxY = 21
    kTranslateMinZ = 22
    kTranslateMaxZ = 23

    _limit_attr = "aztekTransformLimits"
    _rest_attr = "aztekRestTransform"

    # The 24 limits in enum order: a value each, then whether each is on.
    _limit_defaults = (
        [0.001, 1000.0, 0.001, 1000.0, 0.001, 1000.0]
        + [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]
        + [-360.0, 360.0, -360.0, 360.0, -360.0, 360.0]
        + [-100000.0, 100000.0, -100000.0, 100000.0, -100000.0, 100000.0]
    )

    def _check(self, obj):
        if not obj.hasFn(MFn.kTransform):
            _fail()

    def create(self, parent=None):
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _check_node(parent)
        self._obj = _node_object(_make_dag("transform", None, p))
        self._path = None
        return self.object()

    def _attr(self, a):
        return self._nm() + "." + a

    def _has(self, a):
        return _node_has_attr(self._nm(), a)

    def _hidden_array(self, name):
        if not self._has(name):
            _cmds.addAttr(self._nm(), longName=name, dataType="doubleArray", hidden=True)
        v = _cmds.getAttr(self._attr(name))
        return [float(x) for x in v] if isinstance(v, (list, tuple)) else []

    def _parent_matrix(self):
        return MMatrix(_api("dag.matrices", id=self._id())["parent"])

    def _world_matrix(self):
        return MMatrix(_api("dag.matrices", id=self._id())["world"])

    def _orient(self):
        """A joint's orient, between its rotation and its parent."""
        if not self._has("jointOrient"):
            return MQuaternion()
        v = _vec_attr(self._attr("jointOrient"))
        return MEulerRotation(v[0], v[1], v[2]).asQuaternion()

    # Translation

    def translation(self, space=MSpace.kTransform):
        t = _vec_attr(self._attr("translate"))
        if space == MSpace.kWorld:
            return MVector(MPoint(t) * self._parent_matrix())
        return MVector(t)

    def getTranslation(self, space=MSpace.kTransform):
        return self.translation(space)

    def setTranslation(self, vector, space=MSpace.kTransform):
        v = vector
        if space == MSpace.kWorld:
            v = MPoint(vector[0], vector[1], vector[2]) * self._parent_matrix().inverse()
        _set_vec_attr(self._attr("translate"), v)
        return self

    def translateBy(self, vector, space=MSpace.kTransform):
        if space == MSpace.kWorld:
            t = self.translation(MSpace.kWorld) + MVector(vector[0], vector[1], vector[2])
            return self.setTranslation(t, MSpace.kWorld)
        v = MVector(vector[0], vector[1], vector[2])
        if space in (MSpace.kObject, MSpace.kPreTransform):
            v = v * self.rotation(asQuaternion=True).asMatrix()
        return self.setTranslation(MVector(_vec_attr(self._attr("translate"))) + v)

    # Rotation

    def rotationOrder(self):
        return MTransformationMatrix.kXYZ + int(_cmds.getAttr(self._attr("rotateOrder")))

    def setRotationOrder(self, order, reorder=True):
        e = self._euler()
        new = order - 1
        if reorder:
            e = e.reorder(new)
        _cmds.setAttr(self._attr("rotateOrder"), new)
        self._set_euler(e)
        return self

    def _euler(self):
        v = _vec_attr(self._attr("rotate"))
        return MEulerRotation(v[0], v[1], v[2], int(_cmds.getAttr(self._attr("rotateOrder"))))

    def _set_euler(self, e):
        _set_vec_attr(self._attr("rotate"), (e.x, e.y, e.z))

    def rotation(self, space=MSpace.kTransform, asQuaternion=False):
        if space == MSpace.kWorld:
            m = _strip_scale(self._world_matrix())
            order = int(_cmds.getAttr(self._attr("rotateOrder")))
            e = MEulerRotation.decompose(m, order)
            return e.asQuaternion() if asQuaternion else e
        e = self._euler()
        return e.asQuaternion() if asQuaternion else e

    def setRotation(self, rot, space=MSpace.kTransform):
        order = int(_cmds.getAttr(self._attr("rotateOrder")))
        q = rot.asQuaternion() if isinstance(rot, MEulerRotation) else rot
        if not isinstance(q, MQuaternion):
            _fail()
        if space == MSpace.kWorld:
            local = q.asMatrix() * _strip_scale(self._parent_matrix()).inverse()
            q = MEulerRotation.decompose(local, order).asQuaternion()
            q = q * self._orient().inverse()
        if isinstance(rot, MEulerRotation) and rot.order == order and space != MSpace.kWorld:
            self._set_euler(rot)
        else:
            self._set_euler(MEulerRotation.decompose(q.asMatrix(), order))
        return self

    def rotateBy(self, rot, space=MSpace.kTransform):
        q = rot.asQuaternion() if isinstance(rot, MEulerRotation) else rot
        cur = self._euler().asQuaternion()
        out = q * cur if space in (MSpace.kObject, MSpace.kPreTransform) else cur * q
        return self.setRotation(out)

    def rotateByQuaternion(self, x, y, z, w, space=MSpace.kTransform):
        return self.rotateBy(MQuaternion(x, y, z, w), space)

    def rotateOrientation(self, space=MSpace.kTransform):
        if not self._has("rotateAxis"):
            return MQuaternion()
        v = _vec_attr(self._attr("rotateAxis"))
        return MEulerRotation(v[0], v[1], v[2]).asQuaternion()

    def setRotateOrientation(self, q, space=MSpace.kTransform, balance=True):
        e = MEulerRotation.decompose(q.asMatrix(), 0)
        _set_vec_attr(self._attr("rotateAxis"), (e.x, e.y, e.z))
        return self

    # Scale

    def scale(self):
        return _vec_attr(self._attr("scale"))

    def setScale(self, seq):
        _set_vec_attr(self._attr("scale"), seq)
        return self

    def scaleBy(self, seq):
        s = self.scale()
        return self.setScale([s[0] * seq[0], s[1] * seq[1], s[2] * seq[2]])

    def shear(self, space=MSpace.kTransform):
        return list(_vec_attr(self._attr("shear")))

    def setShear(self, seq, space=MSpace.kTransform):
        _set_vec_attr(self._attr("shear"), list(seq))
        return self

    def shearBy(self, seq, space=MSpace.kTransform):
        s = self.shear()
        return self.setShear([s[0] * seq[0], s[1] * seq[1], s[2] * seq[2]])

    # Pivots

    def _pivot(self, attr, space):
        p = MPoint(_vec_attr(self._attr(attr)))
        return p * self._world_matrix() if space == MSpace.kWorld else p

    def _set_pivot(self, attr, point, space):
        p = MPoint(point) * self._world_matrix().inverse() if space == MSpace.kWorld else MPoint(point)
        _set_vec_attr(self._attr(attr), (p.x, p.y, p.z))
        return self

    def rotatePivot(self, space=MSpace.kTransform):
        return self._pivot("rotatePivot", space)

    def setRotatePivot(self, point, space=MSpace.kTransform, balance=True):
        return self._set_pivot("rotatePivot", point, space)

    def scalePivot(self, space=MSpace.kTransform):
        return self._pivot("scalePivot", space)

    def setScalePivot(self, point, space=MSpace.kTransform, balance=True):
        return self._set_pivot("scalePivot", point, space)

    def rotatePivotTranslation(self, space=MSpace.kTransform):
        return MVector(_vec_attr(self._attr("rotatePivotTranslate")))

    def setRotatePivotTranslation(self, v, space=MSpace.kTransform):
        _set_vec_attr(self._attr("rotatePivotTranslate"), v)
        return self

    def scalePivotTranslation(self, space=MSpace.kTransform):
        return MVector(_vec_attr(self._attr("scalePivotTranslate")))

    def setScalePivotTranslation(self, v, space=MSpace.kTransform):
        _set_vec_attr(self._attr("scalePivotTranslate"), v)
        return self

    # The whole

    def transformation(self):
        tm = MTransformationMatrix()
        tm._order = int(_cmds.getAttr(self._attr("rotateOrder")))
        tm._t = MVector(_vec_attr(self._attr("translate")))
        e = self._euler()
        orient = self._orient()
        if orient == MQuaternion():
            tm.setRotation(e)
        else:
            tm.setRotation(e.asQuaternion() * orient)
        tm._s = self.scale()
        tm._rp = MVector(_vec_attr(self._attr("rotatePivot")))
        tm._sp = MVector(_vec_attr(self._attr("scalePivot")))
        tm._rpt = self.rotatePivotTranslation()
        tm._spt = self.scalePivotTranslation()
        tm._ro = self.rotateOrientation()
        return tm

    def setTransformation(self, tm):
        _set_vec_attr(self._attr("translate"), tm._t)
        self.setScale(tm._s)
        # Shear too: a matrix under a parent scaled unevenly needs it (rigs that flatten a twist rotator do this).
        _set_vec_attr(self._attr("shear"), tm._sh)
        order = int(_cmds.getAttr(self._attr("rotateOrder")))
        q = tm._q * self._orient().inverse()
        self._set_euler(MEulerRotation.decompose(q.asMatrix(), order))
        _set_vec_attr(self._attr("rotatePivot"), tm._rp)
        _set_vec_attr(self._attr("scalePivot"), tm._sp)
        _set_vec_attr(self._attr("rotatePivotTranslate"), tm._rpt)
        _set_vec_attr(self._attr("scalePivotTranslate"), tm._spt)
        return self

    def set(self, transform):
        return self.setTransformation(transform)

    # Rest position, limits

    def restPosition(self):
        if not self._has(self._rest_attr):
            return self.transformation()
        v = self._hidden_array(self._rest_attr)
        if len(v) != 16:
            return self.transformation()
        return MTransformationMatrix(MMatrix(v))

    def setRestPosition(self, matrix):
        if not isinstance(matrix, MTransformationMatrix):
            _fail()
        if not self._has(self._rest_attr):
            _cmds.addAttr(self._nm(), longName=self._rest_attr, dataType="doubleArray", hidden=True)
        _cmds.setAttr(self._attr(self._rest_attr), list(matrix.asMatrix()), type="doubleArray")
        return self

    def resetFromRestPosition(self):
        if not self._has(self._rest_attr):
            return self
        return self.setTransformation(self.restPosition())

    def clearRestPosition(self):
        if self._has(self._rest_attr):
            _cmds.deleteAttr(self._attr(self._rest_attr))
        return self

    def _limit_state(self):
        v = self._hidden_array(self._limit_attr) if self._has(self._limit_attr) else []
        if len(v) != 2 * len(self._limit_defaults):
            return list(self._limit_defaults) + [0.0] * len(self._limit_defaults)
        return v

    def _store_limit_state(self, v):
        if not self._has(self._limit_attr):
            _cmds.addAttr(self._nm(), longName=self._limit_attr, dataType="doubleArray", hidden=True)
        _cmds.setAttr(self._attr(self._limit_attr), list(v), type="doubleArray")
        return self

    def _limit_slot(self, kind):
        n = len(self._limit_defaults)
        if not isinstance(kind, int) or isinstance(kind, bool) or not 0 <= kind < n:
            _fail(message="Unknown limit type")
        return kind

    def isLimited(self, kind):
        v = self._limit_state()
        return v[len(self._limit_defaults) + self._limit_slot(kind)] != 0.0

    def limitValue(self, kind):
        return self._limit_state()[self._limit_slot(kind)]

    def setLimit(self, kind, value):
        slot = self._limit_slot(kind)
        v = self._limit_state()
        v[slot] = float(value)
        return self._store_limit_state(v)

    def enableLimit(self, kind, flag):
        slot = self._limit_slot(kind)
        v = self._limit_state()
        v[len(self._limit_defaults) + slot] = 1.0 if flag else 0.0
        return self._store_limit_state(v)


def _strip_scale(m):
    def norm(i):
        v = MVector(m[i], m[i + 1], m[i + 2]).normal()
        return [v.x, v.y, v.z, 0.0]

    return MMatrix(norm(0) + norm(4) + norm(8) + [0.0, 0.0, 0.0, 1.0])


# ---------------------------------------------------------------------------------------------------------------------
# Subdivision-surface component names


def _subd_parts(id):
    """The five fields of a component name: base face, level-one choice, level, path and corner."""
    v = int(id) & 0xFFFFFFFFFFFFFFFF
    high, low = v >> 32, v & 0xFFFFFFFF
    base = (high >> 8) & 0xFFFFFF
    first = high & 0xFF
    level = (low >> 26) & 0xF
    if level == 0:
        return base, first, level, 0, low
    return base, first, level, (low >> 2) & 0xFFFFFF, low & 3


def _subd_name(base, first, level, path, corner):
    """Pack the five fields back into one component name."""
    high = ((int(base) & 0xFFFFFF) << 8) | (int(first) & 0xFF)
    low = (int(corner) & 0xFF) | (((int(level) & 0xF) << 24) | (int(path) & 0xFFFFFF)) << 2
    return ((high << 32) | (low & 0xFFFFFFFF)) & 0xFFFFFFFFFFFFFFFF


def _subd_put(dst, value):
    """An out argument takes the value and returns nothing; a plain value is handed back instead."""
    value = int(value) & 0xFFFFFFFFFFFFFFFF
    if dst is None:
        return value
    if isinstance(dst, list):
        if dst:
            dst[0] = value
        else:
            dst.append(value)
        return None
    if hasattr(dst, "v") and isinstance(getattr(dst, "v"), list):
        if dst.v:
            dst.v[0] = value
        else:
            dst.v.append(value)
        return None
    if hasattr(dst, "set"):
        try:
            dst.set(value, 0)
            return None
        except (TypeError, AttributeError):
            pass
    return value


class MFnSubdNames:
    """Names of subdivision-surface vertices, edges and faces: one packed 64-bit value, read field by field."""

    @staticmethod
    def className():
        return "MFnSubdNames"

    @staticmethod
    def base(id):
        return _subd_parts(id)[0]

    @staticmethod
    def first(id):
        return _subd_parts(id)[1]

    @staticmethod
    def level(id):
        return _subd_parts(id)[2]

    @staticmethod
    def path(id):
        return _subd_parts(id)[3]

    @staticmethod
    def corner(id):
        return _subd_parts(id)[4]

    @staticmethod
    def fromMUint64(id, base=None, first=None, level=None, path=None, corner=None):
        b, f, l, p, c = _subd_parts(id)
        if base is None and first is None and level is None and path is None and corner is None:
            return b, f, l, p, c
        _subd_put(base, b)
        _subd_put(first, f)
        _subd_put(level, l)
        _subd_put(path, p)
        _subd_put(corner, c)
        return None

    @staticmethod
    def toMUint64(id=None, base=0, first=0, level=0, path=0, corner=0):
        return _subd_put(id, _subd_name(base, first, level, path, corner))

    @staticmethod
    def baseFaceId(id):
        return _subd_name(_subd_parts(id)[0], 0, 0, 0, 0)

    @staticmethod
    def baseFaceIndex(id):
        return _subd_parts(id)[0]

    @staticmethod
    def baseFaceIndexFromId(id):
        return _subd_parts(id)[0]

    @staticmethod
    def levelOneFaceId(id):
        return int(id) & 0xFFFFFFFF00000000

    @staticmethod
    def levelOneFaceAsLong(id):
        v = int(id) & 0xFFFFFFFF00000000
        return v - 0x10000000000000000 if v & 0x8000000000000000 else v

    @staticmethod
    def levelOneFaceIndexFromId(id):
        return (int(id) >> 32) & 0xFFFFFFFF

    @staticmethod
    def levelOneFaceIdFromLong(one):
        return ((int(one) & 0xFFFFFFFF) << 32) & 0xFFFFFFFFFFFFFFFF

    @staticmethod
    def levelOneFaceIdFromIndex(index):
        return ((int(index) & 0xFFFFFFFF) << 32) & 0xFFFFFFFFFFFFFFFF

    @staticmethod
    def baseFaceIdFromLong(base):
        return _subd_name(int(base) & 0xFFFFFF, 0, 0, 0, 0)

    @staticmethod
    def baseFaceIdFromIndex(index):
        return _subd_name(int(index) & 0xFFFFFF, 0, 0, 0, 0)

    @staticmethod
    def parentFaceId(id):
        base, first, level, path, corner = _subd_parts(id)
        if level <= 0:
            return int(id) & 0xFFFFFFFFFFFFFFFF
        if level == 1:
            return _subd_name(base, 0, 0, 0, 0)
        keep = (0xFFFFFFFF >> ((18 - level) * 2)) if (18 - level) * 2 < 32 else 0
        return _subd_name(base, first, level - 1, path & keep, 0)

    @staticmethod
    def nonBaseFaceVertices(id, vertex1=None, vertex2=None, vertex3=None, vertex4=None):
        base, first, level, path, corner = _subd_parts(id)
        if level < 1:
            _fail(message="Only a face above level zero has vertices")
        outs = [_subd_name(base, i, level, path, corner) for i in range(4)]
        _subd_put(vertex1, outs[0])
        _subd_put(vertex2, outs[1])
        _subd_put(vertex3, outs[2])
        _subd_put(vertex4, outs[3])
        return None

    @staticmethod
    def nonBaseFaceEdges(id, edge1=None, edge2=None, edge3=None, edge4=None):
        base, first, level, path, corner = _subd_parts(id)
        if level < 1:
            _fail(message="Only a face above level zero has edges")
        outs = [_subd_name(base, i, level, path, corner) for i in range(4)]
        _subd_put(edge1, outs[0])
        _subd_put(edge2, outs[1])
        _subd_put(edge3, outs[2])
        _subd_put(edge4, outs[3])
        return None

    @staticmethod
    def fromSelectionIndices(id=None, firstIndex=0, secondIndex=0):
        return _subd_put(id, ((int(firstIndex) & 0xFFFFFFFF) << 32) | (int(secondIndex) & 0xFFFFFFFF))

    @staticmethod
    def toSelectionIndices(id, firstIndex=None, secondIndex=None):
        v = int(id) & 0xFFFFFFFFFFFFFFFF
        _subd_put(firstIndex, (v >> 32) & 0xFFFFFFFF)
        _subd_put(secondIndex, v & 0xFFFFFFFF)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Cameras


def _cam_shape(id):
    """The camera shape under a node, or the node itself when it already is one."""
    info = _api("node.info", id=id)
    if info["type"] == "camera":
        return id
    for c in info["children"]:
        if _api("node.info", id=c)["type"] == "camera":
            return c
    _fail(message="Object is not a camera")


def _cam_host(id):
    """The transform that carries a camera's position: the shape's parent, or the node itself."""
    info = _api("node.info", id=id)
    return info["parent"] if info["type"] == "camera" else id


def _cam_axis(m, row):
    x, y, z = m[row * 4], m[row * 4 + 1], m[row * 4 + 2]
    n = _math.sqrt(x * x + y * y + z * z)
    return MVector(0.0, 0.0, 0.0) if n == 0.0 else MVector(x / n, y / n, z / n)


class MFnCamera(MFnDagNode):
    """A camera, read and written through the shape's own channels."""

    kFillFilmFit = 0
    kHorizontalFilmFit = 1
    kVerticalFilmFit = 2
    kOverscanFilmFit = 3
    kInvalid = 4
    kRotateTranslate = 0
    kTranslateRotate = 1

    _lock_attr = "aztekVerticalCameraLock"
    _pivot_attr = "aztekCameraTumblePivot"
    _near_focus_attr = "aztekCameraNearFocus"
    _far_focus_attr = "aztekCameraFarFocus"
    _local_pivot_attr = "aztekCameraPivotLocal"

    def _check(self, obj):
        if obj._kind != "node" or not _api("node.exists", id=obj._id):
            _fail()
        _cam_shape(obj._id)

    def create(self, parent=None):
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _check_node(parent)
        self._obj = _node_object(_make_dag("camera", None, p))
        self._path = None
        return self.object()

    @staticmethod
    def className():
        return "MFnCamera"

    # Channels

    def _shape_name(self):
        return _api("node.info", id=_cam_shape(self._id()))["name"]

    def _chan(self, name):
        return self._shape_name() + "." + name

    def _read(self, name, fallback=0.0):
        try:
            return _cmds.getAttr(self._chan(name))
        except RuntimeError:
            return fallback

    def _write(self, name, value):
        _cmds.setAttr(self._chan(name), value)
        return self

    def _spare(self, name, fallback):
        if not _node_has_attr(self._shape_name(), name):
            return fallback
        v = _cmds.getAttr(self._chan(name))
        return v[0] if isinstance(v, (list, tuple)) and len(v) == 1 else v

    def _keep(self, name, value, kind="double"):
        if not _node_has_attr(self._shape_name(), name):
            if kind == "doubleArray":
                _cmds.addAttr(self._shape_name(), longName=name, dataType="doubleArray", hidden=True)
            elif kind == "bool":
                _cmds.addAttr(self._shape_name(), longName=name, attributeType="bool", hidden=True)
            else:
                _cmds.addAttr(self._shape_name(), longName=name, attributeType="double", hidden=True)
        _cmds.setAttr(self._chan(name), value)
        return self

    # Where the camera is and where it looks

    def _place(self, space):
        return _api("dag.matrices", id=_cam_host(self._id()))["world" if space == MSpace.kWorld else "local"]

    def eyePoint(self, space=MSpace.kObject, status=None):
        m = self._place(space)
        return MPoint(m[12], m[13], m[14])

    def viewDirection(self, space=MSpace.kObject, status=None):
        z = _cam_axis(self._place(space), 2)
        return MVector(-z.x, -z.y, -z.z)

    def upDirection(self, space=MSpace.kObject, status=None):
        return _cam_axis(self._place(space), 1)

    def rightDirection(self, space=MSpace.kObject, status=None):
        return _cam_axis(self._place(space), 0)

    def centerOfInterestPoint(self, space=MSpace.kObject, status=None):
        e = self.eyePoint(space)
        v = self.viewDirection(space)
        d = float(self._read("centerOfInterest", 0.0))
        return MPoint(e.x + v.x * d, e.y + v.y * d, e.z + v.z * d)

    def _mover(self):
        return MFnTransform(_node_object(_cam_host(self._id())))

    def setEyePoint(self, eyeLocation, space=MSpace.kObject):
        p = MVector(eyeLocation[0], eyeLocation[1], eyeLocation[2])
        self._mover().setTranslation(p, MSpace.kWorld if space == MSpace.kWorld else MSpace.kTransform)
        return self

    def setCenterOfInterestPoint(self, centerOfInterest, space=MSpace.kObject):
        e = self.eyePoint(space)
        d = _math.sqrt(
            (centerOfInterest[0] - e.x) ** 2 + (centerOfInterest[1] - e.y) ** 2 + (centerOfInterest[2] - e.z) ** 2
        )
        self._write("centerOfInterest", d)
        return self

    def _orient(self, view, up):
        v = MVector(view[0], view[1], view[2]).normal()
        u = MVector(up[0], up[1], up[2])
        x = v ^ u
        if x.length() < 1e-9:
            x = v ^ MVector(0.0, 0.0, 1.0)
            if x.length() < 1e-9:
                x = v ^ MVector(1.0, 0.0, 0.0)
        x.normalize()
        z = MVector(-v.x, -v.y, -v.z)
        y = z ^ x
        return MMatrix([x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, 0.0, 0.0, 0.0, 1.0])

    def set(self, wsEyeLocation, wsViewDirection, wsUpDirection, horizFieldOfView, aspectRatio):
        self._mover().setTranslation(
            MVector(wsEyeLocation[0], wsEyeLocation[1], wsEyeLocation[2]), MSpace.kWorld
        )
        order = int(_cmds.getAttr(self._mover()._attr("rotateOrder")))
        e = MEulerRotation.decompose(self._orient(wsViewDirection, wsUpDirection), order)
        self._mover().setRotation(e, MSpace.kWorld)
        self.setHorizontalFieldOfView(horizFieldOfView)
        self.setAspectRatio(aspectRatio)
        return self

    def hasSamePerspective(self, otherCamera, status=None):
        other = otherCamera if isinstance(otherCamera, MFnCamera) else MFnCamera(otherCamera)
        pairs = (
            ("focalLength", 0.0), ("horizontalFilmAperture", 0.0), ("verticalFilmAperture", 0.0),
            ("horizontalFilmOffset", 0.0), ("verticalFilmOffset", 0.0), ("lensSqueezeRatio", 0.0),
            ("orthographicWidth", 0.0),
        )
        for name, tol in pairs:
            if abs(float(self._read(name, 0.0)) - float(other._read(name, 0.0))) > (tol or 1e-6):
                return False
        return bool(self.isOrtho()) == bool(other.isOrtho())

    def copyViewFrom(self, otherCamera):
        other = otherCamera if isinstance(otherCamera, MFnCamera) else MFnCamera(otherCamera)
        for name in (
            "focalLength", "horizontalFilmAperture", "verticalFilmAperture", "horizontalFilmOffset",
            "verticalFilmOffset", "lensSqueezeRatio", "centerOfInterest", "nearClipPlane", "farClipPlane",
            "orthographicWidth", "orthographic", "panZoomEnabled", "renderPanZoom", "horizontalPan",
            "verticalPan", "zoom",
        ):
            self._write(name, other._read(name, 0.0))
        m = other._place(MSpace.kWorld)
        return self.set(
            MPoint(m[12], m[13], m[14]), other.viewDirection(MSpace.kWorld), other.upDirection(MSpace.kWorld),
            other.horizontalFieldOfView(), other.aspectRatio(),
        )

    # Film back: aperture, aspect, offsets, fit and the 2D film transform

    def horizontalFilmAperture(self, status=None):
        return float(self._read("horizontalFilmAperture"))

    def setHorizontalFilmAperture(self, hFilmAperture):
        return self._write("horizontalFilmAperture", float(hFilmAperture))

    def verticalFilmAperture(self, status=None):
        return float(self._read("verticalFilmAperture"))

    def setVerticalFilmAperture(self, vFilmAperture):
        return self._write("verticalFilmAperture", float(vFilmAperture))

    def getFilmApertureLimits(self, mn=None, mx=None):
        _put_arg(mn, 0.0001)
        _put_arg(mx, 1000000.0)

    def aspectRatio(self, status=None):
        v = float(self._read("verticalFilmAperture"))
        return float(self._read("horizontalFilmAperture")) / v if v else 0.0

    def setAspectRatio(self, aspectRatio):
        r = float(aspectRatio)
        v = float(self._read("verticalFilmAperture"))
        h = float(self._read("horizontalFilmAperture"))
        if self.isVerticalLock():
            self._write("horizontalFilmAperture", v * r)
        else:
            self._write("verticalFilmAperture", h / r if r else v)
        return self

    def getAspectRatioLimits(self, mn=None, mx=None):
        _put_arg(mn, 0.0001)
        _put_arg(mx, 1000000.0)

    def isVerticalLock(self, status=None):
        return bool(self._spare(self._lock_attr, False))

    def setVerticalLock(self, lockFlag):
        return self._keep(self._lock_attr, 1.0 if lockFlag else 0.0, "bool")

    def horizontalFilmOffset(self, status=None):
        return float(self._read("horizontalFilmOffset"))

    def setHorizontalFilmOffset(self, hOffset):
        return self._write("horizontalFilmOffset", float(hOffset))

    def verticalFilmOffset(self, status=None):
        return float(self._read("verticalFilmOffset"))

    def setVerticalFilmOffset(self, vOffset):
        return self._write("verticalFilmOffset", float(vOffset))

    def filmFit(self, status=None):
        return int(round(float(self._read("filmFit"))))

    def setFilmFit(self, filmFit):
        return self._write("filmFit", int(filmFit))

    def filmFitOffset(self, status=None):
        return float(self._read("filmFitOffset"))

    def setFilmFitOffset(self, filmFitOffset):
        return self._write("filmFitOffset", float(filmFitOffset))

    def overscan(self, status=None):
        return float(self._read("overscan"))

    def setOverscan(self, overscan):
        return self._write("overscan", float(overscan))

    def horizontalRollPivot(self, status=None):
        return float(self._read("horizontalRollPivot"))

    def setHorizontalRollPivot(self, horizontalRollPivot):
        return self._write("horizontalRollPivot", float(horizontalRollPivot))

    def verticalRollPivot(self, status=None):
        return float(self._read("verticalRollPivot"))

    def setVerticalRollPivot(self, verticalRollPivot):
        return self._write("verticalRollPivot", float(verticalRollPivot))

    def filmRollValue(self, status=None):
        return float(self._read("filmRollValue"))

    def setFilmRollValue(self, filmRollValue):
        return self._write("filmRollValue", float(filmRollValue))

    def filmRollOrder(self, status=None):
        return int(round(float(self._read("filmRollOrder"))))

    def setFilmRollOrder(self, filmRollOrder):
        return self._write("filmRollOrder", int(filmRollOrder))

    def preScale(self, status=None):
        return float(self._read("preScale"))

    def setPreScale(self, sf):
        return self._write("preScale", float(sf))

    def postScale(self, status=None):
        return float(self._read("postScale"))

    def setPostScale(self, sf):
        return self._write("postScale", float(sf))

    def filmTranslateH(self, status=None):
        return float(self._read("filmTranslateH"))

    def setFilmTranslateH(self, translate):
        return self._write("filmTranslateH", float(translate))

    def filmTranslateV(self, status=None):
        return float(self._read("filmTranslateV"))

    def setFilmTranslateV(self, translate):
        return self._write("filmTranslateV", float(translate))

    # Shake, pan and zoom, stereo image translate

    def shakeEnabled(self, status=None):
        return bool(self._read("shakeEnabled"))

    def setShakeEnabled(self, enabled):
        return self._write("shakeEnabled", bool(enabled))

    def horizontalShake(self, status=None):
        return float(self._read("horizontalShake"))

    def setHorizontalShake(self, hOffset):
        return self._write("horizontalShake", float(hOffset))

    def verticalShake(self, status=None):
        return float(self._read("verticalShake"))

    def setVerticalShake(self, vOffset):
        return self._write("verticalShake", float(vOffset))

    def shakeOverscanEnabled(self, status=None):
        return bool(self._read("shakeOverscanEnabled"))

    def setShakeOverscanEnabled(self, enabled):
        return self._write("shakeOverscanEnabled", bool(enabled))

    def shakeOverscan(self, status=None):
        return float(self._read("shakeOverscan"))

    def setShakeOverscan(self, vOffset):
        return self._write("shakeOverscan", float(vOffset))

    def panZoomEnabled(self, status=None):
        return bool(self._read("panZoomEnabled"))

    def setPanZoomEnabled(self, enabled):
        return self._write("panZoomEnabled", bool(enabled))

    def renderPanZoom(self, status=None):
        return bool(self._read("renderPanZoom"))

    def setRenderPanZoom(self, render):
        return self._write("renderPanZoom", bool(render))

    def horizontalPan(self, status=None):
        return float(self._read("horizontalPan"))

    def setHorizontalPan(self, hPan):
        return self._write("horizontalPan", float(hPan))

    def verticalPan(self, status=None):
        return float(self._read("verticalPan"))

    def setVerticalPan(self, vPan):
        return self._write("verticalPan", float(vPan))

    def zoom(self, status=None):
        return float(self._read("zoom"))

    def setZoom(self, zoom):
        return self._write("zoom", float(zoom))

    def stereoHITEnabled(self, status=None):
        return bool(self._read("stereoHorizontalImageTranslateEnabled"))

    def setStereoHITEnabled(self, enabled):
        return self._write("stereoHorizontalImageTranslateEnabled", bool(enabled))

    def stereoHIT(self, status=None):
        return float(self._read("stereoHorizontalImageTranslate"))

    def setStereoHIT(self, vOffset):
        return self._write("stereoHorizontalImageTranslate", float(vOffset))

    # Angle of view and the frustums it makes

    def horizontalFieldOfView(self, status=None):
        fl = float(self._read("focalLength"))
        return 2.0 * _math.atan(0.5 * float(self._read("horizontalFilmAperture")) * 25.4 / fl) if fl else 0.0

    def setHorizontalFieldOfView(self, fov):
        h = float(self._read("horizontalFilmAperture"))
        return self._write("focalLength", 0.5 * h * 25.4 / _math.tan(float(fov) * 0.5))

    def verticalFieldOfView(self, status=None):
        fl = float(self._read("focalLength"))
        return 2.0 * _math.atan(0.5 * float(self._read("verticalFilmAperture")) * 25.4 / fl) if fl else 0.0

    def setVerticalFieldOfView(self, fov):
        v = float(self._read("verticalFilmAperture"))
        return self._write("focalLength", 0.5 * v * 25.4 / _math.tan(float(fov) * 0.5))

    def focalLength(self, status=None):
        return float(self._read("focalLength"))

    def setFocalLength(self, focalLength):
        return self._write("focalLength", float(focalLength))

    def getFocalLengthLimits(self, mn=None, mx=None):
        _put_arg(mn, 2.5)
        _put_arg(mx, 100000.0)

    def lensSqueezeRatio(self, status=None):
        return float(self._read("lensSqueezeRatio"))

    def setLensSqueezeRatio(self, lensSqueezeRatio):
        return self._write("lensSqueezeRatio", float(lensSqueezeRatio))

    def _window(self, windowAspect, overscan=False, squeeze=False, panZoom=False):
        """The film aperture and offset a window of the given aspect shows."""
        ax = float(self._read("horizontalFilmAperture"))
        ay = float(self._read("verticalFilmAperture"))
        ox = float(self._read("horizontalFilmOffset"))
        oy = float(self._read("verticalFilmOffset"))
        if squeeze:
            s = float(self._read("lensSqueezeRatio")) or 1.0
            ax /= s
            ox /= s
        if overscan:
            o = float(self._read("overscan"))
            ax *= o
            ay *= o
            ox *= o
            oy *= o
        if panZoom:
            z = float(self._read("zoom")) or 1.0
            ax /= z
            ay /= z
            ox += float(self._read("horizontalPan"))
            oy += float(self._read("verticalPan"))
        wa = float(windowAspect) or (ax / ay if ay else 1.0)
        fit = self.filmFit()
        if fit == self.kHorizontalFilmFit:
            ay = ax / wa
        elif fit == self.kVerticalFilmFit:
            ax = ay * wa
        elif fit == self.kFillFilmFit:
            if wa > (ax / ay if ay else wa):
                ay = ax / wa
            else:
                ax = ay * wa
        else:
            if wa > (ax / ay if ay else wa):
                ax = ay * wa
            else:
                ay = ax / wa
        return ax, ay, ox, oy

    def getFilmFrustum(self, distance, a=None, b=None, c=None, d=None, applyPanZoom=False):
        """The four corners at `distance`, into an array argument, or the sizes and offsets into pointers."""
        depth = float(distance)
        array_form = a is not None and (hasattr(a, "setLength") or isinstance(a, (list, tuple)))
        pan = bool(b) if array_form and isinstance(b, (bool, int)) else bool(applyPanZoom)
        ax, ay, ox, oy = self._window(self.aspectRatio(), False, True, pan)
        scale = 1.0 if self.isOrtho() else (depth * 25.4 / float(self._read("focalLength")) if self._read("focalLength") else 0.0)
        hw, hh = (ax / 2.0) * scale, (ay / 2.0) * scale
        ox, oy = ox * scale, oy * scale
        if self.isOrtho():
            hw, hh = float(self._read("orthographicWidth")) / 2.0, (float(self._read("orthographicWidth")) / 2.0) * (ay / ax if ax else 1.0)
            ox, oy = 0.0, 0.0
        corners = [
            MPoint(-hw + ox, -hh + oy, -depth), MPoint(hw + ox, -hh + oy, -depth),
            MPoint(hw + ox, hh + oy, -depth), MPoint(-hw + ox, hh + oy, -depth),
        ]
        if array_form:
            if isinstance(a, list):
                a[:] = corners
            else:
                a.setLength(4)
                for i, p in enumerate(corners):
                    _copy_arg(a[i], p)
            return None
        _put_arg(a, hw * 2.0)
        _put_arg(b, hh * 2.0)
        _put_arg(c, ox)
        _put_arg(d, oy)

    def getPortFieldOfView(self, width, height, horizontalFOV=None, verticalFOV=None):
        h = self.horizontalFieldOfView()
        v = self.verticalFieldOfView()
        wa = (float(width) / float(height)) if height else 1.0
        fit = self.filmFit()
        if fit == self.kHorizontalFilmFit:
            v = 2.0 * _math.atan(_math.tan(h * 0.5) / wa)
        elif fit == self.kVerticalFilmFit:
            h = 2.0 * _math.atan(_math.tan(v * 0.5) * wa)
        elif fit == self.kFillFilmFit:
            if wa > (h / v if v else wa):
                v = 2.0 * _math.atan(_math.tan(h * 0.5) / wa)
            else:
                h = 2.0 * _math.atan(_math.tan(v * 0.5) * wa)
        _put_arg(horizontalFOV, h)
        _put_arg(verticalFOV, v)

    def getViewParameters(self, windowAspect, apertureX=None, apertureY=None, offsetX=None, offsetY=None,
                          applyOverscan=False, applySqueeze=False, applyPanZoom=False):
        ax, ay, ox, oy = self._window(windowAspect, applyOverscan, applySqueeze, applyPanZoom)
        _put_arg(apertureX, ax)
        _put_arg(apertureY, ay)
        _put_arg(offsetX, ox)
        _put_arg(offsetY, oy)

    def getViewingFrustum(self, windowAspect, left=None, right=None, bottom=None, top=None,
                          applyOverscan=False, applySqueeze=False, applyPanZoom=False):
        ax, ay, ox, oy = self._window(windowAspect, applyOverscan, applySqueeze, applyPanZoom)
        _put_arg(left, -ax / 2.0 + ox)
        _put_arg(right, ax / 2.0 + ox)
        _put_arg(bottom, -ay / 2.0 + oy)
        _put_arg(top, ay / 2.0 + oy)

    def getRenderingFrustum(self, windowAspect, left=None, right=None, bottom=None, top=None):
        ax, ay, ox, oy = self._window(windowAspect, False, False, False)
        _put_arg(left, -ax / 2.0 + ox)
        _put_arg(right, ax / 2.0 + ox)
        _put_arg(bottom, -ay / 2.0 + oy)
        _put_arg(top, ay / 2.0 + oy)

    def _clip(self):
        n = float(self._read("nearClipPlane")) or 1e-4
        f = float(self._read("farClipPlane")) or n * 1e4
        return n, f if f > n else n * 1e4

    def projectionMatrix(self, status=None, context=None):
        n, f = self._clip()
        if self.isOrtho():
            w = float(self._read("orthographicWidth")) or 1.0
            aw = self.aspectRatio() or 1.0
            r, t = w / 2.0, (w / 2.0) / aw
            return MFloatMatrix([1.0 / r, 0.0, 0.0, 0.0, 0.0, 1.0 / t, 0.0, 0.0,
                                 0.0, 0.0, -2.0 / (f - n), 0.0, 0.0, 0.0, -(f + n) / (f - n), 1.0])
        t = n * _math.tan(self.verticalFieldOfView() * 0.5)
        r = t * (self.aspectRatio() or 1.0)
        return MFloatMatrix([n / r, 0.0, 0.0, 0.0, 0.0, n / t, 0.0, 0.0,
                             0.0, 0.0, -(f + n) / (f - n), -1.0, 0.0, 0.0, -2.0 * f * n / (f - n), 0.0])

    def postProjectionMatrix(self, status=None, context=None):
        pre = float(self._read("preScale"))
        post = float(self._read("postScale"))
        roll = _math.radians(float(self._read("filmRollValue")))
        tx, ty = float(self._read("filmTranslateH")), float(self._read("filmTranslateV"))
        px, py = float(self._read("horizontalRollPivot")), float(self._read("verticalRollPivot"))
        c, s = _math.cos(roll) * pre * post, _math.sin(roll) * pre * post
        # Rotate about the film pivot, then translate: a row-vector 2D transform in the film plane.
        ox = tx + px - (px * c - py * s)
        oy = ty + py - (px * s + py * c)
        return MFloatMatrix([c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, ox, oy, 0.0, 1.0])

    # Display gates, clipping and depth of field

    def isDisplayGateMask(self, status=None):
        return bool(self._read("displayGateMask"))

    def setDisplayGateMask(self, displayGateMask):
        return self._write("displayGateMask", bool(displayGateMask))

    def isDisplayFilmGate(self, status=None):
        return bool(self._read("displayFilmGate"))

    def setDisplayFilmGate(self, displayFilmGate):
        return self._write("displayFilmGate", bool(displayFilmGate))

    def isClippingPlanes(self, status=None):
        return bool(self._read("clippingPlanes"))

    def setClippingPlanes(self, ClippingPlanes):
        return self._write("clippingPlanes", bool(ClippingPlanes))

    def nearClippingPlane(self, status=None):
        return float(self._read("nearClipPlane"))

    def setNearClippingPlane(self, dNear):
        return self._write("nearClipPlane", float(dNear))

    def farClippingPlane(self, status=None):
        return float(self._read("farClipPlane"))

    def setFarClippingPlane(self, dFar):
        return self._write("farClipPlane", float(dFar))

    def setNearFarClippingPlanes(self, dNear, dFar):
        self._write("nearClipPlane", float(dNear))
        return self._write("farClipPlane", float(dFar))

    def unnormalizedNearClippingPlane(self, status=None):
        return float(self._read("nearClipPlane")) * float(self._read("cameraScale"))

    def unnormalizedFarClippingPlane(self, status=None):
        return float(self._read("farClipPlane")) * float(self._read("cameraScale"))

    def isDepthOfField(self, status=None):
        return bool(self._read("depthOfField"))

    def setDepthOfField(self, depthOfField):
        return self._write("depthOfField", bool(depthOfField))

    def fStop(self, status=None):
        return float(self._read("fStop"))

    def setFStop(self, fStop):
        return self._write("fStop", float(fStop))

    def focusDistance(self, status=None):
        return float(self._read("focusDistance"))

    def setFocusDistance(self, distance):
        return self._write("focusDistance", float(distance))

    def nearFocusDistance(self, status=None):
        return float(self._spare(self._near_focus_attr, self.focusDistance()))

    def setNearFocusDistance(self, nearFocusDistance):
        return self._keep(self._near_focus_attr, float(nearFocusDistance))

    def farFocusDistance(self, status=None):
        return float(self._spare(self._far_focus_attr, self.focusDistance()))

    def setFarFocusDistance(self, farFocusDistance):
        return self._keep(self._far_focus_attr, float(farFocusDistance))

    def _hyperfocal(self):
        # f in metres, focus and circle in metres; the circle is the film's own 0.001 inch grain.
        f = float(self._read("focalLength")) / 1000.0
        n = float(self._read("fStop")) or 1.0
        c = 0.001 * 0.0254
        return f * f / (n * c) + f if f else 0.0

    def computeDepthOfField(self, nearLimit=None):
        h = self._hyperfocal()
        s = float(self._read("focusDistance")) / 100.0
        if h and s < h:
            near = s * (h - (float(self._read("focalLength")) / 1000.0)) / (h + s - 2.0 * (float(self._read("focalLength")) / 1000.0))
            far = s * (h - (float(self._read("focalLength")) / 1000.0)) / (h - s) if s < h else s * 1e4
        else:
            near, far = s, s * 1e4
        if nearLimit is not None:
            near = max(1e-9, float(nearLimit) / 100.0)
            far = h * near / (h - near) if h > near else near * 1e4
        self._keep(self._near_focus_attr, near * 100.0)
        return self._keep(self._far_focus_attr, far * 100.0)

    def isMotionBlur(self, status=None):
        return bool(self._read("motionBlur"))

    def setMotionBlur(self, motionBlur):
        return self._write("motionBlur", bool(motionBlur))

    def shutterAngle(self, status=None):
        return float(self._read("shutterAngle"))

    def setShutterAngle(self, shutterAngle):
        return self._write("shutterAngle", float(shutterAngle))

    # Centre of interest, projection and the tumble pivot

    def centerOfInterest(self, status=None):
        return float(self._read("centerOfInterest"))

    def setCenterOfInterest(self, dist):
        return self._write("centerOfInterest", float(dist))

    def isOrtho(self, status=None):
        return bool(self._read("orthographic"))

    def setIsOrtho(self, orthoState, useDist=None):
        on = bool(orthoState)
        if on and useDist is not None:
            h = self.horizontalFieldOfView()
            self._write("orthographicWidth", 2.0 * float(useDist) * _math.tan(h * 0.5))
        return self._write("orthographic", on)

    def orthoWidth(self, status=None):
        return float(self._read("orthographicWidth"))

    def setOrthoWidth(self, orthoWidth):
        return self._write("orthographicWidth", float(orthoWidth))

    def cameraScale(self, status=None):
        return float(self._read("cameraScale"))

    def setCameraScale(self, scale):
        return self._write("cameraScale", float(scale))

    def tumblePivot(self, status=None):
        p = self._spare(self._pivot_attr, [0.0, 0.0, 0.0])
        p = p if isinstance(p, (list, tuple)) else [p, 0.0, 0.0]
        return MPoint(p[0], p[1] if len(p) > 1 else 0.0, p[2] if len(p) > 2 else 0.0)

    def setTumblePivot(self, point):
        return self._keep(self._pivot_attr, [float(point[0]), float(point[1]), float(point[2])], "doubleArray")

    def isUsePivotAsLocalSpace(self, status=None):
        return bool(self._spare(self._local_pivot_attr, False))

    def setUsePivotAsLocalSpace(self, how):
        return self._keep(self._local_pivot_attr, 1.0 if how else 0.0, "bool")

    def usePivotAsLocalSpace(self, status=None):
        return self.isUsePivotAsLocalSpace(status)

    # Kept for scripts, and obsolete in the reference itself

    def setStereo(self, stereo):
        return self

    def isStereo(self, status=None):
        return False

    def setParallelView(self, parallelView):
        return self

    def isParallelView(self, status=None):
        return False

    def setEyeOffset(self, eyeOffset):
        return self

    def eyeOffset(self, status=None):
        return 0.0


# ---------------------------------------------------------------------------------------------------------------------
# Meshes


class MMeshIsectAccelParams:
    pass


class MMeshSmoothOptions:
    """The smooth-mesh display settings: subdivision method, levels and the border and crease rules."""

    kCatmullClark = 0
    kOpenSubdivCatmullClark = 1
    kOpenSubdivCatmullClarkAdaptive = 2
    kOpenSubdivLoop = 3

    def __init__(self, other=None):
        self._v = {
            "divisions": 1, "smoothness": 1.0, "method": 1, "keepBorder": True, "keepHardEdges": True,
            "propagateEdgeHardness": False, "keepMapBorders": 1, "smoothUVs": True, "subdivisionLevels": 1,
        }
        if isinstance(other, MMeshSmoothOptions):
            self._v.update(other._v)

    def _prop(name, default=None):
        def get(self):
            return self._v.get(name, default)

        def put(self, value):
            self._v[name] = value

        return property(get, put)

    divisions = _prop("divisions", 1)
    smoothness = _prop("smoothness", 1.0)
    method = _prop("method", 1)
    keepBorder = _prop("keepBorder", True)
    keepHardEdges = _prop("keepHardEdges", True)
    propagateEdgeHardness = _prop("propagateEdgeHardness", False)
    keepMapBorders = _prop("keepMapBorders", 1)
    smoothUVs = _prop("smoothUVs", True)
    subdivisionLevels = _prop("subdivisionLevels", 1)
    del _prop

    # The reference spells some of these as calls as well.
    def getDivisions(self):
        return self.divisions

    def setDivisions(self, value):
        self.divisions = value

    def getSmoothness(self):
        return self.smoothness

    def setSmoothness(self, value):
        self.smoothness = value

    def getMethod(self):
        return self.method

    def setMethod(self, value):
        self.method = value


# Mesh facts the kernel keeps outside its geometry: colour and UV set descriptions, blind data types, text and binary
# values, smooth display settings, locked normals, holes recorded for a face, and the intersection cache.
_mesh_state = {}
_MESH_STATE_MAX = 256


def _mesh_facts(fn):
    key = ("data", id(fn._obj)) if fn._is_data() else ("node", fn._id())
    st = _mesh_state.get(key)
    if st is None:
        st = {
            "color": {}, "uv": {}, "blind": {}, "blind_text": {}, "blind_binary": {}, "smooth": {},
            "locked": set(), "locked_face": set(), "twice": True, "holes": {}, "accel": "",
            "display_colors": None, "pin": {}, "families": {},
        }
        _mesh_state[key] = st
        if len(_mesh_state) > _MESH_STATE_MAX:
            for k in list(_mesh_state):
                if k != key:
                    del _mesh_state[k]
    return st


# Blind data types are scene-wide, not per mesh.
_blind_types = {}


def _blind_type(id):
    return _blind_types.get(int(id))


def _p3(p):
    return (float(p[0]), float(p[1]), float(p[2]))


def _p4(c):
    if isinstance(c, (tuple, list)):
        return (float(c[0]), float(c[1]), float(c[2]), float(c[3]) if len(c) > 3 else 1.0)
    return (float(c.r), float(c.g), float(c.b), float(c.a))


def _fill_arg(dst, values):
    if dst is None:
        return
    values = list(values)
    if isinstance(dst, list):
        dst[:] = values
    elif hasattr(dst, "v") and isinstance(getattr(dst, "v"), list):
        dst.v[: len(values)] = values
    elif hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(v, i)
    else:
        _copy_arg(dst, values[0] if values else None)


def _fill_int(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        dst[:] = [int(v) for v in values]
    elif hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(int(v), i)
    else:
        _fill_arg(dst, [int(v) for v in values])


def _fill_int_item(dst, index, value):
    if dst is None:
        return
    try:
        if isinstance(dst, list):
            while len(dst) <= int(index):
                dst.append(0)
            dst[int(index)] = int(value)
        else:
            dst.set(int(value), int(index))
    except (IndexError, TypeError, AttributeError):
        pass


def _fill_points(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        dst[:] = [MPoint(v) if not isinstance(v, MPoint) else v for v in values]
    elif hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(MPoint(v), i)
    else:
        _fill_arg(dst, values)


def _fill_vectors(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        dst[:] = [MVector(v) if not isinstance(v, MVector) else v for v in values]
    elif hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(MVector(v), i)
    else:
        _fill_arg(dst, values)


def _copy_arg(dst, value):
    if dst is None or value is None:
        return
    if isinstance(dst, list):
        dst[:] = [value]
        return
    copied = False
    for name in ("x", "y", "z", "w", "r", "g", "b", "a", "u", "v"):
        if hasattr(dst, name) and hasattr(value, name):
            try:
                setattr(dst, name, getattr(value, name))
                copied = True
            except (AttributeError, TypeError):
                pass
    if copied:
        return
    if hasattr(dst, "set"):
        try:
            dst.set(value, 0)
            return
        except (TypeError, AttributeError):
            pass
    d, src = getattr(dst, "__dict__", None), getattr(value, "__dict__", None)
    if isinstance(d, dict) and isinstance(src, dict):
        d.update(src)


def _put_arg(dst, value):
    if dst is None:
        return
    if isinstance(dst, list):
        if dst:
            dst[0] = value
        else:
            dst.append(value)
    elif hasattr(dst, "v") and isinstance(getattr(dst, "v"), list):
        if dst.v:
            dst.v[0] = value
        else:
            dst.v.append(value)
    elif hasattr(dst, "set"):
        try:
            dst.set(value, 0)
        except (TypeError, AttributeError):
            pass


def _shape_object_named(name):
    node = _node_id_named(name)
    info = _api("node.info", id=node)
    shape = node if "shape" in info["chain"] else _shape_below(node, "mesh")
    return _node_object(shape)


def _edge_state(shape):
    try:
        return _api("mesh.edge_state", id=shape)
    except RuntimeError:
        return {"hard": [], "crease": []}


def _edge_is_hard(shape, edge):
    return int(edge) in _edge_state(shape).get("hard", [])


def _edge_angle(m, edge):
    faces = m.edge_faces()[int(edge)]
    if len(faces) < 2:
        return 0.0
    n0 = m.face_normal(faces[0])
    n1 = m.face_normal(faces[1])
    d = max(-1.0, min(1.0, n0 * n1))
    return abs(_math.acos(d))


def _corner_face(m, corner):
    for f in range(m.num_faces):
        a, b = m.face(f)
        if a <= corner < b:
            return f, corner - a
    return -1, -1


def _corner_colors(fn, color_set=""):
    raw = fn._m().colors(color_set or "")["values"]
    return [tuple(raw[i : i + 4]) for i in range(0, len(raw), 4)]


def _set_exists(fn, color_set):
    return color_set in fn.getColorSetNames()


def _color_set_name(fn, color_set=""):
    name = color_set or fn.getCurrentColorSetName()
    if not name or not _set_exists(fn, name):
        return ""
    return name


def _make_color_set(fn, color_set=""):
    name = color_set or "colorSet1"
    if not _set_exists(fn, name):
        # The command returns its history node; the set keeps the name it was asked for.
        _cmds.polyColorSet(fn._nm(), create=True, colorSet=name)
    if not _set_exists(fn, name):
        # A name already taken by another set comes back with a suffix.
        names = fn.getColorSetNames()
        if names:
            name = names[-1]
    _cmds.polyColorSet(fn._nm(), currentColorSet=True, colorSet=name)
    return name


def _write_corner_colors(fn, assignments, color_set=""):
    if not assignments:
        return
    name = _color_set_name(fn, color_set)
    if not name:
        name = _make_color_set(fn, color_set)
    elif name != fn.getCurrentColorSetName():
        _cmds.polyColorSet(fn._nm(), currentColorSet=True, colorSet=name)
    m = fn._m()
    nm = fn._nm()
    for corner, value in assignments:
        f, local = _corner_face(m, int(corner))
        if f < 0:
            continue
        v = m.connects[corner]
        _cmds.polyColorPerVertex("%s.vtxFace[%d][%d]" % (nm, f, v), rgb=value[:3], a=value[3])
    _mesh_cache.pop(m.shape, None)


def _set_color_meta(fn, color_set, **kw):
    st = _mesh_facts(fn)
    meta = st["color"].setdefault(color_set, {"clamped": True, "rep": MFnMesh.kRGBA, "family": ""})
    meta.update(kw)
    return meta


def _corner_uv_ids(fn, uv_set=""):
    other = fn._other_set(uv_set)
    if other is not None:
        return list(other[0]), list(other[1])
    m = fn._m()
    return list(m.corner_maps), list(m.map_uvs)


def _uv_count(fn, uv_set=""):
    other = fn._other_set(uv_set)
    if other is not None:
        return len(other[1]) // 2
    return fn._m().num_uvs


def _assign_corner_uv(fn, assignments, uv_set=""):
    """assignments: (corner, uvId) pairs. The UV values stay as they are; only the map moves."""
    if not assignments:
        return
    ids, uvs = _corner_uv_ids(fn, uv_set)
    for corner, uv_id in assignments:
        if 0 <= corner < len(ids):
            ids[corner] = int(uv_id)
    name = uv_set or fn.getCurrentUVSetName()
    us = [uvs[i * 2] for i in ids]
    vs = [uvs[i * 2 + 1] for i in ids]
    _cmds.setMeshUVs(fn._nm(), u=us, v=vs)
    _mesh_cache.pop(fn._id(), None)


def _set_component_colors(fn, faces, value, color_set=""):
    m = fn._m()
    out = []
    for f in faces:
        a, b = m.face(int(f))
        out.extend((c, value) for c in range(a, b))
    _write_corner_colors(fn, out, color_set)


def _component_paths(fn, prefix, ids):
    nm = fn._nm()
    return ["%s.%s[%d]" % (nm, prefix, int(i)) for i in ids]


def _modifier_queue(modifier, do, undo=None):
    if modifier is not None and hasattr(modifier, "_queue"):
        modifier._queue(do, undo or (lambda: None))
    else:
        do()


def _blind_prefix(fn, comp_type):
    if comp_type in (MFn.kMeshVertComponent,):
        return "vtx"
    if comp_type in (MFn.kMeshEdgeComponent,):
        return "e"
    return "f"


def _blind_assoc(comp_type):
    if comp_type in (MFn.kMeshVertComponent,):
        return "vertex"
    if comp_type in (MFn.kMeshEdgeComponent,):
        return "edge"
    return "face"


def _blind_value(fn, comp_id, comp_type, data_id, attr):
    typ = _blind_type(data_id) or {}
    names = typ.get("long", []) + typ.get("short", [])
    if attr not in names:
        return None
    long_name = attr
    if attr in typ.get("short", []):
        long_name = typ["long"][typ["short"].index(attr)]
    st = _mesh_facts(fn)
    key = (int(comp_id), int(comp_type), int(data_id), long_name)
    if key in st["blind_text"]:
        return st["blind_text"][key]
    if key in st["blind_binary"]:
        return st["blind_binary"][key]
    paths = _component_paths(fn, _blind_prefix(fn, comp_type), [comp_id])
    try:
        got = _cmds.polyQueryBlindData(paths, typeId=int(data_id), longDataName=long_name, associationType=_blind_assoc(comp_type))
    except RuntimeError:
        return None
    if isinstance(got, list):
        for v in got:
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                kind = typ.get("formats", [""] * len(typ.get("long", [])))
                i = typ.get("long", []).index(long_name) if long_name in typ.get("long", []) else 0
                fmt = kind[i] if i < len(kind) else "double"
                if fmt in ("boolean", "bool"):
                    return bool(v)
                if fmt in ("int", "long"):
                    return int(v)
                return float(v)
    return None


def _blind_component_count(fn, comp_type):
    m = fn._m()
    if comp_type == MFn.kMeshVertComponent:
        return m.num_vertices
    if comp_type == MFn.kMeshEdgeComponent:
        return m.num_edges
    return m.num_faces


def _blind_scan(fn, comp_type, data_id, attr):
    typ = _blind_type(data_id) or {}
    long_name = attr
    if attr in typ.get("short", []):
        long_name = typ["long"][typ["short"].index(attr)]
    out = {}
    if not long_name:
        return out
    st = _mesh_facts(fn)
    for comp in range(_blind_component_count(fn, comp_type)):
        key = (int(comp), int(comp_type), int(data_id), long_name)
        if key in st["blind_text"]:
            out[comp] = st["blind_text"][key]
        elif key in st["blind_binary"]:
            out[comp] = st["blind_binary"][key]
    if out:
        return out
    prefix = _blind_prefix(fn, comp_type)
    for comp in range(_blind_component_count(fn, comp_type)):
        path = _component_paths(fn, prefix, [comp])[0]
        try:
            got = _cmds.polyQueryBlindData(path, typeId=int(data_id), longDataName=long_name, associationType=_blind_assoc(comp_type))
        except RuntimeError:
            continue
        if isinstance(got, list):
            for v in got:
                if isinstance(v, (int, float)) and not isinstance(v, bool):
                    out[comp] = v
                    break
    return out


def _blind_clear(fn, comp_id, comp_type, data_id, attr=None):
    typ = _blind_type(data_id) or {}
    names = [attr] if attr else list(typ.get("long", []))
    st = _mesh_facts(fn)
    for name in names:
        long_name = name
        if name in typ.get("short", []):
            long_name = typ["long"][typ["short"].index(name)]
        key = (int(comp_id), int(comp_type), int(data_id), long_name)
        st["blind_text"].pop(key, None)
        st["blind_binary"].pop(key, None)
        path = _component_paths(fn, _blind_prefix(fn, comp_type), [comp_id])[0]
        try:
            _cmds.polyBlindData(path, typeId=int(data_id), longDataName=long_name, associationType=_blind_assoc(comp_type), reset=True)
        except RuntimeError:
            pass
    _mesh_cache.pop(fn._id(), None)


def _blind_set(fn, comp_id, comp_type, data_id, attr, value):
    typ = _blind_type(data_id)
    if typ is None:
        _fail(message="The blind data type %d is not known" % (int(data_id),))
    long_name = attr
    if attr in typ.get("short", []):
        long_name = typ["long"][typ["short"].index(attr)]
    if long_name not in typ.get("long", []):
        _fail(message="The blind data type has no attribute %s" % (attr,))
    idx = typ["long"].index(long_name)
    fmt = typ["formats"][idx] if idx < len(typ.get("formats", [])) else "double"
    st = _mesh_facts(fn)
    key = (int(comp_id), int(comp_type), int(data_id), long_name)
    if fmt in ("string", "binary"):
        (st["blind_text"] if fmt == "string" else st["blind_binary"])[key] = value
        return
    path = _component_paths(fn, _blind_prefix(fn, comp_type), [comp_id])[0]
    kw = {"typeId": int(data_id), "longDataName": long_name, "associationType": _blind_assoc(comp_type)}
    if fmt in ("int", "long"):
        kw["intData"] = int(value)
    elif fmt in ("boolean", "bool"):
        kw["booleanData"] = bool(value)
    else:
        kw["doubleData"] = float(value)
    _cmds.polyBlindData(path, **kw)
    _mesh_cache.pop(fn._id(), None)


class MFnMesh(MFnDagNode):
    kIntersectTolerance = 1e-6
    kPointTolerance = 1e-10
    kAlphaColor = 1
    kRGBColor = 3
    kRGBAColor = 4
    kAlpha = 1
    kRGB = 3
    kRGBA = 4
    kOnEdge = 0
    kInternalPoint = 1
    kInvalid = 2
    kUnion = 1
    kDifference = 2
    kIntersection = 3

    def __init__(self, obj=None):
        self._uv_pending = None
        MFnDagNode.__init__(self, obj)

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            if not path.hasFn(MFn.kMesh):
                _fail()
            self._path = path
            self._obj = path.node()
            return self
        if isinstance(obj, MObject) and obj._kind == "data" and obj._fn == MFn.kMeshData:
            # A mesh as a value (a compute's mesh attribute, MFnMeshData's object): no node behind it.
            self._obj = MObject(obj)
            self._path = None
            return self
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kMesh):
            _fail()
        self._obj = MObject(obj)
        self._path = None
        return self

    def _is_data(self):
        return self._obj._kind == "data" and self._obj._fn == MFn.kMeshData

    def _m(self):
        if self._is_data():
            h = self._obj._data
            if h.m is None:
                _fail(message="The mesh data holds no mesh yet")
            return h.m
        return _mesh_data(self._id())

    def _flush_for_edit(self):
        _flush_points()
        _mesh_cache.pop(self._id(), None)

    @staticmethod
    def autoUniformGridParams():
        return MMeshIsectAccelParams()

    @staticmethod
    def uniformGridParams(xDivs, yDivs, zDivs):
        return MMeshIsectAccelParams()

    @staticmethod
    def globalIntersectionTolerance():
        return 1e-6

    # Making one

    def create(self, vertices, polygonCounts, polygonConnects, uValues=None, vValues=None, parent=None):
        if parent is not None and isinstance(parent, MObject) and parent._kind == "data" and parent._fn == MFn.kMeshData:
            # Into mesh data: a value, made here, that a compute hands on through its output.
            flat = []
            for p in vertices:
                flat.extend((float(p[0]), float(p[1]), float(p[2])))
            # UVs one per corner come in with it; others wait for assignUVs, which data doesn't take here.
            per_corner = uValues is not None and vValues is not None and len(uValues) == len(polygonConnects) == len(vValues)
            uv = (list(map(float, uValues)), list(map(float, vValues))) if per_corner else (None, None)
            parent._data.set(_az.mesh_from_arrays(flat, [int(c) for c in polygonCounts], [int(c) for c in polygonConnects], uv[0], uv[1], None))
            self._obj = MObject(parent)
            self._path = None
            return MObject(parent)
        pts = [[p[0], p[1], p[2]] for p in vertices]
        faces = []
        at = 0
        for c in polygonCounts:
            faces.append([int(i) for i in polygonConnects[at : at + c]])
            at += c
        if at != len(polygonConnects):
            _fail(message="polygonCounts and polygonConnects don't agree")
        kw = {"points": pts, "faces": faces}
        if uValues is not None and vValues is not None and len(uValues) == at and len(vValues) == at:
            kw["uvs"] = [[uValues[i], vValues[i]] for i in range(at)]
        made = _cmds.createMesh(**kw)
        made = made[0] if isinstance(made, list) else made
        id = _node_id_named(made)
        info = _api("node.info", id=id)
        transform = info["parent"] if "shape" in info["chain"] else id
        shape = _shape_below(transform, "mesh")
        if uValues is not None and vValues is not None and "uvs" not in kw:
            self._uv_pending = (list(uValues), list(vValues))
        self._obj = _node_object(shape)
        self._path = None
        if parent is not None and not parent.isNull() and parent._kind == "node":
            _cmds.parent(_api("node.info", id=transform)["path"], _api("node.info", id=parent._id)["path"])
            return _node_object(shape)
        return _node_object(transform)

    # Counts: properties in the reference, callable here as well

    @property
    def numVertices(self):
        return _CInt(self._m().num_vertices)

    @property
    def numEdges(self):
        return _CInt(self._m().num_edges)

    @property
    def numPolygons(self):
        return _CInt(self._m().num_faces)

    @property
    def numFaceVertices(self):
        return _CInt(self._m().num_corners)

    @property
    def numNormals(self):
        return _CInt(len(self._m().normal_ids()[1]))

    def numUVs(self, uvSet=""):
        other = self._other_set(uvSet)
        if other is not None:
            return len(other[1]) // 2
        return self._m().num_uvs

    def numUVSets(self):
        return len(self.getUVSetNames())

    @property
    def numColorSets(self):
        return _CInt(0)

    def numColors(self, colorSet=""):
        return 0

    # Points

    def getPoints(self, space=MSpace.kObject):
        out = MPointArray()
        list.extend(out, self._point_list(space, MPoint))
        return out

    def _point_list(self, space, cls):
        """The points as `cls` (MPoint or a subclass), built without going through MPoint's constructor: this is the
        call scripts make on whole meshes."""
        m = self._m()
        p = m.points
        n = m.num_vertices * 3
        new = object.__new__
        out = [None] * m.num_vertices
        k = 0
        if space == MSpace.kWorld:
            a = m.world()._m
            for i in range(0, n, 3):
                x, y, z = p[i], p[i + 1], p[i + 2]
                o = new(cls)
                w = x * a[3] + y * a[7] + z * a[11] + a[15]
                o.x = x * a[0] + y * a[4] + z * a[8] + a[12]
                o.y = x * a[1] + y * a[5] + z * a[9] + a[13]
                o.z = x * a[2] + y * a[6] + z * a[10] + a[14]
                o.w = w
                out[k] = o
                k += 1
        else:
            for i in range(0, n, 3):
                o = new(cls)
                o.x, o.y, o.z, o.w = float(p[i]), float(p[i + 1]), float(p[i + 2]), 1.0
                out[k] = o
                k += 1
        return out

    def getFloatPoints(self, space=MSpace.kObject):
        return MFloatPointArray(self.getPoints(space))

    def setPoints(self, points, space=MSpace.kObject):
        m = self._m()
        if self._is_data():
            if len(points) != m.num_vertices:
                _fail(message="Mesh has %d vertices, got %d points" % (m.num_vertices, len(points)))
            flat = []
            for p in points:
                flat.extend((float(p[0]), float(p[1]), float(p[2])))
            self._obj._data.reshape(flat)
            return self
        if len(points) != m.num_vertices:
            _fail(message="Mesh has %d vertices, got %d points" % (m.num_vertices, len(points)))
        flat = [0.0] * (3 * len(points))
        k = 0
        if space == MSpace.kWorld:
            a = m.world().inverse()._m
            for p in points:
                if isinstance(p, MPoint):
                    x, y, z, w = p.x, p.y, p.z, p.w
                else:
                    x, y, z = p[0], p[1], p[2]
                    w = p[3] if len(p) > 3 else 1.0
                qw = x * a[3] + y * a[7] + z * a[11] + w * a[15]
                flat[k] = (x * a[0] + y * a[4] + z * a[8] + w * a[12]) / qw
                flat[k + 1] = (x * a[1] + y * a[5] + z * a[9] + w * a[13]) / qw
                flat[k + 2] = (x * a[2] + y * a[6] + z * a[10] + w * a[14]) / qw
                k += 3
        else:
            for p in points:
                if isinstance(p, MPoint):
                    flat[k], flat[k + 1], flat[k + 2] = p.x, p.y, p.z
                else:
                    flat[k], flat[k + 1], flat[k + 2] = p[0], p[1], p[2]
                k += 3
        _write_points(m.shape, flat)
        return self

    def getPoint(self, index, space=MSpace.kObject):
        return self._m().point(index, space)

    def setPoint(self, index, point, space=MSpace.kObject):
        m = self._m()
        if self._is_data():
            if not 0 <= index < m.num_vertices:
                _fail(message="Vertex index out of range")
            flat = list(m.points)
            flat[index * 3 : index * 3 + 3] = [float(point[0]), float(point[1]), float(point[2])]
            self._obj._data.reshape(flat)
            return self
        if not 0 <= index < m.num_vertices:
            _fail(message="Vertex index out of range")
        q = m.to_object(point, space)
        _pending_write(m, index, q)
        return self

    def updateSurface(self):
        _flush_points()
        return self

    def syncObject(self):
        _flush_points()
        return self

    # Topology

    def getVertices(self):
        m = self._m()
        return (MIntArray(m.counts), MIntArray(m.connects))

    def getPolygonVertices(self, polygonId):
        return MIntArray(self._m().face_vertices(polygonId))

    def getEdgeVertices(self, edgeId):
        return self._m().edge_ends(edgeId)

    def polygonVertexCount(self, polygonId):
        m = self._m()
        m.face(polygonId)
        return m.counts[polygonId]

    def getTriangles(self):
        m = self._m()
        counts = MIntArray()
        verts = MIntArray()
        for f in range(m.num_faces):
            vs = m.face_vertices(f)
            list.append(counts, len(vs) - 2)
            for t in range(1, len(vs) - 1):
                list.extend(verts, (vs[0], vs[t], vs[t + 1]))
        return (counts, verts)

    def getPolygonTriangleVertices(self, polygonId, triangleId):
        vs = self._m().face_vertices(polygonId)
        if not 0 <= triangleId < len(vs) - 2:
            _fail(message="Triangle index out of range")
        return (vs[0], vs[triangleId + 1], vs[triangleId + 2])

    def isPolygonConvex(self, polygonId):
        m = self._m()
        n = m.face_normal(polygonId)
        vs = [m.point(v) for v in m.face_vertices(polygonId)]
        for i in range(len(vs)):
            a, b, c = vs[i], vs[(i + 1) % len(vs)], vs[(i + 2) % len(vs)]
            if ((b - a) ^ (c - b)) * n < -1e-9:
                return False
        return True

    def onBoundary(self, polygonId):
        m = self._m()
        ef = m.edge_faces()
        return any(len(ef[e]) == 1 for e in m.face_edges(polygonId))

    # Normals

    def getNormals(self, space=MSpace.kObject):
        m = self._m()
        out = MFloatVectorArray()
        for n in m.normal_ids()[1]:
            list.append(out, MFloatVector(m.dir_out(n[0], n[1], n[2], space)))
        return out

    def getNormalIds(self):
        m = self._m()
        return (MIntArray(m.counts), MIntArray(m.normal_ids()[0]))

    def getVertexNormal(self, vertexId, angleWeighted=False, space=MSpace.kObject):
        return MVector(self._m().vertex_normal(vertexId, space))

    def getVertexNormals(self, angleWeighted=False, space=MSpace.kObject):
        m = self._m()
        return MFloatVectorArray([m.vertex_normal(v, space) for v in range(m.num_vertices)])

    def getFaceVertexNormal(self, faceId, vertexId, space=MSpace.kObject):
        m = self._m()
        return MVector(m.corner_normal(m.corner(faceId, vertexId), space))

    def getFaceVertexNormals(self, faceId, space=MSpace.kObject):
        m = self._m()
        a, b = m.face(faceId)
        return MFloatVectorArray([m.corner_normal(c, space) for c in range(a, b)])

    def getFaceNormalIds(self, faceId):
        m = self._m()
        a, b = m.face(faceId)
        return MIntArray(m.normal_ids()[0][a:b])

    def getPolygonNormal(self, polygonId, space=MSpace.kObject):
        return self._m().face_normal(polygonId, space)

    # UVs

    def getCurrentUVSetName(self, instance=-1):
        return (_cmds.polyUVSet(self._nm(), q=True, currentUVSet=True) or ["map1"])[0]

    currentUVSetName = getCurrentUVSetName

    def setCurrentUVSetName(self, name, modifier=None, currentSelection=None):
        if name not in self.getUVSetNames():
            _fail(message="No UV set named %s" % (name,))
        _cmds.polyUVSet(self._nm(), currentUVSet=True, uvSet=name)
        return self

    def getUVSetNames(self):
        return list(_cmds.polyUVSet(self._nm(), q=True, allUVSets=True) or ["map1"])

    def createUVSet(self, name, modifier=None, instance=None):
        got = _cmds.polyUVSet(self._nm(), create=True, uvSet=name)
        return got[0] if got else name

    createUVSetWithName = createUVSet
    createUVSetDataMesh = createUVSet

    def deleteUVSet(self, name, modifier=None, currentSelection=None):
        _cmds.polyUVSet(self._nm(), delete=True, uvSet=name)
        return self

    def renameUVSet(self, origName, newName, modifier=None):
        _cmds.polyUVSet(self._nm(), rename=True, uvSet=origName, newUVSet=newName)
        return self

    def copyUVSet(self, fromName, toName, modifier=None):
        got = _cmds.polyUVSet(self._nm(), copy=True, uvSet=fromName, newUVSet=toName)
        return got[0] if got else toName

    def _other_set(self, uvSet):
        """A set other than the current one: (corner UV ids, UV values), or None for the current set."""
        if not uvSet or uvSet == self.getCurrentUVSetName():
            return None
        try:
            return _az.mesh_uv_set(self._id(), uvSet)
        except RuntimeError as e:
            _fail(message=str(e))

    def getUVs(self, uvSet=""):
        other = self._other_set(uvSet)
        if other is not None:
            uvs = other[1]
            return (MFloatArray(uvs[0::2]), MFloatArray(uvs[1::2]))
        m = self._m()
        if not m.has_uvs:
            return (MFloatArray(), MFloatArray())
        return (MFloatArray(m.map_uvs[0::2]), MFloatArray(m.map_uvs[1::2]))

    def setUVs(self, uValues, vValues, uvSet=""):
        if len(uValues) != len(vValues):
            _fail(message="u and v arrays differ in length")
        m = self._m()
        if m.num_uvs and len(uValues) == m.num_uvs:
            us = [float(uValues[i]) for i in m.corner_maps]
            vs = [float(vValues[i]) for i in m.corner_maps]
            _cmds.setMeshUVs(self._nm(), u=us, v=vs)
        else:
            # New UVs: they take effect when assignUVs says which corner has which.
            self._uv_pending = (list(uValues), list(vValues))
        return self

    def assignUVs(self, uvCounts, uvIds, uvSet=""):
        if self._uv_pending is None:
            _fail(message="Call setUVs first")
        us, vs = self._uv_pending
        _cmds.setMeshUVs(self._nm(), u=[float(us[i]) for i in uvIds], v=[float(vs[i]) for i in uvIds])
        self._uv_pending = None
        return self

    def getAssignedUVs(self, uvSet=""):
        other = self._other_set(uvSet)
        if other is not None:
            return (MIntArray(self._m().counts), MIntArray(other[0]))
        m = self._m()
        return (MIntArray(m.counts), MIntArray(m.corner_maps))

    def getPolygonUV(self, polygonId, vertexIndex, uvSet=""):
        m = self._m()
        a, b = m.face(polygonId)
        if not 0 <= vertexIndex < b - a or not m.has_uvs:
            _fail(message="Polygon has no such UV")
        return m.uv_of_corner(a + vertexIndex)

    def getPolygonUVid(self, polygonId, vertexIndex, uvSet=""):
        m = self._m()
        a, b = m.face(polygonId)
        if not 0 <= vertexIndex < b - a or not m.has_uvs:
            _fail(message="Polygon has no such UV")
        return m.corner_maps[a + vertexIndex]

    def getPointAtUV(self, faceId, u, v, space=MSpace.kObject, uvSet="", tolerance=0.0):
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        a, b = m.face(faceId)
        n = b - a
        for t in range(1, n - 1):
            c0, c1, c2 = a, a + t, a + t + 1
            u0, v0 = m.uv_of_corner(c0)
            u1, v1 = m.uv_of_corner(c1)
            u2, v2 = m.uv_of_corner(c2)
            d = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0)
            if d == 0.0:
                continue
            s1 = ((u - u0) * (v2 - v0) - (u2 - u0) * (v - v0)) / d
            s2 = ((u1 - u0) * (v - v0) - (u - u0) * (v1 - v0)) / d
            eps = max(tolerance, 1e-6)
            if s1 >= -eps and s2 >= -eps and s1 + s2 <= 1.0 + eps:
                p0, p1, p2 = m.point(m.connects[c0]), m.point(m.connects[c1]), m.point(m.connects[c2])
                out = p0 + (p1 - p0) * s1 + (p2 - p0) * s2
                return out * m.world() if space == MSpace.kWorld else out
        _fail(status="kFailure", message="The face does not contain that UV")

    # Measuring and rays

    def area(self, space=MSpace.kObject):
        m = self._m()
        return sum(m.face_area(f, space) for f in range(m.num_faces))

    def _ray(self, source, direction, space):
        m = self._m()
        o, d = MPoint(source), MVector(direction[0], direction[1], direction[2])
        if space == MSpace.kWorld:
            inv = m.world().inverse()
            o = o * inv
            d = d * inv
        return m, o, d

    def _hits(self, source, direction, space, maxParam, testBothDirections, faceIds):
        m, o, d = self._ray(source, direction, space)
        hits = _api("mesh.hits", id=m.shape, origin=[o.x, o.y, o.z], dir=[d.x, d.y, d.z], max=float(maxParam), both=bool(testBothDirections))
        if faceIds is not None:
            keep = set(faceIds)
            hits = [h for h in hits if int(h[1]) in keep]
        return m, o, d, hits

    def _hit_point(self, m, o, d, h, space):
        p = MPoint(o.x + d.x * h[0], o.y + d.y * h[0], o.z + d.z * h[0])
        return MFloatPoint(p * m.world() if space == MSpace.kWorld else p)

    def closestIntersection(self, raySource, rayDirection, space, maxParam, testBothDirections, faceIds=None, triIds=None, idsSorted=False, accelParams=None, tolerance=1e-6, **kw):
        m, o, d, hits = self._hits(raySource, rayDirection, space, maxParam, testBothDirections, faceIds)
        if not hits:
            return (MFloatPoint(), 0.0, -1, -1, 0.0, 0.0)
        h = hits[0]
        return (self._hit_point(m, o, d, h, space), h[0], int(h[1]), int(h[2]), h[3], h[4])

    anyIntersection = closestIntersection

    def allIntersections(self, raySource, rayDirection, space, maxParam, testBothDirections, faceIds=None, triIds=None, idsSorted=False, accelParams=None, sortHits=False, tolerance=1e-6, **kw):
        m, o, d, hits = self._hits(raySource, rayDirection, space, maxParam, testBothDirections, faceIds)
        return (
            MFloatPointArray([self._hit_point(m, o, d, h, space) for h in hits]),
            MFloatArray([h[0] for h in hits]),
            MIntArray([int(h[1]) for h in hits]),
            MIntArray([int(h[2]) for h in hits]),
            MFloatArray([h[3] for h in hits]),
            MFloatArray([h[4] for h in hits]),
        )

    def _closest(self, point, space):
        m = self._m()
        q = m.to_object(point, space)
        r = _api("mesh.closest", id=m.shape, point=[q.x, q.y, q.z])
        if r is None:
            _fail(status="kFailure", message="Mesh has no faces")
        return m, MPoint(r[0], r[1], r[2]), r[3]

    def getClosestPoint(self, point, space=MSpace.kObject, accelParams=None):
        m, p, f = self._closest(point, space)
        return (p * m.world() if space == MSpace.kWorld else p, f)

    def getClosestNormal(self, point, space=MSpace.kObject, accelParams=None):
        m, _, f = self._closest(point, space)
        return (m.face_normal(f, space), f)

    def getClosestPointAndNormal(self, point, space=MSpace.kObject, accelParams=None):
        m, p, f = self._closest(point, space)
        return (p * m.world() if space == MSpace.kWorld else p, m.face_normal(f, space), f)

    # Building and changing the mesh

    def createInPlace(self, numVertices, numPolygons, vertexArray, polygonCounts, polygonConnects):
        m = self._m()
        if len(vertexArray) != numVertices or len(polygonCounts) != numPolygons:
            return False
        if list(polygonCounts) != list(m.counts) or list(polygonConnects) != list(m.connects):
            # The kernel has no call to replace a node's topology; the points still go when the shape is the same.
            return False
        self.setPoints(MPointArray(vertexArray))
        return True

    def copyInPlace(self, source):
        if not isinstance(source, MFnMesh):
            source = MFnMesh(source)
        mine, other = self._m(), source._m()
        if mine.num_vertices != other.num_vertices or list(mine.counts) != list(other.counts) or list(mine.connects) != list(other.connects):
            return False
        self.setPoints(MPointArray([MPoint(other.points[i * 3], other.points[i * 3 + 1], other.points[i * 3 + 2]) for i in range(other.num_vertices)]))
        for name in source.getUVSetNames():
            if name not in self.getUVSetNames():
                self.createUVSet(name)
            ids, uvs = _corner_uv_ids(source, name)
            _assign_corner_uv(self, list(enumerate(ids)), name)
            self.setUVs(MFloatArray(uvs[0::2]), MFloatArray(uvs[1::2]), name)
        for name in source.getColorSetNames():
            if name not in self.getColorSetNames():
                _make_color_set(self, name)
            vals = _corner_colors(source, name)
            _write_corner_colors(self, list(enumerate(vals)), name)
        return True

    def copy(self, source, parentOrOwner=None):
        if isinstance(source, MFnMesh):
            name = source._nm()
        elif isinstance(source, MObject):
            name = _api("node.info", id=_check_node(source))["path"]
        else:
            name = str(source)
        made = _cmds.duplicate(name, rr=True)
        made = made[0] if isinstance(made, list) else made
        node = _node_id_named(made)
        info = _api("node.info", id=node)
        shape = node if "shape" in info["chain"] else _shape_below(node, "mesh")
        return _node_object(shape)

    def addPolygon(self, vertexArray, mergeVertices=True, pointTolerance=None, parentOrOwner=None, loopCounts=None, faceIndex=None):
        # 1.0 spells an extra face index before the merge flags; accept both orders.
        if isinstance(mergeVertices, int) and not isinstance(mergeVertices, bool):
            # addPolygon(points, faceIndex): the second argument is where the new face's index goes.
            faceIndex, mergeVertices = mergeVertices, True
        if pointTolerance is None:
            pointTolerance = self.kPointTolerance
        before = self.numPolygons()
        pts = [list(_p3(p)) for p in vertexArray]
        if not pts:
            _fail(status="kFailure", message="A polygon needs points")
        self._flush_for_edit()
        _cmds.polyAppend(self._nm(), p=pts)
        f = before
        if mergeVertices:
            m = self._m()
            a, b = m.face(f)
            ids = sorted(set(m.connects[a:b]))
            if ids:
                try:
                    _cmds.polyMergeVertex(_component_paths(self, "vtx", ids), distance=float(pointTolerance))
                except RuntimeError:
                    pass
        if faceIndex is not None:
            _put_arg(faceIndex, f)
        return self.object()

    def addHoles(self, faceIndex, vertexArray, loopCounts, mergeVertices=True, pointTolerance=None):
        m = self._m()
        m.face(faceIndex)
        loops = [int(c) for c in loopCounts]
        if sum(loops) != len(vertexArray):
            return False
        holes = _mesh_facts(self)["holes"].setdefault(int(faceIndex), [])
        at = 0
        for count in loops:
            holes.append([_p3(p) for p in vertexArray[at : at + count]])
            at += count
        return True

    def getHoles(self, holeInfoArray=None, holeVertexArray=None):
        holes = _mesh_facts(self)["holes"]
        info, verts = [], []
        for f in sorted(holes):
            info.append(f)
            info.append(len(holes[f]))
            for loop in holes[f]:
                info.append(len(loop))
                verts.extend(loop)
        if holeInfoArray is not None:
            _fill_int(holeInfoArray, info)
            if holeVertexArray is not None:
                _fill_points(holeVertexArray, verts)
            return len(holes)
        return (MIntArray(info), MPointArray(verts))

    def deleteFace(self, index, modifier=None):
        _modifier_queue(modifier, lambda: _cmds.polyDelFacet("%s.f[%d]" % (self._nm(), int(index))))
        return self

    def deleteEdge(self, index, modifier=None):
        _modifier_queue(modifier, lambda: _cmds.polyDelEdge("%s.e[%d]" % (self._nm(), int(index)), cleanVertices=True))
        return self

    def deleteVertex(self, index, modifier=None):
        _modifier_queue(modifier, lambda: _cmds.polyDelVertex("%s.vtx[%d]" % (self._nm(), int(index))))
        return self

    def collapseFaces(self, faceList):
        if faceList:
            _cmds.polyCollapseFacet(_component_paths(self, "f", faceList))
        return self

    def collapseEdges(self, edgeList):
        if edgeList:
            _cmds.polyCollapseEdge(_component_paths(self, "e", edgeList))
        return self

    def subdivideFaces(self, faceList, divisionCount=1):
        if faceList:
            _cmds.polySubdivideFacet(_component_paths(self, "f", faceList), divisions=int(divisionCount))
        return self

    def subdivideEdges(self, edgeList, divisionCount=1):
        if edgeList:
            _cmds.polySubdivideEdge(_component_paths(self, "e", edgeList), divisions=int(divisionCount))
        return self

    def extrudeFaces(self, faceList, extrusionCount=1, translation=None, extrudeTogether=False, thickness=0.0, offset=0.0):
        kw = {"divisions": int(extrusionCount), "keepFacesTogether": bool(extrudeTogether), "thickness": float(thickness), "offset": float(offset)}
        if translation is not None:
            kw["translate"] = list(_p3(translation))
        _cmds.polyExtrudeFacet(_component_paths(self, "f", faceList), **kw)
        return self

    def extrudeEdges(self, edgeList, extrusionCount=1, translation=None, extrudeTogether=False, thickness=0.0, offset=0.0):
        kw = {"divisions": int(extrusionCount), "keepFacesTogether": bool(extrudeTogether), "thickness": float(thickness), "offset": float(offset)}
        if translation is not None:
            kw["translate"] = list(_p3(translation))
        _cmds.polyExtrudeEdge(_component_paths(self, "e", edgeList), **kw)
        return self

    def duplicateFaces(self, faceList, translation=None):
        kw = {"dup": True}
        if translation is not None:
            kw["translate"] = list(_p3(translation))
        _cmds.polyChipOff(_component_paths(self, "f", faceList), **kw)
        return self

    def extractFaces(self, faceList, translation=None):
        faces = sorted({int(f) for f in faceList}, reverse=True)
        kw = {"dup": True}
        if translation is not None:
            kw["translate"] = list(_p3(translation))
        _cmds.polyChipOff(_component_paths(self, "f", faces), **kw)
        for f in faces:
            _cmds.polyDelFacet("%s.f[%d]" % (self._nm(), f))
        return self

    def split(self, placements, edgeList, edgeFactors, internalPoints):
        pairs = list(zip(edgeList, edgeFactors))
        for i, (e, factor) in enumerate(pairs):
            if not 0.0 <= float(factor) <= 1.0:
                _fill_int_item(placements, i, self.kInvalid)
                continue
            try:
                _cmds.polySplit("%s.e[%d]" % (self._nm(), int(e)), ep=[int(e), float(factor)])
                _fill_int_item(placements, i, self.kOnEdge)
            except RuntimeError:
                _fill_int_item(placements, i, self.kInvalid)
        return self

    def booleanOp(self, op, mesh1, mesh2):
        return self._boolean(op, [mesh1, mesh2], False)

    def booleanOps(self, op, meshes, useLegacy=False):
        return self._boolean(op, meshes, bool(useLegacy))

    def _boolean(self, op, meshes, legacy):
        names = [m._nm() if isinstance(m, MFnMesh) else _api("node.info", id=_check_node(m))["path"] for m in meshes]
        if not names:
            return False
        try:
            made = _cmds.polyCBoolOp(*names, operation=int(op), useCarveBooleans=bool(legacy))
        except RuntimeError:
            return False
        made = made[0] if isinstance(made, list) else made
        node = _node_id_named(made)
        info = _api("node.info", id=node)
        shape = node if "shape" in info["chain"] else _shape_below(node, "mesh")
        result = MFnMesh(_node_object(shape))
        # The result is a new node; this function set keeps its own mesh and takes the result's arrays when they fit.
        if result.numVertices() == self.numVertices() and list(result._m().counts) == list(self._m().counts):
            self.copyInPlace(result)
        return self

    def generateSmoothMesh(self, parentOrOwner=None, options=None):
        opts = options if isinstance(options, MMeshSmoothOptions) else MMeshSmoothOptions()
        kw = {
            "divisions": int(opts.divisions), "method": int(opts.method),
            "keepBorder": bool(opts.keepBorder), "keepHardEdge": bool(opts.keepHardEdges),
            "propagateEdgeHardness": bool(opts.propagateEdgeHardness), "keepMapBorders": int(opts.keepMapBorders),
            "smoothUVs": bool(opts.smoothUVs), "subdivisionLevels": int(opts.subdivisionLevels),
        }
        made = _cmds.polySmooth(self._nm(), **kw)
        made = made[0] if isinstance(made, list) else made
        node = _node_id_named(made)
        info = _api("node.info", id=node)
        shape = node if "shape" in info["chain"] else _shape_below(node, "mesh")
        return _node_object(shape)

    def getSmoothMeshDisplayOptions(self, options=None):
        st = _mesh_facts(self)["smooth"]
        out = options if isinstance(options, MMeshSmoothOptions) else MMeshSmoothOptions()
        out._v.update(st)
        return None if options is not None else out

    def setSmoothMeshDisplayOptions(self, options):
        st = _mesh_facts(self)["smooth"]
        st.update(options._v if isinstance(options, MMeshSmoothOptions) else dict(options))
        return self

    def setCheckSamePointTwice(self, check=True):
        _mesh_facts(self)["twice"] = bool(check)

    def getCheckSamePointTwice(self):
        return _mesh_facts(self)["twice"]

    def updateSurface(self):
        _flush_points()
        _mesh_cache.pop(self._id(), None)
        return self

    # Raw arrays, triangulation and component names

    def getRawPoints(self):
        m = self._m()
        return MFloatArray(m.points)

    def getRawDoublePoints(self):
        return MDoubleArray(self._m().points)

    def getRawNormals(self):
        return MFloatArray(self._m().corner_normals)

    def getTriangleOffsets(self):
        m = self._m()
        counts = [max(0, len(m.face_vertices(f)) - 2) for f in range(m.num_faces)]
        offsets, at = [], 0
        for c in counts:
            offsets.append(at)
            at += c
        return (MIntArray(counts), MIntArray(offsets))

    @staticmethod
    def polyTriangulate(points, holes=None, outerPointsCount=None, normals=None, triangles=None):
        pts = [_p3(p) for p in points]
        outer = len(pts) if outerPointsCount is None else int(outerPointsCount)
        made = _cmds.polyCreateFacet(p=pts[:outer])
        name = made[0] if isinstance(made, list) else made
        try:
            _cmds.polyTriangulate(name)
            counts, verts = MFnMesh(_shape_object_named(name)).getTriangles()
            ids = list(verts)
        finally:
            try:
                _cmds.delete(name)
            except RuntimeError:
                pass
        if triangles is not None:
            _fill_int(triangles, ids)
            return len(ids)
        return (MIntArray([(outer - 2) if outer >= 3 else 0]), MIntArray(ids))

    @staticmethod
    def componentTypeName(compType):
        names = {
            MFn.kMeshVertComponent: "vertex", MFn.kMeshEdgeComponent: "edge", MFn.kMeshPolygonComponent: "face",
            MFn.kMeshVtxFaceComponent: "vtxFace", MFn.kMeshMapComponent: "uv",
        }
        return names.get(compType, "")

    @staticmethod
    def componentTypeFromName(assocName):
        names = {
            "vertex": MFn.kMeshVertComponent, "vtx": MFn.kMeshVertComponent, "edge": MFn.kMeshEdgeComponent,
            "face": MFn.kMeshPolygonComponent, "facet": MFn.kMeshPolygonComponent,
            "vtxFace": MFn.kMeshVtxFaceComponent, "uv": MFn.kMeshMapComponent,
        }
        return names.get(str(assocName), MFn.kInvalid)

    # Normals that are locked or set by hand

    def setNormals(self, normals, space=MSpace.kObject):
        m = self._m()
        st = _mesh_facts(self)
        for c, n in enumerate(normals):
            f, local = _corner_face(m, c)
            if f >= 0:
                v = m.connects[c]
                st["locked_face"].add((f, v))
                _cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), f, v), xyz=list(_p3(n)), freezeNormal=True)
        _mesh_cache.pop(self._id(), None)
        return self

    def setVertexNormal(self, normal, vertexIndex, space=MSpace.kObject, modifier=None):
        def do():
            _mesh_facts(self)["locked"].add(int(vertexIndex))
            _cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(vertexIndex)), xyz=list(_p3(normal)), freezeNormal=True)
            _mesh_cache.pop(self._id(), None)
        _modifier_queue(modifier, do)
        return self

    def setVertexNormals(self, normalArray, vertexList, space=MSpace.kObject, modifier=None):
        def do():
            for i, v in zip(vertexList, normalArray):
                _mesh_facts(self)["locked"].add(int(i))
                _cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(i)), xyz=list(_p3(v)), freezeNormal=True)
            _mesh_cache.pop(self._id(), None)
        _modifier_queue(modifier, do)
        return self

    def setFaceVertexNormal(self, normal, faceIndex, vertexIndex, space=MSpace.kObject, modifier=None):
        def do():
            _mesh_facts(self)["locked_face"].add((int(faceIndex), int(vertexIndex)))
            _cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(faceIndex), int(vertexIndex)), xyz=list(_p3(normal)), freezeNormal=True)
            _mesh_cache.pop(self._id(), None)
        _modifier_queue(modifier, do)
        return self

    def setFaceVertexNormals(self, normalArray, faceList, vertexList, space=MSpace.kObject):
        st = _mesh_facts(self)
        for n, f, v in zip(normalArray, faceList, vertexList):
            st["locked_face"].add((int(f), int(v)))
            _cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), xyz=list(_p3(n)), freezeNormal=True)
        _mesh_cache.pop(self._id(), None)
        return self

    def _normal_keys(self, faceList=None, vertexList=None):
        if faceList is None:
            return [(None, int(v)) for v in vertexList]
        return [(int(f), int(v)) for f, v in zip(faceList, vertexList)]

    def lockVertexNormals(self, vertexList):
        st = _mesh_facts(self)
        for v in vertexList:
            st["locked"].add(int(v))
            _cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(v)), freezeNormal=True)
        return self

    def unlockVertexNormals(self, vertexList):
        st = _mesh_facts(self)
        for v in vertexList:
            st["locked"].discard(int(v))
            _cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(v)), unFreezeNormal=True)
        return self

    def lockFaceVertexNormals(self, faceList, vertexList):
        st = _mesh_facts(self)
        for f, v in zip(faceList, vertexList):
            st["locked_face"].add((int(f), int(v)))
            _cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), freezeNormal=True)
        return self

    def unlockFaceVertexNormals(self, faceList, vertexList):
        st = _mesh_facts(self)
        for f, v in zip(faceList, vertexList):
            st["locked_face"].discard((int(f), int(v)))
            _cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), unFreezeNormal=True)
        return self

    def isNormalLocked(self, normalId):
        st = _mesh_facts(self)
        m = self._m()
        f, local = _corner_face(m, int(normalId))
        v = m.connects[int(normalId)] if f >= 0 else -1
        return (f, v) in st["locked_face"] or v in st["locked"]

    # Tangents and binormals

    def getTangentId(self, faceIndex, vertexIndex):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        return m.tangent_ids()[c]

    def getTangents(self, normals=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        t = m.tangents(uvSet)
        out = MFloatVectorArray()
        for c in range(m.num_corners):
            if c * 4 + 3 > len(t):
                break
            v = MVector(t[c * 4], t[c * 4 + 1], t[c * 4 + 2])
            if space == MSpace.kWorld:
                v = v.transformAsNormal(m.world()).normal()
            list.append(out, MFloatVector(v))
        if normals is not None:
            _fill_vectors(normals, out)
            return None
        return out

    def getFaceVertexTangent(self, faceIndex, vertexIndex, tangent=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        t = m.tangent_at(c, uvSet)
        if t is None:
            return None
        v = m.dir_out(t[0], t[1], t[2], space)
        if tangent is not None:
            _copy_arg(tangent, v)
            return None
        return v

    def getFaceVertexTangents(self, faceIndex, tangents=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        a, b = m.face(int(faceIndex))
        out = MFloatVectorArray()
        for c in range(a, b):
            t = m.tangent_at(c, uvSet)
            v = MVector(0, 0, 0) if t is None else m.dir_out(t[0], t[1], t[2], space)
            list.append(out, MFloatVector(v))
        if tangents is not None:
            _fill_vectors(tangents, out)
            return None
        return out

    def getBinormals(self, normals=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        out = MFloatVectorArray()
        t = m.tangents(uvSet)
        for c in range(m.num_corners):
            if c * 4 + 3 > len(t):
                break
            tangent = MVector(t[c * 4], t[c * 4 + 1], t[c * 4 + 2])
            n = m.corner_normal(c)
            b = (n ^ tangent) * t[c * 4 + 3]
            if space == MSpace.kWorld:
                b = b.transformAsNormal(m.world()).normal()
            list.append(out, MFloatVector(b))
        if normals is not None:
            _fill_vectors(normals, out)
            return None
        return out

    def getFaceVertexBinormal(self, faceIndex, vertexIndex, normal=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        t = m.tangent_at(c, uvSet)
        if t is None:
            return None
        b = (m.corner_normal(c) ^ MVector(t[0], t[1], t[2])) * t[3]
        if space == MSpace.kWorld:
            b = b.transformAsNormal(m.world()).normal()
        if normal is not None:
            _copy_arg(normal, b)
            return None
        return b

    def getFaceVertexBinormals(self, faceIndex, normals=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        a, b = m.face(int(faceIndex))
        out = MFloatVectorArray()
        for c in range(a, b):
            t = m.tangent_at(c, uvSet)
            n = m.corner_normal(c)
            v = MVector(0, 0, 0) if t is None else (n ^ MVector(t[0], t[1], t[2])) * t[3]
            if space == MSpace.kWorld:
                v = v.transformAsNormal(m.world()).normal()
            list.append(out, MFloatVector(v))
        if normals is not None:
            _fill_vectors(normals, out)
            return None
        return out

    def isRightHandedTangent(self, tangentId, uvSetName=None):
        m = self._m()
        t = m.tangents(uvSetName)
        if 0 <= tangentId < len(t) // 4:
            return t[tangentId * 4 + 3] >= 0.0
        return False

    # Edges, creases and invisible faces

    def isEdgeSmooth(self, edgeId):
        return not _edge_is_hard(self._id(), int(edgeId))

    def setEdgeSmoothing(self, edgeId, smooth=True):
        if smooth:
            _cmds.polySoftEdge("%s.e[%d]" % (self._nm(), int(edgeId)), angle=180.0)
        else:
            _cmds.polySoftEdge("%s.e[%d]" % (self._nm(), int(edgeId)), angle=0.0)
        return self

    def setEdgeSmoothings(self, edgeIds, smooths):
        if isinstance(smooths, int):
            _cmds.polySoftEdge(_component_paths(self, "e", edgeIds), angle=180.0 if smooths else 0.0)
            return self
        smooth = [i for i, s in zip(edgeIds, smooths) if s]
        hard = [i for i, s in zip(edgeIds, smooths) if not s]
        if smooth:
            _cmds.polySoftEdge(_component_paths(self, "e", smooth), angle=180.0)
        if hard:
            _cmds.polySoftEdge(_component_paths(self, "e", hard), angle=0.0)
        return self

    def cleanupEdgeSmoothing(self):
        # A hard edge whose two faces meet flat is smooth again.
        hard = set(_edge_state(self._id()).get("hard", []))
        m = self._m()
        ids = [e for e in sorted(hard) if _edge_angle(m, e) < 1e-6]
        if ids:
            _cmds.polySoftEdge(_component_paths(self, "e", ids), angle=180.0)
        return self

    def getCreaseEdges(self):
        pairs = _edge_state(self._id()).get("crease", [])
        return (MIntArray([int(p[0]) for p in pairs]), MDoubleArray([float(p[1]) for p in pairs]))

    def setCreaseEdges(self, edgeIds, creaseData):
        _cmds.polyCrease(_component_paths(self, "e", edgeIds), value=list(creaseData), operation=0)
        return self

    def getCreaseVertices(self):
        verts = _mesh_facts(self).setdefault("crease_vertices", {})
        return (MIntArray(sorted(verts)), MDoubleArray([verts[v] for v in sorted(verts)]))

    def setCreaseVertices(self, vertexIds, creaseData):
        verts = _mesh_facts(self).setdefault("crease_vertices", {})
        for v, d in zip(vertexIds, creaseData):
            if d:
                verts[int(v)] = float(d)
            else:
                verts.pop(int(v), None)
        try:
            _cmds.polyCrease(_component_paths(self, "vtx", vertexIds), vertexValue=list(creaseData), operation=0)
        except RuntimeError:
            pass
        return self

    def getInvisibleFaces(self):
        m = self._m()
        out = []
        for f in range(m.num_faces):
            try:
                hidden = _cmds.polyHole("%s.f[%d]" % (self._nm(), f), q=True, assignHole=True)
            except RuntimeError:
                hidden = False
            if hidden:
                out.append(f)
        return MIntArray(out)

    def setInvisibleFaces(self, faceIds, makeVisible=False):
        ids = [int(f) for f in faceIds]
        if not ids:
            return self
        _cmds.polyHole(_component_paths(self, "f", ids), assignHole=not makeVisible)
        return self

    # Intersection cache bookkeeping

    @staticmethod
    def globalIntersectionAcceleratorsInfo():
        return ""

    @staticmethod
    def clearGlobalIntersectionAcceleratorInfo():
        return None

    def cachedIntersectionAcceleratorInfo(self):
        return _mesh_facts(self)["accel"]

    def freeCachedIntersectionAccelerator(self):
        _mesh_facts(self)["accel"] = ""
        return self

    def sortIntersectionFaceTriIds(self, faceIds, triIds):
        pairs = sorted(zip(list(faceIds), list(triIds)))
        _fill_int(faceIds, [p[0] for p in pairs])
        _fill_int(triIds, [p[1] for p in pairs])
        return self

    def intersect(self, raySource, rayDirection, points, tolerance=1e-10, space=MSpace.kObject, polygonIds=None):
        hit_points, params, faces, tris, b1, b2 = self.allIntersections(
            raySource, rayDirection, space, 1e30, False, None, None, False, None, True, tolerance
        )
        _fill_points(points, list(hit_points))
        if polygonIds is not None:
            _fill_int(polygonIds, list(faces))
        return len(hit_points) > 0

    # Metadata: the kernel has no association store behind a mesh, so these keep the documented empty answer.

    def metadata(self):
        return None

    def setMetadata(self, associations):
        return False

    def validateMetadata(self, errors=None):
        if errors is not None:
            if isinstance(errors, list):
                errors[:] = []
            else:
                _put_arg(errors, "")
        return True

    # Colour sets

    def getColorSetNames(self, arr=None):
        names = list(self._m().colors()["sets"])
        if arr is not None:
            _fill_arg(arr, names)
            return None
        return names

    def getCurrentColorSetName(self, instance=-1):
        name = self._m().colors()["current"]
        return name or ""

    def currentColorSetName(self, instance=-1):
        return self.getCurrentColorSetName(instance)

    def setCurrentColorSetName(self, name, modifier=None, currentSelection=None):
        def do():
            _cmds.polyColorSet(self._nm(), currentColorSet=True, colorSet=name)
        _modifier_queue(modifier, do)
        return self

    def createColorSet(self, name=None, modifier=None, instances=None):
        set_name = name or "colorSet1"
        def do():
            _make_color_set(self, set_name)
            _set_color_meta(self, set_name)
        _modifier_queue(modifier, do)
        return set_name

    def createColorSetWithName(self, colorSetName, modifier=None, instances=None, representation=None, clamped=None):
        def do():
            _make_color_set(self, colorSetName)
            _set_color_meta(self, colorSetName, rep=int(representation or self.kRGBA), clamped=True if clamped is None else bool(clamped))
        _modifier_queue(modifier, do)
        return colorSetName

    def deleteColorSet(self, colorSetName, modifier=None, currentSelection=None):
        def do():
            _cmds.polyColorSet(self._nm(), delete=True, colorSet=colorSetName)
            _mesh_facts(self)["color"].pop(colorSetName, None)
        _modifier_queue(modifier, do)
        return self

    def getColorSetFamilyNames(self, familyNames=None):
        # The kernel's colour sets are one family; a family is recorded here only when a script names one.
        names = sorted({m.get("family", "") for m in _mesh_facts(self)["color"].values() if m.get("family")})
        if familyNames is not None:
            _fill_arg(familyNames, names)
            return None
        return names

    def getColorSetsInFamily(self, familyName, setNames=None):
        got = [n for n, m in _mesh_facts(self)["color"].items() if m.get("family", "") == familyName]
        if setNames is not None:
            _fill_arg(setNames, got)
            return None
        return got

    def isColorSetPerInstance(self, name):
        return False

    def getAssociatedColorSetInstances(self, setName, instances=None):
        if instances is not None:
            _fill_int(instances, [0])
            return None
        return MIntArray([0])

    def isColorClamped(self, colorSet):
        return _mesh_facts(self)["color"].get(colorSet, {}).get("clamped", True)

    def setIsColorClamped(self, colorSet, clamped):
        _set_color_meta(self, colorSet, clamped=bool(clamped))
        return self

    def getColorRepresentation(self, colorSet):
        return _mesh_facts(self)["color"].get(colorSet, {}).get("rep", self.kRGBA)

    def hasColorChannels(self, colorSet):
        return bool(_corner_colors(self, colorSet))

    def hasAlphaChannels(self, colorSet):
        if self.getColorRepresentation(colorSet) == self.kRGBA:
            return True
        return any(v[3] != 1.0 for v in _corner_colors(self, colorSet))

    def numColors(self, colorSet=""):
        name = colorSet or self.getCurrentColorSetName()
        if not name or not _set_exists(self, name):
            return 0
        return len(_corner_colors(self, name))

    @property
    def numColorSets(self):
        return _CInt(len(self.getColorSetNames()))

    @property
    def isNumColorSets(self):
        return _CInt(len(self.getColorSetNames()))

    def getColors(self, colors=None, colorSet=None, defaultUnsetColor=None):
        values = _corner_colors(self, colorSet or "")
        out = MColorArray([MColor(v) for v in values])
        if colors is not None:
            _fill_arg(colors, out)
            return None
        return out

    def getFaceVertexColors(self, colors=None, colorSet=None, defaultUnsetColor=None):
        return self.getColors(colors, colorSet, defaultUnsetColor)

    def getVertexColors(self, colors=None, colorSet=None, defaultUnsetColor=None):
        m = self._m()
        values = _corner_colors(self, colorSet or "")
        out = MColorArray()
        for v in range(m.num_vertices):
            first = None
            for f in m.vertex_faces()[v]:
                a, b = m.face(f)
                for c in range(a, b):
                    if m.connects[c] == v:
                        first = c
                        break
                if first is not None:
                    break
            list.append(out, MColor(values[first]) if first is not None and first < len(values) else MColor(1, 1, 1, 1))
        if colors is not None:
            _fill_arg(colors, out)
            return None
        return out

    def getColorIndex(self, faceIndex, localVertexIndex, colorIndex=None, colorSet=None):
        # The kernel keeps one colour per face corner, so a colour's id is its corner in face order.
        m = self._m()
        a, b = m.face(int(faceIndex))
        if not 0 <= int(localVertexIndex) < b - a:
            _fail(message="No such vertex on the polygon")
        i = a + int(localVertexIndex)
        if colorIndex is not None:
            _put_arg(colorIndex, i)
            return None
        return i

    def getFaceVertexColorIndex(self, faceIndex, localVertexIndex, colorIndex=None, colorSet=None):
        return self.getColorIndex(faceIndex, localVertexIndex, colorIndex, colorSet)

    def getColor(self, colorId, color=None, colorSet=None, defaultUnsetColor=None):
        values = _corner_colors(self, colorSet or "")
        i = int(colorId)
        value = MColor(values[i]) if 0 <= i < len(values) else MColor(defaultUnsetColor) if defaultUnsetColor is not None else MColor(0, 0, 0, 1)
        if color is not None:
            _copy_arg(color, value)
            return None
        return value

    def setColor(self, colorId, color, colorSet=None, representation=None):
        _write_corner_colors(self, [(int(colorId), _p4(color))], colorSet or "")
        return self

    def setColors(self, colors, colorSet=None, representation=None):
        _write_corner_colors(self, list(enumerate(_p4(c) for c in colors)), colorSet or "")
        return self

    def setSomeColors(self, colorIds, colors, colorSet=None, representation=None):
        _write_corner_colors(self, [(int(i), _p4(c)) for i, c in zip(colorIds, colors)], colorSet or "")
        return self

    def setFaceColor(self, color, index, representation=None):
        _set_component_colors(self, [index], _p4(color))
        return self

    def setFaceColors(self, colors, faceList, representation=None):
        for f, c in zip(faceList, colors):
            _set_component_colors(self, [f], _p4(c))
        return self

    def setVertexColor(self, color, index, modifier=None, representation=None):
        m = self._m()
        corners = []
        for f in m.vertex_faces()[int(index)]:
            a, b = m.face(f)
            corners.extend(c for c in range(a, b) if m.connects[c] == int(index))
        _write_corner_colors(self, [(c, _p4(color)) for c in corners])
        return self

    def setVertexColors(self, colors, vertexList, modifier=None, representation=None):
        for v, c in zip(vertexList, colors):
            self.setVertexColor(c, v, modifier=modifier)
        return self

    def setFaceVertexColor(self, color, faceIndex, vertexIndex, modifier=None, representation=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        _write_corner_colors(self, [(c, _p4(color))])
        return self

    def setFaceVertexColors(self, colors, faceList, vertexList, modifier=None, representation=None):
        for c, f, v in zip(colors, faceList, vertexList):
            self.setFaceVertexColor(c, f, v, modifier=modifier)
        return self

    def assignColor(self, polygonId, vertexIndex, colorId, colorSet=None):
        values = _corner_colors(self, colorSet or "")
        i = int(colorId)
        if not 0 <= i < len(values):
            return False
        m = self._m()
        c = m.corner(int(polygonId), int(vertexIndex))
        _write_corner_colors(self, [(c, tuple(values[i]))], colorSet or "")
        return True

    def assignColors(self, colorIds, colorSet=None):
        values = _corner_colors(self, colorSet or "")
        pairs = [(i, tuple(values[int(cid)])) for i, cid in enumerate(colorIds) if 0 <= int(cid) < len(values)]
        _write_corner_colors(self, pairs, colorSet or "")
        return self

    def clearColors(self, colorSet=None):
        n = self.numColors(colorSet or "")
        _write_corner_colors(self, [(i, (1.0, 1.0, 1.0, 1.0)) for i in range(n)], colorSet or "")
        return self

    def removeFaceColors(self, faceList):
        m = self._m()
        pairs = []
        for f in faceList:
            a, b = m.face(int(f))
            pairs.extend((c, (1.0, 1.0, 1.0, 1.0)) for c in range(a, b))
        _write_corner_colors(self, pairs)
        return self

    def removeVertexColors(self, vertexList):
        m = self._m()
        pairs = []
        for v in vertexList:
            for f in m.vertex_faces()[int(v)]:
                a, b = m.face(f)
                pairs.extend((c, (1.0, 1.0, 1.0, 1.0)) for c in range(a, b) if m.connects[c] == int(v))
        _write_corner_colors(self, pairs)
        return self

    def removeFaceVertexColors(self, faceList, vertexList):
        m = self._m()
        pairs = []
        for f, v in zip(faceList, vertexList):
            c = m.corner(int(f), int(v))
            pairs.append((c, (1.0, 1.0, 1.0, 1.0)))
        _write_corner_colors(self, pairs)
        return self

    def displayColors(self):
        if _mesh_facts(self)["display_colors"] is not None:
            return _mesh_facts(self)["display_colors"]
        try:
            return bool(_cmds.getAttr(self._nm() + ".displayColors"))
        except RuntimeError:
            return False

    def setDisplayColors(self, enable):
        _mesh_facts(self)["display_colors"] = bool(enable)
        try:
            _cmds.setAttr(self._nm() + ".displayColors", bool(enable))
        except RuntimeError:
            pass
        return self

    def getConnectedShaders(self, instanceNumber=0, shaders=None, indices=None):
        found = _cmds.listConnections(self._nm(), type="shadingEngine") or []
        objs = MObjectArray([_node_object(_node_id_named(s)) for s in dict.fromkeys(found)])
        idx = MIntArray([0] * len(objs))
        if shaders is not None:
            _fill_arg(shaders, objs)
            if indices is not None:
                _fill_int(indices, idx)
            return None
        return (objs, idx)

    # UV sets and values

    def getUVSetFamilyNames(self, familyNames=None):
        names = sorted({m.get("family", "") for m in _mesh_facts(self)["uv"].values() if m.get("family")})
        if familyNames is not None:
            _fill_arg(familyNames, names)
            return None
        return names

    def getUVSetsInFamily(self, familyName, setNames=None):
        got = [n for n, m in _mesh_facts(self)["uv"].items() if m.get("family", "") == familyName]
        if setNames is not None:
            _fill_arg(setNames, got)
            return None
        return got

    def isUVSetPerInstance(self, name):
        return False

    def getAssociatedUVSetInstances(self, uvSetName, instances=None):
        if instances is not None:
            _fill_int(instances, [0])
            return None
        return MIntArray([0])

    def getAssociatedUVSetTextures(self, uvSetName, textures=None):
        # A UV set is a mesh layer here; no texture placement node points back at it.
        out = MObjectArray()
        if textures is not None:
            _fill_arg(textures, out)
            return None
        return out

    def getFaceUVSetNames(self, polygonId, setNames=None):
        self._m().face(int(polygonId))
        got = [self.getCurrentUVSetName()]
        if setNames is not None:
            _fill_arg(setNames, got)
            return None
        return got

    def copyUVSetWithName(self, fromName, toName, modifier=None):
        def do():
            _cmds.polyUVSet(self._nm(), copy=True, uvSet=fromName, newUVSet=toName)
        _modifier_queue(modifier, do)
        return toName

    def setUV(self, uvId, u, v, uvSet=None):
        name = uvSet or self.getCurrentUVSetName()
        ids, uvs = _corner_uv_ids(self, name)
        i = int(uvId)
        while len(uvs) <= i * 2 + 1:
            uvs.extend((0.0, 0.0))
        uvs[i * 2], uvs[i * 2 + 1] = float(u), float(v)
        if len(ids) == len(uvs) // 2:
            _cmds.setMeshUVs(self._nm(), u=uvs[0::2], v=uvs[1::2])
        else:
            self._uv_pending = (uvs[0::2], uvs[1::2])
        _mesh_cache.pop(self._id(), None)
        return self

    def getUV(self, uvId, uvSet=None):
        other = self._other_set(uvSet or "")
        if other is not None:
            uvs = other[1]
        else:
            uvs = self._m().map_uvs
        i = int(uvId)
        if not 0 <= i * 2 + 1 < len(uvs):
            _fail(status="kFailure", message="UV index out of range")
        return (uvs[i * 2], uvs[i * 2 + 1])

    def setSomeUVs(self, uvIds, uArray, vArray, uvSet=None):
        ids, uvs = _corner_uv_ids(self, uvSet or "")
        for i, u, v in zip(uvIds, uArray, vArray):
            k = int(i)
            while len(uvs) <= k * 2 + 1:
                uvs.extend((0.0, 0.0))
            uvs[k * 2], uvs[k * 2 + 1] = float(u), float(v)
        if len(ids) == len(uvs) // 2:
            _cmds.setMeshUVs(self._nm(), u=uvs[0::2], v=uvs[1::2])
        else:
            self._uv_pending = (uvs[0::2], uvs[1::2])
        _mesh_cache.pop(self._id(), None)
        return self

    def assignUV(self, polygonId, vertexIndex, uvId, uvSet=None):
        m = self._m()
        c = m.corner(int(polygonId), int(vertexIndex))
        _assign_corner_uv(self, [(c, int(uvId))], uvSet or "")
        return self

    def clearUVs(self, uvSet=None):
        name = uvSet or self.getCurrentUVSetName()
        n = _uv_count(self, name)
        _cmds.setMeshUVs(self._nm(), u=[0.0] * n, v=[0.0] * n)
        _mesh_cache.pop(self._id(), None)
        return self

    def getClosestUVs(self, toThisUVPoint, uvIds=None, uvSet=None):
        u, v = float(toThisUVPoint[0]), float(toThisUVPoint[1])
        ids, uvs = _corner_uv_ids(self, uvSet or "")
        best = None
        order = []
        for i in range(len(uvs) // 2):
            d = (uvs[i * 2] - u) ** 2 + (uvs[i * 2 + 1] - v) ** 2
            order.append((d, i))
        order.sort()
        for d, i in order:
            if best is None or d <= best + 1e-12:
                best = d
            elif best is not None:
                break
        got = [i for d, i in order if d <= (best if best is not None else 0.0) + 1e-12]
        if uvIds is not None:
            _fill_int(uvIds, got)
            return None
        return MIntArray(got)

    def intersectFaceAtUV(self, toThisUVPoint, uvSet=None):
        u, v = float(toThisUVPoint[0]), float(toThisUVPoint[1])
        m = self._m()
        for f in range(m.num_faces):
            a, b = m.face(f)
            if b - a < 3:
                continue
            for t in range(1, b - a - 1):
                u0, v0 = m.uv_of_corner(a)
                u1, v1 = m.uv_of_corner(a + t)
                u2, v2 = m.uv_of_corner(a + t + 1)
                d = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0)
                if d == 0.0:
                    continue
                s1 = ((u - u0) * (v2 - v0) - (u2 - u0) * (v - v0)) / d
                s2 = ((u1 - u0) * (v - v0) - (u - u0) * (v1 - v0)) / d
                if s1 >= -1e-7 and s2 >= -1e-7 and s1 + s2 <= 1.0 + 1e-7:
                    return f
        return -1

    def getPointsAtUV(self, polygonIds, points, uvPoint, space=MSpace.kObject, uvSet=None, tolerance=0.0):
        u, v = float(uvPoint[0]), float(uvPoint[1])
        ids, pts = [], []
        for f in range(self._m().num_faces):
            try:
                p = self.getPointAtUV(f, u, v, space, uvSet or "", tolerance)
            except RuntimeError:
                continue
            ids.append(f)
            pts.append(p)
        _fill_int(polygonIds, ids)
        _fill_points(points, pts)
        return None

    def _uv_at_face_point(self, f, point):
        m = self._m()
        a, b = m.face(int(f))
        for t in range(1, b - a - 1):
            c0, c1, c2 = a, a + t, a + t + 1
            p0, p1, p2 = m.point(m.connects[c0]), m.point(m.connects[c1]), m.point(m.connects[c2])
            e1, e2 = p1 - p0, p2 - p0
            d00, d01, d11 = e1 * e1, e1 * e2, e2 * e2
            den = d00 * d11 - d01 * d01
            if abs(den) < 1e-20:
                continue
            w = point - p0
            d20, d21 = w * e1, w * e2
            s1 = (d11 * d20 - d01 * d21) / den
            s2 = (d00 * d21 - d01 * d20) / den
            if s1 >= -1e-6 and s2 >= -1e-6 and s1 + s2 <= 1.0 + 1e-6:
                u0, v0 = m.uv_of_corner(c0)
                u1, v1 = m.uv_of_corner(c1)
                u2, v2 = m.uv_of_corner(c2)
                return (u0 + (u1 - u0) * s1 + (u2 - u0) * s2, v0 + (v1 - v0) * s1 + (v2 - v0) * s2)
        return None

    def getUVAtPoint(self, pt, uvPoint=None, space=MSpace.kObject, uvSet=None, closestPolygon=None):
        m, p, f = self._closest(pt, space)
        uv = self._uv_at_face_point(f, m.to_object(p, MSpace.kObject) if space == MSpace.kWorld else p)
        if uv is None:
            uv = (0.0, 0.0)
        if closestPolygon is not None:
            _put_arg(closestPolygon, f)
        if uvPoint is not None:
            _fill_arg(uvPoint, uv)
            return None
        return (uv[0], uv[1], f)

    def getAxisAtPoint(self, pt, normal=None, uTangent=None, vTangent=None, space=MSpace.kObject, uvSet=None, closestPolygon=None):
        m, p, f = self._closest(pt, space)
        n = m.face_normal(f, space)
        # The face's first edge gives the u direction, kept square to the normal; v closes the frame.
        vs = m.face_vertices(f)
        p0 = m.point(vs[0], space)
        p1 = m.point(vs[1], space)
        u = (p1 - p0) - n * ((p1 - p0) * n)
        u = u.normal() if u.length() > 1e-12 else MVector(1, 0, 0)
        v = (n ^ u).normal()
        if closestPolygon is not None:
            _put_arg(closestPolygon, f)
        if normal is not None:
            _copy_arg(normal, n)
            _copy_arg(uTangent, u)
            _copy_arg(vTangent, v)
            return None
        return (n, u, v, f)

    def getUvShellsIds(self, uvShellIds=None, uvSet=None):
        ids, uvs = _corner_uv_ids(self, uvSet or "")
        m = self._m()
        parent = list(range(max(1, len(uvs) // 2)))

        def find(x):
            while parent[x] != x:
                parent[x] = parent[parent[x]]
                x = parent[x]
            return x

        def union(a, b):
            ra, rb = find(a), find(b)
            if ra != rb:
                parent[rb] = ra

        for f in range(m.num_faces):
            a, b = m.face(f)
            run = [ids[c] for c in range(a, b)]
            for i in range(1, len(run)):
                if 0 <= run[i - 1] < len(parent) and 0 <= run[i] < len(parent):
                    union(run[i - 1], run[i])
        roots = {}
        out = []
        for i in range(len(parent)):
            r = find(i)
            if r not in roots:
                roots[r] = len(roots)
            out.append(roots[r])
        count = len(roots)
        if uvShellIds is not None:
            _fill_int(uvShellIds, out)
            return count
        return (MIntArray(out), count)

    def isPolygonUVReversed(self, polygonId, uvSet=None):
        m = self._m()
        a, b = m.face(int(polygonId))
        area = 0.0
        for c in range(a, b):
            u0, v0 = m.uv_of_corner(c)
            u1, v1 = m.uv_of_corner(a + (c - a + 1) % (b - a))
            area += u0 * v1 - u1 * v0
        return area < 0.0

    def getPinUVs(self, pinIds=None, pinData=None, uvSet=None):
        ids = _mesh_facts(self)["pin"].get(uvSet or self.getCurrentUVSetName(), {})
        order = sorted(ids)
        values = [ids[i] for i in order]
        if pinIds is not None:
            _fill_int(pinIds, order)
            if pinData is not None:
                _fill_arg(pinData, values)
            return None
        return (MIntArray(order), MDoubleArray(values))

    def setPinUVs(self, pinIds, pinData, uvSet=None):
        name = uvSet or self.getCurrentUVSetName()
        store = _mesh_facts(self)["pin"].setdefault(name, {})
        pairs = list(zip(pinIds, pinData))
        for i, value in pairs:
            store[int(i)] = float(value)
            try:
                _cmds.polyPinUV("%s.map[%d]" % (self._nm(), int(i)), value=float(value), operation=1)
            except RuntimeError:
                pass
        return self

    # Blind data

    def createBlindDataType(self, blindDataId, longNames, shortNames, formatNames):
        longs, shorts, forms = list(longNames), list(shortNames), list(formatNames)
        if not (len(longs) == len(shorts) == len(forms)):
            _fail(message="Blind data names and formats must be the same length")
        host = {"int": "int", "long": "int", "float": "float", "double": "double", "boolean": "boolean", "bool": "boolean", "string": "string", "binary": "binary"}
        kinds = [host.get(str(f), "double") for f in forms]
        _blind_types[int(blindDataId)] = {"long": longs, "short": shorts, "formats": [str(f) for f in forms]}
        try:
            _cmds.blindDataType(typeId=int(blindDataId), dataType=kinds, longDataName=longs, shortDataName=shorts)
        except RuntimeError:
            pass
        return self

    def isBlindDataTypeUsed(self, blindDataId):
        for typ in (MFn.kMeshVertComponent, MFn.kMeshEdgeComponent, MFn.kMeshPolygonComponent):
            for attr in (_blind_type(blindDataId) or {}).get("long", []):
                if _blind_scan(self, typ, blindDataId, attr):
                    return True
        return False

    def getBlindDataTypes(self, compType, blindDataIds=None):
        ids = []
        for data_id, typ in _blind_types.items():
            for attr in typ.get("long", []):
                if _blind_scan(self, compType, data_id, attr):
                    ids.append(data_id)
                    break
        ids.sort()
        if blindDataIds is not None:
            _fill_int(blindDataIds, ids)
            return None
        return MIntArray(ids)

    def getBlindDataAttrNames(self, blindDataId, longNames=None, shortNames=None, formatNames=None):
        typ = _blind_type(blindDataId)
        if typ is None:
            typ = {"long": [], "short": [], "formats": []}
            try:
                typ["long"] = list(_cmds.blindDataType(q=True, typeId=int(blindDataId), longNames=True) or [])
                typ["short"] = list(_cmds.blindDataType(q=True, typeId=int(blindDataId), shortNames=True) or [])
                typ["formats"] = list(_cmds.blindDataType(q=True, typeId=int(blindDataId), typeNames=True) or [])
            except RuntimeError:
                pass
            _blind_types[int(blindDataId)] = typ
        if longNames is not None:
            _fill_arg(longNames, typ["long"])
            if shortNames is not None:
                _fill_arg(shortNames, typ["short"])
            if formatNames is not None:
                _fill_arg(formatNames, typ["formats"])
            return None
        return (MStringArray(typ["long"]), MStringArray(typ["short"]), MStringArray(typ["formats"]))

    def getFaceVertexBlindDataIndex(self, faceIndex, vertexIndex, blindDataIndex=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        if blindDataIndex is not None:
            _put_arg(blindDataIndex, c)
            return None
        return c

    def getBlindDataFaceVertexIndices(self, blindDataIndex, faceIndex=None, vertexIndex=None):
        m = self._m()
        f, local = _corner_face(m, int(blindDataIndex))
        if f < 0:
            return False
        if faceIndex is not None:
            _put_arg(faceIndex, f)
            _put_arg(vertexIndex, m.connects[int(blindDataIndex)])
            return None
        return (f, m.connects[int(blindDataIndex)])

    def _is_component_type(self, value):
        return value in (MFn.kMeshVertComponent, MFn.kMeshEdgeComponent, MFn.kMeshPolygonComponent, MFn.kMeshVtxFaceComponent)

    def hasBlindData(self, *args):
        if len(args) == 1:
            return bool(self.getBlindDataTypes(args[0]))
        if len(args) == 2:
            if self._is_component_type(args[1]) and not self._is_component_type(args[0]):
                comp, typ = args
                return bool(self.getBlindDataTypes(typ))
            typ, data_id = args
            return data_id in list(self.getBlindDataTypes(typ))
        if len(args) >= 3:
            comp, typ, data_id = args[:3]
            for attr in (_blind_type(data_id) or {}).get("long", []):
                if _blind_value(self, comp, typ, data_id, attr) is not None:
                    return True
            return False
        return False

    def hasBlindDataComponentId(self, compID, compType, blindDataId=None):
        if blindDataId is None:
            return bool(self.getBlindDataTypes(compType))
        return self.hasBlindData(compID, compType, blindDataId)

    def _blind_get_any(self, compID, compType, blindDataId, attr, cast):
        value = _blind_value(self, compID, compType, blindDataId, attr)
        if value is None:
            return None
        if cast is bool:
            return bool(value)
        if cast is int:
            return int(value)
        if cast is str:
            return value if isinstance(value, str) else str(value)
        return float(value)

    def _blind_from_args(self, args, cast):
        if len(args) >= 4 and isinstance(args[3], str):
            comp, typ, data_id, attr = args[:4]
            value = self._blind_get_any(comp, typ, data_id, attr, cast)
            out = args[4] if len(args) > 4 else None
            if out is not None:
                _put_arg(out, value if value is not None else (0 if cast is not bool and cast is not str else cast() if cast is str else False))
                return None
            return value
        if len(args) >= 3 and isinstance(args[2], str):
            typ, data_id, attr = args[:3]
            comps, data = args[3], args[4]
            scan = _blind_scan(self, typ, data_id, attr)
            found = [c for c in comps if c in scan]
            _fill_int(comps, found)
            values = [scan[c] for c in found]
            if cast is bool:
                _fill_int(data, [1 if v else 0 for v in values])
            elif cast is int:
                _fill_int(data, [int(v) for v in values])
            elif cast is str:
                _fill_arg(data, [str(v) for v in values])
            else:
                _fill_arg(data, [float(v) for v in values])
            return None
        _fail()

    def _blind_set_args(self, args, cast):
        if len(args) >= 5 and isinstance(args[3], str):
            comp, typ, data_id, attr, value = args[:5]
            if cast is bool:
                value = bool(value)
            elif cast is int:
                value = int(value)
            elif cast is str:
                value = str(value)
            else:
                value = float(value)
            _blind_set(self, comp, typ, data_id, attr, value)
            return self
        if len(args) >= 4 and isinstance(args[2], str):
            comps, typ, data_id, attr, data = args[:5]
            values = list(data) if isinstance(data, (list, tuple)) else [data] * len(comps)
            for comp, value in zip(comps, values):
                if cast is bool:
                    value = bool(value)
                elif cast is int:
                    value = int(value)
                elif cast is str:
                    value = str(value)
                else:
                    value = float(value)
                _blind_set(self, comp, typ, data_id, attr, value)
            return self
        _fail()

    def getIntBlindData(self, *args):
        return self._blind_from_args(args, int)

    def getFloatBlindData(self, *args):
        return self._blind_from_args(args, float)

    def getDoubleBlindData(self, *args):
        return self._blind_from_args(args, float)

    def getBoolBlindData(self, *args):
        return self._blind_from_args(args, bool)

    def getStringBlindData(self, *args):
        return self._blind_from_args(args, str)

    def getBinaryBlindData(self, *args):
        return self._blind_from_args(args, str)

    def setIntBlindData(self, *args):
        return self._blind_set_args(args, int)

    def setFloatBlindData(self, *args):
        return self._blind_set_args(args, float)

    def setDoubleBlindData(self, *args):
        return self._blind_set_args(args, float)

    def setBoolBlindData(self, *args):
        return self._blind_set_args(args, bool)

    def setStringBlindData(self, *args):
        return self._blind_set_args(args, str)

    def setBinaryBlindData(self, *args):
        return self._blind_set_args(args, str)

    def stringBlindDataComponentId(self, compID, compType, blindDataId, attrName):
        value = _blind_value(self, compID, compType, blindDataId, attrName)
        return "" if value is None else str(value)

    def binaryBlindDataComponentId(self, compID, compType, blindDataId, attrName):
        value = _blind_value(self, compID, compType, blindDataId, attrName)
        return b"" if value is None else value

    def clearBlindData(self, *args):
        if len(args) >= 4 and isinstance(args[3], str):
            comp, typ, data_id, attr = args[:4]
            _blind_clear(self, comp, typ, data_id, attr)
        elif len(args) >= 3 and isinstance(args[2], str):
            typ, data_id, attr = args[:3]
            for comp in range(_blind_component_count(self, typ)):
                _blind_clear(self, comp, typ, data_id, attr)
        elif len(args) >= 3 and not isinstance(args[1], str):
            comp, typ, data_id = args[:3]
            _blind_clear(self, comp, typ, data_id)
        elif len(args) >= 2 and not isinstance(args[1], str):
            typ, data_id = args[:2]
            for comp in range(_blind_component_count(self, typ)):
                _blind_clear(self, comp, typ, data_id)
        elif args:
            typ = args[0]
            for data_id in list(_blind_types):
                for comp in range(_blind_component_count(self, typ)):
                    _blind_clear(self, comp, typ, data_id)
        return self


def _pending_write(m, index, q):
    # Readers see it at once in the snapshot; normals follow when it goes out, as in the reference after updateSurface.
    _pending_points.setdefault(m.shape, {})[index] = (q.x, q.y, q.z)
    m.points[index * 3], m.points[index * 3 + 1], m.points[index * 3 + 2] = q.x, q.y, q.z


# ---------------------------------------------------------------------------------------------------------------------
# Curves


class MFnNurbsCurve(MFnDagNode):
    kInvalid = 0
    kOpen = 1
    kClosed = 2
    kPeriodic = 3
    kLast = 4
    kPointTolerance = 1e-3
    kFindParamTolerance = 1e-6

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            if not path.hasFn(MFn.kNurbsCurve):
                _fail()
            self._path = path
            self._obj = path.node()
            return self
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kNurbsCurve):
            _fail()
        self._obj = MObject(obj)
        self._path = None
        return self

    def _d(self):
        return _api("curve.data", id=self._id())

    def _world(self):
        return MMatrix(_api("dag.matrices", id=self._id())["world"])

    def create(self, cvs, knots, degree, form, is2D=False, rational=False, parent=None):
        pts = [[p[0], p[1], p[2]] for p in cvs]
        kw = {"point": pts, "degree": int(degree)}
        if form == MFnNurbsCurve.kPeriodic:
            kw["periodic"] = True
        if knots:
            kw["knot"] = list(knots)
        made = _cmds.curve(**kw)
        made = made[0] if isinstance(made, list) else made
        transform = _node_id_named(made)
        self._obj = _node_object(_shape_below(transform, "nurbsCurve"))
        self._path = None
        if parent is not None and not parent.isNull() and parent._kind == "node":
            _cmds.parent(_api("node.info", id=transform)["path"], _api("node.info", id=parent._id)["path"])
            return MObject(self._obj)
        return _node_object(transform)

    @property
    def numCVs(self):
        return _CInt(len(self._d()["cvs"]) // 3)

    @property
    def numSpans(self):
        return _CInt(self._d()["spans"])

    @property
    def degree(self):
        return _CInt(self._d()["degree"])

    @property
    def form(self):
        return _CInt(self._d()["form"] + 1)

    @property
    def numKnots(self):
        return _CInt(len(self._d()["knots"]))

    @property
    def knotDomain(self):
        return tuple(self._d()["domain"])

    def knots(self):
        return MDoubleArray(self._d()["knots"])

    def knot(self, index):
        return self._d()["knots"][index]

    def cvPosition(self, index, space=MSpace.kObject):
        c = self._d()["cvs"]
        if not 0 <= index < len(c) // 3:
            raise IndexError("MFnNurbsCurve CV index out of range")
        p = MPoint(c[index * 3], c[index * 3 + 1], c[index * 3 + 2])
        return p * self._world() if space == MSpace.kWorld else p

    def cvPositions(self, space=MSpace.kObject):
        c = self._d()["cvs"]
        w = self._world() if space == MSpace.kWorld else None
        out = MPointArray()
        for i in range(len(c) // 3):
            p = MPoint(c[i * 3], c[i * 3 + 1], c[i * 3 + 2])
            list.append(out, p * w if w else p)
        return out

    def setCVPositions(self, points, space=MSpace.kObject):
        inv = self._world().inverse() if space == MSpace.kWorld else None
        pts = []
        for p in points:
            q = MPoint(p) * inv if inv else MPoint(p)
            pts.append([q.x, q.y, q.z])
        _cmds.setCurvePoints(self._nm(), points=pts)
        return self

    def setCVPosition(self, index, point, space=MSpace.kObject):
        pts = self.cvPositions(space)
        pts[index] = point
        return self.setCVPositions(pts, space)

    def updateCurve(self):
        return self

    def length(self, tolerance=1e-3):
        return self._d()["length"]

    def findParamFromLength(self, partLength, tolerance=1e-3):
        return _api("curve.eval", id=self._id(), what="paramAtLength", length=float(partLength))

    def findLengthFromParam(self, param, tolerance=1e-3):
        lo, hi = self._d()["domain"]
        steps = 200
        last = self.getPointAtParam(lo)
        total = 0.0
        for i in range(1, steps + 1):
            p = self.getPointAtParam(lo + (param - lo) * i / steps)
            total += p.distanceTo(last)
            last = p
        return total

    def getPointAtParam(self, param, space=MSpace.kObject):
        r = _api("curve.eval", id=self._id(), what="point", param=float(param))
        p = MPoint(r)
        return p * self._world() if space == MSpace.kWorld else p

    def tangent(self, param, space=MSpace.kObject):
        r = _api("curve.eval", id=self._id(), what="tangent", param=float(param))
        v = MVector(r)
        return v * self._world() if space == MSpace.kWorld else v

    def closestPoint(self, point, paramGuess=False, tolerance=1e-3, space=MSpace.kObject):
        q = MPoint(point) * self._world().inverse() if space == MSpace.kWorld else MPoint(point)
        r = _api("curve.eval", id=self._id(), what="closest", point=[q.x, q.y, q.z])
        p = MPoint(r["point"])
        return (p * self._world() if space == MSpace.kWorld else p, r["param"])

    def getParamAtPoint(self, point, tolerance=1e-3, space=MSpace.kObject):
        # This class's closestPoint, not a subclass's: OpenMaya 1.0's returns the point alone.
        p, t = MFnNurbsCurve.closestPoint(self, point, False, tolerance, space)
        if p.distanceTo(MPoint(point)) > max(tolerance, 1e-3):
            _fail(status="kFailure", message="Point is not on the curve")
        return t

    def isPointOnCurve(self, point, tolerance=1e-3, space=MSpace.kObject):
        p, _ = MFnNurbsCurve.closestPoint(self, point, False, tolerance, space)
        return p.distanceTo(MPoint(point)) <= tolerance

    def isParamOnCurve(self, param):
        lo, hi = self._d()["domain"]
        return lo <= param <= hi


# ---------------------------------------------------------------------------------------------------------------------
# Sets


class MFnSet(MFnDependencyNode):
    kNone = 0
    kVerticesOnly = 1
    kEdgesOnly = 2
    kFacetsOnly = 3
    kEditPointsOnly = 4
    kRenderableOnly = 5

    def create(self, members, restriction=kNone):
        names = members.getSelectionStrings() if isinstance(members, MSelectionList) else []
        made = _cmds.createSet(names, empty=True) if not names else _cmds.createSet(names)
        made = made[0] if isinstance(made, list) else made
        self._obj = _node_object(_node_id_named(made))
        flag = {
            self.kVerticesOnly: "verticesOnlySet",
            self.kEdgesOnly: "edgesOnlySet",
            self.kFacetsOnly: "facetsOnlySet",
            self.kEditPointsOnly: "editPointsOnlySet",
        }.get(restriction)
        if flag:
            _cmds.setAttr(self._nm() + "." + flag, True)
        return self.object()

    def getMembers(self, flatten=False):
        out = MSelectionList()
        for n in _cmds.setMembers(self._nm()) or []:
            out.add(n)
        return out

    def addMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        _cmds.addToSet(self._nm(), s.getSelectionStrings())
        return self

    def addMembers(self, sel):
        _cmds.addToSet(self._nm(), sel.getSelectionStrings())
        return self

    def removeMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        _cmds.removeFromSet(self._nm(), s.getSelectionStrings())
        return self

    def removeMembers(self, sel):
        _cmds.removeFromSet(self._nm(), sel.getSelectionStrings())
        return self

    def clear(self):
        names = _cmds.setMembers(self._nm()) or []
        if names:
            _cmds.removeFromSet(self._nm(), names)
        return self

    def isMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        return self.getMembers().hasItem(args[0] if len(args) == 1 else (args[0], args[1]))

    def _member_names(self):
        return list(_cmds.setMembers(self._nm()) or [])

    def _other_sets(self, other):
        if isinstance(other, MObjectArray):
            objs = list(other)
        elif isinstance(other, (list, tuple)):
            objs = list(other)
        else:
            objs = [other]
        out = []
        for o in objs:
            if isinstance(o, MSelectionList):
                out.append(set(o.getSelectionStrings()))
            else:
                out.append(set(_cmds.setMembers(_api("node.info", id=_check_node(o))["path"]) or []))
        return out

    def getUnion(self, withSet, result):
        names = self._member_names()
        for group in self._other_sets(withSet):
            for n in group:
                if n not in names:
                    names.append(n)
        for n in names:
            result.add(n)
        return self

    def getIntersection(self, withSet, result):
        common = set(self._member_names())
        for group in self._other_sets(withSet):
            common &= group
        for n in self._member_names():
            if n in common:
                result.add(n)
        return self

    def hasRestrictions(self):
        return self.restriction() != self.kNone

    def intersectsWith(self, otherSet):
        groups = self._other_sets(otherSet)
        return any(any(n in group for n in self._member_names()) for group in groups)

    def restriction(self):
        for flag, kind in (
            ("verticesOnlySet", self.kVerticesOnly), ("edgesOnlySet", self.kEdgesOnly),
            ("facetsOnlySet", self.kFacetsOnly), ("editPointsOnlySet", self.kEditPointsOnly),
        ):
            try:
                if _cmds.getAttr(self._nm() + "." + flag):
                    return kind
            except RuntimeError:
                pass
        return self.kNone

    @property
    def annotation(self):
        try:
            return _cmds.getAttr(self._nm() + ".annotation") or ""
        except RuntimeError:
            return ""

    def setAnnotation(self, annotation):
        _cmds.setAttr(self._nm() + ".annotation", str(annotation), type="string")
        return self


# ---------------------------------------------------------------------------------------------------------------------
# Attributes


def _attr_prop(key, default):
    def get(self):
        return self._spec().get(key, default)

    def put(self, v):
        self._spec()[key] = v

    return property(get, put)


class MFnAttribute(MFnBase):
    kNothingChanged = 0
    kDelete = 0
    kReset = 1
    kNothing = 2

    def _check(self, obj):
        if obj._kind != "attr":
            _fail()

    def _spec(self):
        s = self._obj._attr
        if s is None:
            _fail()
        if isinstance(s, str):
            spec = {"name": s, "short": "", "type": "float"}
            node = self._obj._data
            if isinstance(node, int) and not isinstance(node, bool):
                try:
                    i = _api("plug.info", name="%s.%s" % (_api("node.info", id=node)["path"], s))
                except RuntimeError:
                    i = None
                if i is not None:
                    spec.update(
                        short=i["short"], type=i["type"], array=i["array"], input=i["input"] or not i["output"],
                        keyable=i["keyable"], storable=i["storable"], hidden=i["hidden"], channelBox=i["channelBox"],
                        color=i["color"], nice=i["nice"] or "", dynamic=i["user"], extension=i.get("extension", False),
                    )
                    if i.get("children"):
                        spec["children"] = list(i["children"])
            self._obj._attr = spec
            s = spec
        return s

    @property
    def name(self):
        return self._spec()["name"]

    @property
    def shortName(self):
        return self._spec().get("short", "")

    keyable = _attr_prop("keyable", False)
    hidden = _attr_prop("hidden", False)
    array = _attr_prop("array", False)
    readable = _attr_prop("readable", True)
    connectable = _attr_prop("connectable", True)
    cached = _attr_prop("cached", True)
    channelBox = _attr_prop("channelBox", False)
    usedAsColor = _attr_prop("color", False)
    usedAsFilename = _attr_prop("filename", False)
    indexMatters = _attr_prop("indexMatters", True)
    usesArrayDataBuilder = _attr_prop("arrayBuilder", False)
    disconnectBehavior = _attr_prop("disconnectBehavior", 2)
    affectsWorldSpace = _attr_prop("worldSpace", False)
    affectsAppearance = _attr_prop("appearance", False)
    renderSource = _attr_prop("renderSource", False)
    worldSpace = _attr_prop("worldSpace", False)
    indeterminant = _attr_prop("indeterminant", False)
    dynamic = _attr_prop("dynamic", False)
    niceName = _attr_prop("nice", "")
    internal = _attr_prop("internal", False)

    def setInternal(self, state):
        self._spec()["internal"] = bool(state)
        return self

    def isProxyAttribute(self):
        return bool(self._spec().get("proxy", False))

    def setProxyAttribute(self, state):
        self._spec()["proxy"] = bool(state)
        return self

    def isExtension(self):
        return bool(self._spec().get("extension", False))

    def isChannelBoxFlagSet(self):
        return bool(self._spec().get("channelBox", False))

    def accepts(self, item):
        spec = self._spec()
        kind = spec.get("type", "float")
        if isinstance(item, MTypeId):
            if item.id() == 0:
                return False
            if kind == "data" and spec.get("dataType"):
                entry = _data_classes.get(spec["dataType"])
                return bool(entry and entry["id"] == item.id())
            return spec.get("typeId") == item.id()
        code = int(item)
        if code == MFnData.kInvalid:
            return False
        if kind in ("float", "int", "bool", "enum", "vec3"):
            return code == MFnData.kNumeric
        if kind == "matrix":
            return code == MFnData.kMatrix
        if kind == "string":
            return code == MFnData.kString
        if kind == "mesh":
            return code == MFnData.kMesh
        if kind == "data":
            return code == spec.get("data", MFnData.kPlugin)
        return False

    def acceptsAttribute(self, attribute):
        mine, other = self._spec(), attribute._spec()
        a, b = mine.get("type", "float"), other.get("type", "float")
        numbers = ("float", "int", "bool", "enum")
        if a in numbers or a == "vec3":
            if b not in numbers and b != "vec3":
                return False
            return (a == "vec3") == (b == "vec3")
        if a != b:
            return False
        if a == "data":
            return mine.get("data", MFnData.kPlugin) == other.get("data", MFnData.kPlugin)
        return True

    def parent(self):
        parent = self._spec().get("parent")
        if not parent:
            return MObject()
        node = self._obj._data
        if isinstance(node, int) and not isinstance(node, bool):
            try:
                for d in _api("node.attrs", id=node):
                    if d["long"] == parent:
                        return _attr_object(node, parent, d["type"])
            except RuntimeError:
                pass
        o = MObject()
        o._kind = "attr"
        o._attr = {"name": parent, "short": "", "type": "compound"}
        o._fn = MFn.kCompoundAttribute
        return o

    _CMD_TYPES = {"float": "double", "int": "long", "bool": "bool", "enum": "enum", "vec3": "double3", "matrix": "matrix"}

    def getAddAttrCmd(self, useLongName=False):
        s = self._spec()
        kind = s.get("type", "float")
        short, long = s.get("short", ""), s["name"]
        f = (lambda long, short: "-" + long) if useLongName else (lambda long, short: "-" + short)
        parts = ["\taddAttr"]
        if s.get("cached", True):
            parts += [f("cachedInternally", "ci"), "true"]
        if s.get("keyable"):
            parts += [f("keyable", "k"), "true"]
        if s.get("hidden"):
            parts += [f("hidden", "h"), "true"]
        if s.get("array"):
            parts += [f("multi", "m"), "true"]
        if short:
            parts += [f("shortName", "sn"), '"%s"' % short]
        parts += [f("longName", "ln"), '"%s"' % long]
        for category in s.get("categories") or []:
            parts += [f("category", "ct"), '"%s"' % category]
        if s.get("nice"):
            parts += [f("niceName", "nn"), '"%s"' % s["nice"]]
        if kind in self._CMD_TYPES:
            parts += [f("attributeType", "at"), '"%s"' % self._CMD_TYPES[kind]]
        elif kind in ("string", "mesh", "data"):
            parts += [f("dataType", "dt"), '"%s"' % (s.get("dataType") or kind)]
        if s.get("usedAsColor"):
            parts += [f("usedAsColor", "uac"), "true"]
        if s.get("usedAsFilename"):
            parts += [f("usedAsFilename", "uaf"), "true"]
        default = s.get("default")
        if default is not None and kind in ("float", "int", "bool", "enum"):
            parts += [f("defaultValue", "dv"), str(default)]
        for key, names in (("min", ("minValue", "min")), ("max", ("maxValue", "max")), ("softMin", ("softMinValue", "smn")), ("softMax", ("softMaxValue", "smx"))):
            if s.get(key) is not None:
                parts += [f(*names), str(s[key])]
        if kind == "enum" and s.get("enum"):
            parts += [f("enumName", "en"), '"%s"' % ":".join(s["enum"])]
        return " ".join(parts) + ";"

    def hasCategory(self, category):
        return category in (self._spec().get("categories") or [])

    def addToCategory(self, category):
        categories = self._spec().setdefault("categories", [])
        if category not in categories:
            categories.append(category)
        return self

    def removeFromCategory(self, category):
        categories = self._spec().get("categories") or []
        if category not in categories:
            _fail(message="Cannot find item of required type")
        categories.remove(category)
        return self

    def getCategories(self, categories):
        categories[:] = list(self._spec().get("categories") or [])
        return self

    @property
    def storable(self):
        s = self._spec()
        return s.get("storable", s.get("input", True))

    @storable.setter
    def storable(self, v):
        self._spec()["storable"] = bool(v)

    @property
    def writable(self):
        return self._spec().get("input", True)

    @writable.setter
    def writable(self, v):
        self._spec()["input"] = bool(v)

    def setNiceNameOverride(self, name):
        self._spec()["nice"] = name
        return self

    def isFreeToChange(self):
        return True


def _new_attr(fn, long, short, type_name, default=None, **more):
    spec = {"name": long, "short": short, "type": type_name, "default": default}
    spec.update(more)
    o = MObject()
    o._kind = "attr"
    o._attr = spec
    o._fn = fn
    return o


class MFnNumericData(MFnBase):
    kInvalid = 0
    kBoolean = 1
    kByte = 2
    kChar = 3
    kShort = 4
    k2Short = 5
    k3Short = 6
    kLong = 7
    kInt = 7
    k2Long = 8
    k2Int = 8
    k3Long = 9
    k3Int = 9
    kInt64 = 10
    kFloat = 11
    k2Float = 12
    k3Float = 13
    kDouble = 14
    k2Double = 15
    k3Double = 16
    k4Double = 17
    kAddr = 18
    kLast = 19

    def create(self, kind=kDouble):
        o = MObject()
        o._kind = "data"
        o._fn = MFn.kNumericData
        o._data = 0.0
        self._obj = o
        return MObject(o)

    def getData(self):
        d = self._obj._data
        return list(d) if isinstance(d, (list, tuple)) else [d]

    def setData(self, v):
        self._obj._data = list(v) if isinstance(v, (list, tuple)) else v
        return self


_NUMERIC_TYPE = {
    MFnNumericData.kBoolean: "bool",
    MFnNumericData.kByte: "int",
    MFnNumericData.kChar: "int",
    MFnNumericData.kShort: "int",
    MFnNumericData.kLong: "int",
    MFnNumericData.kInt64: "int",
    MFnNumericData.kFloat: "float",
    MFnNumericData.kDouble: "float",
    MFnNumericData.k3Double: "vec3",
    MFnNumericData.k3Float: "vec3",
    MFnNumericData.k3Short: "vec3",
    MFnNumericData.k3Long: "vec3",
}


class MFnNumericAttribute(MFnAttribute):
    def create(self, longName, shortName, dataType, defaultValue=0):
        t = _NUMERIC_TYPE.get(dataType)
        if t is None:
            _fail(status="kNotImplemented", message="Numeric attributes of that type aren't available")
        d = defaultValue
        if t == "vec3":
            d = list(d) if isinstance(d, (list, tuple)) else [float(d)] * 3
        elif t == "bool":
            d = bool(d)
        elif t == "int":
            d = int(d)
        else:
            d = float(d)
        self._obj = _new_attr(MFn.kNumericAttribute, longName, shortName, t, d, numeric=dataType)
        return self.object()

    def createPoint(self, longName, shortName):
        self._obj = _new_attr(MFn.kNumericAttribute, longName, shortName, "vec3", [0.0, 0.0, 0.0], numeric=MFnNumericData.k3Float)
        return self.object()

    def createColor(self, longName, shortName):
        self._obj = _new_attr(MFn.kNumericAttribute, longName, shortName, "vec3", [0.0, 0.0, 0.0], numeric=MFnNumericData.k3Float, color=True)
        return self.object()

    def numericType(self):
        return self._spec().get("numeric", MFnNumericData.kDouble)

    @property
    def default(self):
        return self._spec().get("default")

    @default.setter
    def default(self, v):
        self._spec()["default"] = list(v) if isinstance(v, (list, tuple)) else v

    def setMin(self, *v):
        self._spec()["min"] = float(v[0])
        return self

    def setMax(self, *v):
        self._spec()["max"] = float(v[0])
        return self

    def setSoftMin(self, *v):
        self._spec()["softMin"] = float(v[0])
        return self

    def setSoftMax(self, *v):
        self._spec()["softMax"] = float(v[0])
        return self

    def hasMin(self):
        return "min" in self._spec()

    def hasMax(self):
        return "max" in self._spec()

    def getMin(self):
        return self._spec().get("min")

    def getMax(self):
        return self._spec().get("max")


class MFnUnitAttribute(MFnNumericAttribute):
    kInvalid = 0
    kAngle = 1
    kDistance = 2
    kTime = 3
    kLast = 4

    def create(self, longName, shortName, unitType, defaultValue=0.0):
        d = defaultValue
        if isinstance(d, MAngle):
            d = d.asRadians()
        elif isinstance(d, MDistance):
            d = d.asCentimeters()
        elif isinstance(d, MTime):
            d = d.asUnits(MTime.uiUnit())
        unit = {1: "angle", 2: "distance", 3: "time"}.get(unitType)
        self._obj = _new_attr(MFn.kUnitAttribute, longName, shortName, "float", float(d), unit=unit)
        return self.object()

    def unitType(self):
        return {"angle": 1, "distance": 2, "time": 3}[self._spec()["unit"]]

    def hasSoftMin(self):
        return "softMin" in self._spec()

    def hasSoftMax(self):
        return "softMax" in self._spec()

    def getSoftMin(self):
        spec = self._spec()
        return spec.get("softMin", spec.get("default", 0.0))

    def getSoftMax(self):
        spec = self._spec()
        return spec.get("softMax", spec.get("default", 0.0))

    def getDefault(self):
        return self._spec().get("default", 0.0)


class MFnData(MFnBase):
    kInvalid = 0
    kNumeric = 1
    kPlugin = 2
    kPluginGeometry = 3
    kString = 4
    kMatrix = 5
    kStringArray = 6
    kDoubleArray = 7
    kFloatArray = 8
    kIntArray = 9
    kPointArray = 10
    kVectorArray = 11
    kMatrixArray = 12
    kComponentList = 13
    kMesh = 14
    kLattice = 15
    kNurbsCurve = 16
    kNurbsSurface = 17
    kSphere = 18
    kDynArrayAttrs = 19
    kDynSweptGeometry = 20
    kSubdSurface = 21
    kNObject = 22
    kNId = 23
    kAny = 24
    kFalloffFunction = 25
    kLast = 26

    def _check(self, obj):
        if obj._kind != "data":
            _fail()

    def type(self):
        o = self._obj
        if o._kind != "data":
            return MFnData.kInvalid
        return {
            MFn.kNumericData: MFnData.kNumeric,
            MFn.kPluginData: MFnData.kPlugin,
            MFn.kPluginGeometryData: MFnData.kPluginGeometry,
            MFn.kStringData: MFnData.kString,
            MFn.kMatrixData: MFnData.kMatrix,
            MFn.kStringArrayData: MFnData.kStringArray,
            MFn.kDoubleArrayData: MFnData.kDoubleArray,
            MFn.kFloatArrayData: MFnData.kFloatArray,
            MFn.kIntArrayData: MFnData.kIntArray,
            MFn.kPointArrayData: MFnData.kPointArray,
            MFn.kVectorArrayData: MFnData.kVectorArray,
            MFn.kMatrixArrayData: MFnData.kMatrixArray,
            MFn.kComponentListData: MFnData.kComponentList,
            MFn.kMeshData: MFnData.kMesh,
            MFn.kLatticeData: MFnData.kLattice,
            MFn.kNurbsCurveData: MFnData.kNurbsCurve,
            MFn.kNurbsSurfaceData: MFnData.kNurbsSurface,
            MFn.kSphereData: MFnData.kSphere,
            MFn.kDynArrayAttrsData: MFnData.kDynArrayAttrs,
            MFn.kDynSweptGeometryData: MFnData.kDynSweptGeometry,
            MFn.kSubdivData: MFnData.kSubdSurface,
            MFn.kNObjectData: MFnData.kNObject,
            MFn.kNIdData: MFnData.kNId,
        }.get(o._fn, MFnData.kInvalid)


class _MFnArrayData(MFnBase):
    """A data object holding an array: made with create(), read and written in place."""

    _fn = MFn.kData
    _array = list

    def _check(self, obj):
        if not obj.hasFn(self._fn):
            _fail()

    def _items(self):
        if self._obj.isNull():
            _fail(message="(kInvalidParameter): no data object")
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def _item(self, v):
        return v

    def create(self, array=None):
        o = MObject()
        o._kind = "data"
        o._fn = self._fn
        o._data = [self._item(v) for v in (array or [])]
        self._obj = o
        return MObject(o)

    def array(self):
        return self._array(self._items())

    def copyTo(self, array):
        array.clear()
        for v in self._items():
            array.append(v)
        return array

    def set(self, array):
        self._items()[:] = [self._item(v) for v in array]
        return self

    def length(self):
        return len(self._items())

    def __len__(self):
        return len(self._items())

    def __getitem__(self, i):
        return self._items()[i]

    def __setitem__(self, i, v):
        self._items()[i] = self._item(v)


class MFnDoubleArrayData(_MFnArrayData):
    _fn = MFn.kDoubleArrayData
    _array = MDoubleArray

    def _item(self, v):
        return float(v)

    def create(self, array=None, status=None):
        return _MFnArrayData.create(self, array)

    def array(self, status=None):
        return _MFnArrayData.array(self)

    def copyTo(self, array, status=None):
        return _MFnArrayData.copyTo(self, array)

    def length(self, status=None):
        return _MFnArrayData.length(self)

    def set(self, *args):
        if len(args) == 2 and isinstance(args[1], int) and not isinstance(args[1], bool):
            self._items()[args[1]] = self._item(args[0])
            return self
        if len(args) != 1:
            _fail(message="(kInvalidParameter): set takes an array, or one element and its index")
        return _MFnArrayData.set(self, args[0])


class MFnIntArrayData(_MFnArrayData):
    _fn = MFn.kIntArrayData
    _array = MIntArray

    def _item(self, v):
        return int(v)


class MFnPointArrayData(_MFnArrayData):
    _fn = MFn.kPointArrayData
    _array = MPointArray

    def _item(self, v):
        return MPoint(v)

    def create(self, array=None, status=None):
        return _MFnArrayData.create(self, array)

    def array(self, status=None):
        return _MFnArrayData.array(self)

    def copyTo(self, array, status=None):
        return _MFnArrayData.copyTo(self, array)

    def length(self, status=None):
        return _MFnArrayData.length(self)

    def set(self, *args):
        if len(args) == 2 and isinstance(args[1], int) and not isinstance(args[1], bool):
            self._items()[args[1]] = self._item(args[0])
            return self
        if len(args) != 1:
            _fail(message="(kInvalidParameter): set takes an array, or one element and its index")
        return _MFnArrayData.set(self, args[0])


class MFnComponentListData(MFnBase):
    """A data object holding components: added, removed and indexed in place."""

    _fn = MFn.kComponentListData

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kComponentListData:
            _fail()

    def _items(self):
        if self._obj.isNull():
            _fail(message="(kInvalidParameter): no data object")
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def create(self, status=None):
        o = MObject()
        o._kind = "data"
        o._fn = MFn.kComponentListData
        o._data = []
        self._obj = o
        return MObject(o)

    def length(self, status=None):
        return len(self._items())

    def has(self, obj, status=None):
        return any(item == obj for item in self._items())

    def __len__(self):
        return len(self._items())

    def __getitem__(self, index):
        if not 0 <= int(index) < len(self._items()):
            raise IndexError("MFnComponentListData index out of range")
        return MObject(self._items()[int(index)])

    def add(self, obj):
        if not isinstance(obj, MObject) or obj._kind != "comp":
            _fail(message="(kInvalidParameter): The object is not a component")
        self._items().append(MObject(obj))
        return self

    def remove(self, which):
        items = self._items()
        if isinstance(which, int) and not isinstance(which, bool):
            if not 0 <= which < len(items):
                _fail(message="(kInvalidParameter): Index out of range")
            del items[which]
            return self
        for i, item in enumerate(items):
            if item == which:
                del items[i]
                return self
        _fail(message="(kInvalidParameter): The component is not in the list")

    def clear(self):
        self._items().clear()
        return self

    @staticmethod
    def className():
        return "MFnComponentListData"


class MFnFloatVectorArrayData(_MFnArrayData):
    _fn = MFn.kFloatVectorArrayData
    _array = MFloatVectorArray

    def _item(self, v):
        return MFloatVector(v)


class MFnUInt64ArrayData(_MFnArrayData):
    _fn = MFn.kUInt64ArrayData
    _array = MUint64Array

    def _item(self, v):
        return int(v) & 0xFFFFFFFFFFFFFFFF
class MFnFloatArrayData(_MFnArrayData):
    """A data object holding a float array: made with create(), read and written in place."""

    _fn = MFn.kFloatArrayData
    _array = MFloatArray

    def _item(self, v):
        return _f32(v)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fail(message="set takes the whole array, or one element and its index")
        element, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fail(status="kFailure", message="The index is outside the array")
        items[index] = self._item(element)
        return None

    def copyTo(self, array):
        array.clear()
        for v in self._items():
            array.append(self._item(v))
        return None


class MFnStringArrayData(_MFnArrayData):
    """A data object holding a string array: made with create(), read and written in place."""

    _fn = MFn.kStringArrayData
    _array = MStringArray

    def _item(self, v):
        return str(v)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fail(message="set takes the whole array, or one string and its index")
        element, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fail(status="kFailure", message="The index is outside the array")
        items[index] = self._item(element)
        return None

    def copyTo(self, array):
        array.clear()
        for v in self._items():
            array.append(self._item(v))
        return None


# The array data types plugs hold, by their data type names.
_ARRAY_DATA_FN = {"doubleArray": MFn.kDoubleArrayData, "Int32Array": MFn.kIntArrayData, "pointArray": MFn.kPointArrayData}
_ARRAY_DATA_NAME = {v: k for k, v in _ARRAY_DATA_FN.items()}


class MFnTypedAttribute(MFnAttribute):
    def create(self, longName, shortName, dataType, defaultValue=None):
        if isinstance(dataType, MTypeId):
            # A plug-in's own data type, by its id.
            name = next((k for k, e in _data_classes.items() if e["id"] == dataType), None)
            if name is None:
                _fail(message="No plug-in data type has that id")
            self._obj = _new_attr(MFn.kTypedAttribute, longName, shortName, "data", None, data=MFnData.kPlugin, dataType=name)
            return self.object()
        t = {MFnData.kString: "string", MFnData.kMatrix: "matrix", MFnData.kMesh: "mesh"}.get(dataType)
        if t is None:
            _fail(status="kNotImplemented", message="Typed attributes of that data type aren't available")
        d = None
        keep = None
        if isinstance(defaultValue, MObject) and defaultValue._kind == "data":
            keep = defaultValue
            d = defaultValue._data
            d = list(d) if isinstance(d, MMatrix) else d
        self._obj = _new_attr(MFn.kTypedAttribute, longName, shortName, t, d, data=dataType, defaultObject=keep)
        return self.object()

    def attrType(self):
        return self._spec().get("data", MFnData.kInvalid)

    def _default_data(self):
        """The default as a data object: the one given to create or setDefault, or one made from the stored value."""
        spec = self._spec()
        held = spec.get("defaultObject")
        if isinstance(held, MObject) and not held.isNull():
            return held
        value = spec.get("default")
        if value is None:
            return None
        kind = spec.get("data")
        if kind == MFnData.kString:
            return MFnStringData().create(str(value))
        if kind == MFnData.kMatrix:
            return MFnMatrixData().create(MMatrix(value))
        if kind == MFnData.kMesh:
            return MFnMeshData().create()
        return None

    def getDefault(self, defaultCustomData, status=None):
        data = self._default_data()
        if data is not None:
            _copy_object(defaultCustomData, data)
        return None

    def setDefault(self, defaultCustomData, status=None):
        if defaultCustomData is None or not isinstance(defaultCustomData, MObject) or defaultCustomData.isNull() or defaultCustomData._kind != "data":
            _fail(status="kFailure", message="Unexpected Internal Failure")
        spec = self._spec()
        held = defaultCustomData._data
        spec["defaultObject"] = defaultCustomData
        spec["default"] = list(held) if isinstance(held, MMatrix) else held
        return None


class MFnEnumAttribute(MFnAttribute):
    def create(self, longName, shortName, defaultValue=0):
        self._obj = _new_attr(MFn.kEnumAttribute, longName, shortName, "enum", int(defaultValue), enum=[])
        return self.object()

    def addField(self, name, value):
        names = self._spec()["enum"]
        while len(names) <= value:
            names.append("")
        names[value] = name
        return self

    def fieldName(self, value):
        return self._spec()["enum"][value]

    def fieldValue(self, name):
        return self._spec()["enum"].index(name)

    def fieldIndex(self, fieldString):
        names = self._spec()["enum"]
        for i, n in enumerate(names):
            if n == str(fieldString):
                return i
        _fail(message="No enum field named %s" % fieldString)

    def setDefault(self, index):
        if isinstance(index, str):
            return self.setDefaultByName(index)
        value = int(index)
        if not 0 <= value <= self.getMax():
            _fail(message="Enum default is out of range")
        self._spec()["default"] = value
        return self

    def getDefault(self):
        return self._spec().get("default", 0)

    def defaultValue(self):
        names = self._spec()["enum"]
        i = self.getDefault()
        return names[i] if 0 <= i < len(names) else ""

    def getMin(self):
        return 0

    def getMax(self):
        return len(self._spec()["enum"]) - 1

    def setDefaultByName(self, name):
        self._spec()["default"] = self.fieldValue(name)
        return self


class MFnCompoundAttribute(MFnAttribute):
    def create(self, longName, shortName):
        self._obj = _new_attr(MFn.kCompoundAttribute, longName, shortName, "compound", None, children=[])
        return self.object()

    def addChild(self, child):
        s = child._attr
        if not isinstance(s, dict):
            _fail()
        s["parent"] = self._spec()["name"]
        self._spec()["children"].append(s)
        return self

    def removeChild(self, child):
        self._spec()["children"].remove(child._attr)
        return self

    def numChildren(self):
        return len(self._spec().get("children") or [])

    def child(self, index):
        kids = self._spec().get("children") or []
        if not 0 <= index < len(kids):
            raise IndexError("MFnCompoundAttribute child index out of range")
        o = MObject()
        o._kind = "attr"
        o._attr = kids[index]
        o._fn = _attr_fn(kids[index].get("type", "float") if isinstance(kids[index], dict) else "float", kids[index] if isinstance(kids[index], str) else "")
        # A child of a node's own attribute is read from that node.
        o._data = self._obj._data
        return o

    def getAddAttrCmds(self, useLongName=False):
        return []


class MFnMatrixAttribute(MFnAttribute):
    kFloat = 1
    kDouble = 2

    def create(self, longName, shortName, type=2):
        self._obj = _new_attr(MFn.kMatrixAttribute, longName, shortName, "matrix", None)
        return self.object()

    @property
    def default(self):
        d = self._spec().get("default")
        return MMatrix(d) if d else MMatrix()

    @default.setter
    def default(self, m):
        self._spec()["default"] = list(m)

    def getDefault(self):
        return self.default

    def setDefault(self, matrix):
        self._spec()["default"] = list(matrix)
        return None


class MFnMessageAttribute(MFnAttribute):
    def create(self, longName, shortName):
        self._obj = _new_attr(MFn.kMessageAttribute, longName, shortName, "bool", False, hidden=True, storable=False)
        return self.object()


class MFnGenericAttribute(MFnAttribute):
    def create(self, longName, shortName):
        self._obj = _new_attr(MFn.kGenericAttribute, longName, shortName, "float", 0.0)
        return self.object()

    def _accepted(self):
        return self._spec().setdefault("accepted", {"data": [], "numeric": [], "units": [], "ids": []})

    @staticmethod
    def _value_of(kind, value, low, high, what):
        try:
            number = int(value)
        except (TypeError, ValueError):
            _fail(message="Unknown %s" % what)
        if not low <= number <= high:
            _fail(message="Unknown %s" % what)
        return number

    def _accept(self, bucket, value, what):
        seen = self._accepted()[bucket]
        if value in seen:
            _fail(status="kFailure", message="%s is already accepted" % what)
        seen.append(value)

    def _drop(self, bucket, value, what):
        seen = self._accepted()[bucket]
        if value not in seen:
            _fail(status="kFailure", message="%s is not accepted" % what)
        seen.remove(value)

    def addDataAccept(self, newType):
        value = self._value_of("data", newType, 0, MFnData.kLast, "data type")
        self._accept("data", value, "data type %d" % value)
        return None

    def addNumericDataAccept(self, newType):
        value = self._value_of("numeric", newType, 1, MFnNumericData.kLast, "numeric type")
        self._accept("numeric", value, "numeric type %d" % value)
        return None

    def addAccept(self, newType):
        value = newType.id() if hasattr(newType, "id") else int(newType)
        if value <= 0:
            _fail(message="A type id must be positive")
        self._accept("ids", value, "type id 0x%x" % value)
        return None

    def removeDataAccept(self, oldType):
        value = self._value_of("data", oldType, 0, MFnData.kLast, "data type")
        self._drop("data", value, "data type %d" % value)
        return None

    def removeNumericDataAccept(self, oldType):
        value = self._value_of("numeric", oldType, 1, MFnNumericData.kLast, "numeric type")
        self._drop("numeric", value, "numeric type %d" % value)
        return None

    def removeAccept(self, oldType):
        value = oldType.id() if hasattr(oldType, "id") else int(oldType)
        self._drop("ids", value, "type id 0x%x" % value)
        return None

    # The 2.0 spellings stay, on the same recorded set.

    def addNumericType(self, t):
        self.addNumericDataAccept(t)
        return self

    def addUnitType(self, t):
        value = self._value_of("unit type", t, 0, MTime.kLast, "unit type")
        self._accept("units", value, "unit type %d" % value)
        return self

    def addDataType(self, t):
        self.addDataAccept(t)
        return self

    def addTypeId(self, t):
        self.addAccept(t)
        return self


# ---------------------------------------------------------------------------------------------------------------------
# Data


class _MeshValue:
    """A mesh as a value: the key the host keeps it under and its arrays."""

    def __init__(self, key=None, arrays=None):
        self.key = None
        self.m = None
        if key is not None:
            self.set((key, arrays))

    def set(self, made):
        key, arrays = made
        self.key = key
        self.m = _MeshData(arrays)
        self.m._world = MMatrix()

    def reshape(self, flat):
        """New points on the same faces (and UVs)."""
        m = self.m
        us = vs = ids = None
        if m.has_uvs and m.num_uvs:
            us, vs, ids = list(m.map_uvs[0::2]), list(m.map_uvs[1::2]), list(m.corner_maps)
        self.set(_az.mesh_from_arrays(flat, list(m.counts), list(m.connects), us, vs, ids))


def _mesh_value_object(key):
    """The MObject a mesh attribute's handle gives: mesh data."""
    o = MObject()
    o._kind, o._fn, o._data = "data", MFn.kMeshData, _MeshValue(key, _az.mesh_handoff_arrays(key))
    return o


class MFnGeometryData(MFnBase):
    """Geometry as a value: its matrix, its object groups and its component tags."""

    # The reference's ComponentTagCategory and SubsetState values.
    kAuto = 0
    kNull = 1
    kVerts = 2
    kEdges = 3
    kFaces = 4
    kUnsupported = 5
    kInvalidGroup = 0
    kEmptyGroup = 1
    kCompleteGroup = 2
    kPartialGroup = 3

    def __init__(self, obj=None):
        self._obj = MObject()
        self._path = None
        if obj is not None:
            self.setObject(obj)

    def _check(self, obj):
        if not isinstance(obj, MObject):
            _fail()
        if obj._kind == "data" and obj._fn in (MFn.kMeshData, MFn.kGeometryData):
            return
        if getattr(obj, "_source", None):
            return
        _fail()

    def type(self):
        return MFn.kGeometryData

    def _node(self):
        src = getattr(self._obj, "_source", None) or ""
        return src.partition(".")[0]

    def _key(self):
        node = self._node()
        if node:
            return ("node", node)
        return ("data", id(getattr(self._obj, "_data", None)) or id(self._obj))

    def _state(self):
        return _GEOMETRY_STATE.setdefault(self._key(), {"matrix": None, "groups": [], "comps": {}, "tags": {}})

    # The matrix the geometry is converted into local space with. The scene stores none on geometry, so the value the
    # data carries is kept with it for the session.

    def setMatrix(self, m):
        self._state()["matrix"] = [float(x) for x in m]
        return self

    def getMatrix(self, m):
        now = self._state()["matrix"]
        if now is not None:
            m._m = list(now)
        return self

    def matrixIsIdentity(self):
        now = self._state()["matrix"]
        return now is None or now == MMatrix()._m

    def matrixIsNotIdentity(self):
        return not self.matrixIsIdentity()

    # Object groups: numbered component sets of the geometry.

    def hasObjectGroup(self, id):
        return int(id) in self._state()["groups"]

    def addObjectGroup(self, id):
        st = self._state()
        if int(id) not in st["groups"]:
            st["groups"].append(int(id))
        return self

    def removeObjectGroup(self, id):
        st = self._state()
        if int(id) in st["groups"]:
            st["groups"].remove(int(id))
            st["comps"].pop(int(id), None)
        return self

    def changeObjectGroupId(self, oldId, newId):
        st = self._state()
        old, new = int(oldId), int(newId)
        if old in st["groups"]:
            st["groups"][st["groups"].index(old)] = new
            if old in st["comps"]:
                st["comps"][new] = st["comps"].pop(old)
        return self

    def objectGroupCount(self):
        return len(self._state()["groups"])

    def objectGroup(self, index):
        groups = self._state()["groups"]
        try:
            return groups[int(index)]
        except IndexError:
            return 0

    def _group_at(self, index):
        groups = self._state()["groups"]
        try:
            return groups[int(index)]
        except IndexError:
            _fail(message="No element at given index")

    def objectGroupType(self, index):
        got = self._state()["comps"].get(self._group_at(index))
        if got is None:
            _fail(message="No element at given index")
        return got[0]

    def objectGroupComponent(self, index):
        got = self._state()["comps"].get(self._group_at(index))
        if got is None:
            _fail(message="No element at given index")
        return _component_object(got[0], got[1])

    def _group_total(self, fn):
        node = self._node()
        if node:
            try:
                if fn == MFn.kMeshEdgeComponent:
                    return int(_cmds.polyEvaluate(node, edge=True))
                if fn == MFn.kMeshPolygonComponent:
                    return int(_cmds.polyEvaluate(node, face=True))
                return int(_cmds.polyEvaluate(node, vertex=True))
            except RuntimeError:
                pass
        return 0

    def _group_state(self, id):
        st = self._state()
        if int(id) not in st["groups"]:
            return self.kInvalidGroup
        got = st["comps"].get(int(id))
        if not got or not got[1]:
            return self.kEmptyGroup
        ids = {x for x in got[1] if not isinstance(x, tuple)}
        if len(ids) >= self._group_total(got[0]) and ids:
            return self.kCompleteGroup
        return self.kPartialGroup

    def objectGroupSubsetState(self, id):
        return self._group_state(id)

    def setObjectGroupComponent(self, id, comp):
        self._store_group_comp(id, comp, "replace")
        return self

    def addObjectGroupComponent(self, id, comp):
        self._store_group_comp(id, comp, "add")
        return self

    def removeObjectGroupComponent(self, id, comp):
        self._store_group_comp(id, comp, "remove")
        return self

    def _store_group_comp(self, id, comp, mode):
        st = self._state()
        if int(id) not in st["groups"]:
            st["groups"].append(int(id))
        have = st["comps"].get(int(id))
        fn, ids = _component_kind(comp)
        if mode == "replace" or have is None or have[0] != fn:
            now = list(ids)
        else:
            current = set(have[1])
            if mode == "add":
                now = list(have[1]) + [x for x in ids if x not in current]
            else:
                drop = set(ids)
                now = [x for x in have[1] if x not in drop]
        st["comps"][int(id)] = (fn, now)

    def copyObjectGroups(self, inGeom):
        other = MFnGeometryData(inGeom)
        st, src = self._state(), other._state()
        st["groups"] = list(src["groups"])
        st["comps"] = {k: (v[0], list(v[1])) for k, v in src["comps"].items()}
        return self

    # Component tags: named component sets that travel with the geometry.

    def componentTags(self, keys=None):
        node = self._node()
        if node:
            try:
                names = list(_cmds.geometryAttrInfo(node + ".outMesh", cnm=True) or [])
            except RuntimeError:
                names = []
        else:
            names = list(self._state()["tags"].keys())
        if keys is None:
            return names
        keys[:] = names
        return None

    def hasComponentTag(self, key):
        return key in (self.componentTags() or [])

    def addComponentTag(self, key):
        if self.hasComponentTag(key):
            return self
        node = self._node()
        if node:
            # The reference adds an empty tag; the command starts from the whole geometry, so clear it after making it.
            _cmds.componentTag(node, cr=True, ntn=key)
            _cmds.componentTag(node, m="clear", tn=key)
        else:
            self._state()["tags"][key] = (MFn.kMeshVertComponent, [])
        return self

    def removeComponentTag(self, key):
        if not self.hasComponentTag(key):
            _fail(status="kFailure", message="Unexpected Internal Failure")
        node = self._node()
        if node:
            _cmds.componentTag(node, d=True, tn=key)
        else:
            self._state()["tags"].pop(key, None)
        return self

    def renameComponentTag(self, key, newKey):
        if not self.hasComponentTag(key):
            _fail(status="kFailure", message="Unexpected Internal Failure")
        node = self._node()
        if node:
            _cmds.componentTag(node, rn=True, tn=key, ntn=newKey)
        else:
            tags = self._state()["tags"]
            tags[newKey] = tags.pop(key)
        return self

    def _tag_selection(self, expression):
        """The component type and indices a tag expression names, from the geometry the data came from."""
        node = self._node()
        if not node:
            got = self._state()["tags"].get(expression)
            return got if got is not None else (MFn.kMeshVertComponent, [])
        try:
            parts = _cmds.geometryAttrInfo(node + ".outMesh", cex=expression, cmp=True) or []
            letter = (_cmds.geometryAttrInfo(node + ".outMesh", cex=expression, ccy=True) or "unknown")
        except RuntimeError:
            _fail()
        fn = {"v": MFn.kMeshVertComponent, "e": MFn.kMeshEdgeComponent, "f": MFn.kMeshPolygonComponent}.get(letter, MFn.kMeshVertComponent)
        total = self._group_total(fn)
        ids = []
        for part in parts:
            inner = part.rpartition("[")[2].rstrip("]")
            if inner == "*":
                ids.extend(range(total))
            elif ":" in inner:
                a, b = inner.split(":")
                ids.extend(range(int(a), int(b) + 1))
            elif inner:
                ids.append(int(inner))
        return fn, sorted(set(ids))

    def componentTagContents(self, key):
        if not self.hasComponentTag(key):
            _fail()
        fn, ids = self._tag_selection(key)
        if not ids:
            return MObject()
        return _component_object(fn, ids)

    def setComponentTagContents(self, key, comp):
        if not self.hasComponentTag(key):
            _fail(status="kFailure", message="Unexpected Internal Failure")
        fn, ids = _component_kind(comp)
        node = self._node()
        if node:
            number, letters = _component_selector(fn, ids)
            if ids:
                _cmds.componentTag(node + "." + number + "[" + letters + "]", m="replace", tn=key)
            else:
                _cmds.componentTag(node, m="clear", tn=key)
        else:
            self._state()["tags"][key] = (fn, list(ids))
        return self

    def componentTagType(self, key):
        fn, _ = self._tag_selection(key)
        return fn

    def componentTagCategory(self, key):
        node = self._node()
        if node:
            try:
                letter = _cmds.geometryAttrInfo(node + ".outMesh", cex=key, ccy=True) or "unknown"
                subset = _cmds.geometryAttrInfo(node + ".outMesh", cex=key, sbs=True)
            except RuntimeError:
                return self.kUnsupported
            if subset == 0:
                return self.kNull
            return {"v": self.kVerts, "e": self.kEdges, "f": self.kFaces}.get(letter, self.kNull)
        got = self._state()["tags"].get(key)
        if got is None:
            return self.kUnsupported
        if not got[1]:
            return self.kNull
        return {MFn.kMeshVertComponent: self.kVerts, MFn.kMeshEdgeComponent: self.kEdges, MFn.kMeshPolygonComponent: self.kFaces}.get(got[0], self.kUnsupported)

    def componentTagExpressionSubsetState(self, expression, componentType=0):
        node = self._node()
        if node:
            try:
                state = _cmds.geometryAttrInfo(node + ".outMesh", cex=expression, sbs=True)
            except RuntimeError:
                return self.kInvalidGroup
            return {0: self.kEmptyGroup, 2: self.kCompleteGroup}.get(state, self.kPartialGroup)
        got = self._state()["tags"].get(expression)
        if got is None:
            return self.kInvalidGroup
        if not got[1]:
            return self.kEmptyGroup
        if len(got[1]) >= self._group_total(got[0]):
            return self.kCompleteGroup
        return self.kPartialGroup

    def resolveComponentTagExpression(self, expression, componentType=0):
        expr = (expression or "*").strip()
        if not self._node() and expr not in self._state()["tags"]:
            _fail(message="no geometry to resolve components on")
        fn, ids = self._tag_selection(expr)
        comp = MFnSingleIndexedComponent()
        out = comp.create(fn)
        if len(ids) >= self._group_total(fn) and ids:
            comp.setCompleteData(len(ids))
        else:
            comp.addElements(ids)
        return out


_GEOMETRY_STATE = {}


_COMPONENT_LETTERS = {MFn.kMeshVertComponent: "vtx", MFn.kMeshEdgeComponent: "e", MFn.kMeshPolygonComponent: "f"}


def _component_kind(comp):
    if not isinstance(comp, MObject) or comp._kind != "comp":
        _fail()
    return comp._fn, list(comp._comp)


def _component_selector(fn, ids):
    """A component object's letter and index expression, as the geometry commands take them."""
    letter = _COMPONENT_LETTERS.get(fn)
    if letter is None:
        _fail(status="kNotImplemented", message="component type cannot be a tag or group")
    plain = [x for x in ids if not isinstance(x, tuple)]
    pieces = []
    for a, b in _compress_ids(plain):
        pieces.append(str(a) if a == b else "%d:%d" % (a, b))
    return letter, ",".join(pieces)


class MFnMeshData(MFnGeometryData):
    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kMeshData:
            _fail()

    def type(self):
        return MFn.kMeshData

    def create(self):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kMeshData, _MeshValue()
        self._obj = o
        return MObject(o)


class MFnSphereData(MFnBase):
    """A sphere data object: its radius, kept in the data value itself."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kSphereData:
            _fail(message="(kInvalidParameter): the object is not sphere data")

    def create(self, rad=1.0, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kSphereData, [float(rad)]
        self._obj = o
        _put_arg(status, 0)
        return MObject(o)

    def radius(self, status=None):
        self._check(self._obj)
        _put_arg(status, 0)
        return float(self._obj._data[0])

    def setRadius(self, rad):
        self._check(self._obj)
        self._obj._data[0] = float(rad)
        return None

    def type(self):
        return MFnData.kSphere

    @staticmethod
    def className():
        return "MFnSphereData"


class _TransformMatrix(MMatrix):
    """A matrix value that remembers it came from a transformation."""

    __slots__ = ()


class MFnMatrixData(MFnBase):
    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kMatrixData:
            _fail()

    def create(self, m=None):
        o = MObject()
        o._kind, o._fn = "data", MFn.kMatrixData
        if isinstance(m, MTransformationMatrix):
            o._data = _TransformMatrix(m.asMatrix())
        else:
            o._data = MMatrix(m) if m is not None else MMatrix()
        self._obj = o
        return MObject(o)

    def matrix(self):
        self._check(self._obj)
        return MMatrix(self._obj._data)

    def transformation(self):
        return MTransformationMatrix(self.matrix())

    def isTransformation(self):
        return isinstance(self._obj._data, _TransformMatrix)

    def set(self, m):
        self._check(self._obj)
        if isinstance(m, MTransformationMatrix):
            self._obj._data = _TransformMatrix(m.asMatrix())
        else:
            self._obj._data = MMatrix(m._m if isinstance(m, _MatrixBase) else m.asMatrix())
        return self


class MFnStringData(MFnBase):
    def create(self, s=""):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kStringData, str(s)
        self._obj = o
        return MObject(o)

    def string(self):
        return self._obj._data

    def set(self, s):
        self._obj._data = str(s)
        return self


# ---------------------------------------------------------------------------------------------------------------------
# Components


class MWeight:
    """The two numbers a component keeps per element: its influence and the seam share of it."""

    __slots__ = ("_influence", "_seam")

    def __init__(self, influence=0.0, seam=0.0):
        if isinstance(influence, MWeight):
            self._influence = influence._influence
            self._seam = influence._seam
            return
        self._influence = _f32(influence)
        self._seam = _f32(seam)

    def influence(self):
        return self._influence

    def seam(self):
        return self._seam

    def setInfluence(self, value):
        self._influence = _f32(value)
        return None

    def setSeam(self, value):
        self._seam = _f32(value)
        return None

    @staticmethod
    def className():
        return "MWeight"

    def __eq__(self, other):
        return isinstance(other, MWeight) and self._influence == other._influence and self._seam == other._seam

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash((self._influence, self._seam))

    def __repr__(self):
        return "MWeight(%s, %s)" % (_num(self._influence), _num(self._seam))


# The component function sets name the same value.
_ComponentWeight = MWeight


def _weight_numbers(value):
    """(influence, seam) from a weight value, a pair or one number."""
    if hasattr(value, "influence") and hasattr(value, "seam"):
        return float(value.influence()), float(value.seam())
    if isinstance(value, (int, float)):
        return float(value), 0.0
    try:
        pair = list(value)
    except TypeError:
        _fail()
    if len(pair) == 1:
        return float(pair[0]), 0.0
    return float(pair[0]), float(pair[1])


class MFnComponent(MFnBase):
    def _check(self, obj):
        if obj._kind != "comp":
            _fail()

    @property
    def elementCount(self):
        return _CInt(len(self._obj._comp))

    @property
    def componentType(self):
        return self._obj._fn

    def _weights(self, create=False):
        store = self._obj._state
        got = store.get("weights")
        if got is None and create:
            got = [None] * len(self._obj._comp)
            store["weights"] = got
        if got is not None:
            while len(got) < len(self._obj._comp):
                got.append(None)
        return got

    @property
    def hasWeights(self):
        got = self._weights()
        return bool(got) and any(w is not None for w in got)

    @property
    def isComplete(self):
        return bool(self._obj._state.get("complete", False))

    def setComplete(self, complete=True):
        self._obj._state["complete"] = bool(complete)
        return None

    def weight(self, index):
        got = self._weights()
        if not 0 <= int(index) < len(self._obj._comp):
            _fail(status="kFailure", message="Object does not exist")
        if got is None or got[int(index)] is None:
            _fail(status="kFailure", message="Object does not exist")
        influence, seam = got[int(index)]
        return _ComponentWeight(influence, seam)

    def setWeight(self, index, weight):
        if not 0 <= int(index) < len(self._obj._comp):
            _fail(status="kInvalidParameter", message="Index not in valid range")
        got = self._weights(create=True)
        got[int(index)] = _weight_numbers(weight)
        return None

    def setWeights(self, weight):
        pair = _weight_numbers(weight)
        got = self._weights(create=True)
        for i in range(len(got)):
            got[i] = pair
        return None

    @property
    def isEmpty(self):
        return not self._obj._comp

    def isEqual(self, o):
        return sorted(self._obj._comp) == sorted(o._comp)


class MFnSingleIndexedComponent(MFnComponent):
    def create(self, fn):
        self._obj = _component_object(fn, [])
        return self._obj

    def addElement(self, i):
        self._obj._comp.append(int(i))
        return self

    def addElements(self, seq):
        self._obj._comp.extend(int(i) for i in seq)
        return self

    def element(self, i):
        return self._obj._comp[i]

    def elementMax(self):
        ids = self._obj._comp
        return max(int(i) for i in ids) + 1 if ids else 0

    def getElements(self):
        return MIntArray(self._obj._comp)

    def setCompleteData(self, n):
        self._obj._comp = list(range(n))
        return self

    def getCompleteData(self):
        return len(self._obj._comp)


class MFnDoubleIndexedComponent(MFnComponent):
    @property
    def isComplete(self):
        return "complete" in self._obj._state

    def create(self, fn):
        self._obj = _component_object(fn, [])
        return self._obj

    def addElement(self, a, b):
        self._obj._comp.append((int(a), int(b)))
        return self

    def addElements(self, a, b):
        self._obj._comp.extend((int(x), int(y)) for x, y in zip(a, b))
        return self

    def getElement(self, i):
        return self._obj._comp[i]

    def getElements(self):
        return (MIntArray([x for x, _ in self._obj._comp]), MIntArray([y for _, y in self._obj._comp]))

    def setCompleteData(self, maxU, maxV):
        u, v = int(maxU), int(maxV)
        self._obj._comp = [(i, j) for i in range(u) for j in range(v)]
        self._obj._state["complete"] = (u, v)
        return self

    def getCompleteData(self):
        return self._obj._state.get("complete", (0, 0))


class MFnTripleIndexedComponent(MFnComponent):
    def create(self, fn):
        self._obj = _component_object(fn, [])
        return self._obj

    def addElement(self, s, t, u):
        self._obj._comp.append((int(s), int(t), int(u)))
        return self

    def addElements(self, s, t, u):
        self._obj._comp.extend((int(a), int(b), int(c)) for a, b, c in zip(s, t, u))
        return self

    def getElement(self, i):
        return self._obj._comp[i]

    def getElements(self):
        return (
            MIntArray([a for a, _, _ in self._obj._comp]),
            MIntArray([b for _, b, _ in self._obj._comp]),
            MIntArray([c for _, _, c in self._obj._comp]),
        )

    def setCompleteData(self, maxS, maxT, maxU):
        s, t, u = int(maxS), int(maxT), int(maxU)
        self._obj._comp = [(a, b, c) for a in range(s) for b in range(t) for c in range(u)]
        self._obj._state["complete"] = (s, t, u)
        return self

    def getCompleteData(self):
        return self._obj._state.get("complete", (0, 0, 0))


# ---------------------------------------------------------------------------------------------------------------------
# The standard surface shader


# The shader's scalar and colour parameters, by the accessor suffix and the attribute each reads. Scalars are plain
# floats; colours are three floats on one attribute. The reference groups them the same way and the names match.
_STANDARD_SCALARS = (
    "base",
    "diffuseRoughness",
    "metalness",
    "specular",
    "specularRoughness",
    "specularIOR",
    "specularAnisotropy",
    "specularRotation",
    "transmission",
    "transmissionDepth",
    "transmissionScatterAnisotropy",
    "transmissionDispersion",
    "transmissionExtraRoughness",
    "subsurface",
    "subsurfaceScale",
    "subsurfaceAnisotropy",
    "sheen",
    "sheenRoughness",
    "coat",
    "coatRoughness",
    "coatIOR",
    "coatAnisotropy",
    "coatRotation",
    "coatAffectColor",
    "coatAffectRoughness",
    "emission",
    "thinFilmThickness",
    "thinFilmIOR",
)

_STANDARD_COLORS = (
    "baseColor",
    "specularColor",
    "transmissionColor",
    "transmissionScatter",
    "subsurfaceColor",
    "subsurfaceRadius",
    "sheenColor",
    "coatColor",
    "emissionColor",
    "opacity",
)


def _color_attr(v):
    """A three- or four-float attribute as an MColor; the alpha is 1 unless the attribute carries one."""
    if isinstance(v, (list, tuple)) and len(v) == 1 and isinstance(v[0], (list, tuple)):
        v = v[0]
    a = list(v) if isinstance(v, (list, tuple)) else [v]
    while len(a) < 3:
        a.append(0.0)
    return MColor(a[0], a[1], a[2], a[3] if len(a) > 3 else 1.0)


class MFnStandardSurfaceShader(MFnDependencyNode):
    """The standard surface material: its parameters are attributes of the node it holds."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if _api("node.info", id=_check_node(obj))["type"] != "standardSurface":
            _fail()

    def create(self, UIvisible=True):
        kw = {"skipSelect": not UIvisible}
        self._obj = _node_object(_node_id_named(_cmds.createNode("standardSurface", **kw)))
        self._path = None
        return self.object()

    def _float(self, name):
        return float(_cmds.getAttr(self._nm() + "." + name))

    def _set_float(self, name, value):
        _cmds.setAttr(self._nm() + "." + name, float(value))
        return self

    def _color(self, name):
        return _color_attr(_cmds.getAttr(self._nm() + "." + name))

    def _set_color(self, name, value):
        _cmds.setAttr(self._nm() + "." + name, float(value.r), float(value.g), float(value.b))
        return self

    def _get_bool(self, name):
        return bool(_cmds.getAttr(self._nm() + "." + name))

    def _set_bool(self, name, value):
        _cmds.setAttr(self._nm() + "." + name, bool(value))
        return self

    def thinWalled(self):
        return self._get_bool("thinWalled")

    def setThinWalled(self, value):
        return self._set_bool("thinWalled", value)


def _standard_accessors():
    for name in _STANDARD_SCALARS:
        def get(self, name=name):
            return self._float(name)

        def put(self, value, name=name):
            return self._set_float(name, value)

        setattr(MFnStandardSurfaceShader, name, get)
        setattr(MFnStandardSurfaceShader, "set" + name[0].upper() + name[1:], put)
    for name in _STANDARD_COLORS:
        def getc(self, name=name):
            return self._color(name)

        def putc(self, value, name=name):
            return self._set_color(name, value)

        setattr(MFnStandardSurfaceShader, name, getc)
        setattr(MFnStandardSurfaceShader, "set" + name[0].upper() + name[1:], putc)


_standard_accessors()


# ---------------------------------------------------------------------------------------------------------------------
# Assemblies


class MFnAssembly(MFnDagNode):
    """An assembly node. The scene has no assembly type, so every representation call reports failure."""

    # The node types an assembly can have: none of them exist in the scene, so every instance these wrap is rejected.
    _ASSEMBLY_TYPES = ("assembly", "assemblyDefinition", "assemblyReference")

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if _api("node.info", id=_check_node(obj))["type"] not in self._ASSEMBLY_TYPES:
            _fail()

    def type(self):
        return MFn.kAssembly

    def setObject(self, obj):
        MFnDagNode.setObject(self, obj)
        if isinstance(obj, MDagPath):
            self._check(self._obj)
        return self

    @staticmethod
    def getTopLevelAssemblies():
        return MObjectArray()

    def _representation(self):
        """The assembly a representation call works on; without one the call fails the way the reference's does."""
        if not isinstance(self._obj, MObject) or self._obj._kind != "node":
            _fail(status="kFailure", message="Object does not exist")
        _check_node(self._obj)
        _fail(status="kFailure", message="The scene has no assemblies")

    def createRepresentation(self, input, type, representation=None, undoRedo=None):
        return self._representation()

    def postLoad(self):
        return self._representation()

    def activate(self, representation):
        return self._representation()

    def getActive(self):
        return self._representation()

    def activateNonRecursive(self, representation):
        return self._representation()

    def canActivate(self):
        return self._representation()

    def isActive(self, representation):
        return self._representation()

    def getInitialRep(self):
        return self._representation()

    def getRepresentations(self):
        return self._representation()

    def getRepType(self, representation):
        return self._representation()

    def getRepLabel(self, representation):
        return self._representation()

    def repTypes(self):
        return self._representation()

    def deleteRepresentation(self, representation):
        return self._representation()

    def deleteAllRepresentations(self):
        return self._representation()

    def getRepNamespace(self):
        return self._representation()

    def setRepName(self, representation, newName):
        return self._representation()

    def setRepLabel(self, representation, label):
        return self._representation()

    def importFile(self, fileName, type=None, preserveReferences=False, nameSpace=None, ignoreVersion=False):
        return self._representation()

    def getAbsoluteRepNamespace(self):
        return self._representation()

    def isTopLevel(self):
        return self._representation()

    def supportsEdits(self):
        return self._representation()

    def supportsMemberChanges(self):
        return self._representation()

    def canRepApplyEdits(self, representation):
        return self._representation()

    def handlesAddEdits(self):
        return self._representation()

    def getParentAssembly(self):
        return self._representation()

    def getSubAssemblies(self):
        return self._representation()


class MFnToolContext(MFnBase):
    """A tool context node: its name and the title it shows in the interface."""

    def _check(self, obj):
        if obj._kind != "node":
            _fail()

    def name(self, status=None):
        from_status = status
        try:
            return str(_api("node.info", id=self._id())["name"])
        finally:
            if from_status is not None:
                try:
                    from_status._code = 0
                except Exception:
                    pass

    def title(self, status=None):
        """The node's type as the tool's title; the host keeps no separate display title on a context."""
        info = _api("node.info", id=self._id())
        names = {"selectContext": "Select Tool", "moveContext": "Move Tool", "rotateContext": "Rotate Tool", "scaleContext": "Scale Tool"}
        return str(names.get(info["type"], info["type"]))


class MFnFalloffData(MFnData):
    """The falloff function a falloff node evaluates: create keeps the function and call runs it."""

    def __init__(self, obj=None, status=None):
        MFnData.__init__(self, obj)

    def type(self):
        # The host has no falloff-data type of its own; the value travels as plug-in data.
        return MFn.kPluginData

    def create(self, function, status=None):
        o = MObject()
        o._kind = "data"
        o._fn = MFn.kPluginData
        o._data = {"falloff": function}
        self._obj = o
        return MObject(o)

    def call(self, accessor):
        """Runs the stored function with the accessor and answers its return value."""
        d = self._obj._data
        if not isinstance(d, dict) or "falloff" not in d:
            _fail(message="(kFailure): The falloff data has no function")
        return d["falloff"](accessor)


class MFnSubdData(MFnData):
    """A subdivision-surface data value: created empty here, with the host's subdiv data kind."""

    def __init__(self, obj=None, status=None):
        MFnData.__init__(self, obj)

    def type(self):
        return MFn.kSubdivData

    def create(self, status=None):
        o = MObject()
        o._kind = "data"
        o._fn = MFn.kSubdivData
        o._data = None
        self._obj = o
        return MObject(o)


class MFnNurbsCurveData(MFnData):
    """A NURBS curve data value: created empty here, with the host's curve data kind."""

    def __init__(self, obj=None, status=None):
        MFnData.__init__(self, obj)

    def type(self):
        return MFn.kNurbsCurveData

    def create(self, status=None):
        o = MObject()
        o._kind = "data"
        o._fn = MFn.kNurbsCurveData
        o._data = None
        self._obj = o
        return MObject(o)
