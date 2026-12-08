# aztek.api.OpenAztek, iterators over selections, the DAG, the graph and mesh components.


class MItSelectionList:
    kUnknownItem = -1
    kDagSelectionItem = 0
    kAnimSelectionItem = 1
    kDNselectionItem = 2
    kPlugSelectionItem = 3

    def __init__(self, sel, filter=MFn.kInvalid):
        self._sel = sel
        self._filter = filter
        self.reset()

    def _keeps(self, i):
        if self._filter == MFn.kInvalid:
            return True
        it = self._sel._items[i]
        if it.comp is not None and it.comp.hasFn(self._filter):
            return True
        if _node_object(it.node).hasFn(self._filter):
            return True
        # A selected transform counts as the shape below it: filtering by kMesh finds a selected cube.
        if it.plug is None and it.comp is None:
            below = _shape_below(it.node)
            return below != it.node and _node_object(below).hasFn(self._filter)
        return False

    def _skip(self):
        while self._i < len(self._sel._items) and not self._keeps(self._i):
            self._i += 1

    def reset(self):
        self._i = 0
        self._skip()
        return self

    def setFilter(self, filter):
        self._filter = filter
        return self

    def isDone(self):
        return self._i >= len(self._sel._items)

    def next(self):
        self._i += 1
        self._skip()
        return self

    def itemType(self):
        it = self._sel._items[self._i]
        if it.plug is not None:
            return MItSelectionList.kPlugSelectionItem
        return MItSelectionList.kDagSelectionItem if _api("node.info", id=it.node)["dag"] else MItSelectionList.kDNselectionItem

    def getDagPath(self):
        return self._sel.getDagPath(self._i)

    def getDependNode(self):
        return self._sel.getDependNode(self._i)

    def getPlug(self):
        return self._sel.getPlug(self._i)

    def getComponent(self):
        return self._sel.getComponent(self._i)

    def hasComponents(self):
        return self._sel._items[self._i].comp is not None

    def getStrings(self):
        return self._sel.getSelectionStrings(self._i)


class MItDag:
    kInvalidType = 0
    kDepthFirst = 1
    kBreadthFirst = 2

    def __init__(self, traversalType=kDepthFirst, filterType=MFn.kInvalid):
        self._root = None
        self.reset(None, traversalType, filterType)

    def reset(self, root=None, traversalType=None, filterType=None):
        if traversalType is not None:
            self._trav = traversalType
        if filterType is not None:
            self._filter = filterType
        if root is not None:
            self._root = root._leaf() if isinstance(root, MDagPath) else _check_node(root)
        if self._root:
            self._stack = [(self._root, 0)]
        else:
            self._stack = [(r, 0) for r in _api("node.roots") if _api("node.info", id=r)["dag"]]
            if self._trav == MItDag.kDepthFirst:
                self._stack.reverse()
        self._cur = None
        self._pruned = False
        self._advance()
        return self

    def _advance(self):
        while self._stack:
            if self._trav == MItDag.kDepthFirst:
                id, depth = self._stack.pop()
            else:
                id, depth = self._stack.pop(0)
            info = _api("node.info", id=id)
            if not info:
                continue
            kids = [(k, depth + 1) for k in info["children"]]
            if self._trav == MItDag.kDepthFirst:
                self._stack.extend(reversed(kids))
            else:
                self._stack.extend(kids)
            self._kids = len(kids)
            if self._filter == MFn.kInvalid or _node_object(id).hasFn(self._filter):
                self._cur = (id, depth)
                return
        self._cur = None

    def isDone(self):
        return self._cur is None

    def next(self):
        self._advance()
        return self

    def prune(self):
        """Don't go below the current node."""
        if self._cur is None:
            return self
        kids = set(_api("node.info", id=self._cur[0])["children"])
        self._stack = [e for e in self._stack if e[0] not in kids]
        return self

    def currentItem(self):
        if self._cur is None:
            _fail(status="kFailure", message="Iterator is done")
        return _node_object(self._cur[0])

    def getPath(self):
        return MDagPath._of(self.currentItem()._id)

    def fullPathName(self):
        return _api("node.info", id=self.currentItem()._id)["full"]

    def partialPathName(self):
        return _api("node.info", id=self.currentItem()._id)["path"]

    def depth(self):
        return self._cur[1] if self._cur else 0

    def root(self):
        return _node_object(self._root) if self._root else _world_object()

    def instanceCount(self, total=False):
        return 1

    def isInstanced(self, indirect=True):
        return False

    def traversalType(self):
        return self._trav

    def getType(self, status=None):
        return self._trav

    def traverseUnderWorld(self, flag):
        # Nothing in the host lives under the world, so the flag is remembered and the walk is unchanged.
        self._underWorld = bool(flag)
        return None

    def willTraverseUnderWorld(self, status=None):
        return getattr(self, "_underWorld", False)


class MItDependencyNodes:
    def __init__(self, filter=MFn.kInvalid):
        self._filter = filter
        self.reset()

    def reset(self, filter=None):
        if filter is not None:
            self._filter = filter
        self._ids = _api("node.all")
        self._i = -1
        self.next()
        return self

    def next(self):
        self._i += 1
        while self._i < len(self._ids) and self._filter != MFn.kInvalid and not _node_object(self._ids[self._i]).hasFn(self._filter):
            self._i += 1
        return self

    def isDone(self):
        return self._i >= len(self._ids)

    def thisNode(self):
        if self.isDone():
            _fail(status="kFailure", message="Iterator is done")
        return _node_object(self._ids[self._i])


