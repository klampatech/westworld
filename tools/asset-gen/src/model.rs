//! The character models: a horse and its rider.
//!
//! These are **generated, not sculpted** (D18, D47). A model is a tree of
//! tapered boxes with pivots (see `westworld_core::model`), which is the
//! shape D21's requirements take in a pipeline that has no Blender: it is
//! not a voxelised minifig, it is consumed by the voxel pipeline through the
//! same atlas and vertex format as the terrain, it is reproducible from
//! source by one command, and its textures come from the generated atlas.
//!
//! Frames: `x` right, `y` up, `-z` forward. One block is one metre. A horse
//! stands with its hooves on `y = 0`.

use westworld_core::model::{Model, Part};

/// How high above the saddle the rider's eyes are, in blocks. The
/// simulation's mounted eye height is written against this number, so the
/// camera sits where the rider's head is rather than inside the horse's
/// neck.
pub const RIDER_EYE: f32 = 2.36;

/// Build one part.
#[allow(clippy::too_many_arguments)]
fn part(
    name: &str,
    parent: Option<usize>,
    material: &str,
    pivot: [f32; 3],
    offset: [f32; 3],
    size: [f32; 3],
) -> Part {
    Part {
        name: name.to_string(),
        parent,
        material: material.to_string(),
        pivot,
        offset,
        size,
        taper_axis: 1,
        taper: 1.0,
        pitch: 0.0,
        swing_axis: [1.0, 0.0, 0.0],
        swing: 0.0,
        phase: 0.0,
    }
}

fn tapered(mut p: Part, axis: usize, taper: f32) -> Part {
    p.taper_axis = axis;
    p.taper = taper;
    p
}

fn pitched(mut p: Part, pitch: f32) -> Part {
    p.pitch = pitch;
    p
}

fn swinging(mut p: Part, swing: f32, phase: f32) -> Part {
    p.swing = swing;
    p.phase = phase;
    p
}

/// The horse: a barrel, a chest, a rump, a neck that leans forward, a head
/// that hangs off the neck, four legs that trot in diagonal pairs, a tail, a
/// mane, ears, a saddle and a bridle. Twenty-three parts.
// The parts are appended one at a time, each with the comment that says
// what it is and why it is that shape; folding them into a `vec![]` would
// cost every one of those comments, and the rider appends in loops as
// well. The list is built once at start-up and is not hot.
#[allow(clippy::vec_init_then_push)]
pub fn horse() -> Model {
    let coat = "horse_coat";
    let dark = "horse_dark";
    let leather = "leather";

    let mut parts = Vec::new();

    // 0 — the barrel, the root every other part hangs off.
    parts.push(part(
        "barrel",
        None,
        coat,
        [0.0, 1.10, 0.0],
        [0.0, 0.0, 0.0],
        [0.54, 0.58, 1.46],
    ));
    // 1 — the chest: deeper than the barrel, because a horse is not a tube.
    parts.push(part(
        "chest",
        Some(0),
        coat,
        [0.0, 0.02, -0.66],
        [0.0, 0.0, 0.0],
        [0.58, 0.66, 0.40],
    ));
    // 2 — the rump.
    parts.push(part(
        "rump",
        Some(0),
        coat,
        [0.0, 0.04, 0.68],
        [0.0, 0.0, 0.0],
        [0.58, 0.64, 0.42],
    ));
    // 3 — the neck. It leans forward (a negative pitch) and narrows to the
    // poll; it bobs with the gait, which is what makes a walk read as a walk.
    //
    // The lean is deliberate and it is a camera decision as much as an
    // anatomical one: the rider's eyes are at 2.36 blocks and a neck carried
    // upright puts the ears at 2.32, which is the crosshair. A horse that
    // carries its head lower and further forward — which is what a horse
    // moving out does — leaves the rider looking over the poll instead of
    // into it.
    parts.push(swinging(
        tapered(
            pitched(
                part(
                    "neck",
                    Some(0),
                    coat,
                    [0.0, 0.26, -0.76],
                    [0.0, 0.33, 0.0],
                    [0.30, 0.66, 0.40],
                ),
                -0.92,
            ),
            1,
            0.72,
        ),
        0.09,
        0.0,
    ));
    // 4 — the head, hanging off the top of the neck and pointing forward and
    // a little down. The taper narrows it to the muzzle.
    parts.push(tapered(
        pitched(
            part(
                "head",
                Some(3),
                coat,
                [0.0, 0.66, 0.0],
                [0.0, 0.0, -0.20],
                [0.26, 0.30, 0.50],
            ),
            0.62,
        ),
        2,
        0.62,
    ));
    // 5, 6 — the ears.
    for (name, x) in [("ear_left", 0.08), ("ear_right", -0.08)] {
        parts.push(pitched(
            part(
                name,
                Some(4),
                dark,
                [x, 0.14, 0.14],
                [0.0, 0.08, 0.0],
                [0.06, 0.18, 0.06],
            ),
            -0.2,
        ));
    }
    // 7 — the mane, along the crest of the neck.
    parts.push(part(
        "mane",
        Some(3),
        dark,
        [0.0, 0.0, 0.0],
        [0.0, 0.36, 0.20],
        [0.07, 0.72, 0.10],
    ));
    // 8 — the tail: hangs from the back of the rump, and sways.
    parts.push(swinging(
        tapered(
            pitched(
                part(
                    "tail",
                    Some(2),
                    dark,
                    [0.0, 0.20, 0.22],
                    [0.0, -0.26, 0.06],
                    [0.12, 0.60, 0.12],
                ),
                -0.35,
            ),
            1,
            0.5,
        ),
        0.10,
        0.5,
    ));

    // 9..=12 — the legs. A trot moves diagonal pairs together: front-left
    // with hind-right, then front-right with hind-left.
    let legs = [
        ("leg_front_left", 0usize, [0.19, -0.24, -0.62], 0.0),
        ("leg_front_right", 0, [-0.19, -0.24, -0.62], 0.5),
        ("leg_hind_left", 2, [0.19, -0.28, 0.05], 0.5),
        ("leg_hind_right", 2, [-0.19, -0.28, 0.05], 0.0),
    ];
    for (name, parent, pivot, phase) in legs {
        parts.push(swinging(
            tapered(
                part(
                    name,
                    Some(parent),
                    coat,
                    pivot,
                    [0.0, -0.34, 0.0],
                    [0.17, 0.74, 0.19],
                ),
                1,
                0.78,
            ),
            0.55,
            phase,
        ));
    }
    // 13..=16 — the hooves, at the foot of each leg.
    for (i, (name, _, _, _)) in legs.iter().enumerate() {
        parts.push(part(
            &format!("hoof_{}", name.trim_start_matches("leg_")),
            Some(9 + i),
            dark,
            [0.0, -0.74, 0.0],
            [0.0, -0.06, 0.0],
            [0.18, 0.12, 0.20],
        ));
    }

    // 17 — the saddle. The rider sits on this part, and the client finds it
    // by name.
    parts.push(part(
        "saddle",
        Some(0),
        leather,
        [0.0, 0.29, 0.02],
        [0.0, 0.03, 0.0],
        [0.60, 0.08, 0.62],
    ));
    // 18 — the horn.
    parts.push(part(
        "horn",
        Some(17),
        leather,
        [0.0, 0.04, -0.26],
        [0.0, 0.07, 0.0],
        [0.08, 0.16, 0.08],
    ));
    // 19 — the girth, round the barrel under the saddle.
    parts.push(part(
        "girth",
        Some(0),
        leather,
        [0.0, 0.0, 0.0],
        [0.0, -0.02, 0.02],
        [0.57, 0.60, 0.09],
    ));
    // 20 — the bridle, across the head.
    parts.push(part(
        "bridle",
        Some(4),
        leather,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -0.30],
        [0.28, 0.06, 0.06],
    ));
    // 21 — the reins, from the bridle back to the saddle horn. One thin box,
    // because a rein is a line and a box is the only line this pipeline has.
    parts.push(pitched(
        part(
            "reins",
            Some(0),
            leather,
            [0.0, 0.34, -0.30],
            [0.0, 0.0, -0.42],
            [0.30, 0.03, 0.84],
        ),
        0.42,
    ));

    Model {
        name: "horse".to_string(),
        parts,
    }
}

