//! The WebGL2 backend (D23).
//!
//! One shader, one texture, one draw call per chunk. The shader stays a
//! texture fetch and a multiply (D25): the light is baked into the vertices
//! by the mesher, and the palette — the sky's teal, the shade's violet, the
//! sun's warmth — is the renderer's.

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

const VERTEX_SHADER: &str = r#"#version 300 es
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_q;
layout(location = 2) in vec2 a_tile;
layout(location = 3) in float a_sun;
layout(location = 4) in float a_ambient;
uniform mat4 u_view_proj;
uniform vec3 u_eye;
out vec2 v_q;
out vec2 v_tile;
out float v_sun;
out float v_ambient;
out float v_dist;
void main() {
    gl_Position = u_view_proj * vec4(a_pos, 1.0);
    v_q = a_q;
    v_tile = a_tile;
    v_sun = a_sun;
    v_ambient = a_ambient;
    v_dist = length(a_pos - u_eye);
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
uniform sampler2D u_atlas;
uniform vec3 u_sky;
uniform vec3 u_shade;
uniform vec3 u_sun_colour;
uniform vec2 u_tile_uv;
uniform vec2 u_haze;
in vec2 v_q;
in vec2 v_tile;
in float v_sun;
in float v_ambient;
in float v_dist;
out vec4 out_colour;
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
    vec3 tex = texture(u_atlas, uv).rgb;
    float ambient = 0.35 + 0.65 * clamp(v_ambient, 0.0, 1.0);
    vec3 light = u_shade * ambient * (1.0 - v_sun) + u_sun_colour * v_sun;
    vec3 col = tex * light;
    float haze = smoothstep(u_haze.x, u_haze.y, v_dist);
    col = mix(col, u_sky, haze);
    out_colour = vec4(col, 1.0);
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
    chunks: HashMap<(i32, i32), ChunkBuffers>,
    /// The entity buffers, reused from frame to frame: an entity's geometry
    /// is rebuilt every frame, so allocating a buffer every frame would be
    /// the most expensive thing in the game.
    dynamic: Vec<ChunkBuffers>,
    /// How many of those buffers are in use this frame.
    dynamic_count: usize,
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

        let program = link(&gl)?;
        let atlas = upload_atlas(&gl, atlas_pixels, atlas_w, atlas_h)?;

        gl.enable(WebGl2RenderingContext::DEPTH_TEST);
        gl.depth_func(WebGl2RenderingContext::LESS);
        gl.enable(WebGl2RenderingContext::CULL_FACE);
        gl.cull_face(WebGl2RenderingContext::BACK);
        gl.front_face(WebGl2RenderingContext::CCW);

        Ok(Self {
            gl,
            program,
            chunks: HashMap::new(),
            dynamic: Vec::new(),
            dynamic_count: 0,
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

fn link(gl: &WebGl2RenderingContext) -> Result<WebGlProgram, JsValue> {
    let vertex = compile(gl, WebGl2RenderingContext::VERTEX_SHADER, VERTEX_SHADER)?;
    let fragment = compile(gl, WebGl2RenderingContext::FRAGMENT_SHADER, FRAGMENT_SHADER)?;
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
const ATTRIBUTES: [(u32, i32, i32); 5] =
    [(0, 3, 0), (1, 2, 12), (2, 2, 20), (3, 1, 28), (4, 1, 32)];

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

    fn draw(&mut self, frame: &Frame, palette: &Palette) {
        let gl = &self.gl;
        gl.viewport(0, 0, self.width as i32, self.height as i32);
        gl.clear_color(palette.sky[0], palette.sky[1], palette.sky[2], 1.0);
        gl.clear(
            WebGl2RenderingContext::COLOR_BUFFER_BIT | WebGl2RenderingContext::DEPTH_BUFFER_BIT,
        );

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