class MItDependencyGraph:
    kDownstream = 0
    kUpstream = 1
    kDepthFirst = 0
    kBreadthFirst = 1
    kNodeLevel = 0
    kPlugLevel = 1
    kDependsOn = 0
    kConnectedTo = 1
    kEvaluationGraph = 2

    def __init__(self, root, filter=MFn.kInvalid, direction=kDownstream, traversal=kDepthFirst, level=None, relationship=kDependsOn):
        if isinstance(root, MPlug):
            self._root_id = root._info()["node"]
            self._root_plug = MPlug(root)
        else:
            self._root_id = _check_node(root)
            self._root_plug = None
        if level is None:
            level = MItDependencyGraph.kPlugLevel if self._root_plug is not None else MItDependencyGraph.kNodeLevel
        self._filter = self._initial_filter = filter
        self._dir, self._trav, self._level = direction, traversal, level
        self._relationship = relationship
        self._prune_filter = False
        self._world_space = False
        self.reset()

    def reset(self):
        root_plug = self._root_plug
        self._stack = [(self._root_id, root_plug, (self._root_id,), (root_plug,))]
        self._seen = set()
        self._visited = []
        self._cur = None
        self._prev = None
        self._advance()
        return self

    def resetTo(self, root, filter=MFn.kInvalid, direction=kDownstream, traversal=kDepthFirst, level=None, relationship=kDependsOn):
        self.__init__(root, filter, direction, traversal, level, relationship)
        return self

    # -- what the iterator walks

    def _item_key(self, id, plug):
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            return ("plug", plug.name())
        return ("node", id)

    def _node_neighbours(self, id):
        out = []
        for s, d in _api("node.connections", id=id):
            sid, _ = _split_plug(s)
            did, _ = _split_plug(d)
            if self._dir == MItDependencyGraph.kDownstream and sid == id and did != id:
                out.append((did, MPlug._named(d)))
            elif self._dir == MItDependencyGraph.kUpstream and did == id and sid != id:
                out.append((sid, MPlug._named(s)))
        return out

    def _plug_neighbours(self, plug):
        out = []
        name = plug.name()
        id = plug._info()["node"]
        for s, d in _api("node.connections", id=id):
            if self._dir == MItDependencyGraph.kDownstream and s == name and d != name:
                out.append((_split_plug(d)[0], MPlug._named(d)))
            elif self._dir == MItDependencyGraph.kUpstream and d == name and s != name:
                out.append((_split_plug(s)[0], MPlug._named(s)))
        return out

    def _neighbours(self, id, plug, node_path, plug_path):
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            pairs = self._plug_neighbours(plug)
        else:
            pairs = self._node_neighbours(id)
        return [(nid, p, node_path + (nid,), plug_path + (p,)) for nid, p in pairs]

    def _advance(self):
        while self._stack:
            entry = self._stack.pop() if self._trav == MItDependencyGraph.kDepthFirst else self._stack.pop(0)
            id, plug, node_path, plug_path = entry
            key = self._item_key(id, plug)
            if key in self._seen:
                continue
            self._seen.add(key)
            matches = self._filter == MFn.kInvalid or _node_object(id).hasFn(self._filter)
            if not (self._prune_filter and not matches):
                nxt = self._neighbours(id, plug, node_path, plug_path)
                self._stack.extend(reversed(nxt) if self._trav == MItDependencyGraph.kDepthFirst else nxt)
            if matches:
                if self._cur is not None:
                    self._prev = self._cur
                self._cur = entry
                self._visited.append((id, plug))
                return
        if self._cur is not None:
            self._prev = self._cur
        self._cur = None

    def isDone(self):
        return self._cur is None

    def next(self):
        self._advance()
        return self

    def prune(self):
        """Don't go beyond the current item."""
        if self._cur is None:
            return self
        id, plug, _, _ = self._cur
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            away = {p.name() for _, p in self._plug_neighbours(plug)}
            self._stack = [e for e in self._stack if e[1] is None or e[1].name() not in away]
        else:
            away = {n for n, _ in self._node_neighbours(id)}
            self._stack = [e for e in self._stack if e[0] not in away]
        return self

    # -- the current item

    def currentNode(self):
        if self._cur is None:
            _fail(status="kFailure", message="Iterator is done")
        return _node_object(self._cur[0])

    currentItem = currentNode

    def thisNode(self):
        return self.currentNode()

    def currentPlug(self):
        if self._cur is None or self._cur[1] is None:
            return MPlug()
        return MPlug(self._cur[1])

    thisPlug = currentPlug

    def previousPlug(self):
        if self._prev is None or self._prev[1] is None:
            return MPlug()
        return MPlug(self._prev[1])

    def thisNodeHasUnknownType(self):
        return False

    def nodeDepth(self):
        return len(self._cur[2]) - 1 if self._cur is not None else 0

    def rootNode(self):
        return _node_object(self._root_id)

    def rootPlug(self):
        return MPlug(self._root_plug) if self._root_plug else MPlug()

    def getNodesVisited(self, arr=None):
        got = MObjectArray([_node_object(i) for i, _ in self._visited])
        if arr is None:
            return got
        arr[:] = list(got)
        return None

    def getPlugsVisited(self, arr=None):
        got = MPlugArray([p for _, p in self._visited if p is not None])
        if arr is None:
            return got
        arr[:] = list(got)
        return None

    def getNodePath(self, path=None):
        if self._cur is None:
            _fail(status="kFailure", message="Iterator is done")
        got = MObjectArray([_node_object(i) for i in self._cur[2]])
        if path is None:
            return got
        path[:] = list(got)
        return None

    def getPlugPath(self, path=None):
        if self._cur is None:
            _fail(status="kFailure", message="Iterator is done")
        got = MPlugArray([p for p in self._cur[3] if p is not None])
        if path is None:
            return got
        path[:] = list(got)
        return None

    # -- the settings

    def currentFilter(self):
        return self._filter

    def setCurrentFilter(self, filter=MFn.kInvalid):
        self._filter = filter
        return None

    def resetFilter(self):
        self._filter = self._initial_filter
        return None

    def isPruningOnFilter(self):
        return self._prune_filter

    def enablePruningOnFilter(self):
        self._prune_filter = True
        return None

    def disablePruningOnFilter(self):
        self._prune_filter = False
        return None

    def isDirectionDownStream(self):
        return self._dir == MItDependencyGraph.kDownstream

    def currentDirection(self):
        return self._dir

    def toggleDirection(self):
        self._dir = MItDependencyGraph.kUpstream if self._dir == MItDependencyGraph.kDownstream else MItDependencyGraph.kDownstream
        self.reset()
        return None

    def isTraversalDepthFirst(self):
        return self._trav == MItDependencyGraph.kDepthFirst

    def currentTraversal(self):
        return self._trav

    def toggleTraversal(self):
        self._trav = MItDependencyGraph.kBreadthFirst if self._trav == MItDependencyGraph.kDepthFirst else MItDependencyGraph.kDepthFirst
        self.reset()
        return None

    def atNodeLevel(self):
        return self._level == MItDependencyGraph.kNodeLevel

    def currentLevel(self):
        return self._level

    def toggleLevel(self):
        self._level = MItDependencyGraph.kPlugLevel if self._level == MItDependencyGraph.kNodeLevel else MItDependencyGraph.kNodeLevel
        self.reset()
        return None

    def currentRelationship(self):
        return self._relationship

    def setCurrentRelationship(self, relationship):
        if relationship not in (MItDependencyGraph.kDependsOn, MItDependencyGraph.kConnectedTo, MItDependencyGraph.kEvaluationGraph):
            _fail(message="Unknown relationship")
        self._relationship = relationship
        self.reset()
        return None

    def setTraversalOverWorldSpaceDependents(self, on):
        # The host keeps no world-space dependency graph, so the flag is kept and the walk stays in the local graph.
        self._world_space = bool(on)
        return None

    def isTraversingOverWorldSpaceDependents(self):
        return self._world_space


