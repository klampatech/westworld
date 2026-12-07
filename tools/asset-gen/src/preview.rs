//! The terrain preview: a headless isometric render of generated country,
//! textured from the real atlas, lit by one sun with cast shadows (D20).
//!
//! It exists because a generator can satisfy every numeric check and still
//! produce a lump. The art direction is enforced at the level of a whole
//! *scene* here, and the picture is looked at.

use westworld_core::block_def;
use westworld_world::World;

use crate::atlas::Atlas;
use crate::materials::TILE;

/// The palette's sky teal, `#6fa8a7`.
pub const SKY: [u8; 3] = [0x6f, 0xa8, 0xa7];
/// The palette's shade violet, `#4a3357`.
pub const SHADE: [f64; 3] = [
    0x4a as f64 / 255.0,
    0x33 as f64 / 255.0,
    0x57 as f64 / 255.0,
];
/// How far a shadowed fragment is carried toward the shade (D66). The same
/// number the client's `SHADE_MIX` carries — a shadow is a colour, not a
/// darkened copy of the lit colour, and never black.
pub const SHADE_MIX: f64 = 0.6;

/// The sun: one light, in the west, low (rule 4). This is the *game's* sun —
/// the same raw direction `Sun::default` carries in the client's mesh.rs — so
/// the preview does not lie about the light the player sees. The preview once
/// carried its own higher sun (y 0.62 against the game's 0.42), and the
/// shadows it drew were shorter than the game's: a preview that flatters the
/// render is worse than no preview. Pinned by `the_sun_is_the_games_sun`.
pub fn sun_direction() -> [f64; 3] {
    let v = [-0.62f64, 0.42, 0.36];
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

pub struct RenderOptions {
    /// How many columns across and deep.
    pub size: usize,
    /// Pixels per block.
    pub scale: usize,
    /// The world column the region is centred on.
    pub centre: (i32, i32),
}

impl Default for RenderOptions {
    fn default() -> Self {
        // Centred between the spawn point and the first butte, so the render
        // shows the country the player actually arrives in.
        Self {
            size: 72,
            scale: 8,
            centre: (-26, -18),
        }
    }
}

pub struct Render {
    pub pixels: Vec<u8>,
    pub width: usize,
    pub height: usize,
    /// The tallest and shortest ground in the region, for the record.
    pub max_height: u32,
    pub min_height: u32,
}

struct Canvas {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

impl Canvas {
    fn put(&mut self, x: i64, y: i64, c: [u8; 3]) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        self.pixels[i] = c[0];
        self.pixels[i + 1] = c[1];
        self.pixels[i + 2] = c[2];
        self.pixels[i + 3] = 255;
    }

    /// Fill a parallelogram: `o` is the origin, `u` and `v` the edge vectors,
    /// the texture is sampled across it, `light` multiplies it, and `mix` is
    /// how far the fragment is carried toward the shade violet (D66) — a
    /// shadow with a colour of its own, never a darkened copy, never black.
    fn quad(
        &mut self,
        o: [f64; 2],
        u: [f64; 2],
        v: [f64; 2],
        tex: &[u8],
        light: [f64; 3],
        mix: f64,
    ) {
        let det = u[0] * v[1] - u[1] * v[0];
        if det.abs() < 1e-9 {
            return;
        }
        let min_x = (o[0]
            .min(o[0] + u[0])
            .min(o[0] + v[0])
            .min(o[0] + u[0] + v[0]))
        .floor() as i64;
        let max_x = (o[0]
            .max(o[0] + u[0])
            .max(o[0] + v[0])
            .max(o[0] + u[0] + v[0]))
        .ceil() as i64;
        let min_y = (o[1]
            .min(o[1] + u[1])
            .min(o[1] + v[1])
            .min(o[1] + u[1] + v[1]))
        .floor() as i64;
        let max_y = (o[1]
            .max(o[1] + u[1])
            .max(o[1] + v[1])
            .max(o[1] + u[1] + v[1]))
        .ceil() as i64;
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let dx = px as f64 + 0.5 - o[0];
                let dy = py as f64 + 0.5 - o[1];
                let a = (dx * v[1] - dy * v[0]) / det;
                let b = (u[0] * dy - u[1] * dx) / det;
                if !(0.0..1.0).contains(&a) || !(0.0..1.0).contains(&b) {
                    continue;
                }
                let tx = ((a * TILE as f64) as usize).min(TILE - 1);
                let ty = ((b * TILE as f64) as usize).min(TILE - 1);
                let i = (ty * TILE + tx) * 4;
                // D66: the lit colour, carried toward the shade violet by
                // `mix` — a shadow with a colour of its own, never a darkened
                // copy, never black. The same rule the client's shade() runs.
                let c = [
                    ((tex[i] as f64 * light[0]) * (1.0 - mix) + SHADE[0] * 255.0 * mix)
                        .clamp(0.0, 255.0) as u8,
                    ((tex[i + 1] as f64 * light[1]) * (1.0 - mix) + SHADE[1] * 255.0 * mix)
                        .clamp(0.0, 255.0) as u8,
                    ((tex[i + 2] as f64 * light[2]) * (1.0 - mix) + SHADE[2] * 255.0 * mix)
                        .clamp(0.0, 255.0) as u8,
                ];
                self.put(px, py, c);
            }
        }
    }
}

