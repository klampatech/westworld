//! The terrain preview: a headless isometric render of generated country,
//! textured from the real atlas, lit by one sun with cast shadows (D20).
//!
//! It exists because a generator can satisfy every numeric check and still
//! produce a lump. The art direction is enforced at the level of a whole
//! *scene* here, and the picture is looked at.

use westworld_core::{block_def, block_id};
use westworld_world::{ColumnKind, World};

use crate::atlas::Atlas;
use crate::materials::TILE;

/// The palette's sky teal, `#6fa8a7`.
pub const SKY: [u8; 3] = [0x6f, 0xa8, 0xa7];
/// The palette's shade plum, `#4f324f` — the concept's own measured shadow
/// (D92), blue level with red. The same colour the client's palette carries;
/// the old `#4a3357` approximation ran blue 13 units above red and read cool
/// against reading 09's warm plum.
pub const SHADE: [f64; 3] = [
    0x4f as f64 / 255.0,
    0x32 as f64 / 255.0,
    0x4f as f64 / 255.0,
];
/// How far a shadowed fragment is carried toward the shade (D66). The same
/// number the client's `SHADE_MIX` carries — a shadow is a colour, not a
/// darkened copy of the lit colour, and never black.
pub const SHADE_MIX: f64 = 0.6;
/// The dusty fill (D69): the sun's own warmth returned by the air and the
/// desert floor to a face turned from the sun. The same share the client's
/// palette carries (`FILL_SHARE`), at full light — the preview is always
/// noon, so the fill never dims here.
pub const FILL: [f64; 3] = [1.06 * 0.55, 0.99 * 0.55, 0.86 * 0.55];
/// How warm the warm dark is (D93): the same share the client's `TURN_SHARE`
/// carries, at full light — the preview is always noon, so the warmth never
/// dims here and a turned-away face reads the sun's own colour at this share,
/// the concept's dark-warm read, not the cast shadow's plum.
pub const TURN_SHARE: f64 = 0.42;
/// The sun's own colour, the one the palette carries and the preview lights
/// with. Named so the warm dark and the lit face cannot drift apart.
const SUN_COLOUR: [f64; 3] = [1.06, 0.99, 0.86];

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
    let mut kinds = vec![ColumnKind::Plain; n * n];
    let mut max_height = 0u32;
    let mut min_height = u32::MAX;
    for lz in 0..n {
        for lx in 0..n {
            let (x, z) = (lx as i32 - half + cx, lz as i32 - half + cz);
            let col = world.landform().column(x, z);
            heights[lz * n + lx] = col.top;
            surfaces[lz * n + lx] = col.surface;
            kinds[lz * n + lx] = col.kind;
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

    // The material the world's own fill would put at this block — the mesher's
    // rule, written again here (W3), so the preview textures the cliff sides
    // with the same banded strata the player will see instead of one surface
    // tile stretched down the whole face.
    let mut block_material =
        |x: i32, y: i32, z: i32, top: u32, kind: ColumnKind, surface: u16| -> u16 {
            let yu = y as u32;
            if yu < 4 {
                block_id("dark_stone")
            } else if yu == top {
                surface
            } else if kind == ColumnKind::MesaTop && yu + 1 >= top {
                block_id("cap_rock")
            } else if kind == ColumnKind::Talus && yu + 2 >= top {
                block_id("talus")
            } else {
                world.landform().strata(x, y, z)
            }
        };
    // Tiles are position-hashed but only four variants deep per material, so
    // the whole region draws from a cache of at most a hundred tiles.
    let mut tile_cache: std::collections::HashMap<u32, Vec<u8>> = std::collections::HashMap::new();

    // Painter's order: far to near. With the mirrored x, that is ascending
    // `z - x`.
    let mut order: Vec<(usize, usize)> = (0..n)
        .flat_map(|lz| (0..n).map(move |lx| (lx, lz)))
        .collect();
    order.sort_by_key(|&(lx, lz)| (lz as i32 - lx as i32) + 2 * n as i32);

    for (lx, lz) in order {
        let top = heights[lz * n + lx];
        let surface = surfaces[lz * n + lx];
        let kind = kinds[lz * n + lx];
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

        // The west face, down to the neighbour's ground — drawn a block at a
        // time, each block with its own strata material (W3), the way the
        // mesher textures the cliff the player will see.
        let west = at(lx as i32 - 1, lz as i32).unwrap_or(skirt);
        if west < top {
            let light = face_light(sun, [-1.0, 0.0, 0.0], lit);
            let mix = face_mix(sun, [-1.0, 0.0, 0.0], lit);
            let wx = lx as i32 - half + cx;
            let wz = lz as i32 - half + cz;
            let yb = west as f64 + 1.0;
            let mut fy = y;
            while fy > yb {
                let block_y = (fy - 1.0) as i32;
                let mat = block_material(wx, block_y, wz, top, kind, surface);
                let mdef = block_def(mat);
                let mtile = atlas
                    .manifest
                    .tile_at(&mdef.material, wx, block_y, wz)
                    .expect("the strata material is in the atlas");
                tile_cache
                    .entry(mtile.index)
                    .or_insert_with(|| atlas.tile_pixels(&mtile));
                let face_tex = &tile_cache[&mtile.index];
                let o = project(x, fy, z);
                let u = {
                    let a = project(x, fy, z + 1.0);
                    [a[0] - o[0], a[1] - o[1]]
                };
                let v = {
                    let a = project(x, fy - 1.0, z);
                    [a[0] - o[0], a[1] - o[1]]
                };
                canvas.quad(o, u, v, face_tex, light, mix);
                fy -= 1.0;
            }
        }
        // The south face, a block at a time with its own strata material (W3).
        let south = at(lx as i32, lz as i32 + 1).unwrap_or(skirt);
        if south < top {
            let light = face_light(sun, [0.0, 0.0, 1.0], lit);
            let mix = face_mix(sun, [0.0, 0.0, 1.0], lit);
            let wx = lx as i32 - half + cx;
            let wz = lz as i32 - half + cz;
            let yb = south as f64 + 1.0;
            let mut fy = y;
            while fy > yb {
                let block_y = (fy - 1.0) as i32;
                let mat = block_material(wx, block_y, wz, top, kind, surface);
                let mdef = block_def(mat);
                let mtile = atlas
                    .manifest
                    .tile_at(&mdef.material, wx, block_y, wz)
                    .expect("the strata material is in the atlas");
                tile_cache
                    .entry(mtile.index)
                    .or_insert_with(|| atlas.tile_pixels(&mtile));
                let face_tex = &tile_cache[&mtile.index];
                let o = project(x, fy, z + 1.0);
                let u = {
                    let a = project(x + 1.0, fy, z + 1.0);
                    [a[0] - o[0], a[1] - o[1]]
                };
                let v = {
                    let a = project(x, fy - 1.0, z + 1.0);
                    [a[0] - o[0], a[1] - o[1]]
                };
                canvas.quad(o, u, v, face_tex, light, mix);
                fy -= 1.0;
            }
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

/// The light a face receives. The mesher's rule, written again here (D69,
/// split by D93): a face the sun looks at with the ray to it blocked — a
/// **cast shadow** — is lit by the shade's own violet; a face **turned away**
/// from the sun reads the warm dark, the sun's colour at `TURN_SHARE`; a face
/// the sun reaches is lit by that sun plus the dusty fill for the turn it is
/// missing. Carrying a partially-turned face toward the shade was the old
/// model, and it crushed every sunlit surface into a muddy mid-tone: the
/// ceiling of a pure-white top face under the low sun was (144,123,134), and
/// the mesa's pale cap rock could not be rendered pale at any albedo (W2).
/// Carrying a turned-away face to the same plum as a cast shadow was the
/// other half of the old model, and it was why the backlit street read
/// dark-plum everywhere against the concept's warm-dark shaded faces (D93).
fn face_light(sun: [f64; 3], normal: [f64; 3], lit: f64) -> [f64; 3] {
    let d = (sun[0] * normal[0] + sun[1] * normal[1] + sun[2] * normal[2]).max(0.0);
    if d <= 0.0 {
        // D93: turned away — the warm dark, not the cast shadow's plum.
        return [
            SUN_COLOUR[0] * TURN_SHARE,
            SUN_COLOUR[1] * TURN_SHARE,
            SUN_COLOUR[2] * TURN_SHARE,
        ];
    }
    if lit <= 0.0 {
        return SHADE;
    }
    [
        SUN_COLOUR[0] * d + FILL[0] * (1.0 - d),
        SUN_COLOUR[1] * d + FILL[1] * (1.0 - d),
        SUN_COLOUR[2] * d + FILL[2] * (1.0 - d),
    ]
}

/// How far a face is carried toward the shade violet (D66, D69, D93): the
/// carry is weighed by the **cast shadow** alone — a face the sun reaches is
/// not carried at any turn, and a face in a cast shadow is carried all the
/// way. A face turned away from the sun takes no carry at all (D93): its
/// warm dark is the read, and reading 09 keeps the two populations apart.
fn face_mix(sun: [f64; 3], normal: [f64; 3], lit: f64) -> f64 {
    let d = (sun[0] * normal[0] + sun[1] * normal[1] + sun[2] * normal[2]).max(0.0);
    if d <= 0.0 || lit > 0.0 {
        0.0
    } else {
        SHADE_MIX
    }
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
        // D69, split by D93: the carry is weighed by the **cast shadow**
        // alone. A west face the sun looks at, covered by a cast shadow: the
        // sun's share is positive, so it is a cast shadow, and it is carried
        // all the way to the shade violet.
        assert!((face_mix(s, [-1.0, 0.0, 0.0], 0.0) - SHADE_MIX).abs() < 1e-9);
        // D69: a face the sun reaches is not carried at all, however tilted
        // it is from the sun — the west face and the top face are filled with
        // the dusty warmth, not carried toward the violet. The old model
        // carried them by the sun they *missed*, and that carry is what
        // crushed the pale cap rock into mud.
        assert_eq!(face_mix(s, [-1.0, 0.0, 0.0], 1.0), 0.0);
        assert_eq!(face_mix(s, [0.0, 1.0, 0.0], 1.0), 0.0);
        // D93: a face turned away from the sun is not a cast shadow, and it
        // takes no carry — its warm dark is the read. The east face looks
        // away from a sun in the west.
        assert_eq!(face_mix(s, [1.0, 0.0, 0.0], 0.0), 0.0);
        assert_eq!(face_mix(s, [1.0, 0.0, 0.0], 1.0), 0.0);
    }

    #[test]
    fn a_face_turned_from_the_sun_reads_the_warm_dark_not_the_plum() {
        let s = sun_direction();
        // D93: reading 09 keeps shaded *faces* in a warm dark and casts
        // shadows in the plum. The east face, turned away from a sun in the
        // west, reads the sun's own colour at TURN_SHARE — the concept's
        // dark-warm read — and not the shade violet.
        let light = face_light(s, [1.0, 0.0, 0.0], 1.0);
        for i in 0..3 {
            assert!(
                (light[i] - SUN_COLOUR[i] * TURN_SHARE).abs() < 1e-9,
                "an east face is not in the warm dark: {light:?}"
            );
        }
        // The warmth is the read on the surface, not in the light alone:
        // the canyon's own red under this light measures the concept's
        // dark-warm median (82,31,24) — red well above blue.
        let red = [0.71f64, 0.31, 0.17];
        let pixel = [red[0] * light[0], red[1] * light[1], red[2] * light[2]];
        assert!(
            pixel[0] > pixel[2] * 2.0,
            "the warm dark is not warm: {pixel:?}"
        );
        assert!(
            (light[0] - SHADE[0]).abs() > 1e-9,
            "the east face still carries the plum"
        );
        // The cast shadow keeps the plum: a west face the sun looks at, in
        // shadow, is the shade's own violet.
        let cast = face_light(s, [-1.0, 0.0, 0.0], 0.0);
        assert!(
            (cast[0] - SHADE[0]).abs() < 1e-9,
            "the cast shadow is not plum"
        );
        let top = face_light(s, [0.0, 1.0, 0.0], 1.0);
        assert!(top[0] > SHADE[0], "the top face is not lit");
        // D69: the lit top face is the sun plus the fill, not the old
        // shade-to-sun lerp. At the game's low sun the top face's share is
        // the sun's own y, and the fill makes up the rest of the turn.
        let d = s[1];
        for i in 0..3 {
            let expect = SUN_COLOUR[i] * d + FILL[i] * (1.0 - d);
            assert!(
                (top[i] - expect).abs() < 1e-9,
                "the top face is not sun-plus-fill: {top:?} vs {expect}"
            );
        }
        // And the fill lifts it well clear of the old model's ceiling: the
        // old light on a pure-white top face was (144,123,134)/255, a muddy
        // grey; the new one is the sun's own warmth.
        assert!(top[0] > 0.75, "the lit top face is not warm: {top:?}");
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

    #[test]
    fn the_mesa_tops_read_as_pale_cap_rock() {
        // W2, measured in the picture: the butte the origin cell places by
        // hand wears a pale bone cap — the single most recognisable feature
        // of the country. The cap is structurally there (the generator lays
        // cap_rock two blocks deep on every MesaTop) and the texture is the
        // concept's own pale sandstone; what this test pins is that the
        // *render* shows it. Under the old shade-to-sun light the cap's top
        // measured (131,98,88) — a muddy brown, indistinguishable from the
        // plain, and no albedo could have lifted it. Under D69's fill the
        // same top reads pale bone.
        let atlas = Atlas::build();
        let mut world = World::new(westworld_core::DEFAULT_SEED);
        let opts = RenderOptions::default();
        let r = render_terrain(&atlas, &mut world, &opts);

        // The butte, and its top column's surface block.
        let col = world.landform().column(-34, -28);
        assert_eq!(
            block_def(col.surface).name,
            "cap_rock",
            "the butte is not wearing its cap"
        );

        // The projection, recomputed exactly as render_terrain computes it.
        let n = opts.size;
        let s = opts.scale as f64;
        let half = (n / 2) as i32;
        let (cx, cz) = opts.centre;
        let mut max_height = 0u32;
        let mut min_height = u32::MAX;
        for lz in 0..n {
            for lx in 0..n {
                let (x, z) = (lx as i32 - half + cx, lz as i32 - half + cz);
                let t = world.landform().column(x, z).top;
                max_height = max_height.max(t);
                min_height = min_height.min(t);
            }
        }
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
        let origin = [-min_sx + 8.0, -min_sy + 8.0];
        let p = project_raw(-34.0, col.top as f64 + 1.0, -28.0);
        let px = (p[0] + origin[0]) as i64;
        let py = (p[1] + origin[1]) as i64;

        // Sample the cap around the projected centre of the butte's top.
        let mut sum = [0.0f64; 3];
        let mut count = 0;
        for dy in -8..=8i64 {
            for dx in -8..=8i64 {
                let x = px + dx;
                let y = py + dy;
                if x < 0 || y < 0 || x as usize >= r.width || y as usize >= r.height {
                    continue;
                }
                let i = (y as usize * r.width + x as usize) * 4;
                sum[0] += r.pixels[i] as f64;
                sum[1] += r.pixels[i + 1] as f64;
                sum[2] += r.pixels[i + 2] as f64;
                count += 1;
            }
        }
        assert!(count > 200, "the butte top is not in the picture");
        let mean = [
            sum[0] / count as f64,
            sum[1] / count as f64,
            sum[2] / count as f64,
        ];

        // Pale bone: every channel well up, warm — red over green over blue
        // — and never violet (which would put blue over green). Muted, not
        // candy: the rulebook's own cap on saturation.
        assert!(mean[0] >= 170.0, "the cap is not pale: {mean:?}");
        assert!(mean[1] >= 128.0, "the cap is not pale: {mean:?}");
        assert!(mean[2] >= 78.0, "the cap is not pale: {mean:?}");
        assert!(
            mean[0] - mean[2] >= 70.0,
            "the cap is not warm bone: {mean:?}"
        );
        assert!(mean[1] > mean[2], "the cap went violet: {mean:?}");
        let sat = (mean[0] - mean[2]) / mean[0];
        assert!(sat <= 0.55, "the cap is candy: saturation {sat:.3}");
    }
}
