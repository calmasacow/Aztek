//! The reference's runtime command names for its shelves' buttons and the menu items beside them (`CreatePolygonSphere`,
//! `PolyMerge`, `TrimTool`), each doing what Aztek's own menu item does. The shell reads the table (`runtimeNames`), so its
//! buttons use the option boxes' saved settings; run from a script with no window, a name runs the command as it is.

use serde_json::{json, Value};

/// What a name runs.
#[derive(Clone, Copy)]
pub enum Run {
    /// A command and the arguments it always gets, as JSON.
    Cmd(&'static str, &'static str),
    /// MEL.
    Mel(&'static str),
    /// A tool of the views.
    Tool(&'static str),
    /// A tool of the views, with Tool Settings open for it.
    Options(&'static str),
    /// A sculpting brush.
    Brush(&'static str),
    /// The shell's own: a window or a dialog.
    Shell,
}
use Run::{Brush, Cmd, Mel, Options, Shell, Tool};

pub struct Name {
    pub name: &'static str,
    pub category: &'static str,
    pub label: &'static str,
    pub run: Run,
}

const fn n(name: &'static str, category: &'static str, label: &'static str, run: Run) -> Name {
    Name { name, category, label, run }
}

const UP: &str = r#"{"axis":[0,1,0]}"#;

pub const NAMES: &[Name] = &[
    // Create > Polygon Primitives.
    n("CreatePolygonSphere", "Create", "Polygon Sphere", Cmd("polySphere", "")),
    n("CreatePolygonCube", "Create", "Polygon Cube", Cmd("polyCube", "")),
    n("CreatePolygonCylinder", "Create", "Polygon Cylinder", Cmd("polyCylinder", "")),
    n("CreatePolygonCone", "Create", "Polygon Cone", Cmd("polyCone", "")),
    n("CreatePolygonTorus", "Create", "Polygon Torus", Cmd("polyTorus", "")),
    n("CreatePolygonPlane", "Create", "Polygon Plane", Cmd("polyPlane", "")),
    n("CreatePolygonDisc", "Create", "Polygon Disc", Cmd("polyDisc", "")),
    n("CreatePolygonPlatonic", "Create", "Platonic Solid", Cmd("polyIcoSphere", "")),
    n("CreatePolygonPipe", "Create", "Polygon Pipe", Cmd("polyPipe", "")),
    n("CreatePolygonSuperEllipse", "Create", "Super Ellipse", Cmd("polySuperShape", r#"{"ultraN1":4,"ultraN2":4,"ultraN3":4,"ultraVN1":4,"ultraVN2":4,"ultraVN3":4}"#)),
    n("CreatePolygonType", "Create", "Type", Shell),
    n("CreatePolygonSVG", "Create", "SVG", Shell),
    n("OpenContentBrowser", "Windows", "Content Browser", Shell),
    n("OpenVisorForMeshes", "Windows", "Base Meshes", Shell),
    n("QuickRigEditor", "Skeleton", "Quick Rig", Shell),
    n("CreateSweepMesh", "Create", "Sweep Mesh", Cmd("sweepMeshFromCurve", "")),
    n("FreezeTransformations", "Modify", "Freeze Transformations", Mel("makeIdentity -apply true -t 1 -r 1 -s 1;")),
    // Mesh and Edit Mesh.
    n("PolyExtrude", "Mesh", "Extrude", Mel("polyExtrudeFacet;")),
    n("BevelPolygon", "Mesh", "Bevel", Mel("polyBevel3;")),
    n("MergeVertexTool", "Mesh Tools", "Target Weld Tool", Tool("targetWeld")),
    n("PolygonBooleanUnion", "Mesh", "Union", Cmd("polyCBoolOp", r#"{"operation":1}"#)),
    n("PolygonBooleanDifference", "Mesh", "Difference (A-B)", Cmd("polyCBoolOp", r#"{"operation":2}"#)),
    n("PolygonBooleanIntersection", "Mesh", "Intersection", Cmd("polyCBoolOp", r#"{"operation":3}"#)),
    n("CombinePolygons", "Mesh", "Combine", Cmd("polyUnite", "")),
    n("SeparatePolygon", "Mesh", "Separate", Cmd("polySeparate", "")),
    n("ExtractFace", "Edit Mesh", "Extract", Cmd("polyExtract", "")),
    n("MirrorPolygonGeometry", "Mesh", "Mirror", Cmd("polyMirrorFace", "")),
    n("SmoothPolygon", "Mesh", "Smooth", Cmd("polySmooth", "")),
    n("ReducePolygon", "Mesh", "Reduce", Cmd("polyReduce", "")),
    n("PolyRemesh", "Mesh", "Remesh", Cmd("polyRemesh", "")),
    n("PolyRetopo", "Mesh", "Retopologize", Cmd("polyRetopo", "")),
    n("SmartExtrude", "Edit Mesh", "Smart Extrude", Shell),
    n("BridgeOrFill", "Edit Mesh", "Bridge", Mel("performBridgeOrFill;")),
    n("PolyMerge", "Edit Mesh", "Merge", Cmd("polyMerge", "")),
    n("MergeToCenter", "Edit Mesh", "Merge to Center", Cmd("polyMergeCenter", "")),
    n("FlipTriangleEdge", "Edit Mesh", "Flip Triangle Edge", Cmd("polyFlipEdge", "")),
    n("DuplicateFace", "Edit Mesh", "Duplicate", Cmd("polyChipOff", r#"{"duplicate":true}"#)),
    n("PolygonCollapse", "Edit Mesh", "Collapse", Cmd("polyCollapse", "")),
    n("PolyCircularize", "Edit Mesh", "Circularize", Cmd("polyCircularize", "")),
    // Curves.
    n("CreateNURBSCircle", "Create", "NURBS Circle", Mel("circle -nr 0 1 0;")),
    n("CreateNURBSSquare", "Create", "NURBS Square", Cmd("nurbsSquare", "")),
    n("PencilCurveTool", "Create", "Pencil Curve Tool", Tool("curvePencil")),
    n("CreateBezierCurveTool", "Create", "Bezier Curve Tool", Tool("curveBezier")),
    n("TwoPointArcTool", "Create", "Two Point Circular Arc", Tool("arcTwo")),
    n("ThreePointArcTool", "Create", "Three Point Circular Arc", Tool("arcThree")),
    n("CurveEditTool", "Curves", "Curve Editing Tool", Tool("curveEdit")),
    n("CurveEditToolOptions", "Curves", "Curve Editing Tool options", Options("curveEdit")),
    n("AddPointsTool", "Curves", "Add Points Tool", Tool("curveAddPt")),
    n("AttachCurve", "Curves", "Attach Curves", Cmd("attachCurve", "")),
    n("DetachCurve", "Curves", "Detach Curves", Cmd("detachCurve", "")),
    n("InsertKnot", "Curves", "Insert Knot", Cmd("insertKnotCurve", "")),
    n("ExtendCurve", "Curves", "Extend Curve", Cmd("extendCurve", "")),
    n("OffsetCurve", "Curves", "Offset Curve", Cmd("offsetCurve", "")),
    n("RebuildCurve", "Curves", "Rebuild Curve", Cmd("rebuildCurve", "")),
    // Surfaces.
    n("CreateNURBSSphere", "Create", "NURBS Sphere", Cmd("sphere", UP)),
    n("CreateNURBSCube", "Create", "NURBS Cube", Cmd("nurbsCube", UP)),
    n("CreateNURBSCylinder", "Create", "NURBS Cylinder", Cmd("cylinder", UP)),
    n("CreateNURBSCone", "Create", "NURBS Cone", Cmd("cone", UP)),
    n("CreateNURBSPlane", "Create", "NURBS Plane", Cmd("nurbsPlane", UP)),
    n("CreateNURBSTorus", "Create", "NURBS Torus", Cmd("torus", UP)),
    n("Revolve", "Surfaces", "Revolve", Cmd("revolve", "")),
    n("Loft", "Surfaces", "Loft", Cmd("loft", "")),
    n("Planar", "Surfaces", "Planar", Cmd("planar", "")),
    n("Birail1", "Surfaces", "Birail 1 Tool", Cmd("singleProfileBirailSurface", "")),
    n("BevelPlus", "Surfaces", "Bevel Plus", Cmd("bevelPlus", "")),
    n("ProjectCurveOnSurface", "Surfaces", "Project Curve on Surface", Mel("performProjectCurve 0 \"\";")),
    n("IntersectSurfaces", "Surfaces", "Intersect Surfaces", Cmd("intersect", "")),
    n("TrimTool", "Surfaces", "Trim Tool", Tool("trim")),
    n("UntrimSurfaces", "Surfaces", "Untrim Surfaces", Cmd("untrim", "")),
    n("AttachSurfaces", "Surfaces", "Attach Surfaces", Cmd("attachSurface", "")),
    n("DetachSurfaces", "Surfaces", "Detach Surfaces", Cmd("detachSurface", "")),
    n("OpenCloseSurfaces", "Surfaces", "Open/Close Surfaces", Cmd("closeSurface", "")),
    n("InsertIsoparms", "Surfaces", "Insert Isoparms", Cmd("insertKnotSurface", "")),
    n("ExtendSurfaces", "Surfaces", "Extend Surfaces", Cmd("extendSurface", "")),
    n("RebuildSurfaces", "Surfaces", "Rebuild Surfaces", Cmd("rebuildSurface", "")),
    n("SculptGeometryTool", "Surfaces", "Sculpt Geometry Tool", Tool("putty")),
    n("SculptGeometryToolOptions", "Surfaces", "Sculpt Geometry Tool options", Options("putty")),
    n("SurfaceEditingTool", "Surfaces", "Surface Editing Tool", Tool("surfaceEdit")),
    n("SurfaceEditingToolOptions", "Surfaces", "Surface Editing Tool options", Options("surfaceEdit")),
    // Mesh Tools > Sculpting Tools.
    n("SetMeshSculptTool", "Sculpting", "Sculpt Tool", Brush("sculpt")),
    n("SetMeshSmoothTool", "Sculpting", "Smooth Tool", Brush("smooth")),
    n("SetMeshRelaxTool", "Sculpting", "Relax Tool", Brush("relax")),
    n("SetMeshGrabTool", "Sculpting", "Grab Tool", Brush("grab")),
    n("SetMeshPinchTool", "Sculpting", "Pinch Tool", Brush("pinch")),
    n("SetMeshFlattenTool", "Sculpting", "Flatten Tool", Brush("flatten")),
    n("SetMeshFoamyTool", "Sculpting", "Foamy Tool", Brush("foamy")),
    n("SetMeshSprayTool", "Sculpting", "Spray Tool", Brush("spray")),
    n("SetMeshRepeatTool", "Sculpting", "Repeat Tool", Brush("repeat")),
    n("SetMeshImprintTool", "Sculpting", "Imprint Tool", Brush("imprint")),
    n("SetMeshWaxTool", "Sculpting", "Wax Tool", Brush("wax")),
    n("SetMeshScrapeTool", "Sculpting", "Scrape Tool", Brush("scrape")),
    n("SetMeshFillTool", "Sculpting", "Fill Tool", Brush("fill")),
    n("SetMeshKnifeTool", "Sculpting", "Knife Tool", Brush("knife")),
    n("SetMeshSmearTool", "Sculpting", "Smear Tool", Brush("smear")),
    n("SetMeshBulgeTool", "Sculpting", "Bulge Tool", Brush("bulge")),
    n("SetMeshAmplifyTool", "Sculpting", "Amplify Tool", Brush("amplify")),
    n("SetMeshFreezeTool", "Sculpting", "Freeze Tool", Brush("freeze")),
    n("SetMeshSmoothTargetTool", "Sculpting", "Smooth Target Tool", Brush("smoothTarget")),
    n("SetMeshCloneTargetTool", "Sculpting", "Clone Target Tool", Brush("cloneTarget")),
    n("SetMeshMaskTool", "Sculpting", "Mask Target Tool", Brush("maskTarget")),
    n("SetMeshEraseTool", "Sculpting", "Erase Target Tool", Brush("eraseTarget")),
    n("SetMeshGrabUVTool", "Polygon UVs", "3D Grab UV Tool", Brush("grabUV")),
    n("ConvertToFrozen", "Sculpting", "Convert to Frozen", Cmd("sculptMeshCacheCtx", r#"{"edit":true,"freezeSelection":true}"#)),
    // UV mapping projections and their option boxes: one set of runtime names for shelves, menus and scripts.
    n("UVPlanarProjection", "Polygon UVs", "Planar Mapping", Shell),
    n("UVPlanarProjectionOptions", "Polygon UVs", "Planar Mapping Options", Shell),
    n("UVAutomaticProjection", "Polygon UVs", "Automatic Mapping", Shell),
    n("UVAutomaticProjectionOptions", "Polygon UVs", "Automatic Mapping Options", Shell),
    n("UVCylindricProjection", "Polygon UVs", "Cylindrical Mapping", Shell),
    n("UVCylindricProjectionOptions", "Polygon UVs", "Cylindrical Mapping Options", Shell),
    n("UVSphericalProjection", "Polygon UVs", "Spherical Mapping", Shell),
    n("UVSphericalProjectionOptions", "Polygon UVs", "Spherical Mapping Options", Shell),
    n("UVCameraBasedProjection", "Polygon UVs", "Camera Based Mapping", Shell),
    n("UVCameraBasedProjectionOptions", "Polygon UVs", "Camera Based Mapping Options", Shell),
    n("UVNormalBasedProjection", "Polygon UVs", "Normal Based Mapping", Shell),
    n("UVNormalBasedProjectionOptions", "Polygon UVs", "Normal Based Mapping Options", Shell),
    n("UVContourStretchProjection", "Polygon UVs", "Contour Stretch Mapping", Shell),
    n("UVContourStretchProjectionOptions", "Polygon UVs", "Contour Stretch Mapping Options", Shell),
    // Rigging.
    n("CreateLocator", "Create", "Locator", Cmd("spaceLocator", "")),
    n("CreateBlendShape", "Deform", "Blend Shape", Cmd("blendShape", "")),
    n("CreateLattice", "Deform", "Lattice", Cmd("lattice", r#"{"divisions":[2,5,2],"objectCentered":true}"#)),
    n("CreateCluster", "Deform", "Cluster", Cmd("cluster", "")),
    n("ParentConstraint", "Constrain", "Parent Constraint", Cmd("parentConstraint", r#"{"maintainOffset":true}"#)),
    n("PointConstraint", "Constrain", "Point Constraint", Cmd("pointConstraint", "")),
    n("OrientConstraint", "Constrain", "Orient Constraint", Cmd("orientConstraint", "")),
    n("ScaleConstraint", "Constrain", "Scale Constraint", Cmd("scaleConstraint", "")),
    n("AimConstraint", "Constrain", "Aim Constraint", Cmd("aimConstraint", "")),
    n("PoleVectorConstraint", "Constrain", "Pole Vector Constraint", Cmd("poleVectorConstraint", "")),
    // Animation.
    n("SetDrivenKey", "Animation", "Set Driven Key", Mel("SetDrivenKeyOptions;")),
    n("SetKeyAnimated", "Animation", "Set Key on Animated", Cmd("setKeyframe", r#"{"animated":true}"#)),
    n("CreateMotionTrail", "Animation", "Motion Trail", Cmd("snapshot", r#"{"motionTrail":true}"#)),
    n("BakeSimulation", "Animation", "Bake Animation", Cmd("bakeResults", "")),
    n("PlayblastWindow", "Animation", "Playblast", Shell),
    n("OpenMotionTrailEditor", "Animation", "Motion Trail Editor", Shell),
    n("OpenGhostEditor", "Animation", "Ghosting Editor", Shell),
    // Rendering.
    n("CreateCameraOnly", "Create", "Camera", Cmd("camera", "")),
    n("ShowShadingGroupAttributeEditor", "Rendering", "Edit Material Attributes", Shell),
    n("RenderDiagnostics", "Rendering", "Render Diagnostics", Cmd("haroldDiagnostics", "")),
    n("Art3dPaintTool", "Rendering", "3D Paint Tool", Tool("paint3d")),
    n("Art3dPaintToolOptions", "Rendering", "3D Paint Tool options", Options("paint3d")),
    n("BatchRender", "Rendering", "Batch Render", Shell),
    n("BatchRenderOptions", "Rendering", "Batch Render options", Shell),
    n("CancelBatchRender", "Rendering", "Cancel Batch Render", Shell),
    n("ShowBatchRender", "Rendering", "Show Batch Render", Shell),
    // FX: hair and cloth.
    n("CreateEmitter", "Dynamics", "Create Emitter", Mel(r#"{ string $e[] = `emitter -type omni`; string $p[] = `nParticle`; connectDynamic -em $e[0] $p[0]; select -r $e[0]; }"#)),
    n("EmitFromObject", "Dynamics", "Emit from Object", Mel(r#"{ string $s[] = `ls -sl -tr`; if (size($s) == 0) error "Emit from Object: select the objects to emit from"; string $p[] = `nParticle`; string $made[]; for ($o in $s) { string $e[] = `emitter -type surface $o`; string $one = $e[size($e) - 1]; connectDynamic -em $one $p[0]; $made[size($made)] = $one; } select -r $made; }"#)),
    n("NCreateEmitter", "Dynamics", "Create Emitter", Mel("CreateEmitter;")),
    n("NEmitFromObject", "Dynamics", "Add Emitter", Mel("EmitFromObject;")),
    n("CreateHair", "Dynamics", "Create Hair", Cmd("createHairSystem", "")),
    n("CreateHairOptions", "Dynamics", "Create Hair options", Shell),
    n("PaintHairFollicles", "Dynamics", "Paint Hair Follicles", Options("follicles")),
    n("ScaleHairTool", "Dynamics", "Scale Hair Tool", Mel("scaleHairCtx;")),
    n("MakeCurvesDynamic", "Dynamics", "Make Selected Curves Dynamic", Cmd("makeCurvesDynamic", "")),
    n("CreateNCloth", "Dynamics", "Create Cloth", Cmd("createCloth", "")),
    n("MakeCollideNCloth", "Dynamics", "Create Passive Collider", Cmd("collider", "")),
    n("SetInitialState", "Dynamics", "Set Initial State", Mel("performSetNClothStartState 1;")),
    n("ClearInitialState", "Dynamics", "Clear Initial State", Mel("performSetNClothStartState 0;")),
];

pub fn find(name: &str) -> Option<&'static Name> {
    NAMES.iter().find(|x| x.name == name)
}

/// The table for the shell: name, category, label, and what it runs.
pub fn table() -> Value {
    Value::Array(
        NAMES
            .iter()
            .map(|x| {
                let (kind, what, args) = match x.run {
                    Cmd(c, a) => ("command", c, serde_json::from_str(a).unwrap_or(json!({}))),
                    Mel(m) => ("mel", m, json!({})),
                    Tool(t) => ("tool", t, json!({})),
                    Options(t) => ("toolOptions", t, json!({})),
                    Brush(b) => ("brush", b, json!({})),
                    Shell => ("shell", "", json!({})),
                };
                json!({"name": x.name, "category": x.category, "label": x.label, "kind": kind, "run": what, "args": args})
            })
            .collect(),
    )
}
