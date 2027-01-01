//! Tool contexts: named tools made by the Ctx commands, which `setToolTo` activates. Each context type maps to a tool the
//! views have; one with no tool yet is still made, and says so once when activated.

use std::cell::RefCell;
use std::collections::BTreeMap;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, CommandError, FlagDef};
use aztek_scene::Session;
use glam::DVec3;
use serde_json::{json, Map, Value};

use crate::core::Core;

type Cmd = CommandDef<Session>;

#[derive(Clone, Debug)]
struct Context {
    kind: String,
    props: Map<String, Value>,
}

struct Contexts {
    all: BTreeMap<String, Context>,
    current: String,
    counters: BTreeMap<String, u32>,
    ready: bool,
    edit_mode: bool,
    /// The context `idle` last saw as current, for its start and finish scripts.
    active: String,
    /// The selection as `idle` last saw it.
    last_selection: Vec<String>,
    /// ctxCompletion was asked for: the current tool finishes at the next idle.
    completing: bool,
    /// What manipPivot set, until the selection changes.
    manip_pivot: Option<[f64; 3]>,
    pivot_pinned: bool,
    /// Flags of manipOptions, setXformManip and viewManip.
    settings: BTreeMap<String, Map<String, Value>>,
    /// The Show Manipulator tool's discrete-step flags, shared by all of its context names.
    show_manip: Map<String, Value>,
}

fn show_manip_defaults() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("incSnap".into(), json!([]));
    m.insert("incSnapRelative".into(), json!([1, 2, 3]));
    m.insert("incSnapValue".into(), json!([1.0, 10.0, 1.0]));
    m.insert("incSnapUI".into(), json!([1, 2, 3]));
    m.insert("lockSelection".into(), json!(false));
    m.insert("currentNodeName".into(), json!(""));
    m
}

impl Default for Contexts {
    fn default() -> Self {
        Self {
            all: BTreeMap::new(),
            current: String::new(),
            counters: BTreeMap::new(),
            ready: false,
            edit_mode: false,
            active: String::new(),
            last_selection: Vec::new(),
            completing: false,
            manip_pivot: None,
            pivot_pinned: false,
            settings: BTreeMap::new(),
            show_manip: show_manip_defaults(),
        }
    }
}

thread_local! {
    static CTX: RefCell<Contexts> = RefCell::new(Contexts::default());
}

/// Built in contexts, as the reference has them from the start: (name, type).
const BUILT_IN: &[(&str, &str)] = &[
    ("selectSuperContext", "selectSuperContext"),
    ("moveSuperContext", "moveSuperContext"),
    ("RotateSuperContext", "RotateSuperContext"),
    ("scaleSuperContext", "scaleSuperContext"),
    ("artAttrSkinContext", "artAttrSkinContext"),
    ("Move", "manipMoveContext"),
    ("Rotate", "manipRotateContext"),
    ("Scale", "manipScaleContext"),
    ("lassoContext", "lassoContext"),
    ("artSelectContext", "artSelectCtx"),
    ("selectContext", "selectSuperContext"),
    ("ShowManips", "showManipCtx"),
    ("showManip3D", "showManipCtx"),
    ("tumbleContext", "tumbleCtx"),
    ("trackContext", "trackCtx"),
    ("dollyContext", "dollyCtx"),
    ("rollContext", "rollCtx"),
    ("jointContext", "jointCtx"),
    ("ikHandleContext", "ikHandleCtx"),
    ("ikSplineHandleContext", "ikSplineHandleCtx"),
    ("curveContext", "curveCVCtx"),
    ("curveCVContext", "curveCVCtx"),
    ("curveEPContext", "curveEPCtx"),
    ("curveContextBezier", "curveBezierCtx"),
    ("curveSketchContext", "curveSketchCtx"),
    ("trimContext", "trimCtx"),
    ("curveEditorContext", "curveEditorCtx"),
    ("artPuttyContext", "artPuttyCtx"),
    ("art3dPaintContext", "art3dPaintCtx"),
    ("surfaceEditorContext", "curveEditorCtx"),
    ("insertJointContext", "insertJointCtx"),
    ("polyCutContext", "polyCutCtx"),
    ("PolyCutUVCtx", "polyCutUVCtx"),
    ("polySplitContext", "polySplitCtx"),
    ("polyCreateFacetContext", "polyCreateFacetCtx"),
    ("polyAppendFacetContext", "polyAppendFacetCtx"),
    ("targetWeldContext", "targetWeldCtx"),
    ("polySelectEditContext", "polySelectEditCtx"),
    ("polyShortestPathContext", "polyShortestPathCtx"),
    ("texMoveContext", "texMoveContext"),
    ("texRotateContext", "texRotateContext"),
    ("texScaleContext", "texScaleContext"),
    ("texSelectContext", "texSelectContext"),
    ("texMoveUVShellContext", "texMoveUVShellContext"),
    ("texCutContext", "texCutContext"),
    ("texSmoothContext", "texSmoothContext"),
    ("texTweakUVContext", "texTweakUVContext"),
    ("texSelectShortestPathCtx", "texSelectShortestPathCtx"),
    ("textureLassoContext", "textureLassoContext"),
    ("texWinToolCtx", "texWinToolCtx"),
];

/// A context type to the view's tool name; None when the views have no such tool yet.
fn tool_of(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "selectSuperContext" | "selectContext" | "polySelectEditCtx" => "select",
        "moveSuperContext" | "manipMoveContext" => "move",
        "RotateSuperContext" | "manipRotateContext" => "rotate",
        "scaleSuperContext" | "manipScaleContext" => "scale",
        "artAttrSkinContext" | "artAttrSkinPaintCtx" => "paintSkin",
        "lassoContext" => "lasso",
        "artSelectCtx" => "paintSelect",
        "tumbleCtx" => "camTumble",
        "trackCtx" => "camTrack",
        "dollyCtx" => "camDolly",
        "rollCtx" => "camRoll",
        "boxZoomCtx" => "camZoom",
        "jointCtx" => "joint",
        "curveCVCtx" => "curveCv",
        "curveEPCtx" => "curveEp",
        "insertJointCtx" => "insertJoint",
        "ikHandleCtx" => "ikHandle",
        "ikSplineHandleCtx" => "ikSplineHandle",
        "polySplitCtx" | "polySplitCtx2" => "multiCut",
        "polyCreateFacetCtx" => "createPolygon",
        "polyAppendFacetCtx" => "appendPolygon",
        "targetWeldCtx" => "targetWeld",
        "polyShortestPathCtx" => "shortestPath",
        "sculptMeshCacheCtx" => "sculpt",
        "artPuttyCtx" => "putty",
        "art3dPaintCtx" => "paint3d",
        "orbitCtx" => "camTumble",
        "boxDollyCtx" => "camBoxDolly",
        "walkCtx" => "camWalk",
        "modelCurrentTimeCtx" => "modelTime",
        "curveAddPtCtx" => "curveAddPt",
        "curveMoveEPCtx" => "move",
        "curveBezierCtx" => "curveBezier",
        "twoPointArcCtx" => "arcTwo",
        "threePointArcCtx" => "arcThree",
        "showManipCtx" => "showManip",
        "polySelectCtx" | "polySuperCtx" | "scriptCtx" | "userCtx" => "select",
        "draggerContext" => "dragger",
        "polyCreaseCtx" => "crease",
        "polyMergeEdgeCtx" => "mergeEdge",
        "polyMergeFacetCtx" => "mergeFacet",
        "createPolyCubeCtx" => "createCube",
        "createPolyPlaneCtx" => "createPlane",
        "snapTogetherCtx" => "snapTogether",
        "setEditCtx" => "editMembership",
        "artSetPaintCtx" | "artUserPaintCtx" | "artAttrPaintVertexCtx" => "paintSelect",
        // Soft select's hold key: the tool stays what it was.
        "softSelectOptionsCtx" => "keep",
        // The Graph Editor's and Dope Sheet's.
        "setKeyCtx" | "keyframeRegionSetKeyCtx" => "key:set",
        "insertKeyCtx" | "keyframeRegionInsertKeyCtx" => "key:insert",
        "moveKeyCtx" | "keyframeRegionMoveKeyCtx" | "directKeyCtx" | "keyframeRegionDirectKeyCtx" => "key:move",
        "scaleKeyCtx" | "keyframeRegionScaleKeyCtx" => "key:scale",
        "selectKeyCtx" | "graphSelectContext" | "keyframeRegionSelectKeyCtx" => "key:select",
        "graphDollyCtx" | "keyframeRegionDollyCtx" => "key:dolly",
        "graphTrackCtx" | "keyframeRegionTrackCtx" => "key:track",
        "currentTimeCtx" | "keyframeRegionCurrentTimeCtx" | "clipEditorCurrentTimeCtx" => "key:time",
        "selectKeyframeRegionCtx" => "key:select",
        // The UV Editor's.
        "texMoveContext" => "uv:move",
        "texRotateContext" => "uv:rotate",
        "texScaleContext" => "uv:scale",
        "texSelectContext" => "uv:select",
        "texMoveUVShellContext" => "uv:shell",
        "texCutContext" => "uv:cut",
        "polyCutUVCtx" => "cutSewUv",
        "curveSketchCtx" => "curvePencil",
        "trimCtx" => "trim",
        "curveEditorCtx" => "curveEdit",
        "texSmoothContext" => "uv:smooth",
        "texTweakUVContext" => "uv:tweak",
        "texSelectShortestPathCtx" => "uv:path",
        "textureLassoContext" => "uv:lasso",
        "texWinToolCtx" => "uv:window",
        _ => return None,
    })
}

/// The shell's tool to the reference's context of that tool, for when the user picks a tool by hand.
fn context_of_tool(tool: &str) -> &'static str {
    match tool {
        "move" => "moveSuperContext",
        "rotate" => "RotateSuperContext",
        "scale" => "scaleSuperContext",
        "paintSkin" => "artAttrSkinContext",
        "lasso" => "lassoContext",
        "paintSelect" => "artSelectContext",
        "camTumble" => "tumbleContext",
        "camTrack" => "trackContext",
        "camDolly" => "dollyContext",
        "camRoll" => "rollContext",
        "joint" => "jointContext",
        "curveCv" => "curveContext",
        "curveEp" => "curveEPContext",
        "curveBezier" => "curveContextBezier",
        "insertJoint" => "insertJointContext",
        "ikHandle" => "ikHandleContext",
        "ikSplineHandle" => "ikSplineHandleContext",
        "multiCut" => "polySplitContext",
        "cutSewUv" => "PolyCutUVCtx",
        "createPolygon" => "polyCreateFacetContext",
        "appendPolygon" => "polyAppendFacetContext",
        "targetWeld" => "targetWeldContext",
        "shortestPath" => "polyShortestPathContext",
        "curvePencil" => "curveSketchContext",
        "trim" => "trimContext",
        "putty" => "artPuttyContext",
        "paint3d" => "art3dPaintContext",
        "curveEdit" => "curveEditorContext",
        "surfaceEdit" => "surfaceEditorContext",
        _ => "selectSuperContext",
    }
}

fn with_ctx<R>(f: impl FnOnce(&mut Contexts) -> R) -> R {
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        if !c.ready {
            c.ready = true;
            for (n, k) in BUILT_IN {
                c.all.insert(n.to_string(), Context { kind: k.to_string(), props: Map::new() });
            }
            c.current = "selectSuperContext".into();
        }
        f(&mut c)
    })
}

pub fn delete_context(name: &str) {
    with_ctx(|c| {
        if !BUILT_IN.iter().any(|(n, _)| *n == name) {
            c.all.remove(name);
            if c.current == name {
                c.current = "selectSuperContext".into();
            }
        }
    });
}

/// A setting of a context, or its default: what the tools read their options from.
pub fn prop(context: &str, key: &str) -> Value {
    with_ctx(|c| c.all.get(context).map(|x| (x.kind.clone(), x.props.get(key).cloned()))).map_or(Value::Null, |(kind, v)| {
        live_prop(&kind, key).or_else(|| v.filter(|v| !v.is_null())).unwrap_or_else(|| default_prop(&kind, key))
    })
}