class _MeshIter:
    """Walks a mesh's components: all of them, or those of a component object."""

    _fn = MFn.kMeshVertComponent

    def __init__(self, obj, component=None):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            self._shape = path._leaf()
        elif isinstance(obj, MObject):
            self._shape = _check_node(obj)
            self._shape = _shape_below(self._shape, "mesh")
        else:
            _fail()
        if not _node_object(self._shape).hasFn(MFn.kMesh):
            _fail()
        self._set_component(component)
        self._k = 0

    def _set_component(self, component):
        self._n = None
        if component is None or component.isNull():
            self._ids = None
            return
        if component._kind != "comp" or component._fn != self._fn:
            _fail()
        self._ids = _mesh_data(self._shape).compact(self._fn, component._comp)

    def _m(self):
        return _mesh_data(self._shape)

    def _total(self):
        raise NotImplementedError

    def _index(self):
        if self.isDone():
            _fail(status="kFailure", message="Iterator is done")
        return self._k if self._ids is None else self._ids[self._k]

    def index(self):
        return self._index()

    def isDone(self):
        # The count is taken once a walk starts: a loop of next() and isDone() should not ask the scene each step.
        n = self.__dict__.get("_n")
        if n is None:
            n = self._n = self._total() if self._ids is None else len(self._ids)
        return self._k >= n

    def next(self):
        self._k += 1
        return self

    def reset(self, *args):
        if args:
            obj = args[0]
            self.__init__(obj, args[1] if len(args) > 1 else None)
        self._k = 0
        self._n = None
        return self

    def count(self):
        return self._total()

    def setIndex(self, index):
        total = self._total()
        if not 0 <= index < total:
            _fail(message="Index out of range")
        prev = self._index() if not self.isDone() else -1
        self._ids = None
        self._n = None
        self._k = index
        return prev

    def currentItem(self):
        return _component_object(self._fn, [self._index()])


class MItMeshVertex(_MeshIter):
    _fn = MFn.kMeshVertComponent

    def _total(self):
        return self._m().num_vertices

    def position(self, space=MSpace.kObject):
        return self._m().point(self._index(), space)

    def setPosition(self, point, space=MSpace.kObject):
        m = self._m()
        _pending_write(m, self._index(), m.to_object(point, space))
        return self

    def translateBy(self, vector, space=MSpace.kObject):
        return self.setPosition(self.position(space) + vector, space)

    def updateSurface(self):
        _flush_points()
        return self

    def geomChanged(self):
        # Points written since the last step are in, and the cached count has to come from the mesh again.
        _flush_points()
        self._n = None
        self._m()
        return self

    def vertex(self):
        return self.currentItem()

    def getNormal(self, *args):
        """getNormal(space) or getNormal(faceId, space)."""
        m = self._m()
        i = self._index()
        if args and isinstance(args[0], int) and len(args) == 2:
            return m.corner_normal(m.corner(args[0], i), args[1])
        return m.vertex_normal(i, args[0] if args else MSpace.kObject)

    def getNormals(self, space=MSpace.kObject):
        m = self._m()
        i = self._index()
        return MVectorArray([m.corner_normal(m.corner(f, i), space) for f in m.vertex_faces()[i]])

    def getNormalIndices(self):
        ids = self._m().normal_ids()[0]
        return MIntArray([ids[c] for c in self._corners()])

    def numConnectedEdges(self):
        return len(self._m().vertex_edges()[self._index()])

    def numConnectedFaces(self):
        return len(self._m().vertex_faces()[self._index()])

    def getConnectedVertices(self):
        m = self._m()
        i = self._index()
        out = MIntArray()
        for e in m.vertex_edges()[i]:
            a, b = m.edge_ends(e)
            list.append(out, b if a == i else a)
        return out

    def getConnectedEdges(self):
        return MIntArray(self._m().vertex_edges()[self._index()])

    def getConnectedFaces(self):
        return MIntArray(self._m().vertex_faces()[self._index()])

    connectedVertices = getConnectedVertices
    connectedEdges = getConnectedEdges
    connectedFaces = getConnectedFaces

    def connectedToEdge(self, edge):
        return edge in self._m().vertex_edges()[self._index()]

    def connectedToFace(self, face):
        return face in self._m().vertex_faces()[self._index()]

    def onBoundary(self):
        m = self._m()
        ef = m.edge_faces()
        return any(len(ef[e]) == 1 for e in m.vertex_edges()[self._index()])

    def getColor(self, *args):
        colorSetName = args[-1] if args and isinstance(args[-1], str) else None
        c = self._m().color_at(self._corners()[0], colorSetName)
        return MColor(*c) if c is not None else MColor()

    def hasColor(self, faceId=None):
        m = self._m()
        if not m.colors()["values"]:
            return False
        if faceId is None:
            return any(m.color_at(c) is not None for c in self._corners())
        return m.color_at(m.corner(faceId, self._index())) is not None

    def getColors(self, colorSetName=None):
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return MColorArray()
        out = MColorArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            out.append(MColor(*v) if v is not None else MColor())
        return out

    def getColorIndices(self, colorSetName=None):
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return MIntArray()
        seen = {}
        out = MIntArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            key = tuple(round(float(x), 5) for x in v) if v is not None else None
            if key not in seen:
                seen[key] = len(seen)
            out.append(seen[key])
        return out

    def _corners(self):
        m = self._m()
        i = self._index()
        return [m.corner(f, i) for f in m.vertex_faces()[i]]

    def getOppositeVertex(self, edgeId):
        m = self._m()
        i = self._index()
        if edgeId not in m.vertex_edges()[i]:
            _fail(message="Edge is not connected to this vertex")
        a, b = m.edge_ends(edgeId)
        return b if a == i else a

    def hasUVs(self, uvSet=""):
        return self._m().has_uvs

    def numUVs(self, uvSet=""):
        m = self._m()
        return len({m.corner_maps[c] for c in self._corners()}) if m.has_uvs else 0

    def getUV(self, *args):
        """getUV(uvSet) or getUV(faceId, uvSet)."""
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        i = self._index()
        if args and isinstance(args[0], int):
            return m.uv_of_corner(m.corner(args[0], i))
        return m.uv_of_corner(self._corners()[0])

    def getUVs(self, uvSet=""):
        m = self._m()
        us, vs, fs = MFloatArray(), MFloatArray(), MIntArray()
        if m.has_uvs:
            i = self._index()
            for f in m.vertex_faces()[i]:
                u, v = m.uv_of_corner(m.corner(f, i))
                us.append(u)
                vs.append(v)
                fs.append(f)
        return (us, vs, fs)

    def getUVIndices(self, uvSet=""):
        m = self._m()
        if not m.has_uvs:
            return MIntArray()
        return MIntArray([m.corner_maps[c] for c in self._corners()])

    def _put_uvs(self, updates):
        m = self._m()
        us, vs = [], []
        for c in range(m.num_corners):
            if c in updates:
                u, v = updates[c]
            elif m.has_uvs:
                u, v = m.uv_of_corner(c)
            else:
                u = v = 0.0
            us.append(float(u))
            vs.append(float(v))
        _cmds.setMeshUVs(_api("node.info", id=m.shape)["path"], u=us, v=vs)

    def setUV(self, *args):
        """setUV(uv, uvSet="") or setUV(faceId, uv, uvSet="")."""
        rest = list(args)
        face = None
        if rest and isinstance(rest[0], int) and not isinstance(rest[0], bool):
            face = rest.pop(0)
        if not rest:
            _fail()
        point = rest[0]
        u, v = (point.v[0], point.v[1]) if hasattr(point, "v") else (point[0], point[1])
        m = self._m()
        corners = [m.corner(face, self._index())] if face is not None else self._corners()
        self._put_uvs({c: (u, v) for c in corners})
        return self

    def setUVs(self, uArray, vArray, faceIds, uvSet=""):
        if not len(uArray) == len(vArray) == len(faceIds):
            _fail(message="The arrays differ in length")
        m = self._m()
        i = self._index()
        self._put_uvs({m.corner(f, i): (uArray[k], vArray[k]) for k, f in enumerate(faceIds)})
        return self


