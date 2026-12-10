//! The Phase 3 C1 render classes: every reference name and constant, then a behaviour check for each class.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

#[test]
fn rewrite_phase3_c1_members() {
    aztek_init();
    expect(
        r#"
EXPECTED = {'MAttributeParameterMapping': ['allowConnection',
                                'allowRename',
                                'attributeName',
                                'className',
                                'parameterName',
                                'resolvedParameterName'],
 'MAttributeParameterMappingList': ['append',
                                    'className',
                                    'clear',
                                    'findByAttributeName',
                                    'findByParameterName',
                                    'getMapping',
                                    'length'],
 'MBlendState': ['className',
                 'desc',
                 'kAdd',
                 'kAlphaChannel',
                 'kBlendFactor',
                 'kBlueChannel',
                 'kBothInvSourceAlpha',
                 'kBothSourceAlpha',
                 'kDestinationAlpha',
                 'kDestinationColor',
                 'kGreenChannel',
                 'kInvBlendFactor',
                 'kInvDestinationAlpha',
                 'kInvDestinationColor',
                 'kInvSourceAlpha',
                 'kInvSourceColor',
                 'kMax',
                 'kMaxTargets',
                 'kMin',
                 'kNoChannels',
                 'kOne',
                 'kRGBAChannels',
                 'kRGBChannels',
                 'kRedChannel',
                 'kReverseSubtract',
                 'kSourceAlpha',
                 'kSourceAlphaSat',
                 'kSourceColor',
                 'kSubtract',
                 'kZero',
                 'resourceHandle'],
 'MBlendStateDesc': ['className', 'setDefaults'],
 'MClearOperation': ['clearColor',
                     'clearColor2',
                     'clearDepth',
                     'clearGradient',
                     'clearStencil',
                     'kClearAll',
                     'kClearColor',
                     'kClearDepth',
                     'kClearNone',
                     'kClearStencil',
                     'mask',
                     'overridesColors',
                     'setClearColor',
                     'setClearColor2',
                     'setClearDepth',
                     'setClearGradient',
                     'setClearStencil',
                     'setMask',
                     'setOverridesColors'],
 'MColorManagementNodes': ['className', 'colorManage', 'colorManageAllNodes', 'isColorManageable', 'isColorManaged'],
 'MColorManagementUtilities': ['className',
                               'connectDependencyNodeToColorManagement',
                               'getColorTransformCacheIdForInputSpace',
                               'getColorTransformCacheIdForOutputTransform',
                               'isColorManagementAvailable',
                               'isColorManagementEnabled'],
 'MColorPickerCallback': ['className', 'getColor', 'getKey'],
 'MColorPickerUtilities': ['className',
                           'doRegisterToColorPicking',
                           'isRegisteredToColorPicking',
                           'unregisterFromColorPicking'],
 'MCommonRenderSettingsData': ['className',
                               'getBufferName',
                               'getImageName',
                               'getPostRenderFrameCmd',
                               'getPreRenderFrameCmd',
                               'isAnimated',
                               'isMovieFormat',
                               'kFullPathImage',
                               'kFullPathTmp',
                               'kRelativePath',
                               'setFieldName',
                               'setPassName',
                               'shouldRenderFrameAtTime'],
 'MComponentDataIndexing': ['componentType', 'indices', 'setComponentType'],
 'MComponentDataIndexingList': ['append', 'className', 'clear', 'length', 'removeAt'],
 'MD3D9Renderer': ['makeSwatchContextCurrent', 'readSwatchContextPixels', 'setBackgroundColor', 'theRenderer'],
 'MDepthStencilState': ['className',
                        'desc',
                        'kDecrementStencil',
                        'kDecrementStencilSat',
                        'kIncrementStencil',
                        'kIncrementStencilSat',
                        'kInvertStencil',
                        'kKeepStencil',
                        'kReplaceStencil',
                        'kZeroStencil',
                        'resourceHandle'],
 'MDepthStencilStateDesc': ['className', 'setDefaults'],
 'MDrawContext': ['className',
                  'copyCurrentColorRenderTarget',
                  'copyCurrentColorRenderTargetToTexture',
                  'copyCurrentDepthRenderTarget',
                  'copyCurrentDepthRenderTargetToTexture',
                  'getDepthRange',
                  'getFrameStamp',
                  'getFrustumBox',
                  'getInternalTexture',
                  'getLightInformation',
                  'getLightParameterInformation',
                  'getMatrix',
                  'getPassContext',
                  'getRenderTargetSize',
                  'getSceneBox',
                  'getStateManager',
                  'getTuple',
                  'getViewportDimensions',
                  'isMultiDraw',
                  'kDepthPeelingOpaqueDepthTexture',
                  'kDepthPeelingTranspDepthTexture',
                  'kFilteredIgnoreLightLimit',
                  'kFilteredToLightLimit',
                  'kIrradianceEnvironment',
                  'kNumberOfInternalTextures',
                  'kSpecularEnvironment',
                  'numberOfActiveLights',
                  'viewDirectionAlongNegZ'],
 'MDrawProcedureBase': ['enabled', 'execute', 'name', 'setEnabled', 'setName'],
 'MDrawRegistry': ['className',
                   'deregisterComponentConverter',
                   'deregisterDrawOverrideCreator',
                   'deregisterGeometryOverrideCreator',
                   'deregisterImagePlaneOverrideCreator',
                   'deregisterIndexBufferMutator',
                   'deregisterPrimitiveGenerator',
                   'deregisterShaderOverrideCreator',
                   'deregisterShadingNodeOverrideCreator',
                   'deregisterSubSceneOverrideCreator',
                   'deregisterSurfaceShadingNodeOverrideCreator',
                   'deregisterVertexBufferGenerator',
                   'deregisterVertexBufferMutator',
                   'getCallableInfo',
                   'registerComponentConverter',
                   'registerDrawOverrideCreator',
                   'registerGeometryOverrideCreator',
                   'registerImagePlaneOverrideCreator',
                   'registerIndexBufferMutator',
                   'registerPrimitiveGenerator',
                   'registerShaderOverrideCreator',
                   'registerShadingNodeOverrideCreator',
                   'registerSubSceneOverrideCreator',
                   'registerSurfaceShadingNodeOverrideCreator',
                   'registerVertexBufferGenerator',
                   'registerVertexBufferMutator',
                   'setCallableInfo'],
 'MFnImageSource': ['className', 'getImageName', 'type'],
 'MFnRenderLayer': ['adjustmentPlug',
                    'className',
                    'currentLayer',
                    'defaultRenderLayer',
                    'externalRenderPasses',
                    'findLayerByName',
                    'inCurrentRenderLayer',
                    'inLayer',
                    'isPlugAdjusted',
                    'layerChildren',
                    'listAllRenderLayers',
                    'listMembers',
                    'passHasLight',
                    'passHasObject',
                    'type'],
 'MFnRenderPass': ['className',
                   'customTokenString',
                   'frameBufferChannels',
                   'frameBufferType',
                   'getImplementation',
                   'passID',
                   'setImplementation',
                   'type',
                   'usesFiltering'],
 'MFragmentManager': ['addAutomaticShaderStageInput',
                      'addDomainShaderInputNameMapping',
                      'addFragmentGraphFromBuffer',
                      'addFragmentGraphFromFile',
                      'addFragmentPath',
                      'addShadeFragmentFromBuffer',
                      'addShadeFragmentFromFile',
                      'className',
                      'findDomainShaderInputName',
                      'fragmentList',
                      'getEffectOutputDirectory',
                      'getFragmentXML',
                      'getIntermediateGraphOutputDirectory',
                      'hasFragment',
                      'kDomainShader',
                      'kGeometryShader',
                      'kHullConstantShader',
                      'kHullShader',
                      'kPixelShader',
                      'kVertexShader',
                      'removeAutomaticShaderStageInput',
                      'removeDomainShaderInputNameMapping',
                      'removeFragment',
                      'setEffectOutputDirectory',
                      'setIntermediateGraphOutputDirectory'],
 'MFrameContext': ['className',
                   'classificationExclusions',
                   'getBackgroundParameters',
                   'getCurrentCameraPath',
                   'getCurrentColorRenderTarget',
                   'getCurrentDepthRenderTarget',
                   'getDOFParameters',
                   'getDisplayStyle',
                   'getEnvironmentParameters',
                   'getGlobalLineWidth',
                   'getHwFogParameters',
                   'getLightLimit',
                   'getLightingMode',
                   'getMatrix',
                   'getPostEffectEnabled',
                   'getRenderOverrideInformation',
                   'getSelectionInfo',
                   'getTransparencyAlgorithm',
                   'getTuple',
                   'getViewportDimensions',
                   'inUserInteraction',
                   'k2dViewport',
                   'k3dViewport',
                   'kAmbientLight',
                   'kAmbientOcclusion',
                   'kAntiAliasing',
                   'kBackfaceCulling',
                   'kBoundingBox',
                   'kCustomLights',
                   'kDefaultMaterial',
                   'kDepthOfField',
                   'kDepthPeeling',
                   'kExcludeAll',
                   'kExcludeCVs',
                   'kExcludeCameras',
                   'kExcludeClipGhosts',
                   'kExcludeControllers',
                   'kExcludeDeformers',
                   'kExcludeDimensions',
                   'kExcludeDynamicConstraints',
                   'kExcludeDynamics',
                   'kExcludeFluids',
                   'kExcludeFollicles',
                   'kExcludeGreasePencils',
                   'kExcludeGrid',
                   'kExcludeHUD',
                   'kExcludeHairSystems',
                   'kExcludeHoldOuts',
                   'kExcludeHulls',
                   'kExcludeIkHandles',
                   'kExcludeImagePlane',
                   'kExcludeJoints',
                   'kExcludeLights',
                   'kExcludeLocators',
                   'kExcludeManipulators',
                   'kExcludeMeshes',
                   'kExcludeMotionTrails',
                   'kExcludeNCloths',
                   'kExcludeNParticles',
                   'kExcludeNRigids',
                   'kExcludeNone',
                   'kExcludeNurbsCurves',
                   'kExcludeNurbsSurfaces',
                   'kExcludeParticleInstancers',
                   'kExcludePivots',
                   'kExcludePlanes',
                   'kExcludePluginShapes',
                   'kExcludeSelectHandles',
                   'kExcludeStrokes',
                   'kExcludeSubdivSurfaces',
                   'kExcludeTextures',
                   'kFlatShaded',
                   'kFogExp',
                   'kFogExp2',
                   'kFogLinear',
                   'kGammaCorrection',
                   'kGouraudShaded',
                   'kImage',
                   'kLightDefault',
                   'kMotionBlur',
                   'kNoLighting',
                   'kObjectSorting',
                   'kProjectionInverseMtx',
                   'kProjectionMtx',
                   'kProjectionTranposeMtx',
                   'kProjectionTranspInverseMtx',
                   'kSceneLights',
                   'kSelectedLights',
                   'kShadeActiveOnly',
                   'kSmoothWireframe',
                   'kTextured',
                   'kTwoSidedLighting',
                   'kUnsorted',
                   'kViewColorTransformEnabled',
                   'kViewDirection',
                   'kViewFarClipValue',
                   'kViewInverseMtx',
                   'kViewMtx',
                   'kViewNearClipValue',
                   'kViewPosition',
                   'kViewProjInverseMtx',
                   'kViewProjMtx',
                   'kViewProjTranposeMtx',
                   'kViewProjTranspInverseMtx',
                   'kViewRight',
                   'kViewTranspInverseMtx',
                   'kViewTransposeMtx',
                   'kViewUnnormalizedFarClipValue',
                   'kViewUnnormlizedNearClipValue',
                   'kViewUp',
                   'kViewportPixelSize',
                   'kWeightedAverage',
                   'kWireFrame',
                   'kWireFrameOnShadedNone',
                   'kWireFrameOnShadedReduced',
                   'kWireframeOnShadedFull',
                   'kWorldInverseMtx',
                   'kWorldMtx',
                   'kWorldTranspInverseMtx',
                   'kWorldTransposeMtx',
                   'kWorldViewInverseMtx',
                   'kWorldViewMtx',
                   'kWorldViewProjInverseMtx',
                   'kWorldViewProjMtx',
                   'kWorldViewProjTranspInverseMtx',
                   'kWorldViewProjTransposeMtx',
                   'kWorldViewTranspInverseMtx',
                   'kWorldViewTransposeMtx',
                   'kXray',
                   'kXrayActiveComponents',
                   'kXrayJoint',
                   'objectTypeExclusions',
                   'renderingDestination',
                   'semanticToMatrixType',
                   'semanticToTupleType',
                   'shadeTemplates',
                   'userChangingViewContext',
                   'viewportToWorld',
                   'wireOnShadedMode',
                   'worldToViewport'],
 'MGLFunctionTable': ['extensionExists',
                      'kMGL_Version11',
                      'kMGL_Version12',
                      'kMGL_Version121',
                      'kMGL_Version13',
                      'kMGL_Version14',
                      'kMGL_Version15',
                      'kMGL_Version20',
                      'maxTextureSize',
                      'maxVertexAttributes',
                      'numTexImageUnits',
                      'numTexInterpolants',
                      'numTexUnits'],
 'MGeometry': ['addIndexBuffer',
               'addVertexBuffer',
               'className',
               'createIndexBuffer',
               'createVertexBuffer',
               'dataTypeString',
               'deleteIndexBuffer',
               'deleteVertexBuffer',
               'drawModeString',
               'indexBuffer',
               'indexBufferCount',
               'kAdjacentLineStrip',
               'kAdjacentLines',
               'kAdjacentTriangleStrip',
               'kAdjacentTriangles',
               'kAll',
               'kBitangent',
               'kBoundingBox',
               'kChar',
               'kColor',
               'kDouble',
               'kFloat',
               'kInt16',
               'kInt32',
               'kInvalidPrimitive',
               'kInvalidSemantic',
               'kInvalidType',
               'kLineStrip',
               'kLines',
               'kNormal',
               'kPatch',
               'kPoints',
               'kPosition',
               'kSelectionHighlighting',
               'kSelectionOnly',
               'kShaded',
               'kTangent',
               'kTangentWithSign',
               'kTexture',
               'kTextured',
               'kTriangleStrip',
               'kTriangles',
               'kUnsignedChar',
               'kUnsignedInt16',
               'kUnsignedInt32',
               'kWireframe',
               'primitiveString',
               'semanticString',
               'vertexBuffer',
               'vertexBufferCount'],
 'MGeometryData': ['collectionNumber',
                   'data',
                   'dataType',
                   'elementCount',
                   'elementSize',
                   'elementType',
                   'elementTypeSize',
                   'kAPISupported',
                   'kBiNormal',
                   'kChar',
                   'kColor',
                   'kColorMask',
                   'kDouble',
                   'kFloat',
                   'kFour',
                   'kInt16',
                   'kInt32',
                   'kInvalidDataType',
                   'kInvalidElementSize',
                   'kInvalidElementType',
                   'kMaxDataTypeIndex',
                   'kNormal',
                   'kOne',
                   'kPosition',
                   'kPrimitiveCenter',
                   'kTangent',
                   'kTexCoord',
                   'kThree',
                   'kTwo',
                   'kUnsignedChar',
                   'kUnsignedInt16',
                   'kUnsignedInt32',
                   'kUserData',
                   'kVelocity',
                   'kWeight',
                   'objectName',
                   'objectOwnsData',
                   'setCollectionNumber',
                   'setObjectOwnsData',
                   'uniqueID'],
 'MGeometryExtractor': ['minimumBufferSize',
                        'populateIndexBuffer',
                        'populateVertexBuffer',
                        'primitiveCount',
                        'vertexCount'],
 'MGeometryIndexMapping': ['component',
                           'dagPath',
                           'geometryCount',
                           'indexLength',
                           'indexStart',
                           'sourceRenderItem',
                           'updateSource',
                           'vertexLength',
                           'vertexStart'],
 'MGeometryLegacy': ['binormal',
                     'color',
                     'componentId',
                     'data',
                     'normal',
                     'position',
                     'primitiveArray',
                     'primitiveArrayCount',
                     'tangent',
                     'texCoord'],
 'MGeometryList': ['addLast',
                   'cullMode',
                   'geometry',
                   'isDone',
                   'kAll',
                   'kCullCCW',
                   'kCullCW',
                   'kCullNone',
                   'kCulling',
                   'kFixedFunctionLighting',
                   'kMatrices',
                   'kNone',
                   'length',
                   'next',
                   'objectToWorldMatrix',
                   'path',
                   'projectionMatrix',
                   'reset',
                   'setCurrentElement',
                   'viewMatrix'],
 'MGeometryManager': ['className',
                      'dereferenceDefaultGeometry',
                      'getGeometry',
                      'kDefaultCube',
                      'kDefaultPlane',
                      'kDefaultSphere',
                      'referenceDefaultGeometry'],
 'MGeometryPrimitive': ['data',
                        'dataType',
                        'drawPrimitiveType',
                        'elementCount',
                        'kInvalidIndexType',
                        'kLineLoop',
                        'kLineStrip',
                        'kLines',
                        'kMaxDrawPrimitiveTypeIndex',
                        'kPoints',
                        'kPolygon',
                        'kQuadStrip',
                        'kQuads',
                        'kTriangleFan',
                        'kTriangleStrip',
                        'kTriangles',
                        'uniqueID'],
 'MGeometryRequirements': ['addIndexingRequirement',
                           'addVertexRequirement',
                           'className',
                           'indexingRequirements',
                           'vertexRequirements'],
 'MGeometryRequirementsLegacy': ['addBinormal',
                                 'addColor',
                                 'addComponentId',
                                 'addFaceOffsets',
                                 'addNormal',
                                 'addPosition',
                                 'addTangent',
                                 'addTexCoord'],
 'MGeometryUtilities': ['acquireReferenceGeometry',
                        'className',
                        'displayStatus',
                        'kDefaultCube',
                        'kDefaultPlane',
                        'kDefaultSphere',
                        'releaseReferenceGeometry',
                        'wireframeColor'],
 'MHUDRender': ['addUIDrawables', 'hasUIDrawables', 'name'],
 'MHardwareRenderer': ['addDrawProcedure',
                       'backEndString',
                       'dereferenceGeometry',
                       'drawSwatchBackGroundQuads',
                       'findDrawProcedure',
                       'getBufferSize',
                       'getColorBufferPixelFormat',
                       'getCurrentExposureNumber',
                       'getDepthBufferPixelFormat',
                       'getDrawProcedureCount',
                       'getDrawProcedureListNames',
                       'getSwatchLightDirection',
                       'getSwatchOrthoCameraSetting',
                       'getSwatchPerspectiveCameraSetting',
                       'getSwatchPerspectiveCameraTranslation',
                       'getTotalExposureCount',
                       'glFunctionTable',
                       'insertDrawProcedure',
                       'kDefaultCube',
                       'kDefaultPlane',
                       'kDefaultSphere',
                       'kDepth_Float32',
                       'kFailure',
                       'kItemExists',
                       'kItemNotFound',
                       'kLocationNotFound',
                       'kPostExposure',
                       'kPostRendering',
                       'kPreExposure',
                       'kPreRendering',
                       'kRGBA_Fix8',
                       'kRGBA_Float16',
                       'kSuccess',
                       'makeResourceContextCurrent',
                       'makeSwatchContextCurrent',
                       'readSwatchContextPixels',
                       'referenceDefaultGeometry',
                       'removeDrawProcedure',
                       'restoreCurrent',
                       'theRenderer'],
 'MHwTextureManager': ['className', 'deregisterTextureFile', 'glBind', 'registerTextureFile', 'textureFile'],
 'MHwrCallback': ['addCallback', 'deviceDeleted', 'deviceLost', 'deviceNew', 'deviceReset', 'removeCallback'],
 'MIndexBuffer': ['acquire',
                  'className',
                  'commit',
                  'dataType',
                  'getIndexBuffer',
                  'hasCustomResourceHandle',
                  'lockResourceHandle',
                  'map',
                  'resourceHandle',
                  'setIndexBuffer',
                  'size',
                  'unload',
                  'unlockResourceHandle',
                  'unmap',
                  'update'],
 'MIndexBufferDescriptor': ['component',
                            'dataType',
                            'indexType',
                            'name',
                            'primitive',
                            'primitiveStride',
                            'setComponent',
                            'setIndexType',
                            'setName',
                            'setPrimitive',
                            'setPrimitiveStride'],
 'MIndexBufferDescriptorList': ['append', 'className', 'clear', 'getDescriptor', 'length', 'removeAt'],
 'MIntersection': ['barycentricCoordinates',
                   'className',
                   'edgeInterpolantValue',
                   'index',
                   'instanceID',
                   'intersectionPoint',
                   'selectionLevel'],
 'MLightLinks': ['getIgnoredLights',
                 'getIgnoredObjects',
                 'getLinkedLights',
                 'getLinkedObjects',
                 'getShadowIgnoredLights',
                 'getShadowIgnoredObjects',
                 'getShadowLinkedLights',
                 'getShadowLinkedObjects',
                 'parseLinks'],
 'MLightParameterInformation': ['arrayParameterCount',
                                'getParameter',
                                'getParameterTextureHandle',
                                'kBoolean',
                                'kColor',
                                'kCosConeAngle',
                                'kDecayRate',
                                'kDepthRange',
                                'kDropoff',
                                'kEmitsDiffuse',
                                'kEmitsSpecular',
                                'kFloat',
                                'kFloat2',
                                'kFloat3',
                                'kFloat4',
                                'kFloat4x4Col',
                                'kFloat4x4Row',
                                'kGlobalShadowOn',
                                'kInteger',
                                'kIntensity',
                                'kInvalid',
                                'kLightEnabled',
                                'kNoSemantic',
                                'kSampler',
                                'kShadowBias',
                                'kShadowColor',
                                'kShadowDirty',
                                'kShadowMap',
                                'kShadowMapSize',
                                'kShadowOn',
                                'kShadowSamp',
                                'kShadowViewProj',
                                'kStartShadowParameters',
                                'kTexture2',
                                'kTextureCube',
                                'kWorldDirection',
                                'kWorldPosition',
                                'lightPath',
                                'lightType',
                                'parameterList',
                                'parameterNames',
                                'parameterSemantic',
                                'parameterType'],
 'MPassContext': ['hasShaderOverride',
                  'kBeginRenderSemantic',
                  'kBeginSceneRenderSemantic',
                  'kColorPassSemantic',
                  'kCullBackSemantic',
                  'kCullFrontSemantic',
                  'kDOFPassSemantic',
                  'kDepthPassSemantic',
                  'kEndRenderSemantic',
                  'kEndSceneRenderSemantic',
                  'kMaterialOverrideSemantic',
                  'kMotionVectorPassSemantic',
                  'kNonPEPatternPassSemantic',
                  'kNormalDepthPassSemantic',
                  'kOpaqueGeometrySemantic',
                  'kOpaqueUISemantic',
                  'kPEPatternPassSemantic',
                  'kPointLightShadowPassSemantic',
                  'kPostUIGeometrySemantic',
                  'kPreUIGeometrySemantic',
                  'kSelectionPassSemantic',
                  'kShadowPassSemantic',
                  'kTransparentGeometrySemantic',
                  'kTransparentPeelAndAvgSemantic',
                  'kTransparentPeelSemantic',
                  'kTransparentUISemantic',
                  'kTransparentWeightedAvgSemantic',
                  'kUIGeometrySemantic',
                  'kUserPassSemantic',
                  'kXrayUISemantic',
                  'passIdentifier',
                  'passSemantics',
                  'shaderOverrideInstance'],
 'MPresentTarget': ['enableSRGBWrite',
                    'kCenterBuffer',
                    'kLeftBuffer',
                    'kRightBuffer',
                    'presentDepth',
                    'setPresentDepth',
                    'setTargetBackBuffer',
                    'targetBackBuffer'],
 'MPxComponentConverter': ['addIntersection', 'className', 'component', 'initialize', 'selectionMask'],
 'MPxDrawOverride': ['addUIDrawables',
                     'boundingBox',
                     'className',
                     'disableInternalBoundingBoxDraw',
                     'drawRenderItem',
                     'excludedFromPostEffects',
                     'handleTraceMessage',
                     'hasUIDrawables',
                     'invokeTheCallback',
                     'isBounded',
                     'isTransparent',
                     'pointSnappingActive',
                     'prepareForDraw',
                     'refineSelectionPath',
                     'setGeometryForRenderItem',
                     'supportedDrawAPIs',
                     'traceCallSequence',
                     'transform',
                     'updateSelectionGranularity',
                     'userSelect',
                     'wantUserSelection'],
 'MPxGeometryOverride': ['addUIDrawables',
                         'className',
                         'cleanUp',
                         'configCache',
                         'getFrameContext',
                         'handleTraceMessage',
                         'hasUIDrawables',
                         'isIndexingDirty',
                         'isStreamDirty',
                         'pointSnappingActive',
                         'populateGeometry',
                         'refineSelectionPath',
                         'requiresGeometryUpdate',
                         'requiresUpdateRenderItems',
                         'supportedDrawAPIs',
                         'supportsEvaluationManagerParallelUpdate',
                         'supportsVP2CustomCaching',
                         'traceCallSequence',
                         'updateDG',
                         'updateRenderItems',
                         'updateSelectionGranularity'],
 'MPxImagePlaneOverride': ['className', 'getFileName', 'supportedDrawAPIs', 'updateColorTexture', 'updateDG'],
 'MPxIndexBufferMutator': ['className', 'mutateIndexing'],
 'MPxPrimitiveGenerator': ['className', 'computeIndexCount', 'generateIndexing'],
 'MPxRenderPassImpl': ['frameBufferSemantic',
                       'getDefaultType',
                       'getNumChannels',
                       'isCompatible',
                       'kBit',
                       'kColorSemantic',
                       'kDepthSemantic',
                       'kDirectionVectorSemantic',
                       'kFloat16',
                       'kFloat32',
                       'kFloat64',
                       'kInt16',
                       'kInt32',
                       'kInt64',
                       'kInt8',
                       'kInvalidSemantic',
                       'kLabelSemantic',
                       'kMaskSemantic',
                       'kOther',
                       'kOtherSemantic',
                       'kUInt16',
                       'kUInt32',
                       'kUInt64',
                       'kUInt8',
                       'kVectorSemantic',
                       'perLightPassContributionSupported',
                       'typesSupported'],
 'MPxRenderer': ['beginSceneUpdate',
                 'destroyScene',
                 'endSceneUpdate',
                 'isRunningAsync',
                 'isSafeToUnload',
                 'progress',
                 'refresh',
                 'setProperty',
                 'setResolution',
                 'setShader',
                 'startAsync',
                 'stopAsync',
                 'translateCamera',
                 'translateEnvironment',
                 'translateLightSource',
                 'translateMesh',
                 'translateShader',
                 'translateTransform'],
 'MPxShaderOverride': ['activateKey',
                       'addGeometryRequirement',
                       'addGeometryRequirements',
                       'addIndexingRequirement',
                       'addShaderSignature',
                       'boundingBoxExtraScale',
                       'className',
                       'draw',
                       'drawGeometry',
                       'endUpdate',
                       'handlesConsolidatedGeometry',
                       'handlesDraw',
                       'initialize',
                       'isTransparent',
                       'multiDrawNonTexturedShaderInstance',
                       'nonTexturedShaderInstance',
                       'overridesDrawState',
                       'overridesNonMaterialItems',
                       'rebuildAlways',
                       'requiresUnsharedGeometricStreams',
                       'setGeometryRequirements',
                       'shaderInstance',
                       'supportedDrawAPIs',
                       'supportsAdvancedTransparency',
                       'supportsMultiDraw',
                       'terminateKey',
                       'updateDG',
                       'updateDevice'],
 'MPxShadingNodeOverride': ['allowConnections',
                            'className',
                            'fragmentName',
                            'getCustomMappings',
                            'outputForConnection',
                            'supportedDrawAPIs',
                            'updateDG',
                            'updateShader',
                            'valueChangeRequiresFragmentRebuild'],
 'MPxSubSceneOverride': ['addInstanceTransform',
                         'addUIDrawables',
                         'areUIDrawablesDirty',
                         'className',
                         'enableUpdateForSelection',
                         'furtherUpdateRequired',
                         'getInstancedSelectionPath',
                         'getSelectionPath',
                         'hasUIDrawables',
                         'pointSnappingActive',
                         'removeAllInstances',
                         'removeExtraInstanceData',
                         'removeInstance',
                         'requiresUpdate',
                         'setAllowTransparentInstances',
                         'setExtraInstanceData',
                         'setGeometryForRenderItem',
                         'setInstanceTransformArray',
                         'supportedDrawAPIs',
                         'update',
                         'updateInstanceTransform',
                         'updateSelectionGranularity'],
 'MPxSurfaceShadingNodeOverride': ['bumpAttribute', 'className', 'primaryColorParameter', 'transparencyParameter'],
 'MPxVertexBufferGenerator': ['className', 'createVertexStream', 'getSourceIndexing', 'getSourceStreams'],
 'MPxVertexBufferMutator': ['className', 'modifyVertexStream'],
 'MPxViewportComputeItem': ['className',
                            'execute',
                            'hasExternalOwner',
                            'hasRequiredAction',
                            'kAccessConsolidation',
                            'kAccessVirtualDevice',
                            'kActionFinal',
                            'kAddVertexStream',
                            'kModifyBounds',
                            'kModifyConsolidation',
                            'kModifyMatrix',
                            'kModifyPrimitive',
                            'kModifyVertexBufferData',
                            'kModifyVertexBufferSize',
                            'requiredActions',
                            'setHasExternalOwner',
                            'setRequiredAction'],
 'MQuadRender': ['blendStateOverride',
                 'clearOperation',
                 'depthStencilStateOverride',
                 'rasterizerStateOverride',
                 'shader'],
 'MRasterizerState': ['className',
                      'desc',
                      'kCullBack',
                      'kCullFront',
                      'kCullNone',
                      'kFillSolid',
                      'kFillWireFrame',
                      'resourceHandle'],
 'MRasterizerStateDesc': ['className', 'setDefaults'],
 'MRenderCallback': ['addCallback',
                     'addRenderTileCallback',
                     'className',
                     'postProcessCallback',
                     'removeCallback',
                     'renderCallback',
                     'shadowCastCallback'],
 'MRenderData': ['screenToWorld', 'worldToScreen'],
 'MRenderItem': ['Create',
                 'Destroy',
                 'InternalObjectId',
                 'addViewportComputeItem',
                 'allowIsolateSelectCopy',
                 'associateWithIndexBuffer',
                 'availableShaderParameters',
                 'boundingBox',
                 'castsShadows',
                 'className',
                 'component',
                 'customData',
                 'depthPriority',
                 'drawMode',
                 'enable',
                 'excludedFromPostEffects',
                 'geometry',
                 'getCustomData',
                 'getDefaultMaterialHandling',
                 'getShader',
                 'getShaderBoolParameter',
                 'getShaderFloatArrayParameter',
                 'getShaderFloatParameter',
                 'getShaderIntParameter',
                 'isCompatibleWithMayaInstancer',
                 'isConsolidated',
                 'isEnabled',
                 'isIsolateSelectCopy',
                 'isMultiDraw',
                 'isShaderFromNode',
                 'isSourceIndexMappingValid',
                 'name',
                 'objectTypeExclusionFlag',
                 'receivesShadows',
                 'requiredVertexBuffers',
                 'selectionMask',
                 'setAllowIsolateSelectCopy',
                 'setBoundingBox',
                 'setCompatibleWithMayaInstancer',
                 'setCustomData',
                 'setDefaultMaterialHandling',
                 'setDrawMode',
                 'setExcludedFromPostEffects',
                 'setMatrix',
                 'setObjectTypeExclusionFlag',
                 'setPrimitive',
                 'setSelectionMask',
                 'setShader',
                 'setShaderFromNode',
                 'setShaderFromNode2',
                 'setShaderFromNodePython',
                 'setShaderFromNodePython2',
                 'setSourceIndexMapping',
                 'setSupportsAdvancedTransparency',
                 'setTreatAsTransparent',
                 'setWantConsolidation',
                 'setWantSubSceneConsolidation',
                 'shadingComponent',
                 'sourceDagPath',
                 'sourceIndexMapping',
                 'supportsAdvancedTransparency',
                 'viewportComputeItem',
                 'wantConsolidation',
                 'wantSubSceneConsolidation'],
 'MRenderItemList': ['append', 'className', 'clear', 'indexOf', 'itemAt', 'length', 'removeAt'],
 'MRenderOperation': ['enableSRGBWrite',
                      'getInputTarget',
                      'getInputTargetDescription',
                      'inputTargets',
                      'kClear',
                      'kHUDRender',
                      'kPresentTarget',
                      'kQuadRender',
                      'kSceneRender',
                      'kUserDefined',
                      'name',
                      'operationType',
                      'outputTargets',
                      'renameOutputTarget',
                      'targetOverrideList',
                      'viewportRectangleOverride',
                      'writableTargets'],
 'MRenderOperationList': ['append',
                          'className',
                          'clear',
                          'indexOf',
                          'insertAfter',
                          'insertBefore',
                          'length',
                          'remove',
                          'removeAt',
                          'replace',
                          'take',
                          'takeAt'],
 'MRenderOverride': ['cleanup',
                     'getFrameContext',
                     'name',
                     'nextRenderOperation',
                     'renderOperation',
                     'select',
                     'setup',
                     'startOperationIterator',
                     'supportedDrawAPIs',
                     'uiName'],
 'MRenderParameters': ['getParameter',
                       'isArrayParameter',
                       'kBoolean',
                       'kFloat',
                       'kFloat2',
                       'kFloat3',
                       'kFloat4',
                       'kFloat4x4Col',
                       'kFloat4x4Row',
                       'kInteger',
                       'kInvalid',
                       'kRenderTarget',
                       'kSampler',
                       'kString',
                       'kTexture1',
                       'kTexture2',
                       'kTexture3',
                       'kTextureCube',
                       'parameterList',
                       'parameterType',
                       'semantic',
                       'setArrayParameter',
                       'setParameter'],
 'MRenderPassDef': ['addDoubleParameter',
                    'addFloatParameter',
                    'addIntParameter',
                    'className',
                    'getAttributeType',
                    'getDescription',
                    'getGroup',
                    'getID',
                    'getImplementation',
                    'getName'],
 'MRenderPassRegistry': ['className', 'getRenderPassDefinition', 'registerRenderPassDefinition'],
 'MRenderProfile': ['addRenderer', 'hasRenderer', 'kMayaD3D', 'kMayaOpenGL', 'kMayaSoftware', 'numberOfRenderers'],
 'MRenderScriptCallback': ['execute', 'name'],
 'MRenderSetup': ['className', 'getEnabledSelectedNodeNames'],
 'MRenderShadowData': ['kDirectional', 'kInvalid', 'kPoint', 'kSpot', 'worldToZbuffer', 'zbufferToWorld'],
 'MRenderTarget': ['className', 'freeRawData', 'rawData', 'resourceHandle', 'targetDescription', 'updateDescription']}
VALUES = {'MBlendState': {'kAdd': 1,
                 'kAlphaChannel': 8,
                 'kBlendFactor': 14,
                 'kBlueChannel': 4,
                 'kBothInvSourceAlpha': 13,
                 'kBothSourceAlpha': 12,
                 'kDestinationAlpha': 7,
                 'kDestinationColor': 9,
                 'kGreenChannel': 2,
                 'kInvBlendFactor': 15,
                 'kInvDestinationAlpha': 8,
                 'kInvDestinationColor': 10,
                 'kInvSourceAlpha': 6,
                 'kInvSourceColor': 4,
                 'kMax': 5,
                 'kMaxTargets': 8,
                 'kMin': 4,
                 'kNoChannels': 0,
                 'kOne': 2,
                 'kRGBAChannels': 15,
                 'kRGBChannels': 7,
                 'kRedChannel': 1,
                 'kReverseSubtract': 3,
                 'kSourceAlpha': 5,
                 'kSourceAlphaSat': 11,
                 'kSourceColor': 3,
                 'kSubtract': 2,
                 'kZero': 1},
 'MClearOperation': {'kClearAll': -1, 'kClearColor': 1, 'kClearDepth': 2, 'kClearNone': 0, 'kClearStencil': 4},
 'MCommonRenderSettingsData': {'kFullPathImage': 1, 'kFullPathTmp': 2, 'kRelativePath': 0},
 'MDepthStencilState': {'kDecrementStencil': 8,
                        'kDecrementStencilSat': 5,
                        'kIncrementStencil': 7,
                        'kIncrementStencilSat': 4,
                        'kInvertStencil': 6,
                        'kKeepStencil': 1,
                        'kReplaceStencil': 3,
                        'kZeroStencil': 2},
 'MDrawContext': {'kDepthPeelingOpaqueDepthTexture': 1,
                  'kDepthPeelingTranspDepthTexture': 0,
                  'kFilteredIgnoreLightLimit': 1,
                  'kFilteredToLightLimit': 0,
                  'kIrradianceEnvironment': 2,
                  'kNumberOfInternalTextures': 4,
                  'kSpecularEnvironment': 3},
 'MFragmentManager': {'kDomainShader': 5,
                      'kGeometryShader': 2,
                      'kHullConstantShader': 4,
                      'kHullShader': 3,
                      'kPixelShader': 1,
                      'kVertexShader': 0},
 'MFrameContext': {'k2dViewport': 1,
                   'k3dViewport': 0,
                   'kAmbientLight': 1,
                   'kAmbientOcclusion': 0,
                   'kAntiAliasing': 4,
                   'kBackfaceCulling': 2048,
                   'kBoundingBox': 4,
                   'kCustomLights': 5,
                   'kDefaultMaterial': 16,
                   'kDepthOfField': 3,
                   'kDepthPeeling': 3,
                   'kFlatShaded': 256,
                   'kFogExp': 1,
                   'kFogExp2': 2,
                   'kFogLinear': 0,
                   'kGammaCorrection': 2,
                   'kGouraudShaded': 1,
                   'kImage': 2,
                   'kLightDefault': 2,
                   'kMotionBlur': 1,
                   'kNoLighting': 0,
                   'kObjectSorting': 1,
                   'kProjectionInverseMtx': 10,
                   'kProjectionMtx': 8,
                   'kProjectionTranposeMtx': 9,
                   'kProjectionTranspInverseMtx': 11,
                   'kSceneLights': 4,
                   'kSelectedLights': 3,
                   'kShadeActiveOnly': 512,
                   'kSmoothWireframe': 4096,
                   'kTextured': 8,
                   'kTwoSidedLighting': 128,
                   'kUnsorted': 0,
                   'kViewColorTransformEnabled': 2,
                   'kViewDirection': 1,
                   'kViewFarClipValue': 6,
                   'kViewInverseMtx': 6,
                   'kViewMtx': 4,
                   'kViewNearClipValue': 5,
                   'kViewPosition': 0,
                   'kViewProjInverseMtx': 14,
                   'kViewProjMtx': 12,
                   'kViewProjTranposeMtx': 13,
                   'kViewProjTranspInverseMtx': 15,
                   'kViewRight': 3,
                   'kViewTranspInverseMtx': 7,
                   'kViewTransposeMtx': 5,
                   'kViewUnnormalizedFarClipValue': 8,
                   'kViewUnnormlizedNearClipValue': 7,
                   'kViewUp': 2,
                   'kViewportPixelSize': 4,
                   'kWeightedAverage': 2,
                   'kWireFrame': 2,
                   'kWireFrameOnShadedNone': 2,
                   'kWireFrameOnShadedReduced': 1,
                   'kWireframeOnShadedFull': 0,
                   'kWorldInverseMtx': 2,
                   'kWorldMtx': 0,
                   'kWorldTranspInverseMtx': 3,
                   'kWorldTransposeMtx': 1,
                   'kWorldViewInverseMtx': 18,
                   'kWorldViewMtx': 16,
                   'kWorldViewProjInverseMtx': 22,
                   'kWorldViewProjMtx': 20,
                   'kWorldViewProjTranspInverseMtx': 23,
                   'kWorldViewProjTransposeMtx': 21,
                   'kWorldViewTranspInverseMtx': 19,
                   'kWorldViewTransposeMtx': 17,
                   'kXray': 64,
                   'kXrayActiveComponents': 1024,
                   'kXrayJoint': 32},
 'MGLFunctionTable': {'kMGL_Version11': 0,
                      'kMGL_Version12': 1,
                      'kMGL_Version121': 2,
                      'kMGL_Version13': 3,
                      'kMGL_Version14': 4,
                      'kMGL_Version15': 5,
                      'kMGL_Version20': 6},
 'MGeometry': {'kAdjacentLineStrip': 9,
               'kAdjacentLines': 8,
               'kAdjacentTriangleStrip': 7,
               'kAdjacentTriangles': 6,
               'kAll': 15,
               'kBitangent': 6,
               'kBoundingBox': 8,
               'kChar': 3,
               'kColor': 4,
               'kDouble': 2,
               'kFloat': 1,
               'kInt16': 5,
               'kInt32': 7,
               'kInvalidPrimitive': 0,
               'kInvalidSemantic': 0,
               'kInvalidType': 0,
               'kLineStrip': 3,
               'kLines': 2,
               'kNormal': 2,
               'kPatch': 10,
               'kPoints': 1,
               'kPosition': 1,
               'kSelectionHighlighting': 32,
               'kSelectionOnly': 16,
               'kShaded': 2,
               'kTangent': 5,
               'kTangentWithSign': 7,
               'kTexture': 3,
               'kTextured': 4,
               'kTriangleStrip': 5,
               'kTriangles': 4,
               'kUnsignedChar': 4,
               'kUnsignedInt16': 6,
               'kUnsignedInt32': 8,
               'kWireframe': 1},
 'MGeometryData': {'kAPISupported': 6,
                   'kBiNormal': 8,
                   'kChar': 2,
                   'kColor': 4,
                   'kColorMask': 11,
                   'kDouble': 1,
                   'kFloat': 0,
                   'kFour': 4,
                   'kInt16': 4,
                   'kInt32': 6,
                   'kInvalidDataType': 0,
                   'kInvalidElementSize': 0,
                   'kInvalidElementType': -1,
                   'kMaxDataTypeIndex': 13,
                   'kNormal': 2,
                   'kOne': 1,
                   'kPosition': 1,
                   'kPrimitiveCenter': 10,
                   'kTangent': 7,
                   'kTexCoord': 3,
                   'kThree': 3,
                   'kTwo': 2,
                   'kUnsignedChar': 3,
                   'kUnsignedInt16': 5,
                   'kUnsignedInt32': 7,
                   'kUserData': 12,
                   'kVelocity': 9,
                   'kWeight': 5},
 'MGeometryList': {'kAll': -1,
                   'kCullCCW': 2,
                   'kCullCW': 1,
                   'kCullNone': 0,
                   'kCulling': 4,
                   'kFixedFunctionLighting': 2,
                   'kMatrices': 1,
                   'kNone': 0},
 'MGeometryManager': {'kDefaultCube': 2, 'kDefaultPlane': 1, 'kDefaultSphere': 0},
 'MGeometryPrimitive': {'kInvalidIndexType': 0,
                        'kLineLoop': 4,
                        'kLineStrip': 3,
                        'kLines': 2,
                        'kMaxDrawPrimitiveTypeIndex': 11,
                        'kPoints': 1,
                        'kPolygon': 10,
                        'kQuadStrip': 9,
                        'kQuads': 8,
                        'kTriangleFan': 7,
                        'kTriangleStrip': 6,
                        'kTriangles': 5},
 'MGeometryUtilities': {'kDefaultCube': 2, 'kDefaultPlane': 1, 'kDefaultSphere': 0},
 'MHardwareRenderer': {'kDefaultCube': 2,
                       'kDefaultPlane': 1,
                       'kDefaultSphere': 0,
                       'kDepth_Float32': 2,
                       'kFailure': 1,
                       'kItemExists': 2,
                       'kItemNotFound': 3,
                       'kLocationNotFound': 4,
                       'kPostExposure': 2,
                       'kPostRendering': 3,
                       'kPreExposure': 1,
                       'kPreRendering': 0,
                       'kRGBA_Fix8': 0,
                       'kRGBA_Float16': 1,
                       'kSuccess': 0},
 'MLightParameterInformation': {'kBoolean': 1,
                                'kColor': 5,
                                'kCosConeAngle': 10,
                                'kDecayRate': 8,
                                'kDepthRange': 21,
                                'kDropoff': 9,
                                'kEmitsDiffuse': 6,
                                'kEmitsSpecular': 7,
                                'kFloat': 3,
                                'kFloat2': 4,
                                'kFloat3': 5,
                                'kFloat4': 6,
                                'kFloat4x4Col': 8,
                                'kFloat4x4Row': 7,
                                'kGlobalShadowOn': 18,
                                'kInteger': 2,
                                'kIntensity': 4,
                                'kInvalid': 0,
                                'kLightEnabled': 1,
                                'kNoSemantic': 0,
                                'kSampler': 10,
                                'kShadowBias': 14,
                                'kShadowColor': 17,
                                'kShadowDirty': 20,
                                'kShadowMap': 12,
                                'kShadowMapSize': 15,
                                'kShadowOn': 19,
                                'kShadowSamp': 13,
                                'kShadowViewProj': 16,
                                'kStartShadowParameters': 11,
                                'kTexture2': 9,
                                'kTextureCube': 11,
                                'kWorldDirection': 3,
                                'kWorldPosition': 2},
 'MPresentTarget': {'kCenterBuffer': 0, 'kLeftBuffer': 1, 'kRightBuffer': 2},
 'MPxRenderPassImpl': {'kBit': 2048,
                       'kColorSemantic': 1,
                       'kDepthSemantic': 4,
                       'kDirectionVectorSemantic': 3,
                       'kFloat16': 256,
                       'kFloat32': 512,
                       'kFloat64': 1024,
                       'kInt16': 32,
                       'kInt32': 64,
                       'kInt64': 128,
                       'kInt8': 16,
                       'kInvalidSemantic': 0,
                       'kLabelSemantic': 5,
                       'kMaskSemantic': 6,
                       'kOther': 4096,
                       'kOtherSemantic': 7,
                       'kUInt16': 2,
                       'kUInt32': 4,
                       'kUInt64': 8,
                       'kUInt8': 1,
                       'kVectorSemantic': 2},
 'MPxViewportComputeItem': {'kAccessConsolidation': 2,
                            'kAccessVirtualDevice': 1,
                            'kActionFinal': 512,
                            'kAddVertexStream': 64,
                            'kModifyBounds': 32,
                            'kModifyConsolidation': 16,
                            'kModifyMatrix': 8,
                            'kModifyPrimitive': 256,
                            'kModifyVertexBufferData': 128,
                            'kModifyVertexBufferSize': 4},
 'MRasterizerState': {'kCullBack': 3, 'kCullFront': 2, 'kCullNone': 1, 'kFillSolid': 3, 'kFillWireFrame': 2},
 'MRenderOperation': {'kClear': 0,
                      'kHUDRender': 4,
                      'kPresentTarget': 5,
                      'kQuadRender': 2,
                      'kSceneRender': 1,
                      'kUserDefined': 3},
 'MRenderParameters': {'kBoolean': 1,
                       'kFloat': 3,
                       'kFloat2': 4,
                       'kFloat3': 5,
                       'kFloat4': 6,
                       'kFloat4x4Col': 8,
                       'kFloat4x4Row': 7,
                       'kInteger': 2,
                       'kInvalid': 0,
                       'kRenderTarget': 14,
                       'kSampler': 13,
                       'kString': 15,
                       'kTexture1': 9,
                       'kTexture2': 10,
                       'kTexture3': 11,
                       'kTextureCube': 12},
 'MRenderProfile': {'kMayaD3D': 2, 'kMayaOpenGL': 1, 'kMayaSoftware': 0},
 'MRenderShadowData': {'kDirectional': 2, 'kInvalid': 0, 'kPoint': 1, 'kSpot': 3}}

import maya.OpenMayaRender as omr

missing = []
wrong = []
for name, names in EXPECTED.items():
    cls = getattr(omr, name)
    for member in names:
        if not hasattr(cls, member):
            missing.append(name + "." + member)
for name, values in VALUES.items():
    cls = getattr(omr, name)
    for member, expected in values.items():
        try:
            got = getattr(cls, member)
        except Exception:
            wrong.append(name + "." + member + " missing")
            continue
        if isinstance(got, (int, float, bool)) and float(got) != float(expected):
            wrong.append(name + "." + member + "=" + str(got) + " want " + str(expected))
bad_base = [name for name in EXPECTED if any(base.__module__.startswith("aztek.api") for base in getattr(omr, name).__mro__)]
print("MEMBERS %d %d" % (len(missing), len(wrong)))
print("MISSING " + ",".join(missing[:40]))
print("WRONG " + ",".join(wrong[:40]))
print("BASE " + ",".join(bad_base))
"#,
        &["MEMBERS 0 0", "MISSING ", "WRONG ", "BASE "],
    );
}

