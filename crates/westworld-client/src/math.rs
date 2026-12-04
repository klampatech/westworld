//! The little bit of linear algebra the renderer needs.
//!
//! Column-major 4x4 matrices, the way GL wants them, so a matrix can be
//! handed to `uniformMatrix4fv` without being transposed on the way.

/// A 4x4 matrix in column-major order: `m[col * 4 + row]`.
pub type Mat4 = [f32; 16];

/// The identity matrix.
pub const IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];

/// A perspective projection with a depth range of -1..=1, which is what
/// WebGL's clip space is.
pub fn perspective(fov_y_radians: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_radians * 0.5).tan();
    let mut m = [0.0f32; 16];
    m[0] = f / aspect;
    m[5] = f;
    m[10] = (far + near) / (near - far);
    m[11] = -1.0;
    m[14] = 2.0 * far * near / (near - far);
    m
}

/// The view matrix of an eye looking along `forward` with `up` as its idea
/// of up. Right-handed: the camera looks down its own -z.
pub fn look_at(eye: [f32; 3], forward: [f32; 3], up: [f32; 3]) -> Mat4 {
    let f = normalize(forward);
    let s = normalize(cross(f, up));
    let u = cross(s, f);
    [
        s[0],
        u[0],
        -f[0],
        0.0, //
        s[1],
        u[1],
        -f[1],
        0.0, //
        s[2],
        u[2],
        -f[2],
        0.0, //
        -dot(s, eye),
        -dot(u, eye),
        dot(f, eye),
        1.0,
    ]
}

/// `a * b`, both column-major.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

/// Transform a point by a matrix, dividing by the resulting w.
pub fn project(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    let x = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12];
    let y = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13];
    let z = m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14];
    let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
    if w.abs() < 1e-9 {
        return [x, y, z];
    }
    [x / w, y / w, z / w]
}

pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len < 1e-9 {
        return [0.0, 0.0, -1.0];
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// The unit vector a yaw and a pitch look along. Yaw 0 looks toward -z and
/// increasing yaw turns left, which is the convention `westworld-sim` uses
/// for the player's body.
pub fn view_direction(yaw: f32, pitch: f32) -> [f32; 3] {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    [-sy * cp, sp, -cy * cp]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_looks_down_its_own_minus_z() {
        let m = look_at([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
        let p = project(&m, [0.0, 0.0, -5.0]);
        assert!(
            (p[2] + 5.0).abs() < 1e-5,
            "a point ahead landed at z={}",
            p[2]
        );
    }

    #[test]
    fn a_point_behind_the_camera_is_not_in_front_of_it() {
        let m = look_at([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
        let p = project(&m, [0.0, 0.0, 5.0]);
        assert!(p[2] > 0.0, "a point behind the eye landed at z={}", p[2]);
    }

    #[test]
    fn perspective_puts_the_near_plane_at_minus_one() {
        let m = perspective(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0);
        let p = project(&m, [0.0, 0.0, -0.1]);
        assert!(
            (p[2] + 1.0).abs() < 1e-4,
            "the near plane landed at {}",
            p[2]
        );
    }

    #[test]
    fn perspective_puts_the_far_plane_at_plus_one() {
        let m = perspective(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0);
        let p = project(&m, [0.0, 0.0, -100.0]);
        assert!(
            (p[2] - 1.0).abs() < 1e-3,
            "the far plane landed at {}",
            p[2]
        );
    }

    #[test]
    fn the_eye_moves_the_world_the_other_way() {
        let m = look_at([3.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
        let p = project(&m, [3.0, 0.0, -5.0]);
        assert!(p[0].abs() < 1e-5 && p[1].abs() < 1e-5);
    }

    #[test]
    fn multiplying_by_the_identity_changes_nothing() {
        let m = perspective(1.0, 1.5, 0.1, 50.0);
        assert_eq!(multiply(&IDENTITY, &m), m);
        assert_eq!(multiply(&m, &IDENTITY), m);
    }

    #[test]
    fn yaw_zero_looks_toward_minus_z() {
        let d = view_direction(0.0, 0.0);
        assert!((d[2] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_positive_yaw_turns_left() {
        // Turning left from -z means toward -x.
        let d = view_direction(std::f32::consts::FRAC_PI_2, 0.0);
        assert!(d[0] < -0.9, "a quarter turn left looks along {}", d[0]);
    }

    #[test]
    fn the_view_direction_is_a_unit_vector() {
        for yaw in [0.0, 0.7, 2.0, -1.3] {
            for pitch in [-1.2, -0.4, 0.0, 0.5, 1.2] {
                let d = view_direction(yaw, pitch);
                assert!((dot(d, d) - 1.0).abs() < 1e-5);
            }
        }
    }
}
