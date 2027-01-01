//! The OpenGL viewport, for machines whose graphics have no Vulkan driver (#315): OpenGL 3.3 core in a context the shell
//! makes and keeps current, drawing the Legacy renderer's shaded surfaces, materials in their colours, wireframes,
//! components, curves, manipulators and the guides, straight into the shell's framebuffer. The Default renderer, the post
//! effects, textures, scene lights and USD stages stay with Vulkan: here a material draws in its colour under the default
//! key and fill.
//!
//! Draws arrive as they do for Vulkan, through `Gpu` and `Renderer`, so the viewport's own code is the same for both. The
//! vertex shaders take Vulkan's clip space (y down, depth 0 to 1, reversed) to OpenGL's.

use std::cell::Cell;
use std::num::NonZeroU32;
use std::rc::Rc;

use ash::vk;
use glow::HasContext;

use crate::gpu::{Buffer, Gpu};
use crate::render::Kind;

/// The draw constants as a uniform block: the material's, which begin with every other pipeline's (`Push`), and room for
/// the Realtime renderer's, which this viewport doesn't draw.
const CONSTANTS_SIZE: usize = 256;

const HEAD: &str = "#version 330 core
layout(std140) uniform PC { mat4 mvp; vec4 n0; vec4 n1; vec4 n2; vec4 color; vec4 uv; vec4 frame; vec4 misc; vec4 gain; vec4 offs; vec4 ambient; vec4 incandescence; } pc;
";

/// Colour management: whether the view transform is on, its table's size and its shaper's log2 range; and the table.
const COLOR_HEAD: &str = "layout(std140) uniform CM { vec4 on; } cm;
uniform sampler3D u_view;
";

/// Vulkan's clip space to OpenGL's: y up, and depth from 0..w to -w..w. Reversed depth is kept, so the depth test is
/// the same (greater or equal, cleared to 0).
const TO_GL: &str = "    gl_Position.y = -gl_Position.y;
    gl_Position.z = 2.0 * gl_Position.z - gl_Position.w;
";

fn shaded_vs() -> String {
    format!(
        "{HEAD}layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
out vec3 v_nrm;
out vec3 v_rot;
void main() {{
    gl_Position = pc.mvp * vec4(a_pos, 1.0);
    gl_Position.z *= 1.0 + pc.n0.w;
    v_nrm = vec3(dot(pc.n0.xyz, a_nrm), dot(pc.n1.xyz, a_nrm), dot(pc.n2.xyz, a_nrm));
    v_rot = vec3(dot(pc.n0.xyz, a_pos), dot(pc.n1.xyz, a_pos), dot(pc.n2.xyz, a_pos));
{TO_GL}}}
"
    )
}

/// The default key and fill of `render.rs`'s shaded and material shaders, and their sRGB curve.
const DEFAULT_LIGHT: &str = "vec3 to_srgb(vec3 c) {
    c = clamp(c, 0.0, 1.0);
    return mix(12.92 * c, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(vec3(0.0031308), c));
}
// What the view shows of a linear colour: through the scene's view transform with colour management on, as the Vulkan
// viewport's last pass shows it; the sRGB curve with it off.
vec3 shown(vec3 lin) {
    if (cm.on.x < 0.5) return to_srgb(lin);
    vec3 s = clamp((log2(max(clamp(lin, 0.0, 1.0), vec3(exp2(cm.on.z)))) - cm.on.z) / (cm.on.w - cm.on.z), 0.0, 1.0);
    return texture(u_view, (s * (cm.on.y - 1.0) + 0.5) / cm.on.y).rgb;
}
vec3 facet_or(vec3 n) {
    // Flat shading: n2.w set, the facet's own normal.
    if (pc.n2.w > 0.5) {
        return normalize(cross(dFdx(v_rot), dFdy(v_rot)));
    }
    return normalize(n);
}
float key_and_fill(vec3 n) {
    // A key from above and left of the camera plus a weaker fill, both sides lit.
    vec3 k = normalize(vec3(-0.45, 0.6, 0.65));
    vec3 f = normalize(vec3(0.6, -0.2, 0.75));
    return 0.75 * abs(dot(n, k)) + 0.3 * abs(dot(n, f));
}
";

