//! Materials into Harold's: the standard surface as it is, and every older material a scene can hold translated to it,
//! with a warning naming what isn't honoured. The scene keeps the original nodes; this only reads them.

use std::collections::HashMap;

use aztek_render::shader::{AttributeKind, BakeAttribute, HairInputs, Input, Material, Node, NormalMod, NormalSpace, Out, Standard};
use glam::Vec3;

use super::network::{get_b, get_f, get_v, NetBuilder};
use crate::harold_nodes::STANDARD;
use crate::plug::NodeId;

pub struct MatBuilder<'a, 'b> {
    pub nb: &'b mut NetBuilder<'a>,
    pub materials: &'b mut Vec<Material>,
    pub names: &'b mut Vec<String>,
    pub attributes: &'b mut Vec<Vec<BakeAttribute>>,
    pub built: HashMap<NodeId, u32>,
}

fn reverse(nb: &mut NetBuilder, i: Input) -> Input {
    match i {
        Input::Const(v) => Input::Const(Vec3::ONE - v),
        _ => Input::Link(nb.net.add(Node::Reverse(i)), Out::Rgb),
    }
}

fn mean(_nb: &mut NetBuilder, i: Input) -> Input {
    match i {
        Input::Const(v) => Input::c((v.x + v.y + v.z) / 3.0),
        Input::Link(n, Out::Rgb) => Input::Link(n, Out::Mean),
        other => other,
    }
}

fn scale(nb: &mut NetBuilder, i: Input, k: f32) -> Input {
    match i {
        Input::Const(v) => Input::Const(v * k),
        _ => Input::Link(nb.net.add(Node::MultiplyDivide { op: aztek_render::shader::MathOp::Multiply, a: i, b: Input::c(k) }), Out::Rgb),
    }
}

/// The standard surface's specular roughness for a highlight of the lambert family, from the attributes `num` reads
/// (name, default). Harold renders with it and the Realtime viewport draws with it, so both show the same highlight.
pub(crate) fn legacy_roughness(ty: &str, num: &mut dyn FnMut(&str, f64) -> f32) -> f32 {
    let rough = match ty {
        "phong" => {
            // Exponent n to GGX alpha: alpha^2 = 2 / (n + 2); roughness = sqrt(alpha).
            let n = num("cosinePower", 20.0).max(1.0);
            (2.0 / (n + 2.0)).sqrt().sqrt()
        }
        "phongE" => num("roughness", 0.5) * 0.8,
        "anisotropic" => num("roughness", 0.7) * 0.6,
        // blinn, and rampShader's highlight, which is a blinn's.
        _ => num("eccentricity", 0.3).max(0.0).sqrt() * 0.8,
    };
    rough.clamp(0.0, 1.0)
}

/// Whether a lambert-family material has a highlight: all but lambert itself.
pub(crate) fn legacy_has_highlight(ty: &str) -> bool {
    matches!(ty, "blinn" | "phong" | "phongE" | "anisotropic" | "rampShader")
}

impl MatBuilder<'_, '_> {
    pub(super) fn push(&mut self, name: &str, m: Material) -> u32 {
        self.materials.push(m);
        self.names.push(name.into());
        self.attributes.push(Vec::new());
        (self.materials.len() - 1) as u32
    }

    /// A UsdPreviewSurface as the standard surface: its diffuse colour or texture as the base, its roughness, metalness
    /// and opacity, and its index of refraction's specular.
    pub fn preview(&mut self, name: &str, look: &super::external::Look) -> u32 {
        let mut s = Standard { base: Input::c(1.0), base_color: Input::Const(look.color), specular_roughness: Input::c(look.roughness), metalness: Input::c(look.metallic), opacity: Input::c(look.opacity), ..Default::default() };
        if let Some((file, space)) = look.texture.as_ref().filter(|_| !self.nb.ignore_textures) {
            let space = if space.is_empty() {
                // `auto`: what the file holds says, as UsdUVTexture reads it.
                let ext = std::path::Path::new(file).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                if matches!(ext.as_str(), "exr" | "hdr") { aztek_render::texture::ColorSpace::Linear } else { aztek_render::texture::ColorSpace::Srgb }
            } else {
                aztek_render::texture::ColorSpace::parse(space)
            };
            let key = aztek_render::texture::TextureKey { path: file.clone(), space };
            let tex = Node::File { tex: std::sync::Arc::new(aztek_render::texture::TexHandle::new(key, self.nb.textures.clone())), place: Default::default(), uv: None, default: Vec3::splat(0.5), gain: Vec3::ONE, offset: Vec3::ZERO, alpha_gain: 1.0, alpha_offset: 0.0, invert: false, alpha_is_luminance: false, exposure: 0.0 };
            s.base_color = Input::Link(self.nb.net.add(tex), Out::Rgb);
        }
        let attributes = standard_attributes_from(&s);
        let slot = self.push(name, Material::Standard(Box::new(s)));
        self.attributes[slot as usize] = attributes;
        slot
    }