/// Sets what a tool reports back through -q: the dragger's points, button and modifier.
pub fn set_live(context: &str, key: &str, v: Value) {
    with_ctx(|c| {
        if let Some(x) = c.all.get_mut(context) {
            x.props.insert(key.to_string(), v);
        }
    });
}

pub fn current() -> String {
    with_ctx(|c| c.current.clone())
}

/// A context's type, by its name.
pub fn kind_of(name: &str) -> Option<String> {
    with_ctx(|c| c.all.get(name).map(|x| x.kind.clone()))
}

/// The shell changed tool: the current context follows, unless it already means that tool.
pub fn shell_tool_changed(tool: &str) {
    with_ctx(|c| {
        let already = c.all.get(&c.current).and_then(|x| tool_of(&x.kind)) == Some(tool);
        if !already {
            c.current = context_of_tool(tool).to_string();
        }
    });
    let (kind, mode) = match tool {
        "move" => ("manipMoveContext", "Move"),
        "rotate" => ("manipRotateContext", "Rotate"),
        "scale" => ("manipScaleContext", "Scale"),
        _ => return,
    };
    let m = with_ctx(|c| c.all.get(mode).and_then(|x| x.props.get("mode")).and_then(Value::as_i64)).unwrap_or(default_prop(kind, "mode").as_i64().unwrap_or(2));
    view_all("axisOrientation", json!(axis_name(kind, m)));
    let preserve = with_ctx(|c| {
        let ctx = c.all.get(&c.current).filter(|x| x.kind == kind).or_else(|| c.all.get(mode));
        ctx.and_then(|x| x.props.get("preserveChildPosition")).is_some_and(truthy)
    });
    view_all("preserveChildren", json!(preserve));
}

fn add_ctx_flags(c: Cmd, spec: &str) -> Cmd {
    crate::scriptui::add_flags(c, spec)
}

fn f(name: &str, short: &str, ty: ArgType) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, "")
}

const CTX_FLAGS: &str = "image1:i1:a image2:i2:a image3:i3:a title:t:a exists:ex:b query:q:b edit:e:b queried::a name:n:a history:ch:b dragSlider:ds:a";