#[test]
fn rewrite_phase3_c1_behavior() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaRender as omr

checks = []


def ck(name, cond):
    checks.append((name, bool(cond)))


# 1
m = omr.MAttributeParameterMapping("p", "a", True, False)
ck("MAttributeParameterMapping", str(m.parameterName()) == "p" and str(m.resolvedParameterName()) == "p"
   and str(m.attributeName()) == "a" and m.allowConnection() and not m.allowRename())
# 2
ml = omr.MAttributeParameterMappingList()
ml.append(m)
ck("MAttributeParameterMappingList", ml.length() == 1 and ml.findByParameterName("p") is m
   and ml.findByAttributeName("a") is m and ml.getMapping(0) is m)
ml.clear()
ck("MAttributeParameterMappingList.clear", ml.length() == 0)
# 3
bsd = omr.MBlendStateDesc()
bs = omr.MBlendState(bsd)
ck("MBlendState", bs.desc() is bsd and bs.resourceHandle() is None and omr.MBlendState.kMaxTargets == 8
   and omr.MBlendState.kRGBAChannels == 0xF)
# 4
bsd.setDefaults()
ck("MBlendStateDesc", len(bsd.targetBlends) == 8 and not bsd.targetBlends[0].blendEnable
   and bsd.multiSampleMask == 0xFFFFFFFF)
