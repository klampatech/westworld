//! A software renderer: the same frame, rasterised on the CPU.
//!
//! It exists for two reasons, and neither of them is to be the game's
//! renderer. First, it makes the whole pipeline — mesher, camera, palette,
//! haze — testable natively, with no GPU and no browser. Second, it is the
//! fallback the headless proofs use when a machine has no WebGL at all.
//!
//! It is deliberately simple: no perspective-correct interpolation, no
//! clipping against the frustum beyond rejecting triangles that cross the
//! near plane. What it *does* do exactly as the GPU does is the depth test,
//! the winding, the texture lookup and the shading.

use std::collections::HashMap;

use crate::mesh::{Mesh, VERTEX_FLOATS};
use crate::render::{haze_amount, shade, sky_at, view_ray, Frame, Palette, RenderStats, Renderer};

/// A rasterised frame: RGBA, row-major from the top.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub depth: Vec<f32>,
}

impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height * 4],
            depth: vec![f32::INFINITY; width * height],
        }
    }
}

pub struct SoftwareRenderer {
    width: usize,
    height: usize,
    chunks: HashMap<(i32, i32), Mesh>,
    dynamic: Vec<Mesh>,
    /// The soft geometry (D144): the drive's dust puffs, rasterised after
    /// the world and the entities, blended per fragment the way the WebGL2
    /// backend blends them with its depth writes off.
    soft: Vec<Mesh>,
    atlas: Vec<u8>,
    atlas_w: usize,
    atlas_h: usize,
    /// The frame the last `draw` produced.
    pub image: Image,
}

impl SoftwareRenderer {
    pub fn new(atlas: Vec<u8>, atlas_w: usize, atlas_h: usize) -> Self {
        Self {
            width: 1,
            height: 1,
            chunks: HashMap::new(),
            dynamic: Vec::new(),
            soft: Vec::new(),
            atlas,
            atlas_w,
            atlas_h,
            image: Image::new(1, 1),
        }
    }
}

/// One vertex of a mesh, copied out.
fn vertex_of(mesh: &Mesh, index: u32) -> [f32; VERTEX_FLOATS] {
    let o = index as usize * VERTEX_FLOATS;
    let mut v = [0.0f32; VERTEX_FLOATS];
    v.copy_from_slice(&mesh.vertices[o..o + VERTEX_FLOATS]);
    v
}

/// The tile's size in atlas pixels. The pipeline generates 32-pixel tiles,
/// and the manifest says so; the renderer reads the same number here.
const TILE_PX: f32 = 32.0;

/// Sample the atlas the way the shader does: `fract` inside the tile,
/// clamped half a pixel in from the tile's edge so the linear sampler reads
/// the gutter, which is the tile's own colour (D41). The fourth channel is
/// the tile's own alpha (D144): every tile in the atlas carries 1.0 except
/// the drive's dust puff, and the puff is the only thing that reads it.
fn sample_atlas(
    atlas: &[u8],
    atlas_w: usize,
    atlas_h: usize,
    q: [f32; 2],
    tile: [f32; 2],
) -> [f32; 4] {
    let e = 0.5 / TILE_PX;
    let f = [q[0] - q[0].floor(), q[1] - q[1].floor()];
    let c = [f[0].clamp(e, 1.0 - e), f[1].clamp(e, 1.0 - e)];
    let u = tile[0] + c[0] * TILE_PX / atlas_w as f32;
    let v = tile[1] + c[1] * TILE_PX / atlas_h as f32;
    let px = ((u * atlas_w as f32) as usize).min(atlas_w - 1);
    let py = ((v * atlas_h as f32) as usize).min(atlas_h - 1);
    let i = (py * atlas_w + px) * 4;
    if i + 3 >= atlas.len() {
        return [0.0, 0.0, 0.0, 1.0];
    }
    [
        atlas[i] as f32 / 255.0,
        atlas[i + 1] as f32 / 255.0,
        atlas[i + 2] as f32 / 255.0,
        atlas[i + 3] as f32 / 255.0,
    ]
}

