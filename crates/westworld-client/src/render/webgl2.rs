//! The WebGL2 backend (D23).
//!
//! Two programs, one texture. The terrain program stays a texture fetch and a
//! multiply (D25): the light is baked into the vertices by the mesher, and the
//! palette — the sky's teal, the horizon's gold, the shade's violet, the
//! sun's warmth — is the renderer's. The sky program draws the gradient behind
//! the world: a GL clear is a single colour, and the 09 synthesis's sky is a
//! wash from teal to gold around the sun, so it is drawn, not cleared.

use std::collections::HashMap;

use js_sys::{Float32Array, Uint32Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{
    WebGl2RenderingContext, WebGlBuffer, WebGlProgram, WebGlShader, WebGlTexture,
    WebGlVertexArrayObject,
};

use crate::mesh::{Mesh, VERTEX_BYTES};
use crate::render::{Frame, Palette, RenderStats, Renderer};

const TERRAIN_VERTEX_SHADER: &str = r#"#version 300 es
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_q;
layout(location = 2) in vec2 a_tile;
layout(location = 3) in float a_sun;
layout(location = 4) in float a_ambient;
layout(location = 5) in float a_shadow;
layout(location = 6) in float a_turned;
layout(location = 7) in float a_alpha;
uniform mat4 u_view_proj;
uniform vec3 u_eye;
uniform vec3 u_sun_dir;
out vec2 v_q;
out vec2 v_tile;
out float v_sun;
out float v_ambient;
out float v_shadow;
out float v_turned;
out float v_alpha;
out float v_dist;
out float v_sun_dot;
out float v_elev;
void main() {
    gl_Position = u_view_proj * vec4(a_pos, 1.0);
    v_q = a_q;
    v_tile = a_tile;
    v_sun = a_sun;
    v_ambient = a_ambient;
    v_shadow = a_shadow;
    v_turned = a_turned;
    v_alpha = a_alpha;
    vec3 to_frag = a_pos - u_eye;
    float dist = length(to_frag);
    v_dist = dist;
    vec3 view_dir = to_frag / max(dist, 1e-9);
    // The angle this fragment makes with the sun, and its elevation above the
    // horizon: the wash it dissolves into is the sky at that very angle — gold
    // toward the sun, warm near the horizon, teal above it.
    v_sun_dot = dist > 1e-9 ? max(0.0, dot(view_dir, u_sun_dir)) : 0.0;
    v_elev = dist > 1e-9 ? view_dir.y : 0.0;
}
"#;

const TERRAIN_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
uniform sampler2D u_atlas;
uniform vec3 u_sky;
uniform vec3 u_horizon;
uniform vec3 u_shade;
uniform vec3 u_sun_colour;
uniform vec3 u_fill;
uniform float u_warmth;
uniform vec2 u_tile_uv;
uniform vec2 u_haze;
in vec2 v_q;
in vec2 v_tile;
in float v_sun;
in float v_ambient;
in float v_shadow;
in float v_turned;
in float v_alpha;
in float v_dist;
in float v_sun_dot;
in float v_elev;
out vec4 out_colour;

// The sky at a given angular distance from the sun and ray elevation: the
// approved teal washed toward the dusty-gold horizon band, then toward the
// sun's own white at the disc. The same model the software backend runs in
// Rust, written again here so the two cannot drift apart in what it means.
// The 2.5 must equal HORIZON_BAND_EXP in render/mod.rs, and the clamps must
// match the Rust clamps, or the two backends drift.
vec3 sky_at(float sun_dot, float elev) {
    float d = clamp(sun_dot, 0.0, 1.0);
    float band = pow(1.0 - clamp(elev, 0.0, 1.0), 2.5);
    float glow = pow(d, 4.0);
    float disc = pow(d, 64.0);
    vec3 base = u_sky + (u_horizon - u_sky) * band;
    vec3 wash = u_horizon + (u_sun_colour - u_horizon) * disc;
    return base + (wash - base) * glow;
}

void main() {
    // The tile is repeated once a block: a merged quad covers many blocks
    // and still shows the texture. The clamp keeps the linear sampler half a
    // pixel inside the tile, where the gutter is the tile's own colour.
    vec2 f = fract(v_q);
    // Half a pixel in from the tile's edge, in the tile's own units: the
    // atlas tile is 32 pixels across.
    vec2 e = vec2(0.5 / 32.0);
    vec2 c = clamp(f, e, vec2(1.0) - e);
    vec2 uv = v_tile + c * u_tile_uv;
    // The tile's own alpha rides along (D144): every tile in the atlas
    // carries 1.0 except the drive's dust puff, and the puff is the only
    // thing that reads it.
    vec4 texa = texture(u_atlas, uv);
    vec3 tex = texa.rgb;
    float ambient = 0.35 + 0.65 * clamp(v_ambient, 0.0, 1.0);
    // D118: how much light actually reaches this fragment, kept raw — the
    // cast shadow's colour is weighed by it, because a shadow's colour IS
    // the sky light that fills it. The clamps must equal the Rust clamps
    // in render/mod.rs, or the two backends drift.
    float reaches = clamp(v_ambient, 0.0, 1.0);
    ambient = 0.35 + 0.65 * reaches;
    float s = clamp(v_sun, 0.0, 1.0);
    float sh = clamp(v_shadow, 0.0, 1.0);
    float tn = clamp(v_turned, 0.0, 1.0);
    // D119: the carry keeps the surface's own grain — the shade modulated
    // by the texture's luminance, one scalar over the channels so the hue
    // stays the shade's. The 0.55/0.90 must equal the Rust grain in
    // render/mod.rs, or the two backends drift.
    float tex_lum = dot(tex, vec3(0.2126, 0.7152, 0.0722));
    float grain = 0.55 + 0.90 * clamp(tex_lum, 0.0, 1.0);
    // D69: the light is the shade's own violet in a cast shadow, and the sun
    // plus the dusty fill in sun — a face the sun reaches is filled, not
    // carried. The 0.6 must equal SHADE_MIX in render/mod.rs, and the
    // clamps must equal the Rust clamps, or the two backends drift.
    vec3 shade_light = u_shade * ambient;
    vec3 fill_light = u_sun_colour * s + u_fill * (1.0 - s) * ambient;
    vec3 base = mix(shade_light, fill_light, 1.0 - sh);
    // D93: the split. A face turned away from the sun is not a cast shadow:
    // it reads the warm dark — the sun's colour at TURN_SHARE, floored by
    // the shade where the hour has taken the warmth away (u_warmth is the
    // palette's own curve, light squared). The 0.42 must equal TURN_SHARE
    // in render/mod.rs, or the two backends drift.
    vec3 warm_light = (u_shade * (1.0 - u_warmth) + u_sun_colour * 0.42 * u_warmth) * ambient;
    vec3 light = mix(base, warm_light, tn);
    // D66: a cast shadow is a colour, not an absence. The fragment in a cast
    // shadow is carried toward the shade violet, so red sandstone in shadow
    // reads plum and never black. The carry is weighed by the shadow alone:
    // a turned-away face takes no carry (D93), its warm dark is the read.
    // D118: and weighed by the light that FILLS it — a shadow's colour is
    // the sky light it stands in, so a shadow in the open keeps its plum
    // and an interior keeps its material instead of going flat violet.
    // The 0.6 must equal SHADE_MIX in render/mod.rs. D119: the carry is the
    // shade at the surface's own grain, not a flat field.
    vec3 col = mix(tex * light, u_shade * grain, 0.6 * sh * reaches);
    // D118: a shadow is never void — a fragment with no light at all still
    // carries the shade's own faint plum. The 0.10 must equal SHADE_FLOOR
    // in render/mod.rs.
    col = max(col, u_shade * 0.10);
    float haze = smoothstep(u_haze.x, u_haze.y, v_dist);
    // The distance dissolves into the sky at the fragment's own angle from the
    // sun and its elevation, so the far country goes gold toward the sun and
    // into the warm horizon band away from it — never a cold, crisp edge.
    col = mix(col, sky_at(v_sun_dot, v_elev), haze);
    // D144: the tile's alpha times the vertex's. Every surface in the world
    // carries 1.0, so the blend is the identity for all of them; the drive's
    // dust puffs carry the puff's own soft rim and nothing else changes.
    out_colour = vec4(col, texa.a * v_alpha);
}
"#;

const SKY_VERTEX_SHADER: &str = r#"#version 300 es
layout(location = 0) in vec2 a_screen;
out vec2 v_screen;
void main() {
    // A fullscreen quad in clip space: the sky is the background, drawn
    // before the world and never writing depth.
    v_screen = a_screen;
    gl_Position = vec4(a_screen, 0.0, 1.0);
}
"#;

const SKY_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_forward;
uniform vec3 u_sky;
uniform vec3 u_horizon;
uniform vec3 u_sun_colour;
uniform vec3 u_sun_dir;
uniform float u_tan_half_fov;
uniform float u_aspect;
in vec2 v_screen;
out vec4 out_colour;

// The same sky model the terrain washes toward, evaluated at the angle this
// pixel's view ray makes with the sun and its elevation: teal at the zenith,
// warming to the dusty-gold horizon band, then to the sun's own white at the
// disc. The 2.5 must equal HORIZON_BAND_EXP in render/mod.rs.
vec3 sky_at(float sun_dot, float elev) {
    float d = clamp(sun_dot, 0.0, 1.0);
    float band = pow(1.0 - clamp(elev, 0.0, 1.0), 2.5);
    float glow = pow(d, 4.0);
    float disc = pow(d, 64.0);
    vec3 base = u_sky + (u_horizon - u_sky) * band;
    vec3 wash = u_horizon + (u_sun_colour - u_horizon) * disc;
    return base + (wash - base) * glow;
}

void main() {
    // The view ray through this pixel: the camera looks along `forward`, so
    // the ray is `forward` leaned by `right` and `up` toward the pixel. The
    // field of view is vertical, so the horizontal angle is wider by the
    // aspect.
    vec3 ray = normalize(u_forward
        + u_right * v_screen.x * u_tan_half_fov * u_aspect
        + u_up * v_screen.y * u_tan_half_fov);
    float sun_dot = max(0.0, dot(ray, u_sun_dir));
    out_colour = vec4(sky_at(sun_dot, ray.y), 1.0);
}
"#;

struct ChunkBuffers {
    vao: WebGlVertexArrayObject,
    vbo: WebGlBuffer,
    ibo: WebGlBuffer,
    indices: usize,
}

pub struct WebGl2Renderer {
    gl: WebGl2RenderingContext,
    program: WebGlProgram,
    /// The sky's own program: a fullscreen quad washed from teal to gold
    /// around the sun. A GL clear is a single colour, and the sky is a
    /// gradient, so it is drawn, not cleared.
    sky_program: WebGlProgram,
    /// The fullscreen quad's vertex array, set up once: the sky is the same
    /// two triangles every frame. Its buffer is not kept: a GL object lives
    /// until it is deleted, and the sky's buffer never is, so the vertex array
    /// holds the only reference the frame needs.
    sky_vao: WebGlVertexArrayObject,
    chunks: HashMap<(i32, i32), ChunkBuffers>,
    /// The entity buffers, reused from frame to frame: an entity's geometry
    /// is rebuilt every frame, so allocating a buffer every frame would be
    /// the most expensive thing in the game.
    dynamic: Vec<ChunkBuffers>,
    /// How many of those buffers are in use this frame.
    dynamic_count: usize,
    /// The soft geometry (D144): the drive's dust puffs, drawn after the
    /// world with depth writes off, so overlapping puffs blend instead of
    /// occluding each other. Kept in its own pool for the same reason the
    /// dynamic one is: rebuilt every frame, never reallocated.
    soft: Vec<ChunkBuffers>,
    /// How many of those buffers are in use this frame.
    soft_count: usize,
    atlas: WebGlTexture,
    width: u32,
    height: u32,
    tile_uv: (f32, f32),
    triangles: usize,
}

impl WebGl2Renderer {
    pub fn new(
        canvas: &web_sys::HtmlCanvasElement,
        atlas_pixels: &[u8],
        atlas_w: usize,
        atlas_h: usize,
    ) -> Result<Self, JsValue> {
        let gl = canvas
            .get_context("webgl2")
            .map_err(|e| JsValue::from_str(&format!("no WebGL2 context: {e:?}")))?
            .ok_or_else(|| JsValue::from_str("this browser has no WebGL2 context"))?
            .dyn_into::<WebGl2RenderingContext>()?;

        let program = link_program(&gl, TERRAIN_VERTEX_SHADER, TERRAIN_FRAGMENT_SHADER)?;
        let sky_program = link_program(&gl, SKY_VERTEX_SHADER, SKY_FRAGMENT_SHADER)?;
        let atlas = upload_atlas(&gl, atlas_pixels, atlas_w, atlas_h)?;

        gl.enable(WebGl2RenderingContext::DEPTH_TEST);
        gl.depth_func(WebGl2RenderingContext::LESS);
        // D144: alpha blending, on for the whole frame. Every surface in the
        // world carries alpha 1.0, for which SRC_ALPHA/ONE_MINUS_SRC_ALPHA
        // is the identity — the blend changes nothing about the world's own
        // read — and the drive's dust puffs are the only thing that carries
        // anything else.
        gl.enable(WebGl2RenderingContext::BLEND);
        gl.blend_func(
            WebGl2RenderingContext::SRC_ALPHA,
            WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
        );
        gl.enable(WebGl2RenderingContext::CULL_FACE);
        gl.cull_face(WebGl2RenderingContext::BACK);
        gl.front_face(WebGl2RenderingContext::CCW);

        // The fullscreen quad: two counter-clockwise triangles covering the
        // whole screen, each vertex an (x, y) pair in clip space. The sky is
        // drawn before the world and never writes depth, so the terrain is
        // drawn over it.
        let sky_vao = gl
            .create_vertex_array()
            .ok_or("the context refused a vertex array")?;
        let sky_vbo = gl.create_buffer().ok_or("the context refused a buffer")?;
        gl.bind_vertex_array(Some(&sky_vao));
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&sky_vbo));
        let quad: [f32; 12] = [
            -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, // lower-right and lower-left
            -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, // upper-left and upper-right
        ];
        gl.buffer_data_with_array_buffer_view(
            WebGl2RenderingContext::ARRAY_BUFFER,
            &Float32Array::from(&quad[..]),
            WebGl2RenderingContext::STATIC_DRAW,
        );
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 2, WebGl2RenderingContext::FLOAT, false, 8, 0);
        gl.bind_vertex_array(None);

        Ok(Self {
            gl,
            program,
            sky_program,
            sky_vao,
            chunks: HashMap::new(),
            dynamic: Vec::new(),
            dynamic_count: 0,
            soft: Vec::new(),
            soft_count: 0,
            atlas,
            width: canvas.width(),
            height: canvas.height(),
            tile_uv: (32.0 / atlas_w as f32, 32.0 / atlas_h as f32),
            triangles: 0,
        })
    }
}