# 5
clear = omr.MClearOperation("clear")
clear.setMask(3)
clear.setClearColor([0.1, 0.2, 0.3, 1.0])
clear.setClearDepth(0.5)
ck("MClearOperation", clear.mask() == 3 and abs(clear.clearColor()[0] - 0.1) < 1e-6
   and abs(clear.clearDepth() - 0.5) < 1e-6 and clear.operationType() == omr.MRenderOperation.kClear)
# 6
ck("MColorManagementNodes", not omr.MColorManagementNodes.isColorManageable(om.MObject())
   and not omr.MColorManagementNodes.isColorManaged(om.MObject()))
# 7
text = om.MString()
omr.MColorManagementUtilities.getColorTransformCacheIdForOutputTransform(text)
ck("MColorManagementUtilities", str(text) != "" and omr.MColorManagementUtilities.isColorManagementAvailable())
# 8
key = object()
cb = omr.MColorPickerCallback(key)
ck("MColorPickerCallback", cb.getKey() is key and isinstance(cb.getColor(None, None, False), om.MColor))
# 9
widget = object()
omr.MColorPickerUtilities.doRegisterToColorPicking(widget, cb)
registered = omr.MColorPickerUtilities.isRegisteredToColorPicking(widget)
omr.MColorPickerUtilities.unregisterFromColorPicking(widget)
ck("MColorPickerUtilities", registered and not omr.MColorPickerUtilities.isRegisteredToColorPicking(widget))
# 10
settings = omr.MCommonRenderSettingsData()
settings.namePattern = om.MString("<Scene>_<Camera>.<Extension>")
settings.framePadding = 4
settings.frameStart = om.MTime(1.0)
settings.frameEnd = om.MTime(10.0)
image = settings.getImageName(omr.MCommonRenderSettingsData.kRelativePath, 3.0, "scene", "camera", "iff",
                              om.MObject())
