//! The reference's plug-ins and what stands for each in Aztek. The reference keeps many features in plug-ins of their
//! own, and scene files and scripts load them by name (`requires "mtoa"`, `loadPlugin AbcImport`). Aztek's own
//! plug-ins carry Aztek's names; the reference's names are aliases that find them, and saved files name the
//! reference's plug-in for each node type it would need, so the reference loads it before the nodes.
//!
//! New names here follow docs/NAMING.md: a product or trademark name from the reference is never Aztek's own name.

pub struct PluginName {
    /// Aztek's plug-in.
    pub aztek: &'static str,
    /// The reference's names that find it; the first is the one saved files require.
    pub reference: &'static [&'static str],
    /// Node types that make a saved file require the reference's plug-in.
    pub node_types: &'static [&'static str],
    /// Node type prefixes that do the same (`ai` then a capital: aiStandardSurface).
    pub prefixes: &'static [&'static str],
}

pub const PLUGINS: &[PluginName] = &[
    PluginName { aztek: "harold", reference: &["mtoa"], node_types: &[], prefixes: &["ai"] },
    PluginName { aztek: "humanoidIK", reference: &["mayaHIK"], node_types: &["CustomRigDefaultMappingNode", "CustomRigRetargeterNode"], prefixes: &["HIK"] },
    PluginName { aztek: "xjenToolkit", reference: &["xgenToolkit"], node_types: &[], prefixes: &["xgm"] },
    PluginName { aztek: "azSkinTools2", reference: &["ngSkinTools2"], node_types: &[], prefixes: &["ngst2"] },
    PluginName { aztek: "unwrap3D", reference: &["Unfold3D"], node_types: &["Unfold3DUnfold", "Unfold3DOptimize"], prefixes: &[] },
    PluginName { aztek: "aztekDynamics", reference: &["bullet"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekMatrixNodes", reference: &["matrixNodes"], node_types: &["decomposeMatrix", "composeMatrix", "inverseMatrix", "transposeMatrix"], prefixes: &[] },
    PluginName {
        aztek: "aztekQuatNodes",
        reference: &["quatNodes"],
        node_types: &["quatAdd", "quatConjugate", "quatInvert", "quatNegate", "quatNormalize", "quatProd", "quatSlerp", "quatSub", "quatToEuler", "eulerToQuat", "quatToAxisAngle", "axisAngleToQuat"],
        prefixes: &[],
    },
    PluginName { aztek: "aztekObj", reference: &["objExport"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekUsd", reference: &["mayaUsdPlugin"], node_types: &["mayaUsdProxyShape"], prefixes: &[] },
    PluginName { aztek: "aztekAbcImport", reference: &["AbcImport"], node_types: &["AlembicNode"], prefixes: &[] },
    PluginName { aztek: "aztekAbcExport", reference: &["AbcExport"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekGpuCache", reference: &["gpuCache"], node_types: &["gpuCache"], prefixes: &[] },
    PluginName { aztek: "fbx", reference: &["fbxmaya"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekPoseInterpolator", reference: &["poseInterpolator"], node_types: &["poseInterpolator"], prefixes: &[] },
    PluginName { aztek: "aztekCurveWarp", reference: &["curveWarp"], node_types: &["curveWarp"], prefixes: &[] },
    PluginName { aztek: "aztekType", reference: &["Type"], node_types: &["type", "typeExtrude", "svgToPoly"], prefixes: &[] },
    PluginName { aztek: "aztekSweep", reference: &["sweep"], node_types: &["sweepMeshCreator"], prefixes: &[] },
    PluginName { aztek: "aztekBookmarks", reference: &["timeSliderBookmark"], node_types: &["timeSliderBookmark"], prefixes: &[] },
    PluginName { aztek: "aztekNearestPoint", reference: &["nearestPointOnMesh"], node_types: &["nearestPointOnMesh"], prefixes: &[] },
    PluginName { aztek: "aztekMeshReorder", reference: &["meshReorder"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekInvertShape", reference: &["invertShape"], node_types: &[], prefixes: &[] },
    PluginName { aztek: "aztekDeformerEvaluator", reference: &["deformerEvaluator"], node_types: &[], prefixes: &[] },
];

/// Aztek's plug-in a name stands for: its own name, or one of the reference's.
pub fn find(name: &str) -> Option<&'static PluginName> {
    PLUGINS.iter().find(|p| p.aztek == name || p.reference.contains(&name))
}

/// The reference's plug-in a node type of this name needs, for a saved file's requires line.
pub fn reference_plugin_of_type(ty: &str) -> Option<&'static str> {
    PLUGINS
        .iter()
        .find(|p| {
            p.node_types.contains(&ty)
                || p.prefixes.iter().any(|pre| ty.strip_prefix(pre).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase())))
        })
        .and_then(|p| p.reference.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_find_their_plugins() {
        assert_eq!(find("mtoa").map(|p| p.aztek), Some("harold"));
        assert_eq!(find("humanoidIK").map(|p| p.reference[0]), Some("mayaHIK"));
        assert_eq!(reference_plugin_of_type("aiStandardSurface"), Some("mtoa"));
        assert_eq!(reference_plugin_of_type("HIKCharacterNode"), Some("mayaHIK"));
        assert_eq!(reference_plugin_of_type("decomposeMatrix"), Some("matrixNodes"));
        // "air" is not the renderer's: the prefix wants a capital after it.
        assert_eq!(reference_plugin_of_type("airField"), None);
        assert_eq!(reference_plugin_of_type("transform"), None);
    }
}