fn compile(gl: &WebGl2RenderingContext, kind: u32, source: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl
        .create_shader(kind)
        .ok_or("the context refused a shader")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if !gl
        .get_shader_parameter(&shader, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        return Err(JsValue::from_str(&format!(
            "the shader did not compile: {}",
            gl.get_shader_info_log(&shader).unwrap_or_default()
        )));
    }
    Ok(shader)
}

fn link_program(
    gl: &WebGl2RenderingContext,
    vertex_src: &str,
    fragment_src: &str,
) -> Result<WebGlProgram, JsValue> {
    let vertex = compile(gl, WebGl2RenderingContext::VERTEX_SHADER, vertex_src)?;
    let fragment = compile(gl, WebGl2RenderingContext::FRAGMENT_SHADER, fragment_src)?;
    let program = gl.create_program().ok_or("the context refused a program")?;
    gl.attach_shader(&program, &vertex);
    gl.attach_shader(&program, &fragment);
    gl.link_program(&program);
    if !gl
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        return Err(JsValue::from_str(&format!(
            "the program did not link: {}",
            gl.get_program_info_log(&program).unwrap_or_default()
        )));
    }
    Ok(program)
}

/// The vertex attributes of the one vertex format, shared by chunk geometry
/// and entity geometry: `(location, size, offset)`.
const ATTRIBUTES: [(u32, i32, i32); 8] = [
    (0, 3, 0),
    (1, 2, 12),
    (2, 2, 20),
    (3, 1, 28),
    (4, 1, 32),
    (5, 1, 36),
    (6, 1, 40),
    // D144: the fragment's own alpha, the twelfth float. Every surface in
    // the world carries 1.0; the drive's dust puffs carry the rest.
    (7, 1, 44),
];