    /// The material a material node becomes, made once.
    pub fn material(&mut self, id: NodeId) -> u32 {
        if let Some(&m) = self.built.get(&id) {
            return m;
        }
        let (ty, name) = {
            let n = self.nb.g.node(id);
            (n.map(|n| n.ty().name.clone()).unwrap_or_default(), n.map(|n| n.name().to_string()).unwrap_or_default())
        };
        // A placeholder against cycles through mixes.
        let slot = self.push(&name, Material::default());
        self.built.insert(id, slot);
        let m = self.translate(id, &ty, &name);
        let attributes = self.bake_attributes(id, &ty, &name, &m);
        self.materials[slot as usize] = m;
        self.attributes[slot as usize] = attributes;
        slot
    }

    /// The bakeable source attributes of a material, in the names its source node uses.
    fn bake_attributes(&mut self, id: NodeId, ty: &str, name: &str, m: &Material) -> Vec<BakeAttribute> {
        match ty {
            "openPBRSurface" => openpbr_attributes(self.nb, id),
            "standardSurface" => standard_attributes(self.nb, id, false, m),
            "aiStandardSurface" => standard_attributes(self.nb, id, true, m),
            "lambert" | "blinn" | "phong" | "phongE" | "anisotropic" | "rampShader" | "mia_material" | "mia_material_x" | "mia_material_x_passes" => match m {
                Material::Standard(s) => {
                    self.nb.warn(format!("{name} ({ty}): attribute bake uses the translated standard surface names"));
                    standard_attributes_from(s)
                }
                _ => Vec::new(),
            },
            "aiStandardHair" => {
                self.nb.warn(format!("{name} ({ty}): hair attributes are not baked"));
                Vec::new()
            }
            "surfaceShader" | "aiFlat" | "aiUtility" | "aiAmbientOcclusion" | "aiShadowMatte" | "aiMixShader" | "layeredShader" => {
                self.nb.warn(format!("{name} ({ty}): attributes are not baked for this material"));
                Vec::new()
            }
            _ => {
                self.nb.warn(format!("{name} ({ty}): attributes are not baked for this material"));
                Vec::new()
            }
        }
    }