ck("MCommonRenderSettingsData", "scene_camera" in str(image) and settings.isAnimated()
   and settings.shouldRenderFrameAtTime(0, 3.0, "s", "c", "iff", om.MObject()))
# 11
indexing = omr.MComponentDataIndexing(om.MUintArray([2, 4]), 3)
indexing.setComponentType(4)
ck("MComponentDataIndexing", list(indexing.indices()) == [2, 4] and indexing.componentType() == 4)
# 12
indexings = omr.MComponentDataIndexingList()
indexings.append(indexing)
ck("MComponentDataIndexingList", indexings.length() == 1 and indexings[0] is indexing)
indexings.removeAt(0)
ck("MComponentDataIndexingList.remove", indexings.length() == 0)
# 13
d3d = omr.MD3D9Renderer.theRenderer()
width = [0]
height = [0]
d3d.makeSwatchContextCurrent(width, height)
d3d.setBackgroundColor(om.MColor(0.0, 0.0, 0.0, 1.0))
ck("MD3D9Renderer", width[0] == 0 and height[0] == 0 and omr.MD3D9Renderer.theRenderer() is d3d)
# 14
dsd = omr.MDepthStencilStateDesc()
dss = omr.MDepthStencilState(dsd)
ck("MDepthStencilState", dss.desc() is dsd and omr.MDepthStencilState.kKeepStencil == 1)
# 15
dsd.setDefaults()
ck("MDepthStencilStateDesc", dsd.depthEnable and dsd.depthFunc == 2 and dsd.frontFace.stencilFunc == 8)
# 16
dc = omr.MDrawContext()
dc._viewport = (1, 2, 300, 200)
dc._frame_stamp = 9
ox = [0]
oy = [0]
ww = [0]
hh = [0]
dc.getViewportDimensions(ox, oy, ww, hh)
ck("MDrawContext", ox[0] == 1 and ww[0] == 300 and dc.getFrameStamp() == 9 and dc.numberOfActiveLights() == 0)
# 17
procedure = omr.MDrawProcedureBase("proc")
procedure.setEnabled(False)
ck("MDrawProcedureBase", str(procedure.name()) == "proc" and not procedure.enabled())
# 18
omr.MDrawRegistry.registerDrawOverrideCreator("classification", "id", None)
omr.MDrawRegistry.deregisterDrawOverrideCreator("classification", "id")
omr.MDrawRegistry.setCallableInfo("info")
ck("MDrawRegistry", omr.MDrawRegistry.getCallableInfo() == "info")
# 19
source = omr.MFnImageSource()
ck("MFnImageSource", str(source.getImageName(0, 1.0, "scene", om.MObject(), om.MObject())) != "")
# 20
ck("MFnRenderLayer", omr.MFnRenderLayer.currentLayer() is not None
   and omr.MFnRenderLayer.findLayerByName("defaultRenderLayer") is not None)