fn point_attributes(gl: &WebGl2RenderingContext) {
    let stride = VERTEX_BYTES as i32;
    for (location, size, offset) in ATTRIBUTES {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(
            location,
            size,
            WebGl2RenderingContext::FLOAT,
            false,
            stride,
            offset,
        );
    }
}

/// A buffer triple with the vertex format already pointed at it.
fn empty_buffers(gl: &WebGl2RenderingContext) -> Option<ChunkBuffers> {
    let vao = gl.create_vertex_array()?;
    let vbo = gl.create_buffer()?;
    let ibo = gl.create_buffer()?;
    gl.bind_vertex_array(Some(&vao));
    gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&vbo));
    gl.bind_buffer(WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER, Some(&ibo));
    point_attributes(gl);
    gl.bind_vertex_array(None);
    Some(ChunkBuffers {
        vao,
        vbo,
        ibo,
        indices: 0,
    })
}

/// Put a mesh into buffers that already exist.
fn fill_buffers(gl: &WebGl2RenderingContext, buffers: &mut ChunkBuffers, mesh: &Mesh) {
    gl.bind_vertex_array(Some(&buffers.vao));
    gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffers.vbo));
    let vertices = Float32Array::from(mesh.vertices.as_slice());
    gl.buffer_data_with_array_buffer_view(
        WebGl2RenderingContext::ARRAY_BUFFER,
        &vertices,
        WebGl2RenderingContext::DYNAMIC_DRAW,
    );
    gl.bind_buffer(
        WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
        Some(&buffers.ibo),
    );
    let indices = Uint32Array::from(mesh.indices.as_slice());
    gl.buffer_data_with_array_buffer_view(
        WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
        &indices,
        WebGl2RenderingContext::DYNAMIC_DRAW,
    );
    buffers.indices = mesh.indices.len();
    gl.bind_vertex_array(None);
}