    fn standard(&mut self, id: NodeId, snake: bool) -> Standard {
        let nb = &mut *self.nb;
        let mut s = Standard::default();
        let mut set = |field: &str, v: Input| match field {
            "base" => s.base = v,
            "baseColor" => s.base_color = v,
            "diffuseRoughness" => s.diffuse_roughness = v,
            "metalness" => s.metalness = v,
            "specular" => s.specular = v,
            "specularColor" => s.specular_color = v,
            "specularRoughness" => s.specular_roughness = v,
            "specularIOR" => s.specular_ior = v,
            "specularAnisotropy" => s.specular_anisotropy = v,
            "specularRotation" => s.specular_rotation = v,
            "transmission" => s.transmission = v,
            "transmissionColor" => s.transmission_color = v,
            "transmissionDepth" => s.transmission_depth = v,
            "transmissionScatter" => s.transmission_scatter = v,
            "transmissionScatterAnisotropy" => s.transmission_scatter_anisotropy = v,
            "transmissionExtraRoughness" => s.transmission_extra_roughness = v,
            "subsurface" => s.subsurface = v,
            "subsurfaceColor" => s.subsurface_color = v,
            "subsurfaceRadius" => s.subsurface_radius = v,
            "subsurfaceScale" => s.subsurface_scale = v,
            "subsurfaceAnisotropy" => s.subsurface_anisotropy = v,
            "sheen" => s.sheen = v,
            "sheenColor" => s.sheen_color = v,
            "sheenRoughness" => s.sheen_roughness = v,
            "coat" => s.coat = v,
            "coatColor" => s.coat_color = v,
            "coatRoughness" => s.coat_roughness = v,
            "coatAnisotropy" => s.coat_anisotropy = v,
            "coatRotation" => s.coat_rotation = v,
            "coatIOR" => s.coat_ior = v,
            "coatAffectColor" => s.coat_affect_color = v,
            "coatAffectRoughness" => s.coat_affect_roughness = v,
            "thinFilmThickness" => s.thin_film_thickness = v,
            "thinFilmIOR" => s.thin_film_ior = v,
            "emission" => s.emission = v,
            "emissionColor" => s.emission_color = v,
            "opacity" => s.opacity = v,
            _ => {}
        };
        for &(camel, _, sn, _, _) in STANDARD {
            let v = nb.input(id, if snake { sn } else { camel });
            set(camel, v);
        }
        s.thin_walled = get_b(nb.g, id, if snake { "thin_walled" } else { "thinWalled" }, false);
        s.normal = nb.normal_mod(id, "normalCamera");
        s.coat_normal = nb.normal_mod(id, if snake { "coat_normal" } else { "coatNormal" });
        // aiStandardSurface's own settings; standardSurface has them under the reference's renderer's `ai` names.
        let n = |snake_name: &'static str, ai: &'static str| if snake { snake_name } else { ai };
        ai_settings(nb.g, id, &mut s, [n("dielectric_priority", "aiDielectricPriority"), n("caustics", "aiCaustics"), n("internal_reflections", "aiInternalReflections"), n("exit_to_background", "aiExitToBackground"), n("indirect_diffuse", "aiIndirectDiffuse"), n("indirect_specular", "aiIndirectSpecular")]);
        if get_f(nb.g, id, if snake { "transmission_dispersion" } else { "transmissionDispersion" }, 0.0) > 0.0 {
            let n = nb.g.node(id).map(|n| n.name().to_string()).unwrap_or_default();
            nb.warn(format!("{n}: transmission dispersion not honoured"));
        }
        s
    }