/// Render a square region of the world centred on `opts.centre`.
pub fn render_terrain(atlas: &Atlas, world: &mut World, opts: &RenderOptions) -> Render {
    let n = opts.size;
    let s = opts.scale as f64;
    let half = (n / 2) as i32;
    let (cx, cz) = opts.centre;

    // The heightmap and the surface block of every column in the region.
    let mut heights = vec![0u32; n * n];
    let mut surfaces = vec![0u16; n * n];
    let mut max_height = 0u32;
    let mut min_height = u32::MAX;
    for lz in 0..n {
        for lx in 0..n {
            let (x, z) = (lx as i32 - half + cx, lz as i32 - half + cz);
            let col = world.landform().column(x, z);
            heights[lz * n + lx] = col.top;
            surfaces[lz * n + lx] = col.surface;
            max_height = max_height.max(col.top);
            min_height = min_height.min(col.top);
        }
    }

    // The projection, without an origin: the canvas is sized from the
    // region's own extremes so nothing is cropped.
    let project_raw = |x: f64, y: f64, z: f64| -> [f64; 2] {
        let mx = -x;
        [(mx - z) * s, (mx + z) * s * 0.5 - y * s]
    };
    let (x_lo, x_hi) = (cx as f64 - half as f64, cx as f64 + half as f64);
    let (z_lo, z_hi) = (cz as f64 - half as f64, cz as f64 + half as f64);
    let (y_lo, y_hi) = (min_height as f64 - 3.0, max_height as f64 + 2.0);
    let mut min_sx = f64::MAX;
    let mut max_sx = f64::MIN;
    let mut min_sy = f64::MAX;
    let mut max_sy = f64::MIN;
    for x in [x_lo, x_hi] {
        for z in [z_lo, z_hi] {
            for y in [y_lo, y_hi] {
                let p = project_raw(x, y, z);
                min_sx = min_sx.min(p[0]);
                max_sx = max_sx.max(p[0]);
                min_sy = min_sy.min(p[1]);
                max_sy = max_sy.max(p[1]);
            }
        }
    }
    let margin = 8.0;
    let width = (max_sx - min_sx + margin * 2.0).ceil() as usize;
    let height = (max_sy - min_sy + margin * 2.0).ceil() as usize;
    let origin = [-min_sx + margin, -min_sy + margin];
    let mut canvas = Canvas {
        pixels: vec![0u8; width * height * 4],
        width,
        height,
    };
    // The sky: the palette's teal, flat, as the game draws it.
    for p in canvas.pixels.chunks_mut(4) {
        p[0] = SKY[0];
        p[1] = SKY[1];
        p[2] = SKY[2];
        p[3] = 255;
    }

    let sun = sun_direction();

    // The camera stands on the sun's side of the country — to the west — so
    // the faces the picture shows are the lit ones, the way a photographer
    // would stand. `mx` is the mirrored x, which puts the west faces toward
    // the viewer.
    let project = |x: f64, y: f64, z: f64| -> [f64; 2] {
        let p = project_raw(x, y, z);
        [p[0] + origin[0], p[1] + origin[1]]
    };

    let at = |lx: i32, lz: i32| -> Option<u32> {
        if lx < 0 || lz < 0 || lx as usize >= n || lz as usize >= n {
            None
        } else {
            Some(heights[lz as usize * n + lx as usize])
        }
    };

    // Is this column's top in the sun's shadow? March toward the sun over the
    // heightmap: one sun, honest shadows (rule 4). The march runs in the
    // region's own local coordinates — `lx` is already local — and `at` takes
    // them, so the column under the ray is queried as it stands. (The first
    // version applied the world-to-local conversion a second time and queried
    // an index off the map: no column was ever shadowed, and the "shadows"
    // in the early renders were face shading alone.)
    let shadowed = |lx: i32, lz: i32, top: u32| -> bool {
        let mut t = 0.6;
        while t < 90.0 {
            let x = lx as f64 + 0.5 + sun[0] * t;
            let y = top as f64 + 1.0 + sun[1] * t;
            let z = lz as f64 + 0.5 + sun[2] * t;
            if y > max_height as f64 + 1.0 {
                return false;
            }
            if let Some(h) = at(x.floor() as i32, z.floor() as i32) {
                if h as f64 >= y {
                    return true;
                }
            }
            t += 0.5;
        }
        false
    };

    // Painter's order: far to near. With the mirrored x, that is ascending
    // `z - x`.
    let mut order: Vec<(usize, usize)> = (0..n)
        .flat_map(|lz| (0..n).map(move |lx| (lx, lz)))
        .collect();
    order.sort_by_key(|&(lx, lz)| (lz as i32 - lx as i32) + 2 * n as i32);

    for (lx, lz) in order {
        let top = heights[lz * n + lx];
        let surface = surfaces[lz * n + lx];
        let def = block_def(surface);
        if def.material.is_empty() {
            continue;
        }
        let tile = atlas
            .manifest
            .tile_at(
                &def.material,
                lx as i32 - half + cx,
                top as i32,
                lz as i32 - half + cz,
            )
            .expect("the surface material is in the atlas");
        let tex = atlas.tile_pixels(&tile);

        let x = (lx as i32 - half + cx) as f64;
        let z = (lz as i32 - half + cz) as f64;
        let y = top as f64 + 1.0;
        let lit = if shadowed(lx as i32, lz as i32, top) {
            0.0
        } else {
            1.0
        };

        // Outside the region the ground is cut off: a short skirt down to
        // just below the lowest ground, so the picture reads as a slab of
        // country rather than as a tower.
        let skirt = min_height.saturating_sub(2);

        // The west face, down to the neighbour's ground.
        let west = at(lx as i32 - 1, lz as i32).unwrap_or(skirt);
        if west < top {
            let yb = west as f64 + 1.0;
            let o = project(x, y, z);
            let u = {
                let a = project(x, y, z + 1.0);
                [a[0] - o[0], a[1] - o[1]]
            };
            let v = {
                let a = project(x, yb, z);
                [a[0] - o[0], a[1] - o[1]]
            };
            let light = face_light(sun, [-1.0, 0.0, 0.0], lit);
            let mix = face_mix(sun, [-1.0, 0.0, 0.0], lit);
            canvas.quad(o, u, v, &tex, light, mix);
        }
        // The south face.
        let south = at(lx as i32, lz as i32 + 1).unwrap_or(skirt);
        if south < top {
            let yb = south as f64 + 1.0;
            let o = project(x, y, z + 1.0);
            let u = {
                let a = project(x + 1.0, y, z + 1.0);
                [a[0] - o[0], a[1] - o[1]]
            };
            let v = {
                let a = project(x, yb, z + 1.0);
                [a[0] - o[0], a[1] - o[1]]
            };
            let light = face_light(sun, [0.0, 0.0, 1.0], lit);
            let mix = face_mix(sun, [0.0, 0.0, 1.0], lit);
            canvas.quad(o, u, v, &tex, light, mix);
        }
        // The top face.
        let o = project(x, y, z);
        let u = {
            let a = project(x + 1.0, y, z);
            [a[0] - o[0], a[1] - o[1]]
        };
        let v = {
            let a = project(x, y, z + 1.0);
            [a[0] - o[0], a[1] - o[1]]
        };
        let light = face_light(sun, [0.0, 1.0, 0.0], lit);
        let mix = face_mix(sun, [0.0, 1.0, 0.0], lit);
        canvas.quad(o, u, v, &tex, light, mix);
    }

    Render {
        pixels: canvas.pixels,
        width,
        height,
        max_height,
        min_height,
    }
}