fn shaded_fs() -> String {
    format!(
        "{HEAD}{COLOR_HEAD}in vec3 v_nrm;
in vec3 v_rot;
out vec4 out_color;
{DEFAULT_LIGHT}void main() {{
    vec3 n = facet_or(v_nrm);
    vec3 lin = pc.color.rgb * (0.12 + 0.95 * key_and_fill(n));
    out_color = vec4(shown(max(lin, vec3(0.0))), pc.color.a);
}}
"
    )
}

fn line_vs() -> String {
    format!(
        "{HEAD}layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_color;
out vec4 v_color;
void main() {{
    gl_Position = pc.mvp * vec4(a_pos, 1.0);
    gl_Position.z *= 1.0 + pc.n0.w;
    gl_PointSize = pc.n1.w;
    v_color = a_color * pc.color;
{TO_GL}}}
"
    )
}

fn line_fs() -> String {
    format!(
        "{HEAD}in vec4 v_color;
out vec4 out_color;
void main() {{
    out_color = v_color;
}}
"
    )
}

/// `render.rs`'s smoothed lines: bands a pixel wider than the line, their edges fading over a pixel (#203).
fn smooth_vs() -> String {
    format!(
        "{HEAD}layout(location = 0) in vec3 a_p0;
layout(location = 1) in vec3 a_p1;
layout(location = 2) in vec4 a_color;
layout(location = 3) in vec2 a_tv;
out vec4 v_color;
out float v_dist;
void main() {{
    vec4 c0 = pc.mvp * vec4(a_p0, 1.0);
    vec4 c1 = pc.mvp * vec4(a_p1, 1.0);
    float near = 1e-5;
    v_color = a_color * pc.color;
    v_dist = 0.0;
    if (c0.w < near && c1.w < near) {{
        gl_Position = vec4(4.0, 4.0, 0.0, 1.0);
        return;
    }}
    if (c0.w < near) {{
        c0 = mix(c0, c1, (near - c0.w) / (c1.w - c0.w));
    }}
    if (c1.w < near) {{
        c1 = mix(c1, c0, (near - c1.w) / (c0.w - c1.w));
    }}
    vec2 half_vp = 0.5 * pc.n2.xy;
    vec2 s0 = c0.xy / c0.w * half_vp;
    vec2 s1 = c1.xy / c1.w * half_vp;
    vec2 d = s1 - s0;
    float len = length(d);
    vec2 dir = len > 1e-6 ? d / len : vec2(1.0, 0.0);
    vec2 nrm = vec2(-dir.y, dir.x);
    float w = pc.n2.z + 1.0;
    vec4 c = mix(c0, c1, a_tv.x);
    c.xy += nrm * (a_tv.y * w) / half_vp * c.w;
    gl_Position = c;
    gl_Position.z *= 1.0 + pc.n0.w;
    v_dist = a_tv.y * w;
{TO_GL}}}
"
    )
}

fn smooth_fs() -> String {
    format!(
        "{HEAD}in vec4 v_color;
in float v_dist;
out vec4 out_color;
void main() {{
    float cover = clamp(pc.n2.z + 0.5 - abs(v_dist), 0.0, 1.0);
    out_color = vec4(v_color.rgb, v_color.a * cover);
}}
"
    )
}

fn material_vs() -> String {
    format!(
        "{HEAD}layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec2 a_uv;
out vec3 v_nrm;
out vec3 v_rot;
void main() {{
    gl_Position = pc.mvp * vec4(a_pos, 1.0);
    gl_Position.z *= 1.0 + pc.n0.w;
    v_nrm = vec3(dot(pc.n0.xyz, a_nrm), dot(pc.n1.xyz, a_nrm), dot(pc.n2.xyz, a_nrm));
    v_rot = vec3(dot(pc.n0.xyz, a_pos), dot(pc.n1.xyz, a_pos), dot(pc.n2.xyz, a_pos));
{TO_GL}}}
"
    )
}