fn upload_atlas(
    gl: &WebGl2RenderingContext,
    pixels: &[u8],
    width: usize,
    height: usize,
) -> Result<WebGlTexture, JsValue> {
    let texture = gl.create_texture().ok_or("the context refused a texture")?;
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&texture));
    // The atlas is uploaded **without a flip**, so texture coordinate v=0 is
    // the top row of the image — which is what the manifest's rectangles
    // assume. Flipping here as well would sample the empty half of the atlas
    // and the world would render black.
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_FLIP_Y_WEBGL, 0);
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        WebGl2RenderingContext::TEXTURE_2D,
        0,
        WebGl2RenderingContext::RGBA as i32,
        width as i32,
        height as i32,
        0,
        WebGl2RenderingContext::RGBA,
        WebGl2RenderingContext::UNSIGNED_BYTE,
        Some(pixels),
    )?;
    // **No mip chain, and that is measured, not an oversight (D111).** The
    // ground tile is repeated once a block by the fragment shader's `fract`,
    // so its UV derivative is large wherever the surface is minified, and a
    // mip chain would be sampled a level or two too low: the look-down road
    // goes soft and the tile boundaries read as grout. Enabling
    // `LINEAR_MIPMAP_LINEAR` was tried against the northend road's "tiling"
    // read and it did not move that read — the read is the one-metre block
    // grid at a grazing angle, not texel aliasing — while it blurred the
    // common look-at-the-ground view. So the linear sampler stays. The gutter
    // is the tile's own edge (D41), which is what keeps the linear sampler off
    // the neighbour at a tile boundary; it is not a reason to add mips.
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MIN_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MAG_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_S,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_T,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    Ok(texture)
}