# 21
pass_fn = omr.MFnRenderPass()
ck("MFnRenderPass", str(pass_fn.passID()) == "" and pass_fn.frameBufferChannels() == 4)
# 22
fragments = omr.MFragmentManager()
name = fragments.addShadeFragmentFromBuffer("<fragment/>", False)
ck("MFragmentManager", fragments.hasFragment(name) and fragments.removeFragment(name)
   and not fragments.hasFragment(name))
# 23
frame = omr.MFrameContext()
matrix_type = omr.MFrameContext.semanticToMatrixType("world")
tuple_type = omr.MFrameContext.semanticToTupleType("viewDirection")
ck("MFrameContext", matrix_type == omr.MFrameContext.kWorldMtx
   and tuple_type == omr.MFrameContext.kViewDirection and frame.kExcludeAll == ~0)
# 24
gl = omr.MGLFunctionTable()
ck("MGLFunctionTable", gl.maxTextureSize() > 0 and omr.MGLFunctionTable.kMGL_Version20 == 6)
# 25
geometry = omr.MGeometry()
vertex = geometry.createVertexBuffer(object())
index = geometry.createIndexBuffer(omr.MGeometry.kUnsignedInt32)
ck("MGeometry", geometry.vertexBufferCount() == 1 and geometry.indexBufferCount() == 1
   and geometry.deleteVertexBuffer(0) and geometry.deleteIndexBuffer(0))