/// The rider: a seated figure, authored to sit on the horse's saddle. Its
/// root is the seat, so the client puts it where the saddle is.
///
/// **The proportions are the cast's** (D85, built out by D90 for the
/// standing figures and by D91 for this one): the head is C's head — the
/// same box the townsman wears, 0.23 across and **0.27 tall** — the
/// shoulders are pulled in to C's span (about **0.49** across the outer
/// edges, where the old seated figure's were 0.59), and every limb is a
/// **wedge — thick at the shoulder or hip, thin at the elbow or knee** —
/// with the townsman's own tapers (thigh 1.32, shin 1.36, upper arm 1.16,
/// forearm 1.25, torso 1.21, pelvis 1.125). He is the same man the
/// townsman is, seated instead of standing: the clothes are his riding
/// clothes (a light shirt, dark trousers, a brown leather hat), and the
/// test `the_rider_wears_the_cast_treatment` measures the head, the span
/// and the wedges so the treatment cannot drift back.
///
/// The one dimension the camera pins is the **seat stack**: the pelvis and
/// torso together must carry the head to `RIDER_EYE`, because the
/// simulation's mounted eye height is written against this model
/// (`the_rider_sits_where_the_simulation_puts_the_camera`). The stack is
/// pelvis 0.22 + torso 0.52 + half a head = the head's centre 0.875 above
/// the seat, and the saddle top sits 1.46 above the ground, so the eyes
/// land at **2.335** against the constant's 2.36 — inside the test's 0.15
/// with room to spare. The torso is the one part that is not the
/// townsman's 0.37: a seated figure's stack has to reach the camera, and
/// the old rider reached it the same way. What the treatment changed is
/// everything the eye can see — the head's size, the span, the facets.
// The parts are appended one at a time, each with the comment that says
// what it is and why it is that shape; folding them into a `vec![]` would
// cost every one of those comments, and the rider appends in loops as
// well. The list is built once at start-up and is not hot.
#[allow(clippy::vec_init_then_push)]
pub fn rider() -> Model {
    let shirt = "cloth_light";
    let trousers = "cloth_dark";
    let skin = "skin";
    let leather = "leather";

    let mut parts = Vec::new();
    // 0 — the hips, on the seat: the root. C's pelvis wedge the way the
    // townsman's is — narrower at the crotch (0.24) than at the waist
    // (0.27), the taper running the same way as the limbs' — a shade
    // thicker than the standing figure's because it is pressed against the
    // saddle. The old hips were 0.34 across and uniform; the treatment
    // pulls them in and facets them.
    parts.push(tapered(
        part(
            "hips",
            None,
            trousers,
            [0.0, 0.0, 0.0],
            [0.0, 0.11, 0.0],
            [0.24, 0.22, 0.20],
        ),
        1,
        1.125,
    ));
    // 1 — the torso, in the shirt. It bobs a little with the horse, and it
    // is C's chest: narrow at the waist (0.28), broad at the shoulders
    // (0.34 under the taper), squashed front-to-back (0.21), so the shirt
    // reads as a chest and not as a crate. The old torso was 0.38 across
    // and uniform.
    parts.push(swinging(
        tapered(
            part(
                "torso",
                Some(0),
                shirt,
                [0.0, 0.22, 0.0],
                [0.0, 0.26, 0.0],
                [0.28, 0.52, 0.21],
            ),
            1,
            1.21,
        ),
        0.04,
        0.0,
    ));
    // 2 — the head: C's head, the same box the townsman wears. The old
    // rider's head was 0.22 × 0.26 × 0.22 — a shade small and a shade
    // square; this one is the treatment's, 0.27 tall.
    parts.push(part(
        "head",
        Some(1),
        skin,
        [0.0, 0.52, 0.0],
        [0.0, 0.135, 0.0],
        [0.23, 0.27, 0.25],
    ));
    // 3, 4 — a hat: a brim and a creased crown, the townsman's own grammar
    // (brim 0.42, crown narrowing to the top under a 0.78 taper) in brown
    // leather instead of his black — the rider's hat, and the cheapest way
    // to tell two people apart at forty blocks. A western without hats is
    // a costume party.
    parts.push(part(
        "hat_brim",
        Some(2),
        leather,
        [0.0, 0.27, 0.0],
        [0.0, 0.015, 0.0],
        [0.42, 0.03, 0.42],
    ));
    parts.push(tapered(
        part(
            "hat_crown",
            Some(3),
            leather,
            [0.0, 0.0, 0.0],
            [0.0, 0.075, 0.0],
            [0.236, 0.15, 0.236],
        ),
        1,
        0.78,
    ));

    // The legs: a thigh reaching forward and down along the horse's side, a
    // shin hanging back to vertical, and a boot. Each limb is C's wedge
    // with the townsman's numbers: the thigh is 0.18 across at the hip and
    // 0.136 at the knee (taper 1.32), the shin 0.136 at the knee and 0.10
    // at the ankle (taper 1.36). The taper runs along the part's own y
    // axis, so the pitch carries the wedge with it: the thick end stays at
    // the hip and the knee however far the thigh reaches forward.
    for (side, x) in [("left", 0.13), ("right", -0.13)] {
        let thigh = parts.len();
        parts.push(pitched(
            tapered(
                part(
                    &format!("thigh_{side}"),
                    Some(0),
                    trousers,
                    [x, 0.10, 0.02],
                    [0.0, -0.22, 0.0],
                    [0.136, 0.44, 0.15],
                ),
                1,
                1.32,
            ),
            1.20,
        ));
        let shin = parts.len();
        parts.push(pitched(
            tapered(
                part(
                    &format!("shin_{side}"),
                    Some(thigh),
                    trousers,
                    [0.0, -0.44, 0.0],
                    [0.0, -0.24, 0.0],
                    [0.10, 0.48, 0.11],
                ),
                1,
                1.36,
            ),
            -1.20,
        ));
        parts.push(part(
            &format!("boot_{side}"),
            Some(shin),
            leather,
            [0.0, -0.48, 0.0],
            [0.0, -0.06, -0.05],
            [0.15, 0.12, 0.28],
        ));
    }

    // The arms: reaching forward and down to the reins. The shoulders are
    // pulled in to C's span — ±0.19, where the old rider's were ±0.24 —
    // and the arms are wedges with the townsman's numbers: the upper arm
    // 0.116 at the shoulder to 0.10 at the elbow (taper 1.16), the forearm
    // 0.10 at the elbow to 0.08 at the wrist (taper 1.25).
    for (side, x) in [("left", 0.19), ("right", -0.19)] {
        let upper = parts.len();
        parts.push(pitched(
            tapered(
                part(
                    &format!("upper_arm_{side}"),
                    Some(1),
                    shirt,
                    [x, 0.50, 0.0],
                    [0.0, -0.15, 0.0],
                    [0.10, 0.30, 0.10],
                ),
                1,
                1.16,
            ),
            0.85,
        ));
        parts.push(pitched(
            tapered(
                part(
                    &format!("forearm_{side}"),
                    Some(upper),
                    skin,
                    [0.0, -0.30, 0.0],
                    [0.0, -0.14, 0.0],
                    [0.08, 0.28, 0.08],
                ),
                1,
                1.25,
            ),
            0.55,
        ));
    }

    Model {
        name: "rider".to_string(),
        parts,
    }
}

