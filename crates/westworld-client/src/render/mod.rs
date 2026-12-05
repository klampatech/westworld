//! The renderer, behind a trait (D23).
//!
//! Only one backend ships in v1 — WebGL2 — but the trait is the seam that
//! keeps WebGPU from becoming a rewrite. The software backend beside it is
//! not a second renderer for the game: it is the one that lets the whole
//! pipeline be tested natively, and the one the headless proofs can fall
//! back on.

pub mod software;

#[cfg(target_arch = "wasm32")]
pub mod webgl2;

use crate::math::Mat4;
use crate::mesh::Mesh;

/// The palette the renderer owns (D25). These are art-direction facts, not
/// lighting calculations: the sky is the approved teal and the shade is the
/// approved violet, whatever the light is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The sky, `#6fa8a7`.
    pub sky: [f32; 3],
    /// The shade, `#4a3357`.
    pub shade: [f32; 3],
    /// The colour of full sun on a surface.
    pub sun: [f32; 3],
}

impl Default for Palette {
    fn default() -> Self {
        Self::at(1.0)
    }
}

impl Palette {
    /// The palette at a given share of light (D61). The sky and the shade
    /// follow the server's hour: at full light they are the approved teal and
    /// violet (D25), and as the light falls they sink toward a night sky and
    /// a deep violet shade — the same violet, dimmer, because the night's
    /// colour is the shade's colour, not its absence. The sun keeps its
    /// warmth at every hour: a multiply cannot raise a channel, so the warmth
    /// is carried by the sun colour itself.
    pub fn at(light: f32) -> Self {
        let light = light.clamp(0.0, 1.0);
        // The night sky: the approved teal's own hue, held at a fifth of its
        // brightness — a night that is still the same sky, not a void.
        let sky_dim = 0.2 + 0.8 * light;
        // The shade sinks toward black as the light falls, but never to it:
        // the floor is the night's own violet.
        let shade_dim = 0.25 + 0.75 * light;
        Self {
            sky: [
                0x6f as f32 / 255.0 * sky_dim,
                0xa8 as f32 / 255.0 * sky_dim,
                0xa7 as f32 / 255.0 * sky_dim,
            ],
            shade: [
                0x4a as f32 / 255.0 * shade_dim,
                0x33 as f32 / 255.0 * shade_dim,
                0x57 as f32 / 255.0 * shade_dim,
            ],
            // A warm, slightly over-bright sun: the multiply in the shader
            // cannot raise a channel, so the sun has to carry the warmth.
            sun: [1.06, 0.99, 0.86],
        }
    }
}

/// One frame's worth of camera and atmosphere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: [f32; 3],
    /// The distance at which the haze starts, and the distance at which it
    /// has finished. Both are tied to the streaming radius (D28).
    pub haze_start: f32,
    pub haze_end: f32,
}