class MItMeshEdge(_MeshIter):
    _fn = MFn.kMeshEdgeComponent

    def _total(self):
        return self._m().num_edges

    def vertexId(self, which):
        if which not in (0, 1):
            _fail()
        return self._m().edge_ends(self._index())[which]

    def point(self, which, space=MSpace.kObject):
        return self._m().point(self.vertexId(which), space)

    def setPoint(self, point, which, space=MSpace.kObject):
        m = self._m()
        _pending_write(m, self.vertexId(which), m.to_object(point, space))
        return self

    def updateSurface(self):
        _flush_points()
        return self

    def center(self, space=MSpace.kObject):
        a, b = self.point(0, space), self.point(1, space)
        return MPoint((a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2)

    def length(self, space=MSpace.kObject):
        return self.point(0, space).distanceTo(self.point(1, space))

    def _edge_neighbours(self):
        m = self._m()
        i = self._index()
        a, b = m.edge_ends(i)
        ve = m.vertex_edges()
        return [e for e in ve[a] + ve[b] if e != i]

    def numConnectedEdges(self):
        return len(self._edge_neighbours())

    def getConnectedEdges(self):
        return MIntArray(self._edge_neighbours())

    connectedEdges = getConnectedEdges

    def numConnectedFaces(self):
        return len(self._m().edge_faces()[self._index()])

    def getConnectedFaces(self):
        return MIntArray(self._m().edge_faces()[self._index()])

    connectedFaces = getConnectedFaces

    def connectedToEdge(self, edge):
        return edge in self._edge_neighbours()

    def connectedToFace(self, face):
        return face in self._m().edge_faces()[self._index()]

    def onBoundary(self):
        return len(self._m().edge_faces()[self._index()]) == 1

    def edge(self):
        return self.currentItem()

    def isSmooth(self):
        return not _edge_is_hard(self._shape, self._index())

    def _soft_edge(self, ids, smooth):
        path = _api("node.info", id=self._shape)["path"]
        _cmds.polySoftEdge(["%s.e[%d]" % (path, i) for i in ids], angle=180.0 if smooth else 0.0)

    def setSmoothing(self, smooth=True):
        self._soft_edge([self._index()], bool(smooth))
        return self

    def cleanupSmoothing(self):
        # A hard edge between faces that lie flat is smooth again.
        hard = set(_edge_state(self._shape).get("hard", []))
        m = self._m()
        ids = [e for e in sorted(hard) if _edge_angle(m, e) < 1e-6]
        if ids:
            self._soft_edge(ids, True)
        return self

    def geomChanged(self):
        _flush_points()
        self._n = None
        self._m()
        return self


class MItMeshPolygon(_MeshIter):
    _fn = MFn.kMeshPolygonComponent

    def _total(self):
        return self._m().num_faces

    def polygonVertexCount(self):
        return self._m().counts[self._index()]

    def getVertices(self):
        return MIntArray(self._m().face_vertices(self._index()))

    def vertexIndex(self, which):
        vs = self._m().face_vertices(self._index())
        if not 0 <= which < len(vs):
            _fail(message="Index out of range")
        return vs[which]

    def getEdges(self):
        return MIntArray(self._m().face_edges(self._index()))

    def edgeCount(self):
        return len(self._m().face_edges(self._index()))

    def point(self, which, space=MSpace.kObject):
        return self._m().point(self.vertexIndex(which), space)

    def setPoint(self, point, which, space=MSpace.kObject):
        m = self._m()
        _pending_write(m, self.vertexIndex(which), m.to_object(point, space))
        return self

    def getPoints(self, space=MSpace.kObject):
        m = self._m()
        return MPointArray([m.point(v, space) for v in m.face_vertices(self._index())])

    def setPoints(self, points, space=MSpace.kObject):
        m = self._m()
        for v, p in zip(m.face_vertices(self._index()), points):
            _pending_write(m, v, m.to_object(p, space))
        return self

    def updateSurface(self):
        _flush_points()
        return self

    def center(self, space=MSpace.kObject):
        return self._m().face_center(self._index(), space)

    def getNormal(self, *args):
        """getNormal(space) for the face, or getNormal(vertexIndex, space) at a corner."""
        m = self._m()
        f = self._index()
        if args and isinstance(args[0], int) and len(args) == 2:
            return m.corner_normal(m.offsets[f] + args[0], args[1])
        return m.face_normal(f, args[0] if args else MSpace.kObject)

    def getNormals(self, space=MSpace.kObject):
        m = self._m()
        a, b = m.face(self._index())
        return MVectorArray([m.corner_normal(c, space) for c in range(a, b)])

    def normalIndex(self, which):
        m = self._m()
        return m.normal_ids()[0][m.offsets[self._index()] + which]

    def getArea(self, space=MSpace.kObject):
        return self._m().face_area(self._index(), space)

    def numTriangles(self):
        return self.polygonVertexCount() - 2

    def getTriangle(self, which, space=MSpace.kObject):
        m = self._m()
        vs = m.face_vertices(self._index())
        if not 0 <= which < len(vs) - 2:
            _fail(message="Triangle index out of range")
        ids = [vs[0], vs[which + 1], vs[which + 2]]
        return (MPointArray([m.point(v, space) for v in ids]), MIntArray(ids))

    def getTriangles(self, space=MSpace.kObject):
        m = self._m()
        vs = m.face_vertices(self._index())
        pts, ids = MPointArray(), MIntArray()
        for t in range(1, len(vs) - 1):
            for v in (vs[0], vs[t], vs[t + 1]):
                pts.append(m.point(v, space))
                ids.append(v)
        return (pts, ids)

    def _face_neighbours(self):
        m = self._m()
        f = self._index()
        ef = m.edge_faces()
        out = []
        for e in m.face_edges(f):
            for g in ef[e]:
                if g != f and g not in out:
                    out.append(g)
        return out

    def numConnectedFaces(self):
        return len(self._face_neighbours())

    def getConnectedFaces(self):
        return MIntArray(self._face_neighbours())

    connectedFaces = getConnectedFaces

    def _edge_neighbours(self):
        m = self._m()
        mine = set(m.face_edges(self._index()))
        ve = m.vertex_edges()
        out = []
        for v in m.face_vertices(self._index()):
            for e in ve[v]:
                if e not in mine and e not in out:
                    out.append(e)
        return out

    def numConnectedEdges(self):
        return len(self._edge_neighbours())

    def getConnectedEdges(self):
        return MIntArray(self._edge_neighbours())

    connectedEdges = getConnectedEdges

    def getConnectedVertices(self):
        m = self._m()
        mine = set(m.face_vertices(self._index()))
        out = []
        for e in self._edge_neighbours():
            a, b = m.edge_ends(e)
            for v in (a, b):
                if v not in mine and v not in out:
                    out.append(v)
        return MIntArray(out)

    connectedVertices = getConnectedVertices

    def hasUVs(self, uvSet=""):
        return self._m().has_uvs

    def numUVs(self, uvSet=""):
        return self.polygonVertexCount() if self._m().has_uvs else 0

    def getUV(self, which, uvSet=""):
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        return m.uv_of_corner(m.offsets[self._index()] + which)

    def getUVIndex(self, which, uvSet=""):
        m = self._m()
        return m.corner_maps[m.offsets[self._index()] + which]

    def getUVs(self, uvSet=""):
        m = self._m()
        a, b = m.face(self._index())
        pairs = [m.uv_of_corner(c) for c in range(a, b)] if m.has_uvs else []
        return (MFloatArray([p[0] for p in pairs]), MFloatArray([p[1] for p in pairs]))

    def isConvex(self):
        return MFnMesh(_node_object(self._shape)).isPolygonConvex(self._index())

    def isPlanar(self):
        m = self._m()
        f = self._index()
        n = m.face_normal(f)
        vs = [m.point(v) for v in m.face_vertices(f)]
        return all(abs((p - vs[0]) * n) < 1e-6 for p in vs)

    def onBoundary(self):
        m = self._m()
        ef = m.edge_faces()
        return any(len(ef[e]) == 1 for e in m.face_edges(self._index()))

    def zeroArea(self):
        return self.getArea() < 1e-12

    # The remaining polygon members: colours, UV-space work and the face's shape.

    def _corners(self):
        a, b = self._m().face(self._index())
        return list(range(a, b))

    def polygon(self):
        return self.currentItem()

    def geomChanged(self):
        _flush_points()
        self._n = None
        self._m()
        return self

    def hasColor(self, localVertexIndex=None):
        m = self._m()
        if not m.colors()["values"]:
            return False
        corners = self._corners()
        if localVertexIndex is None:
            return any(m.color_at(c) is not None for c in corners)
        if not 0 <= localVertexIndex < len(corners):
            _fail(message="Index out of range")
        return m.color_at(corners[localVertexIndex]) is not None

    def getColor(self, *args):
        """The polygon's first colour, a corner's colour or a named colour set's first colour."""
        index, color_set = None, None
        for a in args:
            if isinstance(a, bool):
                continue
            if isinstance(a, int):
                index = int(a)
            elif isinstance(a, str):
                color_set = a
        m = self._m()
        corners = self._corners()
        if index is not None:
            if not 0 <= index < len(corners):
                _fail(message="Index out of range")
            c = m.color_at(corners[index], color_set)
        else:
            c = m.color_at(corners[0], color_set) if corners else None
        return MColor(*c) if c is not None else MColor()

    def getColors(self, colorSetName=None):
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return MColorArray()
        out = MColorArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            out.append(MColor(*v) if v is not None else MColor())
        return out

    def numColors(self, colorSetName=None):
        if not self._m().colors(colorSetName)["values"]:
            return 0
        return self.polygonVertexCount()

    def getColorIndex(self, vertexIndex, colorSetName=None):
        if not 0 <= vertexIndex < self.polygonVertexCount():
            _fail(message="Index out of range")
        return self._color_index(self._corners()[vertexIndex], colorSetName)

    def getColorIndices(self, colorSetName=None):
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return MIntArray()
        return MIntArray([self._color_index(c, colorSetName) for c in self._corners()])

    def _color_index(self, corner, color_set=None):
        """The index a corner's colour has among the polygon's distinct colours, first seen first."""
        mine = self._m().color_at(corner, color_set)
        key = tuple(round(float(x), 5) for x in mine) if mine is not None else None
        seen = {}
        for c in self._corners():
            v = self._m().color_at(c, color_set)
            k = tuple(round(float(x), 5) for x in v) if v is not None else None
            if k not in seen:
                seen[k] = len(seen)
            if k == key:
                return seen[k]
        return 0

    def getUVSetNames(self):
        try:
            names = _cmds.polyUVSet(_api("node.info", id=self._shape)["path"], q=True, allUVSets=True)
            return MStringArray(names or [])
        except RuntimeError:
            return MStringArray()

    def _uv_triangles(self):
        """Each fan triangle of the polygon as (points, UV pairs)."""
        m = self._m()
        corners = self._corners()
        pts = [m.point(m.connects[c]) for c in corners]
        uvs = [m.uv_of_corner(c) if m.has_uvs else (0.0, 0.0) for c in corners]
        out = []
        for k in range(1, len(corners) - 1):
            out.append(((pts[0], pts[k], pts[k + 1]), (uvs[0], uvs[k], uvs[k + 1])))
        return out

    @staticmethod
    def _barycentric(p, a, b, c):
        v0, v1, v2 = b - a, c - a, p - a
        d00, d01, d11 = v0 * v0, v0 * v1, v1 * v1
        d20, d21 = v2 * v0, v2 * v1
        den = d00 * d11 - d01 * d01
        if abs(den) < 1e-20:
            return (0.0, 0.0, 0.0)
        w1 = (d11 * d20 - d01 * d21) / den
        w2 = (d00 * d21 - d01 * d20) / den
        return (1.0 - w1 - w2, w1, w2)

    def getUVAtPoint(self, point, space=MSpace.kObject, uvSet=None):
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        p = MPoint(point)
        if space == MSpace.kWorld:
            p = m.to_object(p, space)
        best = None
        for pts, uvs in self._uv_triangles():
            u, v, w = self._barycentric(p, *pts)
            if u >= -1e-5 and v >= -1e-5 and w >= -1e-5:
                return (u * uvs[0][0] + v * uvs[1][0] + w * uvs[2][0], u * uvs[0][1] + v * uvs[1][1] + w * uvs[2][1])
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, (u, v, w), uvs)
        u, v, w = best[1]
        return (u * best[2][0][0] + v * best[2][1][0] + w * best[2][2][0], u * best[2][0][1] + v * best[2][1][1] + w * best[2][2][1])

    def getPointAtUV(self, uv, space=MSpace.kObject, uvSet=None, tolerance=0.0):
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        u0, v0 = (uv.v[0], uv.v[1]) if hasattr(uv, "v") else (uv[0], uv[1])
        target = MPoint(float(u0), float(v0), 0.0)
        best = None
        for pts, uvs in self._uv_triangles():
            a = MPoint(uvs[0][0], uvs[0][1], 0.0)
            b = MPoint(uvs[1][0], uvs[1][1], 0.0)
            c = MPoint(uvs[2][0], uvs[2][1], 0.0)
            u, v, w = self._barycentric(target, a, b, c)
            p = MPoint(u * pts[0].x + v * pts[1].x + w * pts[2].x, u * pts[0].y + v * pts[1].y + w * pts[2].y, u * pts[0].z + v * pts[1].z + w * pts[2].z)
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, p, (u, v, w), (pts, uvs))
        d, p, (u, v, w), (pts, uvs) = best
        if space == MSpace.kWorld:
            p = p * m.world()
        return p

    def getAxisAtUV(self, uv, space=MSpace.kObject, uvSet=None, tolerance=0.0):
        m = self._m()
        p = MItMeshPolygon.getPointAtUV(self, uv, space, uvSet, tolerance)
        normal = m.face_normal(self._index(), space)
        # The tangent along U and along V of the triangle the UV falls in, from the UV derivatives.
        u0, v0 = (uv.v[0], uv.v[1]) if hasattr(uv, "v") else (uv[0], uv[1])
        target = MPoint(float(u0), float(v0), 0.0)
        best = None
        for pts, uvs in self._uv_triangles():
            a = MPoint(uvs[0][0], uvs[0][1], 0.0)
            b = MPoint(uvs[1][0], uvs[1][1], 0.0)
            c = MPoint(uvs[2][0], uvs[2][1], 0.0)
            u, v, w = self._barycentric(target, a, b, c)
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, pts, uvs)
        _, pts, uvs = best
        du = MPoint(uvs[1][0] - uvs[0][0], uvs[1][1] - uvs[0][1], 0.0)
        dv = MPoint(uvs[2][0] - uvs[0][0], uvs[2][1] - uvs[0][1], 0.0)
        det = du.x * dv.y - du.y * dv.x
        if abs(det) < 1e-20:
            return (normal, MVector(1, 0, 0), MVector(0, 1, 0))
        e1 = MVector(pts[1] - pts[0])
        e2 = MVector(pts[2] - pts[0])
        u_t = (e1 * (dv.y / det) + e2 * (-du.y / det))
        v_t = (e1 * (-dv.x / det) + e2 * (du.x / det))
        if space == MSpace.kWorld:
            u_t = u_t.transformAsNormal(m.world())
            v_t = v_t.transformAsNormal(m.world())
        return (normal, u_t.normal(), v_t.normal())

    def _uv_signed_area(self):
        pairs = []
        for c in self._corners():
            pairs.append(self._m().uv_of_corner(c) if self._m().has_uvs else (0.0, 0.0))
        area = 0.0
        for i in range(len(pairs)):
            x1, y1 = pairs[i]
            x2, y2 = pairs[(i + 1) % len(pairs)]
            area += x1 * y2 - x2 * y1
        return area * 0.5

    def getUVArea(self, uvSet=None):
        if not self._m().has_uvs:
            return 0.0
        return abs(self._uv_signed_area())

    def zeroUVArea(self, uvSet=""):
        return self.getUVArea(uvSet) < 1e-12

    def isUVReversed(self, uvSet=None):
        if not self._m().has_uvs:
            return False
        return self._uv_signed_area() < 0.0

    def hasValidTriangulation(self):
        return self.polygonVertexCount() >= 3

    def isHoled(self):
        # The kernel's polygons have a single loop: no face carries an interior hole.
        return False

    def isLamina(self):
        m = self._m()
        ef = m.edge_faces()
        return any(len(ef[e]) > 2 for e in m.face_edges(self._index()))

    def isStarlike(self):
        m = self._m()
        f = self._index()
        n = m.face_normal(f)
        vs = [m.point(v) for v in m.face_vertices(f)]
        if len(vs) < 3:
            return False
        center = m.face_center(f)
        for i in range(len(vs)):
            a, b = vs[i], vs[(i + 1) % len(vs)]
            if ((b - a) ^ (center - a)) * n <= 0:
                return False
        return True

    def tangentIndex(self, vertex, uvSet=None):
        m = self._m()
        if not 0 <= vertex < self.polygonVertexCount():
            _fail(message="Index out of range")
        i = m.tangent_ids(uvSet)[m.offsets[self._index()] + vertex]
        return 0 if i < 0 else i

    def setUV(self, vertexId, uvPoint, uvSet=None):
        m = self._m()
        if not 0 <= vertexId < self.polygonVertexCount():
            _fail(message="Index out of range")
        u, v = (uvPoint.v[0], uvPoint.v[1]) if hasattr(uvPoint, "v") else (uvPoint[0], uvPoint[1])
        self._put_uvs({m.offsets[self._index()] + vertexId: (u, v)})
        return self

    def setUVs(self, uArray, vArray, uvSet=None):
        if not len(uArray) == len(vArray) == self.polygonVertexCount():
            _fail(message="The arrays differ in length")
        m = self._m()
        self._put_uvs({c: (uArray[k], vArray[k]) for k, c in enumerate(self._corners())})
        return self

    def _put_uvs(self, updates):
        m = self._m()
        us, vs = [], []
        for c in range(m.num_corners):
            if c in updates:
                u, v = updates[c]
            elif m.has_uvs:
                u, v = m.uv_of_corner(c)
            else:
                u = v = 0.0
            us.append(float(u))
            vs.append(float(v))
        _cmds.setMeshUVs(_api("node.info", id=m.shape)["path"], u=us, v=vs)