/// The townsman: a standing figure, authored to stand on the ground with its
/// boots on `y = 0`, which is what the server publishes for it (the feet).
///
/// It is deliberately **not** the rider. The rider is a seated figure in a
/// light shirt and dark trousers; this one wears the town's other clothes —
/// a dark coat, light trousers, a black hat and a neckerchief — so that a
/// person looking at the street can tell the two apart at a glance rather
/// than by counting hats. A western town with one man in it and two identical
/// men is a town with a costume problem.
///
/// **The proportions are the cast's** (D85, built out by D90): head/height
/// **0.138** (1:7.2), shoulders about **0.49** across, and every limb a
/// **wedge — thick at the shoulder or hip, thin at the elbow or knee** —
/// which is what C's render reads as facets where a minifig's uniform boxes
/// do not. The numbers are lifted from the C candidate in
/// `tools/props/character-prototype.py` (head 0.27 on a 1.956 figure, thigh
/// 0.09 at the hip to 0.068 at the knee, shin 0.068 at the knee to 0.05 at
/// the ankle, upper arm 0.058 at the shoulder to 0.05 at the elbow, forearm
/// 0.05 at the elbow to 0.04 at the wrist) and carried into the box channel
/// the client draws: a `taper` above 1.0 widens the part's far (+y) end,
/// which for a hanging limb is the shoulder or the hip, so the wedge
/// thickens exactly where C's cones do. The skeleton, the clothes and the
/// gait rig are the old one's: 19 parts, the legs half a cycle apart, each
/// arm against the leg on its own side. The test
/// `the_townsman_wears_the_cast_treatment` measures the ratio and the
/// facets, so the treatment cannot drift back by accident.
// The parts are appended one at a time, each with the comment that says what
// it is and why it is that shape; folding them into a `vec![]` would
// cost every one of those comments, and the legs and arms append in loops as
// well. The list is built once at start-up and is not hot.
#[allow(clippy::vec_init_then_push)]
pub fn townsman() -> Model {
    let coat = "cloth_dark";
    let trousers = "cloth_light";
    let skin = "skin";
    let leather = "leather";
    let hat = "horse_dark";
    let neckerchief = "horse_coat";

    let mut parts = Vec::new();

    // 0 — the hips, the root. A standing figure's root is its hips; the legs
    // hang from here and the boots reach the ground. The pelvis is a wedge
    // the way C's is: narrower at the crotch (0.24) than at the waist
    // (0.27), so the taper runs the same way as the limbs' — the far (+y,
    // waist) end the wider one.
    parts.push(tapered(
        part(
            "hips",
            None,
            trousers,
            [0.0, 0.98, 0.0],
            [0.0, 0.09, 0.0],
            [0.24, 0.18, 0.19],
        ),
        1,
        1.125,
    ));
    // 1 — the torso, in the coat. It bobs a little with the walk, and it is
    // C's chest: narrow at the waist (0.28), broad at the shoulders (0.34),
    // squashed front-to-back (about 0.75 of the width), so the coat reads as
    // a chest and not as a crate.
    parts.push(swinging(
        tapered(
            part(
                "torso",
                Some(0),
                coat,
                [0.0, 0.18, 0.0],
                [0.0, 0.185, 0.0],
                [0.28, 0.37, 0.20],
            ),
            1,
            1.21,
        ),
        0.03,
        0.0,
    ));
    // 2 — the head. C's head is 0.27 on a 1.956 figure — the 0.138 ratio
    // that is the whole point of the treatment: big enough to read at forty
    // blocks, nowhere near a minifig's 0.25.
    parts.push(part(
        "head",
        Some(1),
        skin,
        [0.0, 0.37, 0.0],
        [0.0, 0.135, 0.0],
        [0.23, 0.27, 0.25],
    ));
    // 3, 4 — a black hat: a brim and a creased crown. The rider's hat is
    // brown leather; this one is black, which is the cheapest way to tell
    // two people apart at forty blocks. The crown narrows to the top exactly
    // as C's does (0.236 at the band to 0.184 at the crown's top).
    parts.push(part(
        "hat_brim",
        Some(2),
        hat,
        [0.0, 0.27, 0.0],
        [0.0, 0.015, 0.0],
        [0.42, 0.03, 0.42],
    ));
    parts.push(tapered(
        part(
            "hat_crown",
            Some(3),
            hat,
            [0.0, 0.0, 0.0],
            [0.0, 0.075, 0.0],
            [0.236, 0.15, 0.236],
        ),
        1,
        0.78,
    ));
    // 5 — the neckerchief, at the collar. It is the one warm colour on the
    // figure and it sits where a neckerchief sits.
    parts.push(part(
        "neckerchief",
        Some(1),
        neckerchief,
        [0.0, 0.33, 0.0],
        [0.0, 0.0, -0.01],
        [0.27, 0.07, 0.28],
    ));
    // 6 — a gun belt. A western town without one is a village. It sits at
    // C's waist height and is a shade wider than the pelvis over it, so the
    // belt reads as a belt and not as a stripe on the hips.
    parts.push(part(
        "belt",
        Some(0),
        leather,
        [0.0, 0.07, 0.0],
        [0.0, 0.0, 0.0],
        [0.29, 0.06, 0.22],
    ));

    // The legs. A walk moves the two legs half a cycle apart, which is what
    // makes it a walk and not a march. Each limb is C's wedge: the thigh is
    // 0.18 across at the hip and 0.136 at the knee (C's 0.09 to 0.068), the
    // shin 0.136 at the knee and 0.10 at the ankle (C's 0.068 to 0.05), so
    // the leg narrows down the way a leg does and not like a pipe.
    for (side, x, phase) in [("left", 0.095, 0.0), ("right", -0.095, 0.5)] {
        let thigh = parts.len();
        parts.push(swinging(
            tapered(
                part(
                    &format!("thigh_{side}"),
                    Some(0),
                    trousers,
                    [x, 0.06, 0.0],
                    [0.0, -0.22, 0.0],
                    [0.136, 0.44, 0.15],
                ),
                1,
                1.32,
            ),
            0.50,
            phase,
        ));
        let shin = parts.len();
        parts.push(swinging(
            tapered(
                part(
                    &format!("shin_{side}"),
                    Some(thigh),
                    trousers,
                    [0.0, -0.44, 0.0],
                    [0.0, -0.24, 0.0],
                    [0.10, 0.48, 0.11],
                ),
                1,
                1.36,
            ),
            0.22,
            phase,
        ));
        parts.push(part(
            &format!("boot_{side}"),
            Some(shin),
            leather,
            [0.0, -0.48, 0.0],
            [0.0, -0.06, -0.05],
            [0.15, 0.12, 0.28],
        ));
    }

    // The arms. Each swings **against** the leg on its own side — the left
    // arm with the right leg — which is the difference between a person
    // walking and a toy soldier. The shoulders are pulled in to C's span
    // (about 0.49 across the outer edges) and the arms are wedges too: the
    // upper arm 0.116 at the shoulder to 0.10 at the elbow (C's 0.058 to
    // 0.05), the forearm 0.10 at the elbow to 0.08 at the wrist (C's 0.05
    // to 0.04).
    for (side, x, phase) in [("left", 0.19, 0.5), ("right", -0.19, 0.0)] {
        let upper = parts.len();
        parts.push(swinging(
            tapered(
                part(
                    &format!("upper_arm_{side}"),
                    Some(1),
                    coat,
                    [x, 0.36, 0.0],
                    [0.0, -0.15, 0.0],
                    [0.10, 0.30, 0.10],
                ),
                1,
                1.16,
            ),
            0.40,
            phase,
        ));
        let forearm = parts.len();
        parts.push(swinging(
            tapered(
                part(
                    &format!("forearm_{side}"),
                    Some(upper),
                    coat,
                    [0.0, -0.30, 0.0],
                    [0.0, -0.14, 0.0],
                    [0.08, 0.28, 0.08],
                ),
                1,
                1.25,
            ),
            0.20,
            phase,
        ));
        parts.push(part(
            &format!("hand_{side}"),
            Some(forearm),
            skin,
            [0.0, -0.28, 0.0],
            [0.0, -0.05, 0.0],
            [0.09, 0.10, 0.10],
        ));
    }

    Model {
        name: "townsman".to_string(),
        parts,
    }
}