    /// The reference's lambert family into the standard surface.
    fn legacy(&mut self, id: NodeId, ty: &str, name: &str) -> Material {
        let nb = &mut *self.nb;
        let mut s = Standard::default();
        let mut skipped: Vec<&str> = Vec::new();
        let diffuse = nb.input(id, "diffuse");
        s.base = diffuse;
        s.base_color = nb.input(id, "color");
        s.normal = nb.normal_mod(id, "normalCamera");
        // Transparency: see-through by opacity, or bent by refraction when refractions are on.
        let transparency = nb.input(id, "transparency");
        let has_transparency = !matches!(transparency, Input::Const(v) if v.max_element() <= 0.0);
        if has_transparency {
            if get_b(nb.g, id, "refractions", false) {
                s.transmission = mean(nb, transparency);
                s.transmission_color = nb.input(id, "color");
                s.specular_ior = Input::c(nb.num(id, "refractiveIndex", 1.0).max(1.0));
            } else {
                s.opacity = reverse(nb, transparency);
            }
        }
        let inc = nb.input(id, "incandescence");
        if !matches!(inc, Input::Const(v) if v.max_element() <= 0.0) {
            s.emission = Input::c(1.0);
            s.emission_color = inc;
        }
        // Ambient colour: the surface's colour times it, given to itself, as the viewport adds it.
        if get_v(nb.g, id, "ambientColor", Vec3::ZERO).max_element() > 0.0 || !nb.input(id, "ambientColor").is_const() {
            let (color, amb) = (nb.input(id, "color"), nb.input(id, "ambientColor"));
            s.ambient = match (color, amb) {
                (Input::Const(a), Input::Const(b)) => Input::Const(a * b),
                _ => Input::Link(nb.net.add(Node::MultiplyDivide { op: aztek_render::shader::MathOp::Multiply, a: color, b: amb }), Out::Rgb),
            };
        }
        for (a, label) in [("translucence", "translucence"), ("glowIntensity", "glow")] {
            let v = get_v(nb.g, id, a, Vec3::ZERO);
            if v.max_element() > 0.0 {
                skipped.push(label);
            }
        }
        match ty {
            "lambert" => s.specular = Input::c(0.0),
            "blinn" | "phong" | "phongE" | "anisotropic" | "rampShader" => {
                // The highlight's colour at the reference's default of 0.5 reads as the standard surface's full specular.
                let sc = nb.input(id, "specularColor");
                s.specular_color = scale(nb, sc, 2.0);
                s.specular = Input::c(1.0);
                if ty == "anisotropic" {
                    let (sx, sy) = (nb.num(id, "spreadX", 13.0).max(0.1), nb.num(id, "spreadY", 3.0).max(0.1));
                    s.specular_anisotropy = Input::c(((sx - sy).abs() / (sx + sy)).min(1.0));
                    s.specular_rotation = Input::c(nb.num(id, "angle", 0.0) / 360.0 + if sy > sx { 0.25 } else { 0.0 });
                }
                if ty == "rampShader" {
                    skipped.push("colour ramps");
                }
                let rough = legacy_roughness(ty, &mut |a, d| nb.num(id, a, d));
                s.specular_roughness = Input::c(rough);
                let refl = nb.num(id, "reflectivity", 0.5);
                if refl > 0.0 && get_v(nb.g, id, "reflectedColor", Vec3::ZERO).max_element() > 0.0 {
                    skipped.push("reflected colour");
                }
            }
            _ => {}
        }
        if !skipped.is_empty() {
            nb.warn(format!("{name} ({ty}): {} not honoured", skipped.join(", ")));
        }
        Material::Standard(Box::new(s))
    }

    /// The material connected into a plug, as a shader input of a mix or layer.
    fn upstream_material(&mut self, id: NodeId, attr: &str) -> Option<u32> {
        let p = super::network::attr(self.nb.g, id, attr)?;
        let src = self.nb.g.source(&p)?;
        let t = self.nb.g.node(src.node)?.type_arc().clone();
        crate::shading::is_material_type(&t).then(|| self.material(src.node))
    }

    /// OpenPBR's layers as the standard surface Harold renders: the base, specular, coat, fuzz as sheen, transmission,
    /// subsurface, thin film, emission, opacity, and the bump of the whole and of the coat. Coat darkening and the OpenPBR-only dispersion controls have no
    /// standard-surface counterpart and are left out.
    fn openpbr(&mut self, id: NodeId) -> Standard {
        let i = |me: &mut Self, a: &str| me.nb.input(id, a);
        let mut s = Standard::default();
        s.base = i(self, "baseWeight");
        s.base_color = i(self, "baseColor");
        s.diffuse_roughness = i(self, "baseDiffuseRoughness");
        s.metalness = i(self, "baseMetalness");
        s.specular = i(self, "specularWeight");
        s.specular_color = i(self, "specularColor");
        s.specular_roughness = i(self, "specularRoughness");
        s.specular_ior = i(self, "specularIOR");
        s.specular_anisotropy = i(self, "specularRoughnessAnisotropy");
        s.transmission = i(self, "transmissionWeight");
        s.transmission_color = i(self, "transmissionColor");
        s.transmission_depth = i(self, "transmissionDepth");
        s.transmission_scatter = i(self, "transmissionScatter");
        s.transmission_scatter_anisotropy = i(self, "transmissionScatterAnisotropy");
        s.subsurface = i(self, "subsurfaceWeight");
        s.subsurface_color = i(self, "subsurfaceColor");
        // OpenPBR's mean free path is the float subsurfaceRadius times the subsurfaceRadiusScale colour: the standard
        // surface's scale and radius.
        s.subsurface_radius = i(self, "subsurfaceRadiusScale");
        s.subsurface_scale = i(self, "subsurfaceRadius");
        s.subsurface_anisotropy = i(self, "subsurfaceScatterAnisotropy");
        s.sheen = i(self, "fuzzWeight");
        s.sheen_color = i(self, "fuzzColor");
        s.sheen_roughness = i(self, "fuzzRoughness");
        s.coat = i(self, "coatWeight");
        s.coat_color = i(self, "coatColor");
        s.coat_roughness = i(self, "coatRoughness");
        s.coat_ior = i(self, "coatIOR");
        s.coat_anisotropy = i(self, "coatRoughnessAnisotropy");
        s.emission = i(self, "emissionLuminance");
        s.emission_color = i(self, "emissionColor");
        s.opacity = i(self, "geometryOpacity");
        s.thin_walled = get_b(self.nb.g, id, "geometryThinWalled", false);
        // Bump and normal maps, through a bump2d or a normal map node, as the standard surface takes them.
        s.normal = self.nb.normal_mod(id, "normalCamera");
        s.coat_normal = self.nb.normal_mod(id, "geometryCoatNormal");
        let film = get_f(self.nb.g, id, "thinFilmWeight", 0.0);
        s.thin_film_thickness = if film > 0.0 { i(self, "thinFilmThickness") } else { Input::c(0.0) };
        s.thin_film_ior = i(self, "thinFilmIOR");
        // The reference's renderer's settings on this node.
        ai_settings(self.nb.g, id, &mut s, ["aiDielectricPriority", "aiCaustics", "aiInternalReflections", "aiExitToBackground", "aiIndirectDiffuse", "aiIndirectSpecular"]);
        s
    }