# 26
data = omr.MGeometryData("points", omr.MGeometryData.kPosition, omr.MGeometryData.kFloat,
                         omr.MGeometryData.kThree, 12, [0.0] * 36)
ck("MGeometryData", data.objectName() == "points" and data.dataType() == omr.MGeometryData.kPosition
   and data.elementTypeSize() == 4 and data.elementCount() == 12 and data.uniqueID() > 0)
# 27
ck("MGeometryExtractor", omr.MGeometryExtractor.minimumBufferSize(2, omr.MGeometry.kTriangles) == 6)
# 28
mapping = omr.MGeometryIndexMapping()
mapping.updateSource(0, 1, 2, 3, 4)
ck("MGeometryIndexMapping", mapping.geometryCount() == 0 and mapping.indexStart(0) == 0)
# 29
legacy = omr.MGeometryLegacy()
ck("MGeometryLegacy", legacy.primitiveArrayCount() == 0
   and legacy.position().dataType() == omr.MGeometryData.kPosition)
# 30
geometry_list = omr.MGeometryList(None, 1)
geometry_list.addLast(om.MDagPath())
ck("MGeometryList", geometry_list.length() == 1 and not geometry_list.isDone())
geometry_list.next()
ck("MGeometryList.next", geometry_list.isDone())
# 31
requirements = omr.MGeometryRequirementsLegacy()
default_geometry = omr.MGeometryManager.getGeometry(om.MDagPath(), requirements)
reference = omr.MGeometryManager.referenceDefaultGeometry(omr.MGeometryManager.kDefaultSphere, requirements)
omr.MGeometryManager.dereferenceDefaultGeometry(reference)
ck("MGeometryManager", isinstance(default_geometry, omr.MGeometryLegacy))
# 32
primitive = omr.MGeometryPrimitive()
ck("MGeometryPrimitive", primitive.drawPrimitiveType() == omr.MGeometryPrimitive.kTriangles
   and primitive.uniqueID() > 0)
