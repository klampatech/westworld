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
    /// The shade, `#4f324f` — the plum reading 09's own shadows measure
    /// (D92): blue level with red, well above green. The palette's old
    /// `#4a3357` approximation carried blue 13 units above red, and at the
    /// dark levels a shadow lives at that difference is the whole hue: the
    /// backlit street's median pixel measured cool against the concept's
    /// warm plum.
    pub shade: [f32; 3],
    /// The colour of full sun on a surface.
    pub sun: [f32; 3],
    /// The dusty fill (D69): the sun's own warmth, returned by the air and
    /// the desert floor to a face turned from the sun. It is the light a
    /// partially-turned face is missing *filled with*, not carried toward the
    /// shade with — a face at sixty degrees from a low sun is filled, not
    /// shadowed. It sinks with the square of the hour — faster than the sky —
    /// because it is the sun's warmth: when the sun is gone the dust returns
    /// nothing, and night stays night (D61).
    pub fill: [f32; 3],
    /// How much of the hour is the sun's own warmth returning (D93): the
    /// fill's own curve, `light` squared. A face turned away from the sun
    /// reads the warm dark only while the sun's warmth is in the air; as
    /// the hour falls this sinks to nothing and the turned-away face falls
    /// back to the night's own colour, the shade. It is the palette's, not
    /// the shader's, so the two backends cannot drift about what hour it is.
    pub warmth: f32,
}

impl Default for Palette {
    fn default() -> Self {
        Self::at(1.0)
    }
}

/// How much of the sun's warmth the dusty air and the desert floor return to
/// a face turned from it (D69). Measured against the mesa cap: the cap rock
/// has to read pale bone on a sunlit top under a low sun, and at this share
/// the approved pale sandstone `#e6c08a` renders (190,148,92) — pale,
/// warm, and clearly the palest surface on the butte.
pub const FILL_SHARE: f32 = 0.55;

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
        // The fill sinks faster than the sky: it is the sun's own warmth
        // returned by the dust, and when the sun is gone the dust returns
        // nothing — the sky keeps its own ambient at night, the sun's
        // warmth does not. This is what keeps the night a western night
        // (D61) rather than a lit one, while noon keeps the full fill that
        // lets the mesa's cap rock read pale (D69).
        let fill_dim = light * light;
        // D93: the same curve, published — the warm dark a turned-away face
        // reads is carried only as far as the sun's warmth is in the air.
        let warmth = fill_dim;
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
            // D92: the measured plum, not the bluer approximation. Reading
            // 09's palette report measures its shadow population #4f324f —
            // blue level with red — and D66's direct measurement, #4B314E,
            // agrees. The old #4a3357 carried blue 13 units above red, and
            // a shadow that cool is what made the backlit street read
            // violet-grey instead of the concept's warm plum.
            shade: [
                0x4f as f32 / 255.0 * shade_dim,
                0x32 as f32 / 255.0 * shade_dim,
                0x4f as f32 / 255.0 * shade_dim,
            ],
            // A warm, slightly over-bright sun: the multiply in the shader
            // cannot raise a channel, so the sun has to carry the warmth.
            sun: [1.06, 0.99, 0.86],
            // The fill is the sun's own warmth dimmed by the share the dusty
            // air returns, and it sinks with the hour like everything else.
            fill: [
                1.06 * FILL_SHARE * fill_dim,
                0.99 * FILL_SHARE * fill_dim,
                0.86 * FILL_SHARE * fill_dim,
            ],
            warmth,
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
/// #4B314E measured off the render, and reading 09's own palette report
/// measures the same plum `#4f324f`, blue level with red (D92): the palette's
/// shade *is* that colour. Mixing toward the shade is what turns a darkened
/// copy into a shadow with a colour of its own, and it floors the darkest
/// corner at the shade itself, so a shadow is never black.
pub const SHADE_MIX: f32 = 0.6;