class MItMeshFaceVertex(_MeshIter):
    _fn = MFn.kMeshVtxFaceComponent

    def _set_component(self, component):
        self._ids = None
        self._n = None
        if component is not None and not component.isNull():
            m = _mesh_data(self._shape)
            if component._kind == "comp" and component._fn == self._fn:
                self._ids = [m.corner(f, v) for v, f in component._comp]
            elif component._kind == "comp" and component._fn == MFn.kMeshPolygonComponent:
                self._ids = [c for f in m.compact(component._fn, component._comp) for c in range(*m.face(f))]
            else:
                _fail()

    def _total(self):
        return self._m().num_corners

    def _corner_face(self):
        """(corner, face) now; found by walking, as corners are few per step."""
        import bisect

        m = self._m()
        c = self._index()
        return c, bisect.bisect_right(m.offsets, c) - 1

    def vertexId(self):
        return self._m().connects[self._index()]

    def faceId(self):
        return self._corner_face()[1]

    def faceVertexId(self):
        c, f = self._corner_face()
        return c - self._m().offsets[f]

    faceVertex = faceVertexId

    def position(self, space=MSpace.kObject):
        return self._m().point(self.vertexId(), space)

    def getNormal(self, space=MSpace.kObject):
        return self._m().corner_normal(self._index(), space)

    def normalId(self):
        return self._m().normal_ids()[0][self._index()]

    def hasUVs(self, uvSet=""):
        return self._m().has_uvs

    def getUV(self, uvSet=""):
        m = self._m()
        if not m.has_uvs:
            _fail(status="kFailure", message="Mesh has no UVs")
        return m.uv_of_corner(self._index())

    def getUVIndex(self, uvSet=""):
        return self._m().corner_maps[self._index()]

    def getTangent(self, space=MSpace.kObject, uvSet=None):
        m = self._m()
        t = m.tangent_at(self._index(), uvSet)
        if t is None:
            return MVector()
        v = m.dir_out(t[0], t[1], t[2], space)
        return v if v.length() > 0.0 else MVector()

    def getBinormal(self, space=MSpace.kObject, uvSet=None):
        m = self._m()
        t = m.tangent_at(self._index(), uvSet)
        if t is None:
            return MVector()
        c = self._index()
        n = m.corner_normals
        b = MVector(n[c * 3], n[c * 3 + 1], n[c * 3 + 2]) ^ MVector(t[0], t[1], t[2])
        if t[3] < 0.0:
            b = -b
        return m.dir_out(b.x, b.y, b.z, space)

    def tangentId(self):
        ids = self._m().tangent_ids()
        return ids[self._index()]

    def hasColor(self):
        return bool(self._m().colors()["sets"])

    def getColor(self, *args):
        # A colour set name, or an MColor to fill as the 1.0 out parameter.
        colorSetName = args[-1] if args and isinstance(args[-1], str) else None
        c = self._m().color_at(self._index(), colorSetName)
        color = MColor(*c) if c is not None else MColor()
        if args and isinstance(args[0], MColor):
            args[0].r, args[0].g, args[0].b, args[0].a = color.r, color.g, color.b, color.a
            return None
        return color

    def getColorIndex(self, colorSetName=None):
        d = self._m().colors(colorSetName)
        return self._index() if d["values"] else -1