/// The Legacy material shader with no light block: what `render.rs`'s MATERIAL_FS draws under the default lighting, or
/// unlit for a surface shader.
fn material_fs() -> String {
    format!(
        "{HEAD}{COLOR_HEAD}in vec3 v_nrm;
in vec3 v_rot;
out vec4 out_color;
{DEFAULT_LIGHT}void main() {{
    vec3 base = pc.color.rgb;
    vec3 lin = base + pc.incandescence.rgb;
    if (pc.gain.w > 0.5) {{
        vec3 n = facet_or(v_nrm);
        lin = base * pc.offs.w * (0.12 + 0.95 * key_and_fill(n)) + pc.ambient.rgb * base + pc.incandescence.rgb;
    }}
    out_color = vec4(shown(max(lin, vec3(0.0))), pc.color.a);
}}
"
    )
}

/// Every program's source, for the tests.
pub(crate) fn sources() -> Vec<(&'static str, String, String)> {
    vec![
        ("shaded", shaded_vs(), shaded_fs()),
        ("lines", line_vs(), line_fs()),
        ("smooth lines", smooth_vs(), smooth_fs()),
        ("material", material_vs(), material_fs()),
    ]
}

/// Asks the shell's OpenGL for its functions by name.
pub type Loader = unsafe extern "C" fn(name: *const std::os::raw::c_char, user: *mut std::ffi::c_void) -> *const std::ffi::c_void;

/// One view's OpenGL: the shell's context, current whenever the view is called to draw.
pub struct GlGpu {
    pub gl: Rc<glow::Context>,
    pub extent: vk::Extent2D,
    /// The framebuffer the shell draws the view into; 0 the window's own.
    pub framebuffer: u32,
    /// Samples per pixel of that framebuffer.
    pub samples: u32,
    vao: glow::VertexArray,
    /// Buffers let go of since the last frame: deleted when the context is next current.
    garbage: Vec<u32>,
    pub version: String,
}

impl GlGpu {
    /// # Safety
    /// The context the loader answers for must be current.
    pub unsafe fn new(loader: Loader, user: *mut std::ffi::c_void, width: u32, height: u32, samples: u32) -> Result<GlGpu, String> {
        let mut gl = glow::Context::from_loader_function_cstr(|name| loader(name.as_ptr(), user));
        // AZTEK_GL_DEBUG: the driver's messages on the terminal, as they happen.
        if std::env::var("AZTEK_GL_DEBUG").is_ok() && gl.supports_debug() {
            gl.enable(glow::DEBUG_OUTPUT);
            gl.enable(glow::DEBUG_OUTPUT_SYNCHRONOUS);
            gl.debug_message_callback(|_, kind, id, severity, msg| eprintln!("gl: {kind:#x} {id} {severity:#x} {msg}"));
        }
        let major = gl.get_parameter_i32(glow::MAJOR_VERSION);
        let minor = gl.get_parameter_i32(glow::MINOR_VERSION);
        if (major, minor) < (3, 3) {
            return Err(format!("OpenGL {major}.{minor}: the viewport needs 3.3 or later"));
        }
        let version = format!("{} ({})", gl.get_parameter_string(glow::VERSION), gl.get_parameter_string(glow::RENDERER));
        let vao = gl.create_vertex_array()?;
        Ok(GlGpu { gl: Rc::new(gl), extent: vk::Extent2D { width: width.max(1), height: height.max(1) }, framebuffer: 0, samples: samples.max(1), vao, garbage: Vec::new(), version })
    }