/// The light a face receives: the shade colour, pulled toward the sun's
/// warmth by how much the face is turned to the sun.
fn face_light(sun: [f64; 3], normal: [f64; 3], lit: f64) -> [f64; 3] {
    let d = (sun[0] * normal[0] + sun[1] * normal[1] + sun[2] * normal[2]).max(0.0);
    let k = d * lit;
    let sun_colour = [1.06, 0.99, 0.86];
    [
        SHADE[0] + (sun_colour[0] - SHADE[0]) * k,
        SHADE[1] + (sun_colour[1] - SHADE[1]) * k,
        SHADE[2] + (sun_colour[2] - SHADE[2]) * k,
    ]
}

/// How far a face is carried toward the shade violet (D66): the share of the
/// sun the face is missing, times the same mix the client's shade() runs. A
/// face turned from the sun, or one the cast shadow covers, is carried all
/// the way; a face the sun fills is not carried at all.
fn face_mix(sun: [f64; 3], normal: [f64; 3], lit: f64) -> f64 {
    let d = (sun[0] * normal[0] + sun[1] * normal[1] + sun[2] * normal[2]).max(0.0);
    SHADE_MIX * (1.0 - d * lit)
}

/// Write a render as a PNG.
pub fn png(render: &Render) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, render.width as u32, render.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer
            .write_image_data(&render.pixels)
            .expect("png image data");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::check::check_render;

    #[test]
    fn the_render_is_not_blank() {
        let atlas = Atlas::build();
        let mut world = World::new(westworld_core::DEFAULT_SEED);
        let r = render_terrain(
            &atlas,
            &mut world,
            &RenderOptions {
                size: 24,
                scale: 6,
                centre: (0, 0),
            },
        );
        let distinct: std::collections::HashSet<[u8; 3]> =
            r.pixels.chunks(4).map(|p| [p[0], p[1], p[2]]).collect();
        assert!(
            distinct.len() > 50,
            "the render has only {} colours",
            distinct.len()
        );
    }

    #[test]
    fn the_render_has_no_saturated_green() {
        // The direction's own measurement: 0.00% saturated green on
        // everything but the irrigated valley. The first slice's region
        // around the origin is mostly plain and mesa, so the bar is low but
        // real.
        let atlas = Atlas::build();
        let mut world = World::new(westworld_core::DEFAULT_SEED);
        let r = render_terrain(
            &atlas,
            &mut world,
            &RenderOptions {
                size: 44,
                scale: 8,
                centre: (0, 0),
            },
        );
        let report = check_render(&r.pixels, r.width, r.height);
        assert!(
            report.green < 0.02,
            "the render is {:.2}% saturated green",
            report.green * 100.0
        );
    }

    #[test]
    fn the_sun_is_in_the_west() {
        let s = sun_direction();
        assert!(s[0] < 0.0, "the sun is not in the west");
        assert!(s[1] > 0.0, "the sun is below the horizon");
    }

    #[test]
    fn the_sun_is_the_games_sun() {
        // The preview exists to show the light the player sees, so its sun is
        // the game's sun: the same raw direction `Sun::default` carries in the
        // client's mesh.rs. Pinned here so the two cannot drift — a preview
        // with its own higher sun draws shorter shadows than the game and
        // flatters the render.
        let s = sun_direction();
        let raw = [-0.62f64, 0.42, 0.36];
        let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
        for i in 0..3 {
            assert!(
                (s[i] - raw[i] / len).abs() < 1e-9,
                "the preview sun is not the game's sun: {s:?}"
            );
        }
        // And it is low: the elevation is about 30 degrees, so a block throws
        // a shadow nearly twice its own height (rule 4: long shadows).
        let elevation = s[1].asin().to_degrees();
        assert!(
            elevation < 35.0,
            "the sun is not low: {elevation:.1} degrees"
        );
    }

    #[test]
    fn a_shadow_is_carried_to_the_violet_shade_and_a_lit_face_is_not() {
        let s = sun_direction();
        // A face the cast shadow covers, or turned from the sun: carried all
        // the way to the shade violet (D66).
        assert!((face_mix(s, [1.0, 0.0, 0.0], 0.0) - SHADE_MIX).abs() < 1e-9);
        assert!((face_mix(s, [-1.0, 0.0, 0.0], 0.0) - SHADE_MIX).abs() < 1e-9);
        // A face the sun fills is carried only by the sun it *misses*: the
        // west face's normal is not the sun's direction — the sun is tilted —
        // so it keeps the sky's share, but far less than a shadowed face.
        let west_lit = face_mix(s, [-1.0, 0.0, 0.0], 1.0);
        assert!(
            west_lit > 0.0 && west_lit < SHADE_MIX * 0.5,
            "a lit face carries too much shadow: {west_lit}"
        );
        // The carry is continuous in the sun a face gets, not a step: a west
        // face at half its sun is carried part of the way, between the two
        // ends above.
        let d = -s[0]; // the west face's share, s[0] being negative
        let half = face_mix(s, [-1.0, 0.0, 0.0], 0.5);
        assert!(
            (half - SHADE_MIX * (1.0 - 0.5 * d)).abs() < 1e-9,
            "the carry is not continuous: {half}"
        );
        assert!(half > 0.0 && half < SHADE_MIX, "the mix is not between");
    }

    #[test]
    fn a_face_turned_from_the_sun_gets_the_shade_colour() {
        let s = sun_direction();
        let light = face_light(s, [1.0, 0.0, 0.0], 1.0);
        assert!(
            (light[0] - SHADE[0]).abs() < 1e-9,
            "an east face is not in shade"
        );
        let top = face_light(s, [0.0, 1.0, 0.0], 1.0);
        assert!(top[0] > SHADE[0], "the top face is not lit");
    }

    #[test]
    fn the_region_has_relief() {
        let atlas = Atlas::build();
        let mut world = World::new(westworld_core::DEFAULT_SEED);
        let r = render_terrain(&atlas, &mut world, &RenderOptions::default());
        assert!(
            r.max_height - r.min_height > 8,
            "the region is flat: {} to {}",
            r.min_height,
            r.max_height
        );
    }
}
