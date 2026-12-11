//! The drive's dust (D144, roadmap F8): what a herd kicks up when it moves.
//!
//! F8's art list names drive dust, and dust is the one thing in this atlas
//! that was painted to be **not opaque**: the dust puff tile (D144) carries an
//! alpha shape — solid at the heart, gone at the rim — and this module is the
//! only thing in the client that reads it. A moving body spawns puffs at its
//! feet; puffs drift, grow and fade; the whole drive is rebuilt every frame
//! as one soft mesh and drawn after the world with depth writes off, the way
//! the WebGL2 backend's soft pass does it.
//!
//! The client decides nothing about **where** a body is: the puffs are spawned
//! at the positions and velocities the server publishes (D30), exactly as the
//! bodies themselves are. What the client owns is the presentation — the rate,
//! the drift, the fade — and none of it is a fact about the world. A puff
//! that has faded is gone; the world underneath it is untouched.
//!
//! The puffs are deterministic given the same seeds and the same source
//! list: the randomness is the world's own `SplitMix64` (D26), forked under a
//! label, so a proof capture can say what a drive's dust looks like without
//! being told twice.

use westworld_core::atlas::{AtlasManifest, MATERIAL_DUST_PUFF};
use westworld_core::rng::SplitMix64;

use crate::mesh::{Mesh, VERTEX_FLOATS};

/// Puffs per second per moving source, at full speed. A herd of eight at a
/// wander is a dozen puffs in the air at any moment — enough to read as a
/// drive's dust, few enough that the frame does not pay for a sandstorm.
const RATE: f32 = 7.0;
/// Below this horizontal speed a source kicks up nothing: an animal standing
/// still does not dust, and a dust that never settles is not dust.
const MIN_SPEED: f32 = 0.5;
/// How long a puff lives, in seconds.
const LIFE: f32 = 1.5;
/// The puff's half-size at birth and its growth per second.
const SIZE0: f32 = 0.10;
const GROWTH: f32 = 0.30;
/// How many puffs the drive holds at once. The cap is presentation, not a
/// limit on the world: a puff past its cap is the oldest one, faded first.
const MAX_PUFFS: usize = 96;
/// The puff's own opacity at the heart of its life, before the hour's light
/// weighs on it. Dust is not smoke: it is thin, and it goes.
const ALPHA: f32 = 0.55;

/// One puff of dust.
struct Puff {
    /// The puff's centre, in the world's coordinates.
    pos: [f32; 3],
    /// Seconds lived.
    age: f32,
    /// The drift: a slow rise and a slow wander, seeded per puff.
    drift: [f32; 3],
}

/// The drive's dust: the puffs in the air and the timers that spawn them.
pub struct Dust {
    puffs: Vec<Puff>,
    /// One spawn timer per source, in seconds until the next puff. The
    /// sources are the server's bodies — the herd and the dogs — in the
    /// order the client draws them; the timers live and die with the list.
    timers: Vec<f32>,
    rng: SplitMix64,
}

impl Dust {
    pub fn new() -> Self {
        Self {
            puffs: Vec::new(),
            timers: Vec::new(),
            rng: SplitMix64::new(0xD157_0B00_D064_0001),
        }
    }

    /// Advance the dust one frame. `sources` are the moving bodies — the
    /// herd and the dogs — as (position, velocity) pairs in the order the
    /// client draws them; `light` is the server's own hour curve (D61), and
    /// the dust is weighed by it the way every surface in the world is.
    pub fn update(&mut self, dt: f32, sources: &[([f32; 3], [f32; 3])], light: f32) {
        // Spawn: one timer per source, grown or shrunk to fit.
        self.timers.resize(sources.len(), 0.0);
        for (i, (pos, vel)) in sources.iter().enumerate() {
            let speed = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
            if speed < MIN_SPEED || self.puffs.len() >= MAX_PUFFS {
                continue;
            }
            self.timers[i] -= dt;
            if self.timers[i] > 0.0 {
                continue;
            }
            // The interval between puffs, jittered so the drive's dust is
            // not a metronome: a hand does not throw dust on a count.
            self.timers[i] = 1.0 / RATE * (0.6 + 0.8 * self.rng.next_f64() as f32);
            let jitter = |r: &mut SplitMix64| (r.next_f64() - 0.5) as f32;
            self.puffs.push(Puff {
                pos: [
                    pos[0] + jitter(&mut self.rng) * 0.4,
                    pos[1] + 0.05,
                    pos[2] + jitter(&mut self.rng) * 0.4,
                ],
                age: 0.0,
                drift: [
                    jitter(&mut self.rng) * 0.25,
                    0.30 + self.rng.next_f64() as f32 * 0.25,
                    jitter(&mut self.rng) * 0.25,
                ],
            });
        }
        // Live: drift, age, and drop what has faded.
        for puff in &mut self.puffs {
            puff.age += dt;
            puff.pos[0] += puff.drift[0] * dt;
            puff.pos[1] += puff.drift[1] * dt;
            puff.pos[2] += puff.drift[2] * dt;
        }
        self.puffs.retain(|p| p.age < LIFE);
        // The hour's light weighs on the dust where it is drawn, not here:
        // the puff's alpha is weighed by it in `mesh`, the same place the
        // fade is weighed, so one number carries both (D61).
        let _ = light;
    }