    fn translate(&mut self, id: NodeId, ty: &str, name: &str) -> Material {
        match ty {
            "standardSurface" => Material::Standard(Box::new(self.standard(id, false))),
            "aiStandardSurface" => Material::Standard(Box::new(self.standard(id, true))),
            "openPBRSurface" => Material::Standard(Box::new(self.openpbr(id))),
            "lambert" | "blinn" | "phong" | "phongE" | "anisotropic" | "rampShader" => self.legacy(id, ty, name),
            "surfaceShader" => {
                let c = self.nb.input(id, "outColor");
                let t = self.nb.input(id, "outTransparency");
                Material::Flat { color: c, opacity: reverse(self.nb, t) }
            }
            "aiStandardHair" => {
                let i = |me: &mut Self, a: &str| me.nb.input(id, a);
                let hair = HairInputs {
                    base: i(self, "base"),
                    base_color: i(self, "baseColor"),
                    melanin: i(self, "melanin"),
                    melanin_redness: i(self, "melaninRedness"),
                    roughness: i(self, "roughness"),
                    roughness_azimuthal: i(self, "roughnessAzimuthal"),
                    ior: i(self, "ior"),
                    shift: i(self, "shift"),
                    specular_tint: i(self, "specularTint"),
                    specular2_tint: i(self, "specular2Tint"),
                    transmission_tint: i(self, "transmissionTint"),
                    emission: i(self, "emission"),
                    emission_color: i(self, "emissionColor"),
                    extra_depth: get_f(self.nb.g, id, "extraDepth", 16.0).max(0.0) as u32,
                };
                let opacity = i(self, "opacity");
                Material::Standard(Box::new(Standard { hair: Some(hair), opacity, ..Default::default() }))
            }
            "aiFlat" => Material::Flat { color: self.nb.input(id, "color"), opacity: Input::c(1.0) },
            "aiUtility" => {
                let mode = match get_f(self.nb.g, id, "colorMode", 0.0) as i64 {
                    1..=3 => 1,
                    5 => 2,
                    14 | 20 => 3,
                    _ => 0,
                };
                let color = self.nb.input(id, "color");
                let n = self.nb.net.add(Node::Utility { mode, color });
                Material::Flat { color: Input::Link(n, Out::Rgb), opacity: Input::c(1.0) }
            }
            "aiAmbientOcclusion" => {
                let n = self.nb.node(id).unwrap_or(0);
                Material::Flat { color: Input::Link(n, Out::Rgb), opacity: Input::c(1.0) }
            }
            "useBackground" => {
                if self.nb.num(id, "reflectivity", 0.8) > 0.0 {
                    self.nb.warn(format!("{name} ({ty}): catches shadows; reflectivity not honoured"));
                }
                Material::ShadowMatte { shadow_color: Input::c(0.0), background: false }
            }
            "shadingMap" => {
                self.nb.warn(format!("{name} ({ty}): its map colour is lit as it is, without looking the shaded colour up in it"));
                Material::Standard(Box::new(Standard { base: Input::c(1.0), base_color: self.nb.input(id, "shadingMapColor"), specular: Input::c(0.0), ..Default::default() }))
            }
            "aiShadowMatte" => Material::ShadowMatte { shadow_color: self.nb.input(id, "shadowColor"), background: get_b(self.nb.g, id, "background", false) },
            "aiMixShader" => {
                let a = self.upstream_material(id, "shader1").unwrap_or(0);
                let b = self.upstream_material(id, "shader2").unwrap_or(0);
                let add = get_f(self.nb.g, id, "mode", 0.0) as i64 == 1;
                Material::Mix { a, b, mix: self.nb.input(id, "mix"), add }
            }
            "layeredShader" => {
                // Layer 0 on top, each seen through the transparency of those above.
                let elems: Vec<i32> = {
                    let g = &*self.nb.g;
                    let a = g.node(id).and_then(|n| n.ty().attr_index("inputs.color"));
                    let mut ks: Vec<i32> = (0..32).filter(|&k| a.is_some_and(|a| g.source(&crate::plug::PlugRef::element(id, a as i32, k)).is_some())).collect();
                    ks.sort_unstable();
                    ks
                };
                let mut below: Option<u32> = None;
                for &k in elems.iter().rev() {
                    let a = self.nb.g.node(id).and_then(|n| n.ty().attr_index("inputs.color")).unwrap() as i32;
                    let src = self.nb.g.source(&crate::plug::PlugRef::element(id, a, k)).unwrap();
                    let t = self.nb.g.node(src.node).map(|n| n.type_arc().clone());
                    let m = if t.is_some_and(|t| crate::shading::is_material_type(&t)) { self.material(src.node) } else { 0 };
                    let ta = self.nb.g.node(id).and_then(|n| n.ty().attr_index("inputs.transparency")).unwrap() as i32;
                    let tp = crate::plug::PlugRef::element(id, ta, k);
                    let transp = match self.nb.g.value(&tp) {
                        Ok(crate::plug::PlugValue::Vec3(v)) => (v.x + v.y + v.z) as f32 / 3.0,
                        _ => 0.0,
                    };
                    below = Some(match below {
                        None => m,
                        Some(b) => self.push(&format!("{name}_layer{k}"), Material::Mix { a: b, b: m, mix: Input::c(1.0 - transp), add: false }),
                    });
                }
                match below {
                    Some(m) => self.materials[m as usize].clone(),
                    None => Material::default(),
                }
            }
            "mia_material" | "mia_material_x" | "mia_material_x_passes" => {
                let nb = &mut *self.nb;
                let mut s = Standard::default();
                s.base = nb.input(id, "diffuse_weight");
                s.base_color = nb.input(id, "diffuse");
                s.diffuse_roughness = nb.input(id, "diffuse_roughness");
                s.specular = nb.input(id, "reflectivity");
                s.specular_color = nb.input(id, "refl_color");
                s.specular_roughness = Input::c((1.0 - nb.num(id, "refl_gloss", 1.0)).clamp(0.0, 1.0));
                if get_b(nb.g, id, "refl_is_metal", false) {
                    s.metalness = nb.input(id, "reflectivity");
                }
                s.transmission = nb.input(id, "transparency");
                s.transmission_color = nb.input(id, "refr_color");
                s.specular_ior = Input::c(nb.num(id, "refr_ior", 1.4).max(1.0));
                s.transmission_extra_roughness = Input::c((1.0 - nb.num(id, "refr_gloss", 1.0)).clamp(0.0, 1.0));
                s.opacity = nb.input(id, "cutout_opacity");
                s.emission = Input::c(1.0);
                s.emission_color = nb.input(id, "additional_color");
                s.thin_walled = get_b(nb.g, id, "thin_walled", false);
                let aniso = nb.num(id, "anisotropy", 1.0);
                if aniso != 1.0 {
                    s.specular_anisotropy = Input::c((1.0 - 1.0 / aniso.max(1e-3)).abs().min(1.0));
                }
                let mut skipped = vec!["custom reflection curve (brdf)"];
                if nb.num(id, "translucency", 0.0) > 0.0 {
                    skipped.push("translucency");
                }
                nb.warn(format!("{name} ({ty}): {} not honoured", skipped.join(", ")));
                Material::Standard(Box::new(s))
            }
            other => {
                self.nb.warn(format!("{name}: material type {other} rendered as the default material"));
                Material::default()
            }
        }
    }
}

