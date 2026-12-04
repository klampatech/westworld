//! An articulated model: a skeleton of tapered boxes, posed by a gait.
//!
//! This is the shape a **character** takes in westworld (D47). It exists
//! because D21 forbids a character that reads as a voxelised minifig, and
//! because D36 already gave the pipeline a channel for boxes at a scale
//! finer than a block. A model is a tree of parts; every part is a box that
//! may be **tapered** along one axis and **rotated** about a pivot, and every
//! part may **swing** with the gait. The result is drawn through the same
//! atlas and the same vertex format as the terrain, so it costs the renderer
//! nothing new.
//!
//! The model is **data** (D18): `tools/asset-gen` writes it, the server
//! serves it, and the client poses and draws it. Nothing here paints
//! anything.
//!
//! Frames: `x` is right, `y` is up and `-z` is forward, which is the same
//! convention the player's yaw uses (`forward_vector(0) == [0, -1]` on the
//! ground plane).

use serde::{Deserialize, Serialize};

/// A 3x3 rotation, row-major.
pub type Mat3 = [[f32; 3]; 3];

/// Where a part is and how it is turned, in the model's own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: [f32; 3],
    pub rotation: Mat3,
}

impl Frame {
    /// The frame that does nothing.
    pub fn identity() -> Self {
        Self {
            origin: [0.0; 3],
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// A point in this frame's own coordinates, in the parent's.
    pub fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        let r = &self.rotation;
        [
            self.origin[0] + r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2],
            self.origin[1] + r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2],
            self.origin[2] + r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2],
        ]
    }

    /// A direction in this frame's own coordinates, in the parent's.
    pub fn direction(&self, d: [f32; 3]) -> [f32; 3] {
        let r = &self.rotation;
        [
            r[0][0] * d[0] + r[0][1] * d[1] + r[0][2] * d[2],
            r[1][0] * d[0] + r[1][1] * d[1] + r[1][2] * d[2],
            r[2][0] * d[0] + r[2][1] * d[1] + r[2][2] * d[2],
        ]
    }

    /// This frame inside another one: the child's coordinates become the
    /// parent's.
    pub fn inside(&self, parent: &Frame) -> Frame {
        Frame {
            origin: parent.apply(self.origin),
            rotation: mul3(&parent.rotation, &self.rotation),
        }
    }
}

pub fn mul3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// A rotation of `angle` radians about a unit `axis` (Rodrigues).
pub fn rotation_axis(axis: [f32; 3], angle: f32) -> Mat3 {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-9 || angle.abs() < 1e-9 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let (x, y, z) = (axis[0] / len, axis[1] / len, axis[2] / len);
    let (s, c) = (angle.sin(), angle.cos());
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// A rotation about the vertical. The player's yaw convention: yaw `0` faces
/// `-z`, and increasing yaw turns left.
pub fn rotation_yaw(yaw: f32) -> Mat3 {
    let (s, c) = (yaw.sin(), yaw.cos());
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
}

/// One part of a model: a tapered box hanging off a pivot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    /// The part this one hangs off, or `None` for a root part. A parent must
    /// come before its child in the list.
    #[serde(default)]
    pub parent: Option<usize>,
    /// The atlas material this part shows. Resolved through the manifest,
    /// never through a tile index (D18).
    pub material: String,
    /// The pivot, in the parent's frame (relative to the parent's pivot).
    pub pivot: [f32; 3],
    /// The centre of the box, in the part's own frame after its rest pitch.
    pub offset: [f32; 3],
    /// The full extents of the box along each axis, in blocks.
    pub size: [f32; 3],
    /// The axis the taper runs along (0, 1 or 2).
    #[serde(default)]
    pub taper_axis: usize,
    /// How much smaller the far end's cross-section is. `1.0` is a plain
    /// box; `0.6` is a leg narrowing to a hoof, a neck narrowing to a poll.
    #[serde(default = "one")]
    pub taper: f32,
    /// The rest turn about the x axis, in radians. A negative pitch leans
    /// forward (toward `-z`).
    #[serde(default)]
    pub pitch: f32,
    /// The axis the gait swings this part about.
    #[serde(default = "x_axis")]
    pub swing_axis: [f32; 3],
    /// How far it swings at a full stride, in radians.
    #[serde(default)]
    pub swing: f32,
    /// Where in the gait cycle this part swings, 0..=1. Two legs half a
    /// cycle apart are the two halves of a trot.
    #[serde(default)]
    pub phase: f32,
}

fn one() -> f32 {
    1.0
}

fn x_axis() -> [f32; 3] {
    [1.0, 0.0, 0.0]
}

impl Part {
    /// The part's own rotation at this moment of the gait: the rest pitch,
    /// then the swing.
    pub fn local_rotation(&self, gait: f32, stride: f32) -> Mat3 {
        let swing = rotation_axis(
            self.swing_axis,
            self.swing * stride * (std::f32::consts::TAU * (gait + self.phase)).sin(),
        );
        mul3(&swing, &rotation_axis([1.0, 0.0, 0.0], self.pitch))
    }