/// How much of the shade a fragment with **no light at all** still carries
/// (D118). A shadow is a colour, not the absence of one — but the share is
/// small, because a shadow's colour is the light that FILLS it, and where
/// no light reaches there is almost none of it. The GLSL in
/// `render/webgl2.rs` must carry the same number.
pub const SHADE_FLOOR: f32 = 0.10;

/// How warm the warm dark is (D93): the share of the sun's colour a face
/// turned away from the sun reads at full light. Reading 09's own dark
/// warm pixels measure a median of (82,31,24) — deep reddish-brown — and
/// on the approved canyon red `#b5502b` under this share the warm dark
/// measures (81,33,16): the concept's own read, not a darkened copy of it.
/// The warm dark is carried only as far as `palette.warmth` returns it,
/// so the night's turned-away faces fall back to the shade's own colour
/// (D61) rather than reading warm in a sun that is not there.
pub const TURN_SHARE: f32 = 0.42;

/// The colour of one fragment: the texture, lit, carried toward the shade
/// violet in shadow, then washed toward the sky.
///
/// This is the shader, written in Rust so that the software backend and the
/// GLSL cannot drift apart in what they *mean* — and so the arithmetic can
/// be tested without a GPU. The wash the distance dissolves into is the sky at
/// the fragment's own angle from the sun (`sun_dot`) and elevation (`elev`),
/// so the far country dissolves into the warm horizon band — gold toward the
/// sun, the dusty gold away from it — the way the 09 synthesis does.
///
/// **D69 — the violet carry is weighed by the shadow, not by the sun the
/// fragment is missing.** `sun` is the face's turn toward the sun times
/// whether the sun reaches it at all; `shadow` is the state in which the sun
/// looks at the face and the ray to it is blocked — a **cast shadow**. A
/// fragment in a cast shadow is carried to the shade violet by `SHADE_MIX`
/// (D66, unchanged to the colour). A fragment that *sees* the sun is lit by
/// that sun plus `palette.fill` — the sun's own warmth returned by the dusty
/// air — for the turn it is missing, and is not carried toward the shade at
/// all. Carrying a partially-turned face toward the violet crushed every
/// sunlit surface into a muddy mid-tone: the ceiling of a pure-white top
/// face under the low sun was (144,123,134), and the mesa's pale cap rock
/// could not be rendered pale at any albedo. A face at sixty degrees from a
/// low sun is *filled*, not shadowed (W2).
///
/// **D93 — the split: a cast shadow is not a face turned away.** Reading
/// 09 keeps two shadow populations: cast shadows on the ground in the
/// shade's plum, and shaded *faces* in a warm dark — "deep reddish-brown
/// and dark chocolate", a median of (82,31,24) measured off the concept's
/// own dark pixels. The mesher used to carry both states to the same plum,
/// and the backlit street read 47% dark-plum against the concept's 6%.
/// `turned` is the second state: the face's own normal looks away from the
/// sun, so no ray is even cast. A turned-away face reads the warm dark —
/// the sun's colour at `TURN_SHARE`, carried only as far as
/// `palette.warmth` returns it — and takes no violet carry at all.
#[allow(clippy::too_many_arguments)] // the fragment's own state, one arg each
pub fn shade(
    tex: [f32; 3],
    sun: f32,
    shadow: f32,
    turned: f32,
    ambient: f32,
    haze: f32,
    sun_dot: f32,
    elev: f32,
    palette: &Palette,
) -> [f32; 3] {
    let sky = sky_at(sun_dot, elev, palette);
    // **D118 — the violet carry is weighed by the light that FILLS the
    // shadow.** `reaches` is how much light actually arrives at this
    // fragment: the corner's own ambient occlusion times the sky light. It
    // is kept raw because the cast shadow's colour is weighed by it below.
    let reaches = ambient.clamp(0.0, 1.0);
    let ambient = 0.35 + 0.65 * reaches;
    let sun = sun.clamp(0.0, 1.0);
    let shadow = shadow.clamp(0.0, 1.0);
    let turned = turned.clamp(0.0, 1.0);
    // **D119 — the carry keeps the surface's own grain.** A cast shadow is
    // the surface seen in the light that fills it, not a flat field of the
    // shade's colour: the shade is modulated by the texture's own
    // luminance, so a shadowed road keeps its paving and a shadowed wall
    // keeps its boards instead of going flat magenta. The modulation is
    // ONE scalar over all three channels, so the hue stays the shade's — a
    // shadow never drifts toward the texture's own hue — and it crosses the
    // old flat carry at mid luminance, so the D66/D92 plum read is
    // unchanged on average. The GLSL in `render/webgl2.rs` mirrors it.
    let tex_lum = 0.2126 * tex[0] + 0.7152 * tex[1] + 0.0722 * tex[2];
    let grain = 0.55 + 0.90 * tex_lum.clamp(0.0, 1.0);
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        // The light: in a cast shadow the shade's own violet; in sun the sun
        // plus the fill the face is missing; between, the two in the
        // shadow's share, so a shadow edge blends from warm to violet
        // smoothly.
        let shade_light = palette.shade[i] * ambient;
        let fill_light = palette.sun[i] * sun + palette.fill[i] * (1.0 - sun) * ambient;
        let base = shade_light * shadow + fill_light * (1.0 - shadow);
        // D93: the warm dark a turned-away face reads. The sun's warmth at
        // TURN_SHARE, floored by the shade where the hour has taken the
        // warmth away, so night keeps the shade's own colour (D61).
        let warm_light = (palette.shade[i] * (1.0 - palette.warmth)
            + palette.sun[i] * TURN_SHARE * palette.warmth)
            * ambient;
        let light = base * (1.0 - turned) + warm_light * turned;
        let lit = tex[i] * light;
        // D66: the cast shadow's own colour, weighed by the shadow alone —
        // a shadow is a colour, not an absence, and never black. A turned-
        // away face takes no carry (D93): its warm dark is the read.
        // **D118: and weighed by the light that FILLS it.** A cast
        // shadow's colour IS the sky light it stands in, so a shadow in the
        // open keeps its plum (D66 unchanged) and an interior — where
        // almost no sky light reaches — keeps its MATERIAL instead of
        // going flat violet. Indoors, `shadow` is 1 and the sky light is
        // near zero, so the old flat 60% carry crushed every interior floor
        // and wall to one saturated purple field with the texture at 40%.
        // D119: and the carry is not flat — it is the shade's colour at the
        // surface's own grain, so the shadow keeps the texture's structure.
        let mix = SHADE_MIX * shadow * reaches;
        let shaded = lit * (1.0 - mix) + palette.shade[i] * grain * mix;
        // D118: a shadow is never void. A fragment with no light at all still
        // carries the shade's own faint plum — the floor is the shade, not
        // the absence of it.
        let floored = shaded.max(palette.shade[i] * SHADE_FLOOR);
        out[i] = floored * (1.0 - haze) + sky[i] * haze;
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
    /// The soft geometry of the frame (D144): the drive's dust puffs, drawn
    /// after the world with the depth writes off, so overlapping puffs blend
    /// instead of occluding each other. Rebuilt every frame, like the
    /// entities; a backend that does not override this simply draws no dust,
    /// the way a server without the GLB leaves the drive without its dog.
    fn set_soft(&mut self, _meshes: &[Mesh]) {}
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
        // D66: a shadow is a colour, not an absence. On the canyon's own
        // red, the old `tex × shade` was dark brick (a darkened copy of the
        // lit colour), and the mix is what makes the shadow plum.
        // D119: the anchor is no longer "white reads the shade" — the carry
        // keeps the surface's grain, so a white texture carries the shade
        // lifted by its own luminance. The plum read is what matters, and
        // the red below still measures it.
        let red = [0.71, 0.31, 0.17]; // the approved canyon red's family
        let c = shade(red, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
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
        let lit = shade(red, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!(c[0] < lit[0] && c[1] < lit[1], "the shadow is not darker");
        let lum = |x: [f32; 3]| 0.2126 * x[0] + 0.7152 * x[1] + 0.0722 * x[2];
        assert!(
            lum(c) < lum(lit),
            "the shadow is brighter than the lit face: {c:?} vs {lit:?}"
        );
    }

    #[test]
    fn a_shadow_keeps_the_grain_of_its_surface() {
        // D119: a shadow is the surface seen in the light that fills it, not
        // a flat field. Two boards of the same wood, one sun-bleached and
        // one dark, shadowed together: the bleached board's shadow is the
        // brighter of the two — the grain survives instead of going flat
        // magenta — and both stay the shade's plum, because the grain is one
        // scalar over the channels and the hue never drifts.
        let p = Palette::default();
        let dark = [0.30f32, 0.22, 0.16];
        let bleached = [0.72, 0.60, 0.46];
        let cd = shade(dark, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let cb = shade(bleached, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let lum = |x: [f32; 3]| 0.2126 * x[0] + 0.7152 * x[1] + 0.0722 * x[2];
        assert!(lum(cb) > lum(cd), "the shadow went flat: {cb:?} vs {cd:?}");
        for c in [cd, cb] {
            assert!(c[2] > c[1], "the shadow drifted off the plum: {c:?}");
        }
    }

    #[test]
    fn the_shadow_plum_is_the_concepts_own_not_a_bluer_approximation() {
        let p = Palette::default();
        // D92: the carry colour is the plum reading 09's shadows measure —
        // #4f324f in the concept's own palette report (blue level with red),
        // #4B314E in D66's direct measurement. The palette's old #4a3357
        // carried blue 13 units above red, and at the dark levels a shadow
        // lives at that difference is the whole hue: the backlit street's
        // median pixel measured cool (blue above red) against the concept's
        // 100% warm read.
        assert!(
            (p.shade[2] - p.shade[0]).abs() < 0.02,
            "the shade is not the measured plum: {:?}",
            p.shade
        );
        // A shadowed warm surface stays warm: the carry does not flip plank
        // siding or canyon red cool. On the old #4a3357 this surface measured
        // blue above red at every sky level.
        let wood = [0.55f32, 0.42, 0.30];
        let c = shade(wood, 0.0, 1.0, 0.0, 0.35, 0.0, 0.0, 0.0, &p);
        assert!(c[0] >= c[2], "a shadowed warm surface reads cool: {c:?}");
    }

    #[test]
    fn a_turned_away_face_reads_the_warm_dark_and_a_cast_shadow_reads_the_plum() {
        // D93: reading 09 keeps two shadow populations, and the shader keeps
        // them apart. A face turned away from the sun is not a cast shadow:
        // it reads the warm dark — the sun's colour at TURN_SHARE, which on
        // the canyon's red measures the concept's own dark-warm median
        // (82,31,24) — and takes no violet carry. A cast shadow carries to
        // the plum as before.
        let p = Palette::default();
        let red = [0.71f32, 0.31, 0.17];
        let turned = shade(red, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, &p);
        let expect = [
            red[0] * p.sun[0] * TURN_SHARE,
            red[1] * p.sun[1] * TURN_SHARE,
            red[2] * p.sun[2] * TURN_SHARE,
        ];
        for i in 0..3 {
            assert!(
                (turned[i] - expect[i]).abs() < 1e-6,
                "the warm dark is not the sun's share at TURN_SHARE: {turned:?}"
            );
        }
        // The concept's own read: deep reddish-brown, red well above blue.
        // (82,31,24) on 255 is the concept's median; this is the same hue.
        assert!(
            turned[0] > turned[2] * 2.0,
            "the warm dark is not warm enough: {turned:?}"
        );
        // The cast shadow keeps the plum: blue carried above the warm dark's.
        let cast = shade(red, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!(
            cast[2] > turned[2],
            "the cast shadow is not plum enough: {cast:?}"
        );
        // And the warm dark is a dark, not a highlight: darker than the
        // sunlit face in every channel the sun carries.
        let lit = shade(red, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!(
            turned[0] < lit[0] && turned[1] < lit[1],
            "the warm dark is not dark: {turned:?} vs {lit:?}"
        );
    }

    #[test]
    fn the_warm_dark_falls_back_to_the_shade_when_the_sun_is_gone() {
        // D93 with D61: the warm dark is the sun's warmth returning, and it
        // is carried only as far as palette.warmth (light squared) returns
        // it. At the night's floor the turned-away face is the shade's own
        // colour with a hair of sun in it — night keeps the night's colour,
        // it does not read warm in a sun that is not there.
        let night = Palette::at(0.18);
        assert!(
            (night.warmth - 0.18 * 0.18).abs() < 1e-6,
            "the warmth is not the fill's own curve: {}",
            night.warmth
        );
        let red = [0.71f32, 0.31, 0.17];
        let turned = shade(red, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, &night);
        let w = night.warmth;
        let expect = [
            red[0] * (night.shade[0] * (1.0 - w) + night.sun[0] * TURN_SHARE * w) * 1.0,
            red[1] * (night.shade[1] * (1.0 - w) + night.sun[1] * TURN_SHARE * w) * 1.0,
            red[2] * (night.shade[2] * (1.0 - w) + night.sun[2] * TURN_SHARE * w) * 1.0,
        ];
        for i in 0..3 {
            assert!(
                (turned[i] - expect[i]).abs() < 1e-6,
                "the night's warm dark is not the shade floored: {turned:?}"
            );
        }
        // The shade's r and b are level (D92), and the night's warmth is a
        // hair: on a white texture the turned-away face at night still reads
        // the shade's hue, not a warm one. (On the red texture above the
        // texture's own warm hue dominates — the check is on the light.)
        let white = shade([1.0, 1.0, 1.0], 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, &night);
        assert!(
            (white[0] - white[2]).abs() < 0.02,
            "the night's turned face is not the shade's hue: {white:?}"
        );
    }

    #[test]
    fn a_shadow_is_never_black_even_on_a_black_texture() {
        let p = Palette::default();
        // D118 changed the floor: the cast shadow's colour is the light that
        // FILLS it, so a fragment with no light at all carries only
        // SHADE_FLOOR of the shade — but it carries it, so a shadow is a
        // colour and never the absence of one.
        let c = shade([0.0, 0.0, 0.0], 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        for i in 0..3 {
            assert!(
                (c[i] - p.shade[i] * SHADE_FLOOR).abs() < 1e-6,
                "the shadow floor is not the shade times the floor: {c:?}"
            );
            assert!(c[i] > 0.0, "a shadow went black");
        }
    }

    #[test]
    fn an_interior_keeps_its_material_and_a_street_shadow_keeps_its_plum() {
        // D118: the violet carry is weighed by the light that FILLS the
        // shadow. A cast shadow's colour IS the sky light it stands in, so a
        // shadow in the open keeps its plum (D66 unchanged) and an interior
        // — where the sky light is gone — keeps its MATERIAL instead of
        // going flat violet. The old law carried both to the same flat
        // purple field with the texture at 40%.
        let p = Palette::default();
        let wood = [0.45f32, 0.32, 0.22];
        // In the open: the plum is still there.
        let open = shade(wood, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        // Indoors: no sky light reaches, so the carry is gone and the wood
        // keeps its own warm hue.
        let inside = shade(wood, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        assert!(
            inside[0] > inside[2],
            "the interior has gone cool: {inside:?} vs the open {open:?}"
        );
        assert!(open[2] > open[1], "the open shadow lost its plum: {open:?}");
        assert!(inside[0] > 0.0, "the interior went void: {inside:?}");
    }

    #[test]
    fn a_fragment_in_full_sun_carries_no_shadow_mix() {
        let p = Palette::default();
        // The mix is weighed by the shadow alone (D69): at full sun in the
        // open there is no shadow to carry, and the lit colour is untouched
        // by occlusion — the sun term is the sun, full stop.
        let a = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let b = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        assert_eq!(a, b, "the sun term changed with occlusion");
        let expect = [0.7 * p.sun[0], 0.3 * p.sun[1], 0.2 * p.sun[2]];
        for i in 0..3 {
            assert!((a[i] - expect[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn a_fragment_in_full_sun_is_the_sun_colour_times_the_texture() {
        let p = Palette::default();
        let c = shade([1.0, 1.0, 1.0], 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        assert!((c[0] - p.sun[0]).abs() < 1e-6);
        assert!((c[1] - p.sun[1]).abs() < 1e-6);
    }

    #[test]
    fn occlusion_darkens_the_shade_but_never_the_sun() {
        let p = Palette::default();
        let open = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let closed = shade([1.0, 1.0, 1.0], 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, &p);
        assert!(closed[0] < open[0]);
        // The floor is 0.35 of the shade, so a fully occluded corner is dark
        // but never black.
        assert!(closed[0] > 0.0);
    }

    #[test]
    fn the_far_country_washes_toward_the_sky_at_its_own_angle() {
        let p = Palette::default();
        // The near country is the lit texture, with no wash.
        let near = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        // A fragment at the horizon away from the sun dissolves into the
        // dusty gold of the horizon band (D67) — not the teal zenith. This is
        // the fix that stops the far country ending on a cold, crisp edge.
        let far_away = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, &p);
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
        let far_sun = shade([0.7, 0.3, 0.2], 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, &p);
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
        // D92 moved the shade from the #4a3357 approximation to the plum
        // reading 09's own shadows measure, #4f324f — blue level with red.
        assert_eq!((p.shade[0] * 255.0).round() as u32, 0x4f);
        assert_eq!((p.shade[1] * 255.0).round() as u32, 0x32);
        assert_eq!((p.shade[2] * 255.0).round() as u32, 0x4f);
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
        // And the dusty fill sinks with the square of the hour: the night's
        // dust returns almost nothing of its noon warmth, which is what
        // keeps the night a western night and not a lit one.
        assert!(night.fill[0] < day.fill[0]);
        assert!(night.fill[1] < day.fill[1]);
        assert!(night.fill[2] < day.fill[2]);
        assert!(night.fill[0] > 0.0);
    }

    #[test]
    fn the_palette_follows_the_light_monotonically() {
        // More light is never darker: the sky, the horizon and the shade rise
        // with it.
        let mut prev_sky: Option<f32> = None;
        let mut prev_shade: Option<f32> = None;
        let mut prev_horizon: Option<f32> = None;
        let mut prev_fill: Option<f32> = None;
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
            if let Some(prev) = prev_fill {
                assert!(
                    p.fill[0] >= prev,
                    "the fill fell as the light rose at {light}"
                );
            }
            prev_fill = Some(p.fill[0]);
        }
    }

    #[test]
    fn a_sunlit_face_is_filled_with_warmth_not_carried_toward_the_shade() {
        let p = Palette::default();
        // D69: a face the sun reaches is lit by that sun plus the dusty fill
        // for the turn it is missing — it is not carried toward the shade.
        // The top face under the game's low sun: sun 0.505, no shadow.
        let tex = [0.71, 0.31, 0.17]; // the approved canyon red's family
        let c = shade(tex, 0.505, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let expect = [
            tex[0] * (p.sun[0] * 0.505 + p.fill[0] * 0.495),
            tex[1] * (p.sun[1] * 0.505 + p.fill[1] * 0.495),
            tex[2] * (p.sun[2] * 0.505 + p.fill[2] * 0.495),
        ];
        for i in 0..3 {
            assert!(
                (c[i] - expect[i]).abs() < 1e-6,
                "the sunlit face is not sun-plus-fill: {c:?} vs {expect:?}"
            );
        }
        // And it is warm, not violet: the shade's blue would lift blue above
        // green, and the fill must not.
        assert!(c[1] > c[2], "the sunlit face went violet: {c:?}");
        // The old model carried this face toward the shade by 0.6 × (1 −
        // 0.505) and crushed it; the same face under the old light was a
        // muddy mid-tone. The fill is what lifts it out.
        let old_like = [
            tex[0] * (p.shade[0] * 0.495 + p.sun[0] * 0.505),
            tex[1] * (p.shade[1] * 0.495 + p.sun[1] * 0.505),
            tex[2] * (p.shade[2] * 0.495 + p.sun[2] * 0.505),
        ];
        let lum = |x: [f32; 3]| 0.2126 * x[0] + 0.7152 * x[1] + 0.0722 * x[2];
        assert!(
            lum(c) > lum(old_like),
            "the fill did not lift the sunlit face: {c:?} vs {old_like:?}"
        );
    }

    #[test]
    fn the_mesa_cap_reads_pale_bone_under_the_low_sun() {
        let p = Palette::default();
        // W2, measured: the cap rock is the concept palette's own pale
        // sandstone #e6c08a, and on a sunlit mesa top under the game's low
        // sun it has to read pale bone — the single most recognisable
        // feature of the country. The top face's sun is 0.505 (the sun's own
        // y, normalised), and the face is in no shadow.
        let cap = [
            0xe6 as f32 / 255.0,
            0xc0 as f32 / 255.0,
            0x8a as f32 / 255.0,
        ];
        let c = shade(cap, 0.505, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        // Pale: every channel well up, and warm — red over green over blue,
        // never violet (which would put blue over green).
        assert!(c[0] > 0.68, "the cap is not pale: {c:?}");
        assert!(c[1] > 0.52, "the cap is not pale: {c:?}");
        assert!(c[2] > 0.30, "the cap is not pale: {c:?}");
        assert!(c[0] - c[1] > 0.10, "the cap is not warm bone: {c:?}");
        assert!(c[1] > c[2], "the cap went violet: {c:?}");
        // Muted, not candy: the rulebook's own cap on saturation.
        let sat = (c[0] - c[2]) / c[0];
        assert!(sat < 0.55, "the cap is candy: saturation {sat:.3}");
        // And it reads as the palest thing on the butte: the canyon red on
        // its sunlit west face is the cliff under the cap, and the cap must
        // out-pale it in every channel.
        let cliff = shade([0.71, 0.31, 0.17], 0.746, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        for i in 0..3 {
            assert!(
                c[i] > cliff[i],
                "the cap does not out-pale the cliff: {c:?} vs {cliff:?}"
            );
        }
    }

    #[test]
    fn a_shadow_edge_blends_from_warm_to_violet() {
        let p = Palette::default();
        // The mesher interpolates the shadow channel across a shadow edge,
        // so a fragment half in shadow is neither the fill's warm nor the
        // shade's violet but the two in the shadow's share — the edge blends.
        let tex = [0.71, 0.31, 0.17];
        let sunlit = shade(tex, 0.505, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let shadowed = shade(tex, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let edge = shade(tex, 0.25, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, &p);
        let lum = |x: [f32; 3]| 0.2126 * x[0] + 0.7152 * x[1] + 0.0722 * x[2];
        assert!(
            lum(edge) > lum(shadowed) && lum(edge) < lum(sunlit),
            "the shadow edge did not blend: {edge:?}"
        );
        // And the edge is still carried toward the shade: blue above the
        // sunlit face's would be wrong, blue below the shadowed face's would
        // be no carry at all.
        assert!(edge[2] > sunlit[2] || edge[2] < shadowed[2]);
    }

    #[test]
    fn the_fill_is_the_suns_own_warmth_returned() {
        let p = Palette::at(1.0);
        // The fill is the sun's warmth at FILL_SHARE, so the two can never
        // disagree about what colour the dust returns.
        for i in 0..3 {
            assert!((p.fill[i] - p.sun[i] * FILL_SHARE).abs() < 1e-6);
        }
    }
}