/// Flags beyond the ones every context has.
const TYPES: &[(&str, &str)] = &[
    ("manipMoveContext", "activeHandle:ah:a alignAlong:aa:a bakePivotOri:bpo:b constrainAlongNormal:xn:b currentActiveHandle:cah:a editPivotMode:epm:b editPivotPosition:epp:b lastMode:lm:a manipVisible:vis:b mode:m:a orientAxes:oa:a orientObject:oo:a orientTowards:ot:a pinPivot:pin:b pivotOriHandle:poh:b position:p:b postCommand:psc:a postDragCommand:pod:a preCommand:prc:a preDragCommand:prd:a preserveChildPosition:pcp:b preserveUV:puv:b reflection:rfl:b reflectionAbout:rab:a reflectionAxis:rfa:a reflectionTolerance:rft:a resetPivotMode:rpm:a snap:s:b snapPivotOri:spo:b snapPivotPos:spp:b snapRelative:sr:b snapValue:sv:a tweakMode:twk:b xformConstraint:xc:a activeHandleNormal:ahn:a interactiveUpdate:iu:b orientJoint:oj:a orientJointEnabled:oje:b secondaryAxisOrient:sao:a snapComponentsRelative:scr:b snapLiveFaceCenter:slf:b snapLivePoint:slp:b translate:tr:a"),
    ("manipRotateContext", "activeHandle:ah:a alignAlong:aa:a bakePivotOri:bpo:b constrainAlongNormal:xn:b currentActiveHandle:cah:a editPivotMode:epm:b editPivotPosition:epp:b lastMode:lm:a manipVisible:vis:b mode:m:a orientAxes:oa:a orientObject:oo:a orientTowards:ot:a pinPivot:pin:b pivotOriHandle:poh:b position:p:b postCommand:psc:a postDragCommand:pod:a preCommand:prc:a preDragCommand:prd:a preserveChildPosition:pcp:b preserveUV:puv:b reflection:rfl:b reflectionAbout:rab:a reflectionAxis:rfa:a reflectionTolerance:rft:a resetPivotMode:rpm:a snap:s:b snapPivotOri:spo:b snapPivotPos:spp:b snapRelative:sr:b snapValue:sv:a tweakMode:twk:b xformConstraint:xc:a centerTrackball:ctb:b modifyTranslation:mt:b rotate:ro:a useCenterPivot:ucp:b useManipPivot:ump:b useObjectPivot:uop:b"),
    ("manipScaleContext", "activeHandle:ah:a alignAlong:aa:a bakePivotOri:bpo:b constrainAlongNormal:xn:b currentActiveHandle:cah:a editPivotMode:epm:b editPivotPosition:epp:b lastMode:lm:a manipVisible:vis:b mode:m:a orientAxes:oa:a orientObject:oo:a orientTowards:ot:a pinPivot:pin:b pivotOriHandle:poh:b position:p:b postCommand:psc:a postDragCommand:pod:a preCommand:prc:a preDragCommand:prd:a preserveChildPosition:pcp:b preserveUV:puv:b reflection:rfl:b reflectionAbout:rab:a reflectionAxis:rfa:a reflectionTolerance:rft:a resetPivotMode:rpm:a snap:s:b snapPivotOri:spo:b snapPivotPos:spp:b snapRelative:sr:b snapValue:sv:a tweakMode:twk:b xformConstraint:xc:a preventNegativeScale:pns:b scale:sc:a useManipPivot:ump:b useObjectPivot:uop:b"),
    ("jointCtx", "autoJointOrient:ajo:a autoPriorityH:apH:b createIKHandle:ikh:b degreeOfFreedomJ:dJ:a forceSolverH:fsH:b jointAutoLimits:jal:b jointOrientationJ:joJ:a largeBoneLength:lbl:a largeBoneRadius:lbr:a poWeightH:pwH:a priorityH:pH:a scaleCompensateJ:scJ:b scaleJ:sJ:a scaleOrientationJ:soJ:a secondaryAxisOrient:sao:a smallBoneLength:sbl:a smallBoneRadius:sbr:a snapHandleH:snH:b solverTypeH:stH:a stickyH:sH:a symmetry:sym:b symmetryAxis:sa:a variableBoneSize:vbs:b weightH:wH:a"),
    ("ikHandleCtx", "autoPriorityH:apH:b createCurve:ccv:b createRootAxis:cra:b forceSolverH:fsH:b ikFKSwitching:ikf:b numSpans:ns:a parentCurve:pcv:b poWeightH:pwH:a priorityH:pH:a rootOnCurve:roc:b rootTwistMode:rtm:b simplifyCurve:scv:b snapCurve:snc:b snapHandleH:snH:b solverTypeH:stH:a stickyH:sH:a twistType:tws:a weightH:wH:a"),
    ("ikSplineHandleCtx", "autoPriorityH:apH:b createCurve:ccv:b createRootAxis:cra:b forceSolverH:fsH:b numSpans:ns:a parentCurve:pcv:b poWeightH:pwH:a priorityH:pH:a rootOnCurve:roc:b rootTwistMode:rtm:b simplifyCurve:scv:b snapCurve:snc:b snapHandleH:snH:b solverTypeH:stH:a stickyH:sH:a twistType:tws:a weightH:wH:a"),
    ("curveCVCtx", "degree:d:a multEndKnots:me:b preserveShape:ps:b rational:r:b refit:rf:b uniform:un:b bezier:bez:b"),
    ("curveEPCtx", "degree:d:a multEndKnots:me:b preserveShape:ps:b rational:r:b refit:rf:b uniform:un:b bezier:bez:b"),
    ("curveSketchCtx", "degree:d:a"),
    ("insertJointCtx", ""),
    ("polyCutCtx", "deleteFaces:df:b extractFaces:ef:a extractOffset:eo:a"),
    ("polySplitCtx", "precsnap:ps:a enablesnap:es:b magnetsnap:ms:a snaptoedge:ste:b smoothingangle:sma:a subdivision:s:a"),
    ("polySplitCtx2", "adjustEdgeFlow:aef:a constrainToEdges:cte:b edgeMagnets:em:a insertWithEdgeFlow:ief:b snapTolerance:st:a snappedToEdgeColor:sec:a3 snappedToFaceColor:sfc:a3 snappedToMagnetColor:smc:a3 snappedToVertexColor:svc:a3"),
    ("polyCreateFacetCtx", "append:ap:b exists2:ex2:b maximumNumberOfPoints:mnp:a planarConstraint:pc:b subdivision:s:a texture:tx:a autoUV? "),
    ("polyAppendFacetCtx", "append:ap:b maximumNumberOfPoints:mnp:a planarConstraint:pc:b rotate:ro:a subdivision:s:a texture:tx:a twist:tw:b"),
    ("targetWeldCtx", "mergeToCenter:mtc:b preserveUV:puv:b"),
    ("polySelectEditCtx", "mode:m:a insertWithEdgeFlow:ief:b insertWithEdgeFlowEdge:ife:b relativeInsert:r:b splitType:stp:a divisions:div:a absoluteOffset:ao:a autoComplete:ac:b fixQuads:fq:b smoothingAngle:sma:a useEqualMultiplier:uem:b deleteEdge:de:b adjustEdgeFlow:aef:a"),
    ("polyShortestPathCtx", "pathOnEdge:poe:b"),
    ("artAttrCtx", "attrSelected:asl:a selectedattroper:sao:a value:val:a radius:r:a lowerradius:lr:a opacity:op:a stampProfile:stP:a accopacity:aco:b minvalue:mnv:a maxvalue:mxv:a clamp:cl:a clamplower:cll:a clampupper:clu:a colorfeedback:cf:b useColorRamp:ucr:b mappressure:mp:a reflection:rfl:b reflectionaxis:ra:a importfileload:ifl:a exportfilesave:efs:a flood:fl:b floodselect:fs:a outline:o:b tablet:tab:b"),
    ("artSelectCtx", "selectop:sop:a radius:r:a lowerradius:lr:a opacity:op:a stampProfile:stP:a addselection:ads:b unselectall:ual:b selectall:sal:b outline:o:b tablet:tab:b reflection:rfl:b reflectionaxis:ra:a"),
    ("lassoContext", "drawClosed:dc:b"),
    ("skinBindCtx", "about:a:a axis:ax:a colorRamp:cr:a currentInfluence:ci:a displayInactiveMode:dim:a displayNormalized:dn:b falloffCurve:fc:a symmetry:sym:b tolerance:tol:a"),
    ("softModContext", "falloffMode:fm:a falloffRadius:fr:a"),
    ("setKeyCtx", "breakdown:bd:b"),
    ("moveKeyCtx", "moveFunction:mf:a option:o:a"),
    ("selectKeyCtx", ""),
    ("insertKeyCtx", "breakdown:bd:b"),
    ("scaleKeyCtx", "scaleSpecifiedKeys:ssk:b type:typ:a"),
    ("tumbleCtx", "autoOrthoConstrain:aoc:b autoSetPivot:asp:b localTumble:lt:a objectTumble:ot:b orthoLock:ol:b orthoStep:os:a tumbleScale:ts:a alternateContext:ac:b"),
    ("trackCtx", "trackScale:ts:a trackGeometry:tg:b alternateContext:ac:b"),
    ("dollyCtx", "scale:s:a localDolly:ld:b centerOfInterestDolly:cd:b boxDollyType:bdt:a dollyTowardsCenter:dtc:b alternateContext:ac:b toolName:tn:a"),
    ("rollCtx", "rollScale:rs:a alternateContext:ac:b"),
    ("boxZoomCtx", "zoomScale:zs:a"),
    ("orbitCtx", "alternateContext:ac:b localOrbit:lo:b orbitScale:os:a toolName:tn:a"),
    ("boxDollyCtx", "alternateContext:ac:b toolName:tn:a"),
    ("walkCtx", "alternateContext:ac:b crouchCount:crc:a toolName:tn:a walkHeight:wh:a walkSensitivity:wsn:a walkSpeed:ws:a walkToolHud:wth:b"),
    ("curveAddPtCtx", ""),
    ("curveMoveEPCtx", ""),
    ("curveBezierCtx", "degree:d:a manipMode:mm:a preserveShape:ps:b"),
    ("twoPointArcCtx", "degree:d:a spans:s:a"),
    ("threePointArcCtx", "degree:d:a spans:s:a"),
    ("polySelectCtx", "mode:m:a"),
    // A plain selection context of its own, made to be set as the tool.
    ("selectContext", ""),
    ("polySuperCtx", "attach:a:a enable:en:b"),
    ("polyCreaseCtx", "extendSelection:es:b relative:r:b"),
    ("polyMergeEdgeCtx", "activeNodes:anq:b firstEdge:fe:a secondEdge:se:a immediate:im:b mergeMode:mm:a mergeTexture:mt:b nodeType:nt:a previous:pvs:b reset:rs:b toolNode:tnq:b caching:cch:b"),
    ("polyMergeFacetCtx", "activeNodes:anq:b firstFacet:ff:a secondFacet:sf:a immediate:im:b mergeMode:mm:a nodeType:nt:a previous:pvs:b reset:rs:b toolNode:tnq:b caching:cch:b"),
    ("createPolyCubeCtx", "width:w:a height:h:a depth:d:a subdivisionsX:sx:a subdivisionsY:sy:a subdivisionsZ:sz:a axis:ax:a createUVs:cuv:a doSubdivisionsCapsUI:dsc:b"),
    ("createPolyPlaneCtx", "width:w:a height:h:a subdivisionsX:sx:a subdivisionsY:sy:a axis:ax:a createUVs:cuv:a"),
    ("snapTogetherCtx", "clearSelection:cs:b setOrientation:so:b snapPolygonFace:spf:b"),
    ("showManipCtx", "currentNodeName:cnn:b incSnap:is:a incSnapRelative:isr:a incSnapUI:isu:a incSnapValue:isv:a lockSelection:ls:b toggleIncSnap:tis:b toolFinish:tf:a toolStart:ts:a"),
    ("setEditCtx", "setName:sn:a"),
    ("softSelectOptionsCtx", "buttonDown:btd:b buttonUp:btu:b"),
    // The selection-set flags are multi-use, one use per set (-tss): each holds a list, one entry per set.
    ("scriptCtx", "baseClassName:bcn:a cumulativeLists:cls:b enableRootSelection:ers:b escToQuit:esc:b exitUponCompletion:euc:b expandSelectionList:esl:b finalCommandScript:fcs:a forceAddSelect:fas:b ignoreInvalidItems:iii:b lastAutoComplete:lac:b objectComponent:ocm:b showManipulators:sm:b toolCursorType:tct:a toolFinish:tf:a toolStart:ts:a totalSelectionSets:tss:a allComponents:alc:m allObjects:alo:m animBreakdown:abd:m animCurve:ac:m animInTangent:ait:m animKeyframe:ak:m animOutTangent:aot:m camera:ca:m cluster:cl:m collisionModel:clm:m controlVertex:cv:m curve:c:m curveKnot:ck:m curveOnSurface:cos:m curveParameterPoint:cpp:m dimension:dim:m dynamicConstraint:dc:m edge:eg:m editPoint:ep:m emitter:em:m facet:fc:m field:fi:m fluid:fl:m follicle:fo:m hairSystem:hs:m handle:ha:m hull:hl:m ikEndEffector:iee:m ikHandle:ikh:m imagePlane:ip:m implicitGeometry:ig:m isoparm:iso:m joint:j:m jointPivot:jp:m lattice:la:m latticePoint:lp:m light:lt:m localRotationAxis:ra:m locator:lc:m locatorUV:luv:m locatorXYZ:xyz:m nCloth:ncl:m nParticle:npr:m nParticleShape:nps:m nRigid:nr:m nonlinear:nl:m nurbsCurve:nc:m nurbsSurface:ns:m orientationLocator:ol:m particle:pr:m particleShape:ps:m plane:pl:m polymesh:p:m polymeshEdge:pe:m polymeshFace:pf:m polymeshFreeEdge:pfe:m polymeshUV:puv:m polymeshVertex:pv:m polymeshVtxFace:pvf:m rigidBody:rb:m rigidConstraint:rc:m rotatePivot:rp:m scalePivot:sp:m sculpt:sc:m selectHandle:sh:m setAllowExcessCount:sae:m setAutoComplete:sac:m setAutoToggleSelection:sat:m setDoneSelectionPrompt:dsp:m setNoSelectionHeadsUp:snh:m setNoSelectionPrompt:snp:m setSelectionCount:ssc:m setSelectionHeadsUp:ssh:m setSelectionPrompt:ssp:m spring:spr:m springComponent:spc:m stroke:str:m subdiv:sd:m subdivMeshEdge:sme:m subdivMeshFace:smf:m subdivMeshPoint:smp:m subdivMeshUV:smu:m surfaceEdge:se:m surfaceFace:sf:m surfaceKnot:sk:m surfaceParameterPoint:spp:m surfaceRange:sr:m surfaceUV:suv:m texture:tx:m vertex:v:m"),
    ("userCtx", "toolStart:ts:a toolFinish:tf:a finalCommandScript:fcs:a setSelectionCount:ssc:a setAllowExcessCount:sae:b setAutoToggleSelection:sat:b setAutoComplete:sac:b setDoneSelectionPrompt:dsp:a setNoSelectionPrompt:nsp:a setNoSelectionHeadsUp:nsh:a setSelectionPrompt:ssp:a setSelectionHeadsUp:ssh:a totalSelectionSets:tss:a exitUponCompletion:euc:b enableRootSelection:ers:b ignoreInvalidItems:iii:b cumulativeLists:cls:b expandSelectionList:esl:b showManipulators:sm:b baseClassName:bcn:a toolCursorType:tct:a allComponents:alc:b vertex:v:b edge:eg:b facet:fc:b curve:c:b polymesh:pl:b"),
    ("graphDollyCtx", ""),
    // A tool a script drives: its press, drag, hold and release scripts run with the points the mouse gives, which
    // -q -anchorPoint and -dragPoint read.
    ("draggerContext", "anchorPoint:ap:a dragPoint:dp:a button:bu:a modifier:mo:a pressCommand:pc:a dragCommand:dc:a holdCommand:hc:a releaseCommand:rc:a initialize:inz:a finalize:fnz:a cursor:cur:a projection:pr:a plane:pl:a space:sp:a snapping:snp:b stepsCount:sc:a currentStep:cs:a drawString:ds:a undoMode:um:a name:n:a image1:i1:a image2:i2:a image3:i3:a"),
    ("graphTrackCtx", ""),
    ("graphSelectContext", ""),
    ("directKeyCtx", "option:o:a selectedOnly:slo:b"),
    ("currentTimeCtx", ""),
    ("modelCurrentTimeCtx", "percent:per:a snap:sn:b"),
    ("curveEditorCtx", "direction:dir:a relativeTangentSize:rts:a tangentScale:ts:a tangentTension:tt:a"),
    ("keyframeRegionMoveKeyCtx", "moveFunction:mf:a option:o:a"),
    ("keyframeRegionScaleKeyCtx", "scaleSpecifiedKeys:ssk:b type:typ:a"),
    ("keyframeRegionSelectKeyCtx", ""),
    ("keyframeRegionSetKeyCtx", "breakdown:bd:b"),
    ("keyframeRegionInsertKeyCtx", "breakdown:bd:b"),
    ("keyframeRegionDirectKeyCtx", "option:o:a selectedOnly:slo:b"),
    ("keyframeRegionDollyCtx", "scale:s:a"),
    ("keyframeRegionTrackCtx", "scale:s:a"),
    ("keyframeRegionCurrentTimeCtx", ""),
    ("clipEditorCurrentTimeCtx", ""),
    ("selectKeyframeRegionCtx", ""),
    // The Graph Editor's filters: settings held, -apply runs filterCurve with them. endTime has no short name of its
    // own here, -e being edit.
    ("filterButterworthCtx", "apply:a:b cutoffFrequency:cof:a samplingRate:sr:a keepKeysOnFrame:kof:b selectedKeys:sk:b startTime:s:a endTime::a"),
    ("filterGaussianCtx", "apply:a:b width:w:a sampleCount:sc:a useQuaternion:uq:b selectedKeys:sk:b startTime:s:a endTime::a"),
    ("filterKeyReducerCtx", "apply:a:b precision:pre:a precisionMode:pm:a preserveKeyTangent:pkt:m keySync:ks:b selectedKeys:sk:b startTime:s:a endTime::a"),
    ("texMoveContext", "snap:s:b snapValue:sv:a snapComponentsRelative:scr:b position:p:b editPivotMode:epm:b editPivotPosition:epp:a tweakMode:twk:b"),
    ("texRotateContext", "snap:s:b snapValue:sv:a snapComponentsRelative:scr:b position:p:b editPivotMode:epm:b editPivotPosition:epp:a tweakMode:twk:b"),
    ("texScaleContext", "snap:s:b snapValue:sv:a snapComponentsRelative:scr:b position:p:b editPivotMode:epm:b editPivotPosition:epp:a tweakMode:twk:b preventNegativeScale:pns:b"),
    ("texSelectContext", ""),
    ("texMoveUVShellContext", "iterations:it:a mask:m:a position:p:b shellBorder:sb:a tolerance:to:a"),
    ("texCutContext", "adjustSize:as:b displayShellBorders:dsb:b edgeSelectSensitive:ess:a mode:m:a moveRatio:mr:a showTextureBorders:stb:b size:sz:a steadyStroke:ss:b steadyStrokeDistance:ssd:a touchToSew:tts:b"),
    ("texSmoothContext", ""),
    // The 3D Cut and Sew UV tool's.
    ("polyCutUVCtx", "loopSpeed:ls:a mapBordersColor:mbc:rgb showCheckerMap:scm:b showTextureBorders:stb:b showUVShellColoring:ssc:b steadyStroke:ss:b steadyStrokeDistance:ssd:a symmetry:sym:a"),
    ("texSmudgeUVContext", "dragSlider:ds:a effectType:et:a functionType:ft:a pressure:prs:a radius:r:a smudgeIsMiddle:sim:b"),
    ("texTweakUVContext", "position:p:b tolerance:to:a"),
    ("texLatticeDeformContext", "envelope:ev:a height:h:a width:w:a latticeColumns:lc:a latticeRows:lr:a snapPixelMode:spm:b useBoundingRect:ubr:b showMoveManipulator:smm:b"),
    ("texSelectShortestPathCtx", ""),
    ("textureLassoContext", "drawClosed:dc:b"),
    ("texWinToolCtx", "alternateContext:ac:b boxzoom:bz:b dolly:do:b toolName:tn:a track:tr:b"),
    ("artSetPaintCtx", "settomodify:stm:a setcolorfeedback:scf:b setdisplaycvs:dcv:b setopertype:sot:a radius:r:a lowerradius:lr:a opacity:op:a value:val:a stampProfile:stP:a accopacity:aco:b minvalue:mnv:a maxvalue:mxv:a clamp:cl:a clamplower:cll:a clampupper:clu:a colorfeedback:cf:b mappressure:mp:a reflection:rfl:b reflectionaxis:ra:a outline:o:b tablet:tab:b flood:fl:b floodselect:fs:a"),
    ("artUserPaintCtx", "toolSetupCmd:tsc:a toolCleanupCmd:tcc:a initializeCmd:ic:a finalizeCmd:fc:a setValueCommand:svc:a getValueCommand:gvc:a setArrayValueCommand:sac:a getArrayAttrCommand:gac:a getSurfaceCommand:gsc:a radius:r:a lowerradius:lr:a opacity:op:a value:val:a stampProfile:stP:a accopacity:aco:b minvalue:mnv:a maxvalue:mxv:a clamp:cl:a clamplower:cll:a clampupper:clu:a colorfeedback:cf:b mappressure:mp:a reflection:rfl:b reflectionaxis:ra:a outline:o:b tablet:tab:b flood:fl:b floodselect:fs:a"),
    ("artPuttyCtx", "mouldtypehead:mth:a mouldtypemouse:mtm:a mouldtypesmooth:mts:a dispdecr:dde:b dispincr:din:b invertrefvector:irv:b maxdisp:md:a refvector:rv:a stampDepth:sd:a radius:r:a lowerradius:lr:a opacity:op:a value:val:a stampProfile:stP:a accopacity:aco:b minvalue:mnv:a maxvalue:mxv:a clamp:cl:a clamplower:cll:a clampupper:clu:a colorfeedback:cf:b mappressure:mp:a reflection:rfl:b reflectionaxis:ra:a outline:o:b tablet:tab:b flood:fl:b floodselect:fs:a autosmooth:asm:b smoothiters:si:a brushStrength:bs:a refvectoru:rvu:a refvectorv:rvv:a refsurface:rs:b updaterefsrf:urs:b erasesrfupd:esf:b updateerasesrf:ues:b collapsecvtol:clc:a clear:clr:b whichTool:wst:a mouldtypetail:mtt:a"),
    ("art3dPaintCtx", "painttxtattr:pta:a painttxtattrname:ptn:a attrnames:atn:b paintoperationtype:pot:a alphablendmode:abm:a brushtype:brt:a rgbcolor:rgb:a3 rgbflood:fc:a3 radius:r:a lowerradius:lr:a opacity:op:a floodOpacity:fop:a stampProfile:stP:a accopacity:aco:b filetxtsizex:ftx:a filetxtsizey:fty:a filetxtaspectratio:far:a keepaspectratio:kar:b fileformat::a extendFillColor:efc:b saveonstroke:sos:b saveTextureOnStroke::b assigntxt:ast:b resizetxt::b savetexture:stx:b reloadtexfile:rtf:b updateEraseTex:uet:b selectclonesource:scs:b clear:clr:b floodall:fal:b floodselect:fsl:a commonattr:cat:a reflection:rfl:b reflectionaxis:ra:a mappressure:mp:a outline:o:b tablet:tab:b flood:fl:b"),
    ("artAttrPaintVertexCtx", "colorRGBValue:cl3:a colorAlphaValue:cl4:a paintRGB:pc3:b paintAlpha:pa:b paintoperationtype:pot:a selectedattroper:sao:a radius:r:a lowerradius:lr:a opacity:op:a value:val:a stampProfile:stP:a accopacity:aco:b minvalue:mnv:a maxvalue:mxv:a clamp:cl:a clamplower:cll:a clampupper:clu:a colorfeedback:cf:b mappressure:mp:a reflection:rfl:b reflectionaxis:ra:a outline:o:b tablet:tab:b flood:fl:b floodselect:fs:a"),
];