impl Renderer for WebGl2Renderer {
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.gl
            .viewport(0, 0, self.width as i32, self.height as i32);
    }

    fn upload(&mut self, key: (i32, i32), mesh: &Mesh) {
        if mesh.is_empty() {
            self.forget(key);
            return;
        }
        let gl = &self.gl;
        if let Some(old) = self.chunks.remove(&key) {
            self.triangles -= old.indices / 3;
            gl.delete_vertex_array(Some(&old.vao));
            gl.delete_buffer(Some(&old.vbo));
            gl.delete_buffer(Some(&old.ibo));
        }
        let vao = match gl.create_vertex_array() {
            Some(v) => v,
            None => return,
        };
        let vbo = match gl.create_buffer() {
            Some(v) => v,
            None => return,
        };
        let ibo = match gl.create_buffer() {
            Some(v) => v,
            None => return,
        };
        gl.bind_vertex_array(Some(&vao));
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&vbo));
        let vertices = Float32Array::from(mesh.vertices.as_slice());
        gl.buffer_data_with_array_buffer_view(
            WebGl2RenderingContext::ARRAY_BUFFER,
            &vertices,
            WebGl2RenderingContext::STATIC_DRAW,
        );
        gl.bind_buffer(WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER, Some(&ibo));
        let indices = Uint32Array::from(mesh.indices.as_slice());
        gl.buffer_data_with_array_buffer_view(
            WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
            &indices,
            WebGl2RenderingContext::STATIC_DRAW,
        );

        point_attributes(gl);
        gl.bind_vertex_array(None);

        self.triangles += mesh.indices.len() / 3;
        self.chunks.insert(
            key,
            ChunkBuffers {
                vao,
                vbo,
                ibo,
                indices: mesh.indices.len(),
            },
        );
    }

    fn forget(&mut self, key: (i32, i32)) {
        if let Some(old) = self.chunks.remove(&key) {
            self.triangles -= old.indices / 3;
            self.gl.delete_vertex_array(Some(&old.vao));
            self.gl.delete_buffer(Some(&old.vbo));
            self.gl.delete_buffer(Some(&old.ibo));
        }
    }

    fn set_dynamic(&mut self, meshes: &[Mesh]) {
        // Grow the pool to fit, then fill it. The buffers are kept between
        // frames: an entity's geometry is rebuilt every frame, and a new
        // buffer every frame would be the most expensive thing in the game.
        while self.dynamic.len() < meshes.len() {
            match empty_buffers(&self.gl) {
                Some(buffers) => self.dynamic.push(buffers),
                None => break,
            }
        }
        for (i, mesh) in meshes.iter().enumerate() {
            let Some(buffers) = self.dynamic.get_mut(i) else {
                break;
            };
            fill_buffers(&self.gl, buffers, mesh);
        }
        self.dynamic_count = meshes.len().min(self.dynamic.len());
    }

    fn set_soft(&mut self, meshes: &[Mesh]) {
        // The dust puffs (D144): the same pool grammar as the dynamic
        // geometry, kept beside it. One mesh per frame carries every puff —
        // a hundred puffs are a hundred cubes in one buffer, not a hundred
        // draw calls.
        while self.soft.len() < meshes.len() {
            match empty_buffers(&self.gl) {
                Some(buffers) => self.soft.push(buffers),
                None => break,
            }
        }
        for (i, mesh) in meshes.iter().enumerate() {
            let Some(buffers) = self.soft.get_mut(i) else {
                break;
            };
            fill_buffers(&self.gl, buffers, mesh);
        }
        self.soft_count = meshes.len().min(self.soft.len());
    }

    fn draw(&mut self, frame: &Frame, palette: &Palette) {
        let gl = &self.gl;
        gl.viewport(0, 0, self.width as i32, self.height as i32);
        // The sky is the background: a fullscreen quad washed from teal to
        // gold around the sun, drawn before the world and never writing depth.
        // A GL clear is a single colour, and the sky is a gradient, so it is
        // drawn, not cleared. The clear below is only so a frame with no sky
        // program still shows the palette's teal rather than garbage.
        gl.clear_color(palette.sky[0], palette.sky[1], palette.sky[2], 1.0);
        gl.clear(
            WebGl2RenderingContext::COLOR_BUFFER_BIT | WebGl2RenderingContext::DEPTH_BUFFER_BIT,
        );

        let aspect = if self.height > 0 {
            self.width as f32 / self.height as f32
        } else {
            1.0
        };
        let tan_half_fov = (crate::game::FOV * 0.5).tan();

        gl.use_program(Some(&self.sky_program));
        let sky_uniform = |name: &str| gl.get_uniform_location(&self.sky_program, name);
        if let Some(loc) = sky_uniform("u_right") {
            gl.uniform3f(Some(&loc), frame.right[0], frame.right[1], frame.right[2]);
        }
        if let Some(loc) = sky_uniform("u_up") {
            gl.uniform3f(Some(&loc), frame.up[0], frame.up[1], frame.up[2]);
        }
        if let Some(loc) = sky_uniform("u_forward") {
            gl.uniform3f(
                Some(&loc),
                frame.forward[0],
                frame.forward[1],
                frame.forward[2],
            );
        }
        if let Some(loc) = sky_uniform("u_sky") {
            gl.uniform3f(Some(&loc), palette.sky[0], palette.sky[1], palette.sky[2]);
        }
        if let Some(loc) = sky_uniform("u_horizon") {
            gl.uniform3f(
                Some(&loc),
                palette.horizon[0],
                palette.horizon[1],
                palette.horizon[2],
            );
        }
        if let Some(loc) = sky_uniform("u_sun_colour") {
            gl.uniform3f(Some(&loc), palette.sun[0], palette.sun[1], palette.sun[2]);
        }
        if let Some(loc) = sky_uniform("u_sun_dir") {
            gl.uniform3f(
                Some(&loc),
                frame.sun_dir[0],
                frame.sun_dir[1],
                frame.sun_dir[2],
            );
        }
        if let Some(loc) = sky_uniform("u_tan_half_fov") {
            gl.uniform1f(Some(&loc), tan_half_fov);
        }
        if let Some(loc) = sky_uniform("u_aspect") {
            gl.uniform1f(Some(&loc), aspect);
        }
        // The sky never writes depth: it is the background, and the world is
        // drawn over it. Depth testing is off for the same reason — the
        // background is drawn unconditionally.
        gl.depth_mask(false);
        gl.disable(WebGl2RenderingContext::DEPTH_TEST);
        gl.bind_vertex_array(Some(&self.sky_vao));
        gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.depth_mask(true);
        gl.enable(WebGl2RenderingContext::DEPTH_TEST);

        gl.use_program(Some(&self.program));
        let uniform = |name: &str| gl.get_uniform_location(&self.program, name);
        if let Some(loc) = uniform("u_view_proj") {
            gl.uniform_matrix4fv_with_f32_array(Some(&loc), false, &frame.view_proj);
        }
        if let Some(loc) = uniform("u_eye") {
            gl.uniform3f(Some(&loc), frame.eye[0], frame.eye[1], frame.eye[2]);
        }
        if let Some(loc) = uniform("u_sky") {
            gl.uniform3f(Some(&loc), palette.sky[0], palette.sky[1], palette.sky[2]);
        }
        if let Some(loc) = uniform("u_horizon") {
            gl.uniform3f(
                Some(&loc),
                palette.horizon[0],
                palette.horizon[1],
                palette.horizon[2],
            );
        }
        if let Some(loc) = uniform("u_shade") {
            gl.uniform3f(
                Some(&loc),
                palette.shade[0],
                palette.shade[1],
                palette.shade[2],
            );
        }
        if let Some(loc) = uniform("u_sun_colour") {
            gl.uniform3f(Some(&loc), palette.sun[0], palette.sun[1], palette.sun[2]);
        }
        if let Some(loc) = uniform("u_fill") {
            gl.uniform3f(
                Some(&loc),
                palette.fill[0],
                palette.fill[1],
                palette.fill[2],
            );
        }
        if let Some(loc) = uniform("u_warmth") {
            gl.uniform1f(Some(&loc), palette.warmth);
        }
        if let Some(loc) = uniform("u_sun_dir") {
            gl.uniform3f(
                Some(&loc),
                frame.sun_dir[0],
                frame.sun_dir[1],
                frame.sun_dir[2],
            );
        }
        if let Some(loc) = uniform("u_tile_uv") {
            gl.uniform2f(Some(&loc), self.tile_uv.0, self.tile_uv.1);
        }
        if let Some(loc) = uniform("u_haze") {
            gl.uniform2f(Some(&loc), frame.haze_start, frame.haze_end);
        }
        gl.active_texture(WebGl2RenderingContext::TEXTURE0);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&self.atlas));
        if let Some(loc) = uniform("u_atlas") {
            gl.uniform1i(Some(&loc), 0);
        }

        for buffers in self.chunks.values() {
            gl.bind_vertex_array(Some(&buffers.vao));
            gl.draw_elements_with_i32(
                WebGl2RenderingContext::TRIANGLES,
                buffers.indices as i32,
                WebGl2RenderingContext::UNSIGNED_INT,
                0,
            );
        }
        for buffers in self.dynamic.iter().take(self.dynamic_count) {
            gl.bind_vertex_array(Some(&buffers.vao));
            gl.draw_elements_with_i32(
                WebGl2RenderingContext::TRIANGLES,
                buffers.indices as i32,
                WebGl2RenderingContext::UNSIGNED_INT,
                0,
            );
        }
        // The soft pass (D144): the drive's dust puffs, after the world and
        // the entities, with depth writes off. The depth TEST stays on, so a
        // puff behind a mesa stays behind it; the writes go off, so two
        // overlapping puffs blend instead of the nearer one punching a hole
        // in the farther one.
        gl.depth_mask(false);
        for buffers in self.soft.iter().take(self.soft_count) {
            gl.bind_vertex_array(Some(&buffers.vao));
            gl.draw_elements_with_i32(
                WebGl2RenderingContext::TRIANGLES,
                buffers.indices as i32,
                WebGl2RenderingContext::UNSIGNED_INT,
                0,
            );
        }
        gl.depth_mask(true);
        gl.bind_vertex_array(None);
    }

    fn stats(&self) -> RenderStats {
        let entity_triangles: usize = self
            .dynamic
            .iter()
            .take(self.dynamic_count)
            .map(|b| b.indices / 3)
            .sum();
        RenderStats {
            chunks: self.chunks.len(),
            triangles: self.triangles + entity_triangles,
            entities: self.dynamic_count,
            entity_triangles,
        }
    }
}