/// The animal: the first thing to hunt. A four-footed body — a barrel, a
/// neck that leans forward, a head, two pricked ears, a tail, and four legs
/// that trot in diagonal pairs exactly as the horse's do — at a third of the
/// horse's scale. It is **not** the horse shrunk: the proportions are the
/// animal's own (a longer body than legs, ears that are tall where a horse's
/// are small), and the test below says so by measuring both.
///
/// The materials are the atlas's own browns and tawny: `horse_coat` for the
/// body, `horse_dark` for the legs and ears, `skin` for the muzzle. No new
/// material is invented for it, because the art direction's rule is that the
/// atlas is the palette, and an animal in the palette is an animal in the
/// world.
#[allow(clippy::vec_init_then_push)]
pub fn animal() -> Model {
    let coat = "horse_coat";
    let dark = "horse_dark";
    let muzzle = "skin";

    let mut parts = Vec::new();

    // 0 — the barrel: the root. An animal's root is its body, low to the
    // ground, longer than it is tall.
    parts.push(part(
        "barrel",
        None,
        coat,
        [0.0, 0.42, 0.0],
        [0.0, 0.0, 0.0],
        [0.30, 0.26, 0.52],
    ));
    // 1 — the chest, at the front of the barrel.
    parts.push(part(
        "chest",
        Some(0),
        coat,
        [0.0, 0.0, 0.22],
        [0.0, 0.02, 0.0],
        [0.26, 0.24, 0.16],
    ));
    // 2 — the neck, leaning forward and up.
    parts.push(pitched(
        part(
            "neck",
            Some(1),
            coat,
            [0.0, 0.10, 0.06],
            [0.0, 0.10, 0.02],
            [0.14, 0.22, 0.14],
        ),
        -0.5,
    ));
    // 3 — the head, off the end of the neck.
    parts.push(part(
        "head",
        Some(2),
        coat,
        [0.0, 0.20, 0.02],
        [0.0, 0.02, 0.04],
        [0.14, 0.14, 0.20],
    ));
    // 4 — the muzzle: the one pale part, where the nose is.
    parts.push(part(
        "muzzle",
        Some(3),
        muzzle,
        [0.0, 0.0, 0.10],
        [0.0, -0.02, 0.0],
        [0.08, 0.08, 0.06],
    ));
    // 5, 6 — the ears: tall and pricked, the easiest way to tell an animal
    // from a horse at forty blocks.
    for (side, x) in [("left", 0.05), ("right", -0.05)] {
        parts.push(parted_ear(side, x));
    }
    // 7 — the tail: short, at the back of the barrel.
    parts.push(pitched(
        part(
            "tail",
            Some(0),
            dark,
            [0.0, 0.06, -0.26],
            [0.0, 0.02, -0.03],
            [0.06, 0.06, 0.14],
        ),
        0.6,
    ));
    // The legs. Four of them, trotting in diagonal pairs exactly as the
    // horse's do — the gait is distance over stride (D47), so the phase is
    // the same numbers the horse's legs use.
    for (side, x, z, phase) in [
        ("front_left", 0.10, 0.18, 0.0),
        ("front_right", -0.10, 0.18, 0.5),
        ("rear_left", 0.10, -0.18, 0.5),
        ("rear_right", -0.10, -0.18, 0.0),
    ] {
        let thigh = parts.len();
        parts.push(swinging(
            part(
                &format!("thigh_{side}"),
                Some(0),
                dark,
                [x, -0.10, z],
                [0.0, -0.10, 0.0],
                [0.09, 0.20, 0.09],
            ),
            0.30,
            phase,
        ));
        let shin = parts.len();
        parts.push(swinging(
            part(
                &format!("shin_{side}"),
                Some(thigh),
                dark,
                [0.0, -0.20, 0.0],
                [0.0, -0.09, 0.0],
                [0.07, 0.18, 0.07],
            ),
            0.25,
            phase,
        ));
        parts.push(part(
            &format!("hoof_{side}"),
            Some(shin),
            dark,
            [0.0, -0.18, 0.0],
            [0.0, 0.01, -0.02],
            [0.08, 0.05, 0.11],
        ));
    }

    Model {
        name: "animal".to_string(),
        parts,
    }
}