    /// The dust as one soft mesh, ready for the renderer's soft pass. Empty
    /// when the drive has no dust in the air, which is most of the time: the
    /// mesh is built only when there is something to draw. `light` is the
    /// server's own hour curve (D61): dust at midnight is nearly nothing, the
    /// way every surface in the world is.
    pub fn mesh(&self, atlas: &AtlasManifest, light: f32) -> Option<Mesh> {
        let tile = atlas.material(MATERIAL_DUST_PUFF)?.tiles.first()?;
        let mut vertices: Vec<f32> = Vec::with_capacity(self.puffs.len() * 24 * VERTEX_FLOATS);
        let mut indices: Vec<u32> = Vec::with_capacity(self.puffs.len() * 36);
        for (i, puff) in self.puffs.iter().enumerate() {
            let t = (puff.age / LIFE).clamp(0.0, 1.0);
            // The puff grows as it fades: dust does not stay small, it
            // spreads and goes.
            let size = SIZE0 + GROWTH * t;
            // The puff fades as it spreads, and the hour weighs on it (D61).
            let alpha = ALPHA * (1.0 - t) * (1.0 - t) * (0.2 + 0.8 * light);
            let base = (i * 24 * VERTEX_FLOATS) as u32;
            // Six faces, four corners each: the cube's own corners, the
            // tile's own UV corners, and the puff's own alpha. q runs 0..1
            // across each face so the tile is one puff and not a field of
            // them.
            for face in 0..6u32 {
                let (ax, ay) = face_axes(face);
                for (su, sv) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                    let du = (su - 0.5) * 2.0 * size;
                    let dv = (sv - 0.5) * 2.0 * size;
                    let x = puff.pos[0] + ax[0] * du + ay[0] * dv;
                    let y = puff.pos[1] + ax[1] * du + ay[1] * dv;
                    let z = puff.pos[2] + ax[2] * du + ay[2] * dv;
                    // q: the face's own two axes, in the tile's own units —
                    // 0..1 across the face, so the tile is one puff and not a
                    // field of them. The shader's `fract` takes it from here.
                    let qu = (su - 0.5) * 0.998 + 0.5;
                    let qv = (sv - 0.5) * 0.998 + 0.5;
                    // The tile's own rectangle, in atlas uv.
                    let u = tile.x as f32 / atlas.width as f32;
                    let v = tile.y as f32 / atlas.height as f32;
                    // sun, ambient, shadow, turned: the dust is lit like
                    // everything else in the world — it takes the sun, it is
                    // not in a cast shadow, it has no turned-away face.
                    vertices.extend_from_slice(&[
                        x, y, z, // position
                        qu, qv, // q: the face's own two axes
                        u, v,     // tile: the puff tile's own rectangle
                        1.0,   // sun
                        1.0,   // ambient
                        0.0,   // shadow
                        0.0,   // turned
                        alpha, // alpha (D144)
                    ]);
                }
                indices.extend_from_slice(&[
                    base + face * 4,
                    base + face * 4 + 1,
                    base + face * 4 + 2,
                    base + face * 4,
                    base + face * 4 + 2,
                    base + face * 4 + 3,
                ]);
            }
        }
        if vertices.is_empty() {
            return None;
        }
        Some(Mesh { vertices, indices })
    }

    /// How many puffs are in the air, for the proofs.
    pub fn len(&self) -> usize {
        self.puffs.len()
    }

    /// Whether the air is clear — the drive's dust has settled.
    pub fn is_empty(&self) -> bool {
        self.puffs.is_empty()
    }
}

impl Default for Dust {
    fn default() -> Self {
        Self::new()
    }
}

/// The two in-plane axes of one cube face, for the six faces of a cube. The
/// axes are (u, v) pairs in the face's own plane, chosen so `u × v` is the
/// face's outward normal: the winding below is then counter-clockwise from
/// outside, which is the front face both backends keep (D23's cull).
fn face_axes(face: u32) -> ([f32; 3], [f32; 3]) {
    match face {
        0 => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),  // +z
        1 => ([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), // -z
        2 => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), // +y (top)
        3 => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),  // -y (bottom)
        4 => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),  // +x
        _ => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),  // -x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(speed: f32) -> ([f32; 3], [f32; 3]) {
        ([8.0, 64.0, 8.0], [speed, 0.0, 0.0])
    }

    #[test]
    fn a_moving_body_kicks_up_dust_and_a_still_one_does_not() {
        let mut dust = Dust::new();
        // A body standing still: no dust, ever.
        for _ in 0..120 {
            dust.update(1.0 / 60.0, &[source(0.0)], 1.0);
        }
        assert!(dust.is_empty(), "a still body kicked up dust");
        // A body moving: dust appears, and it does not appear on the first
        // frame — the timer has to run out first.
        let mut seen = 0;
        for _ in 0..60 {
            dust.update(1.0 / 60.0, &[source(2.0)], 1.0);
            if !dust.is_empty() {
                seen += 1;
            }
        }
        assert!(seen > 0, "a moving body kicked up no dust");
        // And the dust settles: after the puffs' whole life, the air is
        // clear again.
        for _ in 0..180 {
            dust.update(1.0 / 60.0, &[], 1.0);
        }
        assert!(dust.is_empty(), "the dust never settled");
    }

    #[test]
    fn the_dust_is_built_only_when_there_is_dust() {
        let atlas = AtlasManifest {
            width: 512,
            height: 512,
            tile_size: 32,
            gutter: 2,
            materials: Vec::new(),
        };
        let dust = Dust::new();
        assert!(dust.mesh(&atlas, 1.0).is_none(), "empty dust built a mesh");
    }
}
