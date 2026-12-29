//! Live text and SVG: the type node makes flat letters from its text and font, svgToPoly the filled shapes of an SVG file,
//! and typeExtrude gives either its depth. Changing an attribute, or the file, changes the mesh. aztekType makes and edits
//! them; Create > Type, Create > SVG and the Type window go through it.

use std::sync::{Arc, OnceLock};

use aztek_ops::{fail, objects, ArgType, Args, CmdResult, Commands};
use clipper2_rust::core::{FillRule, PathsD, PointD};
use glam::DVec2;
use kurbo::{Affine, BezPath, PathEl, Point, Shape};
use serde_json::{json, Value};

use crate::attr_defs::{float_attr, mesh_attr};
use crate::curves::{int_in, store_bool};
use crate::deform::{f, Cmd};
use crate::graph::{Graph, SelectMode};
use crate::mesh_nodes::MeshNode;
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::session::Session;

const TEXT: usize = 0;
const FONT: usize = 1;
const STYLE: usize = 2;
const SIZE: usize = 3;
const ALIGN: usize = 4;
const TRACKING: usize = 5;
const LEADING: usize = 6;
const WORD_SPACE: usize = 7;
const RESOLUTION: usize = 8;
const TYPE_OUT: usize = 9;

const SVG_FILE: usize = 0;
const SVG_SIZE: usize = 1;
const SVG_RESOLUTION: usize = 2;
const SVG_OUT: usize = 3;

const EX_IN: usize = 0;
const EX_ON: usize = 1;
const EX_DISTANCE: usize = 2;
const EX_DIVISIONS: usize = 3;
const EX_OUT: usize = 4;

/// How finely curves are brought to whole numbers while shapes are joined, against a shape a hundred wide.
const PRECISION: i32 = 5;

// ---------------------------------------------------------------------------------------------------------------------
// Fonts

/// The machine's fonts, and one of Aztek's own so there is always something to draw with.
fn fonts() -> &'static fontdb::Database {
    static DB: OnceLock<fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        db.load_font_data(include_bytes!("../../aztek_host/assets/fonts/DejaVuSans.ttf").to_vec());
        db
    })
}

/// A face's own name for its style: Regular, Bold Oblique.
fn style_name(id: fontdb::ID) -> String {
    let named = fonts().with_face_data(id, |data, index| {
        let face = ttf_parser(data, index)?;
        let name = |id: u16| face.names().into_iter().filter(|n| n.name_id == id).find_map(|n| n.to_string());
        name(17).or_else(|| name(2))
    });
    named.flatten().unwrap_or_else(|| "Regular".into())
}

fn ttf_parser(data: &[u8], index: u32) -> Option<rustybuzz::ttf_parser::Face<'_>> {
    rustybuzz::ttf_parser::Face::parse(data, index).ok()
}

fn family(name: &str) -> Vec<&'static fontdb::FaceInfo> {
    fonts().faces().filter(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(name))).collect()
}

