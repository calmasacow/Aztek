# Names

Aztek's own things carry Aztek's names. The reference's names appear only where scene files and scripts depend on them:
commands, flags, node types, attributes, file formats, Python modules, and the plug-in names a file's `requires` line or
a script's `loadPlugin` gives. Those are aliases that find Aztek's own.

A product or trademark name from the reference, or from a third party it ships, is never Aztek's own name. When a new
one comes up, srlegrand decides what Aztek calls it; until then the work waits. Nothing is copied from the reference's
code.

## Decided

| The reference | Aztek | Notes |
| --- | --- | --- |
| Arnold (mtoa) | Harold (`harold`) | `ai` node types and `arnold:` USD tokens kept for files. |
| XGen (xgenToolkit) | XJEN (`xjenToolkit`) | `xgm` node types kept for files. |
| Bifrost (bifrostGraph, BifrostMain, bifmeshio, Boss and the rest) | Bicrust | Part of the dynamics, not a separate system. Not built yet. |
| MASH | Nash | Not built yet. |
| HumanIK (mayaHIK) | Humanoid IK (`humanoidIK`) | `HIK` node types and the hik commands kept for files and scripts. |
| ngSkinTools2 | `azSkinTools2` | The `ngSkinTools2` Python module stays so scripts import it. |
| Unfold3D | `unwrap3D` | The `u3d` commands and `Unfold3D` node types kept. |

## Plug-ins

The reference keeps many features in plug-ins, and files and scripts load them by name. Aztek mirrors that: each has an
Aztek plug-in, built in, which the reference's name finds. `crates/aztek_scene/src/plugin_names.rs` holds the table
(Aztek's name, the reference's names, the node types a saved file requires each for);
`crates/aztek_host/src/builtin_plugins.rs` holds the plug-ins themselves. A feature the reference has in its core
stays in Aztek's core.

Generic names (matrixNodes, quatNodes, objExport, sweep, curveWarp, poseInterpolator and the like) get an `aztek`
prefix: `aztekMatrixNodes`, `aztekObj`. Saved files name the reference's plug-in for each node type it needs
(`requires "mtoa"`, `requires "matrixNodes"`), so the reference loads it before the nodes.

A plug-in name is only an alias once the feature behind it works: one that claimed a plug-in it could not stand in for
would hide the file's warning about the nodes it holds.