/// The per-material ray settings, by the attribute names the node has them under: dielectric priority, caustics,
/// internal reflections, exit to background, indirect diffuse and indirect specular.
fn ai_settings(g: &mut crate::graph::Graph, id: NodeId, s: &mut Standard, names: [&str; 6]) {
    s.dielectric_priority = get_f(g, id, names[0], 0.0).max(0.0) as u32;
    s.caustics = get_b(g, id, names[1], false);
    s.internal_reflections = get_b(g, id, names[2], true);
    s.exit_to_background = get_b(g, id, names[3], false);
    s.indirect_diffuse = get_f(g, id, names[4], 1.0).max(0.0) as f32;
    s.indirect_specular = get_f(g, id, names[5], 1.0).max(0.0) as f32;
}

/// The 37 openPBRSurface attributes, in the names the source node uses.
const OPENPBR_ATTRIBUTES: &[(&str, AttributeKind)] = &[
    ("baseColor", AttributeKind::Color),
    ("baseDiffuseRoughness", AttributeKind::Scalar),
    ("baseMetalness", AttributeKind::Scalar),
    ("baseWeight", AttributeKind::Scalar),
    ("coatColor", AttributeKind::Color),
    ("coatDarkening", AttributeKind::Scalar),
    ("coatIOR", AttributeKind::Scalar),
    ("coatRoughness", AttributeKind::Scalar),
    ("coatRoughnessAnisotropy", AttributeKind::Scalar),
    ("coatWeight", AttributeKind::Scalar),
    ("emissionColor", AttributeKind::Color),
    ("emissionLuminance", AttributeKind::Scalar),
    ("fuzzColor", AttributeKind::Color),
    ("fuzzRoughness", AttributeKind::Scalar),
    ("fuzzWeight", AttributeKind::Scalar),
    ("geometryOpacity", AttributeKind::Scalar),
    ("geometryThinWalled", AttributeKind::Bool),
    ("specularColor", AttributeKind::Color),
    ("specularIOR", AttributeKind::Scalar),
    ("specularRoughness", AttributeKind::Scalar),
    ("specularRoughnessAnisotropy", AttributeKind::Scalar),
    ("specularWeight", AttributeKind::Scalar),
    ("subsurfaceColor", AttributeKind::Color),
    ("subsurfaceRadius", AttributeKind::Scalar),
    ("subsurfaceRadiusScale", AttributeKind::Vector),
    ("subsurfaceScatterAnisotropy", AttributeKind::Scalar),
    ("subsurfaceWeight", AttributeKind::Scalar),
    ("thinFilmIOR", AttributeKind::Scalar),
    ("thinFilmThickness", AttributeKind::Scalar),
    ("thinFilmWeight", AttributeKind::Scalar),
    ("transmissionColor", AttributeKind::Color),
    ("transmissionDepth", AttributeKind::Scalar),
    ("transmissionDispersionAbbeNumber", AttributeKind::Scalar),
    ("transmissionDispersionScale", AttributeKind::Scalar),
    ("transmissionScatter", AttributeKind::Color),
    ("transmissionScatterAnisotropy", AttributeKind::Scalar),
    ("transmissionWeight", AttributeKind::Scalar),
];