/// The styles a font has, the plain one first.
fn styles(name: &str) -> Vec<String> {
    let mut faces = family(name);
    faces.sort_by_key(|f| (f.style != fontdb::Style::Normal, f.weight.0.abs_diff(400), f.weight.0));
    let mut out: Vec<String> = Vec::new();
    for s in faces.iter().map(|f| style_name(f.id)) {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// The face for a font and style: that font in its plainest style when it has none so named, and a font every machine
/// is likely to have when there is no such font.
fn face(name: &str, style: &str) -> fontdb::ID {
    for name in [name, "Lucida Sans Unicode", "Arial", "Helvetica", "Liberation Sans", "DejaVu Sans"] {
        let faces = family(name);
        if let Some(f) = faces.iter().find(|f| style_name(f.id).eq_ignore_ascii_case(style)) {
            return f.id;
        }
        let words = style.to_lowercase();
        let want = fontdb::Query {
            families: &[fontdb::Family::Name(name)],
            weight: if words.contains("bold") { fontdb::Weight::BOLD } else { fontdb::Weight::NORMAL },
            style: if words.contains("italic") || words.contains("oblique") { fontdb::Style::Italic } else { fontdb::Style::Normal },
            ..Default::default()
        };
        if let Some(id) = fonts().query(&want).or_else(|| faces.first().map(|f| f.id)) {
            return id;
        }
    }
    fonts().faces().last().expect("Aztek's own font").id
}

fn has(id: fontdb::ID, c: char) -> bool {
    fonts().with_face_data(id, |d, i| ttf_parser(d, i).is_some_and(|f| f.glyph_index(c).is_some())).unwrap_or(false)
}

/// The font a new type starts with.
fn first_font() -> String {
    let id = face("", "Regular");
    fonts().face(id).and_then(|f| f.families.first()).map(|(n, _)| n.clone()).unwrap_or_default()
}

/// A glyph's outline collected, moved and scaled to where it goes.
struct Pen {
    path: BezPath,
    scale: f64,
    at: DVec2,
}

impl Pen {
    fn p(&self, x: f32, y: f32) -> Point {
        Point::new(self.at.x + x as f64 * self.scale, self.at.y + y as f64 * self.scale)
    }
}

impl rustybuzz::ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.p(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.p(x, y));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.path.quad_to(self.p(a, b), self.p(x, y));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.path.curve_to(self.p(a, b), self.p(c, d), self.p(x, y));
    }
    fn close(&mut self) {
        self.path.close_path();
    }
}

struct Look<'a> {
    font: &'a str,
    style: &'a str,
    size: f64,
    /// 0 or 1 left, 2 the middle, 3 right.
    align: i64,
    tracking: f64,
    leading: f64,
    word_space: f64,
}

