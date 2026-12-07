//! The renderer, behind a trait (D23).
//!
//! Only one backend ships in v1 — WebGL2 — but the trait is the seam that
//! keeps WebGPU from becoming a rewrite. The software backend beside it is
//! not a second renderer for the game: it is the one that lets the whole
//! pipeline be tested natively, and the one the headless proofs can fall
//! back on.
//!
//! The sky is the one part of the frame that is not a texture (D25): it is a
//! colour the palette owns, washed toward the sun. [`sky_at`] is that wash,
//! written once here so the two backends cannot drift apart in what it means.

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
    /// The sky at its zenith, `#6fa8a7` — the approved teal (D25).
    pub sky: [f32; 3],
    /// The dusty gold of the horizon, `#fac26b` — the colour the far country
    /// dissolves into, measured off the sun side of the 09 synthesis.
    pub horizon: [f32; 3],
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
        // The dusty gold sinks with the sky: the same wash, dimmer, because
        // the night's colour is the horizon's colour, not its absence.
        let horizon_dim = 0.2 + 0.8 * light;
        // The shade sinks toward black as the light falls, but never to it:
        // the floor is the night's own violet.
        let shade_dim = 0.25 + 0.75 * light;
        Self {
            sky: [
                0x6f as f32 / 255.0 * sky_dim,
                0xa8 as f32 / 255.0 * sky_dim,
                0xa7 as f32 / 255.0 * sky_dim,
            ],
            horizon: [
                0xfa as f32 / 255.0 * horizon_dim,
                0xc2 as f32 / 255.0 * horizon_dim,
                0x6b as f32 / 255.0 * horizon_dim,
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

/// How fast the sun's wash fades with angular distance. The gold reaches well
/// up the sky and the white disc is tight: measured off the 09 synthesis, the
/// gold is still half its strength a third of the way out from the sun, and
/// the white is a disc a few degrees across.
const GLOW_SHARPNESS: f32 = 4.0;
const DISC_SHARPNESS: f32 = 64.0;

/// How the sky's warmth is distributed with height (D67). `elev` is the sine
/// of the view ray's elevation — 1 at the zenith, 0 at the horizon — and the
/// warm band is the complement of that, raised to this power. Measured off the
/// 09 synthesis: the cyan holds from the zenith through the middle sky, and
/// the dusty gold sits on the horizon as a band, not a wash over the whole
/// dome. The power keeps the band in the lower sky — a straight ramp would
/// warm the middle sky too and lose the cyan overhead.
const HORIZON_BAND_EXP: f32 = 2.5;

/// How warm the sky is at a given ray elevation: 0 at the zenith (the approved
/// teal), 1 at the horizon (the dusty gold). The vertical gradient the 09
/// synthesis's sky has and a flat wash does not — the far country dissolves
/// into this band, so the horizon is warm on the sun's side and away from it
/// alike, which is what stops the sky reading as a flat clear blue.
pub fn horizon_band(elev: f32) -> f32 {
    let h = 1.0 - elev.clamp(0.0, 1.0);
    h.powf(HORIZON_BAND_EXP)
}

/// The colour of the sky at a given angular distance from the sun and ray
/// elevation.
///
/// The sky is the approved teal (D25) with two washes on top of it, measured
/// off the 09 synthesis: a *vertical* gradient that warms from the teal zenith
/// toward the dusty-gold horizon band (D67), and the *sun's* wash — gold at a
/// moderate angle, warming to the sun's own white at the disc. `sun_dot` is
/// the cosine of the angle between the view ray and the sun, in `0..=1`;
/// `elev` is the sine of the ray's elevation, 1 at the zenith and 0 at the
/// horizon.
pub fn sky_at(sun_dot: f32, elev: f32, palette: &Palette) -> [f32; 3] {
    let d = sun_dot.clamp(0.0, 1.0);
    let band = horizon_band(elev);
    // The wash fades with angular distance: gold reaches well up the sky, the
    // white is a tight disc.
    let glow = d.powf(GLOW_SHARPNESS);
    let disc = d.powf(DISC_SHARPNESS);
    let mut out = [0.0f32; 3];
    for (i, &sky) in palette.sky.iter().enumerate() {
        // The vertical gradient: teal at the zenith, washed toward the dusty
        // gold as the ray falls toward the horizon.
        let base = sky + (palette.horizon[i] - sky) * band;
        // The sun's wash on top: gold at a moderate angle, the sun's own white
        // at the disc.
        let wash = palette.horizon[i] + (palette.sun[i] - palette.horizon[i]) * disc;
        out[i] = base + (wash - base) * glow;
    }
    out
}

/// One frame's worth of camera and atmosphere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: [f32; 3],
    /// The camera's basis, so the sky can be computed per pixel from the view
    /// ray rather than from a flat colour. The basis is a world fact (the
    /// sun's direction and the camera's orientation), not a per-frame one; it
    /// rides along so the renderer is told which way it is looking.
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
    /// The sun's direction, so the sky can be washed toward it. The sun is a
    /// world fact (D25), not a per-frame one; it rides along so the renderer
    /// is told where the light is rather than reading it out of the mesher.
    pub sun_dir: [f32; 3],
    /// The distance at which the haze starts, and the distance at which it
    /// has finished. Both are tied to the streaming radius (D28).
    pub haze_start: f32,
    pub haze_end: f32,
}

/// The view ray through a point on the screen, `sx` and `sy` in `-1..=1`
/// (left/bottom is `-1`), for a camera with this basis. The ray is the
/// direction from the eye through that point, normalised: the camera looks down
/// its own `-z`, so the ray is `forward` leaned by `right` and `up`. The field
/// of view is the projection's own fact (D23), borrowed here so the sky can
/// rebuild the ray without reading the projection matrix back.
pub fn view_ray(frame: &Frame, sx: f32, sy: f32, aspect: f32) -> [f32; 3] {
    let half = (crate::game::FOV * 0.5).tan();
    let mut ray = [
        frame.forward[0] + frame.right[0] * sx * half * aspect + frame.up[0] * sy * half,
        frame.forward[1] + frame.right[1] * sx * half * aspect + frame.up[1] * sy * half,
        frame.forward[2] + frame.right[2] * sx * half * aspect + frame.up[2] * sy * half,
    ];
    let len = (ray[0] * ray[0] + ray[1] * ray[1] + ray[2] * ray[2]).sqrt();
    if len < 1e-9 {
        return frame.forward;
    }
    ray[0] /= len;
    ray[1] /= len;
    ray[2] /= len;
    ray
}

/// How much of the sky a point at `distance` has taken on.
pub fn haze_amount(distance: f32, start: f32, end: f32) -> f32 {
    if end <= start {
        return if distance >= end { 1.0 } else { 0.0 };
    }
    let t = ((distance - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a fragment in full shade is carried from `texture × light` toward
/// the shade violet (D66). A shadow that is merely a darkened copy of the lit
/// colour is the Minecraft read the rulebook rejects: on red sandstone,
/// `tex × violet` is dark brick, and the 09 synthesis's shadows are plum —
/// #4B314E measured off the render, within a hair of the palette's own shade
/// #4a3357. Mixing toward the shade is what turns a darkened copy into a
/// shadow with a colour of its own, and it floors the darkest corner at the
/// shade itself, so a shadow is never black.
pub const SHADE_MIX: f32 = 0.6;

/// The colour of one fragment: the texture, lit, carried toward the shade
/// violet in shadow, then washed toward the sky.
///
/// This is the shader, written in Rust so that the software backend and the
/// GLSL cannot drift apart in what they *mean* — and so the arithmetic can
/// be tested without a GPU. The wash the distance dissolves into is the sky at
/// the fragment's own angle from the sun (`sun_dot`) and elevation (`elev`),
/// so the far country dissolves into the warm horizon band — gold toward the
/// sun, the dusty gold away from it — the way the 09 synthesis does.
pub fn shade(
    tex: [f32; 3],
    sun: f32,
    ambient: f32,
    haze: f32,
    sun_dot: f32,
    elev: f32,
    palette: &Palette,
) -> [f32; 3] {
    let sky = sky_at(sun_dot, elev, palette);
    let ambient = 0.35 + 0.65 * ambient.clamp(0.0, 1.0);
    // The shadow's own colour, weighed by how much of the sun the fragment is
    // missing: a face turned from the sun, or a face the sun cannot reach.
    let mix = SHADE_MIX * (1.0 - sun.clamp(0.0, 1.0));
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let light = palette.shade[i] * ambient * (1.0 - sun) + palette.sun[i] * sun;
        let lit = tex[i] * light;
        let shaded = lit * (1.0 - mix) + palette.shade[i] * mix;
        out[i] = shaded * (1.0 - haze) + sky[i] * haze;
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
    fn a_fragment_in_full_shade_is_carried_to_the_violet_shade() {
        let p = Palette::default();
        // D66: a shadow is a colour, not an absence. On a white texture the
        // multiply already is the shade, so the mix changes nothing there —
        // but on the canyon's own red, the old `tex × shade` was dark brick
        // (a darkened copy of the lit colour), and the mix is what makes the
        // shadow plum.
        let white = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!((white[0] - p.shade[0]).abs() < 1e-6);
        assert!((white[2] - p.shade[2]).abs() < 1e-6);
        let red = [0.71, 0.31, 0.17]; // the approved canyon red's family
        let c = shade(red, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        // The old darkened copy: blue under a third of red, the hue still
        // brick. The mixed shadow lifts blue well above that — the 09
        // synthesis measures #4B314E, blue nearly level with red.
        let copy = [
            red[0] * p.shade[0],
            red[1] * p.shade[1],
            red[2] * p.shade[2],
        ];
        assert!(
            c[2] > copy[2] * 2.5,
            "the shadow is still a darkened copy: {c:?} vs {copy:?}"
        );
        assert!(c[2] > c[1], "the shadow is not violet enough: {c:?}");
        // And the shadow stays a shadow: darker than the lit face in the warm
        // channels, and darker overall. The blue is allowed to rise above the
        // lit face's — warm sunlight carries little blue, and the violet cast
        // is exactly that rise — but the light as a whole falls.
        let lit = shade(red, 1.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!(c[0] < lit[0] && c[1] < lit[1], "the shadow is not darker");
        let lum = |x: [f32; 3]| 0.2126 * x[0] + 0.7152 * x[1] + 0.0722 * x[2];
        assert!(
            lum(c) < lum(lit),
            "the shadow is brighter than the lit face: {c:?} vs {lit:?}"
        );
    }

    #[test]
    fn a_shadow_is_never_black_even_on_a_black_texture() {
        let p = Palette::default();
        // The floor of the darkest corner is SHADE_MIX of the shade itself,
        // whatever the texture: a shadow is a colour, not the absence of one.
        let c = shade([0.0, 0.0, 0.0], 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        for i in 0..3 {
            assert!(
                (c[i] - p.shade[i] * SHADE_MIX).abs() < 1e-6,
                "the shadow floor is not the shade times the mix: {c:?}"
            );
            assert!(c[i] > 0.0, "a shadow went black");
        }
    }

    #[test]
    fn a_fragment_in_full_sun_carries_no_shadow_mix() {
        let p = Palette::default();
        // The mix is weighed by the sun the fragment is missing: at full sun
        // there is no shadow to carry, and the lit colour is untouched.
        let a = shade([0.7, 0.3, 0.2], 1.0, 1.0, 0.0, 0.0, 0.0, &p);
        let b = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 0.0, 0.0, &p);
        assert_eq!(a, b, "the sun term changed with occlusion");
        let expect = [0.7 * p.sun[0], 0.3 * p.sun[1], 0.2 * p.sun[2]];
        for i in 0..3 {
            assert!((a[i] - expect[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn a_fragment_in_full_sun_is_the_sun_colour_times_the_texture() {
        let p = Palette::default();
        let c = shade([1.0, 1.0, 1.0], 1.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!((c[0] - p.sun[0]).abs() < 1e-6);
        assert!((c[1] - p.sun[1]).abs() < 1e-6);
    }

    #[test]
    fn occlusion_darkens_the_shade_but_never_the_sun() {
        let p = Palette::default();
        let open = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let closed = shade([1.0, 1.0, 1.0], 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        assert!(closed[0] < open[0]);
        // The floor is 0.35 of the shade, so a fully occluded corner is dark
        // but never black.
        assert!(closed[0] > 0.0);
    }

    #[test]
    fn the_far_country_washes_toward_the_sky_at_its_own_angle() {
        let p = Palette::default();
        // The near country is the lit texture, with no wash.
        let near = shade([0.7, 0.3, 0.2], 1.0, 1.0, 0.0, 0.0, 0.0, &p);
        // A fragment at the horizon away from the sun dissolves into the
        // dusty gold of the horizon band (D67) — not the teal zenith. This is
        // the fix that stops the far country ending on a cold, crisp edge.
        let far_away = shade([0.7, 0.3, 0.2], 1.0, 1.0, 1.0, 0.0, 0.0, &p);
        // (The band=1 mix is `sky + (horizon - sky)`, which floats a hair off
        // the gold itself, so this is an epsilon check, not an exact one.)
        for i in 0..3 {
            assert!(
                (far_away[i] - p.horizon[i]).abs() < 1e-6,
                "the far country did not dissolve into the horizon gold: {far_away:?}"
            );
        }
        // A fragment at the horizon on the sun's side dissolves into the
        // sun's own white, the way the 09 synthesis's street does.
        let far_sun = shade([0.7, 0.3, 0.2], 1.0, 1.0, 1.0, 1.0, 0.0, &p);
        for i in 0..3 {
            assert!(
                (far_sun[i] - p.sun[i]).abs() < 1e-6,
                "the far country did not dissolve into the sun's white: {far_sun:?}"
            );
        }
        assert_ne!(near, far_away);
    }

    #[test]
    fn the_sky_is_teal_away_from_the_sun_and_white_at_it() {
        let p = Palette::default();
        // The sun's wash, measured at the zenith (elev 1.0) where the horizon
        // band is zero and cannot muddy it: away from the sun the sky is the
        // approved teal; at the sun it is the sun's own warm white. The wash
        // is monotonic in between: turning toward the sun never darkens the
        // sky.
        let away = sky_at(0.0, 1.0, &p);
        let mid = sky_at(0.5, 1.0, &p);
        let at = sky_at(1.0, 1.0, &p);
        assert_eq!(away, p.sky);
        assert_eq!(at, p.sun);
        // The sun's white is brighter than the teal in every channel, and the
        // red channel rises the most: the sky shifts from blue-green toward
        // the warm white as the ray turns toward the sun.
        assert!(at[0] > mid[0] && mid[0] > away[0], "the sky did not warm");
        assert!(at[1] > away[1], "the green fell toward the sun");
        assert!(at[2] > away[2], "the blue fell toward the sun");
        // The red rises the fastest: that is what makes the glow gold rather
        // than grey.
        assert!(
            at[0] - away[0] > at[2] - away[2],
            "the red did not rise faster than the blue"
        );
    }

    #[test]
    fn the_sky_warms_from_the_teal_zenith_to_the_gold_horizon() {
        let p = Palette::default();
        // D67: the sky is not a flat wash. Away from the sun, the zenith is
        // the approved teal and the horizon is the dusty gold — the vertical
        // gradient measured off 09 (cyan above, gold-peach at the horizon).
        let zenith = sky_at(0.0, 1.0, &p);
        let horizon = sky_at(0.0, 0.0, &p);
        // The zenith is the teal exactly (the band is zero there); the horizon
        // is the gold to within a float's hair (the band=1 mix).
        assert_eq!(zenith, p.sky);
        for i in 0..3 {
            assert!(
                (horizon[i] - p.horizon[i]).abs() < 1e-6,
                "the horizon is not the dusty gold: {horizon:?}"
            );
        }
        // The warming is monotonic as the ray falls toward the horizon: the
        // lower the ray, the warmer — red rises against blue the whole way
        // down, so the sky never cools toward the ground.
        let mut prev_r_minus_b = f32::NEG_INFINITY;
        for elev in [1.0, 0.8, 0.6, 0.4, 0.2, 0.0] {
            let c = sky_at(0.0, elev, &p);
            let r_minus_b = c[0] - c[2];
            assert!(
                r_minus_b > prev_r_minus_b,
                "the sky did not warm toward the horizon at elev {elev}"
            );
            prev_r_minus_b = r_minus_b;
        }
        // The band function itself: 0 at the zenith, 1 at the horizon, and a
        // fraction in between — the gradient is a ramp, not a step.
        assert_eq!(horizon_band(1.0), 0.0);
        assert_eq!(horizon_band(0.0), 1.0);
        let mid = horizon_band(0.5);
        assert!(mid > 0.0 && mid < 1.0, "the band is not a ramp: {mid}");
        // And the band holds the cyan overhead: at a third of the way up the
        // sky the warmth is still a minority of the way to gold.
        assert!(
            horizon_band(0.66) < 0.25,
            "the warm band reaches too far up the sky"
        );
    }

    #[test]
    fn the_horizon_is_the_measured_dusty_gold() {
        let p = Palette::default();
        // The dusty gold is grounded in the 09 synthesis: #fac26b, the colour
        // measured off the sun side of the render at a moderate angle.
        assert!((p.horizon[0] * 255.0).round() as u32 == 0xfa);
        assert!((p.horizon[1] * 255.0).round() as u32 == 0xc2);
        assert!((p.horizon[2] * 255.0).round() as u32 == 0x6b);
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
        // The horizon's dusty gold sinks with the sky: the same wash, dimmer.
        assert!(night.horizon[0] < day.horizon[0]);
        assert!(night.horizon[1] < day.horizon[1]);
        // Never black: the night's floor is above zero.
        assert!(night.sky[0] > 0.0 && night.shade[0] > 0.0);
        // The warmth is carried by the sun itself, at every hour.
        assert_eq!(night.sun, day.sun);
    }

    #[test]
    fn the_palette_follows_the_light_monotonically() {
        // More light is never darker: the sky, the horizon and the shade rise
        // with it.
        let mut prev_sky: Option<f32> = None;
        let mut prev_shade: Option<f32> = None;
        let mut prev_horizon: Option<f32> = None;
        for i in 0..=20 {
            let light = i as f32 / 20.0;
            let p = Palette::at(light);
            let sky = p.sky[1];
            let shade = p.shade[0];
            let horizon = p.horizon[1];
            if let Some(prev) = prev_sky {
                assert!(sky >= prev, "the sky fell as the light rose at {light}");
            }
            if let Some(prev) = prev_shade {
                assert!(shade >= prev, "the shade fell as the light rose at {light}");
            }
            if let Some(prev) = prev_horizon {
                assert!(
                    horizon >= prev,
                    "the horizon fell as the light rose at {light}"
                );
            }
            prev_sky = Some(sky);
            prev_shade = Some(shade);
            prev_horizon = Some(horizon);
        }
    }
}