class MItGeometry:
    """A mesh's vertices or a curve's CVs as plain points."""

    def __init__(self, obj, component=None):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            self._shape = path._leaf()
        else:
            self._shape = _shape_below(_check_node(obj))
        o = _node_object(self._shape)
        self._mesh = o.hasFn(MFn.kMesh)
        if not self._mesh and not o.hasFn(MFn.kNurbsCurve):
            _fail()
        self._ids = None
        if component is not None and not component.isNull():
            self._ids = list(component._comp)
        self._k = 0

    def _total(self):
        if self._mesh:
            return _mesh_data(self._shape).num_vertices
        return len(_api("curve.data", id=self._shape)["cvs"]) // 3

    def count(self):
        return self._total() if self._ids is None else len(self._ids)

    exactCount = count

    def index(self):
        return self._k if self._ids is None else self._ids[self._k]

    def isDone(self):
        return self._k >= self.count()

    def next(self):
        self._k += 1
        return self

    def reset(self):
        self._k = 0
        return self

    def currentItem(self):
        fn = MFn.kMeshVertComponent if self._mesh else MFn.kCurveCVComponent
        return _component_object(fn, [self.index()])

    def component(self):
        return self.currentItem()

    def positionIndex(self):
        return self.index()

    def position(self, space=MSpace.kObject):
        if self._mesh:
            return _mesh_data(self._shape).point(self.index(), space)
        return MFnNurbsCurve(_node_object(self._shape)).cvPosition(self.index(), space)

    def setPosition(self, point, space=MSpace.kObject):
        if self._mesh:
            m = _mesh_data(self._shape)
            _pending_write(m, self.index(), m.to_object(point, space))
        else:
            MFnNurbsCurve(_node_object(self._shape)).setCVPosition(self.index(), point, space)
        return self

    def normal(self, space=MSpace.kObject):
        if not self._mesh:
            return MVector()
        return _mesh_data(self._shape).vertex_normal(self.index(), space)

    def weight(self):
        return _component_object(MFn.kMeshVertComponent, [self.index()])

    def allPositions(self, space=MSpace.kObject):
        if self._mesh:
            return MFnMesh(_node_object(self._shape)).getPoints(space)
        return MFnNurbsCurve(_node_object(self._shape)).cvPositions(space)

    def setAllPositions(self, points, space=MSpace.kObject):
        if self._mesh:
            MFnMesh(_node_object(self._shape)).setPoints(points, space)
        else:
            MFnNurbsCurve(_node_object(self._shape)).setCVPositions(points, space)
        return self