/// The text's glyphs, each its own path, the first line's baseline at Y 0.
fn glyphs(text: &str, look: &Look) -> Vec<BezPath> {
    let main = face(look.font, look.style);
    let mut out = Vec::new();
    let mut y = 0.0;
    for line in text.split('\n').map(|l| l.trim_end_matches('\r')) {
        // Runs of characters by the face that has them.
        let mut runs: Vec<(fontdb::ID, String)> = Vec::new();
        for c in line.chars() {
            let id = if has(main, c) { main } else { fonts().faces().map(|f| f.id).find(|&id| has(id, c)).unwrap_or(main) };
            match runs.last_mut() {
                Some((last, s)) if *last == id => s.push(c),
                _ => runs.push((id, c.to_string())),
            }
        }
        let mut x = 0.0;
        let mut made = Vec::new();
        for (id, run) in runs {
            fonts().with_face_data(id, |data, index| {
                let Some(face) = rustybuzz::Face::from_slice(data, index) else { return };
                let scale = look.size / face.units_per_em() as f64;
                let mut buffer = rustybuzz::UnicodeBuffer::new();
                buffer.push_str(&run);
                let shaped = rustybuzz::shape(&face, &[], buffer);
                for (g, p) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                    let at = DVec2::new(x + p.x_offset as f64 * scale, y + p.y_offset as f64 * scale);
                    let mut pen = Pen { path: BezPath::new(), scale, at };
                    face.outline_glyph(rustybuzz::ttf_parser::GlyphId(g.glyph_id as u16), &mut pen);
                    if !pen.path.elements().is_empty() {
                        made.push(pen.path);
                    }
                    let space = run[g.cluster as usize..].starts_with(char::is_whitespace);
                    x += p.x_advance as f64 * scale * if space { look.word_space } else { 1.0 } + look.tracking * look.size / 100.0;
                }
            });
        }
        let back = match look.align {
            2 => x / 2.0,
            3 => x,
            _ => 0.0,
        };
        out.extend(made.into_iter().map(|p| Affine::translate((-back, 0.0)) * p));
        let tall = fonts().with_face_data(main, |d, i| ttf_parser(d, i).map(|f| (f.ascender() as f64 - f.descender() as f64 + f.line_gap() as f64) / f.units_per_em() as f64)).flatten().unwrap_or(1.2);
        y -= tall * look.size * look.leading;
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Outlines

/// A path's closed loops, `steps` lines to each curve.
fn loops(path: &BezPath, steps: usize) -> PathsD {
    let mut out: PathsD = Vec::new();
    let mut at = Point::ZERO;
    let add = |out: &mut PathsD, p: Point| {
        if let Some(l) = out.last_mut() {
            l.push(PointD { x: p.x, y: p.y });
        }
    };
    for e in path.elements() {
        match *e {
            PathEl::MoveTo(p) => {
                out.push(Vec::new());
                add(&mut out, p);
                at = p;
            }
            PathEl::LineTo(p) => {
                add(&mut out, p);
                at = p;
            }
            PathEl::QuadTo(a, p) => {
                let c = kurbo::QuadBez::new(at, a, p);
                (1..=steps).for_each(|k| add(&mut out, kurbo::ParamCurve::eval(&c, k as f64 / steps as f64)));
                at = p;
            }
            PathEl::CurveTo(a, b, p) => {
                let c = kurbo::CubicBez::new(at, a, b, p);
                (1..=steps).for_each(|k| add(&mut out, kurbo::ParamCurve::eval(&c, k as f64 / steps as f64)));
                at = p;
            }
            PathEl::ClosePath => {
                if let Some(p) = out.last().and_then(|l| l.first()) {
                    at = Point::new(p.x, p.y);
                }
            }
        }
    }
    out.retain(|l| l.len() > 2);
    out
}

/// Shapes, each filled by its own rule, joined into one outline.
fn join(shapes: Vec<(PathsD, FillRule)>) -> Vec<Vec<DVec2>> {
    let each: PathsD = shapes.into_iter().flat_map(|(l, rule)| clipper2_rust::clipper::union_subjects_d(&l, rule, PRECISION)).collect();
    let all = clipper2_rust::clipper::union_subjects_d(&each, FillRule::NonZero, PRECISION);
    all.into_iter().map(|l| l.into_iter().map(|p| DVec2::new(p.x, p.y)).collect()).collect()
}

fn type_loops(text: &str, look: &Look, steps: usize) -> Vec<Vec<DVec2>> {
    // Drawn a hundred high, so the precision is the same at any size.
    let big = Look { size: 100.0, ..*look };
    let shapes = glyphs(text, &big).iter().map(|g| (loops(g, steps), FillRule::NonZero)).collect();
    let mut out = join(shapes);
    out.iter_mut().flatten().for_each(|p| *p *= look.size / 100.0);
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// SVG: the filled shapes of a file. Paths, rectangles, circles, ellipses and polygons, with their groups' transforms.

fn numbers(s: &str) -> Vec<f64> {
    static RE: OnceLock<regex_lite::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex_lite::Regex::new(r"[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?").unwrap());
    re.find_iter(s).filter_map(|m| m.as_str().parse().ok()).collect()
}

fn svg_transform(s: &str) -> Affine {
    let mut out = Affine::IDENTITY;
    for part in s.split(')') {
        let Some((kind, rest)) = part.split_once('(') else { continue };
        let n = numbers(rest);
        let v = |k: usize, or: f64| n.get(k).copied().unwrap_or(or);
        if n.is_empty() {
            continue;
        }
        out *= match kind.trim_matches(|c: char| c == ',' || c.is_whitespace()) {
            "matrix" if n.len() >= 6 => Affine::new([n[0], n[1], n[2], n[3], n[4], n[5]]),
            "translate" => Affine::translate((n[0], v(1, 0.0))),
            "scale" => Affine::scale_non_uniform(n[0], v(1, n[0])),
            "rotate" => Affine::rotate_about(n[0].to_radians(), Point::new(v(1, 0.0), v(2, 0.0))),
            "skewX" => Affine::skew(n[0].to_radians().tan(), 0.0),
            "skewY" => Affine::skew(0.0, n[0].to_radians().tan()),
            _ => Affine::IDENTITY,
        };
    }
    out
}

fn svg_shapes(node: roxmltree::Node, t: Affine, filled: bool, even: bool, steps: usize, out: &mut Vec<(PathsD, FillRule)>) {
    const NOT_DRAWN: [&str; 10] = ["defs", "clipPath", "mask", "symbol", "pattern", "marker", "metadata", "style", "title", "desc"];
    let name = node.tag_name().name();
    if !node.is_element() || NOT_DRAWN.contains(&name) {
        return;
    }
    let style = |key: &str| -> Option<&str> {
        let own = node.attribute("style").and_then(|s| s.split(';').filter_map(|p| p.split_once(':')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim()));
        own.or_else(|| node.attribute(key))
    };
    if style("display") == Some("none") {
        return;
    }
    let num = |key: &str| node.attribute(key).and_then(|s| numbers(s).first().copied()).unwrap_or(0.0);
    let t = t * svg_transform(node.attribute("transform").unwrap_or(""));
    let filled = style("fill").map_or(filled, |f| f != "none");
    let even = style("fill-rule").map_or(even, |r| r == "evenodd");
    let path = match name {
        // What can be read of a path with an error in it is drawn up to there.
        "path" => node.attribute("d").map(read_path),
        "rect" => {
            let r = kurbo::Rect::from_origin_size((num("x"), num("y")), (num("width"), num("height")));
            let rx = if node.has_attribute("rx") { num("rx") } else { num("ry") };
            let ry = if node.has_attribute("ry") { num("ry") } else { rx };
            let (rx, ry) = (rx.min(r.width() / 2.0), ry.min(r.height() / 2.0));
            Some(if rx > 0.0 && ry > 0.0 {
                // Round corners on a rectangle squashed so they are circles, then stretched back.
                let k = rx / ry;
                let flat = kurbo::Rect::new(r.x0, r.y0 * k, r.x1, r.y1 * k).to_rounded_rect(rx);
                Affine::scale_non_uniform(1.0, 1.0 / k) * flat.to_path(1e-3 * rx)
            } else {
                r.to_path(0.1)
            })
        }
        "circle" => Some(oval(num("cx"), num("cy"), num("r"), num("r"))),
        "ellipse" => Some(oval(num("cx"), num("cy"), num("rx"), num("ry"))),
        "polygon" | "polyline" => {
            let mut p = BezPath::new();
            for (k, c) in numbers(node.attribute("points").unwrap_or("")).chunks_exact(2).enumerate() {
                if k == 0 { p.move_to((c[0], c[1])) } else { p.line_to((c[0], c[1])) }
            }
            Some(p)
        }
        _ => None,
    };
    if let Some(p) = path.filter(|p| filled && !p.elements().is_empty()) {
        out.push((loops(&(t * p), steps), if even { FillRule::EvenOdd } else { FillRule::NonZero }));
    }
    for c in node.children() {
        svg_shapes(c, t, filled, even, steps, out);
    }
}

fn oval(x: f64, y: f64, rx: f64, ry: f64) -> BezPath {
    if rx <= 0.0 || ry <= 0.0 {
        return BezPath::new();
    }
    Affine::translate((x, y)) * Affine::scale_non_uniform(rx, ry) * kurbo::Circle::new((0.0, 0.0), 1.0).to_path(1e-3)
}

fn read_path(d: &str) -> BezPath {
    if let Ok(p) = BezPath::from_svg(d) {
        return p;
    }
    // Shorter and shorter until it reads: errors are rare, and near the end of a cut-off file.
    let starts: Vec<usize> = d.char_indices().filter(|(_, c)| c.is_ascii_alphabetic() && *c != 'e' && *c != 'E').map(|(i, _)| i).collect();
    starts.iter().rev().take(64).find_map(|&i| BezPath::from_svg(&d[..i]).ok()).unwrap_or_default()
}

/// A file's shapes, centred, their longer side `size` long, Y up.
pub fn svg_loops(text: &str, size: f64, steps: usize) -> Result<Vec<Vec<DVec2>>, String> {
    let options = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
    let doc = roxmltree::Document::parse_with_options(text, options).map_err(|e| e.to_string())?;
    let mut shapes = Vec::new();
    svg_shapes(doc.root_element(), Affine::IDENTITY, true, false, steps, &mut shapes);
    let (lo, hi) = shapes.iter().flat_map(|s| s.0.iter().flatten()).fold((DVec2::MAX, DVec2::MIN), |(a, b), p| (a.min(DVec2::new(p.x, p.y)), b.max(DVec2::new(p.x, p.y))));
    let long = (hi - lo).max_element();
    if !(long > 0.0) {
        return Ok(Vec::new());
    }
    let mid = (lo + hi) / 2.0;
    for p in shapes.iter_mut().flat_map(|s| s.0.iter_mut().flatten()) {
        (p.x, p.y) = ((p.x - mid.x) * 100.0 / long, (mid.y - p.y) * 100.0 / long);
    }
    let mut out = join(shapes);
    out.iter_mut().flatten().for_each(|p| *p *= size / 100.0);
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------
// The nodes

/// textInput as the reference keeps it: each character's code in hexadecimal, a space between.
pub fn to_codes(text: &str) -> String {
    text.chars().map(|c| format!("{:02X}", c as u32)).collect::<Vec<_>>().join(" ")
}

pub fn from_codes(codes: &str) -> String {
    codes.split_whitespace().filter_map(|c| u32::from_str_radix(c, 16).ok().and_then(char::from_u32)).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Type,
    Svg,
    Extrude,
}

struct TypeNode {
    kind: Kind,
}

fn text_of(d: &NodeData, at: usize) -> String {
    string(d.value(at))
}

fn string(v: &PlugValue) -> String {
    match v {
        PlugValue::String(s) => s.clone(),
        _ => String::new(),
    }
}

impl NodeBehavior for TypeNode {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let (out, mesh) = match self.kind {
            Kind::Type => {
                let (font, style) = (text_of(d, FONT), text_of(d, STYLE));
                let look = Look {
                    font: &font,
                    style: &style,
                    size: d.float(SIZE),
                    align: d.int(ALIGN),
                    tracking: d.float(TRACKING),
                    leading: d.float(LEADING),
                    word_space: d.float(WORD_SPACE),
                };
                let l = type_loops(&from_codes(&text_of(d, TEXT)), &look, d.int(RESOLUTION).clamp(1, 64) as usize);
                (TYPE_OUT, Some(Arc::new(crate::outlines::flat_mesh(l))))
            }
            Kind::Svg => {
                let file = text_of(d, SVG_FILE);
                let read = if file.is_empty() { Ok(Vec::new()) } else { read_svg(&file, d.float(SVG_SIZE), d.int(SVG_RESOLUTION).clamp(1, 64) as usize) };
                let l = read.unwrap_or_else(|e| {
                    log::warn!("{file}: {e}");
                    Vec::new()
                });
                (SVG_OUT, Some(Arc::new(crate::outlines::flat_mesh(l))))
            }
            Kind::Extrude => {
                let flat = match d.value(EX_IN) {
                    PlugValue::Mesh(m) => m.clone(),
                    _ => None,
                };
                let deep = d.float(EX_DISTANCE);
                let made = match flat {
                    Some(m) if d.bool(EX_ON) && deep.abs() > 1e-12 => Some(Arc::new(crate::outlines::extrude_mesh(&m, deep, d.int(EX_DIVISIONS).clamp(1, 1000) as usize))),
                    m => m,
                };
                (EX_OUT, made)
            }
        };
        d.set_output(out, PlugValue::Mesh(mesh));
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn read_svg(file: &str, size: f64, steps: usize) -> Result<Vec<Vec<DVec2>>, String> {
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    svg_loops(&String::from_utf8_lossy(&bytes), size, steps)
}

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        types::register_builtins();
        let stored = flags::INPUT | flags::STORABLE;
        let text = |name: &str, def: &str, doc: &str| AttrDef { name: name.into(), ty: PlugType::String, default_value: PlugValue::String(def.into()), flags: stored, doc: doc.into(), ..Default::default() };
        let out = || mesh_attr("outputMesh", "", flags::OUTPUT | flags::HIDDEN, "The mesh.");
        let node = |name: &str, kind: Kind, doc: &str, attrs: Vec<AttrDef>| {
            let t = NodeType { name: name.into(), icon: "letter-t".into(), doc: doc.into(), own_attrs: attrs, create: Some(Arc::new(move || Box::new(TypeNode { kind }))), ..Default::default() };
            types::register_type(t).expect(name);
        };
        node(
            "type",
            Kind::Type,
            "Flat letters from a text and a font.",
            vec![
                text("textInput", &to_codes("3D Type"), "The text: each character's code in hexadecimal, a space between. aztekType -edit -text takes it as it is."),
                text("currentFont", "Lucida Sans Unicode", "The font's name."),
                text("currentStyle", "Regular", "The font's style: Regular, Bold, Italic."),
                float_attr("fontSize", 10.0, "The letters' size.", Some(0.0), None),
                int_in("alignmentMode", "", 1, "1 left, 2 the middle, 3 right."),
                float_attr("tracking", 0.0, "Space added after every letter, percent of the size.", None, None),
                float_attr("leadingScale", 1.0, "How far lines are apart, against the font's own distance.", Some(0.0), None),
                float_attr("spaceWidthScale", 1.0, "How wide spaces are, against the font's own.", Some(0.0), None),
                int_in("curveResolution", "", 4, "Lines to each curve."),
                out(),
            ],
        );
        node(
            "svgToPoly",
            Kind::Svg,
            "Flat shapes from an SVG file.",
            vec![
                text("svgFilepath", "", "The file. It is read again when the node is worked out again."),
                float_attr("svgSize", 10.0, "How long the longer side is.", Some(0.0), None),
                int_in("curveResolution", "", 6, "Lines to each curve."),
                out(),
            ],
        );
        node(
            "typeExtrude",
            Kind::Extrude,
            "Depth for the flat meshes type and svgToPoly make.",
            vec![
                mesh_attr("inputMesh", "", flags::INPUT | flags::HIDDEN, "The flat mesh."),
                store_bool("enableExtrusion", true, "Off: the flat mesh as it is."),
                float_attr("extrudeDistance", 1.8, "How deep.", None, None),
                int_in("extrudeDivisions", "", 1, "Rows of faces along the sides."),
                out(),
            ],
        );
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// aztekType

fn type_of(g: &Graph, id: NodeId) -> &str {
    g.node(id).map_or("", |n| n.ty().name.as_str())
}

/// The type, svgToPoly and typeExtrude nodes behind an object, a shape or one of them.
fn behind(g: &Graph, id: NodeId) -> (Option<NodeId>, Option<NodeId>) {
    let (mut source, mut extrude) = (None, None);
    let mut todo = vec![crate::components::as_mesh(g, id).unwrap_or(id)];
    let mut seen = std::collections::HashSet::new();
    let links = g.connections();
    while let Some(n) = todo.pop() {
        if !seen.insert(n) {
            continue;
        }
        match type_of(g, n) {
            "type" | "svgToPoly" => source = source.or(Some(n)),
            "typeExtrude" => {
                extrude = extrude.or(Some(n));
            }
            _ => {}
        }
        todo.extend(links.iter().filter(|(to, _)| to.node == n).map(|(_, from)| from.node));
    }
    (source, extrude)
}

fn target(s: &Session, a: &Args) -> CmdResult<Option<NodeId>> {
    match objects(s, a).first() {
        Some(n) => match s.graph.find(n)? {
            Some(id) => Ok(Some(id)),
            None => fail!("aztekType: no object matches name: {n}"),
        },
        None => Ok(s.graph.selection().iter().copied().find(|&id| behind(&s.graph, id).0.is_some())),
    }
}

fn plug(n: NodeId, at: usize) -> PlugRef {
    PlugRef::new(n, at as i32)
}

fn set(g: &mut Graph, a: &Args, source: NodeId, extrude: Option<NodeId>) -> CmdResult<()> {
    let svg = type_of(g, source) == "svgToPoly";
    let whole = |name: &str| a.get(name).and_then(Value::as_i64).map(PlugValue::Int);
    let real = |name: &str| a.get(name).and_then(Value::as_f64).map(PlugValue::Float);
    let words = |name: &str| a.has(name).then(|| PlugValue::String(a.string(name, "")));
    let mut to: Vec<(NodeId, usize, Option<PlugValue>)> = Vec::new();
    if svg {
        to.extend([(source, SVG_FILE, words("svg")), (source, SVG_SIZE, real("size")), (source, SVG_RESOLUTION, whole("curveResolution"))]);
    } else {
        let align = a.has("alignment").then(|| match a.string("alignment", "").to_lowercase().as_str() {
            "center" | "centre" | "middle" => 2,
            "right" => 3,
            _ => 1,
        });
        to.extend([
            (source, TEXT, a.has("text").then(|| PlugValue::String(to_codes(&a.string("text", ""))))),
            (source, FONT, words("font")),
            (source, STYLE, words("style")),
            (source, SIZE, real("size")),
            (source, ALIGN, align.map(PlugValue::Int)),
            (source, RESOLUTION, whole("curveResolution")),
        ]);
    }
    if let Some(e) = extrude {
        to.push((e, EX_DISTANCE, real("depth")));
    }
    for (n, at, v) in to {
        if let Some(v) = v {
            g.set_value(plug(n, at), v)?;
        }
    }
    Ok(())
}

fn command(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        if a.bool("fonts") {
            let mut names: Vec<String> = fonts().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).filter(|n| !n.starts_with('.')).collect();
            names.sort_by_key(|n| n.to_lowercase());
            names.dedup();
            return Ok(json!(names));
        }
        if a.bool("styles") {
            return Ok(json!(styles(&a.string("font", ""))));
        }
        let Some(id) = target(s, a)? else { return Ok(Value::Null) };
        let g = &s.graph;
        let (Some(source), extrude) = behind(g, id) else { return Ok(Value::Null) };
        let node = g.node(source).unwrap();
        let depth = extrude.and_then(|e| g.node(e)).map_or(json!(0.0), |e| json!(e.float(EX_DISTANCE)));
        let extrude = extrude.map(|e| g.path(e));
        return Ok(if type_of(g, source) == "svgToPoly" {
            json!({"node": g.path(source), "extrude": extrude, "svg": string(node.value(SVG_FILE)), "size": node.float(SVG_SIZE), "curveResolution": node.int(SVG_RESOLUTION), "depth": depth})
        } else {
            let align = ["left", "left", "center", "right"][node.int(ALIGN).clamp(0, 3) as usize];
            json!({"node": g.path(source), "extrude": extrude, "text": from_codes(&string(node.value(TEXT))), "font": string(node.value(FONT)), "style": string(node.value(STYLE)),
                   "size": node.float(SIZE), "alignment": align, "curveResolution": node.int(RESOLUTION), "depth": depth})
        });
    }
    if a.bool("edit") {
        let found = target(s, a)?.map(|id| behind(&s.graph, id));
        let Some((Some(source), extrude)) = found else { fail!("aztekType: select a type or SVG mesh, or name one") };
        let g = &mut s.graph;
        g.open_chunk("Edit Type");
        let r = set(g, a, source, extrude);
        g.close_chunk();
        r?;
        let name = g.path(source);
        if a.has("svg") {
            // The same file named again is read again.
            s.run("dgdirty", json!({"args": [name]}))?;
        }
        return Ok(json!(name));
    }
    let svg = a.has("svg");
    if svg {
        let file = a.string("svg", "");
        match read_svg(&file, 10.0, 1) {
            Err(e) => fail!("aztekType: {file}: {e}"),
            Ok(l) if l.is_empty() => fail!("aztekType: {file} has no filled shape"),
            Ok(_) => {}
        }
    }
    let g = &mut s.graph;
    g.open_chunk(if svg { "Create SVG" } else { "Create Type" });
    let r = (|| -> CmdResult {
        let (ty, name, out) = if svg { ("svgToPoly", "svgMesh1", SVG_OUT) } else { ("type", "typeMesh1", TYPE_OUT) };
        let source = g.create_node(&types::find(ty).expect("registered"), &format!("{ty}1"), NO_NODE, true)?;
        let extrude = g.create_node(&types::find("typeExtrude").expect("registered"), "typeExtrude1", NO_NODE, true)?;
        if svg {
            g.set_value(plug(extrude, EX_DISTANCE), PlugValue::Float(1.0))?;
        } else {
            let font = first_font();
            let style = styles(&font).into_iter().next().unwrap_or_else(|| "Regular".into());
            g.set_value(plug(source, FONT), PlugValue::String(font))?;
            g.set_value(plug(source, STYLE), PlugValue::String(style))?;
        }
        set(g, a, source, Some(extrude))?;
        let (tr, shape) = crate::mesh_nodes::create_mesh_node(g, &a.string("name", name))?;
        g.connect(&plug(source, out), &plug(extrude, EX_IN), false)?;
        g.connect(&plug(extrude, EX_OUT), &plug(shape, MeshNode::IN_MESH), true)?;
        g.select(&[tr], SelectMode::Replace);
        Ok(json!([g.path(tr), g.path(source), g.path(extrude)]))
    })();
    g.close_chunk();
    r
}

pub fn register(c: &mut Commands<Session>) {
    register_types();
    c.register(
        Cmd::new(
            "aztekType",
            "Makes text or an SVG file's shapes a mesh that follows its type or svgToPoly node, and edits one: Create > Type, Create > SVG and the Type window. Returns [transform, node, typeExtrude]. With -query, what the named or selected one is made of.",
            command,
        )
        .positional("with -edit and -query, the mesh or its node; the selected one when none")
        .flag(f("text", "t", ArgType::String, "The text; lines apart by a line break."))
        .flag(f("font", "f", ArgType::String, "The font's name."))
        .flag(f("style", "st", ArgType::String, "The font's style: Regular, Bold, Italic."))
        .flag(f("svg", "sf", ArgType::String, "An SVG file to make the shapes of, in place of text."))
        .flag(f("size", "s", ArgType::Float, "The letters' size, or the longer side of an SVG's shapes: 10."))
        .flag(f("alignment", "al", ArgType::String, "left, center or right."))
        .flag(f("curveResolution", "cr", ArgType::Int, "Lines to each curve: 4 for text, 6 for SVG."))
        .flag(f("depth", "d", ArgType::Float, "How deep the shapes are extruded: 1.8 for text, 1 for SVG."))
        .flag(f("name", "n", ArgType::String, "The mesh's name."))
        .flag(f("fonts", "fs", ArgType::Bool, "With -query: the fonts there are."))
        .flag(f("styles", "sts", ArgType::Bool, "With -query -font: the styles that font has."))
        .flag(f("edit", "e", ArgType::Bool, "Change the named or selected type or SVG."))
        .flag(f("query", "q", ArgType::Bool, "What the named or selected type or SVG is made of.")),
    );
}