fn parse_flags(mut c: Cmd, spec: &str) -> Cmd {
    for t in spec.split_whitespace() {
        let mut it = t.split(':');
        let (Some(long), Some(short), Some(ty)) = (it.next(), it.next(), it.next()) else { continue };
        if c.flags.iter().any(|x| x.name == long) {
            continue;
        }
        c = c.flag(match ty {
            "b" => f(long, short, ArgType::Bool),
            "m" => f(long, short, ArgType::Any).multi(1),
            "rgb" => f(long, short, ArgType::Any).multi(3),
            _ => f(long, short, ArgType::Any),
        });
    }
    c
}

fn asked(a: &Args) -> Option<String> {
    a.get("queried").and_then(Value::as_array).and_then(|q| q.first()).and_then(Value::as_str).map(str::to_string).or_else(|| a.flags.keys().find(|k| !matches!(k.as_str(), "query" | "queried")).cloned())
}

/// `manipMoveContext -m`: the reference's numbers to the axis names the views use.
pub fn axis_name(kind: &str, mode: i64) -> &'static str {
    if kind == "manipRotateContext" {
        return match mode {
            0 => "object",
            1 => "world",
            2 => "gimbal",
            3 => "custom",
            10 => "component",
            _ => "object",
        };
    }
    match mode {
        0 => "object",
        1 => "parent",
        2 => "world",
        3 => "normal",
        4 => "rotationAxis",
        5 => "liveObject",
        6 => "custom",
        10 => "component",
        _ => "object",
    }
}

fn view_all(key: &str, value: Value) {
    crate::core::push_ui_request(format!("viewAll|{}", json!({"key": key, "value": value})));
}

/// A colour of three 0 to 1 values as the views read it, #rrggbb.
fn hex_of(v: &Value) -> Option<String> {
    let l: Vec<f64> = match v {
        Value::Array(a) => a.iter().flat_map(|x| x.as_array().cloned().unwrap_or_else(|| vec![x.clone()])).filter_map(|x| x.as_f64()).collect(),
        _ => Vec::new(),
    };
    let [r, g, b, ..] = l.as_slice() else { return None };
    let c = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", c(*r), c(*g), c(*b)))
}

/// polySplitCtx2's settings as the views' Multi-Cut reads them: edge flow, the magnets along an edge (a snap step of
/// 100 / (magnets + 1) percent) and the colours of a point on a vertex, an edge or a face.
fn split_ctx_to_views(flags: &Map<String, Value>) {
    let mut o = Map::new();
    if let Some(v) = flags.get("insertWithEdgeFlow") {
        o.insert("edgeFlow".into(), json!(truthy(v)));
    }
    if let Some(v) = flags.get("adjustEdgeFlow").and_then(Value::as_f64) {
        o.insert("edgeFlowAmount".into(), json!(v));
    }
    if let Some(n) = flags.get("edgeMagnets").and_then(Value::as_f64) {
        o.insert("snapStep".into(), json!(100.0 / (n.max(0.0) + 1.0)));
    }
    for (flag, key) in [("snappedToVertexColor", "vertexColor"), ("snappedToEdgeColor", "edgeColor"), ("snappedToFaceColor", "faceColor")] {
        if let Some(h) = flags.get(flag).and_then(hex_of) {
            o.insert(key.into(), json!(h));
        }
    }
    if !o.is_empty() {
        view_all("multiCut", Value::Object(o));
    }
}

fn apply_to_views(s: &mut Session, kind: &str, name: &str, flags: &Map<String, Value>) {
    if kind == "polySplitCtx2" {
        split_ctx_to_views(flags);
        return;
    }
    if kind == "softSelectOptionsCtx" {
        if flags.get("buttonDown").is_some_and(truthy) {
            view_all("brushAdjust", json!(true));
        }
        if flags.get("buttonUp").is_some_and(truthy) {
            view_all("brushAdjust", json!(false));
        }
        return;
    }
    if kind == "curveEditorCtx" {
        if let Some(x) = flags.get("relativeTangentSize").and_then(Value::as_f64) {
            view_all("nurbsTangentSize", json!(x));
        }
        return;
    }
    if kind == "artPuttyCtx" {
        s.putty.set(flags);
        aztek_scene::putty::act(s, flags);
        view_all("redraw", json!(true));
        return;
    }
    if kind == "art3dPaintCtx" {
        s.paint3d.set(flags);
        if let Err(e) = aztek_scene::paint3d::act(s, flags) {
            crate::script_jobs::warn(&e.to_string());
        }
        view_all("redraw", json!(true));
        return;
    }
    if !matches!(kind, "manipMoveContext" | "manipRotateContext" | "manipScaleContext") {
        return;
    }
    // Which handle is active: 0 X, 1 Y, 2 Z, 3 centre, and 4 XY, 5 YZ, 6 XZ for a move.
    if let Some(h) = flags.get("activeHandle").and_then(Value::as_i64) {
        set_active(kind, h);
    }
    if let Some(m) = flags.get("mode").and_then(Value::as_i64) {
        // Tool Settings restores all three contexts. Only the active tool owns the view's axes.
        let active = with_ctx(|c| c.all.get(&c.current).and_then(|x| tool_of(&x.kind)));
        if !matches!(active, Some("move" | "rotate" | "scale")) || active == tool_of(kind) {
            view_all("axisOrientation", json!(axis_name(kind, m)));
        }
    }
    let on_off = |key: &str| flags.get(key).map(|v| v.as_bool().unwrap_or(v.as_i64().is_some_and(|i| i != 0)));
    if let Some(v) = on_off("snapRelative") {
        view_all("snapRelative", json!(v));
    }
    if let Some(v) = on_off("tweakMode") {
        view_all("tweakMode", json!(v));
    }
    if let Some(v) = flags.get("preserveChildPosition") {
        // Restoring an inactive tool must not pin the children of a group in the active tool.
        let active = with_ctx(|c| match c.current.as_str() {
            "moveSuperContext" => name == "Move",
            "RotateSuperContext" => name == "Rotate",
            "scaleSuperContext" => name == "Scale",
            current => current == name,
        });
        if active {
            view_all("preserveChildren", json!(truthy(v)));
        }
    }
    if let Some(v) = on_off("preserveUV") {
        s.graph.move_opts.preserve_uv = v;
    }
    if let Some(v) = on_off("snapComponentsRelative") {
        view_all("keepSpacing", json!(v));
    }
    if let Some(v) = on_off("snapPivotPos") {
        view_all("snapPivot", json!(v));
    }
    if let Some(v) = on_off("snapPivotOri") {
        view_all("snapPivotOri", json!(v));
    }
    if let Some(v) = on_off("useManipPivot") {
        view_all("useManipPivot", json!(v));
    }
    if let Some(v) = on_off("preventNegativeScale") {
        view_all("preventNegativeScale", json!(v));
    }
    // The custom axes, however they are given.
    if let Some(e) = crate::axis_orient::from_flags(s, flags) {
        view_all("customAxis", json!(e));
    }
    let step = match kind {
        "manipMoveContext" => "stepMove",
        "manipRotateContext" => "stepRotate",
        _ => "stepScale",
    };
    // The views' step follows the context's coherent saved state: a step size with Step Snap off does not arm
    // snapping, or a stale saved value would override the held-J fallback (#2184).
    if flags.contains_key("snap") || flags.contains_key("snapValue") {
        let default_step = if kind == "manipRotateContext" { 15.0 } else { 1.0 };
        let (on, value) = with_ctx(|c| {
            let x = c.all.get(name)?;
            let on = x.props.get("snap").is_some_and(truthy);
            let value = x.props.get("snapValue").and_then(Value::as_f64).unwrap_or(default_step);
            Some((on, value))
        })
        .unwrap_or((false, default_step));
        view_all(step, json!(if on { value } else { 0.0 }));
    }
}

/// The tool a manip context drives.
fn manip_tool(kind: &str) -> Option<crate::viewport::Tool> {
    match kind {
        "manipMoveContext" => Some(crate::viewport::Tool::Move),
        "manipRotateContext" => Some(crate::viewport::Tool::Rotate),
        "manipScaleContext" => Some(crate::viewport::Tool::Scale),
        _ => None,
    }
}

/// A manip context's -ah: that tool's active handle from here on, in every view.
fn set_active(kind: &str, h: i64) {
    if let Some(tool) = manip_tool(kind) {
        crate::viewport::set_active_handle(tool, crate::viewport::handle_from_number(h));
        view_all("redraw", json!(true));
    }
}

/// What a query reads from the views rather than the context's stored flags: the active handle, which a click on the
/// manipulator changes too (#128).
fn live_prop(kind: &str, key: &str) -> Option<Value> {
    match key {
        "activeHandle" | "currentActiveHandle" => manip_tool(kind).map(|t| json!(crate::viewport::handle_number(crate::viewport::active_handle(t)))),
        _ => None,
    }
}