class MItSurfaceCV:
    """The control vertices of a NURBS surface, a row at a time.

    A row runs along U when useURows is on, so each row is one V index with every U index across it, and along V
    otherwise. The CV index is u * numberOfCVsInV + v, as the surface's own CV list is ordered.
    """

    def __init__(self, surface, component=None, useURows=True):
        if isinstance(component, bool):
            useURows = component
            component = None
        self._rows = []
        self._row = 0
        self._col = 0
        self._useURows = True
        self._fn = None
        self._pairs = None
        self._setup(surface, component, useURows)

    # -- the surface and the rows

    def _setup(self, surface, component, useURows):
        if isinstance(surface, MDagPath):
            path = MDagPath(surface)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            if not path.hasFn(MFn.kNurbsSurface):
                _fail()
            self._fn = MFnNurbsSurface(path)
        elif isinstance(surface, MObject):
            self._fn = MFnNurbsSurface(surface)
        else:
            _fail()
        self._useURows = bool(useURows)
        d = self._fn._d()
        self._numU = d["numU"]
        self._numV = d["numV"]
        self._pairs = None
        if component is not None and not isinstance(component, bool) and not component.isNull():
            self._pairs = [(int(u), int(v)) for u, v in getattr(component, "_comp", [])]
        self._build_rows()
        self._row = 0
        self._col = 0

    def _build_rows(self):
        self._rows = []
        if self._pairs is None:
            if self._useURows:
                self._rows = [[(u, v) for u in range(self._numU)] for v in range(self._numV)]
            else:
                self._rows = [[(u, v) for v in range(self._numV)] for u in range(self._numU)]
            return
        groups = {}
        for u, v in self._pairs:
            key = v if self._useURows else u
            groups.setdefault(key, []).append((u, v))
        for key in sorted(groups):
            self._rows.append(sorted(groups[key], key=lambda p: p[0] * self._numV + p[1]))

    def _row_len(self):
        return len(self._rows[self._row]) if self._row < len(self._rows) else 0

    def _pair(self):
        if self._row >= len(self._rows) or self._col >= self._row_len():
            return (-1, -1)
        return self._rows[self._row][self._col]

    # -- walking

    def isDone(self, status=None):
        if self._row >= len(self._rows):
            return True
        return self._row == len(self._rows) - 1 and self._col >= self._row_len()

    def isRowDone(self, status=None):
        return self._col >= self._row_len()

    def next(self):
        self._col += 1
        return self

    def nextRow(self):
        self._row += 1
        if self._row > len(self._rows):
            self._row = len(self._rows)
        self._col = 0
        return self

    def reset(self, *args):
        if not args:
            self._row = 0
            self._col = 0
            return self
        surface = args[0]
        component = args[1] if len(args) > 1 else None
        useURows = args[2] if len(args) > 2 else (args[1] if len(args) == 2 and isinstance(args[1], bool) else self._useURows)
        if len(args) == 2 and isinstance(args[1], bool):
            component = None
        self._setup(surface, component, useURows)
        return self

    # -- what the current CV is

    def index(self, status=None):
        u, v = self._pair()
        return -1 if u < 0 else u * self._numV + v

    def getIndex(self):
        return self._pair()

    def position(self, space=MSpace.kObject, status=None):
        u, v = self._pair()
        if u < 0:
            return MPoint()
        return self._fn.cvPosition(u, v, space)

    def setPosition(self, point, space=MSpace.kObject):
        _fail(status="kNotImplemented", message="Changing a surface's CVs is not in Aztek yet")

    def translateBy(self, vector, space=MSpace.kObject):
        _fail(status="kNotImplemented", message="Changing a surface's CVs is not in Aztek yet")

    def cv(self, status=None):
        u, v = self._pair()
        return _component_object(MFn.kSurfaceCVComponent, [] if u < 0 else [(u, v)])

    def currentItem(self, status=None):
        return self.cv()

    def hasHistoryOnCreate(self, status=None):
        # The shape is listed as its own history; anything else upstream was there when the surface was built.
        name = _api("node.info", id=self._fn._id())["name"]
        return any(node != name for node in (_cmds.listHistory(self._fn._nm()) or []))

    def updateSurface(self):
        return None

    @staticmethod
    def className():
        return "MItSurfaceCV"