    pub fn buffer_with<T: bytemuck::Pod>(&self, _usage: vk::BufferUsageFlags, data: &[T]) -> Buffer {
        let gl = &self.gl;
        unsafe {
            let b = gl.create_buffer().expect("an OpenGL buffer");
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
            let bytes: &[u8] = bytemuck::cast_slice(data);
            // Never empty: a draw may still bind it.
            if bytes.is_empty() {
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &[0u8; 16], glow::STATIC_DRAW);
            } else {
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            Buffer { buffer: vk::Buffer::null(), alloc: None, gl: b.0.get() }
        }
    }

    pub fn drop_buffer(&mut self, b: Buffer) {
        if b.gl != 0 {
            self.garbage.push(b.gl);
        }
    }

    fn free_garbage(&mut self) {
        for name in self.garbage.drain(..) {
            if let Some(n) = NonZeroU32::new(name) {
                unsafe { self.gl.delete_buffer(glow::NativeBuffer(n)) };
            }
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.extent = vk::Extent2D { width: width.max(1), height: height.max(1) };
    }

    fn bind_target(&self) {
        unsafe { self.gl.bind_framebuffer(glow::FRAMEBUFFER, NonZeroU32::new(self.framebuffer).map(glow::NativeFramebuffer)) };
    }

    pub fn begin_frame(&mut self) -> Option<u32> {
        if self.extent.width == 0 || self.extent.height == 0 {
            return None;
        }
        self.free_garbage();
        self.bind_target();
        unsafe { self.gl.bind_vertex_array(Some(self.vao)) };
        Some(0)
    }

    pub fn begin_scene(&mut self, clear: [f32; 4]) {
        let gl = &self.gl;
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.viewport(0, 0, self.extent.width as i32, self.extent.height as i32);
            gl.color_mask(true, true, true, true);
            gl.depth_mask(true);
            gl.clear_color(clear[0], clear[1], clear[2], clear[3]);
            // Reversed depth: far is 0.
            gl.clear_depth_f64(0.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(0, 0, self.extent.width as i32, self.extent.height as i32);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.enable(glow::PROGRAM_POINT_SIZE);
            if self.samples > 1 {
                gl.enable(glow::MULTISAMPLE);
            }
        }
    }

    /// The guides draw over the scene, with its depth, as Vulkan's overlay pass has it.
    pub fn begin_overlay(&mut self) {
        let gl = &self.gl;
        unsafe {
            gl.viewport(0, 0, self.extent.width as i32, self.extent.height as i32);
            gl.scissor(0, 0, self.extent.width as i32, self.extent.height as i32);
        }
    }

    /// The shell shows the framebuffer: nothing is presented here. Leaves the state as the shell's painter expects it.
    pub fn end_frame(&mut self) -> bool {
        let gl = &self.gl;
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.depth_mask(true);
            gl.use_program(None);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
        true
    }

    /// The framebuffer as RGB rows from the top, for screenshots and tests.
    pub fn read_back(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        let (w, h) = (self.extent.width, self.extent.height);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        let gl = &self.gl;
        unsafe {
            // A multisampled framebuffer can't be read: resolved into one of a sample a pixel first.
            let fb = gl.create_framebuffer()?;
            let rb = gl.create_renderbuffer()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w as i32, h as i32);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(fb));
            gl.framebuffer_renderbuffer(glow::DRAW_FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb));
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, NonZeroU32::new(self.framebuffer).map(glow::NativeFramebuffer));
            gl.disable(glow::SCISSOR_TEST);
            gl.blit_framebuffer(0, 0, w as i32, h as i32, 0, 0, w as i32, h as i32, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb));
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut rgba)));
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.delete_framebuffer(fb);
            gl.delete_renderbuffer(rb);
            self.bind_target();
        }
        let mut out = Vec::with_capacity((w * h * 3) as usize);
        for row in (0..h as usize).rev() {
            for px in rgba[row * w as usize * 4..(row + 1) * w as usize * 4].chunks(4) {
                out.extend_from_slice(&px[..3]);
            }
        }
        Ok((w, h, out))
    }
}

