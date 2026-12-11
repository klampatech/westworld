//! The town: **hand-authored, on a street axis** (D31, D36).
//!
//! The spec's own failure condition for this milestone is that the town
//! reads as noise. A generator that scatters shacks on a noise field is
//! exactly how you get noise, so the town is written by hand: one street
//! running north, a row of buildings on each side **fronting** it, a
//! boardwalk between each front and the road, a hitching rail at the kerb,
//! a water tower closing the north end, and a telegraph line along the
//! west boardwalk. Every relationship that makes it read — the front line,
//! the porch against its own building, the door you can walk to — is a
//! tested invariant at the bottom of this file, because those are the
//! things that drift when somebody adds a building.
//!
//! Two kinds of thing are emitted:
//!
//! - **Blocks**, for anything structural: walls, roofs, floors, the street,
//!   the boardwalks, the water tank. The ground *is* the collision (D34), so
//!   a thing you can stand on or walk into is a block.
//! - **Detail boxes** (D36), for anything thinner than a block: porch posts
//!   and roofs, hitching rails, telegraph poles and wire, signs, barrels,
//!   crates, the wagon and its wheels, fences, the water tower's legs — and
//!   the facades' joinery: window and door frames in ⅛-block members, a
//!   ¼-block cornice and corbel course on every false front, a storefront
//!   shelf on every facade without a porch (rule 3, the
//!   ¼/⅛ grammar: the street-facing surfaces wear sub-block carpentry so
//!   the town does not read as one uniform metre grid). A box is an
//!   axis-aligned cuboid with a material that is a *block id*, so it shows
//!   the same texture as a block of that material through one code path
//!   (D18).
//!
//! The town is part of the **generator**, not the edit log (D35): the
//! country comes back with the town on it, and only what a player changed
//! has to be remembered.

use westworld_core::{block_id, BlockId, DetailBox};

use crate::weathering;

/// The y of the topmost ground block everywhere inside the pad. Everything
/// in the town is placed relative to it: a building's first wall block is
/// `TOWN_GROUND + 1`.
pub const TOWN_GROUND: i32 = 63;

/// The pad: the levelled rectangle the town stands on, inclusive. Its west
/// edge moved with the west row's front line (D103: 20→17), so the set-back
/// row still stands on its own ground instead of hanging off the pad.
pub const PAD_X0: i32 = 17;
pub const PAD_X1: i32 = 48;
pub const PAD_Z0: i32 = 0;
pub const PAD_Z1: i32 = 100;
/// How many blocks outside the pad the ground takes to ease into it.
pub const PAD_MARGIN: i32 = 6;

/// The street: eight blocks of road dust running north (D94). Reading 09's
/// own street is *mostly sunlit*, with long shadows raking across it rather
/// than filling it — and under the one low sun (rule 4, 30 degrees out of the
/// west) a building throws a shadow 1.476 blocks east for every block it
/// stands above the road. A five-block street between two full rows is a
/// trench: the west row's shadow covers all of it and the street reads dark
/// plum from end to end. The street is therefore wide enough that the
/// sun-side row's shadow lands *on* it and stops there — the kerb-to-kerb
/// width the sun's reach asks for — and the tall false fronts stand on the
/// far side, where their shadows fall away from the road and their street
/// faces wear the sun.
pub const STREET_X0: i32 = 32;
pub const STREET_X1: i32 = 39;
pub const STREET_Z0: i32 = 12;
pub const STREET_Z1: i32 = 90;

/// The boardwalks, one on each side of the street.
pub const WALK_W0: i32 = 28;
pub const WALK_W1: i32 = 31;
pub const WALK_E0: i32 = 40;
pub const WALK_E1: i32 = 41;
pub const WALK_Z0: i32 = 16;
pub const WALK_Z1: i32 = 86;

/// The x of the street-facing wall of each row. **This is the front line**:
/// every building on the west side has its front wall in the column
/// `WEST_FRONT`, and every building on the east side in `EAST_FRONT`.
///
/// The west row stands well back from the kerb: D94 set it back 29→27, and
/// D102's measurement is what decided the rest (D103: 27→24). The one low
/// sun throws a shadow 1.476 blocks east for every block a roof stands above
/// the road, and at 27 the row's one-storey roofs — 5 blocks above the road,
/// shadow edge 28 + 1.476 × 5 = 35.4 — still laid a wedge across road cells
/// 32–35: a quarter of the road in plum, stacked on top of the telegraph
/// poles' bands (D102 measured 25% of the road's cells raked). At 24 the
/// same roofs' shadow edge lands at 25 + 1.476 × 5 = 32.4: the shadow
/// crosses the boardwalk and the forecourt behind it — the concept's
/// "shadow along the building bases" — and only touches the road's west
/// kerb, leaving the road sunlit with the poles' thin bands the way reading
/// 09's street is.
pub const WEST_FRONT: i32 = 24;
pub const EAST_FRONT: i32 = 42;
/// How deep a building is, in blocks. Seven, so both rows fit the pad with
/// the street between them at its full width (D94).
pub const DEPTH: i32 = 7;

/// The ⅛-block grammar (rule 3): the thinnest joinery member the town's
/// facades wear — window frames, door frames.
pub const EIGHTH: f32 = 0.125;
/// The ¼-block grammar: cornices and corbels, the heavy trim.
pub const QUARTER: f32 = 0.25;

/// The x of the telegraph poles: on the west boardwalk, clear of the front
/// line so a crossarm does not grow out of a wall.
pub const POLE_X: f32 = 30.5;
/// The z of every pole, south to north. Two of them stand outside the town
/// so the line visibly *goes somewhere*.
pub const POLES: [i32; 9] = [2, 14, 26, 38, 50, 62, 74, 86, 98];
/// The height of a pole's crossarm above the ground.
pub const WIRE_Y: f32 = TOWN_GROUND as f32 + 1.0 + 6.75;

/// The bulletin board (Phase 1c): the town's notice board, on the west
/// boardwalk between the telegraph poles at z 14 and 26, facing the street.
/// Postings are server-owned records (`docs/WESTERN-LAYER.md` § 2.3); this
/// is where the player walks up to read them. The post line, clear of the
/// poles' x and of the kerb's hitching rails.
pub const BOARD_X: f32 = 29.4;
/// The board's middle, in z — between the poles, clear of both.
pub const BOARD_Z: f32 = 21.0;
/// The board's street-facing surface: the point the server publishes and
/// measures a reader's reach against, so the client decides nothing about
/// where the board stands (D24).
pub const BOARD_FACE: [f32; 2] = [29.5, 21.0];
/// Where a reader stands: east of the face, on the boardwalk's kerb side.
pub const BOARD_STAND: [f32; 2] = [31.5, 21.0];

/// The water tower's middle, in x and z (Phase 2, F2): the point the
/// board's reach job measures a rider's arrival against, and the tower's
/// own builder stands on — `water_tower()` puts the tank's middle here,
/// and a test holds the constant to the built tower the way the board's
/// face is held to the boardwalk. The tower closes the north end of the
/// street: `STREET_X0..STREET_X0+3` across, `STREET_Z1+1..STREET_Z1+4`
/// up the road.
pub const TOWER_CENTER: [f32; 2] = [34.0, 93.0];
/// The standing board (D141, roadmap F5): the town's ladder of standing, a
/// second board on the same boardwalk, north of the notice board and clear of
/// its canopy. F5's art half is "reputation seals/badges in the panel, the
/// town's notice board showing standing", and this is the half that is visible
/// the moment it lands: the town publishing how it counts a man, whether or
/// not the server carries a standing yet.
pub const STANDING_X: f32 = 29.4;
/// The standing board's middle, in z — north of the notice board's canopy
/// (which ends at z 22.7) and on the boardwalk's own span.
pub const STANDING_Z: f32 = 32.0;
/// The standing board's street-facing surface, for the same reason
/// [`BOARD_FACE`] exists (D24): the server publishes where it is, the client
/// decides nothing.
pub const STANDING_FACE: [f32; 2] = [29.5, 32.0];

/// The general store (Phase 2, F1): the town's store. Its counter is its
/// door — the street-facing surface of the general store's front wall, in
/// the middle of the door. This is the point the server publishes and
/// measures a trader's reach against, so the client decides nothing about
/// where the store stands (D24). The test below holds it to the building's
/// own door, so the counter can never drift from the shop it names.
pub const SHOP_FACE: [f32; 2] = [25.0, 38.5];
/// Where a trader stands: on the forecourt's worn ground between the front
/// line and the boardwalk, one and a half blocks out from the door — a
/// step off the boardwalk, the way every doorstep is.
pub const SHOP_STAND: [f32; 2] = [26.5, 38.5];
/// The store's name: what the server publishes, what the panel wears, what
/// the sign stands for. **Kyle's** — the currency's and the store's names
/// are his (the roadmap's F1 says ship `coin` and `General Store` and ask);
/// this is the shipped default, with the question in the handoff.
pub const SHOP_NAME: &str = "General Store";

/// Which side of the street a building stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The west row: the front wall faces east, toward the street.
    West,
    /// The east row: the front wall faces west, toward the street — and
    /// toward the sun.
    East,
}

impl Side {
    /// The x of this row's street-facing wall.
    pub fn front_x(self) -> i32 {
        match self {
            Side::West => WEST_FRONT,
            Side::East => EAST_FRONT,
        }
    }
    /// The x of the building's back wall.
    pub fn back_x(self) -> i32 {
        match self {
            Side::West => WEST_FRONT - DEPTH + 1,
            Side::East => EAST_FRONT + DEPTH - 1,
        }
    }
    /// +1 when the street is to the east of the front wall, -1 when it is
    /// to the west: the direction *out of* the front door.
    pub fn outward(self) -> i32 {
        match self {
            Side::West => 1,
            Side::East => -1,
        }
    }
}

/// One building of the town.
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub name: &'static str,
    pub side: Side,
    pub z0: i32,
    pub z1: i32,
    pub storeys: i32,
    pub wall: BlockId,
    pub base: BlockId,
    pub roof: BlockId,
    /// How many blocks the false front rises above the roof.
    pub parapet: i32,
    pub porch: bool,
    pub sign: bool,
    /// Whether the sign board is **painted** (D136, roadmap F1): the
    /// general store's board wears the sliced hero overlay instead of bare
    /// bleached wood. Only a six-block board can wear it — the band is
    /// sliced six ways, one tile per block.
    pub painted_sign: bool,
    /// The z of the middle of the door.
    pub door_z: i32,
    /// How many blocks wide the door is.
    pub door_width: i32,
    /// How many blocks high the door is.
    pub door_height: i32,
    /// The y of the topmost wall block.
    pub wall_top: i32,
    /// The y of the roof.
    pub roof_y: i32,
}

impl Building {
    /// The x of the front wall and of the back wall.
    pub fn front_x(&self) -> i32 {
        self.side.front_x()
    }
    pub fn back_x(&self) -> i32 {
        self.side.back_x()
    }
    /// The lowest and highest x of the footprint.
    pub fn x0(&self) -> i32 {
        self.front_x().min(self.back_x())
    }
    pub fn x1(&self) -> i32 {
        self.front_x().max(self.back_x())
    }
    /// How wide the building is along the street.
    pub fn width(&self) -> i32 {
        self.z1 - self.z0 + 1
    }
    /// The cells of the door opening, in the front wall.
    pub fn door_cells(&self) -> Vec<(i32, i32, i32)> {
        let half = self.door_width / 2;
        let mut out = Vec::new();
        for z in (self.door_z - half)..=(self.door_z + half) {
            for y in (TOWN_GROUND + 1)..=(TOWN_GROUND + self.door_height) {
                out.push((self.front_x(), y, z));
            }
        }
        out
    }
    /// The cell just outside the door, on the boardwalk.
    pub fn doorstep(&self) -> (i32, i32, i32) {
        (
            self.front_x() + self.side.outward(),
            TOWN_GROUND + 1,
            self.door_z,
        )
    }
    /// The x of the wall's street-facing surface — the plane the trim boards
    /// stand on. For a west row that is the east face of the front block;
    /// for an east row, its west face.
    pub fn face_x(&self) -> f32 {
        self.front_x() as f32 + if self.side.outward() > 0 { 1.0 } else { 0.0 }
    }
    /// The (sill, z) of every window in the front wall — the openings the
    /// street sees. The builder sets the glass from this list and the tests
    /// hold the joinery to it, so a frame can never drift from the window
    /// it surrounds.
    pub fn front_windows(&self) -> Vec<(i32, i32)> {
        let ground = TOWN_GROUND + 1;
        let mut out = Vec::new();
        for storey in 0..self.storeys {
            let sill = ground + storey * 4 + 1;
            for z in (self.z0 + 2..=self.z1 - 2).step_by(2) {
                if storey == 0 && (z - self.door_z).abs() <= self.door_width / 2 + 1 {
                    continue;
                }
                if storey == 1 && (z - self.door_z).abs() <= self.door_width / 2 {
                    continue;
                }
                out.push((sill, z));
            }
        }
        out
    }
    /// Whether the building wears a **storefront shelf** — a ¼-block band
    /// along the false front at the window-head line. The shelf is what a
    /// building wears in place of a porch: reading 09's shadow-side facades
    /// wear ledge lines above their ground-floor windows, and reading 10's
    /// awning is one continuous horizontal across the storefront. A
    /// building with a porch wears the porch slab instead — the slab is
    /// already the storefront's horizontal, three blocks into the street.
    pub fn wears_storefront_shelf(&self) -> bool {
        !self.porch
    }
}

/// A hitching rail: two posts and a bar, at the kerb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitchingPost {
    /// The x of the rail.
    pub x: f32,
    pub z0: f32,
    pub z1: f32,
    /// The building it stands in front of.
    pub building: &'static str,
}

/// The water tower that closes the north end of the street.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tower {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    /// The y the legs reach: the underside of the tank.
    pub leg_top: i32,
    /// The y of the topmost block of the tank.
    pub tank_top: i32,
}

/// One block the town places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub block: BlockId,
}

/// The whole town, built once and then asked about by chunk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownPlan {
    pub blocks: Vec<Placed>,
    pub boxes: Vec<DetailBox>,
    pub buildings: Vec<Building>,
    pub hitching: Vec<HitchingPost>,
    pub wires: Vec<(f32, f32, f32, f32)>,
    pub tower: Option<Tower>,
    /// The sign boards as built, with the index of the building each stands
    /// on. The weathering pass takes one off its false front; this record is
    /// how it knows where they are, because only the builder does.
    pub signs: Vec<(usize, DetailBox)>,
    /// The corral's rails and posts as built, for the weathering pass to
    /// sag and settle. Empty after the pass has run.
    pub corral_rails: Vec<DetailBox>,
    pub corral_posts: Vec<DetailBox>,
    /// Every window and door frame as built, one entry per frame, with the
    /// building it stands on. The weathering pass wears the joinery frame
    /// by frame (D110): a frame is the unit of coherence, so the pass needs
    /// to know which members belong together — the builder is the only one
    /// who knows, the same reason the signs and the corral are recorded.
    pub joinery: Vec<JoineryFrame>,
}

/// One frame of dark-stone joinery — a window's jambs, sill and head, or a
/// door's jambs and head — as built, with the building it stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct JoineryFrame {
    /// Index into `TownPlan::buildings`.
    pub building: usize,
    /// The frame's own boxes, in build order.
    pub boxes: Vec<DetailBox>,
}

impl TownPlan {
    /// The blocks of this plan that fall inside a chunk's rectangle.
    pub fn blocks_in(&self, x0: i32, x1: i32, z0: i32, z1: i32) -> impl Iterator<Item = &Placed> {
        self.blocks
            .iter()
            .filter(move |p| p.x >= x0 && p.x <= x1 && p.z >= z0 && p.z <= z1)
    }

    /// The detail boxes whose centre falls inside a chunk's rectangle. A box
    /// belongs to exactly one chunk — the one holding its centre — so a
    /// chunk seam never draws a box twice or loses it.
    pub fn boxes_in(&self, x0: i32, x1: i32, z0: i32, z1: i32) -> impl Iterator<Item = &DetailBox> {
        self.boxes.iter().filter(move |b| {
            let (bx, bz) = (b.centre[0].floor() as i32, b.centre[2].floor() as i32);
            bx >= x0 && bx <= x1 && bz >= z0 && bz <= z1
        })
    }

    /// The block this plan puts at a position, if any.
    pub fn block_at(&self, x: i32, y: i32, z: i32) -> Option<BlockId> {
        self.blocks
            .iter()
            .rev()
            .find(|p| p.x == x && p.y == y && p.z == z)
            .map(|p| p.block)
    }
}

/// The town.
#[derive(Clone, Debug)]
pub struct Town {
    plan: TownPlan,
}

impl Default for Town {
    fn default() -> Self {
        // The weathering is a function of the seed; the default town takes
        // the seedless one and weathers from it.
        Self::new(0)
    }
}

impl Town {
    /// Build the town for a world. The plan is deterministic: the same
    /// seed weathers the same way, which is what lets a chunk ask for its
    /// own share of it and what makes the same world weather the same on
    /// every server start (rule 5). The weathering pass is the last thing
    /// that touches the plan, so the structural rules the tests hold are
    /// held before anything ages them.
    pub fn new(seed: u64) -> Self {
        let mut b = Builder::default();
        b.street_and_walks();
        for spec in &building_specs() {
            b.building(spec);
        }
        b.hitching_posts();
        b.telegraph();
        b.bulletin_board();
        b.standing_board();
        b.water_tower();
        b.props();
        weathering::weather(&mut b.plan, seed);
        Self { plan: b.plan }
    }

    pub fn plan(&self) -> &TownPlan {
        &self.plan
    }
}

/// One line of the building table: what a building is before it is placed.
struct Spec {
    name: &'static str,
    side: Side,
    z0: i32,
    z1: i32,
    storeys: i32,
    wall: BlockId,
    base: BlockId,
    parapet: i32,
    porch: bool,
    sign: bool,
    painted_sign: bool,
    door_z: i32,
    door_width: i32,
    door_height: i32,
}

/// The buildings, in the order they were built: the west row south to north,
/// then the east row south to north.
fn building_specs() -> Vec<Building> {
    let plank = block_id("plank");
    let adobe = block_id("adobe");
    let stone = block_id("dark_stone");
    let tin = block_id("tin");
    let bleached = block_id("bleached_wood");

    let make = |s: Spec| {
        let wall_top = TOWN_GROUND + 4 * s.storeys;
        Building {
            name: s.name,
            side: s.side,
            z0: s.z0,
            z1: s.z1,
            storeys: s.storeys,
            wall: s.wall,
            base: s.base,
            roof: tin,
            parapet: s.parapet,
            porch: s.porch,
            sign: s.sign,
            painted_sign: s.painted_sign,
            door_z: s.door_z,
            door_width: s.door_width,
            door_height: s.door_height,
            wall_top,
            roof_y: wall_top + 1,
        }
    };

    vec![
        // The west row: the **sun side** (D94, D103). Its fronts face east,
        // away from the one low sun, so they read the warm dark — and the
        // row stands back from the kerb (D103: 27→24) with every roof the
        // same height above the road: one storey, parapet at roof level.
        // Every shadow therefore lands on the same edge — across the
        // boardwalk and the forecourt behind it, touching only the road's
        // west kerb — and the road is reading 09's sunlit road with thin
        // bands, not a plum trench. The saloon's parapet came down to roof
        // level (D103) for the same reason: its one extra block pushed its
        // shadow edge 1.5 blocks further into the road than the rest of the
        // row. No porch roofs here: a porch is a slab at head height three
        // blocks into the street, and it is the porch, not the parapet,
        // that would fill the road with plum. The tall false fronts stand on
        // the east row, where their shadows fall away from the street and
        // their fronts wear the sun.
        make(Spec {
            name: "saloon",
            side: Side::West,
            z0: 18,
            z1: 29,
            storeys: 1,
            wall: plank,
            base: stone,
            parapet: 1,
            porch: false,
            sign: true,
            painted_sign: false,
            door_z: 24,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "general store",
            side: Side::West,
            z0: 33,
            z1: 42,
            storeys: 1,
            wall: adobe,
            base: adobe,
            parapet: 1,
            porch: false,
            sign: true,
            // The store's name is painted (D136, roadmap F1): the hero
            // overlay, sliced six ways, one tile per block of the board.
            painted_sign: true,
            door_z: 38,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "livery",
            side: Side::West,
            z0: 46,
            z1: 57,
            storeys: 1,
            wall: bleached,
            base: bleached,
            parapet: 1,
            porch: false,
            sign: true,
            painted_sign: false,
            door_z: 51,
            door_width: 3,
            door_height: 3,
        }),
        make(Spec {
            name: "sheriff",
            side: Side::West,
            z0: 61,
            z1: 68,
            storeys: 1,
            wall: adobe,
            base: stone,
            parapet: 1,
            porch: false,
            sign: true,
            painted_sign: false,
            door_z: 64,
            door_width: 1,
            door_height: 2,
        }),
        // The east row: the **far side** (D94). Its fronts face west, into
        // the sun, so they are the lit wall across the street; their shadows
        // fall east, away from the road. This is where the tall false fronts
        // stand.
        make(Spec {
            name: "bank",
            side: Side::East,
            z0: 20,
            z1: 28,
            storeys: 1,
            wall: adobe,
            base: stone,
            parapet: 2,
            porch: true,
            sign: true,
            painted_sign: false,
            door_z: 24,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "hotel",
            side: Side::East,
            z0: 32,
            z1: 44,
            storeys: 2,
            wall: plank,
            base: stone,
            parapet: 2,
            porch: true,
            sign: true,
            painted_sign: false,
            door_z: 38,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "undertaker",
            side: Side::East,
            z0: 48,
            z1: 55,
            storeys: 1,
            wall: bleached,
            base: bleached,
            parapet: 1,
            porch: false,
            sign: true,
            painted_sign: false,
            door_z: 51,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "telegraph office",
            side: Side::East,
            z0: 59,
            z1: 66,
            storeys: 1,
            wall: plank,
            base: stone,
            parapet: 2,
            porch: true,
            sign: true,
            painted_sign: false,
            door_z: 62,
            door_width: 1,
            door_height: 2,
        }),
        make(Spec {
            name: "church",
            side: Side::East,
            z0: 74,
            z1: 83,
            storeys: 2,
            wall: adobe,
            base: stone,
            parapet: 0,
            porch: false,
            sign: false,
            painted_sign: false,
            door_z: 78,
            door_width: 1,
            door_height: 3,
        }),
    ]
}

