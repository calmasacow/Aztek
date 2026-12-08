# aztek.OpenAztekRender (maya.OpenMayaRender): the reference's 1.0 rendering module. Thin (om_thin): scripts that import
# it load, the viewport classes it shares with the 2.0 module are the same, and what the others do is not in Aztek yet.
import aztek.api.OpenAztekRender as _omr2

MRenderer = _omr2.MRenderer
MDrawRegistry = _omr2.MDrawRegistry
MFrameContext = _omr2.MFrameContext
MDrawContext = _omr2.MDrawContext
MUIDrawManager = _omr2.MUIDrawManager
MPxDrawOverride = _omr2.MPxDrawOverride

_thin_classes(
    [
        "MCommonRenderSettingsData", "MGLFunctionTable", "MHardwareRenderer", "MRenderCallback", "MRenderData",
        "MRenderShadowData", "MRenderUtil", "MRenderView", "MRenderingInfo", "MViewportRenderer",
    ],
    globals(),
)
