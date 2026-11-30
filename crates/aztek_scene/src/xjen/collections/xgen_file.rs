//! The reference's collection files (`.xgen`): a palette, its descriptions, each description's objects (primitive,
//! generator, renderers, FX modules) as name and value lines, the patches each description grows on and the guides
//! it draws its shape from. Read as text, every value kept as written; the expressions are read by `expr`.

use std::collections::BTreeMap;

/// One object of a description: its kind (`SplinePrimitive`, `RandomGenerator`, `ClumpingFXModule`, ...) and its
/// attributes in file order.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub kind: String,
    pub attrs: Vec<(String, String)>,
}

impl Object {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// A surface the description grows on: the mesh's name and the Ptex faces it covers.
#[derive(Clone, Debug, Default)]
pub struct Patch {
    pub name: String,
    pub faces: Vec<u32>,
}

/// A guide: where its root sits (Ptex face, u, v) and its points after the root, in the root's frame.
#[derive(Clone, Debug, Default)]
pub struct Guide {
    pub id: i64,
    pub face: u32,
    pub u: f64,
    pub v: f64,
    pub points: Vec<[f64; 3]>,
}

#[derive(Clone, Debug, Default)]
pub struct Description {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub objects: Vec<Object>,
    /// Role to object kind: `Active SplinePrimitive`, `Active RandomGenerator`, `Preview GLRenderer`.
    pub active: Vec<(String, String)>,
    pub patches: Vec<Patch>,
    pub guides: Vec<Guide>,
}

impl Description {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    /// The active object of a kind ending as given (`Primitive`, `Generator`), as the description's Active lines say.
    pub fn active(&self, suffix: &str) -> Option<&Object> {
        let kind = self.active.iter().find(|(role, k)| role == "Active" && k.ends_with(suffix)).map(|(_, k)| k.as_str())?;
        self.objects.iter().find(|o| o.kind == kind)
    }
    /// FX modules in their order in the stack.
    pub fn fx_modules(&self) -> impl Iterator<Item = &Object> {
        self.objects.iter().filter(|o| o.kind.ends_with("FXModule"))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Palette {
    pub name: String,
    pub attrs: BTreeMap<String, String>,
    pub descriptions: Vec<Description>,
}

/// A line's key and value: the first word, then the rest after the tabs that separate them.
fn split(line: &str) -> (&str, &str) {
    let t = line.trim_start();
    match t.find(['\t', ' ']) {
        Some(i) => (&t[..i], t[i..].trim_start_matches(['\t', ' ']).trim_end()),
        None => (t.trim_end(), ""),
    }
}

fn floats(text: &str) -> Vec<f64> {
    text.split_whitespace().filter_map(|w| w.parse().ok()).collect()
}

pub fn parse(text: &str) -> Palette {
    let mut pal = Palette::default();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    // Reads `name value` lines up to endAttrs.
    let read_attrs = |i: &mut usize| -> Vec<(String, String)> {
        let mut out = Vec::new();
        while *i < lines.len() {
            let line = lines[*i];
            *i += 1;
            if line.trim() == "endAttrs" {
                break;
            }
            if line.trim().is_empty() {
                continue;
            }
            let (k, v) = split(line);
            out.push((k.to_string(), v.to_string()));
        }
        out
    };
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        let indented = line.starts_with(['\t', ' ']);
        let (key, rest) = split(line);
        if indented {
            // `Active SplinePrimitive` and the like, after a description's objects.
            if matches!(key, "Active" | "Preview") {
                if let Some(d) = pal.descriptions.last_mut() {
                    d.active.push((key.to_string(), rest.to_string()));
                }
            }
            i += 1;
            continue;
        }
        i += 1;
        match key {
            "FileVersion" => {}
            "Palette" => {
                let attrs = read_attrs(&mut i);
                pal.name = attrs.iter().find(|(k, _)| k == "name").map(|(_, v)| v.clone()).unwrap_or_default();
                pal.attrs = attrs.into_iter().collect();
            }
            "Description" => {
                let attrs = read_attrs(&mut i);
                let name = attrs.iter().find(|(k, _)| k == "name").map(|(_, v)| v.clone()).unwrap_or_default();
                pal.descriptions.push(Description { name, attrs, ..Default::default() });
            }
            "Patches" => {
                // `Patches <description> <guide count>`, then Patch blocks and the guides, to endPatches.
                let desc_name = rest.split_whitespace().next().unwrap_or("").to_string();
                let di = pal.descriptions.iter().position(|d| d.name == desc_name);
                let mut patches = Vec::new();
                let mut guides: Vec<Guide> = Vec::new();
                let mut in_cvs = false;
                while i < lines.len() {
                    let l = lines[i];
                    i += 1;
                    let (k, v) = split(l);
                    match k {
                        "endPatches" => break,
                        "Patch" => patches.push(Patch::default()),
                        "name" if !l.starts_with("\t\t") => {
                            if let Some(p) = patches.last_mut() {
                                p.name = v.to_string();
                            }
                        }
                        "faceIds" => {
                            if let Some(p) = patches.last_mut() {
                                // The count first, then the faces.
                                let mut it = v.split_whitespace();
                                let _count = it.next();
                                p.faces = it.filter_map(|w| w.parse().ok()).collect();
                            }
                        }
                        "Guides" => {}
                        "id" => {
                            in_cvs = false;
                            guides.push(Guide { id: v.trim().parse().unwrap_or(0), ..Default::default() });
                        }
                        "loc" => {
                            let f = floats(v);
                            if let (Some(g), [u, vv, face, ..]) = (guides.last_mut(), f.as_slice()) {
                                g.u = *u;
                                g.v = *vv;
                                g.face = *face as u32;
                            }
                        }
                        "CVs" => in_cvs = true,
                        "endObject" => in_cvs = false,
                        _ if in_cvs => {
                            let f = floats(l);
                            if let (Some(g), [x, y, z]) = (guides.last_mut(), f.as_slice()) {
                                g.points.push([*x, *y, *z]);
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(d) = di.map(|di| &mut pal.descriptions[di]) {
                    d.patches.extend(patches);
                    d.guides.extend(guides);
                }
            }
            kind => {
                // An object of the last description.
                let attrs = read_attrs(&mut i);
                if let Some(d) = pal.descriptions.last_mut() {
                    d.objects.push(Object { kind: kind.to_string(), attrs });
                }
            }
        }
    }
    pal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_palette() {
        let text = "# XGen Palette File\nFileVersion 18\n\nPalette\n\tname\t\t\tCoat\n\txgDataPath\t\t${PROJECT}xgen/collections/Coat\n\tendAttrs\n\n\
Description\n\tname\t\t\tFur\n\tgroom\t\t\t\n\tendAttrs\n\nSplinePrimitive\n\tlength\t\t\t$a=1.0;#0.05,5.0\\n$a\n\tendAttrs\n\n\
RandomGenerator\n\tdensity\t\t\t20.0\n\tendAttrs\n\nNoiseFXModule\n\tname\t\t\tNoise1\n\tendAttrs\n\n\tActive\tSplinePrimitive\n\tActive\tRandomGenerator\n\n\
Patches\tFur\t1\nPatch\tSubd\n\tname\t\tBody\n\tfaceIds\t\t3\t 0 1 2\n\tanimCurves\t0\t\nGuides\tSpline\t1\n\tid\t\t\t1\n\tloc\t\t\t0.5 0.25 2\n\
\tblend\t\t\t0.0\n\tCVs\t\t\t3\n\t0 1 0\n\t0 2 0\nendObject\nendPatches\n";
        let p = parse(text);
        assert_eq!(p.name, "Coat");
        assert_eq!(p.attrs["xgDataPath"], "${PROJECT}xgen/collections/Coat");
        let d = &p.descriptions[0];
        assert_eq!(d.name, "Fur");
        assert_eq!(d.attr("groom"), Some(""));
        assert_eq!(d.active("Primitive").unwrap().get("length"), Some("$a=1.0;#0.05,5.0\\n$a"));
        assert_eq!(d.active("Generator").unwrap().get("density"), Some("20.0"));
        assert_eq!(d.fx_modules().count(), 1);
        assert_eq!(d.patches[0].name, "Body");
        assert_eq!(d.patches[0].faces, vec![0, 1, 2]);
        assert_eq!(d.guides.len(), 1);
        assert_eq!((d.guides[0].face, d.guides[0].u, d.guides[0].v), (2, 0.5, 0.25));
        assert_eq!(d.guides[0].points, vec![[0.0, 1.0, 0.0], [0.0, 2.0, 0.0]]);
    }
}