/// Writes blocks and boxes into a plan.
#[derive(Default)]
struct Builder {
    plan: TownPlan,
}

impl Builder {
    fn set(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        self.plan.blocks.push(Placed { x, y, z, block });
    }

    /// Fill an inclusive box of blocks.
    // A fill takes two corners and a material; naming the corners in an
    // order the reader can check beats a struct for a call this local.
    #[allow(clippy::too_many_arguments)]
    fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, block: BlockId) {
        for x in x0.min(x1)..=x0.max(x1) {
            for y in y0.min(y1)..=y0.max(y1) {
                for z in z0.min(z1)..=z0.max(z1) {
                    self.set(x, y, z, block);
                }
            }
        }
    }

    /// One detail box, given its centre, its size and its material.
    fn bx(&mut self, centre: [f32; 3], size: [f32; 3], material: BlockId) {
        self.plan.boxes.push(DetailBox {
            centre,
            size,
            material,
            rotation: 0,
        });
    }

    /// A detail box from its extents: the two corners it spans.
    fn span(&mut self, from: [f32; 3], to: [f32; 3], material: BlockId) {
        let centre = [
            (from[0] + to[0]) * 0.5,
            (from[1] + to[1]) * 0.5,
            (from[2] + to[2]) * 0.5,
        ];
        let size = [
            (from[0] - to[0]).abs(),
            (from[1] - to[1]).abs(),
            (from[2] - to[2]).abs(),
        ];
        self.bx(centre, size, material);
    }

    /// A diagonal brace, as a flight of steps: the mesher's boxes are
    /// axis-aligned, so a diagonal is joinery built the way a voxel town
    /// builds it — steps up close, a diagonal at street distance. The
    /// treads overlap along the run and nearly touch across it, so the
    /// flight reads as one member; the thin axis keeps the treads' faces
    /// off each other's, because coincident faces z-fight.
    fn brace(&mut self, from: [f32; 3], to: [f32; 3], material: BlockId) {
        let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let reach = d[0].abs().max(d[1].abs()).max(d[2].abs());
        let steps = ((reach / 0.5).ceil() as usize).max(1);
        let sf = 1.0 / steps as f32;
        for i in 0..steps {
            let tm = (i as f32 + 0.5) * sf;
            let centre = [
                from[0] + d[0] * tm,
                from[1] + d[1] * tm,
                from[2] + d[2] * tm,
            ];
            let mut size = [0.0f32; 3];
            for k in 0..3 {
                size[k] = if d[k].abs() > f32::EPSILON {
                    let step = (d[k] * sf).abs();
                    // Across the run the treads overlap; along the rise
                    // they nearly touch, so the flight reads as one member.
                    if k == 1 {
                        step * 0.92
                    } else {
                        step * 1.12 + 0.06
                    }
                } else {
                    0.16
                };
            }
            self.bx(centre, size, material);
        }
    }

    /// The street and the two boardwalks, laid on the pad's own ground.
    fn street_and_walks(&mut self) {
        let road = block_id("road_dust");
        let plank = block_id("plank");
        let hardpan = block_id("hardpan");
        self.fill(
            STREET_X0,
            TOWN_GROUND,
            STREET_Z0,
            STREET_X1,
            TOWN_GROUND,
            STREET_Z1,
            road,
        );
        self.fill(
            WALK_W0,
            TOWN_GROUND,
            WALK_Z0,
            WALK_W1,
            TOWN_GROUND,
            WALK_Z1,
            plank,
        );
        self.fill(
            WALK_E0,
            TOWN_GROUND,
            WALK_Z0,
            WALK_E1,
            TOWN_GROUND,
            WALK_Z1,
            plank,
        );
        // The west row stands back from the boardwalk (D103), so the town
        // lays its own ground in the forecourt between the front line and
        // the kerb: the pad's own hardpan, the town's surface, so every
        // doorstep is a step off the boardwalk onto worn town ground
        // rather than a step into country.
        self.fill(
            WEST_FRONT + 1,
            TOWN_GROUND,
            WALK_Z0,
            WALK_W0 - 1,
            TOWN_GROUND,
            WALK_Z1,
            hardpan,
        );
    }

    /// One building: floor, four walls, a flat roof, a false front, windows,
    /// a door you can walk through, and — for most of them — a porch and a
    /// sign.
    fn building(&mut self, b: &Building) {
        // Record it first: the plan's `buildings` list is what the tests
        // hold the town to its own rules with, and a building that is drawn
        // but not listed is a building nothing checks.
        self.plan.buildings.push(b.clone());
        let here = self.plan.buildings.len() - 1;
        let plank = block_id("plank");
        let glass = block_id("glass");
        let (x0, x1) = (b.x0(), b.x1());
        let front = b.front_x();
        let out = b.side.outward();
        let ground = TOWN_GROUND + 1;

        // A plank floor, so the inside is not the desert.
        self.fill(x0, TOWN_GROUND, b.z0, x1, TOWN_GROUND, b.z1, plank);

        // The walls: a ring, one block thick, with a base course.
        for y in ground..=b.wall_top {
            let material = if y == ground { b.base } else { b.wall };
            for z in b.z0..=b.z1 {
                for x in x0..=x1 {
                    let edge = x == x0 || x == x1 || z == b.z0 || z == b.z1;
                    if edge {
                        self.set(x, y, z, material);
                    }
                }
            }
        }

        // The roof, and the false front that hides it from the street.
        self.fill(x0, b.roof_y, b.z0, x1, b.roof_y, b.z1, b.roof);
        if b.parapet > 0 {
            for y in b.roof_y..=(b.roof_y + b.parapet - 1) {
                for z in b.z0..=b.z1 {
                    self.set(front, y, z, b.wall);
                }
            }
        }

        // The door: an opening in the front wall, two blocks high.
        for (x, y, z) in b.door_cells() {
            self.set(x, y, z, 0);
        }

        // Windows: on the front, either side of the door, and one on each
        // side wall per storey. Both wear ⅛-block frames (D133): the side
        // windows were left plain on the premise that they face the next
        // building or the country, but the gable walls stand in the gaps
        // between the rows' buildings and the street sees them — and a
        // bare pane of glass on a gable reads from the street as a pale
        // rectangle pasted on the wall, not as a window. The frame is what
        // makes the glass read as a window, front or side.
        for (sill, z) in b.front_windows() {
            self.set(front, sill, z, glass);
            self.set(front, sill + 1, z, glass);
            let storey = (sill - ground - 1) / 4;
            // Under a porch roof the slab's own edge is the window's head,
            // and at the storefront the shelf's underside is: a lintel in
            // either place would be buried in the roof or interpenetrate
            // the shelf, so it is left off.
            let head = !((b.porch || b.wears_storefront_shelf()) && storey == 0);
            // The frame is recorded whole: the weathering pass wears a
            // frame or leaves it, never a member of it (D110).
            let start = self.plan.boxes.len();
            self.window_frame(b, sill, z, head);
            self.plan.joinery.push(JoineryFrame {
                building: here,
                boxes: self.plan.boxes[start..].to_vec(),
            });
        }
        for storey in 0..b.storeys {
            let sill = ground + storey * 4 + 1;
            let mid = (x0 + x1) / 2;
            for side_z in [b.z0, b.z1] {
                self.set(mid, sill, side_z, glass);
                self.set(mid, sill + 1, side_z, glass);
                // The side window wears the same joinery as the front's
                // (D133), recorded whole so the weathering pass wears a
                // frame or leaves it, never a member of it (D110).
                let start = self.plan.boxes.len();
                self.side_window_frame(mid, sill, side_z, side_z == b.z0);
                self.plan.joinery.push(JoineryFrame {
                    building: here,
                    boxes: self.plan.boxes[start..].to_vec(),
                });
            }
        }
        let start = self.plan.boxes.len();
        self.door_frame(b);
        self.plan.joinery.push(JoineryFrame {
            building: here,
            boxes: self.plan.boxes[start..].to_vec(),
        });
        self.cornice(b);
        if b.wears_storefront_shelf() {
            self.storefront_shelf(b);
        }

        // A lamp beside the door, so the front reads as a front at dusk.
        let lamp = block_id("lamp");
        self.set(front, ground + 2, b.door_z + b.door_width / 2 + 1, lamp);

        if b.porch {
            self.porch(b);
        }
        if b.sign {
            self.sign(b);
        }
        if b.name == "church" {
            self.steeple(b);
        }
        if b.name == "general store" || b.name == "bank" {
            // A counter inside, so the interior is not an empty box.
            let back = b.back_x();
            let cx = back + out * 2;
            self.span(
                [cx as f32 + 0.3, ground as f32, b.z0 as f32 + 1.5],
                [cx as f32 + 0.7, ground as f32 + 1.0, b.z1 as f32 - 0.5],
                plank,
            );
        }
        if b.name == "saloon" {
            // The saloon does not wear the generic counter: it wears its
            // own room (D142, roadmap F6) — the bar, the back bar, the
            // poker table, the lanterns. The generic counter was one plank
            // box in an empty box; the kit is what makes the room a saloon.
            self.saloon_interior(b);
        }
    }

    /// The saloon's interior kit (D142, roadmap F6): the bar against the
    /// back wall, the back bar's eight bays of painted shelving over it, the
    /// bottles on the bar top and the crown, the poker table with its
    /// stools, and two lanterns hung from the rafters.
    ///
    /// Every member is a detail box in a material the atlas already carries
    /// — except the back bar's bays, which wear the hero overlay's slices
    /// (`backbar.rs`, the generated image composited over the generated
    /// base and measured like every other tile). The room is built, not
    /// painted (D18): the boxes stand in the room's own air, the floor stays
    /// the plank floor the building already laid, and nothing here is a
    /// block — the room's cells stay walkable, and the door's opening stays
    /// the door's.
    ///
    /// The geometry is the saloon's own: the west row's back wall is at
    /// `back_x()`, its front at `front_x()`, the floor at `TOWN_GROUND + 1`,
    /// the rafters one below `roof_y()`. The bar runs the room's length
    /// along the back wall; the poker table stands mid-room, clear of the
    /// door's line; the lanterns hang over the table and over the room's
    /// middle.
    fn saloon_interior(&mut self, b: &Building) {
        let ground = (TOWN_GROUND + 1) as f32;
        let back = b.back_x() as f32;
        let out = b.side.outward() as f32;
        // The room's long axis runs in z; the bar hangs off the back wall.
        let z0 = b.z0 as f32 + 1.5;
        let z1 = b.z1 as f32 - 1.5;
        let mid_z = (z0 + z1) * 0.5;
        let plank = block_id("plank");
        let bleached = block_id("bleached_wood");
        let glass = block_id("glass");
        let lamp = block_id("lamp");
        // The lantern rods are plank, not dark stone: every dark-stone box
        // in the town is a joinery frame member (D110's rule, tested), and a
        // rod is not joinery. A dark plank rod reads as iron at lantern
        // distance.
        let rod = block_id("plank");
        let felt = block_id("field");

        // The bar: a plank front, a bleached top that overhangs it on the
        // customer side, and a foot rail under the overhang. The front
        // stands a hand's breadth off the back wall, so the bartender's
        // side is a real space and not a seam.
        let front_x0 = back + out * 1.7;
        let front_x1 = front_x0 + out * 0.4;
        let top_x0 = front_x0 - out * 0.15;
        let top_x1 = front_x1 + out * 0.25;
        // The foot rail stands under the top's customer-side overhang, on
        // the far side of the front from the bartender.
        let rail_x0 = front_x1 + out * 0.05;
        let rail_x1 = front_x1 + out * 0.2;
        let bar = |b: &mut Self, x0: f32, x1: f32, y0: f32, y1: f32, mat: BlockId| {
            b.span([x0.min(x1), y0, z0 - 0.1], [x0.max(x1), y1, z1 + 0.1], mat);
        };
        bar(self, front_x0, front_x1, ground, ground + 1.1, plank);
        bar(self, top_x0, top_x1, ground + 1.1, ground + 1.24, bleached);
        bar(
            self,
            rail_x0,
            rail_x1,
            ground + 0.12,
            ground + 0.26,
            bleached,
        );

        // The back bar: eight bays on the back wall over the bar top, each
        // wearing one slice of the hero overlay — shelves, bottles, the
        // mirror — and a bleached crown over the whole run. One bay per box
        // is the rule the store's sign set (D136): the mesher repeats a tile
        // once per block, so one bay per box reads as one bay.
        let bays = 8usize;
        let bay = (z1 + 0.1 - (z0 - 0.1)) / bays as f32;
        for i in 0..bays {
            let bz0 = z0 - 0.1 + i as f32 * bay;
            let mat = block_id(&format!("backbar_{i}"));
            self.span(
                [back + out * 1.0, ground + 1.24, bz0],
                [back + out * 1.18, ground + 2.24, bz0 + bay],
                mat,
            );
        }
        self.span(
            [back + out * 1.0, ground + 2.24, z0 - 0.1],
            [back + out * 1.32, ground + 2.4, z1 + 0.1],
            bleached,
        );

        // The bottles: four on the bar top, two on the crown. Glass and
        // amber are materials the atlas already carries — the pane's and the
        // lamp's — and a bottle is a bottle's worth of one of them.
        let bottle = |b: &mut Self, x: f32, z: f32, base: f32, h: f32, mat: BlockId| {
            b.span(
                [x - 0.07, base, z - 0.07],
                [x + 0.07, base + h, z + 0.07],
                mat,
            );
        };
        let top_mid = (top_x0 + top_x1) * 0.5;
        let top_y = ground + 1.24;
        bottle(self, top_mid, mid_z - 2.4, top_y, 0.38, glass);
        bottle(self, top_mid, mid_z - 1.9, top_y, 0.3, lamp);
        bottle(self, top_mid, mid_z + 1.6, top_y, 0.42, glass);
        bottle(self, top_mid, mid_z + 2.1, top_y, 0.28, lamp);
        let crown_x = back + out * 1.16;
        let crown_y = ground + 2.4;
        bottle(self, crown_x, mid_z - 1.1, crown_y, 0.32, glass);
        bottle(self, crown_x, mid_z - 0.7, crown_y, 0.26, lamp);

        // The poker table: a felt top on four plank legs, mid-room and a
        // hand's width clear of the door's line, with three stools around
        // it. The felt is the atlas's own field green — a table is not a
        // meadow, and the tile is the tile the country grows it with.
        let tx = back + out * 4.0;
        let tz = mid_z - 1.6;
        self.span(
            [tx - 0.75, ground + 0.72, tz - 0.75],
            [tx + 0.75, ground + 0.8, tz + 0.75],
            felt,
        );
        for (dx, dz) in [(-0.63, -0.63), (0.63, -0.63), (-0.63, 0.63), (0.63, 0.63)] {
            self.span(
                [tx + dx - 0.05, ground, tz + dz - 0.05],
                [tx + dx + 0.05, ground + 0.72, tz + dz + 0.05],
                plank,
            );
        }
        let stool = |b: &mut Self, sx: f32, sz: f32| {
            b.span(
                [sx - 0.2, ground + 0.42, sz - 0.2],
                [sx + 0.2, ground + 0.5, sz + 0.2],
                plank,
            );
            b.span(
                [sx - 0.06, ground, sz - 0.06],
                [sx + 0.06, ground + 0.42, sz + 0.06],
                bleached,
            );
            // The base is plank, not bleached: the weathering pass's fallen
            // sign is found by "a thin bleached box on the boardwalk", and a
            // bleached stool foot standing in the room would answer for it.
            b.span(
                [sx - 0.16, ground, sz - 0.16],
                [sx + 0.16, ground + 0.06, sz + 0.16],
                plank,
            );
        };
        stool(self, tx, tz - 1.15);
        stool(self, tx - 1.15, tz);
        stool(self, tx, tz + 1.15);

        // Two lanterns on iron rods from the rafters: one over the table,
        // one over the room's middle between the bar and the door. The lamp
        // block is the atlas's own amber — the same material the door lamp
        // wears outside — so the room's light is the town's light.
        let rafter = b.roof_y as f32;
        let lantern = |b: &mut Self, lx: f32, lz: f32| {
            // The rod overlaps the lamp's top by a twentieth of a block:
            // abutting parts leave a dark seam (the runbook's z-fight rule).
            b.span(
                [lx - 0.03, ground + 2.86, lz - 0.03],
                [lx + 0.03, rafter, lz + 0.03],
                rod,
            );
            b.span(
                [lx - 0.14, ground + 2.55, lz - 0.14],
                [lx + 0.14, ground + 2.88, lz + 0.14],
                lamp,
            );
        };
        lantern(self, tx, tz);
        lantern(self, back + out * 3.2, mid_z + 2.6);
    }

    /// A porch: a tin roof over the boardwalk, on posts at the kerb.
    ///
    /// The slab is **blocks**, not a box: D94's lesson is that a projecting
    /// element casts, and a box casts nothing — the mesher's shadow reads
    /// the block store alone. As blocks the slab wears the boardwalk's two
    /// cells from the wall face to the kerb, so there is no slot of open sky
    /// between roof and wall (the box version stopped a block short of the
    /// wall), and it throws the concept's broad shadow across the lower wall
    /// and windows — entirely on its own side of the kerb, so the street's
    /// shadow coverage (D94) is untouched.
    fn porch(&mut self, b: &Building) {
        let tin = block_id("tin");
        let post = block_id("bleached_wood");
        let out = b.side.outward();
        let front = b.front_x();
        let y = TOWN_GROUND + 4;
        // Two cells deep: the one beside the wall, and the one at the kerb.
        for dx in [out, out * 2] {
            self.fill(front + dx, y, b.z0 - 1, front + dx, y, b.z1 + 1, tin);
        }
        // The posts stand under the slab's kerb-side edge, clear of the
        // hitching rails at the road's edge.
        let px = front as f32 + out as f32 * 1.5;
        for z in [
            b.z0 as f32 + 0.3,
            (b.z0 + b.z1) as f32 * 0.5 + 0.5,
            b.z1 as f32 + 0.7,
        ] {
            self.span(
                [px - 0.12, y as f32 - 3.0, z - 0.12],
                [px + 0.12, y as f32, z + 0.12],
                post,
            );
        }
    }

    /// A sign board on the false front, above the door. The board is
    /// recorded on the plan, with its building's index, so the weathering
    /// pass can take one down without guessing where it stands.
    ///
    /// The general store's board is **painted** (D136, roadmap F1). The
    /// mesher repeats a tile once per block, so a six-block board wearing
    /// one material would show the same tile six times: the painted band is
    /// sliced six ways by asset-gen (`sign.rs`, the hero overlay composited
    /// over the generated base), and the board is built from six one-block
    /// boxes, each wearing its own slice — so the name reads once, edge to
    /// edge. A painted board is **not** recorded on `plan.signs`: the
    /// weathering pass takes a plain board down, and the store's name stays
    /// up. The slice tiles are turned for the store's own face — the west
    /// row's front faces east, the text lives on the box's +x face — which
    /// is the face `sign.rs` derives its rotation for.
    fn sign(&mut self, b: &Building) {
        let board = block_id("bleached_wood");
        let out = b.side.outward() as f32;
        // High on the false front, but never so high that the board reaches
        // the corbel course under the cornice, and never so low that it
        // meets the storefront shelf's top face: the board keeps an eighth
        // of a block of air beneath it, so no two faces ever meet coplanar
        // (D40) — the shelf and the sign are both part of the same
        // storefront.
        let y = if b.parapet > 0 {
            (b.roof_y as f32 + b.parapet as f32 * 0.5)
                .min(b.roof_y as f32 + b.parapet as f32 - 1.25)
                + EIGHTH
        } else {
            b.wall_top as f32 - 0.6 + EIGHTH
        };
        let half = (b.width() as f32 * 0.5 - 1.0).min(3.0);
        let mid = b.door_z as f32 + 0.5;
        let x = b.face_x();
        // The board stands ¼ proud of the false front — reading 10's sign
        // band projects, though far less than the cornice's brackets.
        if b.painted_sign && half == 3.0 {
            // Six slices, one block each, in the order the street reads
            // them. The camera's right is `cross(forward, up)` (`math.rs`'s
            // own view basis): a viewer facing the west row's east-facing
            // front looks along −x, so the viewer's right is **−z** — the
            // south end of the board is on their right, and slice 0 (the
            // band's first letters) stands at the board's **north** end so
            // the name reads left-to-right. The first render proved this the
            // hard way: with slice 0 at the south end the word order came
            // out reversed.
            for i in 0..6usize {
                let cz = mid + half - 0.5 - i as f32;
                self.plan.boxes.push(DetailBox {
                    centre: [x + out * 0.125, y, cz],
                    size: [0.25, 1.0, 1.0],
                    material: block_id(&format!("store_sign_{i}")),
                    rotation: 0,
                });
            }
        } else {
            let box_ = DetailBox {
                centre: [x + out * 0.125, y, mid],
                size: [0.25, 1.0, half * 2.0],
                material: board,
                rotation: 0,
            };
            self.plan.boxes.push(box_);
            let bi = self.plan.buildings.len() - 1;
            self.plan.signs.push((bi, box_));
        }
        // Two brackets hang the board off the wall under its ends, so the
        // board stands proud of the false front on joinery rather than
        // lying flat on it. They are shallow corbels: they overlap the
        // board's underside by three hundredths — never face-to-face (D40)
        // — and reach down far enough to read, but no further: where a
        // porch slab stands below, the board and its brackets keep clear of
        // the slab's top (the gate test holds this).
        for bz in [mid - half + 0.5, mid + half - 0.5] {
            self.bx([x + out * 0.1, y - 0.52, bz], [0.2, 0.1, 0.1], board);
        }
    }

    /// The storefront shelf: a ¼-block band running the false front's full
    /// width at the window-head line — the ledge reading 09's shadow-side
    /// facades wear above their ground-floor windows, and what reading 10's
    /// continuous awning becomes at storefront scale. Where the shelf
    /// stands it is the head of the openings beneath it: the ground-floor
    /// window heads are left off, and a three-block door's head comes off
    /// with its jambs reaching into the shelf — the porch's own trick, one
    /// storey down.
    ///
    /// The shelf is trim, not a slab: ¼ proud of the face, so it never
    /// reaches the boardwalk's path, and a box casts nothing, so D94's
    /// street coverage is untouched. What it gives the facade is the
    /// concept's horizontal: on the shadow-side row the shelf's top face is
    /// turned into the cast shadow's plum by the false front above it, and
    /// reads as the ledge line against the warm dark of the wall (D93).
    fn storefront_shelf(&mut self, b: &Building) {
        let trim = block_id("bleached_wood");
        let out = b.side.outward() as f32;
        let face = b.face_x();
        let (x0, x1) = (
            face.min(face + out * QUARTER),
            face.max(face + out * QUARTER),
        );
        // The window-head line: the first storey's sill plus two.
        let y0 = (TOWN_GROUND + 4) as f32;
        self.span(
            [x0, y0, b.z0 as f32],
            [x1, y0 + QUARTER, b.z1 as f32 + 1.0],
            trim,
        );
    }

    /// One front window's ⅛-block frame: two jambs, a sill, and a head —
    /// the head left off under a porch roof or behind a storefront shelf,
    /// where the slab's edge or the shelf's underside is the window's head.
    /// Dark stone, because the concept facades frame their glass in the
    /// darkest board on the lot.
    fn window_frame(&mut self, b: &Building, sill: i32, z: i32, head: bool) {
        let frame = block_id("dark_stone");
        let out = b.side.outward() as f32;
        let cx = b.face_x() + out * EIGHTH * 0.5;
        let t = EIGHTH * 0.5;
        let y0 = sill as f32;
        let y1 = sill as f32 + 2.0;
        // The jambs, one either side of the glass, spanning it whole. Where
        // the porch slab or the storefront shelf is the window's head, the
        // jambs reach a twentieth of a block into it rather than meeting its
        // underside face-to-face (D40) — the same overlap the sign's
        // brackets and the cornice's corbels wear.
        let jamb_top = if head { y1 } else { y1 + 0.05 };
        for jz in [z as f32 - EIGHTH, z as f32 + 1.0] {
            self.span([cx - t, y0, jz], [cx + t, jamb_top, jz + EIGHTH], frame);
        }
        // The sill board, a hair wider than the glass so its shadow reads.
        self.span(
            [cx - t, y0 - EIGHTH, z as f32 - EIGHTH],
            [cx + t, y0, z as f32 + 1.0 + EIGHTH],
            frame,
        );
        if head {
            self.span(
                [cx - t, y1, z as f32 - EIGHTH],
                [cx + t, y1 + EIGHTH, z as f32 + 1.0 + EIGHTH],
                frame,
            );
        }
    }

    /// One side window's ⅛-block frame: two jambs, a sill and a head — the
    /// same joinery the front window wears, turned to stand proud of the
    /// gable wall instead of the facade. The gable walls stand in the gaps
    /// between the rows' buildings and the street sees them, so the side
    /// window wears a frame for the same reason the front does (D133):
    /// without it the bare glass reads as a pale rectangle pasted on the
    /// wall. `z0_side` says which gable the window is on — the `z0` wall
    /// faces −z, the `z1` wall faces +z.
    fn side_window_frame(&mut self, mid: i32, sill: i32, side_z: i32, z0_side: bool) {
        let frame = block_id("dark_stone");
        // The gable wall's outward face, the same convention as `face_x`: a
        // block at `z0` occupies `[z0, z0+1)`, so the z0 wall's face is the
        // plane `z0` and the z1 wall's face is the plane `z1 + 1`. The frame
        // stands on the face and protrudes ⅛ from it.
        let (face, out) = if z0_side {
            (side_z as f32, -1.0)
        } else {
            (side_z as f32 + 1.0, 1.0)
        };
        let cz = face + out * EIGHTH * 0.5;
        let t = EIGHTH * 0.5;
        let y0 = sill as f32;
        let y1 = sill as f32 + 2.0;
        // The jambs, one either side of the glass, spanning it whole.
        for jx in [mid as f32 - EIGHTH, mid as f32 + 1.0] {
            self.span([jx, y0, cz - t], [jx + EIGHTH, y1, cz + t], frame);
        }
        // The sill board, a hair wider than the glass so its shadow reads.
        self.span(
            [mid as f32 - EIGHTH, y0 - EIGHTH, cz - t],
            [mid as f32 + 1.0 + EIGHTH, y0, cz + t],
            frame,
        );
        // The head: a gable wall wears no porch roof or shelf, so the
        // window always has one.
        self.span(
            [mid as f32 - EIGHTH, y1, cz - t],
            [mid as f32 + 1.0 + EIGHTH, y1 + EIGHTH, cz + t],
            frame,
        );
    }

    /// The door's ⅛-block frame: two jambs and a head around the opening,
    /// so the doorway reads as a cut in joinery rather than a hole punched
    /// in a wall.
    fn door_frame(&mut self, b: &Building) {
        let frame = block_id("dark_stone");
        let out = b.side.outward() as f32;
        let cx = b.face_x() + out * EIGHTH * 0.5;
        let t = EIGHTH * 0.5;
        let ground = (TOWN_GROUND + 1) as f32;
        let top = ground + b.door_height as f32;
        // Where the door rises to meet the storefront shelf's underside — a
        // three-block door — the shelf *is* the door's head: the head frame
        // is left off (it would interpenetrate the shelf), and the jambs
        // reach a twentieth of a block into the shelf rather than meeting
        // it face-to-face (D40). A two-block door tops out below the shelf
        // and keeps its whole frame.
        let shelf_y = (TOWN_GROUND + 4) as f32;
        let shelf_is_head = b.wears_storefront_shelf() && (top - shelf_y).abs() < 1e-4;
        let jamb_top = if shelf_is_head { top + 0.05 } else { top };
        let half = b.door_width / 2;
        let (za, zb) = ((b.door_z - half) as f32, (b.door_z + half + 1) as f32);
        for jz in [za - EIGHTH, zb] {
            self.span([cx - t, ground, jz], [cx + t, jamb_top, jz + EIGHTH], frame);
        }
        if !shelf_is_head {
            self.span(
                [cx - t, top, za - EIGHTH],
                [cx + t, top + EIGHTH, zb + EIGHTH],
                frame,
            );
        }
    }

    /// The false front's ¼-block trim: a cornice band along the top of the
    /// front and a row of corbel blocks under it. This is the layer the
    /// concept facades have and a plain parapet does not — it is what
    /// stops the silhouette reading as a rectangle.
    fn cornice(&mut self, b: &Building) {
        let trim = block_id("bleached_wood");
        let out = b.side.outward() as f32;
        let face = b.face_x();
        let xo = face + out * QUARTER;
        let (x0, x1) = (face.min(xo), face.max(xo));
        let top = (b.roof_y + b.parapet) as f32;
        // The band: the top ¼ of the false front, standing ¼ proud.
        self.span(
            [x0, top - QUARTER, b.z0 as f32],
            [x1, top, b.z1 as f32 + 1.0],
            trim,
        );
        // The corbels: ¼-blocks hanging from the band, overlapping it by
        // twice a twentieth of a block so no two faces are ever coplanar —
        // the D40 trap, at ¼ scale.
        let n = ((b.width() as f32 / 2.0).ceil() as usize).max(3);
        for i in 0..n {
            let zf = b.z0 as f32 + 0.5 + (b.width() as f32 - 1.0) * i as f32 / (n - 1) as f32;
            self.span(
                [x0, top - 0.45, zf - QUARTER * 0.5],
                [x1, top - 0.2, zf + QUARTER * 0.5],
                trim,
            );
        }
    }

    /// The church's steeple: a tower over the front, a tin cap, a cross.
    fn steeple(&mut self, b: &Building) {
        let tin = block_id("tin");
        let wood = block_id("bleached_wood");
        let front = b.front_x();
        let (tx0, tx1) = (front, front + 2);
        let (tz0, tz1) = (b.door_z - 1, b.door_z + 1);
        let top = b.roof_y + 6;
        self.fill(tx0, b.roof_y, tz0, tx1, top, tz1, b.wall);
        // A louvre where the bell would be.
        self.set(front, top - 2, b.door_z, block_id("dark_stone"));
        self.set(front, top - 1, b.door_z, block_id("dark_stone"));
        // The cap: two boxes, each smaller than the one below.
        let cx = (tx0 + tx1) as f32 * 0.5 + 0.5;
        let cz = (tz0 + tz1) as f32 * 0.5 + 0.5;
        self.span(
            [cx - 1.9, top as f32 + 1.0, cz - 1.9],
            [cx + 1.9, top as f32 + 1.3, cz + 1.9],
            tin,
        );
        self.span(
            [cx - 1.2, top as f32 + 1.3, cz - 1.2],
            [cx + 1.2, top as f32 + 1.6, cz + 1.2],
            tin,
        );
        self.span(
            [cx - 0.5, top as f32 + 1.6, cz - 0.5],
            [cx + 0.5, top as f32 + 1.9, cz + 0.5],
            tin,
        );
        // The cross.
        self.span(
            [cx - 0.08, top as f32 + 1.9, cz - 0.08],
            [cx + 0.08, top as f32 + 3.4, cz + 0.08],
            wood,
        );
        self.span(
            [cx - 0.08, top as f32 + 2.7, cz - 0.5],
            [cx + 0.08, top as f32 + 2.9, cz + 0.5],
            wood,
        );
    }

    /// The hitching rails: at the kerb, in front of the buildings a rider
    /// would stop at.
    fn hitching_posts(&mut self) {
        let wood = block_id("bleached_wood");
        for (name, x, z0, z1) in [
            ("saloon", STREET_X0 as f32 + 0.4, 21.0, 24.0),
            ("general store", STREET_X0 as f32 + 0.4, 35.0, 38.0),
            ("bank", STREET_X1 as f32 + 0.6, 22.0, 25.0),
            ("hotel", STREET_X1 as f32 + 0.6, 35.0, 38.0),
        ] {
            let y = (TOWN_GROUND + 1) as f32;
            for z in [z0, z1] {
                self.span([x - 0.1, y, z - 0.1], [x + 0.1, y + 1.1, z + 0.1], wood);
            }
            self.span(
                [x - 0.08, y + 0.9, z0 - 0.2],
                [x + 0.08, y + 1.06, z1 + 0.2],
                wood,
            );
            self.plan.hitching.push(HitchingPost {
                x,
                z0,
                z1,
                building: name,
            });
        }
    }

    /// The bulletin board: two posts, a board face, a canopy over it, and
    /// the notices nailed to the face at slightly different heights — the
    /// nailed-up irregularity `docs/UI-DESIGN.md` § 4.3 asks of a posting,
    /// in geometry. Phase 1c's board: the postings themselves are
    /// server-owned records (`docs/WESTERN-LAYER.md` § 2.3); this is the
    /// place they are nailed to. Every material is one the atlas already
    /// carries — the board is built, not painted (D18).
    fn bulletin_board(&mut self) {
        let wood = block_id("bleached_wood");
        let plank = block_id("plank");
        let y = (TOWN_GROUND + 1) as f32;
        // The posts: bleached wood, standing on the boardwalk.
        for z in [BOARD_Z - 1.4, BOARD_Z + 1.4] {
            self.span(
                [BOARD_X - 0.1, y, z - 0.1],
                [BOARD_X + 0.1, y + 2.2, z + 0.1],
                wood,
            );
        }
        // The face: weathered planks, between the posts.
        self.span(
            [BOARD_X - 0.1, y + 0.9, BOARD_Z - 1.5],
            [BOARD_X + 0.1, y + 2.1, BOARD_Z + 1.5],
            plank,
        );
        // The canopy: a slab over the face, deeper on the street side so
        // the board reads from the road.
        self.span(
            [BOARD_X - 0.3, y + 2.2, BOARD_Z - 1.7],
            [BOARD_X + 0.5, y + 2.35, BOARD_Z + 1.7],
            plank,
        );
        // The notices: four pale sheets on the face's street side, each at
        // a slightly different height, two of them overlapping — nailed up,
        // not laid out.
        let x0 = BOARD_X + 0.1;
        let x1 = BOARD_X + 0.16;
        for (z0, y0, z1, y1) in [
            (BOARD_Z - 1.2, y + 1.15, BOARD_Z - 0.6, y + 1.75),
            (BOARD_Z - 0.4, y + 1.3, BOARD_Z + 0.1, y + 1.9),
            (BOARD_Z + 0.3, y + 1.1, BOARD_Z + 0.9, y + 1.7),
            (BOARD_Z - 0.1, y + 1.85, BOARD_Z + 0.6, y + 2.05),
        ] {
            self.span([x0, y0, z0], [x1, y1, z1], wood);
        }
    }

    /// The town's ladder of standing (D141, roadmap F5): a second board on
    /// the same boardwalk, north of the notice board, wearing the five struck
    /// rank badges the atlas carries (D141's `standing.rs`).
    ///
    /// Built, not painted (D18), in the notice board's own vocabulary so the
    /// two read as a pair — the town's business and the town's judgement:
    /// bleached-wood posts, a plank face, a canopy deeper on the street side,
    /// and five plaques nailed across the face, one per rank. Worst standing
    /// south, best standing north, so the row reads as a **ladder** and not as
    /// five equals.
    ///
    /// The server carries no standing yet — F5's server half is not built — so
    /// what this publishes is the ladder itself. The panel resolves a standing
    /// through the same tiles when the server does carry one.
    fn standing_board(&mut self) {
        let wood = block_id("bleached_wood");
        let plank = block_id("plank");
        let y = (TOWN_GROUND + 1) as f32;
        // The posts: bleached wood, standing on the boardwalk.
        for z in [STANDING_Z - 2.9, STANDING_Z + 2.9] {
            self.span(
                [STANDING_X - 0.1, y, z - 0.1],
                [STANDING_X + 0.1, y + 2.5, z + 0.1],
                wood,
            );
        }
        // The face: six blocks long, so five whole-block plaques fit across it
        // with gaps. A badge is only as legible as the wall it is struck on —
        // the first pass wore them at 0.86 of a block and the picture came back
        // "very small and low-contrast" — so they are a block each.
        self.span(
            [STANDING_X - 0.1, y + 0.8, STANDING_Z - 3.1],
            [STANDING_X + 0.1, y + 2.4, STANDING_Z + 3.1],
            plank,
        );
        // The canopy: a slab over the face, deeper on the street side.
        self.span(
            [STANDING_X - 0.3, y + 2.5, STANDING_Z - 3.3],
            [STANDING_X + 0.5, y + 2.65, STANDING_Z + 3.3],
            plank,
        );
        // The five badges: one per rank, on the face's street side, each a
        // whole block square so the whole badge reads and not a slice of it.
        let x0 = STANDING_X + 0.1;
        let x1 = STANDING_X + 0.17;
        let span = 6.2f32;
        let w = 1.0f32;
        let gap = (span - 5.0 * w) / 6.0;
        for (i, rank) in [
            "rank_outlaw",
            "rank_suspect",
            "rank_stranger",
            "rank_citizen",
            "rank_friend",
        ]
        .iter()
        .enumerate()
        {
            let z0 = STANDING_Z - span / 2.0 + gap * (i as f32 + 1.0) + w * i as f32;
            self.span(
                [x0, y + 1.15, z0],
                [x1, y + 1.15 + w, z0 + w],
                block_id(rank),
            );
        }
    }

    /// The telegraph line: a pole on the west boardwalk, a crossarm, two
    /// glass insulators and two wires to the next pole.
    fn telegraph(&mut self) {
        let wood = block_id("bleached_wood");
        let glass = block_id("glass");
        let y0 = (TOWN_GROUND + 1) as f32;
        for z in POLES {
            let zf = z as f32 + 0.5;
            self.span(
                [POLE_X - 0.15, y0, zf - 0.15],
                [POLE_X + 0.15, WIRE_Y + 0.3, zf + 0.15],
                wood,
            );
            self.span(
                [POLE_X - 0.5, WIRE_Y - 0.07, zf - 0.07],
                [POLE_X + 0.5, WIRE_Y + 0.07, zf + 0.07],
                wood,
            );
            for dx in [-0.42f32, 0.42] {
                self.span(
                    [POLE_X + dx - 0.06, WIRE_Y + 0.07, zf - 0.06],
                    [POLE_X + dx + 0.06, WIRE_Y + 0.22, zf + 0.06],
                    glass,
                );
            }
        }
        for pair in POLES.windows(2) {
            let (za, zb) = (pair[0] as f32 + 0.5, pair[1] as f32 + 0.5);
            for dx in [-0.42f32, 0.42] {
                self.span(
                    [POLE_X + dx - 0.025, WIRE_Y + 0.2, za],
                    [POLE_X + dx + 0.025, WIRE_Y + 0.25, zb],
                    glass,
                );
                self.plan.wires.push((POLE_X + dx, WIRE_Y + 0.22, za, zb));
            }
        }
    }

    /// The water tower: four legs on a timber base, a lattice frame, and a
    /// plank tank wearing hoops, corner framing and a projecting rim —
    /// closing the north end of the street.
    ///
    /// The tank's vocabulary is the point (D100): reading 09's tower is a
    /// boxy tank banded near its top, middle and bottom, with lighter
    /// corner framing, a projecting rim, a flat cap with a raised fitting,
    /// and spindly lattice legs. A plain box under a stepped cap read as a
    /// chimney — which is what the old tower read as. Everything here is a
    /// detail box except the tank itself: the tank is blocks, because it is
    /// a thing you can stand on and bump into, and the ground is the
    /// collision (D34).
    fn water_tower(&mut self) {
        let plank = block_id("plank");
        let tin = block_id("tin");
        let wood = block_id("bleached_wood");
        // The tank keeps its own four-block width whatever the street is
        // (D94): the tower closes the north end, it does not span it.
        let (x0, x1) = (STREET_X0, STREET_X0 + 3);
        let (z0, z1) = (STREET_Z1 + 1, STREET_Z1 + 4);
        let ground = (TOWN_GROUND + 1) as f32;
        let leg_top = TOWN_GROUND + 9;
        let tank_top = leg_top + 4;
        let cx = (x0 + x1) as f32 * 0.5 + 0.5;

        // The base: the tower rises from a small square timber platform,
        // as reading 09's does.
        self.span(
            [x0 as f32 - 0.4, ground, z0 as f32 - 0.4],
            [x1 as f32 + 1.4, ground + 0.28, z1 as f32 + 1.4],
            wood,
        );

        for (lx, lz) in [
            (x0 as f32 + 0.3, z0 as f32 + 0.3),
            (x1 as f32 + 0.7, z0 as f32 + 0.3),
            (x0 as f32 + 0.3, z1 as f32 + 0.7),
            (x1 as f32 + 0.7, z1 as f32 + 0.7),
        ] {
            self.span(
                [lx - 0.2, ground, lz - 0.2],
                [lx + 0.2, leg_top as f32, lz + 0.2],
                wood,
            );
        }
        // Braces, halfway up, on all four sides.
        let mid = ground + 4.0;
        self.span(
            [x0 as f32 + 0.3, mid, z0 as f32 + 0.2],
            [x1 as f32 + 0.7, mid + 0.18, z0 as f32 + 0.4],
            wood,
        );
        self.span(
            [x0 as f32 + 0.3, mid, z1 as f32 + 0.6],
            [x1 as f32 + 0.7, mid + 0.18, z1 as f32 + 0.8],
            wood,
        );
        self.span(
            [x0 as f32 + 0.2, mid, z0 as f32 + 0.3],
            [x0 as f32 + 0.4, mid + 0.18, z1 as f32 + 0.7],
            wood,
        );
        self.span(
            [x1 as f32 + 0.6, mid, z0 as f32 + 0.3],
            [x1 as f32 + 0.8, mid + 0.18, z1 as f32 + 0.7],
            wood,
        );
        // The lattice: an upper ring just under the tank, an X on the
        // street face, and one diagonal a side, opposite hands. The two
        // arms of the X sit at different depths, so their faces never
        // coincide — coincident faces z-fight.
        let ring = leg_top as f32 - 0.5;
        self.span(
            [x0 as f32 + 0.3, ring, z0 as f32 + 0.2],
            [x1 as f32 + 0.7, ring + 0.22, z0 as f32 + 0.4],
            wood,
        );
        self.span(
            [x0 as f32 + 0.3, ring, z1 as f32 + 0.6],
            [x1 as f32 + 0.7, ring + 0.22, z1 as f32 + 0.8],
            wood,
        );
        self.span(
            [x0 as f32 + 0.2, ring, z0 as f32 + 0.3],
            [x0 as f32 + 0.4, ring + 0.22, z1 as f32 + 0.7],
            wood,
        );
        self.span(
            [x1 as f32 + 0.6, ring, z0 as f32 + 0.3],
            [x1 as f32 + 0.8, ring + 0.22, z1 as f32 + 0.7],
            wood,
        );
        let brace_y0 = ground + 0.4;
        let brace_y1 = mid - 0.15;
        let sx0 = x0 as f32 + 0.5;
        let sx1 = x1 as f32 + 0.5;
        self.brace(
            [sx0, brace_y0, z0 as f32 + 0.28],
            [sx1, brace_y1, z0 as f32 + 0.28],
            wood,
        );
        self.brace(
            [sx0, brace_y1, z0 as f32 + 0.36],
            [sx1, brace_y0, z0 as f32 + 0.36],
            wood,
        );
        self.brace(
            [x0 as f32 + 0.3, brace_y0, z0 as f32 + 0.5],
            [x0 as f32 + 0.3, brace_y1, z1 as f32 + 0.5],
            wood,
        );
        self.brace(
            [x1 as f32 + 0.7, brace_y1, z0 as f32 + 0.5],
            [x1 as f32 + 0.7, brace_y0, z1 as f32 + 0.5],
            wood,
        );

        // The tank: blocks, because it is a thing you can stand on and bump
        // into, and the ground is the collision (D34).
        self.fill(x0, leg_top, z0, x1, tank_top, z1, plank);

        // The tank's vocabulary: iron hoops near the bottom and middle,
        // lighter corner framing, and a projecting rim at the top — flat,
        // not the old stepped pyramid, which read as a chimney cap.
        let tx0 = x0 as f32;
        let tx1 = x1 as f32 + 1.0;
        let tz0 = z0 as f32;
        let tz1 = z1 as f32 + 1.0;
        for hoop_y in [leg_top as f32 + 0.25, leg_top as f32 + 2.1] {
            self.span(
                [tx0 - 0.15, hoop_y, tz0 - 0.15],
                [tx1 + 0.15, hoop_y + 0.25, tz1 + 0.15],
                tin,
            );
        }
        for (px, pz) in [(tx0, tz0), (tx1, tz0), (tx0, tz1), (tx1, tz1)] {
            self.span(
                [px - 0.12, leg_top as f32, pz - 0.12],
                [px + 0.12, tank_top as f32 + 1.0, pz + 0.12],
                wood,
            );
        }
        self.span(
            [tx0 - 0.25, tank_top as f32 + 1.0, tz0 - 0.25],
            [tx1 + 0.25, tank_top as f32 + 1.28, tz1 + 0.25],
            wood,
        );
        // A raised fitting on the flat cap, and a small pipe beside it.
        self.span(
            [tx0 + 1.2, tank_top as f32 + 1.28, tz0 + 1.2],
            [tx1 - 1.2, tank_top as f32 + 1.95, tz1 - 1.2],
            wood,
        );
        self.span(
            [tx1 - 1.1, tank_top as f32 + 1.28, tz0 + 1.85],
            [tx1 - 0.75, tank_top as f32 + 1.8, tz0 + 2.15],
            tin,
        );
        // The spout, reaching out over the street, with its elbow down.
        self.span(
            [cx - 0.1, leg_top as f32 + 0.6, z0 as f32 - 1.6],
            [cx + 0.1, leg_top as f32 + 0.8, z0 as f32 + 0.2],
            tin,
        );
        self.span(
            [cx - 0.12, leg_top as f32 + 0.15, z0 as f32 - 1.62],
            [cx + 0.12, leg_top as f32 + 0.62, z0 as f32 - 1.38],
            tin,
        );

        self.plan.tower = Some(Tower {
            x0,
            x1,
            z0,
            z1,
            leg_top,
            tank_top,
        });
    }

    /// Barrels, crates, a wagon, a corral and two street lamps.
    fn props(&mut self) {
        let plank = block_id("plank");
        let bleached = block_id("bleached_wood");
        let tin = block_id("tin");
        let wood = block_id("bleached_wood");
        let y = (TOWN_GROUND + 1) as f32;

        // Barrels and crates on the boardwalks, by the doors. The east row's
        // boardwalk moved with the front line (D94), and its barrels moved
        // with it.
        for (x, z) in [
            (30.4f32, 20.4f32),
            (30.5, 21.3),
            (30.4, 40.6),
            (40.6, 26.4),
            (40.5, 41.6),
            (40.6, 60.4),
        ] {
            self.span(
                [x - 0.35, y, z - 0.35],
                [x + 0.35, y + 0.95, z + 0.35],
                bleached,
            );
            self.span(
                [x - 0.37, y + 0.3, z - 0.37],
                [x + 0.37, y + 0.38, z + 0.37],
                tin,
            );
            self.span(
                [x - 0.37, y + 0.62, z - 0.37],
                [x + 0.37, y + 0.7, z + 0.37],
                tin,
            );
        }
        for (x, z) in [(31.4f32, 34.5f32), (40.6, 49.5), (30.5, 62.6)] {
            self.span([x - 0.4, y, z - 0.4], [x + 0.4, y + 0.8, z + 0.4], plank);
            self.span(
                [x - 0.4, y + 0.8, z - 0.4],
                [x + 0.4, y + 0.86, z + 0.4],
                plank,
            );
        }

        // The wagon, parked on the street where the street camera reads it
        // (D101): reading 09's wagon sits in its lower-left foreground, on
        // the street and not against a building, and the street camera
        // stands on the midline (x=36, D94) at z=50 looking north. So the
        // wagon stands ahead of that camera, on the east wheel track — the
        // rut column at x=37.5 that weathering.rs cuts — with the worn ruts
        // running right up to its wheels. A bed on four wheels.
        let wx = 37.5f32;
        let (wz0, wz1) = (55.5f32, 58.7f32);
        self.span([wx - 0.8, y + 0.75, wz0], [wx + 0.8, y + 1.0, wz1], plank);
        self.span([wx - 0.8, y + 1.0, wz0], [wx - 0.72, y + 1.45, wz1], plank);
        self.span([wx + 0.72, y + 1.0, wz0], [wx + 0.8, y + 1.45, wz1], plank);
        self.span(
            [wx - 0.8, y + 1.0, wz0],
            [wx + 0.8, y + 1.45, wz0 + 0.08],
            plank,
        );
        self.span(
            [wx - 0.8, y + 1.0, wz1 - 0.08],
            [wx + 0.8, y + 1.45, wz1],
            plank,
        );
        // The tongue points back down the street, towards the camera, so the
        // frame carries it: an unhitched wagon with its shaft leading out of
        // the bed reads as a wagon from behind, where a tongue on the far end
        // is hidden by the bed itself. It wears the bed's own dark plank, not
        // bleached wood: the road is pale dust (#dcc09a) and alkali hardpan
        // (#e2d0b2), and a pale pole on a pale road is invisible at street
        // distance — the crop read of the first shot proved it.
        self.span(
            [wx - 0.06, y + 0.7, wz0 - 2.2],
            [wx + 0.06, y + 0.8, wz0],
            plank,
        );
        // The stance is wide enough that the wheels stand clear of the bed's
        // silhouette: edge-on from the street, a wheel that does not reach
        // past the bed reads as part of the undercarriage, not as a wheel.
        for (sx, sz) in [(-0.92f32, 0.5f32), (0.92, 0.5), (-0.92, 2.7), (0.92, 2.7)] {
            self.wheel(wx + sx, y + 0.5, wz0 + sz);
        }

        // The wagon's cargo, spilled at the kerb: a readable cluster of
        // crate and barrel between the street camera and the wagon (D101).
        // Reading 09's clutter sits along the left-hand storefronts; the
        // street camera's left is the street's east side, so the cluster
        // stands at the east kerb, in the sun on the worn road's edge,
        // where the camera reads it — and its boxes stay west of x=39.3 so
        // the fallen sign's boardwalk lane (x=40.5, weathering.rs) does not
        // count them as occupied.
        let (kx, kz) = (39.0f32, 53.2f32);
        self.span(
            [kx - 0.4, y, kz - 0.4],
            [kx + 0.4, y + 0.8, kz + 0.4],
            plank,
        );
        self.span(
            [kx - 0.4, y + 0.8, kz - 0.4],
            [kx + 0.4, y + 0.86, kz + 0.4],
            plank,
        );
        // A smaller crate stacked on the big one, off-centre, so the stack
        // reads as worked cargo and not as a moulded block.
        self.span(
            [kx - 0.34, y + 0.86, kz - 0.3],
            [kx + 0.14, y + 1.34, kz + 0.18],
            plank,
        );
        // And a barrel beside it, in the boardwalk barrels' own vocabulary:
        // bleached staves wearing two tin hoops.
        // The barrel's staves wear the dark plank, not the boardwalk barrels'
        // bleached wood: on the boardwalk the pale staves read against dark
        // planks, but on the pale road they vanish — the first shot's crop
        // read found no barrel. The tin hoops band a dark stave.
        let (bx, bz) = (38.9f32, 54.6f32);
        self.span(
            [bx - 0.35, y, bz - 0.35],
            [bx + 0.35, y + 0.95, bz + 0.35],
            plank,
        );
        self.span(
            [bx - 0.37, y + 0.3, bz - 0.37],
            [bx + 0.37, y + 0.38, bz + 0.37],
            tin,
        );
        self.span(
            [bx - 0.37, y + 0.62, bz - 0.37],
            [bx + 0.37, y + 0.7, bz + 0.37],
            tin,
        );

        // A corral behind the sheriff's: posts and two rails. It stands clear
        // of the west boardwalk, which moved out with the front line (D94).
        let (cx0, cx1, cz0, cz1) = (20.5f32, 27.5f32, 72.5f32, 82.5f32);
        let mut posts: Vec<(f32, f32)> = Vec::new();
        for i in 0..4 {
            let t = i as f32 / 4.0;
            posts.push((cx0 + (cx1 - cx0) * t, cz0));
            posts.push((cx0 + (cx1 - cx0) * t, cz1));
            posts.push((cx0, cz0 + (cz1 - cz0) * t));
            posts.push((cx1, cz0 + (cz1 - cz0) * t));
        }
        for (px, pz) in posts {
            // Recorded for the weathering pass: a settled post is a post
            // whose foot has gone into the ground.
            let at = self.plan.boxes.len();
            self.span(
                [px - 0.09, y, pz - 0.09],
                [px + 0.09, y + 1.3, pz + 0.09],
                wood,
            );
            self.plan.corral_posts.push(self.plan.boxes[at]);
        }
        for rail_y in [y + 0.55, y + 1.05] {
            // Recorded for the weathering pass: the rails sag between their
            // posts, and only the builder knows which boxes are rails.
            let at = self.plan.boxes.len();
            self.span(
                [cx0, rail_y, cz0 - 0.05],
                [cx1, rail_y + 0.1, cz0 + 0.05],
                wood,
            );
            self.plan.corral_rails.push(self.plan.boxes[at]);
            let at = self.plan.boxes.len();
            self.span(
                [cx0, rail_y, cz1 - 0.05],
                [cx1, rail_y + 0.1, cz1 + 0.05],
                wood,
            );
            self.plan.corral_rails.push(self.plan.boxes[at]);
            let at = self.plan.boxes.len();
            self.span(
                [cx0 - 0.05, rail_y, cz0],
                [cx0 + 0.05, rail_y + 0.1, cz1],
                wood,
            );
            self.plan.corral_rails.push(self.plan.boxes[at]);
            let at = self.plan.boxes.len();
            self.span(
                [cx1 - 0.05, rail_y, cz0],
                [cx1 + 0.05, rail_y + 0.1, cz1],
                wood,
            );
            self.plan.corral_rails.push(self.plan.boxes[at]);
        }

        // Two lamps where the street leaves town to the south: a post and an
        // amber box, both boxes, so nothing hangs in the air.
        let amber = block_id("lamp");
        for x in [STREET_X0 - 1, STREET_X1 + 1] {
            let lx = x as f32 + 0.5;
            let lz = (STREET_Z0 - 1) as f32 + 0.5;
            self.span([lx - 0.1, y, lz - 0.1], [lx + 0.1, y + 2.6, lz + 0.1], wood);
            self.span(
                [lx - 0.2, y + 2.6, lz - 0.2],
                [lx + 0.2, y + 3.0, lz + 0.2],
                amber,
            );
        }
    }

    /// A wheel: three boxes make an octagon, which is the roundest thing a
    /// list of axis-aligned boxes can be. The wheel's axle runs along x.
    fn wheel(&mut self, x: f32, y: f32, z: f32) {
        // The rim wears the dark plank, not bleached wood: the wheel stands
        // against the pale road, and a pale rim on pale dust reads as part of
        // the undercarriage shadow, not as a wheel (measured, not guessed —
        // the first shot's crop read called the bleached rims "support pieces").
        let wood = block_id("plank");
        let tin = block_id("tin");
        // The rim is a hair thicker than a bare slab: at street distance an
        // edge-on wheel that is too thin disappears into the bed's shadow.
        for (half, thick) in [(0.5f32, 0.42f32), (0.42, 0.5), (0.35, 0.35)] {
            self.span(
                [x - 0.08, y - half, z - thick],
                [x + 0.08, y + half, z + thick],
                wood,
            );
        }
        self.span(
            [x - 0.12, y - 0.09, z - 0.09],
            [x + 0.12, y + 0.09, z + 0.09],
            tin,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet, VecDeque};

    /// The tested seed. The town's plan is a function of its seed alone —
    /// the weathering included — so every test below reads one weathered
    /// town, and the seed-sweep tests at the bottom read the others.
    const TEST_SEED: u64 = 20261207;

    fn town() -> TownPlan {
        Town::new(20261207).plan().clone()
    }

    /// The town's ladder of standing (D141, roadmap F5): the standing board is
    /// built, and it wears all five struck badges exactly once each. A rank
    /// worn twice would read as a mistake, and a rank missing would leave a
    /// hole in the ladder — the one thing a ladder cannot have.
    #[test]
    fn the_standing_board_wears_the_whole_ladder() {
        let plan = town();
        let ranks = [
            block_id("rank_outlaw"),
            block_id("rank_suspect"),
            block_id("rank_stranger"),
            block_id("rank_citizen"),
            block_id("rank_friend"),
        ];
        for (i, rank) in ranks.iter().enumerate() {
            let worn: Vec<&DetailBox> = plan.boxes.iter().filter(|b| b.material == *rank).collect();
            assert_eq!(worn.len(), 1, "rank {} is worn {} times", i, worn.len());
            // On the standing board's street side, a whole block square, and
            // north of the notice board so the two read as a pair.
            let b = worn[0];
            assert!(
                (b.centre[0] - (STANDING_X + 0.135)).abs() < 0.01,
                "rank {} is not on the standing board's face",
                i
            );
            assert!(
                (b.size[1] - 1.0).abs() < 0.01 && (b.size[2] - 1.0).abs() < 0.01,
                "rank {} is not a whole block square",
                i
            );
            assert!(
                b.centre[2] > BOARD_Z + 2.0,
                "rank {} sits on the notice board, not beside it",
                i
            );
        }
        // Worst standing south, best standing north: the row is a ladder and
        // not five equals. The plan is built in ladder order, so the z of each
        // rank has to rise with its index.
        let zs: Vec<f32> = ranks
            .iter()
            .map(|r| plan.boxes.iter().find(|b| b.material == *r).unwrap().centre[2])
            .collect();
        assert!(
            zs.windows(2).all(|w| w[0] < w[1]),
            "the ladder is not in order: {zs:?}"
        );
    }

    fn block_map(plan: &TownPlan) -> HashMap<(i32, i32, i32), BlockId> {
        let mut m = HashMap::new();
        for p in &plan.blocks {
            m.insert((p.x, p.y, p.z), p.block);
        }
        m
    }

    /// What the plan leaves at a cell. The plan is a list of placements, so
    /// a cell it never mentions is air — which is what the country puts
    /// there anyway, because the town only ever stands on its own pad.
    fn block_at(map: &HashMap<(i32, i32, i32), BlockId>, cell: (i32, i32, i32)) -> BlockId {
        map.get(&cell).copied().unwrap_or(0)
    }

    #[test]
    fn the_town_is_the_same_every_time_it_is_built() {
        assert_eq!(town(), town());
    }

    #[test]
    fn every_building_stands_on_the_front_line() {
        // The relationship the whole read depends on: the fronts of the two
        // rows face each other across the street, at a fixed distance.
        let plan = town();
        assert!(
            plan.buildings.len() >= 8,
            "only {} buildings",
            plan.buildings.len()
        );
        for b in &plan.buildings {
            let expected = match b.side {
                Side::West => WEST_FRONT,
                Side::East => EAST_FRONT,
            };
            assert_eq!(b.front_x(), expected, "{} is off the front line", b.name);
        }
        // And nothing built stands in the street itself.
        let map = block_map(&plan);
        for z in STREET_Z0..=STREET_Z1 {
            for x in STREET_X0..=STREET_X1 {
                for y in (TOWN_GROUND + 1)..=(TOWN_GROUND + 6) {
                    assert!(
                        !map.contains_key(&(x, y, z)),
                        "something stands in the street at {x},{y},{z}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_sun_side_row_rakes_the_street_and_does_not_fill_it() {
        // D94, tightened by D103: reading 09's street is mostly sunlit,
        // with thin shadow bands crossing it. The one low sun (rule 4, 30
        // degrees out of the west) throws a shadow 1.476 blocks east for
        // every block a roof stands above the road — so the sun-side row's
        // front line and roof height are the lever: D102 measured the old
        // 27 front line laying a wedge across a quarter of the road, and
        // D103 set the row back to 24, where every shadow's edge lands at
        // 32.4 — touching the road's west kerb and no further. Each shadow
        // must still fall short of the far boardwalk, and must cover no more
        // than a quarter of the street's width, or the wedge is back. The
        // tall false fronts stand on the far side, where their shadows fall
        // away from the road.
        //
        // 1.476 is the sun's own geometry: `Sun::default`'s direction
        // [-0.62, 0.42, 0.36] normalised is [-0.746, 0.505, 0.433], so a ray
        // runs 0.746/0.505 ≈ 1.476 blocks east for every block it climbs —
        // the same constant the mesher and the preview carry. A roof's silhouette is
        // its topmost block's *top face*, and the road's surface is the top
        // of `TOWN_GROUND`; the shadow is cut by the front wall's street-side
        // face, one block east of `WEST_FRONT`.
        const REACH_PER_BLOCK: f32 = 1.476;
        let plan = town();
        // The topmost solid block of a building: the parapet when it rises
        // above the roof, else the roof itself (a parapet of 0 or 1 sits at
        // roof level and adds no height).
        let top_block = |b: &Building| {
            if b.parapet >= 2 {
                b.roof_y + b.parapet - 1
            } else {
                b.roof_y
            }
        };
        for b in &plan.buildings {
            let height_above_road = top_block(b) - TOWN_GROUND;
            match b.side {
                Side::West => {
                    // The shadow edge, measured east from the front wall's
                    // street-side face.
                    let edge = (WEST_FRONT + 1) as f32 + REACH_PER_BLOCK * height_above_road as f32;
                    // It must land on the street and stop short of the far
                    // boardwalk: the street is the concept's sunlit surface,
                    // and a shadow that reaches the far walk has filled it.
                    assert!(
                        edge < WALK_E0 as f32,
                        "{}'s shadow reaches {:.1}, past the far boardwalk at {} — \
                         the street is a trench, not a raked surface",
                        b.name,
                        edge,
                        WALK_E0
                    );
                    // And the kerb-touch, not the wedge (D103): reading 09's
                    // buildings' shadows "only touch the road's edges rather
                    // than forming large wedges across the roadway". The
                    // shadow may cover at most a quarter of the street's
                    // width — one kerb cell and a little — or the wedge is
                    // back and the street reads dark-plum again.
                    let street = (STREET_X1 - STREET_X0 + 1) as f32;
                    let covered = (edge - STREET_X0 as f32).max(0.0);
                    assert!(
                        covered <= 0.25 * street,
                        "{}'s shadow covers {:.1} of the street's {} blocks",
                        b.name,
                        covered,
                        street
                    );
                }
                Side::East => {
                    // The far side may be tall: its shadow falls east, away
                    // from the road, and its front wears the sun.
                    let _ = height_above_road;
                }
            }
        }
        // And the scale hierarchy points the right way (rule 3): the town's
        // tall mass stands on the far side, so the silhouette over the
        // street is the lit row, not the shadowing one.
        let tallest = |side: Side| {
            plan.buildings
                .iter()
                .filter(|b| b.side == side)
                .map(top_block)
                .max()
                .unwrap()
        };
        assert!(
            tallest(Side::East) > tallest(Side::West),
            "the tall false fronts belong on the far side of the sun"
        );
    }

    #[test]
    fn the_street_is_a_road_and_the_walks_are_planks() {
        let plan = town();
        let map = block_map(&plan);
        let road = block_id("road_dust");
        let hardpan = block_id("hardpan");
        let plank = block_id("plank");
        // The road is road dust worn through to the alkali hardpan where
        // the wheels and hooves have cut it (rule 5) — and nothing else.
        let mut worn = 0;
        for z in STREET_Z0..=STREET_Z1 {
            for x in STREET_X0..=STREET_X1 {
                match map.get(&(x, TOWN_GROUND, z)) {
                    Some(&b) if b == road => {}
                    Some(&b) if b == hardpan => worn += 1,
                    other => panic!("the road has a hole at {x},{z}: {other:?}"),
                }
            }
        }
        assert!(
            worn > 0,
            "the road is pristine: no hoof-and-boot wear at seed {TEST_SEED}"
        );
        for z in WALK_Z0..=WALK_Z1 {
            for x in [WALK_W0, WALK_W1, WALK_E0, WALK_E1] {
                assert_eq!(
                    map.get(&(x, TOWN_GROUND, z)),
                    Some(&plank),
                    "the walk breaks at {x},{z}"
                );
            }
        }
    }

    #[test]
    fn a_building_is_hollow_with_a_door_you_can_walk_through() {
        let plan = town();
        let map = block_map(&plan);
        for b in &plan.buildings {
            let inside = ((b.x0() + b.x1()) / 2, TOWN_GROUND + 1, (b.z0 + b.z1) / 2);
            assert_eq!(block_at(&map, inside), 0, "{} is not hollow", b.name);
            for cell in b.door_cells() {
                assert_eq!(block_at(&map, cell), 0, "{}'s door is closed", b.name);
            }
            // The wall above the door is still wall.
            assert!(
                map.contains_key(&(b.front_x(), TOWN_GROUND + 1 + b.door_height, b.door_z)),
                "{} has no wall over its door",
                b.name
            );
        }
    }

    #[test]
    fn the_saloon_wears_its_own_room() {
        // The saloon's kit (D142, roadmap F6): the bar against the back
        // wall, the eight bays of back bar wearing the hero overlay's
        // slices, the poker table, the lanterns — and the generic counter
        // gone from the saloon, though the store keeps its own.
        let plan = town();
        let saloon = plan
            .buildings
            .iter()
            .find(|b| b.name == "saloon")
            .expect("the saloon");
        let ground = (TOWN_GROUND + 1) as f32;
        let back = saloon.back_x() as f32;
        let out = saloon.side.outward() as f32;
        let in_room = |bx: &DetailBox| {
            let dx = (bx.centre[0] - back) * out;
            dx > 0.2
                && dx < 6.5
                && bx.centre[2] > saloon.z0 as f32 - 1.0
                && bx.centre[2] < saloon.z1 as f32 + 1.0
        };
        let boxes: Vec<&DetailBox> = plan.boxes.iter().filter(|b| in_room(b)).collect();

        // The eight bays, one per slice, none repeated.
        let mut bays = Vec::new();
        for i in 0..8 {
            let mat = block_id(&format!("backbar_{i}"));
            let found: Vec<&&DetailBox> = boxes.iter().filter(|b| b.material == mat).collect();
            assert_eq!(
                found.len(),
                1,
                "backbar_{i} is worn {found:?} times in the room"
            );
            bays.push(found[0].centre[2]);
        }
        bays.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in bays.windows(2) {
            assert!(
                (pair[1] - pair[0]) > 0.5,
                "two back bar bays stand on top of each other: {bays:?}"
            );
        }

        // The bar top: a long thin bleached run along the back wall.
        assert!(
            boxes.iter().any(|b| b.material == block_id("bleached_wood")
                && b.size[1] < 0.2
                && b.size[2] > 7.0
                && (b.centre[0] - back) * out < 2.5),
            "the saloon has no bar top"
        );
        // The poker table: the felt top, mid-room.
        assert!(
            boxes.iter().any(|b| b.material == block_id("field")
                && b.size[0] > 1.2
                && b.size[2] > 1.2
                && b.size[1] < 0.2),
            "the saloon has no poker table"
        );
        // Two lanterns: an amber box and an iron rod reaching the rafters,
        // twice over.
        let lamps = boxes
            .iter()
            .filter(|b| {
                b.material == block_id("lamp") && b.centre[1] > ground + 2.0 && b.size[0] > 0.2
            })
            .count();
        assert_eq!(lamps, 2, "the saloon hangs {lamps} lanterns, not two");
        assert!(
            boxes
                .iter()
                .filter(|b| b.material == block_id("plank")
                    && b.size[0] < 0.1
                    && b.size[1] > 1.0
                    && b.centre[1] > ground + 2.5)
                .count()
                >= 2,
            "the lanterns hang from no rods"
        );

        // The generic counter is gone from the saloon: its plank box ran the
        // room's whole length (nine blocks), and nothing in the kit does.
        assert!(
            !boxes
                .iter()
                .any(|b| b.material == block_id("plank") && b.size[2] > 8.5),
            "the saloon still wears the generic counter"
        );
        // …while the general store keeps its own.
        let store = plan
            .buildings
            .iter()
            .find(|b| b.name == "general store")
            .expect("the store");
        let store_cx = store.back_x() as f32 + store.side.outward() as f32 * 2.5;
        assert!(
            plan.boxes.iter().any(|b| b.material == block_id("plank")
                && (b.centre[0] - store_cx).abs() < 0.6
                && b.centre[2] > store.z0 as f32
                && b.centre[2] < store.z1 as f32),
            "the general store lost its counter"
        );

        // The kit stands in the room's air: the door's opening stays open,
        // and no kit box stands in it.
        let map = block_map(&plan);
        for cell in saloon.door_cells() {
            assert_eq!(block_at(&map, cell), 0, "the saloon's door is closed");
            let c = [
                cell.0 as f32 + 0.5,
                cell.1 as f32 + 0.5,
                cell.2 as f32 + 0.5,
            ];
            assert!(
                !boxes
                    .iter()
                    .any(|b| (b.centre[0] - c[0]).abs() < b.size[0] * 0.5
                        && (b.centre[1] - c[1]).abs() < b.size[1] * 0.5
                        && (b.centre[2] - c[2]).abs() < b.size[2] * 0.5),
                "a kit box stands in the saloon's doorway at {cell:?}"
            );
        }
    }

    #[test]
    fn every_door_can_be_walked_to_from_the_street() {
        // The test that stops a town from being a picture: from the south end
        // of the street, on foot, at ground level, every doorstep is
        // reachable without jumping.
        let plan = town();
        let map = block_map(&plan);
        let solid = |x: i32, y: i32, z: i32| map.get(&(x, y, z)).copied().unwrap_or(0) != 0;
        let walkable = |x: i32, z: i32| {
            solid(x, TOWN_GROUND, z)
                && !solid(x, TOWN_GROUND + 1, z)
                && !solid(x, TOWN_GROUND + 2, z)
        };
        let start = (STREET_X0 + 2, STREET_Z0);
        assert!(
            walkable(start.0, start.1),
            "the street's south end is not walkable"
        );

        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
        seen.insert(start);
        queue.push_back(start);
        while let Some((x, z)) = queue.pop_front() {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if !(PAD_X0..=PAD_X1).contains(&nx) || !(PAD_Z0..=PAD_Z1).contains(&nz) {
                    continue;
                }
                if seen.contains(&(nx, nz)) || !walkable(nx, nz) {
                    continue;
                }
                seen.insert((nx, nz));
                queue.push_back((nx, nz));
            }
        }
        for b in &plan.buildings {
            let (dx, _, dz) = b.doorstep();
            assert!(
                seen.contains(&(dx, dz)),
                "the doorstep of {} is not reachable on foot",
                b.name
            );
            // And through the door, into the building.
            let (fx, _, fz) = b.door_cells()[0];
            assert!(seen.contains(&(fx, fz)), "you cannot walk into {}", b.name);
        }
        // The water tower's foot is reachable too: it closes the street, so
        // the street has to arrive at it.
        let tower = plan.tower.expect("the town has a water tower");
        assert!(
            seen.contains(&(tower.x0, tower.z0 - 1)),
            "the street does not reach the water tower"
        );
    }

    #[test]
    fn every_porch_stands_against_its_own_building() {
        // The porch slab is blocks (D94's lesson: a projecting element
        // casts, and only blocks cast), and it is held to the three things
        // the box version got wrong: it must touch its own wall — no slot
        // of open sky between roof and wall — stop at the kerb, and span
        // its own building, not the neighbour's. The posts must stand under
        // the slab and clear of the hitching rails at the road's edge.
        let plan = town();
        let map = block_map(&plan);
        let tin = block_id("tin");
        let y = TOWN_GROUND + 4;
        for b in &plan.buildings {
            if !b.porch {
                continue;
            }
            let out = b.side.outward();
            let front = b.front_x();
            // The slab: two cells deep — the one beside the wall and the
            // one at the kerb — with a block of overhang at each end.
            for dx in [out, out * 2] {
                for z in (b.z0 - 1)..=(b.z1 + 1) {
                    assert_eq!(
                        block_at(&map, (front + dx, y, z)),
                        tin,
                        "{}'s porch slab is missing at {},{},{}",
                        b.name,
                        front + dx,
                        y,
                        z
                    );
                }
            }
            // It touches its own wall: the cell beside the front wall is
            // slab, so no slot opens between the roof and the wall (the
            // box version stopped a block short and left one).
            assert_eq!(
                block_at(&map, (front + out, y, b.door_z)),
                tin,
                "{}'s porch does not touch its own wall",
                b.name
            );
            // It stops at the kerb: the road's edge cell at slab height is
            // air, so the slab never reaches over the road.
            assert_eq!(
                block_at(&map, (front + out * 3, y, b.door_z)),
                0,
                "{}'s porch reaches past the kerb onto the road",
                b.name
            );
            // And it spans its own building, not the neighbour's: one block
            // of overhang either end, air beyond. The check is one block
            // past each end, not the whole walk — the next building's own
            // porch slab stands in the gap between them (D94's front lines
            // put the rows a fixed distance apart, and the porches meet the
            // kerb on both sides).
            for z in [b.z0 - 2, b.z1 + 2] {
                assert_eq!(
                    block_at(&map, (front + out, y, z)),
                    0,
                    "{}'s porch runs past its own z-range at {}",
                    b.name,
                    z
                );
            }
            // The posts: under the slab's kerb-side edge, and clear of the
            // hitching rails that stand at the road's edge.
            let px = front as f32 + out as f32 * 1.5;
            let posts: Vec<&DetailBox> = plan
                .boxes
                .iter()
                .filter(|bx| {
                    (bx.centre[0] - px).abs() < 0.01
                        && (bx.size[1] - 3.0).abs() < 0.01
                        && bx.centre[2] > b.z0 as f32
                        && bx.centre[2] < b.z1 as f32 + 1.0
                })
                .collect();
            assert!(
                posts.len() >= 3,
                "{} has {} porch posts under its slab",
                b.name,
                posts.len()
            );
            for p in &posts {
                // Under the slab: the slab's two cells run from the wall
                // face to the kerb — x in [front, front+3·out] turned into
                // a lo..hi — and the post stands inside that.
                let (lo, hi) = if out > 0 {
                    ((front + 1) as f32, (front + 3) as f32)
                } else {
                    ((front - 2) as f32, front as f32)
                };
                assert!(
                    p.centre[0] >= lo.min(hi) && p.centre[0] <= lo.max(hi),
                    "{}'s porch post at {} does not stand under its slab",
                    b.name,
                    p.centre[0]
                );
                // Clear of every hitching rail: the rail bar stands at the
                // road's edge, the post a block further out.
                for h in &plan.hitching {
                    let z_overlap =
                        p.centre[2] + 0.12 > h.z0 - 0.2 && p.centre[2] - 0.12 < h.z1 + 0.2;
                    assert!(
                        (p.centre[0] - h.x).abs() > 0.5 || !z_overlap,
                        "{}'s porch post intersects the hitching rail at {},{}",
                        b.name,
                        h.x,
                        p.centre[2]
                    );
                }
            }
        }
    }

    #[test]
    fn the_store_sign_is_painted_and_reads_in_order() {
        // D136, roadmap F1: the general store's board is the painted hero
        // overlay, sliced six ways — one tile per block of the board — so
        // the name reads once, edge to edge, and no weathering pass takes it
        // down (a painted board is not on `plan.signs`).
        let plan = town();
        let store = plan
            .buildings
            .iter()
            .find(|b| b.name == "general store")
            .expect("the general store is in the town");
        assert!(store.painted_sign);
        // The six slices stand where the one board would have stood: ¼
        // proud of the false front, one block tall, six blocks wide, in the
        // order the street reads them (slice 0 at the south end).
        let out = store.side.outward() as f32;
        let x = store.face_x();
        let mut slices: Vec<&DetailBox> = Vec::new();
        for i in 0..6u16 {
            let mat = block_id(&format!("store_sign_{i}"));
            let found: Vec<&DetailBox> =
                plan.boxes.iter().filter(|bx| bx.material == mat).collect();
            assert_eq!(found.len(), 1, "slice {i} is missing or stands twice");
            let bx = found[0];
            assert!((bx.centre[0] - (x + out * 0.125)).abs() < 0.01);
            assert!((bx.size[0] - 0.25).abs() < 0.01);
            assert!((bx.size[1] - 1.0).abs() < 0.01);
            assert!((bx.size[2] - 1.0).abs() < 0.01);
            slices.push(bx);
        }
        let mut zs: Vec<f32> = slices.iter().map(|bx| bx.centre[2]).collect();
        // Slice 0 stands at the north end: the camera's right is
        // cross(forward, up) = −z for a viewer facing the west row, so the
        // band's first letters belong at the board's largest z.
        let north = zs.iter().cloned().fold(f32::MIN, f32::max);
        assert!((slices[0].centre[2] - north).abs() < 0.01);
        zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // The slices stand edge to edge: each block next to the next.
        for w in zs.windows(2) {
            assert!(
                (w[1] - w[0] - 1.0).abs() < 0.01,
                "the slices do not stand edge to edge"
            );
        }
        // The whole band spans six blocks, centred on the door.
        let lo = zs[0] - 0.5;
        let hi = zs[5] + 0.5;
        assert!((hi - lo - 6.0).abs() < 0.01);
        assert!(((lo + hi) * 0.5 - (store.door_z as f32 + 0.5)).abs() < 0.01);
        // And the painted board is not a candidate for the fallen-sign
        // weathering: `plan.signs` holds only the plain boards.
        for (bi, _) in &plan.signs {
            assert_ne!(plan.buildings[*bi].name, "general store");
        }
    }

    #[test]
    fn the_sign_stands_off_its_wall_on_brackets() {
        // Reading 10's sign band projects from the false front on joinery:
        // the board stands ¼ proud, and two brackets hang it under its ends.
        // Where a porch slab stands below, the board and its brackets keep
        // clear of the slab's top — the porch and the sign are both part of
        // the same storefront, and they may not interpenetrate.
        let plan = town();
        for (bi, board) in &plan.signs {
            let b = &plan.buildings[*bi];
            let out = b.side.outward() as f32;
            let x = b.face_x();
            // The board's wall-side face lies on the false front, and it
            // projects ¼ from it.
            let wall_edge = if out > 0.0 {
                board.centre[0] - board.size[0] * 0.5
            } else {
                board.centre[0] + board.size[0] * 0.5
            };
            assert!(
                (wall_edge - x).abs() < 0.01,
                "{}'s sign does not stand on its own wall",
                b.name
            );
            assert!(
                (board.size[0] - 0.25).abs() < 0.01,
                "{}'s sign board is {:.2} deep, not ¼",
                b.name,
                board.size[0]
            );
            // Two brackets under the board's ends: they overlap the board's
            // underside, hang below it, and stand on the wall's own plane.
            let brackets: Vec<&DetailBox> = plan
                .boxes
                .iter()
                .filter(|bx| {
                    bx.material == board.material
                        && (bx.size[0] - 0.2).abs() < 0.01
                        && (bx.size[1] - 0.1).abs() < 0.01
                        && (bx.size[2] - 0.1).abs() < 0.01
                        && (bx.centre[1] - (board.centre[1] - 0.52)).abs() < 0.01
                        && bx.centre[2] > board.centre[2] - board.size[2] * 0.5
                        && bx.centre[2] < board.centre[2] + board.size[2] * 0.5
                        // On *this* board's wall: the rows' signs share a
                        // y and overlap in z across the street, so the x
                        // is what tells one sign's brackets from another's.
                        && (bx.centre[0] - out * 0.1 - x).abs() < 0.01
                })
                .collect();
            assert_eq!(
                brackets.len(),
                2,
                "{}'s sign has {} brackets under it",
                b.name,
                brackets.len()
            );
            for br in &brackets {
                let top = br.centre[1] + br.size[1] * 0.5;
                let bottom = board.centre[1] - board.size[1] * 0.5;
                assert!(
                    top > bottom,
                    "{}'s sign bracket meets the board face-to-face",
                    b.name
                );
                // Where a porch stands, the bracket keeps clear of the
                // slab's top face.
                if b.porch {
                    let slab_top = (TOWN_GROUND + 5) as f32;
                    assert!(
                        br.centre[1] - br.size[1] * 0.5 > slab_top,
                        "{}'s sign bracket is buried in its porch slab",
                        b.name
                    );
                }
                // Where a storefront shelf stands, the board keeps clear of
                // the shelf's top face — the shelf and the sign are both
                // part of the same storefront and may not meet face-to-face.
                if b.wears_storefront_shelf() {
                    let shelf_top = (TOWN_GROUND + 4) as f32 + QUARTER;
                    assert!(
                        board.centre[1] - board.size[1] * 0.5 > shelf_top,
                        "{}'s sign meets its storefront shelf face-to-face",
                        b.name
                    );
                }
            }
        }
    }

    #[test]
    fn a_hitching_rail_stands_at_the_kerb_in_front_of_a_building() {
        let plan = town();
        assert!(plan.hitching.len() >= 2, "the town has no hitching rail");
        for h in &plan.hitching {
            let building = plan
                .buildings
                .iter()
                .find(|b| b.name == h.building)
                .unwrap_or_else(|| panic!("the rail at {} names no building", h.z0));
            // At the kerb: on the road's edge, not on the walk and not in
            // the middle of the road.
            let on_road = h.x >= STREET_X0 as f32 && h.x <= STREET_X1 as f32 + 1.0;
            assert!(on_road, "the rail is not at the kerb");
            // In front of its building.
            assert!(
                h.z0 >= building.z0 as f32 && h.z1 <= building.z1 as f32 + 1.0,
                "the rail for {} is not in front of it",
                building.name
            );
            // And the rail itself is a box that spans its two posts.
            // Both rails on a side stand at the same x, so the bar has to be
            // found by its z as well or the saloon's bar answers for the
            // general store's.
            let rail = plan
                .boxes
                .iter()
                .find(|bx| {
                    (bx.centre[0] - h.x).abs() < 0.01
                        && bx.size[2] > (h.z1 - h.z0)
                        && (bx.centre[1] - (TOWN_GROUND + 2) as f32).abs() < 0.5
                        && bx.centre[2] > h.z0 - 1.0
                        && bx.centre[2] < h.z1 + 1.0
                })
                .expect("the rail has no bar");
            assert!(
                (rail.centre[2] - (h.z0 + h.z1) * 0.5).abs() < 0.01,
                "the bar for {} runs z {:.2}..{:.2}, but its posts stand at {} and {}",
                building.name,
                rail.centre[2] - rail.size[2] * 0.5,
                rail.centre[2] + rail.size[2] * 0.5,
                h.z0,
                h.z1
            );
        }
    }

    #[test]
    fn the_telegraph_line_is_continuous() {
        let plan = town();
        // One wire per insulator per span, and every span is closed: the
        // wire that leaves a pole arrives at the next one.
        assert_eq!(plan.wires.len(), (POLES.len() - 1) * 2);
        for pair in POLES.windows(2) {
            let (za, zb) = (pair[0] as f32 + 0.5, pair[1] as f32 + 0.5);
            for dx in [-0.42f32, 0.42] {
                assert!(
                    plan.wires
                        .iter()
                        .any(|w| (w.0 - (POLE_X + dx)).abs() < 1e-4 && w.2 == za && w.3 == zb),
                    "the line breaks between {za} and {zb}"
                );
            }
        }
        // The line runs the whole street, and leaves town at both ends.
        assert!(POLES.first().unwrap() < &STREET_Z0);
        assert!(POLES.last().unwrap() > &STREET_Z1);
        // The poles stand on the boardwalk, clear of the front line.
        for z in POLES {
            let pole = plan
                .boxes
                .iter()
                .find(|bx| {
                    (bx.centre[0] - POLE_X).abs() < 0.01
                        && (bx.centre[2] - (z as f32 + 0.5)).abs() < 0.01
                        && bx.size[1] > 5.0
                })
                .unwrap_or_else(|| panic!("no pole at z={z}"));
            assert!(pole.centre[0] - pole.size[0] * 0.5 >= WEST_FRONT as f32 + 1.0 - 1e-4);
        }
    }

    #[test]
    fn the_water_tower_stands_at_the_end_of_the_street() {
        let plan = town();
        let t = plan.tower.expect("the town has a water tower");
        // It closes the street: directly north of the road's north end.
        assert_eq!(t.z0, STREET_Z1 + 1);
        assert!(t.x0 <= STREET_X0 && t.x1 >= STREET_X0);
        // The tank is blocks, above the legs.
        let map = block_map(&plan);
        let plank = block_id("plank");
        for x in t.x0..=t.x1 {
            for z in t.z0..=t.z1 {
                assert_eq!(map.get(&(x, t.tank_top, z)), Some(&plank));
                // And the space under the tank is open, so you can walk under
                // it and see the legs.
                assert_eq!(map.get(&(x, TOWN_GROUND + 2, z)), None);
            }
        }
        // Four legs reach the ground.
        let legs = plan
            .boxes
            .iter()
            .filter(|bx| {
                bx.centre[0] >= t.x0 as f32
                    && bx.centre[0] <= t.x1 as f32 + 1.0
                    && bx.centre[2] >= t.z0 as f32
                    && bx.centre[2] <= t.z1 as f32 + 1.0
                    && bx.size[1] > 6.0
            })
            .count();
        assert_eq!(legs, 4, "the tower stands on {legs} legs");
    }

    #[test]
    fn the_tower_center_is_the_water_tower_middle() {
        // Phase 2, F2: the board's reach job measures a rider's arrival
        // against TOWER_CENTER. The constant is held to the built tower —
        // the tank's own middle, cell-wise — so the job can never point at
        // a place the tower does not stand.
        let plan = town();
        let t = plan.tower.expect("the town has a water tower");
        let cx = (t.x0 + t.x1 + 1) as f32 / 2.0;
        let cz = (t.z0 + t.z1 + 1) as f32 / 2.0;
        assert_eq!(
            TOWER_CENTER[0], cx,
            "the center is not the tower's middle in x"
        );
        assert_eq!(
            TOWER_CENTER[1], cz,
            "the center is not the tower's middle in z"
        );
        // And it is on the pad's own flat ground, inside the town: a reach
        // job is a walk, and a walk has to exist.
        assert!((PAD_X0..=PAD_X1).contains(&(TOWER_CENTER[0] as i32)));
        assert!((PAD_Z0..=PAD_Z1).contains(&(TOWER_CENTER[1] as i32)));
    }

    #[test]
    fn the_water_tower_wears_its_water_tower_vocabulary() {
        // D100: reading 09's tower is a tank banded near its top, middle
        // and bottom, with lighter corner framing, a projecting rim, a
        // raised fitting on a flat cap, and lattice legs. The old plain
        // box under a stepped cap read as a chimney. This test pins the
        // vocabulary so the tower cannot regress to the box.
        let plan = town();
        let t = plan.tower.expect("the town has a water tower");
        let tin = block_id("tin");
        let wood = block_id("bleached_wood");
        let ground = (TOWN_GROUND + 1) as f32;
        let leg_top = t.leg_top as f32;
        let tank_top = t.tank_top as f32;
        let near = |b: &DetailBox| {
            b.centre[0] >= t.x0 as f32 - 0.5
                && b.centre[0] <= t.x1 as f32 + 1.5
                && b.centre[2] >= t.z0 as f32 - 0.5
                && b.centre[2] <= t.z1 as f32 + 1.5
        };
        let boxes: Vec<&DetailBox> = plan.boxes.iter().filter(|b| near(b)).collect();

        // Hoops: at least two protruding iron bands on the tank body.
        let hoops = boxes
            .iter()
            .filter(|b| {
                b.material == tin
                    && b.centre[1] > leg_top
                    && b.centre[1] < tank_top + 1.0
                    && b.size[1] <= 0.35
                    && b.size[0] >= 4.2
            })
            .count();
        assert!(hoops >= 2, "the tank wears {hoops} hoops, it needs 2");

        // Corner framing: at least four light vertical posts on the tank.
        let posts = boxes
            .iter()
            .filter(|b| {
                b.material == wood && b.size[0] <= 0.3 && b.size[2] <= 0.3 && b.size[1] >= 4.0
            })
            .count();
        assert!(
            posts >= 4,
            "the tank wears {posts} corner posts, it needs 4"
        );

        // The rim: a projecting cap-like edge around the top, flat.
        let rim = boxes
            .iter()
            .filter(|b| {
                b.material == wood
                    && b.centre[1] >= tank_top + 0.95
                    && b.centre[1] <= tank_top + 1.35
                    && b.size[0] >= 4.4
            })
            .count();
        assert!(rim >= 1, "the tank has no projecting rim");

        // A raised fitting on the flat cap.
        let fitting = boxes
            .iter()
            .filter(|b| b.centre[1] > tank_top + 1.3 && b.size[1] >= 0.5)
            .count();
        assert!(fitting >= 1, "the cap has no raised fitting");

        // No chimney: the old cap was wide tin above the tank; the only
        // tin up there now is the small vent pipe.
        let chimney = boxes
            .iter()
            .filter(|b| b.material == tin && b.size[0] >= 2.0 && b.centre[1] > tank_top + 1.0)
            .count();
        assert_eq!(chimney, 0, "the tower still wears a chimney cap");

        // The lattice: the stepped braces in the lower frame. Each tread
        // is thin on one horizontal axis and taller than the rings; the
        // legs are 0.4 thick and the rings are short, so neither counts.
        let treads = boxes
            .iter()
            .filter(|b| {
                b.centre[1] > ground + 0.2
                    && b.centre[1] < leg_top - 0.2
                    && b.size[1] > 0.35
                    && (b.size[0] <= 0.2 || b.size[2] <= 0.2)
            })
            .count();
        assert!(
            treads >= 24,
            "the frame has {treads} brace treads, it needs a lattice"
        );

        // The upper ring under the tank: four long members, one a side.
        let upper = boxes
            .iter()
            .filter(|b| {
                b.material == wood
                    && b.centre[1] > leg_top - 0.7
                    && b.centre[1] < leg_top - 0.3
                    && b.size[1] <= 0.3
                    && b.size[0].max(b.size[2]) >= 3.0
            })
            .count();
        assert!(
            upper >= 4,
            "the frame has {upper} upper-ring members, it needs 4"
        );
    }

    #[test]
    fn the_wagon_stands_where_the_street_camera_sees_it() {
        // D101: reading 09's wagon sits in its lower-left foreground, on
        // the street and not against a building. The street camera stands on
        // the midline (x=36, D94) at z=50 looking north. The old wagon sat
        // beside that camera at (33.2, 48–51.2), so the frame showed a sliver
        // and an empty foreground. This test pins the fix: the wagon stands
        // *ahead* of that camera, on the east wheel track — the rut column
        // at x=37.5 that weathering.rs cuts, so the worn ruts run right up
        // to its wheels — with its cargo cluster between camera and wagon.
        let plan = town();
        let plank = block_id("plank");
        let tin = block_id("tin");

        // The bed: the only plank slab 1.6 wide and 3.2 long.
        let bed = plan
            .boxes
            .iter()
            .find(|b| {
                b.material == plank
                    && (b.size[0] - 1.6).abs() < 0.01
                    && (b.size[2] - 3.2).abs() < 0.01
            })
            .expect("the town has no wagon bed");
        // On the east rut, so the ruts lead up to it.
        assert!(
            (bed.centre[0] - 37.5).abs() < 0.05,
            "the wagon's bed sits at x={}, not on the east rut (37.5)",
            bed.centre[0]
        );
        // On the street: between the kerbs, not on a boardwalk.
        assert!(
            bed.centre[0] - bed.size[0] * 0.5 >= STREET_X0 as f32
                && bed.centre[0] + bed.size[0] * 0.5 <= (STREET_X1 + 1) as f32,
            "the wagon's bed is not on the street"
        );
        // Ahead of the street camera (36, 50): at least four blocks north,
        // so the frame carries it instead of the camera standing beside it.
        assert!(
            bed.centre[2] - 50.0 > 4.0,
            "the wagon's bed sits at z={}, beside the street camera",
            bed.centre[2]
        );
        // And on the street's length, short of the tower.
        assert!(
            bed.centre[2] > STREET_Z0 as f32 && bed.centre[2] < STREET_Z1 as f32,
            "the wagon's bed is not on the street's length"
        );

        // Four wheels under the bed: the tin hubs beside it. The hoops are
        // shorter than the hubs and the boardwalk barrels stand outside the
        // window, so neither counts.
        let hubs = plan
            .boxes
            .iter()
            .filter(|b| {
                b.material == tin
                    && b.size[0] <= 0.25
                    && b.size[1] > 0.1
                    && b.size[1] < 0.25
                    && b.centre[2] > bed.centre[2] - 2.0
                    && b.centre[2] < bed.centre[2] + 2.0
                    && (b.centre[0] - bed.centre[0]).abs() < 1.5
            })
            .count();
        assert_eq!(hubs, 4, "the wagon has {hubs} wheels, it needs 4");

        // The cargo cluster: a plank crate and a banded barrel at the east
        // kerb, between the camera and the wagon (z 52–55.5). The boardwalk
        // clutter at x≥40 is not the cluster; the kerb cluster is. The barrel
        // wears dark staves like the crate — pale bleached wood on the pale
        // road does not read (D101's own measurement) — so the barrel is
        // pinned by its stave height and its tin hoops, not by its colour.
        let in_kerb_window = |b: &DetailBox| {
            b.centre[0] > 38.0 && b.centre[0] < 39.5 && b.centre[2] > 52.0 && b.centre[2] < 55.5
        };
        assert!(
            plan.boxes
                .iter()
                .any(|b| b.material == plank && in_kerb_window(b)),
            "the wagon's cargo crate is not at the east kerb"
        );
        assert!(
            plan.boxes.iter().any(|b| {
                b.material == plank && (b.size[1] - 0.95).abs() < 0.01 && in_kerb_window(b)
            }),
            "the wagon's cargo barrel is not at the east kerb"
        );
        assert!(
            plan.boxes
                .iter()
                .any(|b| b.material == tin && b.size[1] <= 0.1 && in_kerb_window(b)),
            "the wagon's cargo barrel wears no hoops"
        );
    }

    #[test]
    fn a_box_belongs_to_exactly_one_chunk() {
        // A box drawn twice z-fights; a box drawn never is a missing prop.
        // The chunk that owns a box is the one holding its centre, so this
        // counts them the way the world does.
        let plan = town();
        let mut total = 0;
        for cx in 0..4 {
            for cz in -1..7 {
                let x0 = cx * 16;
                let z0 = cz * 16;
                total += plan.boxes_in(x0, x0 + 15, z0, z0 + 15).count();
            }
        }
        assert_eq!(total, plan.boxes.len());
    }

    #[test]
    fn the_town_fits_on_its_pad() {
        let plan = town();
        for p in &plan.blocks {
            assert!(
                p.x >= PAD_X0 && p.x <= PAD_X1 && p.z >= PAD_Z0 && p.z <= PAD_Z1,
                "a block at {},{},{} is off the pad",
                p.x,
                p.y,
                p.z
            );
            assert!(p.y > 0 && p.y < 200, "a block at height {}", p.y);
        }
        for b in &plan.boxes {
            let (x, z) = (b.centre[0], b.centre[2]);
            assert!(
                x >= PAD_X0 as f32
                    && x <= PAD_X1 as f32 + 1.0
                    && z >= PAD_Z0 as f32
                    && z <= PAD_Z1 as f32 + 1.0,
                "a box at {x},{z} is off the pad"
            );
        }
    }

    #[test]
    fn nothing_in_the_town_hangs_in_the_air() {
        // Every block of the town is connected to the ground through the
        // town's own blocks, or stands on one of the town's boxes (the
        // water tank stands on its legs). A floating wall is the classic
        // failure of a hand-authored plan, and a roof over a hollow room
        // is *not* one — which is why this is a flood fill from the ground
        // rather than "is there something directly underneath".
        let plan = town();
        let map = block_map(&plan);
        let solid: HashSet<(i32, i32, i32)> = map
            .iter()
            .filter(|(_, block)| **block != 0)
            .map(|(cell, _)| *cell)
            .collect();

        // A box holds a block up when the box's top face is the block's
        // underside and the box's footprint overlaps the block's.
        let held_by_box = |x: i32, y: i32, z: i32| {
            plan.boxes.iter().any(|b| {
                let top = b.centre[1] + b.size[1] * 0.5;
                (top - y as f32).abs() < 0.05
                    && b.centre[0] + b.size[0] * 0.5 > x as f32
                    && b.centre[0] - b.size[0] * 0.5 < x as f32 + 1.0
                    && b.centre[2] + b.size[2] * 0.5 > z as f32
                    && b.centre[2] - b.size[2] * 0.5 < z as f32 + 1.0
            })
        };

        let mut seen: HashSet<(i32, i32, i32)> = HashSet::new();
        let mut queue: VecDeque<(i32, i32, i32)> = VecDeque::new();
        for &(x, y, z) in &solid {
            if y == TOWN_GROUND || held_by_box(x, y, z) {
                seen.insert((x, y, z));
                queue.push_back((x, y, z));
            }
        }
        while let Some((x, y, z)) = queue.pop_front() {
            for (dx, dy, dz) in [
                (1, 0, 0),
                (-1, 0, 0),
                (0, 1, 0),
                (0, -1, 0),
                (0, 0, 1),
                (0, 0, -1),
            ] {
                let next = (x + dx, y + dy, z + dz);
                if solid.contains(&next) && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }

        let floating: Vec<&(i32, i32, i32)> = solid.iter().filter(|c| !seen.contains(*c)).collect();
        assert!(
            floating.is_empty(),
            "{} of the town's {} blocks float, e.g. {:?}",
            floating.len(),
            solid.len(),
            &floating[..floating.len().min(5)]
        );
    }

    /// Is this box dark-stone joinery standing proud of the building's face,
    /// by at most ⅛ of a block? The ⅛ rule is the point: frame members are
    /// thin, and a frame that is a block thick is a wall with a hole in it.
    /// The joinery is dark stone clean or worn (D110), so both materials
    /// count: the test holds the frame's geometry, not its weather.
    fn is_eighth_joinery(b: &Building, bx: &DetailBox) -> bool {
        const EPS: f32 = 1e-3;
        let face = b.face_x();
        let out = b.side.outward() as f32;
        let (lo, hi) = if out > 0.0 {
            (face, face + EIGHTH)
        } else {
            (face - EIGHTH, face)
        };
        (bx.material == block_id("dark_stone")
            || bx.material == block_id("weathered_stone"))
            && (bx.size[0] - EIGHTH).abs() < 0.01 // proud by ⅛, not more
            && bx.centre[0] - bx.size[0] * 0.5 >= lo - EPS
            && bx.centre[0] + bx.size[0] * 0.5 <= hi + EPS
    }

    #[test]
    fn every_front_window_wears_a_frame() {
        // Rule 3 at street level: the openings the street sees are framed in
        // ⅛-block joinery, not left as holes. A frame is two jambs, a sill
        // and a head — the head left off under a porch roof or behind a
        // storefront shelf, where the slab's edge or the shelf's underside
        // is the window's head.
        let plan = town();
        const EPS: f32 = 1e-3;
        let mut framed = 0;
        for b in &plan.buildings {
            for (sill, z) in b.front_windows() {
                let storey = (sill - TOWN_GROUND - 2) / 4;
                let head = !((b.porch || b.wears_storefront_shelf()) && storey == 0);
                let members: Vec<&DetailBox> = plan
                    .boxes
                    .iter()
                    .filter(|bx| {
                        is_eighth_joinery(b, bx)
                            && bx.centre[2] - bx.size[2] * 0.5 >= z as f32 - EIGHTH - EPS
                            && bx.centre[2] + bx.size[2] * 0.5 <= z as f32 + 1.0 + EIGHTH + EPS
                            && bx.centre[1] - bx.size[1] * 0.5 >= sill as f32 - EIGHTH - EPS
                            && bx.centre[1] + bx.size[1] * 0.5 <= sill as f32 + 2.0 + EIGHTH + EPS
                    })
                    .collect();
                assert!(
                    !members.is_empty(),
                    "{}'s window at z={sill}/{z} has no frame",
                    b.name
                );
                // Two jambs: one either side of the glass, spanning it whole.
                let jambs = members
                    .iter()
                    .filter(|bx| {
                        bx.size[1] >= 2.0 - EPS
                            && (bx.centre[2] + bx.size[2] * 0.5 <= z as f32 + EPS
                                || bx.centre[2] - bx.size[2] * 0.5 >= z as f32 + 1.0 - EPS)
                    })
                    .count();
                assert_eq!(jambs, 2, "{}'s window has {jambs} jambs", b.name);
                // A sill under the glass.
                assert!(
                    members
                        .iter()
                        .any(|bx| bx.centre[1] + bx.size[1] * 0.5 <= sill as f32 + EPS),
                    "{}'s window has no sill",
                    b.name
                );
                // A head over the glass, unless the porch roof or the
                // storefront shelf is it.
                if head {
                    assert!(
                        members.iter().any(|bx| {
                            bx.centre[1] - bx.size[1] * 0.5 >= sill as f32 + 2.0 - EPS
                        }),
                        "{}'s window has no head",
                        b.name
                    );
                }
                framed += 1;
            }
        }
        assert!(framed >= 20, "only {framed} framed windows in the town");
    }

    #[test]
    fn every_side_window_wears_a_frame() {
        // D133: the gable walls stand in the gaps between the rows'
        // buildings and the street sees them, so the side windows wear the
        // same ⅛-block joinery as the front's — without it the bare glass
        // reads from the street as a pale rectangle pasted on the wall,
        // which is how the general store's gable window read before.
        let plan = town();
        const EPS: f32 = 1e-3;
        let mut framed = 0;
        for b in &plan.buildings {
            let ground = TOWN_GROUND + 1;
            let mid = (b.x0() + b.x1()) / 2;
            for storey in 0..b.storeys {
                let sill = ground + storey * 4 + 1;
                for side_z in [b.z0, b.z1] {
                    // The gable's outward face and the band the frame
                    // stands in: the z0 wall's face is the plane z0 and
                    // the frame stands inside it (−z); the z1 wall's face
                    // is the plane z1+1 and the frame stands outside (+z).
                    let (lo, hi) = if side_z == b.z0 {
                        (side_z as f32 - EIGHTH, side_z as f32)
                    } else {
                        (side_z as f32 + 1.0, side_z as f32 + 1.0 + EIGHTH)
                    };
                    let members: Vec<&DetailBox> = plan
                        .boxes
                        .iter()
                        .filter(|bx| {
                            (bx.material == block_id("dark_stone")
                                || bx.material == block_id("weathered_stone"))
                                && (bx.size[2] - EIGHTH).abs() < 0.01 // proud by ⅛, not more
                                && bx.centre[2] - bx.size[2] * 0.5 >= lo - EPS
                                && bx.centre[2] + bx.size[2] * 0.5 <= hi + EPS
                                && bx.centre[0] - bx.size[0] * 0.5
                                    >= mid as f32 - EIGHTH - EPS
                                && bx.centre[0] + bx.size[0] * 0.5
                                    <= mid as f32 + 1.0 + EIGHTH + EPS
                                && bx.centre[1] - bx.size[1] * 0.5
                                    >= sill as f32 - EIGHTH - EPS
                                && bx.centre[1] + bx.size[1] * 0.5
                                    <= sill as f32 + 2.0 + EIGHTH + EPS
                        })
                        .collect();
                    assert!(
                        !members.is_empty(),
                        "{}'s side window at z={side_z}/sill={sill} has no frame",
                        b.name
                    );
                    // Two jambs: one either side of the glass, spanning
                    // it whole.
                    let jambs = members
                        .iter()
                        .filter(|bx| {
                            bx.size[1] >= 2.0 - EPS
                                && (bx.centre[0] + bx.size[0] * 0.5 <= mid as f32 + EPS
                                    || bx.centre[0] - bx.size[0] * 0.5 >= mid as f32 + 1.0 - EPS)
                        })
                        .count();
                    assert_eq!(jambs, 2, "{}'s side window has {jambs} jambs", b.name);
                    // A sill under the glass.
                    assert!(
                        members
                            .iter()
                            .any(|bx| { bx.centre[1] + bx.size[1] * 0.5 <= sill as f32 + EPS }),
                        "{}'s side window has no sill",
                        b.name
                    );
                    // A head over the glass: a gable wall wears no porch
                    // roof or shelf, so every side window has one.
                    assert!(
                        members.iter().any(|bx| {
                            bx.centre[1] - bx.size[1] * 0.5 >= sill as f32 + 2.0 - EPS
                        }),
                        "{}'s side window has no head",
                        b.name
                    );
                    framed += 1;
                }
            }
        }
        assert!(
            framed >= 20,
            "only {framed} framed side windows in the town"
        );
    }

    #[test]
    fn the_door_wears_a_frame() {
        // The doorway reads as a cut in joinery: two ⅛-block jambs flanking
        // the opening and a head over it, in the same dark stone as the
        // window frames — unless the storefront shelf's underside is the
        // head (a three-block door rising to meet it), where the head frame
        // is left off and the jambs reach into the shelf instead.
        let plan = town();
        const EPS: f32 = 1e-3;
        for b in &plan.buildings {
            let ground = (TOWN_GROUND + 1) as f32;
            let top = ground + b.door_height as f32;
            let shelf_y = (TOWN_GROUND + 4) as f32;
            let shelf_is_head = b.wears_storefront_shelf() && (top - shelf_y).abs() < 1e-3;
            let half = b.door_width / 2;
            let za = (b.door_z - half) as f32;
            let zb = (b.door_z + half + 1) as f32;
            let members: Vec<&DetailBox> = plan
                .boxes
                .iter()
                .filter(|bx| {
                    is_eighth_joinery(b, bx)
                        && bx.centre[2] - bx.size[2] * 0.5 >= za - EIGHTH - EPS
                        && bx.centre[2] + bx.size[2] * 0.5 <= zb + EIGHTH + EPS
                        && bx.centre[1] - bx.size[1] * 0.5 >= ground - EPS
                        && bx.centre[1] + bx.size[1] * 0.5 <= top + EIGHTH + EPS
                })
                .collect();
            let jambs = members
                .iter()
                .filter(|bx| {
                    bx.size[1] >= b.door_height as f32 - EPS
                        && ((bx.centre[2] + bx.size[2] * 0.5 <= za + EPS)
                            || (bx.centre[2] - bx.size[2] * 0.5 >= zb - EPS))
                })
                .count();
            assert_eq!(jambs, 2, "{}'s door has {jambs} jambs", b.name);
            if shelf_is_head {
                // The shelf is the door's head: no head frame of its own —
                // and the jambs overlap the shelf's underside rather than
                // meeting it face-to-face (D40).
                assert!(
                    !members
                        .iter()
                        .any(|bx| bx.centre[1] - bx.size[1] * 0.5 >= top - EPS),
                    "{}'s door wears a head the shelf has already taken",
                    b.name
                );
                assert!(
                    members
                        .iter()
                        .any(|bx| bx.centre[1] + bx.size[1] * 0.5 > shelf_y),
                    "{}'s door jambs meet the storefront shelf face-to-face",
                    b.name
                );
            } else {
                assert!(
                    members
                        .iter()
                        .any(|bx| bx.centre[1] - bx.size[1] * 0.5 >= top - EPS),
                    "{}'s door has no head",
                    b.name
                );
            }
        }
    }

    #[test]
    fn the_storefront_shelf_wears_the_row_that_has_no_porch() {
        // Reading 09's shadow-side facades and reading 10's awning line:
        // every building without a porch wears one ¼-block shelf at the
        // window-head line — the storefront's horizontal — and nothing
        // meets it face-to-face. The shelf's underside is the ground
        // floor's head: no ⅛-block joinery stands in the shelf's own band,
        // and the three-block door's jambs reach *into* the shelf rather
        // than meeting its underside coplanar (D40).
        let plan = town();
        const EPS: f32 = 1e-3;
        let trim = block_id("bleached_wood");
        let shelf_y = (TOWN_GROUND + 4) as f32;
        let mut shelves = 0;
        for b in &plan.buildings {
            let out = b.side.outward() as f32;
            let shelves_on: Vec<&DetailBox> = plan
                .boxes
                .iter()
                .filter(|bx| {
                    bx.material == trim
                        && (bx.size[0] - QUARTER).abs() < 0.01
                        && (bx.size[1] - QUARTER).abs() < 0.01
                        && (bx.centre[1] - (shelf_y + QUARTER * 0.5)).abs() < EPS
                        && (bx.centre[0] - b.face_x() - out * QUARTER * 0.5).abs() < EPS
                        && (bx.centre[2] - (b.z0 as f32 + b.width() as f32 * 0.5)).abs() < EPS
                        && (bx.size[2] - b.width() as f32).abs() < EPS
                })
                .collect();
            if b.wears_storefront_shelf() {
                assert_eq!(
                    shelves_on.len(),
                    1,
                    "{} wears {} storefront shelves",
                    b.name,
                    shelves_on.len()
                );
                shelves += 1;
                // The shelf's underside is the ground floor's head: no
                // ⅛-block joinery may stand in the shelf's own band over
                // the first storey's windows.
                for (sill, z) in b.front_windows() {
                    if sill != TOWN_GROUND + 2 {
                        continue;
                    }
                    let head_in_band = plan.boxes.iter().any(|bx| {
                        is_eighth_joinery(b, bx)
                            && bx.centre[1] - bx.size[1] * 0.5 >= shelf_y - EPS
                            && bx.centre[1] + bx.size[1] * 0.5 <= shelf_y + EIGHTH + EPS
                            && bx.centre[2] > z as f32 - 1.0
                            && bx.centre[2] < z as f32 + 2.0
                    });
                    assert!(
                        !head_in_band,
                        "{}'s window at z={z} wears a head the shelf has taken",
                        b.name
                    );
                }
                // The sign keeps an eighth of air above the shelf, never a
                // face-to-face meeting.
                for (bi, board) in &plan.signs {
                    if plan.buildings[*bi].name != b.name {
                        continue;
                    }
                    assert!(
                        board.centre[1] - board.size[1] * 0.5 >= shelf_y + QUARTER,
                        "{}'s sign meets its shelf face-to-face",
                        b.name
                    );
                }
            } else {
                assert_eq!(
                    shelves_on.len(),
                    0,
                    "{} wears a shelf the porch already is",
                    b.name
                );
            }
        }
        assert!(
            shelves >= 4,
            "only {shelves} storefront shelves in the town"
        );
    }

    #[test]
    fn the_false_front_wears_a_cornice_and_corbels() {
        // Rule 3 again: the parapet's silhouette is not a rectangle. A
        // ¼-block cornice runs along the top of every false front and a row
        // of ¼-block corbels hangs under it — and the corbels overlap the
        // band rather than meeting it face-to-face, because coplanar faces
        // are the D40 trap.
        let plan = town();
        const EPS: f32 = 1e-3;
        let trim = block_id("bleached_wood");
        for b in &plan.buildings {
            let face = b.face_x();
            let out = b.side.outward() as f32;
            let (lo, hi) = if out > 0.0 {
                (face, face + QUARTER)
            } else {
                (face - QUARTER, face)
            };
            let top = (b.roof_y + b.parapet) as f32;
            let proud = |bx: &DetailBox| {
                bx.material == trim
                    && (bx.size[0] - QUARTER).abs() < 0.01
                    && bx.centre[0] - bx.size[0] * 0.5 >= lo - EPS
                    && bx.centre[0] + bx.size[0] * 0.5 <= hi + EPS
            };
            // The band: the top ¼ of the false front, the width of it.
            let band = plan
                .boxes
                .iter()
                .filter(|bx| proud(bx))
                .find(|bx| {
                    (bx.size[1] - QUARTER).abs() < 0.01
                        && (bx.centre[1] - bx.size[1] * 0.5 - (top - QUARTER)).abs() < EPS
                        && (bx.centre[2] - bx.size[2] * 0.5 - b.z0 as f32).abs() < EPS
                        && (bx.centre[2] + bx.size[2] * 0.5 - (b.z1 as f32 + 1.0)).abs() < EPS
                })
                .unwrap_or_else(|| panic!("{} has no cornice", b.name));
            let _ = band;
            // The corbels: ¼-cubes hanging from the band, their tops inside
            // it — never meeting its underside face-to-face.
            let corbels: Vec<&DetailBox> = plan
                .boxes
                .iter()
                .filter(|bx| {
                    proud(bx)
                        && (bx.size[1] - QUARTER).abs() < 0.01
                        && (bx.size[2] - QUARTER).abs() < 0.01
                        && bx.centre[2] >= b.z0 as f32
                        && bx.centre[2] <= b.z1 as f32 + 1.0
                        && bx.centre[1] + bx.size[1] * 0.5 <= top - QUARTER + 0.06
                        && bx.centre[1] + bx.size[1] * 0.5 >= top - QUARTER - 0.06
                })
                .collect();
            assert!(
                corbels.len() >= 3,
                "{} has {} corbels",
                b.name,
                corbels.len()
            );
            for c in &corbels {
                let ctop = c.centre[1] + c.size[1] * 0.5;
                assert!(
                    ctop > top - QUARTER + 0.01,
                    "{}'s corbel meets the cornice face-to-face — a coplanar pair",
                    b.name
                );
            }
        }
    }

    // ---- weathering (rule 5) ----

    #[test]
    fn the_same_seed_weathers_the_same_way() {
        // The same world weathers the same on every server start: the plan
        // is a function of the seed and nothing else.
        assert_eq!(Town::new(424242).plan(), Town::new(424242).plan());
    }

    #[test]
    fn a_different_seed_weathers_differently() {
        // The weathering is stamped from the world's seed, not written once
        // and reused: two worlds age differently.
        assert_ne!(Town::new(1).plan(), Town::new(2).plan());
    }

    #[test]
    fn the_weathering_never_breaks_the_town() {
        // Across a sweep of seeds — not just the tested one — the invariants
        // the town is held to still hold: the street carries no blocks above
        // its ground, the road is still road and wear, and the detail count
        // is still detail.
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            let map = block_map(&plan);
            let road = block_id("road_dust");
            let hardpan = block_id("hardpan");
            for z in STREET_Z0..=STREET_Z1 {
                for x in STREET_X0..=STREET_X1 {
                    for y in (TOWN_GROUND + 1)..=(TOWN_GROUND + 6) {
                        assert!(
                            !map.contains_key(&(x, y, z)),
                            "seed {seed}: something stands in the street at {x},{y},{z}"
                        );
                    }
                    let b = map.get(&(x, TOWN_GROUND, z)).copied().unwrap_or(0);
                    assert!(
                        b == road || b == hardpan,
                        "seed {seed}: the road at {x},{z} is neither road nor wear"
                    );
                }
            }
            assert!(
                plan.boxes.len() < 600,
                "seed {seed}: the town carries {} detail boxes",
                plan.boxes.len()
            );
        }
    }

    #[test]
    fn a_fallen_sign_lies_clear_of_its_doorway() {
        // One sign comes off its false front (rule 5's own example) — and
        // where it lands is the part that must not drift: on the boardwalk,
        // flat, clear of its building's doorway, and clear of everything
        // already standing on the walk.
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            for &(bi, board) in &plan.signs {
                let still_up = plan.boxes.contains(&board);
                if still_up {
                    continue;
                }
                let b = &plan.buildings[bi];
                // The fallen board: flat, bleached, on this building's
                // boardwalk, beside the door.
                let fallen = plan
                    .boxes
                    .iter()
                    .find(|bx| {
                        bx.material == board.material
                            && bx.rotation == 0
                            && bx.size[1] <= 0.12
                            && (bx.centre[1] - (TOWN_GROUND + 1) as f32).abs() < 0.2
                    })
                    .unwrap_or_else(|| {
                        panic!("seed {seed}: {}'s sign fell and left no board", b.name)
                    });
                let on_walk = if b.side == Side::West {
                    (fallen.centre[0] - (WEST_FRONT as f32 + 1.5)).abs() < 0.01
                } else {
                    (fallen.centre[0] - (EAST_FRONT as f32 - 1.5)).abs() < 0.01
                };
                assert!(
                    on_walk,
                    "seed {seed}: {}'s sign did not fall on its boardwalk",
                    b.name
                );
                // Clear of the doorway: the board's z span does not cross
                // the door's cells.
                let door_lo = b.door_z as f32 - b.door_width as f32 * 0.5;
                let door_hi = b.door_z as f32 + b.door_width as f32 * 0.5 + 1.0;
                let z0 = fallen.centre[2] - fallen.size[2] * 0.5;
                let z1 = fallen.centre[2] + fallen.size[2] * 0.5;
                assert!(
                    z1 < door_lo || z0 > door_hi,
                    "seed {seed}: {}'s sign fell across its doorway",
                    b.name
                );
            }
        }
    }

    #[test]
    fn the_corral_weathers_but_stands() {
        // The rails sag between their posts and some posts settle, but the
        // corral still reads as a corral: every straight rail is replaced by
        // segments that together span the run, and no rail is left straight
        // and whole.
        let plan = town();
        assert!(
            plan.corral_rails.is_empty(),
            "the weathering pass did not take the rails apart"
        );
        let wood = block_id("bleached_wood");
        // The corral stands at 21.5..28.5 x 72.5..82.5; its rails are thin
        // bleached boxes there. Count them and their reach.
        let rails: Vec<&DetailBox> = plan
            .boxes
            .iter()
            .filter(|bx| {
                bx.material == wood
                    && bx.size[1] <= 0.11
                    && bx.centre[0] > 21.0
                    && bx.centre[0] < 29.0
                    && bx.centre[2] > 72.0
                    && bx.centre[2] < 83.0
            })
            .collect();
        // 4 x-rails of 2 segments and 4 z-rails of 3: sixteen at least, and
        // none of them the full straight span the builder laid.
        assert!(
            rails.len() >= 12,
            "only {} corral rail segments",
            rails.len()
        );
        let full_x = rails.iter().filter(|bx| bx.size[0] > 6.5).count();
        let full_z = rails.iter().filter(|bx| bx.size[2] > 9.5).count();
        assert_eq!(
            (full_x, full_z),
            (0, 0),
            "a rail was left straight and whole: no sag"
        );
        // And the sag is real: at least one segment hangs below its rail's
        // line.
        let sagged = rails
            .iter()
            .any(|bx| (bx.centre[1] - 64.6).abs() > 0.02 || (bx.centre[1] - 65.1).abs() > 0.02);
        assert!(sagged, "the corral rails are straight: no sag");
    }

    #[test]
    fn the_roofs_wear_their_patches() {
        // A patched roof is a roof that has lived — and the patch stays on
        // the roof: on its footprint, at its top, never floating and never
        // on the front column where the parapet stands.
        let plan = town();
        let tin = block_id("tin");
        let patches: Vec<&DetailBox> = plan
            .boxes
            .iter()
            .filter(|bx| {
                bx.material == tin && bx.size[1] <= 0.07 && bx.centre[1] > TOWN_GROUND as f32 + 3.0
            })
            .collect();
        assert!(
            !patches.is_empty(),
            "no roof wears a patch at seed {TEST_SEED}"
        );
        for p in &patches {
            let on_a_roof = plan.buildings.iter().any(|b| {
                let roof_top = b.roof_y as f32 + 1.0;
                (p.centre[1] - roof_top).abs() < 0.06
                    && p.centre[0] >= b.x0() as f32
                    && p.centre[0] <= b.x1() as f32 + 1.0
                    && p.centre[2] >= b.z0 as f32
                    && p.centre[2] <= b.z1 as f32 + 1.0
                    && p.centre[0] != b.front_x() as f32 + 0.5
            });
            assert!(on_a_roof, "a patch floats at {}", p.centre[0]);
        }
    }

    #[test]
    fn the_plank_facades_wear_bleach_zones_not_speckle() {
        // D107: rule 5 at street distance. A plank facade carries coherent
        // bleach zones — patches blocks across, grown from their own
        // neighbours — and nothing else about the building moves: the floor
        // stays plank, the base course stays its own stone, and no bleached
        // wall cell stands alone (speckle is the patchwork read, D98).
        let plank = block_id("plank");
        let bleached = block_id("bleached_wood");
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            let map = block_map(&plan);
            let mut plank_facades = 0;
            for b in &plan.buildings {
                if b.wall != plank {
                    continue;
                }
                plank_facades += 1;
                let ground = TOWN_GROUND + 1;
                let mut wall = 0u32;
                let mut pale = 0u32;
                let mut pale_cells: Vec<(i32, i32, i32)> = Vec::new();
                for y in ground..=b.wall_top {
                    for z in b.z0..=b.z1 {
                        for x in b.x0()..=b.x1() {
                            let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
                            if !ring {
                                continue;
                            }
                            match map.get(&(x, y, z)) {
                                Some(&v) if v == plank => wall += 1,
                                Some(&v) if v == bleached => {
                                    wall += 1;
                                    pale += 1;
                                    pale_cells.push((x, y, z));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if b.parapet > 0 {
                    for y in (b.wall_top + 1)..(b.roof_y + b.parapet) {
                        for z in b.z0..=b.z1 {
                            match map.get(&(b.front_x(), y, z)) {
                                Some(&v) if v == plank => wall += 1,
                                Some(&v) if v == bleached => {
                                    wall += 1;
                                    pale += 1;
                                    pale_cells.push((b.front_x(), y, z));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                // The zone is real: a share of the wall is pale, in a band
                // that reads as weather and not as a rebuilt facade.
                let share = pale as f64 / wall as f64;
                assert!(
                    (0.05..=0.65).contains(&share),
                    "seed {seed}: {}'s facade is {:.0}% bleached",
                    b.name,
                    share * 100.0
                );
                // And it is a zone, not speckle: every pale cell grew from
                // a pale neighbour.
                let pale_set: std::collections::HashSet<(i32, i32, i32)> =
                    pale_cells.iter().copied().collect();
                for &(x, y, z) in &pale_cells {
                    let alone = [
                        (x - 1, y, z),
                        (x + 1, y, z),
                        (x, y - 1, z),
                        (x, y + 1, z),
                        (x, y, z - 1),
                        (x, y, z + 1),
                    ]
                    .iter()
                    .all(|n| !pale_set.contains(n));
                    assert!(
                        !alone,
                        "seed {seed}: {} carries a speckled cell at {x},{y},{z}",
                        b.name
                    );
                }
                // The floor stays plank: the bleach is what the street
                // sees, not the room under it.
                let mid_x = (b.x0() + b.x1()) / 2;
                let mid_z = (b.z0 + b.z1) / 2;
                assert_eq!(
                    map.get(&(mid_x, TOWN_GROUND, mid_z)),
                    Some(&plank),
                    "seed {seed}: {}'s floor wore the bleach",
                    b.name
                );
            }
            assert_eq!(
                plank_facades, 3,
                "seed {seed}: the town's plank facades changed"
            );
        }
    }

    #[test]
    fn the_adobe_facades_wear_chalk_zones_not_speckle() {
        // D108: rule 5 on the adobe facades. An adobe wall carries coherent
        // sun-chalk zones — patches blocks across, grown from their own
        // neighbours — and nothing else about the building moves: the floor
        // stays plank, a stone base course stays its own stone, and no
        // chalked wall cell stands alone (speckle is the patchwork read,
        // D98).
        let adobe = block_id("adobe");
        let chalked = block_id("bleached_adobe");
        let stone = block_id("dark_stone");
        let plank = block_id("plank");
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            let map = block_map(&plan);
            let mut adobe_facades = 0;
            for b in &plan.buildings {
                if b.wall != adobe {
                    continue;
                }
                adobe_facades += 1;
                let ground = TOWN_GROUND + 1;
                // The chalk is what the sun does to the pale plaster, and
                // the base is neither — the base wears its own weather (D109
                // stains it, D108 does not chalk it), so the base course is
                // stone, its stain, or the doorway's air, never chalk.
                let stained = block_id("weathered_stone");
                if b.base == stone {
                    for z in b.z0..=b.z1 {
                        for x in b.x0()..=b.x1() {
                            let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
                            if !ring {
                                continue;
                            }
                            let at = map.get(&(x, ground, z)).copied().unwrap_or(0);
                            assert!(
                                at == stone || at == stained || at == 0,
                                "seed {seed}: {}'s base course at {x},{z} wears {at}",
                                b.name
                            );
                        }
                    }
                }
                let mut wall = 0u32;
                let mut pale = 0u32;
                let mut pale_cells: Vec<(i32, i32, i32)> = Vec::new();
                for y in ground..=b.wall_top {
                    for z in b.z0..=b.z1 {
                        for x in b.x0()..=b.x1() {
                            let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
                            if !ring {
                                continue;
                            }
                            match map.get(&(x, y, z)) {
                                Some(&v) if v == adobe => wall += 1,
                                Some(&v) if v == chalked => {
                                    wall += 1;
                                    pale += 1;
                                    pale_cells.push((x, y, z));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if b.parapet > 0 {
                    for y in (b.wall_top + 1)..(b.roof_y + b.parapet) {
                        for z in b.z0..=b.z1 {
                            match map.get(&(b.front_x(), y, z)) {
                                Some(&v) if v == adobe => wall += 1,
                                Some(&v) if v == chalked => {
                                    wall += 1;
                                    pale += 1;
                                    pale_cells.push((b.front_x(), y, z));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                // The zone is real: a share of the wall is chalked, in the
                // band D107 measured for plank — weather, not a rebuilt
                // facade.
                let share = pale as f64 / wall as f64;
                assert!(
                    (0.05..=0.65).contains(&share),
                    "seed {seed}: {}'s facade is {:.0}% chalked",
                    b.name,
                    share * 100.0
                );
                // And it is a zone, not speckle: every chalked cell grew from
                // a chalked neighbour.
                let pale_set: std::collections::HashSet<(i32, i32, i32)> =
                    pale_cells.iter().copied().collect();
                for &(x, y, z) in &pale_cells {
                    let alone = [
                        (x - 1, y, z),
                        (x + 1, y, z),
                        (x, y - 1, z),
                        (x, y + 1, z),
                        (x, y, z - 1),
                        (x, y, z + 1),
                    ]
                    .iter()
                    .all(|n| !pale_set.contains(n));
                    assert!(
                        !alone,
                        "seed {seed}: {} carries a speckled cell at {x},{y},{z}",
                        b.name
                    );
                }
                // The floor stays plank: the chalk is what the street sees,
                // not the room under it.
                let mid_x = (b.x0() + b.x1()) / 2;
                let mid_z = (b.z0 + b.z1) / 2;
                assert_eq!(
                    map.get(&(mid_x, TOWN_GROUND, mid_z)),
                    Some(&plank),
                    "seed {seed}: {}'s floor wore the chalk",
                    b.name
                );
            }
            assert_eq!(
                adobe_facades, 4,
                "seed {seed}: the town's adobe facades changed"
            );
        }
    }

    #[test]
    fn the_stone_bases_wear_stain_zones_not_speckle() {
        // D109: rule 5 on the base course. A dark-stone base carries coherent
        // water-stain zones — patches blocks across the course, grown from
        // their own neighbours — and nothing else moves: the walls above stay
        // their own material, and no stained cell stands alone (speckle is
        // the patchwork read, D98). The joinery's own weather is a box-level
        // story (D110 wears it frame by frame), never a block-level one.
        let stone = block_id("dark_stone");
        let stained = block_id("weathered_stone");
        let plank = block_id("plank");
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            let map = block_map(&plan);
            let ground = TOWN_GROUND + 1;
            let mut stone_bases = 0;
            for b in &plan.buildings {
                if b.base != stone {
                    continue;
                }
                stone_bases += 1;
                let mut course = 0u32;
                let mut worn = 0u32;
                let mut worn_cells: Vec<(i32, i32, i32)> = Vec::new();
                for z in b.z0..=b.z1 {
                    for x in b.x0()..=b.x1() {
                        let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
                        if !ring {
                            continue;
                        }
                        match map.get(&(x, ground, z)) {
                            Some(&v) if v == stone => course += 1,
                            Some(&v) if v == stained => {
                                course += 1;
                                worn += 1;
                                worn_cells.push((x, ground, z));
                            }
                            _ => {}
                        }
                        // The wall above the course is untouched: the stain
                        // is the base's own weather, not the facade's.
                        if b.wall_top > ground {
                            let at = map.get(&(x, ground + 1, z)).copied().unwrap_or(0);
                            assert_ne!(
                                at, stained,
                                "seed {seed}: {}'s wall above the base wears the stain at {x},{z}",
                                b.name
                            );
                        }
                    }
                }
                if course == 0 {
                    continue;
                }
                let share = worn as f64 / course as f64;
                assert!(
                    (0.05..=0.65).contains(&share),
                    "seed {seed}: {}'s base course is {:.0}% stained",
                    b.name,
                    share * 100.0
                );
                let worn_set: std::collections::HashSet<(i32, i32, i32)> =
                    worn_cells.iter().copied().collect();
                for &(x, y, z) in &worn_cells {
                    let alone = [
                        (x - 1, y, z),
                        (x + 1, y, z),
                        (x, y - 1, z),
                        (x, y + 1, z),
                        (x, y, z - 1),
                        (x, y, z + 1),
                    ]
                    .iter()
                    .all(|n| !worn_set.contains(n));
                    assert!(
                        !alone,
                        "seed {seed}: {} carries a speckled stain cell at {x},{y},{z}",
                        b.name
                    );
                }
                // The floor under the base stays plank.
                let mid_x = (b.x0() + b.x1()) / 2;
                let mid_z = (b.z0 + b.z1) / 2;
                assert_eq!(
                    map.get(&(mid_x, TOWN_GROUND, mid_z)),
                    Some(&plank),
                    "seed {seed}: {}'s floor wore the stain",
                    b.name
                );
            }
            assert_eq!(
                stone_bases, 6,
                "seed {seed}: the town's stone bases changed"
            );
            // And the stain lives on the base course only: no weathered stone
            // stands at any other height. (The joinery wears its own weather
            // — D110 — but that is boxes, not blocks, and this map is the
            // block store.)
            for (&(x, y, z), &v) in map.iter() {
                if v == stained {
                    assert_eq!(y, ground, "stain floats at {x},{y},{z}");
                }
            }
        }
    }

    #[test]
    fn the_joinery_wears_frame_by_frame_not_member_by_member() {
        // D110: rule 5's last facade piece. The window and door frames wear
        // frame by frame: every member of a worn frame wears together, and
        // no member wears alone (speckle is the patchwork read, D98). The
        // wear is the base course's own dark-stone language (D109):
        // dark_stone -> weathered_stone, stamped from the world's seed, one
        // roll per frame, so the same world weathers the same way.
        let clean = block_id("dark_stone");
        let worn = block_id("weathered_stone");
        let mut total_frames = 0usize;
        let mut total_worn = 0usize;
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            // The frames were recorded as built, and the pass has since
            // changed the material of the worn ones, so membership is read
            // off the member's place and size — the things weathering never
            // touches — not off the whole box.
            // The record and the plan hold the same f32 bits (the record is
            // a copy of the plan's own boxes), so exact equality on place
            // and size is the match — and f32 does not hash.
            let same_place = |a: &westworld_core::DetailBox, b: &westworld_core::DetailBox| {
                a.centre == b.centre && a.size == b.size
            };
            let material_at = |bx: &westworld_core::DetailBox| -> Option<westworld_core::BlockId> {
                plan.boxes
                    .iter()
                    .find(|b| same_place(b, bx))
                    .map(|b| b.material)
            };
            assert!(
                !plan.joinery.is_empty(),
                "seed {seed}: the town recorded no joinery"
            );
            let mut worn_frames = 0usize;
            for frame in &plan.joinery {
                assert!(
                    !frame.boxes.is_empty(),
                    "seed {seed}: building {} wears an empty frame",
                    frame.building
                );
                let mut clean_n = 0;
                let mut worn_n = 0;
                for bx in &frame.boxes {
                    // Nothing removes a frame's members: the builder
                    // recorded them as built and the weathering passes
                    // retain signs, rails and boards, never joinery.
                    let material = material_at(bx).unwrap_or_else(|| {
                        panic!("seed {seed}: a joinery member vanished from the plan")
                    });
                    if material == clean {
                        clean_n += 1;
                    } else if material == worn {
                        worn_n += 1;
                    } else {
                        panic!("seed {seed}: a joinery member wears material {material}");
                    }
                }
                // All or nothing: a frame wears together or not at all.
                assert!(
                    clean_n == 0 || worn_n == 0,
                    "seed {seed}: a frame of {} wears {} members — speckle",
                    frame.boxes.len(),
                    worn_n
                );
                if worn_n > 0 {
                    worn_frames += 1;
                }
            }
            total_frames += plan.joinery.len();
            total_worn += worn_frames;
            // The wear is the world's, not the run's: the same seed wears
            // the same frames, every time.
            let again = Town::new(seed).plan().clone();
            assert_eq!(
                plan.joinery, again.joinery,
                "seed {seed}: the joinery wear is not reproducible"
            );
            // And the wear lives on the joinery only: every dark-stone and
            // weathered-stone box in the town is a frame member — no
            // non-joinery box picked up the stain, and no joinery stands
            // outside the record.
            let recorded: Vec<&westworld_core::DetailBox> =
                plan.joinery.iter().flat_map(|f| f.boxes.iter()).collect();
            for bx in &plan.boxes {
                if bx.material == clean || bx.material == worn {
                    assert!(
                        recorded.iter().any(|r| same_place(r, bx)),
                        "seed {seed}: a {} box stands outside the joinery",
                        bx.material
                    );
                }
            }
            // The record does not overlap itself: no box stands in two
            // frames, so wearing a frame never double-wears a member.
            for (i, a) in recorded.iter().enumerate() {
                for b in &recorded[i + 1..] {
                    assert!(
                        !same_place(a, b),
                        "seed {seed}: the joinery record holds the same box twice"
                    );
                }
            }
        }
        // The share: roughly half the frames wear. A town where every frame
        // wears is as uniform as a town where none does, and a town where
        // no frame wears leaves the facade's last clean surface — the gap
        // D110 measured. The band is headroom over the measured share, the
        // same bar D107 set for the wall zones.
        let share = total_worn as f64 / total_frames as f64;
        assert!(
            (0.25..=0.65).contains(&share),
            "the joinery wear share is {:.0}% over the 25-seed sweep",
            share * 100.0
        );
    }

    #[test]
    fn the_towns_detail_stays_detail() {
        // Rule 3's grammar is sub-block, and the mesher draws every box as
        // six quads: a town that grew past a few hundred boxes would be
        // trading the frame rate for the joinery. The bound is headroom
        // over the current 503, not a target to hit — D133's side-window
        // frames took the town from 362 to 503, and the headroom is kept
        // at about a hundred boxes so the next joinery unit has room and
        // the one after that has to mean it.
        let plan = town();
        assert!(
            plan.boxes.len() < 600,
            "the town carries {} detail boxes",
            plan.boxes.len()
        );
    }

    #[test]
    fn the_road_wears_a_path_not_a_patchwork() {
        // D98: the wear is a PATH, not speckle. Across a sweep of seeds the
        // gauge holds: two rut columns straddle the street's midline (x=36,
        // D94) and read as nearly-unbroken lines; the band between them is
        // worn; the wear fades to the kerbs; and isolated single cells — the
        // patchwork's speckle — are rare.
        for seed in 0..=24u64 {
            let plan = Town::new(seed).plan().clone();
            let map = block_map(&plan);
            let hardpan = block_id("hardpan");
            let is_hp = |x: i32, z: i32| map.get(&(x, TOWN_GROUND, z)) == Some(&hardpan);
            let share = |cols: &[i32]| -> f64 {
                let (mut w, mut t) = (0u32, 0u32);
                for &x in cols {
                    for z in STREET_Z0..=STREET_Z1 {
                        t += 1;
                        if is_hp(x, z) {
                            w += 1;
                        }
                    }
                }
                w as f64 / t as f64
            };
            let longest_run = |x: i32| -> i32 {
                let (mut run, mut best) = (0, 0);
                for z in STREET_Z0..=STREET_Z1 {
                    run = if is_hp(x, z) { run + 1 } else { 0 };
                    best = best.max(run);
                }
                best
            };
            // The ruts read as lines: worn most of their length, in runs.
            for &rut in &[34, 37] {
                assert!(
                    share(&[rut]) >= 0.6,
                    "seed {seed}: rut column {rut} is worn only {:.0}%",
                    share(&[rut]) * 100.0
                );
                assert!(
                    longest_run(rut) >= 20,
                    "seed {seed}: rut column {rut} breaks into runs of {}",
                    longest_run(rut)
                );
            }
            // The bright centre band between the ruts is worn.
            assert!(
                share(&[35, 36]) >= 0.45,
                "seed {seed}: the centre band is worn only {:.0}%",
                share(&[35, 36]) * 100.0
            );
            // The kerbs keep their dust: the wear fades out to the edges.
            assert!(
                share(&[32, 39]) <= 0.15,
                "seed {seed}: the kerbs are worn through: {:.0}%",
                share(&[32, 39]) * 100.0
            );
            assert!(share(&[35, 36]) > share(&[32, 39]));
            // And the patchwork's speckle is gone: isolated single cells are
            // rare, the wear comes in patches.
            let (mut worn, mut isolated) = (0u32, 0u32);
            for z in STREET_Z0..=STREET_Z1 {
                for x in STREET_X0..=STREET_X1 {
                    if !is_hp(x, z) {
                        continue;
                    }
                    worn += 1;
                    let neigh = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)];
                    if !neigh.iter().any(|&(nx, nz)| is_hp(nx, nz)) {
                        isolated += 1;
                    }
                }
            }
            assert!(
                isolated as f64 <= 0.05 * worn as f64,
                "seed {seed}: {} of {worn} worn cells are isolated speckle",
                isolated
            );
        }
    }

    // ---- the bulletin board (Phase 1c) ---------------------------------

    #[test]
    fn the_board_stands_on_the_west_boardwalk_between_the_poles() {
        // The face and the stand are on the boardwalk's own cells, and the
        // board's middle is clear of every pole in z.
        assert!((WALK_W0 as f32..=WALK_W1 as f32 + 1.0).contains(&BOARD_FACE[0]));
        assert!((WALK_Z0 as f32..=WALK_Z1 as f32).contains(&BOARD_FACE[1]));
        assert!((WALK_W0 as f32..=WALK_W1 as f32 + 1.0).contains(&BOARD_STAND[0]));
        for pz in POLES {
            assert!(
                (BOARD_Z - pz as f32).abs() > 1.5,
                "the board stands on the pole at z {pz}"
            );
        }
        // And clear of the kerb's hitching rails, which stand at the road's
        // own edge (STREET_X0 and beyond).
        assert!(BOARD_STAND[0] < STREET_X0 as f32);
    }

    #[test]
    fn the_store_counter_is_the_general_store_door() {
        // The counter is the general store's own door plane — the
        // street-facing surface of its front wall, in the middle of the
        // door — so the store can never drift from the building it names.
        // The stand is on the forecourt's worn ground (the pad's own
        // hardpan between the front line and the boardwalk), clear of the
        // road, and inside the town's z span.
        let plan = town();
        let store = plan
            .buildings
            .iter()
            .find(|b| b.name == "general store")
            .expect("the town has a general store");
        assert_eq!(store.side, Side::West);
        assert_eq!(SHOP_FACE[0], store.face_x(), "the face is the door's plane");
        assert_eq!(
            SHOP_FACE[1],
            store.door_z as f32 + 0.5,
            "the face is the door's middle"
        );
        assert_eq!(SHOP_STAND[0], store.face_x() + 1.5);
        assert!(
            SHOP_STAND[0] < STREET_X0 as f32,
            "the stand is clear of the road"
        );
        assert!((WALK_Z0 as f32..=WALK_Z1 as f32).contains(&SHOP_STAND[1]));
        // And the store wears a sign: the shop has a name and a sign in the
        // world, not only a name in a table. Since D136 the store's sign is
        // the painted hero overlay — the six `store_sign_*` slices in
        // `plan.boxes`, held by `the_store_sign_is_painted_and_reads_in_order`
        // — and a painted board is deliberately not on `plan.signs` (the
        // weathering pass must not take it down). Before D136 it was a plain
        // board in `plan.signs`. Either way, the store wears one.
        let store_i = plan
            .buildings
            .iter()
            .position(|b| b.name == "general store")
            .expect("the general store is in the plan");
        assert!(
            plan.buildings[store_i].painted_sign || plan.signs.iter().any(|(bi, _)| *bi == store_i),
            "the general store wears no sign"
        );
    }

    #[test]
    fn the_board_is_built_and_reads_as_a_board() {
        let plan = town();
        let y = (TOWN_GROUND + 1) as f32;
        // Two posts from the boardwalk to above the face...
        let posts = plan
            .boxes
            .iter()
            .filter(|b| {
                (b.centre[0] - BOARD_X).abs() < 0.2
                    && b.size[1] > 2.0
                    && (b.centre[2] - BOARD_Z).abs() < 2.0
            })
            .count();
        assert_eq!(posts, 2, "the board stands on two posts");
        // ...a face between them, wide enough to carry notices...
        let face = plan.boxes.iter().find(|b| {
            (b.centre[0] - BOARD_X).abs() < 0.2
                && b.centre[1] > y + 1.0
                && b.centre[1] < y + 2.0
                && b.size[2] > 2.5
        });
        assert!(face.is_some(), "the board has a face");
        // ...a canopy over the face...
        let canopy = plan
            .boxes
            .iter()
            .find(|b| b.centre[1] > y + 2.1 && (b.centre[2] - BOARD_Z).abs() < 2.0);
        assert!(canopy.is_some(), "the board wears a canopy");
        // ...and notices on its street side, at different heights.
        let notices: Vec<&f32> = plan
            .boxes
            .iter()
            .filter(|b| b.centre[0] > BOARD_X + 0.1 && (b.centre[2] - BOARD_Z).abs() < 1.6)
            .map(|b| &b.centre[1])
            .collect();
        assert!(notices.len() >= 4, "the board carries its notices");
        let mut heights = notices.clone();
        heights.sort_by(|a, b| a.total_cmp(b));
        heights.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        assert!(
            heights.len() >= 3,
            "the notices are nailed up, not laid out: {:?}",
            notices
        );
    }
}