fn openpbr_attributes(nb: &mut NetBuilder, id: NodeId) -> Vec<BakeAttribute> {
    OPENPBR_ATTRIBUTES
        .iter()
        .map(|&(name, kind)| BakeAttribute { name: name.into(), input: nb.input(id, name), kind, normal_space: NormalSpace::World })
        .collect()
}

fn standard_attributes(nb: &mut NetBuilder, id: NodeId, snake: bool, m: &Material) -> Vec<BakeAttribute> {
    let mut out = Vec::new();
    for &(camel, _, sn, _, _) in STANDARD {
        let name = if snake { sn } else { camel };
        out.push(BakeAttribute { name: name.into(), input: nb.input(id, name), kind: standard_kind(camel), normal_space: NormalSpace::World });
    }
    if let Material::Standard(s) = m {
        if let Some(a) = normal_attribute("normalCamera", &s.normal) {
            out.push(a);
        }
        if let Some(a) = normal_attribute(if snake { "coat_normal" } else { "coatNormal" }, &s.coat_normal) {
            out.push(a);
        }
    }
    out
}

fn standard_attributes_from(s: &Standard) -> Vec<BakeAttribute> {
    let mut out = Vec::new();
    for &(camel, _, _, _, _) in STANDARD {
        if let Some(input) = standard_input(s, camel) {
            out.push(BakeAttribute { name: camel.into(), input, kind: standard_kind(camel), normal_space: NormalSpace::World });
        }
    }
    if let Some(a) = normal_attribute("normalCamera", &s.normal) {
        out.push(a);
    }
    if let Some(a) = normal_attribute("coatNormal", &s.coat_normal) {
        out.push(a);
    }
    out
}