impl Drop for GlGpu {
    /// The shell has the view's context current when the view goes.
    fn drop(&mut self) {
        self.free_garbage();
        unsafe { self.gl.delete_vertex_array(self.vao) };
    }
}

/// How a pipeline's vertices are laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    /// ShadedVertex: position, normal.
    Shaded,
    /// LineVertex: position, colour.
    Line,
    SmoothLine,
    /// ShadedVertex, with UVs in a second buffer.
    Material,
}

/// What a Kind draws with: program, layout, primitive, depth test, depth write, back faces culled.
struct State {
    program: usize,
    layout: Layout,
    mode: u32,
    test: bool,
    write: bool,
    cull: bool,
}

fn state(kind: Kind) -> State {
    let s = |program, layout, mode, test, write, cull| State { program, layout, mode, test, write, cull };
    match kind {
        Kind::Shaded => s(0, Layout::Shaded, glow::TRIANGLES, true, true, false),
        Kind::ShadedCull => s(0, Layout::Shaded, glow::TRIANGLES, true, true, true),
        Kind::Tint => s(0, Layout::Shaded, glow::TRIANGLES, true, false, false),
        // Harold's outlines, which this viewport never draws.
        Kind::Fill => s(0, Layout::Shaded, glow::TRIANGLES, false, false, false),
        Kind::Lines => s(1, Layout::Line, glow::LINES, true, true, false),
        Kind::LinesOnTop => s(1, Layout::Line, glow::LINES, false, false, false),
        Kind::Points => s(1, Layout::Line, glow::POINTS, true, false, false),
        Kind::PointsOnTop => s(1, Layout::Line, glow::POINTS, false, false, false),
        Kind::ColorTris => s(1, Layout::Line, glow::TRIANGLES, true, true, false),
        Kind::ColorTrisOnTop => s(1, Layout::Line, glow::TRIANGLES, false, false, false),
        Kind::SmoothLines => s(2, Layout::SmoothLine, glow::TRIANGLES, true, false, false),
        Kind::Material => s(3, Layout::Material, glow::TRIANGLES, true, true, false),
        Kind::MaterialCull => s(3, Layout::Material, glow::TRIANGLES, true, true, true),
        Kind::MaterialBlend => s(3, Layout::Material, glow::TRIANGLES, true, false, false),
        Kind::MaterialBlendCull => s(3, Layout::Material, glow::TRIANGLES, true, false, true),
    }
}

pub struct GlRenderer {
    gl: Rc<glow::Context>,
    programs: Vec<glow::Program>,
    constants: glow::Buffer,
    /// Colour management's constants and view transform table, and the management they were made for.
    color: glow::Buffer,
    view_table: glow::Texture,
    color_generation: Cell<u64>,
    kind: Cell<Kind>,
    /// The widths lines can be drawn at.
    line_range: [f32; 2],
}

unsafe fn program(gl: &glow::Context, name: &str, vs: &str, fs: &str) -> Result<glow::Program, String> {
    let p = gl.create_program()?;
    let mut shaders = Vec::new();
    for (stage, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
        let sh = gl.create_shader(stage)?;
        gl.shader_source(sh, src);
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            return Err(format!("OpenGL {name} shader: {}", gl.get_shader_info_log(sh)));
        }
        gl.attach_shader(p, sh);
        shaders.push(sh);
    }
    gl.link_program(p);
    if !gl.get_program_link_status(p) {
        return Err(format!("OpenGL {name} program: {}", gl.get_program_info_log(p)));
    }
    for sh in shaders {
        gl.detach_shader(p, sh);
        gl.delete_shader(sh);
    }
    if let Some(i) = gl.get_uniform_block_index(p, "PC") {
        gl.uniform_block_binding(p, i, 0);
    }
    if let Some(i) = gl.get_uniform_block_index(p, "CM") {
        gl.uniform_block_binding(p, i, 1);
    }
    if let Some(at) = gl.get_uniform_location(p, "u_view") {
        gl.use_program(Some(p));
        gl.uniform_1_i32(Some(&at), 1);
        gl.use_program(None);
    }
    Ok(p)
}