/// How much of the sky a point at `distance` has taken on.
pub fn haze_amount(distance: f32, start: f32, end: f32) -> f32 {
    if end <= start {
        return if distance >= end { 1.0 } else { 0.0 };
    }
    let t = ((distance - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour of one fragment: the texture, lit, then washed toward the sky.
///
/// This is the shader, written in Rust so that the software backend and the
/// GLSL cannot drift apart in what they *mean* — and so the arithmetic can
/// be tested without a GPU.
pub fn shade(tex: [f32; 3], sun: f32, ambient: f32, haze: f32, palette: &Palette) -> [f32; 3] {
    let ambient = 0.35 + 0.65 * ambient.clamp(0.0, 1.0);
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let light = palette.shade[i] * ambient * (1.0 - sun) + palette.sun[i] * sun;
        let lit = tex[i] * light;
        out[i] = lit * (1.0 - haze) + palette.sky[i] * haze;
    }
    out
}

/// What a renderer has to be able to do.
pub trait Renderer {
    /// The drawing surface changed size.
    fn resize(&mut self, width: u32, height: u32);
    /// A chunk's geometry arrived (or was rebuilt).
    fn upload(&mut self, key: (i32, i32), mesh: &Mesh);
    /// A chunk went out of range.
    fn forget(&mut self, key: (i32, i32));
    /// The entities to draw this frame — horses, riders, and whatever else
    /// moves. They are rebuilt every frame because they are posed every
    /// frame, so this replaces whatever was there.
    fn set_dynamic(&mut self, meshes: &[Mesh]);
    /// Draw a frame.
    fn draw(&mut self, frame: &Frame, palette: &Palette);
    /// How many chunks have geometry, and how many triangles they hold.
    fn stats(&self) -> RenderStats;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub chunks: usize,
    pub triangles: usize,
    /// How many entities are being drawn, and how many triangles they hold.
    pub entities: usize,
    pub entity_triangles: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_haze_is_zero_at_the_start_and_one_at_the_end() {
        assert_eq!(haze_amount(10.0, 24.0, 48.0), 0.0);
        assert_eq!(haze_amount(48.0, 24.0, 48.0), 1.0);
        assert_eq!(haze_amount(100.0, 24.0, 48.0), 1.0);
    }

    #[test]
    fn the_haze_is_smooth_rather_than_a_wall() {
        // A linear ramp would put 0.5 at the midpoint; a smoothstep puts
        // exactly 0.5 there too, but the quarters are what show the shape.
        let q = haze_amount(30.0, 24.0, 48.0);
        assert!(q > 0.15 && q < 0.35, "the ramp is not smooth: {q}");
        let three_quarters = haze_amount(42.0, 24.0, 48.0);
        assert!(three_quarters > 0.65 && three_quarters < 0.85);
    }

    #[test]
    fn the_haze_has_finished_by_the_time_the_world_ends() {
        // D28: the ramp ends where the streamed world ends, so the edge of
        // the world is never a hard line.
        let radius = crate::stream::WANT_RADIUS;
        let edge = (radius + 1) as f32 * 16.0;
        let start = edge * 0.5;
        assert_eq!(haze_amount(edge, start, edge), 1.0);
    }

    #[test]
    fn a_fragment_in_full_shade_is_the_violet_shade_times_the_texture() {
        let p = Palette::default();
        let c = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, &p);
        assert!((c[0] - p.shade[0]).abs() < 1e-6);
        assert!((c[2] - p.shade[2]).abs() < 1e-6);
    }

    #[test]
    fn a_fragment_in_full_sun_is_the_sun_colour_times_the_texture() {
        let p = Palette::default();
        let c = shade([1.0, 1.0, 1.0], 1.0, 1.0, 0.0, &p);
        assert!((c[0] - p.sun[0]).abs() < 1e-6);
        assert!((c[1] - p.sun[1]).abs() < 1e-6);
    }

    #[test]
    fn occlusion_darkens_the_shade_but_never_the_sun() {
        let p = Palette::default();
        let open = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, &p);
        let closed = shade([1.0, 1.0, 1.0], 0.0, 0.0, 0.0, &p);
        assert!(closed[0] < open[0]);
        // The floor is 0.35 of the shade, so a fully occluded corner is dark
        // but never black.
        assert!(closed[0] > 0.0);
    }

    #[test]
    fn the_far_country_washes_toward_the_sky() {
        let p = Palette::default();
        let near = shade([0.7, 0.3, 0.2], 1.0, 1.0, 0.0, &p);
        let far = shade([0.7, 0.3, 0.2], 1.0, 1.0, 1.0, &p);
        assert_eq!(far, p.sky);
        assert_ne!(near, far);
    }

    #[test]
    fn the_palette_is_the_approved_one() {
        let p = Palette::default();
        assert_eq!((p.sky[0] * 255.0).round() as u32, 0x6f);
        assert_eq!((p.sky[1] * 255.0).round() as u32, 0xa8);
        assert_eq!((p.sky[2] * 255.0).round() as u32, 0xa7);
        assert_eq!((p.shade[0] * 255.0).round() as u32, 0x4a);
        assert_eq!((p.shade[1] * 255.0).round() as u32, 0x33);
        assert_eq!((p.shade[2] * 255.0).round() as u32, 0x57);
    }

    #[test]
    fn the_night_palette_is_the_approved_one_dimmed() {
        // D61: the night is the same sky and the same shade, dimmer — the
        // night's colour is the shade's colour, not its absence. The sun
        // keeps its warmth at every hour.
        let day = Palette::at(1.0);
        let night = Palette::at(westworld_sim::NIGHT_FLOOR);
        assert!(night.sky[0] < day.sky[0]);
        assert!(night.sky[1] < day.sky[1]);
        assert!(night.sky[2] < day.sky[2]);
        assert!(night.shade[0] < day.shade[0]);
        assert!(night.shade[2] < day.shade[2]);
        // Never black: the night's floor is above zero.
        assert!(night.sky[0] > 0.0 && night.shade[0] > 0.0);
        // The warmth is carried by the sun itself, at every hour.
        assert_eq!(night.sun, day.sun);
    }

    #[test]
    fn the_palette_follows_the_light_monotonically() {
        // More light is never darker: the sky and the shade rise with it.
        let mut prev_sky: Option<f32> = None;
        let mut prev_shade: Option<f32> = None;
        for i in 0..=20 {
            let light = i as f32 / 20.0;
            let p = Palette::at(light);
            let sky = p.sky[1];
            let shade = p.shade[0];
            if let Some(prev) = prev_sky {
                assert!(sky >= prev, "the sky fell as the light rose at {light}");
            }
            if let Some(prev) = prev_shade {
                assert!(shade >= prev, "the shade fell as the light rose at {light}");
            }
            prev_sky = Some(sky);
            prev_shade = Some(shade);
        }
    }
}