    /// The part's frame inside its parent's, at this moment of the gait.
    pub fn local_frame(&self, gait: f32, stride: f32) -> Frame {
        Frame {
            origin: self.pivot,
            rotation: self.local_rotation(gait, stride),
        }
    }

    /// The eight corners of the box, in the part's own frame.
    ///
    /// The corners are ordered by `(x, y, z)` sign bits, so corner `i` has
    /// `x` negative when `i & 1 == 0`, and so on.
    pub fn corners(&self) -> [[f32; 3]; 8] {
        let half = [self.size[0] * 0.5, self.size[1] * 0.5, self.size[2] * 0.5];
        let mut out = [[0.0f32; 3]; 8];
        for (i, corner) in out.iter_mut().enumerate() {
            let sign = [
                if i & 1 == 0 { -1.0 } else { 1.0 },
                if i & 2 == 0 { -1.0 } else { 1.0 },
                if i & 4 == 0 { -1.0 } else { 1.0 },
            ];
            let mut p = [0.0f32; 3];
            for axis in 0..3 {
                p[axis] = self.offset[axis] + sign[axis] * half[axis];
            }
            // The taper: the far end of the taper axis is narrower across
            // the other two axes.
            if sign[self.taper_axis] > 0.0 && (self.taper - 1.0).abs() > 1e-6 {
                for axis in 0..3 {
                    if axis != self.taper_axis {
                        p[axis] = self.offset[axis] + sign[axis] * half[axis] * self.taper;
                    }
                }
            }
            *corner = p;
        }
        out
    }
}

/// A whole model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub name: String,
    pub parts: Vec<Part>,
}