fn debug() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("AZTEK_GL_DEBUG").is_ok())
}

impl GlRenderer {
    /// AZTEK_GL_DEBUG: the first error after each call, by the call's name.
    fn check(&self, what: &str) {
        if debug() {
            let e = unsafe { self.gl.get_error() };
            if e != 0 {
                eprintln!("gl error {e:#x} after {what} ({:?})", state(self.kind.get()).layout);
            }
        }
    }

    pub fn new(g: &GlGpu) -> GlRenderer {
        Self::try_new(g).unwrap_or_else(|e| panic!("{e}"))
    }

    pub fn try_new(g: &GlGpu) -> Result<GlRenderer, String> {
        let gl = g.gl.clone();
        unsafe {
            let mut programs = Vec::new();
            for (name, vs, fs) in sources() {
                programs.push(program(&gl, name, &vs, &fs)?);
            }
            let constants = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(constants));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, CONSTANTS_SIZE as i32, glow::DYNAMIC_DRAW);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            let mut range = [1.0f32; 2];
            gl.get_parameter_f32_slice(glow::ALIASED_LINE_WIDTH_RANGE, &mut range);
            // A forward-compatible context (macOS's only kind) draws lines a pixel wide and no wider.
            if gl.get_parameter_i32(glow::CONTEXT_FLAGS) as u32 & glow::CONTEXT_FLAG_FORWARD_COMPATIBLE_BIT != 0 {
                range = [1.0, 1.0];
            }
            let color = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(color));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, 16, glow::DYNAMIC_DRAW);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            let view_table = gl.create_texture()?;
            let r = GlRenderer { gl, programs, constants, color, view_table, color_generation: Cell::new(0), kind: Cell::new(Kind::Shaded), line_range: range };
            r.set_color(&aztek_render::color::current());
            Ok(r)
        }
    }

    /// The scene's colour management: its view transform's table and whether it is on, when they changed.
    pub fn set_color(&self, cm: &aztek_render::color::Management) {
        if self.color_generation.get() == cm.generation {
            return;
        }
        self.color_generation.set(cm.generation);
        let lut = cm.view_lut();
        let (size, data) = match &lut {
            Some(l) => (l.size as i32, l.rgba32f()),
            None => (1, vec![0.0f32; 4]),
        };
        let on = [if lut.is_some() { 1.0f32 } else { 0.0 }, size as f32, aztek_render::color::SHAPER_LO, aztek_render::color::SHAPER_HI];
        let gl = &self.gl;
        unsafe {
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.color));
            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytemuck::cast_slice(&on));
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_3D, Some(self.view_table));
            gl.tex_image_3d(glow::TEXTURE_3D, 0, glow::RGBA32F as i32, size, size, size, 0, glow::RGBA, glow::FLOAT, glow::PixelUnpackData::Slice(Some(bytemuck::cast_slice(&data))));
            for p in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_3D, p, glow::LINEAR as i32);
            }
            for p in [glow::TEXTURE_WRAP_S, glow::TEXTURE_WRAP_T, glow::TEXTURE_WRAP_R] {
                gl.tex_parameter_i32(glow::TEXTURE_3D, p, glow::CLAMP_TO_EDGE as i32);
            }
            gl.active_texture(glow::TEXTURE0);
        }
        self.check("set_color");
    }

    pub fn bind(&self, _gpu: &Gpu, kind: Kind) {
        let st = state(kind);
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.programs[st.program]));
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(self.constants));
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(self.color));
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_3D, Some(self.view_table));
            gl.active_texture(glow::TEXTURE0);
            if st.test {
                gl.enable(glow::DEPTH_TEST);
                gl.depth_func(glow::GEQUAL);
            } else {
                gl.disable(glow::DEPTH_TEST);
            }
            gl.depth_mask(st.write);
            if st.cull {
                gl.enable(glow::CULL_FACE);
                gl.cull_face(glow::BACK);
                // Front faces wind counter-clockwise on screen, as the reference's do.
                gl.front_face(glow::CCW);
            } else {
                gl.disable(glow::CULL_FACE);
            }
        }
        self.kind.set(kind);
        self.check("bind");
    }

    pub fn push(&self, _gpu: &Gpu, bytes: &[u8]) {
        let n = bytes.len().min(CONSTANTS_SIZE);
        unsafe {
            self.gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.constants));
            self.gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, &bytes[..n]);
            self.gl.bind_buffer(glow::UNIFORM_BUFFER, None);
        }
        self.check("push");
    }

    unsafe fn attribs(&self, vb: &Buffer, uvs: Option<&Buffer>) {
        let gl = &self.gl;
        for i in 0..4 {
            gl.disable_vertex_attrib_array(i);
        }
        gl.bind_buffer(glow::ARRAY_BUFFER, NonZeroU32::new(vb.gl).map(glow::NativeBuffer));
        let f = |i: u32, size: i32, stride: i32, offset: i32| {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_f32(i, size, glow::FLOAT, false, stride, offset);
        };
        match state(self.kind.get()).layout {
            Layout::Shaded | Layout::Material => {
                f(0, 3, 24, 0);
                f(1, 3, 24, 12);
            }
            Layout::Line => {
                f(0, 3, 28, 0);
                f(1, 4, 28, 12);
            }
            Layout::SmoothLine => {
                f(0, 3, 48, 0);
                f(1, 3, 48, 12);
                f(2, 4, 48, 24);
                f(3, 2, 48, 40);
            }
        }
        if let (Layout::Material, Some(uv)) = (state(self.kind.get()).layout, uvs) {
            gl.bind_buffer(glow::ARRAY_BUFFER, NonZeroU32::new(uv.gl).map(glow::NativeBuffer));
            f(2, 2, 8, 0);
        }
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        self.check("attribs");
    }

    fn mode(&self) -> u32 {
        state(self.kind.get()).mode
    }

    pub fn draw_material(&self, _gpu: &Gpu, vb: &Buffer, uvs: &Buffer, ib: &Buffer, first: u32, count: u32) {
        unsafe {
            self.attribs(vb, Some(uvs));
            self.gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, NonZeroU32::new(ib.gl).map(glow::NativeBuffer));
            self.gl.draw_elements(self.mode(), count as i32, glow::UNSIGNED_INT, (first * 4) as i32);
        }
        self.check("draw_material");
    }

    pub fn draw_range(&self, _gpu: &Gpu, vb: &Buffer, ib: &Buffer, first: u32, count: u32) {
        unsafe {
            self.attribs(vb, None);
            self.gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, NonZeroU32::new(ib.gl).map(glow::NativeBuffer));
            self.gl.draw_elements(self.mode(), count as i32, glow::UNSIGNED_INT, (first * 4) as i32);
        }
        self.check("draw_range");
    }

    pub fn draw(&self, _gpu: &Gpu, vb: &Buffer, ib: Option<(&Buffer, u32)>, count: u32) {
        unsafe {
            self.attribs(vb, None);
            match ib {
                Some((ib, n)) => {
                    self.gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, NonZeroU32::new(ib.gl).map(glow::NativeBuffer));
                    self.gl.draw_elements(self.mode(), n as i32, glow::UNSIGNED_INT, 0);
                }
                None => self.gl.draw_arrays(self.mode(), 0, count as i32),
            }
        }
        self.check("draw");
    }

    pub fn set_line_width(&self, _gpu: &Gpu, w: f32) {
        unsafe { self.gl.line_width(w.clamp(self.line_range[0].max(1.0), self.line_range[1].max(1.0))) };
        self.check("line_width");
    }

    /// x, y from the top left, as Vulkan's; OpenGL's from the bottom left.
    pub fn set_viewport(&self, gpu: &Gpu, x: f32, y: f32, w: f32, h: f32) {
        let height = gpu.extent().height as f32;
        let gy = height - y - h;
        unsafe {
            self.gl.viewport(x as i32, gy as i32, w.max(1.0) as i32, h.max(1.0) as i32);
            self.gl.scissor(x.max(0.0) as i32, gy.max(0.0) as i32, w.max(1.0) as i32, h.max(1.0) as i32);
        }
    }
}