fn normal_attribute(name: &str, normal: &NormalMod) -> Option<BakeAttribute> {
    match normal {
        NormalMod::Map { map, tangent, .. } => Some(BakeAttribute {
            name: name.into(),
            input: *map,
            kind: AttributeKind::Normal,
            normal_space: if *tangent { NormalSpace::Tangent } else { NormalSpace::World },
        }),
        _ => None,
    }
}

fn standard_kind(name: &str) -> AttributeKind {
    if matches!(name, "baseColor" | "specularColor" | "transmissionColor" | "transmissionScatter" | "subsurfaceColor" | "sheenColor" | "coatColor" | "emissionColor") {
        AttributeKind::Color
    } else {
        AttributeKind::Scalar
    }
}

fn standard_input(s: &Standard, name: &str) -> Option<Input> {
    Some(match name {
        "base" => s.base,
        "baseColor" => s.base_color,
        "diffuseRoughness" => s.diffuse_roughness,
        "metalness" => s.metalness,
        "specular" => s.specular,
        "specularColor" => s.specular_color,
        "specularRoughness" => s.specular_roughness,
        "specularIOR" => s.specular_ior,
        "specularAnisotropy" => s.specular_anisotropy,
        "specularRotation" => s.specular_rotation,
        "transmission" => s.transmission,
        "transmissionColor" => s.transmission_color,
        "transmissionDepth" => s.transmission_depth,
        "transmissionScatter" => s.transmission_scatter,
        "transmissionScatterAnisotropy" => s.transmission_scatter_anisotropy,
        "transmissionExtraRoughness" => s.transmission_extra_roughness,
        "subsurface" => s.subsurface,
        "subsurfaceColor" => s.subsurface_color,
        "subsurfaceRadius" => s.subsurface_radius,
        "subsurfaceScale" => s.subsurface_scale,
        "subsurfaceAnisotropy" => s.subsurface_anisotropy,
        "sheen" => s.sheen,
        "sheenColor" => s.sheen_color,
        "sheenRoughness" => s.sheen_roughness,
        "coat" => s.coat,
        "coatColor" => s.coat_color,
        "coatRoughness" => s.coat_roughness,
        "coatAnisotropy" => s.coat_anisotropy,
        "coatRotation" => s.coat_rotation,
        "coatIOR" => s.coat_ior,
        "coatAffectColor" => s.coat_affect_color,
        "coatAffectRoughness" => s.coat_affect_roughness,
        "thinFilmThickness" => s.thin_film_thickness,
        "thinFilmIOR" => s.thin_film_ior,
        "emission" => s.emission,
        "emissionColor" => s.emission_color,
        "opacity" => s.opacity,
        _ => return None,
    })
}