fn default_prop(kind: &str, key: &str) -> Value {
    match (kind, key) {
        ("manipMoveContext" | "manipScaleContext", "mode") => json!(2),
        ("manipRotateContext", "mode") => json!(0),
        ("manipMoveContext", "snapValue") => json!(1.0),
        ("manipRotateContext", "snapValue") => json!(15.0),
        ("manipScaleContext", "snapValue") => json!(1.0),
        ("texMoveContext" | "texRotateContext" | "texScaleContext", "snap") => json!(false),
        ("texMoveContext", "snapValue") => json!(0.10),
        ("texRotateContext", "snapValue") => json!(15.0),
        ("texScaleContext", "snapValue") => json!(1.0),
        ("texMoveContext", "snapComponentsRelative") => json!(true),
        ("texScaleContext", "preventNegativeScale") => json!(true),
        ("draggerContext", "anchorPoint" | "dragPoint") => json!([0.0, 0.0, 0.0]),
        ("draggerContext", "button") => json!(1),
        ("draggerContext", "modifier") => json!("none"),
        ("draggerContext", "projection") => json!("viewPlane"),
        ("draggerContext", "space") => json!("world"),
        ("draggerContext", "undoMode") => json!("step"),
        ("draggerContext", "stepsCount") => json!(1),
        ("draggerContext", "currentStep") => json!(0),
        ("filterButterworthCtx", "cutoffFrequency") => json!(7.0),
        ("filterButterworthCtx" | "filterGaussianCtx", "samplingRate") => json!(aztek_scene::anim::fps()),
        ("filterGaussianCtx", "width") => json!(1.0),
        ("filterGaussianCtx", "sampleCount") => json!(0),
        ("filterKeyReducerCtx", "precision") => json!(5.0),
        ("filterKeyReducerCtx", "precisionMode") => json!(1),
        ("filterKeyReducerCtx", "preserveKeyTangent") => json!([]),
        ("filterButterworthCtx" | "filterGaussianCtx" | "filterKeyReducerCtx", "apply" | "keepKeysOnFrame" | "selectedKeys" | "useQuaternion" | "keySync") => json!(false),
        ("filterButterworthCtx" | "filterGaussianCtx" | "filterKeyReducerCtx", "startTime" | "endTime") => json!(0.0),
        ("polyCutUVCtx", "steadyStroke" | "showCheckerMap") => json!(false),
        ("polyCutUVCtx", "showTextureBorders" | "showUVShellColoring") => json!(true),
        ("polyCutUVCtx", "steadyStrokeDistance") => json!(4.0),
        ("polyCutUVCtx", "loopSpeed") => json!(1),
        ("polyCutUVCtx", "symmetry") => json!(0),
        ("polyCutUVCtx", "mapBordersColor") => json!([1.0, 1.0, 1.0]),
        (_, "activeHandle") => json!(3),
        (_, "position") => json!([0.0, 0.0, 0.0]),
        (_, "degree") => json!(3),
        ("curveEditorCtx", "relativeTangentSize" | "tangentScale") => json!(1.0),
        ("curveEditorCtx", "tangentTension") => json!(0.0),
        ("curveEditorCtx", "direction") => json!("absolute"),
        (_, "title" | "image1" | "image2" | "image3") => json!(""),
        // polySplitCtx2's: Multi-Cut's own defaults.
        ("polySplitCtx2", "insertWithEdgeFlow" | "constrainToEdges") => json!(false),
        ("polySplitCtx2", "adjustEdgeFlow") => json!(1.0),
        ("polySplitCtx2", "edgeMagnets") => json!(9),
        ("polySplitCtx2", "snapTolerance") => json!(1.0),
        ("polySplitCtx2", "snappedToVertexColor") => json!([0.9, 0.86, 0.0]),
        ("polySplitCtx2", "snappedToEdgeColor") => json!([0.0, 0.0, 0.86]),
        ("polySplitCtx2", "snappedToFaceColor") => json!([0.86, 0.86, 0.86]),
        ("polySplitCtx2", "snappedToMagnetColor") => json!([0.9, 0.63, 0.0]),
        // The joint tool's, as the reference's.
        ("jointCtx", "autoJointOrient") => json!("xyz"),
        ("jointCtx", "secondaryAxisOrient") => json!("yup"),
        ("jointCtx", "degreeOfFreedomJ") => json!("xyz"),
        ("jointCtx", "scaleCompensateJ" | "forceSolverH" | "snapHandleH") => json!(true),
        ("jointCtx", "jointAutoLimits" | "createIKHandle" | "variableBoneSize" | "symmetry" | "autoPriorityH") => json!(false),
        ("jointCtx", "symmetryAxis") => json!("x"),
        ("jointCtx", "stickyH") => json!("off"),
        ("jointCtx", "weightH" | "poWeightH") => json!(1.0),
        // The IK Handle and IK Spline Handle tools', as the reference's.
        ("ikHandleCtx", "solverTypeH") => json!("ikRPsolver"),
        ("ikSplineHandleCtx", "solverTypeH") => json!("ikSplineSolver"),
        ("ikHandleCtx" | "ikSplineHandleCtx", "forceSolverH" | "snapHandleH") => json!(true),
        ("ikHandleCtx" | "ikSplineHandleCtx", "autoPriorityH" | "ikFKSwitching") => json!(false),
        ("ikHandleCtx" | "ikSplineHandleCtx", "stickyH") => json!("off"),
        ("ikHandleCtx" | "ikSplineHandleCtx", "priorityH") => json!(1),
        ("ikHandleCtx" | "ikSplineHandleCtx", "weightH" | "poWeightH") => json!(1.0),
        ("ikSplineHandleCtx", "rootOnCurve" | "parentCurve" | "createCurve" | "simplifyCurve") => json!(true),
        ("ikSplineHandleCtx", "createRootAxis" | "snapCurve" | "rootTwistMode") => json!(false),
        ("ikSplineHandleCtx", "numSpans") => json!(1),
        ("ikSplineHandleCtx", "twistType") => json!("linear"),
        _ => Value::Null,
    }
}

/// Flags of the brushes that do something rather than set it.
fn acts(kind: &str, flag: &str) -> bool {
    match kind {
        "artPuttyCtx" => matches!(flag, "clear" | "updaterefsrf" | "updateerasesrf"),
        "art3dPaintCtx" => matches!(flag, "clear" | "assigntxt" | "resizetxt" | "savetexture" | "reloadtexfile" | "updateEraseTex" | "selectclonesource"),
        _ => false,
    }
}

/// `incSnap`, `incSnapRelative` and `incSnapUI` hold the kinds (1 move, 2 rotate, 3 scale) that are on.
/// An edit may give [kind, bool], three booleans, or the list of kinds itself.
fn set_kind_list(props: &mut Map<String, Value>, flag: &str, v: &Value) {
    let prev: Vec<i64> = props.get(flag).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    let kinds: Vec<i64> = if let Some(arr) = v.as_array() {
        // MEL passes `-incSnap 1 #1` as [1, 1] or [1, 0], and JSON from the pane as [1, true].
        if arr.len() == 2
            && arr[0].as_i64().is_some_and(|k| (1..=3).contains(&k))
            && (arr[1].is_boolean() || arr[1].as_i64().is_some_and(|x| x == 0 || x == 1))
        {
            let k = arr[0].as_i64().unwrap();
            let on = arr[1].as_bool().unwrap_or_else(|| arr[1].as_i64() == Some(1));
            (1..=3).filter(|x| if *x == k { on } else { prev.contains(x) }).collect()
        } else if arr.iter().any(Value::is_boolean) {
            (1..=3).filter(|k| arr.get((k - 1) as usize).and_then(Value::as_bool).unwrap_or(false)).collect()
        } else {
            arr.iter().filter_map(Value::as_i64).filter(|k| (1..=3).contains(k)).collect()
        }
    } else if let Some(k) = v.as_i64() {
        vec![k]
    } else if v.as_bool().unwrap_or(false) {
        vec![1, 2, 3]
    } else {
        Vec::new()
    };
    props.insert(flag.into(), json!(kinds));
}

/// Show Manipulator tool flags, shared by `ShowManips`, `showManip3D` and any other showManipCtx.
fn set_show_manip_flag(props: &mut Map<String, Value>, flag: &str, v: &Value) {
    match flag {
        "incSnap" | "incSnapRelative" | "incSnapUI" => set_kind_list(props, flag, v),
        "toggleIncSnap" => {
            if v.as_bool().unwrap_or(false) {
                let mut kinds: Vec<i64> = props.get("incSnap").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
                for k in 1..=3 {
                    if kinds.contains(&k) {
                        kinds.retain(|&x| x != k);
                    } else {
                        kinds.push(k);
                    }
                }
                kinds.sort_unstable();
                props.insert("incSnap".into(), json!(kinds));
            }
        }
        "incSnapValue" => {
            let mut values: Vec<f64> = props.get(flag).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_else(|| vec![1.0, 10.0, 1.0]);
            while values.len() < 3 {
                values.push(1.0);
            }
            if let Some(arr) = v.as_array() {
                if arr.len() == 2 {
                    if let Some(k) = arr[0].as_i64() {
                        if (1..=3).contains(&k) {
                            if let Some(x) = arr[1].as_f64() {
                                values[(k - 1) as usize] = x;
                            }
                        }
                    }
                } else {
                    for (i, x) in arr.iter().take(3).enumerate() {
                        if let Some(f) = x.as_f64() {
                            values[i] = f;
                        }
                    }
                }
            } else if let Some(f) = v.as_f64() {
                values[0] = f;
            }
            props.insert(flag.into(), json!(values));
        }
        _ => {
            props.insert(flag.into(), v.clone());
        }
    }
}

fn show_manip_ctx_to_views(props: &Map<String, Value>) {
    let kinds = |flag: &str| -> Vec<i64> {
        props.get(flag).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default()
    };
    let snap = kinds("incSnap");
    let rel = kinds("incSnapRelative");
    let values = props.get("incSnapValue").and_then(Value::as_array).cloned().unwrap_or_else(|| json!([1.0, 10.0, 1.0]).as_array().unwrap().clone());
    let steps: Vec<Value> = (1..=3)
        .map(|k| {
            json!({
                "on": snap.contains(&k),
                "relative": rel.contains(&k),
                "step": values.get((k - 1) as usize).and_then(Value::as_f64).unwrap_or(1.0),
            })
        })
        .collect();
    view_all("showManipStep", json!(steps));
}

fn context_command(kind: &'static str, s: &mut Session, a: &Args) -> CmdResult {
    let name = a.pos_str(0).map(str::to_string);
    if a.bool("exists") && !a.bool("query") {
        return Ok(json!(name.is_some_and(|n| with_ctx(|c| c.all.contains_key(&n)))));
    }
    if a.bool("query") {
        let Some(q) = asked(a) else { fail!("{kind}: name what to ask about.") };
        let Some(n) = name else { fail!("{kind}: name a context.") };
        if q == "exists" {
            return Ok(json!(with_ctx(|c| c.all.contains_key(&n))));
        }
        if q == "position" && kind.starts_with("manip") {
            return manip_position(s);
        }
        if kind == "showManipCtx" {
            return with_ctx(|c| {
                if !c.all.get(&n).is_some_and(|x| x.kind == "showManipCtx") {
                    fail!("{kind}: Object '{n}' not found.")
                }
                Ok(c.show_manip.get(&q).cloned().unwrap_or(Value::Null))
            });
        }
        return with_ctx(|c| {
            let Some(x) = c.all.get(&n) else { fail!("{kind}: Object '{n}' not found.") };
            let held = match x.kind.as_str() {
                "artPuttyCtx" => s.putty.get(&q),
                "art3dPaintCtx" if q == "attrnames" => Some(json!(aztek_scene::paint3d::attributes(s, &aztek_scene::paint3d::targets(s)).join(" "))),
                "art3dPaintCtx" => s.paint3d.get(&q),
                _ => None,
            };
            if let Some(v) = held {
                return Ok(v);
            }
            Ok(live_prop(&x.kind, &q).or_else(|| x.props.get(&q).cloned()).unwrap_or_else(|| default_prop(&x.kind, &q)))
        });
    }
    let mut flags = a.flags.clone();
    flags.retain(|k, v| !matches!(k.as_str(), "query" | "edit" | "queried" | "exists" | "history") && !v.is_null());
    if a.bool("edit") {
        let Some(n) = name else { fail!("{kind}: name a context.") };
        if kind == "showManipCtx" {
            let props = with_ctx(|c| -> Result<Map<String, Value>, String> {
                if !c.all.get(&n).is_some_and(|x| x.kind == "showManipCtx") {
                    return Err(format!("{kind}: Object '{n}' not found."));
                }
                for (fl, v) in &flags {
                    set_show_manip_flag(&mut c.show_manip, fl, v);
                }
                Ok(c.show_manip.clone())
            })
            .map_err(CommandError::new)?;
            show_manip_ctx_to_views(&props);
            return Ok(json!(n));
        }
        let k = with_ctx(|c| -> Result<String, String> {
            let Some(x) = c.all.get_mut(&n) else { return Err(format!("{kind}: Object '{n}' not found.")) };
            for (fl, v) in &flags {
                // What only does something is no setting.
                if !acts(kind, fl) {
                    x.props.insert(fl.clone(), v.clone());
                }
            }
            Ok(x.kind.clone())
        })
        .map_err(CommandError::new)?;
        apply_to_views(s, &k, &n, &flags);
        if flags.get("apply").is_some_and(truthy) {
            filter_apply(s, &k, &n)?;
        }
        return Ok(json!(n));
    }
    let n = with_ctx(|c| -> Result<String, String> {
        let n = match name.or_else(|| flags.get("name").and_then(Value::as_str).map(str::to_string)) {
            Some(n) => {
                if c.all.contains_key(&n) {
                    return Err(format!("{kind}: Object's name '{n}' is not unique."));
                }
                n
            }
            None => {
                let e = c.counters.entry(kind.to_string()).or_insert(0);
                loop {
                    *e += 1;
                    let n = format!("{kind}{e}");
                    if !c.all.contains_key(&n) {
                        break n;
                    }
                }
            }
        };
        c.all.insert(n.clone(), Context { kind: kind.to_string(), props: flags.clone() });
        Ok(n)
    })
    .map_err(CommandError::new)?;
    if kind == "showManipCtx" {
        show_manip_ctx_to_views(&with_ctx(|c| c.show_manip.clone()));
    }
    if flags.get("apply").is_some_and(truthy) {
        filter_apply(s, kind, &n)?;
    }
    Ok(json!(n))
}