impl Drop for GlRenderer {
    fn drop(&mut self) {
        unsafe {
            for p in self.programs.drain(..) {
                self.gl.delete_program(p);
            }
            self.gl.delete_buffer(self.constants);
            self.gl.delete_buffer(self.color);
            self.gl.delete_texture(self.view_table);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GLSL 3.30 as naga reads it (4.50, with the bindings and locations 3.30 leaves to the driver): the same code.
    fn as_450(src: &str) -> String {
        let (mut ins, mut outs) = (0, 0);
        let mut out = String::new();
        for line in src.lines() {
            let line = if line == "#version 330 core" {
                "#version 450".to_string()
            } else if let Some(rest) = line.strip_prefix("layout(std140) uniform CM") {
                format!("layout(std140, binding = 1) uniform CM{rest}")
            } else if let Some(rest) = line.strip_prefix("layout(std140) uniform") {
                format!("layout(std140, binding = 0) uniform{rest}")
            } else if line == "uniform sampler3D u_view;" {
                // naga reads no combined samplers: the texture and its sampler apart, as Vulkan GLSL has them.
                "layout(binding = 2) uniform texture3D u_view_t;\nlayout(binding = 3) uniform sampler u_view_s;".to_string()
            } else if let Some(rest) = line.strip_prefix("in ") {
                ins += 1;
                format!("layout(location = {}) in {rest}", ins - 1)
            } else if let Some(rest) = line.strip_prefix("out ") {
                outs += 1;
                format!("layout(location = {}) out {rest}", outs - 1)
            } else {
                line.to_string()
            };
            out.push_str(&line.replace("texture(u_view,", "texture(sampler3D(u_view_t, u_view_s),"));
            out.push('\n');
        }
        out
    }

    /// Every program is GLSL 3.30 core, and parses: the vertex stage's outputs in the order the fragment stage reads them.
    #[test]
    fn every_program_parses() {
        for (name, vs, fs) in sources() {
            for (src, stage) in [(vs, naga::ShaderStage::Vertex), (fs, naga::ShaderStage::Fragment)] {
                assert!(src.starts_with("#version 330 core"), "{name}");
                let src = as_450(&src);
                let mut front = naga::front::glsl::Frontend::default();
                front.parse(&naga::front::glsl::Options::from(stage), &src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
            }
        }
    }

    #[test]
    fn the_constants_hold_every_push() {
        assert!(std::mem::size_of::<crate::render::MatPush>() <= CONSTANTS_SIZE);
        assert!(std::mem::size_of::<crate::render::Push>() <= CONSTANTS_SIZE);
    }

    #[test]
    fn every_kind_has_a_state() {
        for k in [Kind::Shaded, Kind::Tint, Kind::Lines, Kind::LinesOnTop, Kind::Points, Kind::PointsOnTop, Kind::ShadedCull, Kind::ColorTris, Kind::ColorTrisOnTop, Kind::Material, Kind::MaterialCull, Kind::MaterialBlend, Kind::MaterialBlendCull, Kind::SmoothLines] {
            let s = state(k);
            assert!(s.program < 4);
            // As the Vulkan pipelines: only solid surfaces, lines and coloured triangles write depth.
            assert_eq!(s.write, matches!(k, Kind::Shaded | Kind::ShadedCull | Kind::Lines | Kind::ColorTris | Kind::Material | Kind::MaterialCull), "{:?}", s.layout);
        }
    }
}