# 33
reqs = omr.MGeometryRequirements()
reqs.addVertexRequirement(object())
reqs.addIndexingRequirement(omr.MIndexBufferDescriptor())
ck("MGeometryRequirements", reqs.vertexRequirements().length() == 1 and reqs.indexingRequirements().length() == 1)
# 34
legacy_reqs = omr.MGeometryRequirementsLegacy()
legacy_reqs.addPosition(3)
legacy_reqs.addTexCoord("map1")
legacy_reqs.addColor("colorSet1")
ck("MGeometryRequirementsLegacy", legacy_reqs.position == 3 and legacy_reqs.texCoords == ["map1"]
   and legacy_reqs.colors == ["colorSet1"])
# 35
ref_geometry = omr.MGeometryUtilities.acquireReferenceGeometry(0, reqs)
omr.MGeometryUtilities.releaseReferenceGeometry(ref_geometry)
ck("MGeometryUtilities", isinstance(ref_geometry, omr.MGeometry))
# 36
hud = omr.MHUDRender()
ck("MHUDRender", str(hud.name()) == "HUD" and hud.hasUIDrawables()
   and hud.operationType() == omr.MRenderOperation.kHUDRender)
# 37
hardware = omr.MHardwareRenderer.theRenderer()
proc = omr.MDrawProcedureBase("draw")
added = hardware.addDrawProcedure("OpenGL", proc, omr.MHardwareRenderer.kPreRendering)
count = [0]
hardware.getDrawProcedureCount("OpenGL", omr.MHardwareRenderer.kPreRendering, count)
found = hardware.findDrawProcedure("OpenGL", omr.MHardwareRenderer.kPreRendering, "draw")
removed = hardware.removeDrawProcedure("OpenGL", proc, omr.MHardwareRenderer.kPreRendering)
ck("MHardwareRenderer", added == 0 and count[0] == 1 and found is proc and removed == 0)
# 38
texture = [0]
omr.MHwTextureManager.registerTextureFile("C:/tex/a.png", texture)
file_name = om.MString()
omr.MHwTextureManager.textureFile(texture[0], file_name)
ck("MHwTextureManager", str(file_name) == "C:/tex/a.png")
# 39
hwr = omr.MHwrCallback()
omr.MHwrCallback.addCallback(hwr, 1)
omr.MHwrCallback.removeCallback(hwr)
ck("MHwrCallback", hwr.deviceNew() is None and hwr.deviceLost() is None)
# 40
ibuf = omr.MIndexBuffer(omr.MGeometry.kUnsignedInt32)
memory = ibuf.acquire(8, False)
memory[0:4] = b"\x01\x02\x03\x04"
ibuf.commit(memory)
ck("MIndexBuffer", ibuf.size() == 8 and ibuf.dataType() == omr.MGeometry.kUnsignedInt32)
# 41
descriptor = omr.MIndexBufferDescriptor(4, "idx", omr.MGeometry.kTriangles, 3)
descriptor.setPrimitiveStride(6)
ck("MIndexBufferDescriptor", str(descriptor.name()) == "idx" and descriptor.indexType() == 4
   and descriptor.primitiveStride() == 6)
# 42
descriptors = omr.MIndexBufferDescriptorList()
descriptors.append(descriptor)
ck("MIndexBufferDescriptorList", descriptors.length() == 1 and descriptors.removeAt(0))
# 43
hit = omr.MIntersection(2, 5, 0.25, 0.75, 0.5, om.MFloatPoint(1.0, 2.0, 3.0), 7)
a = [0.0]
b = [0.0]
hit.barycentricCoordinates(a, b)
ck("MIntersection", hit.index() == 5 and abs(a[0] - 0.25) < 1e-9 and abs(b[0] - 0.75) < 1e-9
   and hit.instanceID() == 7)
# 44
links = omr.MLightLinks()
lights = om.MDagPathArray()
links.getLinkedLights(om.MDagPath(), om.MObject(), lights)
ck("MLightLinks", lights.length() == 0 and links.parseLinks() is None)
# 45
light_info = omr.MLightParameterInformation(params={"intensity": 2.5, "color": [1.0, 0.5, 0.25]})
names = om.MStringArray()
light_info.parameterList(names)
ck("MLightParameterInformation", names.length() == 2 and light_info.parameterType("intensity") == 3
   and light_info.arrayParameterCount("color") == 3)
# 46
pass_context = omr.MPassContext("id", ["Color"])
ck("MPassContext", str(pass_context.passIdentifier()) == "id" and pass_context.passSemantics().length() == 1
   and str(omr.MPassContext.kColorPassSemantic) == "Color")
# 47
present = omr.MPresentTarget("present")
present.setPresentDepth(True)
present.setTargetBackBuffer(omr.MPresentTarget.kRightBuffer)
ck("MPresentTarget", present.presentDepth() and present.targetBackBuffer() == omr.MPresentTarget.kRightBuffer
   and present.enableSRGBWrite())