/// A vertex in clip space, with its attributes alongside.
type ClipVertex = ([f32; 4], [f32; VERTEX_FLOATS]);

fn to_clip(m: &crate::math::Mat4, v: [f32; VERTEX_FLOATS]) -> ClipVertex {
    let (x, y, z) = (v[0], v[1], v[2]);
    (
        [
            m[0] * x + m[4] * y + m[8] * z + m[12],
            m[1] * x + m[5] * y + m[9] * z + m[13],
            m[2] * x + m[6] * y + m[10] * z + m[14],
            m[3] * x + m[7] * y + m[11] * z + m[15],
        ],
        v,
    )
}

fn to_screen(c: &[f32; 4], w: usize, h: usize) -> [f32; 3] {
    [
        (c[0] / c[3] * 0.5 + 0.5) * w as f32,
        (1.0 - (c[1] / c[3] * 0.5 + 0.5)) * h as f32,
        c[2] / c[3] * 0.5 + 0.5,
    ]
}

/// Clip a triangle against the plane just in front of the eye, returning the
/// polygon that is left.
fn clip_near(tri: &mut [ClipVertex; 3]) -> Vec<ClipVertex> {
    const NEAR_W: f32 = 0.05;
    let mut out: Vec<ClipVertex> = Vec::with_capacity(4);
    for i in 0..3 {
        let a = tri[i];
        let b = tri[(i + 1) % 3];
        let a_in = a.0[3] >= NEAR_W;
        let b_in = b.0[3] >= NEAR_W;
        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let t = (NEAR_W - a.0[3]) / (b.0[3] - a.0[3]);
            let mut c = [0.0f32; 4];
            let mut attrs = [0.0f32; VERTEX_FLOATS];
            for (k, value) in c.iter_mut().enumerate() {
                *value = a.0[k] + (b.0[k] - a.0[k]) * t;
            }
            for (k, value) in attrs.iter_mut().enumerate() {
                *value = a.1[k] + (b.1[k] - a.1[k]) * t;
            }
            out.push((c, attrs));
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn raster_triangle(
    image: &mut Image,
    screen: &[[f32; 3]; 3],
    verts: &[ClipVertex; 3],
    atlas: &[u8],
    atlas_w: usize,
    atlas_h: usize,
    frame: &Frame,
    palette: &Palette,
) {
    let (w, h) = (image.width, image.height);
    let min_x = screen.iter().map(|s| s[0]).fold(f32::INFINITY, f32::min);
    let max_x = screen
        .iter()
        .map(|s| s[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = screen.iter().map(|s| s[1]).fold(f32::INFINITY, f32::min);
    let max_y = screen
        .iter()
        .map(|s| s[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let x0 = min_x.floor().max(0.0) as usize;
    let x1 = (max_x.ceil().min(w as f32 - 1.0)).max(0.0) as usize;
    let y0 = min_y.floor().max(0.0) as usize;
    let y1 = (max_y.ceil().min(h as f32 - 1.0)).max(0.0) as usize;
    if x1 < x0 || y1 < y0 {
        return;
    }
    let area = (screen[1][0] - screen[0][0]) * (screen[2][1] - screen[0][1])
        - (screen[1][1] - screen[0][1]) * (screen[2][0] - screen[0][0]);

    for py in y0..=y1 {
        for px in x0..=x1 {
            let cx = px as f32 + 0.5;
            let cy = py as f32 + 0.5;
            let b0 = ((screen[1][0] - cx) * (screen[2][1] - cy)
                - (screen[1][1] - cy) * (screen[2][0] - cx))
                / area;
            let b1 = ((screen[2][0] - cx) * (screen[0][1] - cy)
                - (screen[2][1] - cy) * (screen[0][0] - cx))
                / area;
            let b2 = 1.0 - b0 - b1;
            if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 {
                continue;
            }
            let depth = b0 * screen[0][2] + b1 * screen[1][2] + b2 * screen[2][2];
            let di = py * w + px;
            if depth >= image.depth[di] {
                continue;
            }
            image.depth[di] = depth;

            // Perspective-correct interpolation: attributes are interpolated
            // in the plane of the screen divided by w, then divided back. The
            // affine shortcut smears a texture across a big quad that runs
            // from the camera's feet to the horizon, which is exactly the
            // ground a player stands on.
            let iw = [
                1.0 / verts[0].0[3],
                1.0 / verts[1].0[3],
                1.0 / verts[2].0[3],
            ];
            let denom = b0 * iw[0] + b1 * iw[1] + b2 * iw[2];
            let mix = |o: usize| {
                (b0 * verts[0].1[o] * iw[0]
                    + b1 * verts[1].1[o] * iw[1]
                    + b2 * verts[2].1[o] * iw[2])
                    / denom
            };
            let q = [mix(3), mix(4)];
            let tile = [mix(5), mix(6)];
            let sun = mix(7).clamp(0.0, 1.0);
            let ambient = mix(8).clamp(0.0, 1.0);
            let shadow = mix(9).clamp(0.0, 1.0);
            let turned = mix(10).clamp(0.0, 1.0);
            // D144: the fragment's own alpha — the twelfth float. Every
            // surface in the world carries 1.0; the drive's dust puffs are
            // the only thing that carries anything else.
            let alpha = mix(11).clamp(0.0, 1.0);
            let pos = [mix(0), mix(1), mix(2)];
            let dist = ((pos[0] - frame.eye[0]).powi(2)
                + (pos[1] - frame.eye[1]).powi(2)
                + (pos[2] - frame.eye[2]).powi(2))
            .sqrt();
            let haze = haze_amount(dist, frame.haze_start, frame.haze_end);
            // The wash the distance dissolves into is the sky at the
            // fragment's own angular distance from the sun, so the far country
            // goes gold toward the sun and teal away from it.
            let sun_dot = if dist < 1e-9 {
                0.0
            } else {
                ((pos[0] - frame.eye[0]) * frame.sun_dir[0]
                    + (pos[1] - frame.eye[1]) * frame.sun_dir[1]
                    + (pos[2] - frame.eye[2]) * frame.sun_dir[2])
                    / dist
            };
            // The sine of the fragment's elevation above the horizon — the
            // view ray's own vertical component — so the distance dissolves it
            // into the sky at its own angle: warm near the horizon, teal above.
            let elev = if dist < 1e-9 {
                0.0
            } else {
                (pos[1] - frame.eye[1]) / dist
            };
            let tex = sample_atlas(atlas, atlas_w, atlas_h, q, tile);
            let c = shade(
                [tex[0], tex[1], tex[2]],
                sun,
                shadow,
                turned,
                ambient,
                haze,
                sun_dot,
                elev,
                palette,
            );
            // D144: the tile's own alpha times the vertex's — the dust puff's
            // soft rim is what makes a puff a puff and not a card. One is the
            // identity for every surface in the world, so the blend changes
            // nothing about the world's own read.
            let a = alpha * tex[3];
            let o = di * 4;
            for (pixel, src) in image.pixels[o..o + 3].iter_mut().zip(c.iter()) {
                let behind = *pixel as f32 / 255.0;
                *pixel = (src.clamp(0.0, 1.0) * a + behind * (1.0 - a))
                    .clamp(0.0, 1.0)
                    .mul_add(255.0, 0.5) as u8;
            }
            image.pixels[o + 3] = 255;
        }
    }
}

impl Renderer for SoftwareRenderer {
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1) as usize;
        self.height = height.max(1) as usize;
        self.image = Image::new(self.width, self.height);
    }

    fn upload(&mut self, key: (i32, i32), mesh: &Mesh) {
        self.chunks.insert(key, mesh.clone());
    }

    fn forget(&mut self, key: (i32, i32)) {
        self.chunks.remove(&key);
    }

    fn set_dynamic(&mut self, meshes: &[Mesh]) {
        self.dynamic = meshes.to_vec();
    }

    fn set_soft(&mut self, meshes: &[Mesh]) {
        self.soft = meshes.to_vec();
    }

    fn draw(&mut self, frame: &Frame, palette: &Palette) {
        let (w, h) = (self.width, self.height);
        let (atlas, atlas_w, atlas_h) = (&self.atlas, self.atlas_w, self.atlas_h);
        let chunks = &self.chunks;
        let image = &mut self.image;
        // The sky is the background: every pixel takes the colour of the sky
        // at the angle its view ray makes with the sun. Teal on the side away
        // from the sun, warming to gold and then to the sun's own white as the
        // ray turns toward it — the 09 synthesis's sky, written per pixel.
        let aspect = w as f32 / h as f32;
        for (i, px) in image.pixels.chunks_exact_mut(4).enumerate() {
            let sx = 2.0 * ((i % w) as f32 + 0.5) / w as f32 - 1.0;
            let sy = 1.0 - 2.0 * ((i / w) as f32 + 0.5) / h as f32;
            let ray = view_ray(frame, sx, sy, aspect);
            let sun_dot =
                ray[0] * frame.sun_dir[0] + ray[1] * frame.sun_dir[1] + ray[2] * frame.sun_dir[2];
            let sky = sky_at(sun_dot, ray[1], palette);
            px[0] = (sky[0].clamp(0.0, 1.0) * 255.0) as u8;
            px[1] = (sky[1].clamp(0.0, 1.0) * 255.0) as u8;
            px[2] = (sky[2].clamp(0.0, 1.0) * 255.0) as u8;
            px[3] = 255;
        }
        image.depth.iter_mut().for_each(|d| *d = f32::INFINITY);

        for mesh in chunks
            .values()
            .chain(self.dynamic.iter())
            .chain(self.soft.iter())
        {
            for tri in mesh.indices.chunks(3) {
                let mut verts = [
                    to_clip(&frame.view_proj, vertex_of(mesh, tri[0])),
                    to_clip(&frame.view_proj, vertex_of(mesh, tri[1])),
                    to_clip(&frame.view_proj, vertex_of(mesh, tri[2])),
                ];
                // A triangle that crosses the near plane is clipped rather
                // than dropped: dropping it would make the ground under the
                // camera vanish, which is exactly what a player looks at.
                let poly = clip_near(&mut verts);
                if poly.len() < 3 {
                    continue;
                }
                for k in 1..poly.len() - 1 {
                    let t = [poly[0], poly[k], poly[k + 1]];
                    let screen = [
                        to_screen(&t[0].0, w, h),
                        to_screen(&t[1].0, w, h),
                        to_screen(&t[2].0, w, h),
                    ];
                    // Counter-clockwise in NDC is counter-clockwise on a
                    // y-down screen with a negative signed area; anything
                    // else is a back face and the GPU would cull it.
                    let area = (screen[1][0] - screen[0][0]) * (screen[2][1] - screen[0][1])
                        - (screen[1][1] - screen[0][1]) * (screen[2][0] - screen[0][0]);
                    if area >= 0.0 {
                        continue;
                    }
                    raster_triangle(image, &screen, &t, atlas, atlas_w, atlas_h, frame, palette);
                }
            }
        }
    }

    fn stats(&self) -> RenderStats {
        RenderStats {
            chunks: self.chunks.len(),
            triangles: self
                .chunks
                .values()
                .chain(self.dynamic.iter())
                .map(|m| m.indices.len() / 3)
                .sum(),
            entities: self.dynamic.len(),
            entity_triangles: self.dynamic.iter().map(|m| m.indices.len() / 3).sum(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{cross, look_at, normalize, perspective};
    use crate::mesh::{mesh_chunk, Sun};
    use crate::world::ChunkStore;
    use westworld_core::{block_id, Chunk, CHUNK_H, CHUNK_W};

    fn atlas_pixels() -> (Vec<u8>, usize, usize) {
        let png = include_bytes!("../../../../assets/textures/atlas.png");
        let decoder = png::Decoder::new(std::io::Cursor::new(png));
        let mut reader = decoder.read_info().expect("the atlas decodes");
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).expect("the atlas decodes");
        buf.truncate(info.buffer_size());
        (buf, info.width as usize, info.height as usize)
    }

    fn manifest() -> westworld_core::AtlasManifest {
        serde_json::from_str(include_str!("../../../../assets/textures/atlas.json"))
            .expect("the manifest parses")
    }

    fn ground_chunk(cx: i32, cz: i32, ground: usize) -> Chunk {
        let mut c = Chunk::empty(cx, cz);
        let stone = block_id("red_sandstone");
        for y in 0..=ground {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.set(x, y, z, stone);
                }
            }
        }
        for y in ground + 1..CHUNK_H {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        c
    }

    fn frame_looking_at(eye: [f32; 3], target: [f32; 3], aspect: f32) -> Frame {
        let forward = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let world_up = [0.0, 1.0, 0.0];
        let right = normalize(cross(forward, world_up));
        let up = cross(right, forward);
        let view = look_at(eye, forward, world_up);
        let proj = perspective(std::f32::consts::FRAC_PI_3, aspect, 0.1, 400.0);
        Frame {
            view_proj: crate::math::multiply(&proj, &view),
            eye,
            right,
            up,
            forward,
            sun_dir: Sun::default().dir,
            haze_start: 24.0,
            haze_end: 48.0,
        }
    }

    /// The colour the sky should be at the pixel `(px, py)`: the model's sky
    /// at the angle this pixel's view ray makes with the sun. The tests below
    /// read the frame back and hold the renderer to this, so a pixel that is
    /// not the sky it should be fails.
    fn sky_pixel(
        frame: &Frame,
        px: usize,
        py: usize,
        w: usize,
        h: usize,
        palette: &Palette,
    ) -> [u8; 3] {
        let aspect = w as f32 / h as f32;
        let sx = 2.0 * (px as f32 + 0.5) / w as f32 - 1.0;
        let sy = 1.0 - 2.0 * (py as f32 + 0.5) / h as f32;
        let ray = view_ray(frame, sx, sy, aspect);
        let sun_dot =
            ray[0] * frame.sun_dir[0] + ray[1] * frame.sun_dir[1] + ray[2] * frame.sun_dir[2];
        let sky = sky_at(sun_dot, ray[1], palette);
        [
            (sky[0].clamp(0.0, 1.0) * 255.0) as u8,
            (sky[1].clamp(0.0, 1.0) * 255.0) as u8,
            (sky[2].clamp(0.0, 1.0) * 255.0) as u8,
        ]
    }

    #[test]
    fn a_frame_of_nothing_is_the_sky() {
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        r.resize(16, 16);
        let p = Palette::default();
        let frame = frame_looking_at([0.0, 70.0, 0.0], [0.0, 70.0, -10.0], 1.0);
        r.draw(&frame, &p);
        // The whole frame is the sky, and every pixel is the sky the model
        // says it should be at that pixel's angle from the sun. This camera
        // looks away from the sun, so the sky is the teal, with only a trace
        // of the gold at the frame's edge nearest the sun.
        for (i, px) in r.image.pixels.chunks_exact(4).enumerate() {
            let expected = sky_pixel(&frame, i % 16, i / 16, 16, 16, &p);
            assert_eq!(&px[0..3], &expected, "the sky is not what the model says");
        }
        // The upper-left corner is the pixel furthest from the sun in this
        // view, so it is the purest teal the frame holds.
        let corner = sky_pixel(&frame, 0, 0, 16, 16, &p);
        assert!(corner[2] > corner[0], "the teal is not blue-green");
    }

    #[test]
    fn the_ground_is_drawn_and_the_sky_is_above_it() {
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        r.resize(64, 64);
        let mut store = ChunkStore::new();
        for cz in -1..=1 {
            for cx in -1..=1 {
                store.insert(ground_chunk(cx, cz, 40));
            }
        }
        let mesh = mesh_chunk(&store, 0, 0, &manifest(), &Sun::default());
        r.upload((0, 0), &mesh);
        r.draw(
            &frame_looking_at([8.0, 44.0, 8.0], [8.0, 41.0, 0.0], 1.0),
            &Palette::default(),
        );
        // The bottom of the frame looks at the ground; the top at the sky.
        let bottom = &r.image.pixels[(63 * 64 + 32) * 4..(63 * 64 + 32) * 4 + 3];
        let top = &r.image.pixels[(2 * 64 + 32) * 4..(2 * 64 + 32) * 4 + 3];
        let frame = frame_looking_at([8.0, 44.0, 8.0], [8.0, 41.0, 0.0], 1.0);
        let expected_sky = sky_pixel(&frame, 32, 2, 64, 64, &Palette::default());
        assert_ne!(bottom, &expected_sky, "the ground was not drawn");
        assert_eq!(top, &expected_sky, "the sky is not above the ground");
    }

    #[test]
    fn the_depth_test_decides_which_face_is_in_front() {
        // A wall in front of the camera and the ground behind it: without a
        // depth test the far side of the terrain shows through the near side.
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        r.resize(32, 32);
        let mut c = ground_chunk(0, 0, 40);
        let plank = block_id("plank");
        for y in 41..46 {
            for x in 0..CHUNK_W {
                c.set(x, y, 4, plank);
            }
        }
        let mut store = ChunkStore::new();
        store.insert(c);
        let mesh = mesh_chunk(&store, 0, 0, &manifest(), &Sun::default());
        r.upload((0, 0), &mesh);
        r.draw(
            &frame_looking_at([8.0, 43.0, 12.0], [8.0, 43.0, 0.0], 1.0),
            &Palette::default(),
        );
        // The wall is closer than the ground behind it, so the middle of the
        // frame is the wall's colour and not the sky's.
        let middle = &r.image.pixels[(16 * 32 + 16) * 4..(16 * 32 + 16) * 4 + 3];
        let frame = frame_looking_at([8.0, 43.0, 12.0], [8.0, 43.0, 0.0], 1.0);
        assert_ne!(
            middle,
            &sky_pixel(&frame, 16, 16, 32, 32, &Palette::default())
        );
    }

    #[test]
    fn a_turned_away_face_is_culled() {
        // The camera is below the ground looking up: every face it can see is
        // a back face, so nothing is drawn at all.
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        r.resize(16, 16);
        let mut store = ChunkStore::new();
        store.insert(ground_chunk(0, 0, 40));
        let mesh = mesh_chunk(&store, 0, 0, &manifest(), &Sun::default());
        r.upload((0, 0), &mesh);
        let frame = frame_looking_at([8.0, 30.0, 8.0], [8.0, 60.0, 8.0], 1.0);
        r.draw(&frame, &Palette::default());
        // Every pixel is the sky the model says this camera is looking at: a
        // back face was drawn somewhere, the frame would not be all sky.
        let p = Palette::default();
        for (i, px) in r.image.pixels.chunks_exact(4).enumerate() {
            let expected = sky_pixel(&frame, i % 16, i / 16, 16, 16, &p);
            assert_eq!(&px[0..3], &expected, "a back face was drawn");
        }
    }

    #[test]
    fn a_forgotten_chunk_is_not_drawn() {
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        r.resize(16, 16);
        let mut store = ChunkStore::new();
        store.insert(ground_chunk(0, 0, 40));
        let mesh = mesh_chunk(&store, 0, 0, &manifest(), &Sun::default());
        r.upload((0, 0), &mesh);
        assert_eq!(r.stats().chunks, 1);
        r.forget((0, 0));
        assert_eq!(r.stats().chunks, 0);
    }

    #[test]
    fn the_stats_count_triangles() {
        let (pixels, w, h) = atlas_pixels();
        let mut r = SoftwareRenderer::new(pixels, w, h);
        let mut store = ChunkStore::new();
        store.insert(ground_chunk(0, 0, 40));
        let mesh = mesh_chunk(&store, 0, 0, &manifest(), &Sun::default());
        r.upload((0, 0), &mesh);
        assert_eq!(r.stats().triangles, mesh.indices.len() / 3);
    }
}