/// A Graph Editor filter context's -apply: filterCurve with the context's settings, on the curves of the selected keys,
/// or on the selection's curves when no key is selected. Only the settings given to the context are passed on, so the
/// rest take filterCurve's defaults.
fn filter_apply(s: &mut Session, kind: &str, name: &str) -> CmdResult {
    let filter = match kind {
        "filterButterworthCtx" => "butterworth",
        "filterGaussianCtx" => "gaussian",
        "filterKeyReducerCtx" => "keyReducer",
        _ => return Ok(Value::Null),
    };
    // -apply is an action, not a setting: it isn't kept.
    let props = with_ctx(|c| c.all.get_mut(name).map(|x| {
        x.props.remove("apply");
        x.props.clone()
    }))
    .unwrap_or_default();
    let mut call = json!({"filter": filter});
    for key in ["cutoffFrequency", "samplingRate", "keepKeysOnFrame", "selectedKeys", "startTime", "endTime", "width", "sampleCount", "useQuaternion", "precision", "precisionMode", "keySync"] {
        if let Some(v) = props.get(key).filter(|v| !v.is_null()) {
            call[key] = match key {
                "keepKeysOnFrame" | "selectedKeys" | "useQuaternion" | "keySync" => json!(truthy(v)),
                _ => v.clone(),
            };
        }
    }
    if let Some(v) = props.get("preserveKeyTangent") {
        let first = v.as_array().and_then(|a| a.first()).cloned().unwrap_or_else(|| v.clone());
        if first.is_string() {
            call["preserveKeyTangent"] = first;
        }
    }
    let curves = s.run("keyframe", json!({"query": true, "selected": true, "name": true})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    if !curves.is_empty() {
        call["args"] = Value::Array(curves);
    }
    s.run("filterCurve", call)
}

/// The manipulator's position: the middle of what is selected.
fn manip_position(s: &mut Session) -> CmdResult {
    let names: Vec<String> = s.graph.selection().iter().map(|&i| s.graph.path(i)).collect();
    if names.is_empty() {
        return Ok(json!([0.0, 0.0, 0.0]));
    }
    let v = s.run("exactWorldBoundingBox", json!({"args": names}))?;
    let b: Vec<f64> = v.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    if b.len() < 6 {
        return Ok(json!([0.0, 0.0, 0.0]));
    }
    Ok(json!([(b[0] + b[3]) * 0.5, (b[1] + b[4]) * 0.5, (b[2] + b[5]) * 0.5]))
}

fn truthy(v: &Value) -> bool {
    v.as_bool().or_else(|| v.as_str().map(|s| matches!(s, "true" | "on" | "yes" | "1"))).unwrap_or_else(|| v.as_f64().is_some_and(|x| x != 0.0))
}

fn set_tool_to(s: &mut Session, name: &str) -> CmdResult {
    // The paint attribute tool's command lives in the scene and keeps its own names.
    if name == "artAttrCtx1" || s.attr_ctx.tools.iter().any(|t| t == name) {
        with_ctx(|c| c.current = name.to_string());
        crate::core::push_ui_request("ArtPaintAttrTool".to_string());
        return Ok(json!(name));
    }
    let kind = with_ctx(|c| c.all.get(name).map(|x| x.kind.clone()));
    let Some(kind) = kind else { fail!("setToolTo: Object '{name}' not found.") };
    with_ctx(|c| c.current = name.to_string());
    match tool_of(&kind) {
        Some("keep") => {}
        Some(t) if t.starts_with("uv:") => crate::core::push_ui_request(format!("uvTool|{}", &t[3..])),
        Some(t) if t.starts_with("key:") => crate::core::push_ui_request(format!("keyTool|{}", &t[4..])),
        Some(t) => {
            // The one context command is both tools: the context's name says which.
            let t = if t == "curveEdit" && name.starts_with("surfaceEditor") { "surfaceEdit" } else { t };
            crate::core::push_ui_request(format!("setTool|{t}"));
            // What the tool picks or shows.
            match kind.as_str() {
                "polyMergeEdgeCtx" => drop(s.run("selectMode", json!({"args": ["edge"]}))),
                "polyMergeFacetCtx" => drop(s.run("selectMode", json!({"args": ["face"]}))),
                "showManipCtx" => crate::core::push_ui_request("ShowManipulators".to_string()),
                _ => {}
            }
            let props = with_ctx(|c| c.all.get(name).map(|x| x.props.clone())).unwrap_or_default();
            if matches!(kind.as_str(), "artPuttyCtx" | "art3dPaintCtx" | "polySplitCtx2" | "curveEditorCtx") {
                apply_to_views(s, &kind, name, &props);
            }
            // The tool's own state of a manip context applies as it comes in.
            if kind.starts_with("manip") {
                if let Some(h) = props.get("activeHandle").and_then(Value::as_i64) {
                    set_active(&kind, h);
                }
            }
        }
        None => {
            crate::script_jobs::warn_once(&kind, &format!("{kind}: this tool has no interaction in the views yet; the context is current but the views stay on the select tool."));
            crate::core::push_ui_request("setTool|select".to_string());
        }
    }
    Ok(json!(name))
}

/// What manipPivot set, for the views' manipulator.
/// Pin Component Pivot: whether it is on, and no pivot is held yet.
pub fn wants_pin() -> bool {
    with_ctx(|c| c.pivot_pinned && c.manip_pivot.is_none())
}

/// Holds the pivot where it is, for Pin Component Pivot.
pub fn hold_pivot(p: DVec3) {
    with_ctx(|c| c.manip_pivot = Some(p.to_array()));
}

pub fn manip_pivot_override() -> Option<DVec3> {
    with_ctx(|c| c.manip_pivot.map(DVec3::from_array))
}

fn selection_now(core: &mut Core) -> Vec<String> {
    core.s.run("ls", json!({"selection": true, "flatten": true})).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

fn prop_of(name: &str, key: &str) -> Option<Value> {
    with_ctx(|c| c.all.get(name).and_then(|x| x.props.get(key).cloned()))
}

/// The commands a context's selection drives: scriptCtx's final script once enough is picked, the paint contexts' action
/// on what the brush newly took. Start and finish scripts run as a context comes and goes.
pub(crate) fn idle(core: &mut Core) {
    let (cur, prev) = with_ctx(|c| {
        let p = std::mem::replace(&mut c.active, c.current.clone());
        (c.current.clone(), p)
    });
    if prev != cur {
        for flag in ["toolFinish", "toolCleanupCmd", "finalizeCmd"] {
            if let Some(cb) = prop_of(&prev, flag) {
                core.run_callback(&cb, &[]);
            }
        }
        for flag in ["toolStart", "toolSetupCmd", "initializeCmd"] {
            if let Some(cb) = prop_of(&cur, flag) {
                core.run_callback(&cb, &[]);
            }
        }
        let now = selection_now(core);
        with_ctx(|c| c.last_selection = now);
    }
    let kind = with_ctx(|c| c.all.get(&cur).map(|x| x.kind.clone())).unwrap_or_default();
    let watches_pivot = with_ctx(|c| c.manip_pivot.is_some() && !c.pivot_pinned);
    if !matches!(kind.as_str(), "scriptCtx" | "userCtx" | "artSetPaintCtx" | "artUserPaintCtx" | "artAttrPaintVertexCtx") && !watches_pivot {
        with_ctx(|c| c.completing = false);
        return;
    }
    let now = selection_now(core);
    let before = with_ctx(|c| std::mem::replace(&mut c.last_selection, now.clone()));
    if watches_pivot && before != now {
        with_ctx(|c| c.manip_pivot = None);
    }
    let fresh: Vec<String> = now.iter().filter(|x| !before.contains(x)).cloned().collect();
    match kind.as_str() {
        "scriptCtx" | "userCtx" => script_ctx_step(core, &cur, &now),
        "artSetPaintCtx" if !fresh.is_empty() => {
            if let Some(set) = prop_of(&cur, "settomodify").and_then(|v| v.as_str().map(str::to_string)) {
                let flag = match prop_of(&cur, "setopertype").and_then(|v| v.as_str().map(str::to_string)).as_deref() {
                    Some("remove") => "remove",
                    _ => "add",
                };
                let lines = core.log.len();
                let _ = core.mel_checked(&format!("sets -{flag} {set} {};", fresh.join(" ")));
                core.log.truncate(lines);
            }
        }
        "artUserPaintCtx" if !fresh.is_empty() => {
            let value = prop_of(&cur, "value").and_then(|v| v.as_f64()).unwrap_or(1.0);
            if let Some(cb) = prop_of(&cur, "setValueCommand") {
                for item in &fresh {
                    let index = item.rsplit_once('[').and_then(|x| x.1.trim_end_matches(']').parse::<i64>().ok()).unwrap_or(0);
                    let _ = crate::attr_ui::call_for_value(core, &cb, &[json!(0), json!(index), json!(value)]);
                }
            }
        }
        "artAttrPaintVertexCtx" if !fresh.is_empty() => {
            let rgb = prop_of(&cur, "colorRGBValue").unwrap_or(json!([1.0, 1.0, 1.0]));
            let _ = core.exec("polyColorPerVertex", json!({"args": fresh, "rgb": rgb}));
        }
        _ => {}
    }
    with_ctx(|c| c.completing = false);
}

/// A multi-use selection-set flag's value for the first set.
fn first_set(v: Value) -> Value {
    match v {
        Value::Array(a) => a.into_iter().next().unwrap_or(Value::Null),
        o => o,
    }
}

fn script_ctx_step(core: &mut Core, cur: &str, selection: &[String]) {
    let completing = with_ctx(|c| c.completing);
    let count = prop_of(cur, "setSelectionCount").map(first_set).and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0) as usize;
    let auto = prop_of(cur, "setAutoComplete").map(first_set).is_some_and(|v| truthy(&v));
    let enough = !selection.is_empty() && selection.len() >= count;
    if !(enough && (completing || (auto && count > 0))) {
        return;
    }
    if let Some(cb) = prop_of(cur, "finalCommandScript") {
        let run = match &cb {
            // The reference hands the picks to the script as $Selection1.
            Value::String(src) => {
                let items: Vec<String> = selection.iter().map(|x| format!("\"{x}\"")).collect();
                json!(format!("{{ string $Selection1[] = {{{}}}; {src} }}", items.join(",")))
            }
            o => o.clone(),
        };
        core.run_callback(&run, &[]);
    }
    if prop_of(cur, "exitUponCompletion").is_some_and(|v| truthy(&v)) {
        with_ctx(|c| c.current = "selectSuperContext".to_string());
        crate::core::push_ui_request("setTool|select".to_string());
    }
    let _ = core.exec_quiet("select", json!({"clear": true}), aztek_ops::CallSource::Script);
}

/// A command that only holds flags, and does what `act` says with them.
fn settings_command(s: &mut Session, name: &str, a: &Args, default: fn(&str) -> Value, act: fn(&mut Session, &Map<String, Value>)) -> CmdResult {
    if a.bool("query") {
        let Some(q) = asked(a) else { fail!("{name}: name what to ask about.") };
        return Ok(with_ctx(|c| c.settings.get(name).and_then(|x| x.get(&q).cloned())).unwrap_or_else(|| default(&q)));
    }
    let mut flags = a.flags.clone();
    flags.retain(|k, v| !matches!(k.as_str(), "query" | "edit" | "queried") && !v.is_null());
    with_ctx(|c| c.settings.entry(name.to_string()).or_default().extend(flags.clone()));
    act(s, &flags);
    Ok(Value::Null)
}

/// viewManip's settings before any are given: the ViewCube shows, top right, at its normal size, with no compass.
fn view_manip_default(q: &str) -> Value {
    match q {
        // As the reference's ViewCube preferences start: shown top right, normal size, half opaque away from the mouse,
        // no snapping on drags, the scene's up kept, and the scene fitted on a click.
        "visible" | "topRight" | "preserveSceneUp" | "zoomToFitScene" => json!(true),
        "dragSnap" | "drawCompass" | "topLeft" | "bottomLeft" | "bottomRight" => json!(false),
        "size" => json!("normal"),
        "minOpacity" => json!(0.5),
        "compassAngle" => json!(0.0),
        _ => Value::Null,
    }
}

/// A held setting of a settings command (viewManip, manipOptions), or its default.
pub fn setting(cmd: &str, key: &str) -> Value {
    let held = with_ctx(|c| c.settings.get(cmd).and_then(|x| x.get(key).cloned()));
    match (held, cmd) {
        (Some(v), _) => v,
        (None, "viewManip") => view_manip_default(key),
        _ => Value::Null,
    }
}

fn view_manip_act(s: &mut Session, f: &Map<String, Value>) {
    // One corner at a time: naming one moves the cube there.
    let corners = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
    if let Some(on) = corners.iter().find(|k| f.get(**k).is_some_and(truthy)) {
        with_ctx(|c| {
            let held = c.settings.entry("viewManip".to_string()).or_default();
            for k in corners {
                held.insert(k.to_string(), json!(k == *on));
            }
        });
    }
    // The current view's camera: home, set home, fit, level.
    for (flag, action) in [
        ("goHome", "home"),
        ("goDefault", "default"),
        ("setHome", "setHome"),
        ("resetHome", "resetHome"),
        ("setFront", "setFront"),
        ("resetFront", "resetFront"),
        ("fitToView", "fit"),
        ("levelCamera", "level"),
        ("restoreCenter", "restoreCenter"),
    ] {
        if f.get(flag).is_some_and(truthy) {
            crate::core::push_ui_request(format!("viewCube|{}", json!({"action": action})));
        }
    }
    // -zoomToFitScene is a setting, what a click on the cube does; only -fitToView fits now (#123: applying the
    // preferences, Alt+B among them, moved the camera).
    if f.get("fitToView").is_some_and(truthy) {
        let _ = s.run("viewFit", json!({}));
    }
    view_all("viewCube", json!({"action": "redraw"}));
}

fn manip_options_act(_s: &mut Session, f: &Map<String, Value>) {
    if let Some(v) = f.get("scale").or(f.get("handleSize")).and_then(Value::as_f64) {
        view_all("manipSize", json!(v));
    }
}

/// panZoom: the 2D pan and zoom of a camera's film (horizontalPan, verticalPan, zoom, in inches of film back), with
/// its panZoomEnabled turned on. Relative by default: the distances add to the pan, the ratio multiplies the zoom.
fn pan_zoom(s: &mut Session, a: &Args) -> CmdResult {
    let cam = a.named().into_iter().next().unwrap_or_else(crate::panel_cmds::active_camera);
    let g = &s.graph;
    let Some(id) = g.find(&cam)? else { fail!("panZoom: Object '{cam}' not found.") };
    let Some(sh) = aztek_scene::cameras::shape_of(g, id) else { fail!("panZoom: {cam} is not a camera.") };
    let shape = g.path(sh);
    let dist = |k: &str, long: &str| a.get(long).or_else(|| a.get(k)).and_then(Value::as_f64).unwrap_or(0.0);
    let (dx, dy) = (dist("right", "rightDistance") - dist("left", "leftDistance"), dist("up", "upDistance") - dist("down", "downDistance"));
    let absolute = a.bool("absolute") && !a.bool("relative");
    let get = |s: &mut Session, attr: &str| s.run("getAttr", json!({"args": [format!("{shape}.{attr}")]})).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let (h, v, z) = (get(s, "horizontalPan"), get(s, "verticalPan"), get(s, "zoom"));
    let moved = ["left", "right", "up", "down", "leftDistance", "rightDistance", "upDistance", "downDistance"].iter().any(|k| a.has(k));
    let (h, v) = if absolute && moved { (dx, dy) } else { (h + dx, v + dy) };
    let z = match a.get("zoomRatio").and_then(Value::as_f64) {
        Some(r) if absolute => r,
        Some(r) => z * r,
        None => z,
    };
    for (attr, val) in [("horizontalPan", json!(h)), ("verticalPan", json!(v)), ("zoom", json!(z.max(1e-4))), ("panZoomEnabled", json!(true))] {
        s.run("setAttr", json!({"args": [format!("{shape}.{attr}"), val]}))?;
    }
    Ok(Value::Null)
}

pub fn register(s: &mut Session) {
    s.register(add_ctx_flags(
        Cmd::new("manipPivot", "Puts the manipulator somewhere else until the selection changes: -p the place, -o the orientation, -reset, -q.", |s, a| {
            // The transform tools' settings manipPivot reaches: (flag, the tools' flag), and the tools.
            const TOOL_ORI: [(&str, &str, &str); 3] = [("moveToolOri", "manipMoveContext", "Move"), ("rotateToolOri", "manipRotateContext", "Rotate"), ("scaleToolOri", "manipScaleContext", "Scale")];
            const SNAPS: [(&str, &str); 2] = [("snapPos", "snapPivotPos"), ("snapOri", "snapPivotOri")];
            if a.bool("query") {
                let q = asked(a).unwrap_or_default();
                if let Some(&(_, cmd, ctx)) = TOOL_ORI.iter().find(|t| t.0 == q) {
                    return s.run(cmd, json!({"query": true, "queried": ["mode"], "args": [ctx]}));
                }
                if let Some(&(_, flag)) = SNAPS.iter().find(|t| t.0 == q) {
                    return s.run("manipMoveContext", json!({"query": true, "queried": [flag], "args": ["Move"]}));
                }
                return with_ctx(|c| {
                    let ori = c.settings.get("manipPivot").and_then(|x| x.get("orientation").cloned());
                    Ok(match q.as_str() {
                        "position" | "pos" => json!(c.manip_pivot.unwrap_or([0.0; 3])),
                        "orientation" | "ori" => ori.unwrap_or(json!([0.0, 0.0, 0.0])),
                        "valid" | "posValid" => json!(c.manip_pivot.is_some()),
                        "oriValid" => json!(ori.is_some()),
                        "pinPivot" => json!(c.pivot_pinned),
                        _ => Value::Null,
                    })
                });
            }
            // The tools' axis orientation and pivot snapping, for all three tools at once where it is one setting.
            for (flag, cmd, ctx) in TOOL_ORI {
                if let Some(m) = a.get(flag).and_then(Value::as_i64) {
                    s.run(cmd, json!({"edit": true, "mode": m, "args": [ctx]}))?;
                }
            }
            for (flag, tool_flag) in SNAPS {
                if a.has(flag) {
                    for (_, cmd, ctx) in TOOL_ORI {
                        let mut call = json!({"edit": true, "args": [ctx]});
                        call[tool_flag] = json!(a.bool(flag));
                        s.run(cmd, call)?;
                    }
                }
            }
            let selected: Vec<String> = s.run("ls", json!({"selection": true, "flatten": true})).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
            with_ctx(|c| {
                c.last_selection = selected;
                if a.bool("reset") || a.bool("resetPosition") || a.bool("resetPos") {
                    c.manip_pivot = None;
                }
                if a.has("pinPivot") {
                    c.pivot_pinned = a.bool("pinPivot");
                    // Unpinned: the pivot goes back to following the selection.
                    if !c.pivot_pinned {
                        c.manip_pivot = None;
                    }
                }
                if let Some(p) = a.vec3("position").or_else(|| a.vec3("pos")) {
                    c.manip_pivot = Some(p);
                }
                if let Some(o) = a.get("orientation").or_else(|| a.get("ori")) {
                    // Angles come back as floats, however they were typed.
                    let o = match o.as_array() {
                        Some(v) if v.iter().all(Value::is_number) => json!(v.iter().filter_map(Value::as_f64).collect::<Vec<f64>>()),
                        _ => o.clone(),
                    };
                    c.settings.entry("manipPivot".to_string()).or_default().insert("orientation".to_string(), o);
                }
                if a.bool("reset") || a.bool("resetOrientation") || a.bool("resetOri") {
                    if let Some(x) = c.settings.get_mut("manipPivot") {
                        x.remove("orientation");
                    }
                }
            });
            view_all("redraw", json!(true));
            Ok(Value::Null)
        })
        .undoable(false),
        "position:p:a orientation:o:a pinPivot:pin:b reset:r:b resetOrientation:ro:b resetPosition:rp:b valid:v:b query:q:b edit:e:b queried::a \
         pos::a ori::a resetPos::b resetOri::b posValid:pv:b oriValid:ov:b moveToolOri:mto:a rotateToolOri:rto:a scaleToolOri:sto:a \
         snapPos:sp:b snapOri:so:b",
    ));
    s.register(add_ctx_flags(
        Cmd::new("manipOptions", "How manipulators look and work: -scale, -handleSize and so on.", |s, a| {
            fn d(q: &str) -> Value {
                match q {
                    "scale" | "handleSize" => json!(1.0),
                    "lineSize" | "pointSize" => json!(1.0),
                    "refreshMode" => json!(1),
                    "preselectHighlight" | "showExtrudeSliders" | "linePick" | "rememberActiveHandle" => json!(true),
                    _ => json!(false),
                }
            }
            settings_command(s, "manipOptions", a, d, manip_options_act)
        })
        .undoable(false),
        "enableSmartDuplicate:esd:b enableSmartExtrude:ese:b forceRefresh:fr:b handleSize:hs:a hideManipOnCtrl:hmc:b hideManipOnShift:hms:b hideManipOnShiftCtrl:hsc:b linePick:lp:a lineSize:ls:a pivotRotateHandleOffset:pro:a planeHandleOffset:pho:a pointSize:ps:a preselectHighlight:psh:b refreshMode:rm:a relative:r:b rememberActiveHandle:rah:b rememberActiveHandleAfterToolSwitch:raa:b scale:s:a showExtrudeSliders:ses:b showPivotRotateHandle:spr:b showPlaneHandles:spl:b smartDuplicateType:sdt:a query:q:b edit:e:b queried::a",
    ));
    s.register(add_ctx_flags(
        Cmd::new("setXformManip", "The manipulator's settings: -showUnits, -suppress, -useRotatePivot, -useScalePivot, -worldSpace. Held; the views go by the tools' own.", |s, a| {
            fn d(q: &str) -> Value {
                json!(q == "worldSpace")
            }
            settings_command(s, "setXformManip", a, d, |_, _| {})
        })
        .undoable(false),
        "showUnits:su:b suppress:s:b useRotatePivot:urp:b useScalePivot:usp:b worldSpace:ws:b query:q:b edit:e:b queried::a",
    ));
    s.register(add_ctx_flags(
        Cmd::new("viewManip", "The ViewCube: -visible shows or hides it, -topLeft -topRight -bottomLeft -bottomRight put it in a corner, -size tiny, small, normal or large, -minOpacity how opaque it is away from the mouse, -dragSnap snaps a drag to the nearest view, -preserveSceneUp keeps the scene upright, -zoomToFitScene fits the scene on a click, -drawCompass a ring under it; -goHome, -goDefault, -setHome, -resetHome, -setFront, -resetFront, -fitToView and -levelCamera work on the current view's camera. The rest are held.", |s, a| {
            settings_command(s, "viewManip", a, view_manip_default, view_manip_act)
        })
        .undoable(false),
        "bottomLeft:bl:b bottomRight:br:b compassAngle:ca:a dragSnap:ds:b drawCompass:dc:b fitToView:ftv:b frontParameters:fp:a goDefault:gd:b goHome:gh:b homeParameters:hp:a levelCamera:lc:b minOpacity:mo:a namespace:ns:a postCommand:p:a preCommand:pr:a preserveSceneUp:psu:b resetFront:rf:b resetHome:rh:b restoreCenter:rc:b selectionLockParameters:slp:a setFront:sf:b setHome:sh:b size:s:a toggleSelectionLock:tsl:b topLeft:tl:b topRight:tr:b visible:v:b zoomToFitScene:zf:b query:q:b edit:e:b queried::a",
    ));
    s.register(
        Cmd::new("pixelMove", "pixelMove x y: moves the selection this many pixels in the view's plane.", |_s, a| {
            let n: Vec<f64> = a.positional.iter().filter_map(Value::as_f64).collect();
            let [x, y, ..] = n.as_slice() else { fail!("pixelMove: give x and y.") };
            crate::core::push_ui_request(format!("pixelMove|{}", json!({"x": x, "y": y})));
            Ok(Value::Null)
        })
        .positional("x y")
        .undoable(false),
    );
    s.register(add_ctx_flags(
        Cmd::new("panZoom", "panZoom [camera]: pans and zooms the camera's 2D film (its horizontalPan, verticalPan and zoom, panZoomEnabled on): -l -r -u -d in inches, -z the zoom ratio; relative unless -abs.", |s, a| pan_zoom(s, a)).positional("[camera]"),
        "leftDistance:l:a rightDistance:r:a upDistance:u:a downDistance:d:a zoomRatio:z:a absolute:abs:b relative:rel:b",
    ));
    s.register(
        Cmd::new("ctxTraverse", "Walks from what is selected, as the arrow keys do in the selection tools: -up the parent, -down the first child, -left and -right the siblings.", |s, a| {
            let dir = ["up", "down", "left", "right"].into_iter().find(|d| a.bool(d)).unwrap_or("down");
            s.run("pickWalk", json!({"direction": dir}))?;
            Ok(Value::Null)
        })
        .flag(f("up", "up", ArgType::Bool))
        .flag(f("down", "d", ArgType::Bool))
        .flag(f("left", "l", ArgType::Bool))
        .flag(f("right", "r", ArgType::Bool))
        .undoable(true),
    );
    s.register(
        Cmd::new("ctxCompletion", "Tells the current tool to finish, as Enter does.", |_s, _a| {
            with_ctx(|c| c.completing = true);
            crate::core::push_ui_request("ctxCompleted".to_string());
            Ok(Value::Null)
        })
        .undoable(false),
    );
    s.register(
        Cmd::new("ctxAbort", "Drops what the current tool has so far.", |_s, _a| {
            with_ctx(|c| c.completing = false);
            view_all("undoToolPoint", json!(true));
            Ok(Value::Null)
        })
        .undoable(false),
    );
    for (kind, spec) in TYPES {
        let k: &'static str = kind;
        // A command the scene has, such as the paint tool's, stays.
        if s.commands.find(k).is_some() {
            continue;
        }
        let mut c = Cmd::new(k, &format!("A {k} tool context: create by name, -e and -q its settings. setToolTo makes it current."), move |s, a| context_command(k, s, a)).positional("[name]").undoable(false);
        c = parse_flags(c, spec);
        c = parse_flags(c, CTX_FLAGS);
        s.register(c);
    }

    s.register(
        Cmd::new("toolHasOptions", "Whether a tool context has settings to show.", |_s, a| {
            let Some(n) = a.pos_str(0) else { fail!("toolHasOptions: name a context.") };
            let k = with_ctx(|c| c.all.get(n).map(|x| x.kind.clone()));
            let Some(k) = k else { fail!("toolHasOptions: Object '{n}' not found.") };
            Ok(json!(!matches!(k.as_str(), "tumbleCtx" | "trackCtx" | "dollyCtx" | "rollCtx" | "boxZoomCtx" | "scriptCtx" | "userCtx")))
        })
        .positional("context")
        .undoable(false),
    );

    s.register(
        Cmd::new("setToolTo", "Make a tool context current, by name.", |s, a| {
            let Some(n) = a.pos_str(0) else { fail!("setToolTo: name a context.") };
            set_tool_to(s, n)
        })
        .positional("context")
        .undoable(false),
    );

    s.register(
        Cmd::new("currentCtx", "The name of the current tool context.", |_s, _a| Ok(json!(current())))
            .undoable(false)
            .flag(f("query", "q", ArgType::Bool))
            .flag(f("edit", "e", ArgType::Bool)),
    );

    s.register(
        Cmd::new("resetTool", "Put a tool context back to its default settings.", |_s, a| {
            let n = a.pos_str(0).map(str::to_string).unwrap_or_else(current);
            with_ctx(|c| {
                let Some(x) = c.all.get_mut(&n) else { fail!("resetTool: Object '{n}' not found.") };
                x.props.clear();
                Ok(Value::Null)
            })
        })
        .positional("[context]")
        .undoable(false),
    );

    s.register(
        Cmd::new("ctxEditMode", "Toggle the current tool's edit mode: the pivot, for the move, rotate and scale tools. -q reads it.", |_s, a| {
            if a.bool("query") {
                return Ok(json!(with_ctx(|c| c.edit_mode)));
            }
            let on = with_ctx(|c| {
                c.edit_mode = if a.has("buttonDown") || a.has("buttonUp") { a.bool("buttonDown") } else { !c.edit_mode };
                c.edit_mode
            });
            view_all("pivotMode", json!(on));
            Ok(Value::Null)
        })
        .undoable(false)
        .flag(f("query", "q", ArgType::Bool))
        .flag(f("buttonDown", "btd", ArgType::Bool))
        .flag(f("buttonUp", "btu", ArgType::Bool)),
    );

    s.register(
        Cmd::new(
            "toolDropped",
            "Runs what recreates a tool's button where the tool was dropped: a toolButton for it in the current layout, \
             in the current tool collection, showing the tool's image.",
            |s, a| {
                let Some(t) = a.pos_str(0).filter(|t| !t.is_empty()).map(str::to_string) else { fail!("toolDropped: name a tool.") };
                let image = prop(&t, "image1").as_str().unwrap_or("").to_string();
                let mut call = json!({ "tool": [t.clone()] });
                if !image.is_empty() {
                    call["image1"] = json!(image);
                    call["toolImage1"] = json!([t, image]);
                }
                s.run("toolButton", call)?;
                Ok(Value::Null)
            },
        )
        .positional("tool"),
    );

    s.register(
        Cmd::new("contextInfo", "About a tool context: -ex whether it exists, -c its class, -t its title; -esc the command that leaves the current tool.", |_s, a| {
            if a.bool("escapeContext") {
                // Leaving a tool goes back to the select tool, as Escape does.
                return Ok(json!("setToolTo $gSelect"));
            }
            let Some(n) = a.pos_str(0) else { fail!("contextInfo: name a context.") };
            with_ctx(|c| {
                let x = c.all.get(n);
                if a.bool("exists") {
                    return Ok(json!(x.is_some()));
                }
                let Some(x) = x else { fail!("contextInfo: Object '{n}' not found.") };
                if a.bool("title") {
                    return Ok(x.props.get("title").cloned().unwrap_or(json!(n)));
                }
                if a.bool("image1") || a.bool("image2") || a.bool("image3") {
                    return Ok(json!(""));
                }
                Ok(json!(x.kind))
            })
        })
        .positional("context")
        .undoable(false)
        .flag(f("exists", "ex", ArgType::Bool))
        .flag(f("class", "c", ArgType::Bool))
        .flag(f("title", "t", ArgType::Bool))
        .flag(f("image1", "i1", ArgType::Bool))
        .flag(f("image2", "i2", ArgType::Bool))
        .flag(f("image3", "i3", ArgType::Bool))
        .flag(f("escapeContext", "esc", ArgType::Bool)),
    );

    s.register(
        Cmd::new("saveToolSettings", "Saves every tool's settings with the preferences, for rememberCtxSettings to bring back next session.", |_s, _a| {
            let all: Map<String, Value> = with_ctx(|c| c.all.iter().filter(|(_, x)| !x.props.is_empty()).map(|(n, x)| (n.clone(), Value::Object(x.props.clone()))).collect());
            let p = tool_settings_file();
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            std::fs::write(&p, Value::Object(all).to_string()).map_err(|e| CommandError::new(format!("saveToolSettings: {e}")))?;
            Ok(Value::Null)
        })
        .undoable(false),
    );

    s.register(
        Cmd::new("rememberCtxSettings", "rememberCtxSettings context: gives a tool made just now the settings saved for it.", |_s, a| {
            let Some(n) = a.pos_str(0).map(str::to_string) else { fail!("rememberCtxSettings: name a context.") };
            let saved = std::fs::read_to_string(tool_settings_file()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
            if let Some(Value::Object(props)) = saved.as_ref().and_then(|v| v.get(&n)) {
                with_ctx(|c| {
                    if let Some(x) = c.all.get_mut(&n) {
                        for (k, v) in props {
                            x.props.entry(k.clone()).or_insert(v.clone());
                        }
                    }
                });
            }
            Ok(Value::Null)
        })
        .positional("context")
        .undoable(false),
    );

    s.register(
        Cmd::new("toolPropertyWindow", "The Tool Settings window: on its own, or with -restore, opens it; -q and -e the names of its parts and its commands.", |_s, a| {
            if a.bool("query") {
                let key = asked(a).unwrap_or_default();
                return Ok(with_ctx(|c| c.settings.get("toolPropertyWindow").and_then(|m| m.get(&key).cloned())).unwrap_or_else(|| if key == "noviceMode" { json!(false) } else { json!("") }));
            }
            let parts = ["field", "helpButton", "icon", "location", "noviceMode", "resetButton", "selectCommand", "showCommand"];
            let given: Map<String, Value> = parts.iter().filter_map(|k| a.get(k).map(|v| (k.to_string(), v.clone()))).collect();
            if a.bool("edit") || !given.is_empty() {
                with_ctx(|c| c.settings.entry("toolPropertyWindow".into()).or_default().extend(given));
                return Ok(Value::Null);
            }
            crate::core::push_ui_request("ToolSettingsWindow".into());
            Ok(Value::Null)
        })
        .undoable(false)
        .flag(f("query", "q", ArgType::Bool))
        .flag(f("edit", "e", ArgType::Bool))
        .flag(f("field", "fld", ArgType::Any))
        .flag(f("helpButton", "hb", ArgType::Any))
        .flag(f("icon", "icn", ArgType::Any))
        .flag(f("inMainWindow", "imw", ArgType::Bool))
        .flag(f("location", "loc", ArgType::Any))
        .flag(f("noviceMode", "nm", ArgType::Any))
        .flag(f("resetButton", "rb", ArgType::Any))
        .flag(f("restore", "rs", ArgType::Bool))
        .flag(f("selectCommand", "sel", ArgType::Any))
        .flag(f("showCommand", "shw", ArgType::Any)),
    );
}

/// Where saveToolSettings keeps the tools' settings.
fn tool_settings_file() -> std::path::PathBuf {
    crate::user_folder::prefs_base().join("toolSettings.json")
}