class MItCurveCV:
    """The control vertices of a NURBS curve, in CV order or the component's order.

    The curve is read and written through MFnNurbsCurve, so a position is in the requested space and a set lands on
    the curve's points straight away.
    """

    def __init__(self, curve, component=None):
        self._fn = None
        self._indices = []
        self._at = 0
        self._setup(curve, component)

    def _setup(self, curve, component=None):
        if isinstance(curve, MDagPath):
            path = MDagPath(curve)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            if not path.hasFn(MFn.kNurbsCurve):
                _fail()
            self._fn = MFnNurbsCurve(path)
        elif isinstance(curve, MObject):
            self._fn = MFnNurbsCurve(curve)
        else:
            _fail()
        if component is not None and not component.isNull():
            if component._kind != "comp" or not component.hasFn(MFn.kCurveCVComponent):
                _fail(message="The component is not a curve CV component")
            self._indices = sorted({int(i) for i in component._comp})
        else:
            self._indices = list(range(int(self._fn.numCVs)))
        self._at = 0

    def _index(self):
        return self._indices[self._at] if self._at < len(self._indices) else -1

    def isDone(self, status=None):
        return self._at >= len(self._indices)

    def next(self):
        if self._at < len(self._indices):
            self._at += 1
        return self

    def reset(self, *args):
        if not args:
            self._at = 0
            return self
        curve = args[0]
        component = args[1] if len(args) > 1 else None
        self._setup(curve, component)
        return self

    def position(self, space=MSpace.kObject, status=None):
        i = self._index()
        if i < 0:
            return MPoint()
        return self._fn.cvPosition(i, space)

    def setPosition(self, point, space=MSpace.kObject):
        i = self._index()
        if i < 0:
            _fail(status="kFailure", message="The iterator is done")
        self._fn.setCVPosition(i, point, space)
        return self

    def translateBy(self, vector, space=MSpace.kObject):
        i = self._index()
        if i < 0:
            _fail(status="kFailure", message="The iterator is done")
        p = self._fn.cvPosition(i, space)
        self._fn.setCVPosition(i, MPoint(p.x + vector[0], p.y + vector[1], p.z + vector[2]), space)
        return self

    def index(self, status=None):
        return self._index()

    def cv(self, status=None):
        i = self._index()
        return _component_object(MFn.kCurveCVComponent, [] if i < 0 else [i])

    def currentItem(self, status=None):
        return self.cv()

    def hasHistoryOnCreate(self, status=None):
        name = _api("node.info", id=self._fn._id())["name"]
        return any(node != name for node in (_cmds.listHistory(self._fn._nm()) or []))

    def updateCurve(self):
        self._fn.updateCurve()
        return self

    @staticmethod
    def className():
        return "MItCurveCV"