impl Model {
    /// Every part's frame in the model's own frame, at this moment of the
    /// gait. `gait` is the position in the cycle (any real; it wraps), and
    /// `stride` is how much of the swing is being used: `0` stands still,
    /// `1` is a full stride.
    pub fn frames(&self, gait: f32, stride: f32) -> Vec<Frame> {
        let mut out: Vec<Frame> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            let local = part.local_frame(gait, stride);
            let frame = match part.parent {
                Some(parent) => local.inside(&out[parent]),
                None => local,
            };
            out.push(frame);
        }
        out
    }

    /// The model's extent in its own frame at rest: the lowest point and the
    /// highest, so a test can say the feet touch the ground and the ears do
    /// not reach the sky.
    pub fn extent(&self) -> ([f32; 3], [f32; 3]) {
        let frames = self.frames(0.0, 0.0);
        let mut low = [f32::MAX; 3];
        let mut high = [f32::MIN; 3];
        for (part, frame) in self.parts.iter().zip(&frames) {
            for corner in part.corners() {
                let p = frame.apply(corner);
                for axis in 0..3 {
                    low[axis] = low[axis].min(p[axis]);
                    high[axis] = high[axis].max(p[axis]);
                }
            }
        }
        (low, high)
    }

    /// Is the skeleton well formed? Every parent exists and comes earlier,
    /// every material is named, and every size is positive. A model that
    /// fails this is refused rather than drawn as a cloud of nonsense.
    pub fn validate(&self) -> Result<(), String> {
        if self.parts.is_empty() {
            return Err(format!("{}: the model has no parts", self.name));
        }
        for (i, part) in self.parts.iter().enumerate() {
            if part.material.is_empty() {
                return Err(format!("{}: part {} has no material", self.name, part.name));
            }
            if part.size.iter().any(|s| *s <= 0.0) {
                return Err(format!(
                    "{}: part {} has a size that is not positive: {:?}",
                    self.name, part.name, part.size
                ));
            }
            if part.taper_axis > 2 {
                return Err(format!(
                    "{}: part {} tapers along axis {}",
                    self.name, part.name, part.taper_axis
                ));
            }
            if let Some(parent) = part.parent {
                if parent >= i {
                    return Err(format!(
                        "{}: part {} hangs off {} which does not come before it",
                        self.name, part.name, parent
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(name: &str, parent: Option<usize>) -> Part {
        Part {
            name: name.to_string(),
            parent,
            material: "horse_coat".to_string(),
            pivot: [0.0; 3],
            offset: [0.0; 3],
            size: [1.0, 1.0, 1.0],
            taper_axis: 0,
            taper: 1.0,
            pitch: 0.0,
            swing_axis: [1.0, 0.0, 0.0],
            swing: 0.0,
            phase: 0.0,
        }
    }

    #[test]
    fn a_rotation_about_x_turns_up_toward_forward_for_a_negative_angle() {
        // The neck leans forward: +y goes toward -z.
        let r = rotation_axis([1.0, 0.0, 0.0], -std::f32::consts::FRAC_PI_2);
        let p = [0.0, 1.0, 0.0];
        let turned = [
            r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2],
            r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2],
            r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2],
        ];
        assert!(
            turned[2] < -0.99,
            "the neck leaned the wrong way: {turned:?}"
        );
    }

    #[test]
    fn yaw_zero_faces_forward_and_turning_left_turns_left() {
        let r = rotation_yaw(0.0);
        assert_eq!(r[0][0], 1.0);
        // Forward is -z; a quarter turn left faces -x.
        let left = rotation_yaw(std::f32::consts::FRAC_PI_2);
        let f = [0.0, 0.0, -1.0];
        let turned = [
            left[0][0] * f[0] + left[0][1] * f[1] + left[0][2] * f[2],
            left[1][0] * f[0] + left[1][1] * f[1] + left[1][2] * f[2],
            left[2][0] * f[0] + left[2][1] * f[1] + left[2][2] * f[2],
        ];
        assert!(
            turned[0] < -0.99,
            "a quarter turn left is not -x: {turned:?}"
        );
    }

    #[test]
    fn a_taper_narrows_the_far_end_and_leaves_the_near_end_alone() {
        let mut p = part("leg", None);
        p.size = [0.2, 1.0, 0.2];
        p.taper_axis = 1;
        p.taper = 0.5;
        let c = p.corners();
        // Corner 2 has +y and -x: the top, at the far end of the taper.
        assert!((c[2][0] + 0.05).abs() < 1e-6, "the top was not narrowed");
        // Corner 0 has -y: the bottom, untouched.
        assert!((c[0][0] + 0.1).abs() < 1e-6, "the bottom was narrowed");
    }

    #[test]
    fn a_child_hangs_off_its_parent_and_follows_its_pitch() {
        let mut neck = part("neck", None);
        neck.pitch = -std::f32::consts::FRAC_PI_2;
        let mut head = part("head", Some(0));
        head.pivot = [0.0, 1.0, 0.0];
        let model = Model {
            name: "test".into(),
            parts: vec![neck, head],
        };
        let frames = model.frames(0.0, 0.0);
        // The head's pivot is one unit up the neck, which leans forward.
        assert!(
            (frames[1].origin[2] + 1.0).abs() < 1e-5,
            "the head did not follow the neck: {:?}",
            frames[1].origin
        );
    }

    #[test]
    fn the_gait_swings_a_leg_and_a_still_model_does_not() {
        let mut leg = part("leg", None);
        leg.swing = 0.5;
        leg.size = [0.2, 1.0, 0.2];
        leg.offset = [0.0, -0.5, 0.0];
        let model = Model {
            name: "test".into(),
            parts: vec![leg],
        };
        let still = model.frames(0.25, 0.0);
        let moving = model.frames(0.25, 1.0);
        let foot_still = still[0].apply([0.0, -1.0, 0.0]);
        let foot_moving = moving[0].apply([0.0, -1.0, 0.0]);
        assert!((foot_still[2]).abs() < 1e-6);
        assert!(
            (foot_moving[2] - foot_still[2]).abs() > 0.2,
            "the leg did not swing: {foot_moving:?}"
        );
    }

    #[test]
    fn half_a_cycle_apart_is_the_other_half_of_the_trot() {
        let mut leg = part("leg", None);
        leg.swing = 0.5;
        leg.size = [0.2, 1.0, 0.2];
        leg.offset = [0.0, -0.5, 0.0];
        let model = Model {
            name: "test".into(),
            parts: vec![leg],
        };
        let a = model.frames(0.25, 1.0)[0].apply([0.0, -1.0, 0.0]);
        let b = model.frames(0.75, 1.0)[0].apply([0.0, -1.0, 0.0]);
        assert!(
            (a[2] + b[2]).abs() < 1e-5,
            "the two halves of the stride are not opposite: {a:?} {b:?}"
        );
    }

    #[test]
    fn a_part_that_hangs_off_nothing_later_is_refused() {
        let model = Model {
            name: "broken".into(),
            parts: vec![part("child", Some(1)), part("parent", None)],
        };
        assert!(model.validate().is_err());
    }

    #[test]
    fn a_box_with_no_size_is_refused() {
        let mut p = part("nothing", None);
        p.size = [0.0, 1.0, 1.0];
        let model = Model {
            name: "broken".into(),
            parts: vec![p],
        };
        assert!(model.validate().is_err());
    }

    #[test]
    fn a_model_with_no_parts_is_refused() {
        let model = Model {
            name: "empty".into(),
            parts: vec![],
        };
        assert!(model.validate().is_err());
    }

    #[test]
    fn a_model_round_trips_through_json() {
        let model = Model {
            name: "test".into(),
            parts: vec![part("body", None)],
        };
        let text = serde_json::to_string(&model).unwrap();
        let back: Model = serde_json::from_str(&text).unwrap();
        assert_eq!(model, back);
    }

    #[test]
    fn the_extent_is_the_box_around_every_corner() {
        let mut p = part("body", None);
        p.size = [1.0, 2.0, 3.0];
        let model = Model {
            name: "test".into(),
            parts: vec![p],
        };
        let (low, high) = model.extent();
        assert_eq!(low, [-0.5, -1.0, -1.5]);
        assert_eq!(high, [0.5, 1.0, 1.5]);
    }
}