/// One ear: a tall tapered box, pricked upward. Built here rather than
/// inline because the two ears differ only in which side they are on.
fn parted_ear(side: &str, x: f32) -> Part {
    let ear = part(
        &format!("ear_{side}"),
        Some(3),
        "horse_dark",
        [x, 0.12, 0.0],
        [0.0, 0.05, 0.0],
        [0.04, 0.12, 0.03],
    );
    tapered(ear, 1, 0.4)
}

/// The height of the horse's saddle top above the ground, which is where the
/// rider's root goes.
pub fn seat_height(horse: &Model) -> f32 {
    let index = horse
        .parts
        .iter()
        .position(|p| p.name == "saddle")
        .expect("the horse has a saddle");
    let frames = horse.frames(0.0, 0.0);
    let saddle = &horse.parts[index];
    frames[index].apply([
        saddle.offset[0],
        saddle.offset[1] + saddle.size[1] * 0.5,
        saddle.offset[2],
    ])[1]
}

/// The player: a standing figure in **the rider's clothes**.
///
/// A second browser tab has to be able to draw the first one's body, and
/// what it draws must not be mistaken for the townsman. The rider is the
/// player's own body — a light shirt, dark trousers, a brown leather hat —
/// but the rider model is a *seated* figure whose root is the saddle, and
/// the server publishes a player's **feet**. So the standing skeleton is the
/// townsman's and the clothes are the rider's: the same man who rides the
/// horse is the man who walks the street.
///
/// It is derived rather than authored twice on purpose: a second copy of the
/// skeleton is a second thing to keep in step, and this one cannot drift
/// from the townsman's proportions because it *is* the townsman's.
pub fn player() -> Model {
    let mut model = townsman();
    model.name = "player".to_string();
    for p in &mut model.parts {
        p.material = match p.material.as_str() {
            // The dark coat becomes the rider's light shirt...
            "cloth_dark" => "cloth_light".to_string(),
            // ...the light trousers go dark...
            "cloth_light" => "cloth_dark".to_string(),
            // ...and the black hat becomes the rider's brown leather one.
            "horse_dark" => "leather".to_string(),
            other => other.to_string(),
        };
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::materials::MATERIALS;

    fn known(material: &str) -> bool {
        MATERIALS.iter().any(|m| m.name == material)
    }

    #[test]
    fn the_horse_is_a_well_formed_skeleton() {
        horse().validate().expect("the horse is well formed");
    }

    #[test]
    fn the_rider_is_a_well_formed_skeleton() {
        rider().validate().expect("the rider is well formed");
    }

    #[test]
    fn every_part_shows_a_material_the_atlas_has() {
        for model in [horse(), rider(), townsman(), player(), animal()] {
            for p in &model.parts {
                assert!(known(&p.material), "{} is not in the atlas", p.material);
            }
        }
    }

    #[test]
    fn the_animal_is_a_well_formed_skeleton() {
        animal().validate().expect("the animal is well formed");
    }

    #[test]
    fn the_animal_is_quadruped_and_smaller_than_a_horse() {
        let animal = animal();
        let horse = horse();
        // Four legs, in diagonal pairs: the gait is the horse's gait.
        for pair in [
            ("thigh_front_left", "thigh_rear_right"),
            ("thigh_front_right", "thigh_rear_left"),
        ] {
            let a = animal
                .parts
                .iter()
                .find(|p| p.name == pair.0)
                .unwrap_or_else(|| panic!("no {}", pair.0));
            let b = animal
                .parts
                .iter()
                .find(|p| p.name == pair.1)
                .unwrap_or_else(|| panic!("no {}", pair.1));
            assert_eq!(
                a.phase, b.phase,
                "{} and {} do not trot together",
                pair.0, pair.1
            );
        }
        // And it is an animal, not a small horse: lower, longer in the body,
        // with ears tall enough to read at forty blocks.
        let (al, ah) = animal.extent();
        let (hl, hh) = horse.extent();
        assert!(
            ah[1] - al[1] < hh[1] - hl[1],
            "the animal is as tall as the horse"
        );
        let ears: Vec<_> = animal
            .parts
            .iter()
            .filter(|p| p.name.starts_with("ear_"))
            .collect();
        assert_eq!(ears.len(), 2);
        for ear in ears {
            assert!(
                ear.size[1] > ear.size[0] * 2.0,
                "the {} ear is not pricked: {:?}",
                ear.name,
                ear.size
            );
        }
    }

    #[test]
    fn the_townsman_is_a_well_formed_skeleton() {
        townsman().validate().expect("the townsman is well formed");
    }

    #[test]
    fn the_townsman_stands_on_the_ground() {
        let (low, _) = townsman().extent();
        assert!(
            low[1].abs() < 0.02,
            "the boots are {} above the ground",
            low[1]
        );
    }

    #[test]
    fn the_townsman_is_person_sized() {
        // The server publishes a person's feet and the simulation's body is
        // `PLAYER_HEIGHT` tall, so a figure that is a head taller than that
        // would stand inside its own hat.
        let (low, high) = townsman().extent();
        let height = high[1] - low[1];
        assert!(
            height > 1.7 && height < 2.1,
            "the townsman is {height} blocks tall with his hat on"
        );
    }

    #[test]
    fn the_townsman_wears_the_cast_treatment() {
        // D85 settled the cast's treatment and D90 built the standing
        // figures out of it. The numbers are measured here, because a
        // treatment that is only written down is a treatment that drifts
        // back to a minifig by the next edit.
        let model = townsman();
        let (low, high) = model.extent();
        let height = high[1] - low[1];
        let head = model
            .parts
            .iter()
            .find(|p| p.name == "head")
            .expect("the townsman has a head");
        let ratio = head.size[1] / height;
        assert!(
            (ratio - 0.138).abs() < 0.005,
            "the head is {ratio:.3} of the height; the cast treatment is 0.138 (1:7.2)"
        );
        // The shoulders are pulled in to the treatment's span: C's figure is
        // about 0.49 across the outer edges of the shoulders, where the old
        // box figure was 0.64 — wide-shouldered and small-headed, which is
        // the minifig read turned inside out.
        let frames = model.frames(0.0, 0.0);
        let mut max_x = f32::MIN;
        let mut min_x = f32::MAX;
        for (part, frame) in model.parts.iter().zip(&frames) {
            if !part.name.starts_with("upper_arm_") {
                continue;
            }
            for corner in part.corners() {
                let p = frame.apply(corner);
                max_x = max_x.max(p[0]);
                min_x = min_x.min(p[0]);
            }
        }
        let span = max_x - min_x;
        assert!(
            (span - 0.49).abs() < 0.06,
            "the shoulders are {span:.3} across; the cast treatment is about 0.49"
        );
        // Faceted: every limb is a wedge — thick at the shoulder or hip, thin
        // at the elbow or knee — which is C's read. A taper above 1.0 widens
        // the part's far (+y) end; for a hanging limb that end is the
        // shoulder or the hip, so the limb must taper *up*, not down.
        for name in ["thigh_left", "shin_left", "upper_arm_left", "forearm_left"] {
            let part = model
                .parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"));
            assert!(
                part.taper > 1.0 && part.taper_axis == 1,
                "{name} is not a wedge thick at the top: taper {} on axis {}",
                part.taper,
                part.taper_axis
            );
        }
        // And the player is the same man: the derived model carries the same
        // proportions, because it is built from this skeleton.
        let player = player();
        let (pl, ph) = player.extent();
        let phead = player
            .parts
            .iter()
            .find(|p| p.name == "head")
            .expect("the player has a head");
        let pratio = phead.size[1] / (ph[1] - pl[1]);
        assert!(
            (pratio - 0.138).abs() < 0.005,
            "the player's head is {pratio:.3} of the height"
        );
    }

    #[test]
    fn the_townsman_walks_and_does_not_march() {
        let model = townsman();
        let phase = |name: &str| {
            model
                .parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"))
                .phase
        };
        // The legs are half a cycle apart...
        assert!(
            ((phase("thigh_left") - phase("thigh_right")).abs() - 0.5).abs() < 1e-6,
            "the two legs are not half a cycle apart"
        );
        // ...and each arm swings against the leg on its own side.
        assert_eq!(phase("upper_arm_left"), phase("thigh_right"));
        assert_eq!(phase("upper_arm_right"), phase("thigh_left"));
    }

    #[test]
    fn a_standing_townsman_does_not_move_and_a_walking_one_does() {
        let model = townsman();
        let index = model
            .parts
            .iter()
            .position(|p| p.name == "thigh_left")
            .unwrap();
        let still = model.frames(0.25, 0.0)[index].apply([0.0, -0.44, 0.0]);
        let walking = model.frames(0.25, 1.0)[index].apply([0.0, -0.44, 0.0]);
        assert!(
            (still[2] - walking[2]).abs() > 0.2,
            "the leg does not swing: {still:?} against {walking:?}"
        );
    }

    #[test]
    fn the_townsman_is_not_the_rider() {
        // Two identical figures in one street is a costume problem, not a
        // town. The clothes differ, and so does the shape: one stands, one
        // sits.
        let townsman = townsman();
        let rider = rider();
        fn materials(m: &Model) -> Vec<&str> {
            let mut out: Vec<&str> = m.parts.iter().map(|p| p.material.as_str()).collect();
            out.sort_unstable();
            out.dedup();
            out
        }
        assert_ne!(
            materials(&townsman),
            materials(&rider),
            "the townsman wears the rider's clothes"
        );
        assert!(
            townsman.parts.iter().any(|p| p.name == "hat_crown"),
            "a western town without a hat"
        );
    }

    #[test]
    fn the_player_is_a_well_formed_skeleton() {
        player().validate().expect("the player is well formed");
    }

    #[test]
    fn the_player_stands_on_the_ground() {
        let (low, _) = player().extent();
        assert!(
            low[1].abs() < 0.02,
            "the boots are {} above the ground",
            low[1]
        );
    }

    #[test]
    fn the_player_is_person_sized() {
        let (low, high) = player().extent();
        let height = high[1] - low[1];
        assert!(
            height > 1.7 && height < 2.1,
            "the player is {height} blocks tall with his hat on"
        );
    }

    #[test]
    fn the_player_is_not_the_townsman() {
        // Two figures in one street that differ only by a hat nobody can see
        // at forty blocks is a costume problem (the townsman's own test says
        // so). The player's clothes are the rider's — every material the
        // rider wears, the standing player wears too — plus the neckerchief
        // the townsman's skeleton carries; and they are not the townsman's.
        fn materials(m: &Model) -> Vec<&str> {
            let mut out: Vec<&str> = m.parts.iter().map(|p| p.material.as_str()).collect();
            out.sort_unstable();
            out.dedup();
            out
        }
        let player = player();
        let townsman = townsman();
        let rider = rider();
        assert_ne!(
            materials(&player),
            materials(&townsman),
            "the player and the townsman wear the same clothes"
        );
        for material in materials(&rider) {
            assert!(
                materials(&player).contains(&material),
                "the player is missing the rider's {material}"
            );
        }
    }

    #[test]
    fn the_player_walks() {
        // The player model is drawn from the same gait as the townsman's, so
        // a player who is not going anywhere is not marching on the spot.
        let model = player();
        let index = model
            .parts
            .iter()
            .position(|p| p.name == "thigh_left")
            .unwrap();
        let still = model.frames(0.25, 0.0)[index].apply([0.0, -0.44, 0.0]);
        let walking = model.frames(0.25, 1.0)[index].apply([0.0, -0.44, 0.0]);
        assert!(
            (still[2] - walking[2]).abs() > 0.2,
            "the leg does not swing: {still:?} against {walking:?}"
        );
    }

    #[test]
    fn the_horse_stands_on_the_ground() {
        let (low, _) = horse().extent();
        assert!(
            low[1].abs() < 0.02,
            "the hooves are {} above the ground",
            low[1]
        );
    }

    #[test]
    fn the_horse_is_horse_sized() {
        let (low, high) = horse().extent();
        // Withers about 1.4 blocks, the ears a little over two. A horse that
        // is two blocks tall is a horse; three is a giraffe.
        assert!(
            high[1] > 1.9 && high[1] < 2.4,
            "the horse is {} blocks tall",
            high[1]
        );
        assert!(
            high[2] - low[2] > 2.4 && high[2] - low[2] < 3.0,
            "the horse is {} blocks long",
            high[2] - low[2]
        );
    }

    #[test]
    fn the_legs_trot_in_diagonal_pairs() {
        let model = horse();
        let phase = |name: &str| {
            model
                .parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"))
                .phase
        };
        assert_eq!(phase("leg_front_left"), phase("leg_hind_right"));
        assert_eq!(phase("leg_front_right"), phase("leg_hind_left"));
        assert!(
            ((phase("leg_front_left") - phase("leg_front_right")).abs() - 0.5).abs() < 1e-6,
            "the two pairs are not half a cycle apart"
        );
    }

    #[test]
    fn the_rider_wears_the_cast_treatment() {
        // D91: the cast's second unit. The rider is the same man as the
        // townsman — the same head, the same shoulder span, the same limb
        // wedges — seated instead of standing. The treatment's head/height
        // *ratio* is a property of the standing figure and is pinned by
        // `the_townsman_wears_the_cast_treatment`; a seated figure's extent
        // is not a standing height, so what this one is measured against is
        // the head's size, the span and the facets — the things the eye can
        // see.
        let rider = rider();
        let townsman = townsman();
        let head_of = |m: &Model| {
            m.parts
                .iter()
                .find(|p| p.name == "head")
                .expect("a head")
                .size
        };
        assert_eq!(
            head_of(&rider),
            head_of(&townsman),
            "the rider does not wear the townsman's head: {:?} against {:?}",
            head_of(&rider),
            head_of(&townsman)
        );
        // The shoulders, measured the same way the townsman's test measures
        // them: C's span is about 0.49 across the outer edges, where the
        // old seated figure's arms stood 0.59 apart.
        let frames = rider.frames(0.0, 0.0);
        let mut max_x = f32::MIN;
        let mut min_x = f32::MAX;
        for (part, frame) in rider.parts.iter().zip(&frames) {
            if !part.name.starts_with("upper_arm_") {
                continue;
            }
            for corner in part.corners() {
                let p = frame.apply(corner);
                max_x = max_x.max(p[0]);
                min_x = min_x.min(p[0]);
            }
        }
        let span = max_x - min_x;
        assert!(
            (span - 0.49).abs() < 0.06,
            "the rider's shoulders are {span:.3} across; the cast treatment is about 0.49"
        );
        // Faceted: every limb is a wedge — thick at the shoulder or hip,
        // thin at the elbow or knee — with the townsman's own taper, so the
        // two figures cannot drift apart facet by facet. A taper above 1.0
        // widens the part's far (+y) end; for these limbs that end is the
        // shoulder or the hip, whichever way the part is pitched.
        for (name, taper) in [
            ("thigh_left", 1.32),
            ("shin_left", 1.36),
            ("upper_arm_left", 1.16),
            ("forearm_left", 1.25),
        ] {
            let part = rider
                .parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"));
            assert!(
                (part.taper - taper).abs() < 1e-6 && part.taper_axis == 1,
                "{name} is not the townsman's wedge: taper {} on axis {}, want {taper} on 1",
                part.taper,
                part.taper_axis
            );
        }
        // And the pelvis and the torso wear the same wedges as the
        // townsman's: the pelvis the way C's is (crotch narrow, waist
        // broad), the chest narrow at the waist and broad at the shoulders.
        for (name, taper) in [("hips", 1.125), ("torso", 1.21)] {
            let part = rider
                .parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"));
            assert!(
                (part.taper - taper).abs() < 1e-6 && part.taper_axis == 1,
                "{name} is not the townsman's wedge: taper {} on axis {}, want {taper} on 1",
                part.taper,
                part.taper_axis
            );
        }
    }

    #[test]
    fn the_rider_sits_where_the_simulation_puts_the_camera() {
        let horse = horse();
        let seat = seat_height(&horse);
        let frames = rider().frames(0.0, 0.0);
        let head = rider();
        let index = head.parts.iter().position(|p| p.name == "head").unwrap();
        let eye = frames[index].apply(head.parts[index].offset)[1] + seat;
        assert!(
            (eye - RIDER_EYE).abs() < 0.15,
            "the rider's head is at {eye} and the camera is put at {RIDER_EYE}"
        );
    }

    #[test]
    fn the_rider_does_not_sit_inside_the_horse() {
        // The rider's boots hang beside the barrel, not through it.
        let model = rider();
        let (low, _) = model.extent();
        assert!(
            low[1] < -0.3,
            "the rider's legs stop at {}: they are not down the horse's sides",
            low[1]
        );
    }

    #[test]
    fn the_horse_has_a_saddle_for_the_rider_to_sit_on() {
        assert!(horse().parts.iter().any(|p| p.name == "saddle"));
    }

    #[test]
    fn a_standing_horse_does_not_move_and_a_walking_one_does() {
        let model = horse();
        let index = model
            .parts
            .iter()
            .position(|p| p.name == "leg_front_left")
            .unwrap();
        let still = model.frames(0.25, 0.0)[index].apply([0.0, -0.74, 0.0]);
        let walking = model.frames(0.25, 1.0)[index].apply([0.0, -0.74, 0.0]);
        assert!(
            (still[2] - walking[2]).abs() > 0.2,
            "the leg does not swing: {still:?} against {walking:?}"
        );
    }

    #[test]
    fn the_models_are_deterministic() {
        assert_eq!(horse(), horse());
        assert_eq!(rider(), rider());
    }
}