# 48
converter = omr.MPxComponentConverter()
converter.initialize(None)
converter.addIntersection(hit)
ck("MPxComponentConverter", converter.component() is not None)
# 49
draw_override = omr.MPxDrawOverride(om.MObject(), lambda context, data: None)
ck("MPxDrawOverride", not draw_override.isBounded(om.MDagPath(), om.MDagPath())
   and not draw_override.isTransparent() and draw_override.transform(om.MDagPath(), om.MDagPath()) is not None)
# 50
geometry_override = omr.MPxGeometryOverride(om.MObject())
geometry_override.updateDG()
ck("MPxGeometryOverride", not geometry_override.requiresGeometryUpdate()
   and geometry_override.getFrameContext() is None)
# 51
image_override = omr.MPxImagePlaneOverride(om.MObject())
ck("MPxImagePlaneOverride", isinstance(image_override.getFileName(False), om.MString))
# 52
mutator = omr.MPxIndexBufferMutator()
stride = [0]
ck("MPxIndexBufferMutator", mutator.mutateIndexing(None, None, ibuf, stride) == omr.MGeometry.kInvalidPrimitive)
# 53
generator = omr.MPxPrimitiveGenerator()
ck("MPxPrimitiveGenerator", generator.computeIndexCount(None, None) == 0
   and generator.generateIndexing(None, None, None, None, ibuf, stride) == omr.MGeometry.kInvalidPrimitive)
# 54
pass_impl = omr.MPxRenderPassImpl()
ck("MPxRenderPassImpl", pass_impl.getDefaultType() == omr.MPxRenderPassImpl.kFloat32
   and pass_impl.frameBufferSemantic() == omr.MPxRenderPassImpl.kColorSemantic)
# 55
renderer = omr.MPxRenderer()
renderer.setResolution(128, 64)
started = renderer.startAsync(None)
running = renderer.isRunningAsync()
renderer.stopAsync()
ck("MPxRenderer", started is None and running and not renderer.isRunningAsync())
# 56
shader_override = omr.MPxShaderOverride(om.MObject())
ck("MPxShaderOverride", str(shader_override.initialize()) == ""
   and not shader_override.draw(None, omr.MRenderItemList()) and not shader_override.isTransparent())
# 57
shading_override = omr.MPxShadingNodeOverride(om.MObject())
ck("MPxShadingNodeOverride", str(shading_override.fragmentName()) == ""
   and not shading_override.allowConnections())
# 58
subscene = omr.MPxSubSceneOverride(om.MObject())
item = omr.MRenderItem("item", 0, omr.MGeometry.kTriangles)
instance = subscene.addInstanceTransform(item, om.MMatrix())
subscene.removeInstance(item, instance)
ck("MPxSubSceneOverride", instance == 0 and not subscene.requiresUpdate(None, None))
# 59
surface_override = omr.MPxSurfaceShadingNodeOverride(om.MObject())
ck("MPxSurfaceShadingNodeOverride", str(surface_override.primaryColorParameter()) == ""
   and str(surface_override.bumpAttribute()) == "")
# 60
vertex_generator = omr.MPxVertexBufferGenerator()
ck("MPxVertexBufferGenerator", not vertex_generator.getSourceIndexing(None, None)
   and not vertex_generator.getSourceStreams(None, None))
# 61
vertex_mutator = omr.MPxVertexBufferMutator()
ck("MPxVertexBufferMutator", vertex_mutator.modifyVertexStream(None, None, None) is None)
# 62
compute_item = omr.MPxViewportComputeItem(False)
compute_item.setRequiredAction(omr.MPxViewportComputeItem.kModifyMatrix, True)
ck("MPxViewportComputeItem", compute_item.hasRequiredAction(omr.MPxViewportComputeItem.kModifyMatrix)
   and compute_item.requiredActions() != 0)
# 63
quad = omr.MQuadRender("quad")
ck("MQuadRender", str(quad.name()) == "quad" and quad.clearOperation() is not None
   and quad.shader() is None)
# 64
raster_desc = omr.MRasterizerStateDesc()
raster = omr.MRasterizerState(raster_desc)
ck("MRasterizerState", raster.desc() is raster_desc and omr.MRasterizerState.kFillSolid == 3)
# 65
raster_desc.setDefaults()
ck("MRasterizerStateDesc", raster_desc.fillMode == 3 and raster_desc.cullMode == 3 and raster_desc.depthClipEnable)
# 66
render_callback = omr.MRenderCallback()
omr.MRenderCallback.addCallback(render_callback, 2)
omr.MRenderCallback.removeCallback(render_callback)
ck("MRenderCallback", not render_callback.renderCallback(None)
   and not render_callback.postProcessCallback(None))
# 67
render_data = omr.MRenderData()
render_data.worldToEyeMatrix = om.MFloatMatrix()
world = om.MFloatPoint(1.0, 2.0, 3.0)
screen = om.MFloatPoint()
render_data.worldToScreen(world, screen)
ck("MRenderData", abs(screen.x - 1.0) < 1e-6 and abs(screen.y - 2.0) < 1e-6)
# 68
render_item = omr.MRenderItem.Create("renderItem", omr.MRenderItem.MaterialSceneItem, omr.MGeometry.kTriangles)
render_item.setMatrix(om.MMatrix())
render_item.setDrawMode(omr.MGeometry.kShaded)
render_item.enable(False)
ck("MRenderItem", str(render_item.name()) == "renderItem" and not render_item.isEnabled()
   and render_item.drawMode() == omr.MGeometry.kShaded)
# 69
item_list = omr.MRenderItemList()
item_list.append(render_item)
ck("MRenderItemList", item_list.length() == 1 and item_list.indexOf("renderItem") == 0
   and item_list.itemAt(0) is render_item)
# 70
operation = omr.MRenderOperation("op", omr.MRenderOperation.kSceneRender)
ck("MRenderOperation", str(operation.name()) == "op"
   and operation.operationType() == omr.MRenderOperation.kSceneRender)
# 71
operation_list = omr.MRenderOperationList()
operation_list.append(operation)
operation_list.append(quad)
ck("MRenderOperationList", operation_list.indexOf("op") == 0
   and operation_list.insertAfter("op", present) and operation_list.length() == 3)
# 72
override = omr.MRenderOverride("override")
override._operations = [operation, quad]
started_iter = override.startOperationIterator()
has_next = override.nextRenderOperation()
first = override.renderOperation()
ck("MRenderOverride", started_iter and has_next and first is operation and str(override.uiName()) == "override")
# 73
parameters = omr.MRenderParameters()
parameters.setParameter("flag", True)
parameters.setParameter("count", 4)
parameters.setParameter("scale", 2.5)
parameters.setParameter("name", "value")
flag = [False]
parameters.getParameter("flag", flag)
ck("MRenderParameters", flag[0] and parameters.parameterType("count") == omr.MRenderParameters.kInteger
   and parameters.parameterType("name") == omr.MRenderParameters.kString)
# 74
pass_def = omr.MRenderPassDef("passID", "Pass", "Group", "Description")
pass_def.addFloatParameter("exposure", "exp", "Exposure", 0.0, 10.0, 1.0)
ck("MRenderPassDef", str(pass_def.getID()) == "passID" and str(pass_def.getAttributeType("exposure")) == "float")
# 75
registered = omr.MRenderPassRegistry.registerRenderPassDefinition("regPass", "Reg", "Group", "Desc")
looked_up = omr.MRenderPassRegistry.getRenderPassDefinition("regPass")
ck("MRenderPassRegistry", registered is not None and looked_up is registered and str(looked_up.getName()) == "Reg")
# 76
profile = omr.MRenderProfile()
profile.addRenderer(omr.MRenderProfile.kMayaOpenGL)
profile.addRenderer("Custom", 1.5)
ck("MRenderProfile", profile.numberOfRenderers() == 2 and profile.hasRenderer(omr.MRenderProfile.kMayaOpenGL)
   and profile.hasRenderer("Custom", 1.5))
# 77
script_callback = omr.MRenderScriptCallback()
ck("MRenderScriptCallback", str(script_callback.name()) == ""
   and not script_callback.execute(None, "", "", ""))
# 78
enabled_names = omr.MRenderSetup.getEnabledSelectedNodeNames("defaultRenderLayer")
ck("MRenderSetup", isinstance(enabled_names, om.MStringArray))
# 79
shadow = omr.MRenderShadowData()
shadow.projectionMatrix = om.MFloatMatrix()
shadow_out = om.MFloatPoint()
shadow.worldToZbuffer(om.MFloatPoint(1.0, 2.0, 3.0), shadow_out)
ck("MRenderShadowData", abs(shadow_out.x - 1.0) < 1e-6 and shadow.lightType == omr.MRenderShadowData.kInvalid)
# 80
target = omr.MRenderTarget()
target.updateDescription(None)
row_pitch = [0]
slice_pitch = [0]
target.rawData(row_pitch, slice_pitch)
ck("MRenderTarget", target.resourceHandle() is None and row_pitch[0] == 0
   and omr.MRenderTarget.freeRawData(None) is None)

failed = [name for name, ok in checks if not ok]
print("BEHAVIOR %d/%d" % (len(checks) - len(failed), len(checks)))
print("FAILED " + ",".join(failed))

"#,
        &["BEHAVIOR 83/83", "FAILED "],
    );
}
