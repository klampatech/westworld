//! The client's game state: the world it was sent, the body it predicts, and
//! the camera that is the body's eyes.
//!
//! Nothing here is authoritative (D24, D30). The chunks came from the
//! server; the player's position is a prediction that the server's answer
//! will correct. What the client *does* own is the frame: which chunks are
//! meshed, where the camera is, and what the HUD says.

use std::sync::Arc;

use westworld_core::atlas::AtlasManifest;
use westworld_core::model::Model;
use westworld_core::{BlockId, Chunk, CHUNK_H, CHUNK_W};
use westworld_sim::{
    eye_height, PlayerInput, PlayerState, Sim, HORSE_WALK_SPEED, NPC_STRIDE, WALK_SPEED,
};

use crate::gltf::GltfModel;
use crate::math::{
    cross, look_at, multiply, normalize, perspective, project, view_direction, Mat4,
};
use crate::mesh::{mesh_chunk, Mesh, Sun};
use crate::model_mesh::{mesh_model, seat, Pose};
use crate::predict::{Plan, Predictor};
use crate::render::Frame;
use crate::stream::{chunk_of, StreamStats, Streamer, WANT_RADIUS};
use crate::world::ChunkStore;

/// The vertical field of view, in radians. Seventy degrees is a comfortable
/// first-person view without the fish-eye a wider one gives a voxel world.
pub const FOV: f32 = 70.0 * std::f32::consts::PI / 180.0;
/// How far the camera can see, in blocks.
pub const FAR: f32 = 400.0;
/// The near plane. Close enough to walk up to a wall, far enough that a
/// 24-bit depth buffer does not fight.
pub const NEAR: f32 = 0.08;

/// How many blocks of ground one full stride of the horse's gait covers.
/// The gait is distance over stride, so a horse's legs move with the ground
/// it covers rather than with the clock: a horse that is not going anywhere
/// is not walking on the spot.
pub const HORSE_STRIDE: f32 = 2.4;
/// How many blocks of ground one full stride of a wandering animal covers.
/// The gait is distance over stride (D47), and this is the animal's own
/// number: it is a third of the horse's scale, so its stride is a third of
/// the horse's.
pub const ANIMAL_STRIDE: f32 = 0.8;
/// How many blocks of ground one full stride of the drive's dog covers
/// (D144, roadmap F8). The dog is a third again smaller than the ox and
/// works at a trot, so its stride is its own number between the two.
pub const DOG_STRIDE: f32 = 0.55;
/// The door's own stopping point, mirrored from the server's `doors.rs`
/// (D112's flap): the server clamps the published angle at ±1.9 radians —
/// the leaf bangs against the jamb and no further, and the server never
/// publishes past it. The drawn angle is a picture of that swing (D148),
/// so the ease must not draw the leaf through the stop the server will
/// never let it into: an eased leaf that overshoots its publication is
/// bounded by the jamb too, exactly as the published flap is.
pub const MAX_SWING: f32 = 1.9;

/// One horse, as the server published it (`GET /entities`).
#[derive(Clone, Debug, PartialEq)]
pub struct HorseEntity {
    pub id: u32,
    /// The hooves.
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// How far it has travelled, which is what its gait is made of.
    pub distance: f32,
    /// The id of the client riding it, if any.
    pub rider: Option<String>,
    /// Where this client draws the horse this frame (D148, roadmap F28).
    /// The server publishes four times a second; a body drawn only when a
    /// publication arrives moves in steps a person can see, so the drawn
    /// position chases the published one **carried forward by the published
    /// velocity for as long as the publication is old** (`age`) — the exact
    /// rule the other players' bodies are carried by.
    pub drawn: [f32; 3],
    /// How long ago the server published this body, in seconds. It is what
    /// the velocity is extrapolated over, and it is reset by a new
    /// publication — so a body that has stopped is drawn where the server
    /// says it is, and not half a block past it.
    pub age: f32,
}

/// One usable thing, as the server published it (`GET /entities`'
/// `usable`, roadmap F29): a place a panel is bound to, its stand, and
/// the reach that place's own endpoint measures. The board's face and the
/// store's counter are the town's two; the list is the server's to build
/// and the client's to prompt from — whether the panel opens is the
/// server's decision (D30/D32).
#[derive(Clone, Debug, PartialEq)]
pub struct UsableEntity {
    /// What it is: `board` or `shop` — the kinds the server publishes.
    pub kind: String,
    /// Where it stands: the x and the z of its face.
    pub position: [f32; 2],
    /// How far it reaches — the same number the place's own endpoint
    /// measures with (`board.rs`'s `BOARD_REACH`, `shop.rs`'s
    /// `SHOP_REACH`) — so a prompt never promises what a validation
    /// would refuse.
    pub radius: f32,
    /// The place's own name, when it has one (the store's); the board
    /// wears no name.
    pub name: Option<String>,
}

/// One mark the page may draw over a thing that is in reach (roadmap
/// F29's art half, D152): where the thing's anchor lands on the screen, in
/// normalized device coordinates, and what the thing is. The client owns
/// the arithmetic — the mark rides the frame's own camera — and the page
/// owns the pixels: a mark is a shape, not a glyph, so the type system is
/// not involved (D82).
#[derive(Clone, Debug, PartialEq)]
pub struct ReachMark {
    /// What wears the mark: `board`, `shop`, or `horse`.
    pub kind: &'static str,
    /// Where the anchor lands on the screen: -1 is the left/bottom edge,
    /// +1 the right/top. The page maps it to CSS pixels.
    pub ndc: [f32; 2],
}

/// How far above a place's own ground its mark floats (D152): high enough
/// to clear a reader's head and the board's top, low enough to still read
/// as standing over the thing itself.
pub const MARK_LIFT: f32 = 2.7;

/// How far above a horse's hooves its mark floats (D152): over the
/// withers, clear of a rider's hat.
pub const MARK_HORSE_LIFT: f32 = 1.9;

/// What `E` does, as the server's publications say it should (roadmap
/// F29): the client's guess at the action, built only from what the
/// server published. The server still decides — a request the guess
/// sends is answered on its own merits (D30/D32).
#[derive(Clone, Debug, PartialEq)]
pub enum UseAction {
    /// Read the town board.
    Board,
    /// Trade at the store, by its name when the server gave one.
    Shop(Option<String>),
    /// Ride the nearest horse no one rides.
    Ride,
    /// Get off the horse this client rides.
    Dismount,
}

/// One NPC, as the server published it (`GET /entities`).
#[derive(Clone, Debug, PartialEq)]
pub struct NpcEntity {
    pub id: u32,
    /// The feet.
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// How far it has walked, which is what its gait is made of.
    pub distance: f32,
    /// The name of the building it is at, or walking to.
    pub stop: String,
    pub walking: bool,
    /// The hour its current stop began.
    pub hour: f32,
    /// Where this client draws the townsman this frame (D148, roadmap
    /// F28), carried by the same rule the horse's `drawn` is.
    pub drawn: [f32; 3],
    /// How long ago the server published this body, in seconds.
    pub age: f32,
}

/// One animal of the herd, as the server published it (`GET /animals`).
///
/// An animal is a body the server owns and publishes, exactly as a horse and
/// the townsman are (D30's rule a sixth time): this client decides neither
/// where it is nor where it is going.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimalEntity {
    pub id: u32,
    /// The feet, as published.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub yaw: f32,
    /// How far it has wandered, which is what its gait is made of (D47).
    pub distance: f32,
    /// Which brand this animal wears (D143, roadmap F7): an index into the
    /// herd's brand decals. The server owns it — the client draws the brand
    /// it is told and never invents one — and an index past the decals the
    /// client fetched simply wears no brand, the way a missing GLB leaves a
    /// figure unarmed.
    pub brand: u32,
    /// Where this client draws the animal this frame (D148, roadmap F28),
    /// carried by the same rule the horse's `drawn` is: the herd that
    /// grazes in four-times-a-second steps is the slideshow Kyle named.
    pub drawn: [f32; 3],
    /// How long ago the server published this body, in seconds.
    pub age: f32,
}

/// One of the drive's cattle dogs, as the server published it (`GET
/// /entities`' `dogs`, D144 roadmap F8).
///
/// A dog is a body the server owns and publishes, exactly as a horse and the
/// herd are (D30's rule a seventh time): this client decides neither where it
/// is nor where it is going. The server steers it at the herd's centre; the
/// client draws the gait its distance is made of.
#[derive(Clone, Debug, PartialEq)]
pub struct DogEntity {
    pub id: u32,
    /// The paws, as published.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub yaw: f32,
    /// How far it has worked, which is what its gait is made of (D47).
    pub distance: f32,
    /// Where this client draws the dog this frame (D148, roadmap F28),
    /// carried by the same rule the horse's `drawn` is.
    pub drawn: [f32; 3],
    /// How long ago the server published this body, in seconds.
    pub age: f32,
}

/// One of the town's claim stakes, as the server published it (`GET
/// /entities`' `stakes`, D145 roadmap F9).
///
/// A stake is a body the server owns and places, exactly as the herd and the
/// dogs are (D30's rule an eighth time): this client decides neither where it
/// stands nor which way it looks. The stake is static — the server placed it
/// at startup on the plat's corner — so the pose carries the published
/// position and yaw and nothing else: no gait, no stride, nothing for the
/// client to advance.
#[derive(Clone, Debug, PartialEq)]
pub struct StakeEntity {
    /// The surface under the stake, as published (D148): the top of the
    /// ground block, where a body stands. The GLB's origin is the base of
    /// the post, and the base rests on that surface.
    pub position: [f32; 3],
    pub yaw: f32,
}

/// The surveyor's station, as the server published it (`GET /entities`'
/// `stations`, D146 roadmap F9): the theodolite he left standing where he
/// laid the plat out. A static body like a stake — the client decides neither
/// where it stands nor which way its scope looks.
#[derive(Clone, Debug, PartialEq)]
pub struct StationEntity {
    /// The surface under the tripod's middle foot, as published (D148).
    pub position: [f32; 3],
    pub yaw: f32,
}

/// The town's telegraph sounder, as the server published it (`GET
/// /entities`' `sounders`, D147 roadmap F11): the instrument the town's wire
/// lands on, standing at the foot of its own line. A static body like a stake
/// and a station — the client decides neither where it stands nor which way
/// its face looks, and there is nothing for it to advance.
///
/// **The lever does not swing.** The rig moves it (the spec's pose test
/// measures 0.115 m of travel), and when the server one day publishes a click
/// — F11's half-life, F13's traffic — this is the channel it would ride.
/// Today the pose carries gait and stride zero, like every other static body.
#[derive(Clone, Debug, PartialEq)]
pub struct SounderEntity {
    /// The surface under the stand, as published (D148): the top of the
    /// boardwalk block, where a body stands.
    pub position: [f32; 3],
    pub yaw: f32,
}

/// One leaf of one swinging door, as the server published it (`GET
/// /entities`' `doors`).
///
/// D112's rule, a fifth time: the server owns the angle, the spring and the
/// flap, and this client draws the angle it is told and predicts nothing
/// about the door. The hinge is the leaf's pivot; the leaf's GLB is built in
/// its closed orientation with the pin at the model origin, so the composite
/// is the hinge's position at the published yaw — no other placement exists.
/// The squeak tracks `vel`: a door nudged open is a quiet creak, one shoved
/// through is a proper flap.
pub struct DoorEntity {
    pub id: u32,
    /// Which leaf of the door: 0 hangs on the south jamb and reaches across
    /// the opening; 1 hangs on the north jamb and reaches back. The second
    /// leaf is the same GLB turned half a circle, because the leaf is
    /// symmetric front to back.
    pub leaf: u32,
    /// The pin's place in the world, at floor level.
    pub hinge: [f32; 3],
    /// The swing, radians, signed: positive toward the room, negative toward
    /// the street. Zero is closed.
    pub angle: f32,
    /// The angular velocity, radians per second — what the squeak tracks.
    pub vel: f32,
    /// The swing this client draws the leaf at this frame (D148, roadmap
    /// F28): the door is an angle, not a point, so it is carried by the
    /// same rule in the same units it is swung in — the published angle
    /// carried forward by the published angular velocity for as long as the
    /// publication is old, then eased toward it. A door whose swing snaps
    /// between publications is the slideshow in one leaf.
    pub drawn_angle: f32,
    /// How long ago the server published this leaf, in seconds.
    pub age: f32,
}

/// One **other** player, as the server published it (`GET /players`).
///
/// A remote player is a body the server owns and publishes, exactly as a
/// horse and the townsman are (D30's rule a fourth time): this client
/// decides neither where it is nor where it is going.
#[derive(Clone, Debug, PartialEq)]
pub struct RemotePlayer {
    pub client: String,
    /// The feet, as published.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub yaw: f32,
    /// The horse it rides, if any. A mounted player is drawn as the horse's
    /// rider, so this list must not draw it a second time.
    pub mounted: Option<u32>,
    /// Where the client draws the body this frame. The server publishes four
    /// times a second; a body drawn only when a publication arrives moves in
    /// steps a person can see, so the drawn position chases the published
    /// one **carried forward by the published velocity for as long as the
    /// publication is old** (`age`).
    pub drawn: [f32; 3],
    /// How long ago the server published this body, in seconds. It is what
    /// the velocity is extrapolated over, and it is reset by a new
    /// publication — so a body that has stopped is drawn where the server
    /// says it is, and not half a block past it.
    pub age: f32,
    /// How far it has walked, which is what its gait is made of (D47).
    pub distance: f32,
}

/// The world's clock, as the server published it. The client does not keep
/// time: it is told (D30's rule, applied to the hour).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldClock {
    pub hour: f32,
    pub label: String,
    pub night: bool,
    /// How much of the hour is light, as the server's own sky curve says
    /// (D61). The client draws it; it computes nothing.
    pub light: f32,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self {
            hour: 0.0,
            label: String::new(),
            night: false,
            light: 1.0,
        }
    }
}

/// The client's game.
pub struct Game {
    pub store: ChunkStore,
    pub streamer: Streamer,
    pub sim: Sim,
    pub atlas: AtlasManifest,
    pub sun: Sun,
    pub yaw: f32,
    pub pitch: f32,
    /// Smoothed frame time in milliseconds, for the HUD (D39).
    pub frame_ms: f32,
    /// How many chunks have been meshed since the client started.
    pub meshes_built: usize,
    /// How many quads the client has drawn geometry for.
    pub quads: usize,
    /// The generated models, fetched from the server (D18, D24). `None`
    /// until they arrive: a client with no models draws the country and no
    /// horses, rather than inventing one.
    pub horse_model: Option<Model>,
    pub rider_model: Option<Model>,
    /// The rigged GLB horse, fetched from the server (D124). When it is
    /// here, the horses are drawn from it instead of from the box channel's
    /// `horse_model`; the box model still seats the rider, because its
    /// saddle is the seat the simulation was written against.
    pub gltf_horse: Option<GltfModel>,
    /// The rigged GLB rider, fetched from the server (D126). When it is
    /// here, the rider of somebody else's horse is drawn from it instead of
    /// from the box channel's `rider_model`; the seat is still the box
    /// horse's saddle (D30), because the simulation's mounted eye height is
    /// written against it.
    pub gltf_rider: Option<GltfModel>,
    /// The generated townsman, fetched from the server (D18, D24).
    pub townsman_model: Option<Model>,
    /// The rigged GLB townsman, fetched from the server (D128). When it is
    /// here, the townsman is drawn from it instead of from the box channel's
    /// `townsman_model`; the gait is the same published one (D47), swung by
    /// the client exactly as the box channel swings it.
    pub gltf_townsman: Option<GltfModel>,
    /// The rigged GLB revolver, fetched from the server (D140). When it is
    /// here AND the townsman is drawn from `gltf_townsman`, the revolver is
    /// composited onto his right hip at his own yaw: it is built in holstered
    /// orientation with its origin at the frame, so it hangs from the holster
    /// the townsman's spec wears. Optional the same way the cast's are — a
    /// server without it leaves its figures unarmed, and a box townsman never
    /// wears one, because the box channel has no holster to hang it from.
    pub gltf_revolver: Option<GltfModel>,
    /// The rigged GLB branding iron, fetched from the server (D143, roadmap
    /// F7). When it is here AND the townsman is drawn from `gltf_townsman`,
    /// the iron rides in the townsman's left hand — the hand opposite the
    /// revolver's hip — through the posed bone frame of his forearm, so it
    /// swings with the arm it is carried in. Optional the same way the cast's
    /// are: a server without it leaves its figures without one, and a box
    /// townsman never carries one, because the box channel has no hand to
    /// attach it to.
    pub gltf_iron: Option<GltfModel>,
    /// The rigged GLB cattleman's hat, fetched from the server (D143, roadmap
    /// F7). When it is here AND the townsman is drawn from `gltf_townsman`,
    /// the hat rides his head at a static offset — the head bone is not in
    /// the client's swing table, so the hat rides the figure untouched. The
    /// GLB townsman's own spec grows no hat of its own: the hat is the
    /// pipeline's prop, composited, the way the revolver is (D140), so the
    /// same GLB can wear on a figure the feature half adds tomorrow.
    pub gltf_hat: Option<GltfModel>,
    /// The rigged GLB brand decals, fetched from the server (D143, roadmap
    /// F7), one per brand, indexed by the published brand. When the herd ox
    /// is drawn from `gltf_animal` and an animal's brand is here, the decal
    /// is composited onto its flanks at the animal's own position and yaw.
    /// Optional the same way the cast's are: a server without them leaves
    /// its herd unbranded. A slot is `None` when the server had no decal for
    /// that brand: the animal wears no brand — a gap never shifts the herd's
    /// brands along.
    pub gltf_brands: Vec<Option<GltfModel>>,
    /// The generated standing player, fetched from the server (D18, D24).
    /// This is what a second tab draws the first one's body with.
    pub player_model: Option<Model>,
    /// The generated animal, fetched from the server (D18, D24).
    pub animal_model: Option<Model>,
    /// The rigged GLB herd ox, fetched from the server (D130). When it is
    /// here, the herd is drawn from it instead of from the box channel's
    /// `animal_model` — one of the two, never both, the rule D124 set for the
    /// horse and D128 for the townsman. Its root is the ground under the
    /// chest, the same origin the box animal is drawn at, so the swap does
    /// not move the herd.
    pub gltf_animal: Option<GltfModel>,
    /// The rigged GLB cattle dog, fetched from the server (D144, roadmap
    /// F8). When it is here, the drive's dogs are drawn from it; when it is
    /// not, the drive simply has no dog to draw — the same optional the cast's
    /// GLBs are. Its root is the ground under the chest, the same origin the
    /// herd ox is drawn at, because the server publishes it the same way.
    pub gltf_dog: Option<GltfModel>,
    /// The rigged GLB saloon door leaf, fetched from the server (D142,
    /// roadmap F6). When it is here, the server's published door leaves are
    /// drawn from it at their published angles; when it is not, the doors
    /// simply are not drawn, the way a missing GLB leaves a figure unarmed.
    /// The leaf is built in its closed orientation with the pin at the model
    /// origin, so the composite is the hinge's position at the published
    /// yaw — the pose carries yaw only, and a door that needed pitch would
    /// need a different channel.
    pub gltf_door: Option<GltfModel>,
    /// The rigged GLB claim stake, fetched from the server (D145, roadmap
    /// F9). When it is here, the plat's stakes are drawn from it; when it is
    /// not, the plat simply stands unstaked — the same optional the cast's
    /// GLBs are. Its origin is the base of the post, and the server publishes
    /// the surface the base rests on (D148).
    pub gltf_stake: Option<GltfModel>,
    /// The rigged GLB surveyor's theodolite, fetched from the server (D146,
    /// roadmap F9). When it is here, the surveyor's station is drawn from it;
    /// when it is not, the plat stands staked and unsurveyed — the same
    /// optional the cast's GLBs are. Its origin is the base of the tripod,
    /// and the server publishes the surface the base rests on (D148).
    pub gltf_station: Option<GltfModel>,
    /// The rigged GLB telegraph sounder, fetched from the server (D147,
    /// roadmap F11). When it is here, the town's instrument is drawn from it;
    /// when it is not, the country simply has no sounder at the foot of its
    /// line — the same optional the cast's GLBs are. Its origin is the base
    /// of the plinth, and the server publishes the surface the base rests on
    /// (D148).
    pub gltf_sounder: Option<GltfModel>,
    /// Every horse the server owns, as last published.
    pub entities: Vec<HorseEntity>,
    /// Every usable thing the server published, as last published
    /// (roadmap F29): the places `E` opens.
    pub usable: Vec<UsableEntity>,
    /// How far a horse reaches for a rider, as the server published it
    /// (roadmap F29). Zero until the server says so: no prompt, no
    /// guess.
    pub mount_reach: f32,
    /// Every NPC the server owns, as last published.
    pub npcs: Vec<NpcEntity>,
    /// Every animal of the herd the server owns, as last published.
    pub animals: Vec<AnimalEntity>,
    /// Every dog of the drive the server owns, as last published (D144).
    pub dogs: Vec<DogEntity>,
    /// Every claim stake the server owns, as last published (D145).
    pub stakes: Vec<StakeEntity>,
    /// The surveyor's station the server set up, as last published (D146).
    pub stations: Vec<StationEntity>,
    /// The town's telegraph sounders the server set up, as last published
    /// (D147).
    pub sounders: Vec<SounderEntity>,
    /// Every leaf of every swinging door the server owns, as last published
    /// (D112's mechanism, roadmap F6's instance).
    pub doors: Vec<DoorEntity>,
    /// Every **other** player the server owns, as last published.
    pub players: Vec<RemotePlayer>,
    /// The time of day, as the server last published it.
    pub clock: WorldClock,
    /// This client's id, so it knows which rider is itself.
    pub client: String,
    /// The horse this client rides, if any. The server decides (D30); this is
    /// the client's copy of that answer.
    pub mounted: Option<u32>,
    /// Whether the town's bodies are carried between publications (D148,
    /// roadmap F28): true, the default, is the smooth town — every published
    /// body is drawn where this client is drawing it, carried by its
    /// published velocity and eased toward it, exactly as the other players'
    /// bodies are. False is the negative control `?ease=0`: every body is
    /// drawn **at** its publication, the way the client drew the town before
    /// F28 — the slideshow, kept as the proof's other half.
    pub body_ease: bool,
}

impl Game {
    pub fn new(atlas: AtlasManifest) -> Self {
        Self {
            store: ChunkStore::new(),
            streamer: Streamer::new(),
            sim: Sim::new(),
            atlas,
            sun: Sun::default(),
            yaw: 0.0,
            pitch: 0.0,
            frame_ms: 0.0,
            meshes_built: 0,
            quads: 0,
            horse_model: None,
            rider_model: None,
            gltf_horse: None,
            gltf_rider: None,
            townsman_model: None,
            gltf_townsman: None,
            gltf_revolver: None,
            gltf_iron: None,
            gltf_hat: None,
            gltf_brands: Vec::new(),
            gltf_animal: None,
            gltf_dog: None,
            gltf_door: None,
            gltf_stake: None,
            gltf_station: None,
            gltf_sounder: None,
            player_model: None,
            animal_model: None,
            entities: Vec::new(),
            usable: Vec::new(),
            mount_reach: 0.0,
            npcs: Vec::new(),
            animals: Vec::new(),
            dogs: Vec::new(),
            stakes: Vec::new(),
            stations: Vec::new(),
            sounders: Vec::new(),
            doors: Vec::new(),
            players: Vec::new(),
            clock: WorldClock::default(),
            client: String::new(),
            mounted: None,
            body_ease: true,
        }
    }

    /// The generated models arrived from the server.
    pub fn set_models(&mut self, horse: Model, rider: Model) {
        self.horse_model = Some(horse);
        self.rider_model = Some(rider);
    }

    /// The rigged GLB horse arrived from the server (D124).
    pub fn set_gltf_horse(&mut self, horse: GltfModel) {
        self.gltf_horse = Some(horse);
    }

    /// The rigged GLB rider arrived from the server (D126).
    pub fn set_gltf_rider(&mut self, rider: GltfModel) {
        self.gltf_rider = Some(rider);
    }

    /// The rigged GLB townsman arrived from the server (D128).
    pub fn set_gltf_townsman(&mut self, townsman: GltfModel) {
        self.gltf_townsman = Some(townsman);
    }

    /// The rigged GLB revolver arrived from the server (D140).
    pub fn set_gltf_revolver(&mut self, revolver: GltfModel) {
        self.gltf_revolver = Some(revolver);
    }

    /// The rigged GLB branding iron arrived from the server (D143).
    pub fn set_gltf_iron(&mut self, iron: GltfModel) {
        self.gltf_iron = Some(iron);
    }

    /// The rigged GLB cattleman's hat arrived from the server (D143).
    pub fn set_gltf_hat(&mut self, hat: GltfModel) {
        self.gltf_hat = Some(hat);
    }

    /// The rigged GLB brand decals arrived from the server (D143), in brand
    /// order: the decal at index `i` wears on an animal published with brand
    /// `i`.
    pub fn set_gltf_brands(&mut self, brands: Vec<Option<GltfModel>>) {
        self.gltf_brands = brands;
    }

    /// The rigged GLB saloon door leaf arrived from the server (D142).
    pub fn set_gltf_door(&mut self, door: GltfModel) {
        self.gltf_door = Some(door);
    }

    /// The swinging door leaves the server published (D112's mechanism).
    pub fn set_doors(&mut self, doors: Vec<DoorEntity>) {
        let ease = self.body_ease;
        Self::carry_drawn(
            ease,
            &mut self.doors,
            doors,
            |a: &DoorEntity, b: &DoorEntity| a.id == b.id && a.leaf == b.leaf,
            |old: &DoorEntity, new: &mut DoorEntity| new.drawn_angle = old.drawn_angle,
        );
    }

    /// Carry the drawn state of the bodies this client was already drawing
    /// from one publication to the next (D148, roadmap F28): a body the new
    /// publication holds keeps the `drawn` position and the gait it had, so
    /// a new publication is not a teleport and a walk is not a march on the
    /// spot — the exact rule `set_players` has always carried the other
    /// players by. A body this client has never drawn starts where the
    /// server says it is.
    ///
    /// With the ease off (`?ease=0`, the negative control) nothing is
    /// carried: the parsed values win as they stand, and the town is drawn
    /// **at** its publications, the way it was drawn before F28.
    fn carry_drawn<T>(
        ease: bool,
        list: &mut Vec<T>,
        published: Vec<T>,
        same: impl Fn(&T, &T) -> bool,
        carry: impl Fn(&T, &mut T),
    ) {
        let previous = std::mem::take(list);
        *list = published
            .into_iter()
            .map(|mut body| {
                if ease {
                    if let Some(old) = previous.iter().find(|o| same(o, &body)) {
                        carry(old, &mut body);
                    }
                }
                body
            })
            .collect();
    }

    /// D140: where the revolver hangs. Its origin is the frame — where the
    /// hand would be — and the offset puts that frame at the mouth of the
    /// townsman's holster: a hand's breadth outboard of the hip, a little
    /// behind its centreline, at the belt. The offset is in the model's
    /// exported frame (+x is the figure's right, +y up, and the export's z
    /// flip makes "a touch behind him" +z) and is turned by the figure's own
    /// yaw with the same rotation `GltfModel::mesh` applies to its vertices,
    /// so the gun stays on the same hip at every heading. The gait is
    /// zeroed on purpose: the revolver's bones are not in the client's swing
    /// table, and a hanging gun does not march.
    fn hip_pose(npc: &NpcEntity) -> Pose {
        const HIP: [f32; 3] = [0.172, 1.03, 0.06];
        let (s, c) = (npc.yaw.sin(), npc.yaw.cos());
        Pose {
            position: [
                // The drawn place, not the published one (D148, roadmap
                // F28): the gun rides the body this client is drawing, or it
                // detaches from it four times a second.
                npc.drawn[0] + c * HIP[0] + s * HIP[2],
                npc.drawn[1] + HIP[1],
                npc.drawn[2] - s * HIP[0] + c * HIP[2],
            ],
            yaw: npc.yaw,
            gait: 0.0,
            stride: 0.0,
        }
    }

    /// The branding iron's grip (D143, roadmap F7): the townsman's left fist,
    /// where the fingers close — the same frame-offset rule `hip_pose` is
    /// built on, mirrored to the hand opposite the revolver's hip. The
    /// offsets are in the figure's own frame — right, up, forward — the way
    /// HIP is: the spec's hand sits at x = -0.21 (the left side), 0.87 up and
    /// 0.14 ahead of the body's centre, and the exported model's forward is
    /// its -z, the way the holster's -0.06 in the spec becomes the +0.06 in
    /// HIP.
    const IRON_GRIP: [f32; 3] = [-0.21, 0.87, -0.14];

    /// The cattleman's hat's head pose (D143): the townsman's position and
    /// yaw with the head offset applied — the crown of the head, where the
    /// GLB townsman's own square hat sat before the prop replaced it. The
    /// head bone is not in the swing table, so the hat rides the figure
    /// untouched and the offset is static, the way the revolver's hip is.
    fn head_pose(npc: &NpcEntity) -> Pose {
        let (s, c) = (npc.yaw.sin(), npc.yaw.cos());
        // The crown of the head, in the figure's own frame — right, up,
        // forward — the way HIP is: the head sits 0.04 ahead of the body's
        // centre and the hat's brim rests at 1.83, where the GLB townsman's
        // own square hat sat before the prop replaced it (D143).
        const HEAD: [f32; 3] = [0.0, 1.83, -0.04];
        Pose {
            position: [
                // The drawn place, for the same reason the hip is (D148).
                npc.drawn[0] + c * HEAD[0] + s * HEAD[2],
                npc.drawn[1] + HEAD[1],
                npc.drawn[2] - s * HEAD[0] + c * HEAD[2],
            ],
            yaw: npc.yaw,
            gait: 0.0,
            stride: 0.0,
        }
    }

    /// The NPC's placement matrix (D143): the figure's position, turned by its
    /// yaw about the vertical — the same transform `mesh` builds from a
    /// `Pose`, expressed whole so a prop riding a bone frame composes with it
    /// through one rule instead of two.
    fn npc_place(npc: &NpcEntity) -> crate::gltf::Mat4 {
        let (s, c) = (npc.yaw.sin(), npc.yaw.cos());
        // The drawn place, so the iron rides the body this client is drawing
        // (D148, roadmap F28) — the same rule the hip and the head are built
        // on.
        crate::gltf::from_parts([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], npc.drawn)
    }

    /// The rigged GLB herd ox arrived from the server (D130).
    pub fn set_gltf_animal(&mut self, animal: GltfModel) {
        self.gltf_animal = Some(animal);
    }

    /// The generated townsman arrived from the server.
    pub fn set_townsman(&mut self, model: Model) {
        self.townsman_model = Some(model);
    }

    /// The generated standing player arrived from the server.
    pub fn set_player_model(&mut self, model: Model) {
        self.player_model = Some(model);
    }

    /// The other players the server published. This client's own body is
    /// dropped here and nowhere else: the camera is inside that body, and a
    /// head drawn around the camera is a wall across the view.
    pub fn set_players(&mut self, published: Vec<RemotePlayer>) {
        let own = self.client.clone();
        let previous = std::mem::take(&mut self.players);
        self.players = published
            .into_iter()
            .filter(|p| p.client != own)
            .map(|mut p| {
                if let Some(old) = previous.iter().find(|o| o.client == p.client) {
                    // A body the client was already drawing keeps its drawn
                    // position and its gait, so a new publication is not a
                    // teleport and a walk is not a march on the spot.
                    p.drawn = old.drawn;
                    p.distance = old.distance;
                }
                p
            })
            .collect();
    }

    /// Carry the other players' bodies from one frame to the next. They are
    /// published four times a second and drawn sixty times a second, so the
    /// drawn position is carried by the published velocity and then eased
    /// toward the published position — the same idea as the camera's ease
    /// when the server corrects this client's own body (D30).
    pub fn advance_players(&mut self, dt: f32) {
        // Twenty a second: fast enough that a walking body's drawn position
        // lags the published one by about a seventh of a block (a slower ease
        // leaves it a stride behind), slow enough that a correction is not a
        // visible jump.
        let k = 1.0 - (-dt * 20.0).exp();
        for p in &mut self.players {
            // A publication that stops arriving must not carry a body off
            // into the distance: the extrapolation is capped at a second,
            // which is four missed polls.
            p.age = (p.age + dt).min(1.0);
            for axis in 0..3 {
                let target = p.position[axis] + p.velocity[axis] * p.age;
                p.drawn[axis] += (target - p.drawn[axis]) * k;
            }
            let speed = (p.velocity[0] * p.velocity[0] + p.velocity[2] * p.velocity[2]).sqrt();
            p.distance += speed * dt;
        }
    }

    /// Carry every body the town moves from one frame to the next (D148,
    /// roadmap F28) — the horses, the townsman, the herd, the drive's dogs
    /// and the saloon doors' leaves — by the **exact rule** the other
    /// players' bodies are carried by, not a second one of its own: the
    /// drawn position is carried forward by the published velocity for as
    /// long as the publication is old, capped at one second (four missed
    /// polls) so a body that stops comes to rest *on* its publication, and
    /// eased toward it twenty times a second. The doors are the same rule in
    /// the units they are swung in: the drawn swing is the published angle
    /// carried forward by the published angular velocity, then eased toward
    /// it; a door whose velocity has published zero comes to rest on its
    /// published angle.
    ///
    /// With the ease off (`?ease=0`, the negative control) every body is
    /// snapped to its publication every frame: the town is drawn in
    /// four-times-a-second steps, which is the defect this feature fixes,
    /// kept as the proof's other half.
    pub fn advance_bodies(&mut self, dt: f32) {
        if !self.body_ease {
            for h in &mut self.entities {
                h.drawn = h.position;
                h.age = 0.0;
            }
            for n in &mut self.npcs {
                n.drawn = n.position;
                n.age = 0.0;
            }
            for a in &mut self.animals {
                a.drawn = a.position;
                a.age = 0.0;
            }
            for d in &mut self.dogs {
                d.drawn = d.position;
                d.age = 0.0;
            }
            for d in &mut self.doors {
                d.drawn_angle = d.angle;
                d.age = 0.0;
            }
            return;
        }
        // Twenty a second: the players' own number — fast enough that a
        // walking body's drawn position lags the published one by about a
        // seventh of a block, slow enough that a correction is not a
        // visible jump.
        let k = 1.0 - (-dt * 20.0).exp();
        // One body, one frame: the rule written once and called for every
        // body in town, so the horses cannot drift from the rule the herd
        // is carried by.
        let one = |age: &mut f32,
                   drawn: &mut [f32; 3],
                   position: [f32; 3],
                   velocity: [f32; 3],
                   distance: &mut f32| {
            // A publication that stops arriving must not carry a body off
            // into the distance: the extrapolation is capped at a second,
            // which is four missed polls.
            *age = (*age + dt).min(1.0);
            for axis in 0..3 {
                let target = position[axis] + velocity[axis] * *age;
                drawn[axis] += (target - drawn[axis]) * k;
            }
            let speed = (velocity[0] * velocity[0] + velocity[2] * velocity[2]).sqrt();
            *distance += speed * dt;
        };
        for h in &mut self.entities {
            one(
                &mut h.age,
                &mut h.drawn,
                h.position,
                h.velocity,
                &mut h.distance,
            );
        }
        for n in &mut self.npcs {
            one(
                &mut n.age,
                &mut n.drawn,
                n.position,
                n.velocity,
                &mut n.distance,
            );
        }
        for a in &mut self.animals {
            one(
                &mut a.age,
                &mut a.drawn,
                a.position,
                a.velocity,
                &mut a.distance,
            );
        }
        for d in &mut self.dogs {
            one(
                &mut d.age,
                &mut d.drawn,
                d.position,
                d.velocity,
                &mut d.distance,
            );
        }
        for d in &mut self.doors {
            // The same rule, in the units the door is swung in. A flap that
            // overshoots its turning point is bounded by the ease and the
            // next publication, exactly as a walker's stride is; a door at
            // rest has published zero velocity and comes to rest on its
            // published angle.
            d.age = (d.age + dt).min(1.0);
            let target = d.angle + d.vel * d.age;
            d.drawn_angle += (target - d.drawn_angle) * k;
            // And the jamb: the extrapolated target can carry the drawn
            // leaf past the swing the server's own spring and damper stop
            // at (measured 2.31 radians at a slow frame rate against a
            // 1.9-radian stop) — the picture must not draw what the world
            // never lets happen.
            d.drawn_angle = d.drawn_angle.clamp(-MAX_SWING, MAX_SWING);
        }
    }

    /// The NPCs and the clock the server published.
    pub fn set_world_state(&mut self, npcs: Vec<NpcEntity>, clock: WorldClock) {
        let ease = self.body_ease;
        Self::carry_drawn(
            ease,
            &mut self.npcs,
            npcs,
            |a: &NpcEntity, b: &NpcEntity| a.id == b.id,
            |old: &NpcEntity, new: &mut NpcEntity| {
                new.drawn = old.drawn;
                new.distance = old.distance;
            },
        );
        self.clock = clock;
    }

    /// The horses the server published.
    pub fn set_entities(&mut self, entities: Vec<HorseEntity>) {
        let ease = self.body_ease;
        Self::carry_drawn(
            ease,
            &mut self.entities,
            entities,
            |a: &HorseEntity, b: &HorseEntity| a.id == b.id,
            |old: &HorseEntity, new: &mut HorseEntity| {
                new.drawn = old.drawn;
                new.distance = old.distance;
            },
        );
    }

    /// The herd the server published. An animal's gait is distance over
    /// stride (D47), exactly as the horse's and the townsman's are.
    pub fn set_animals(&mut self, animals: Vec<AnimalEntity>) {
        let ease = self.body_ease;
        Self::carry_drawn(
            ease,
            &mut self.animals,
            animals,
            |a: &AnimalEntity, b: &AnimalEntity| a.id == b.id,
            |old: &AnimalEntity, new: &mut AnimalEntity| {
                new.drawn = old.drawn;
                new.distance = old.distance;
            },
        );
    }

    /// The usable things the server published (roadmap F29). The stands
    /// are static — the board's face and the store's counter do not move
    /// — so there is nothing to carry between publications.
    pub fn set_usable(&mut self, usable: Vec<UsableEntity>) {
        self.usable = usable;
    }

    /// How far a horse reaches for a rider, as the server published it
    /// (roadmap F29).
    pub fn set_mount_reach(&mut self, reach: f32) {
        self.mount_reach = reach;
    }

    /// The drive's dogs the server published (D144, roadmap F8). A dog's gait
    /// is distance over its own stride, exactly as the herd's is.
    pub fn set_dogs(&mut self, dogs: Vec<DogEntity>) {
        let ease = self.body_ease;
        Self::carry_drawn(
            ease,
            &mut self.dogs,
            dogs,
            |a: &DogEntity, b: &DogEntity| a.id == b.id,
            |old: &DogEntity, new: &mut DogEntity| {
                new.drawn = old.drawn;
                new.distance = old.distance;
            },
        );
    }

    /// The rigged GLB cattle dog arrived from the server (D144).
    pub fn set_gltf_dog(&mut self, dog: GltfModel) {
        self.gltf_dog = Some(dog);
    }

    /// The town's claim stakes the server published (D145, roadmap F9).
    pub fn set_stakes(&mut self, stakes: Vec<StakeEntity>) {
        self.stakes = stakes;
    }

    /// The surveyor's station the server set up (D146, roadmap F9).
    pub fn set_stations(&mut self, stations: Vec<StationEntity>) {
        self.stations = stations;
    }

    /// The town's telegraph sounders the server set up (D147, roadmap F11).
    pub fn set_sounders(&mut self, sounders: Vec<SounderEntity>) {
        self.sounders = sounders;
    }

    /// The rigged GLB the town's sounder is drawn from (D147).
    pub fn set_gltf_sounder(&mut self, sounder: GltfModel) {
        self.gltf_sounder = Some(sounder);
    }

    /// The rigged GLB the surveyor's station is drawn from (D146).
    pub fn set_gltf_station(&mut self, station: GltfModel) {
        self.gltf_station = Some(station);
    }

    /// The rigged GLB claim stake arrived from the server (D145).
    pub fn set_gltf_stake(&mut self, stake: GltfModel) {
        self.gltf_stake = Some(stake);
    }

    /// The generated animal model arrived from the server.
    pub fn set_animal_model(&mut self, model: Model) {
        self.animal_model = Some(model);
    }

    /// The nearest animal to the player, and how far away it is. The client
    /// computes this for the *eye and the hand* — whether a swing reaches is
    /// the server's decision (D30).
    pub fn nearest_animal(&self) -> Option<(u32, f32)> {
        let own = self.sim.state();
        self.animals
            .iter()
            .map(|a| {
                let dx = a.position[0] - own.position[0];
                let dy = a.position[1] - own.position[1];
                let dz = a.position[2] - own.position[2];
                (a.id, (dx * dx + dy * dy + dz * dz).sqrt())
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// Ride a horse, or get off it. The body changes shape with the answer —
    /// a horse is taller and longer than a person — so the simulation is told
    /// here and not somewhere else.
    pub fn set_mounted(&mut self, horse: Option<u32>) {
        self.mounted = horse;
        self.sim.set_mounted(horse.is_some());
    }

    /// The nearest horse to the player, and how far away it is.
    pub fn nearest_horse(&self) -> Option<(u32, f32)> {
        let p = self.sim.state().position;
        self.entities
            .iter()
            .map(|h| {
                let dx = h.position[0] - p[0];
                let dy = h.position[1] - p[1];
                let dz = h.position[2] - p[2];
                (h.id, (dx * dx + dy * dy + dz * dz).sqrt())
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// The nearest horse no one rides, and how far away it is. A horse
    /// with a rider is not a question worth asking: the server refuses
    /// it (D30), so the prompt and the request both pass it by.
    pub fn nearest_free_horse(&self) -> Option<(u32, f32)> {
        let p = self.sim.state().position;
        self.entities
            .iter()
            .filter(|h| h.rider.is_none())
            .map(|h| {
                let dx = h.position[0] - p[0];
                let dy = h.position[1] - p[1];
                let dz = h.position[2] - p[2];
                (h.id, (dx * dx + dy * dy + dz * dz).sqrt())
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// The nearest usable thing the server published that stands within
    /// its own reach of this body, and how far — **horizontally**, the
    /// same measure the place's own endpoint uses (`board.rs` and
    /// `shop.rs` measure dx and dz only). The client computes this for
    /// the *prompt*: whether the panel opens is the server's decision
    /// (D30/D32).
    pub fn nearest_usable(&self) -> Option<(usize, f32)> {
        let p = self.sim.state().position;
        self.usable
            .iter()
            .enumerate()
            .filter_map(|(i, u)| {
                let dx = u.position[0] - p[0];
                let dz = u.position[1] - p[2];
                let d = (dx * dx + dz * dz).sqrt();
                (d <= u.radius).then_some((i, d))
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// What `E` would do, from the server's own publications (roadmap
    /// F29): the nearest thing in reach wins — a place within its
    /// published reach, or a free horse within the published mount
    /// reach — and a mounted body always answers for its own horse
    /// first. The client guesses; the server decides (D30/D32).
    pub fn use_action(&self) -> Option<UseAction> {
        if self.mounted.is_some() {
            return Some(UseAction::Dismount);
        }
        let p = self.sim.state().position;
        let mut best: Option<(f32, UseAction)> = None;
        for u in &self.usable {
            let dx = u.position[0] - p[0];
            let dz = u.position[1] - p[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d > u.radius {
                continue;
            }
            let action = match u.kind.as_str() {
                "board" => UseAction::Board,
                "shop" => UseAction::Shop(u.name.clone()),
                _ => continue,
            };
            if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, action));
            }
        }
        if self.mount_reach > 0.0 {
            if let Some((_, d)) = self.nearest_free_horse() {
                if d <= self.mount_reach && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, UseAction::Ride));
                }
            }
        }
        best.map(|(_, action)| action)
    }

    /// The prompt's words and kind, for the HUD to name what `E` will do
    /// (roadmap F29). The words are the client's — the house's voice,
    /// like the panel titles — and the facts behind them are the
    /// server's.
    pub fn use_prompt(&self) -> Option<(String, &'static str)> {
        match self.use_action()? {
            UseAction::Board => Some(("E — read the board".to_string(), "board")),
            UseAction::Shop(name) => match name {
                Some(name) => Some((format!("E — shop at the {name}"), "shop")),
                None => Some(("E — shop".to_string(), "shop")),
            },
            UseAction::Ride => Some(("E — ride".to_string(), "horse")),
            UseAction::Dismount => Some(("E — dismount".to_string(), "dismount")),
        }
    }

    /// The marks the page may draw over the things in reach (roadmap
    /// F29's art half, D152): every usable place standing within its own
    /// reach, and every free horse within the published mount reach — and
    /// nothing else. A mounted body wears no marks at all: `E` answers for
    /// its own horse first (D151), so a place's mark from the saddle would
    /// promise what `E` would refuse. Each mark is projected with the
    /// frame's own view-projection, ease and all, so it sits over the thing
    /// the player sees and not over where the server last published it.
    pub fn reach_marks(&self, aspect: f32, ease: [f32; 3]) -> Vec<ReachMark> {
        if self.mounted.is_some() {
            return Vec::new();
        }
        let vp = self.view_proj_at(aspect, ease);
        let p = self.sim.state().position;
        let mut out = Vec::new();
        for u in &self.usable {
            let dx = u.position[0] - p[0];
            let dz = u.position[1] - p[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d > u.radius {
                continue;
            }
            let kind = match u.kind.as_str() {
                "board" => "board",
                "shop" => "shop",
                _ => continue,
            };
            let ground = self.ground_surface(u.position[0], u.position[1], p[1]);
            if let Some(mark) = self.mark_at(
                &vp,
                kind,
                [u.position[0], ground + MARK_LIFT, u.position[1]],
            ) {
                out.push(mark);
            }
        }
        if self.mount_reach > 0.0 {
            for h in &self.entities {
                // A horse somebody rides is not free: the reach `E` guesses
                // with measures the free horses only (D151), and the mark
                // follows the same rule.
                if h.rider.is_some() {
                    continue;
                }
                let dx = h.position[0] - p[0];
                let dy = h.position[1] - p[1];
                let dz = h.position[2] - p[2];
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                if d > self.mount_reach {
                    continue;
                }
                // The reach is measured on the published position — the
                // server's number, the same one `use_action` guesses with —
                // and the anchor rides the drawn one, so the mark sits over
                // the horse the player sees (D148).
                if let Some(mark) = self.mark_at(
                    &vp,
                    "horse",
                    [h.drawn[0], h.drawn[1] + MARK_HORSE_LIFT, h.drawn[2]],
                ) {
                    out.push(mark);
                }
            }
        }
        out
    }

    /// One mark, projected: `None` when the anchor is behind the camera or
    /// off the frame — a mark the camera does not carry is no mark, and the
    /// page hides it. The small margin keeps a mark half-over the edge from
    /// popping out a whole mark's width before it is whole.
    fn mark_at(&self, vp: &Mat4, kind: &'static str, anchor: [f32; 3]) -> Option<ReachMark> {
        // The view-projection's w is the distance along the view axis: a
        // point behind the eye has w at or below zero, and dividing by it
        // would mirror the point to a place that reads as in front.
        let w = vp[3] * anchor[0] + vp[7] * anchor[1] + vp[11] * anchor[2] + vp[15];
        if w <= NEAR {
            return None;
        }
        let ndc = project(vp, anchor);
        if ndc[0].abs() > 1.05 || ndc[1].abs() > 1.05 {
            return None;
        }
        Some(ReachMark {
            kind,
            ndc: [ndc[0], ndc[1]],
        })
    }

    /// The surface a mark stands on in a column: the top of the topmost
    /// solid block plus one — the same rule the placement sites hold to
    /// (D148) — with the player's own ground as the fallback where the
    /// column's chunk has not arrived (a place in reach is a place the
    /// player stands next to, and the player's ground is the town's).
    fn ground_surface(&self, x: f32, z: f32, fallback: f32) -> f32 {
        let ix = x.floor() as i32;
        let iz = z.floor() as i32;
        for y in (0..CHUNK_H).rev() {
            if self.store.solid(ix, y as i32, iz) {
                return y as f32 + 1.0;
            }
        }
        fallback
    }

    /// This frame's entity geometry: a horse for every horse the server
    /// owns, and a rider for every horse that is being ridden — except the
    /// rider that is this client, because the camera is inside that rider's
    /// head and a head around the camera is a wall across the view.
    pub fn entity_meshes(&self) -> Vec<Mesh> {
        let mut out = Vec::with_capacity(self.entities.len() * 2 + self.npcs.len());
        let own = self.sim.state();
        if let Some(rider_model) = &self.rider_model {
            for entity in &self.entities {
                let mine = entity.rider.as_deref() == Some(self.client.as_str())
                    && !self.client.is_empty();
                // The horse this client rides is drawn where the client's own
                // predicted body is, not where the server's last publication put
                // it: the camera is the rider's eyes, and a horse drawn a frame
                // behind the camera is a horse that slides under it.
                let (position, yaw) = if mine {
                    (own.position, self.yaw)
                } else {
                    // Somebody else's horse is drawn where this client is
                    // drawing it (D148, roadmap F28), carried between the
                    // four-times-a-second publications — not at the last
                    // publication, which is the slideshow.
                    (entity.drawn, entity.yaw)
                };
                let speed = (entity.velocity[0] * entity.velocity[0]
                    + entity.velocity[2] * entity.velocity[2])
                    .sqrt();
                let pose = Pose {
                    position,
                    yaw,
                    gait: entity.distance / HORSE_STRIDE,
                    stride: (speed / HORSE_WALK_SPEED).clamp(0.0, 1.0),
                };
                // D124: the rigged GLB horse when the server sent one, the
                // box channel's horse when it did not. Same place, same
                // heading, same gait — one of the two, never both.
                match &self.gltf_horse {
                    Some(glb) => out.push(glb.mesh(&pose, &self.atlas, &self.store, &self.sun)),
                    None => {
                        if let Some(horse_model) = &self.horse_model {
                            out.push(mesh_model(
                                horse_model,
                                &pose,
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                    }
                }
                if entity.rider.is_some() && !mine {
                    // The seat is the box model's saddle: the simulation's
                    // mounted eye height is written against it (D124's test
                    // pins the GLB's back to within a few centimetres).
                    if let Some(horse_model) = self.horse_model.as_ref() {
                        let Some(seat) = seat(horse_model, &pose) else {
                            continue;
                        };
                        let rider = Pose {
                            position: seat,
                            ..pose
                        };
                        // D126: the rigged GLB rider when the server sent
                        // one, the box channel's rider when it did not. One
                        // of the two, never both — the same rule D124 set
                        // for the horse.
                        match &self.gltf_rider {
                            Some(glb) => {
                                out.push(glb.mesh(&rider, &self.atlas, &self.store, &self.sun))
                            }
                            None => out.push(mesh_model(
                                rider_model,
                                &rider,
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            )),
                        }
                    }
                }
            }
        }

        // The townsman. His gait is distance over stride, like the horse's
        // (D47), so a man who has stopped is not marching on the spot.
        // D128: the rigged GLB townsman when the server sent one, the box
        // channel's townsman when it did not — one of the two, never both,
        // the same rule D124 set for the horse and D126 for the rider.
        if self.gltf_townsman.is_some() || self.townsman_model.is_some() {
            for npc in &self.npcs {
                let speed =
                    (npc.velocity[0] * npc.velocity[0] + npc.velocity[2] * npc.velocity[2]).sqrt();
                let pose = Pose {
                    // Drawn where this client is drawing him (D148, roadmap
                    // F28): the townsman is carried between the publications
                    // exactly as the other players are.
                    position: npc.drawn,
                    yaw: npc.yaw,
                    gait: npc.distance / NPC_STRIDE,
                    stride: (speed / WALK_SPEED).clamp(0.0, 1.0),
                };
                match &self.gltf_townsman {
                    Some(glb) => {
                        out.push(glb.mesh(&pose, &self.atlas, &self.store, &self.sun));
                        // D140: the revolver on his hip, composited at the
                        // same yaw — one mesh per NPC, the gun riding with it.
                        if let Some(revolver) = &self.gltf_revolver {
                            out.push(revolver.mesh(
                                &Self::hip_pose(npc),
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                        // D143, roadmap F7: the cattleman's hat on his head.
                        // The head bone is not in the swing table, so the hat
                        // rides the figure untouched — a static offset, the
                        // same rule the revolver's hip offset is built on.
                        if let Some(hat) = &self.gltf_hat {
                            out.push(hat.mesh(
                                &Self::head_pose(npc),
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                        // D143, roadmap F7: the branding iron in his left
                        // hand — the hand opposite the revolver's hip. The
                        // iron rides the posed frame of the forearm bone that
                        // carries the hand, so it swings with the arm; at rest
                        // the frame is the identity's own and the iron hangs
                        // straight down from the fist, the way it is built to
                        // hang. A box townsman never carries one: the box
                        // channel has no hand to attach it to.
                        if let Some(iron) = &self.gltf_iron {
                            if let Some(frame) =
                                glb.attach_frame("fore_arm.R", pose.gait, pose.stride)
                            {
                                let place = Self::npc_place(npc);
                                let place = crate::gltf::mat_mul(
                                    &place,
                                    &crate::gltf::mat_mul(
                                        &frame,
                                        &crate::gltf::translation(Self::IRON_GRIP),
                                    ),
                                );
                                out.push(iron.mesh_at(
                                    &place,
                                    0.0,
                                    0.0,
                                    &self.atlas,
                                    &self.store,
                                    &self.sun,
                                ));
                            }
                        }
                    }
                    None => {
                        if let Some(model) = &self.townsman_model {
                            out.push(mesh_model(
                                model,
                                &pose,
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                    }
                }
            }
        }

        // The herd. An animal's gait is distance over stride (D47), exactly
        // as the horse's and the townsman's are, so a paused animal is not
        // marching on the spot.
        //
        // D130: the rigged ox takes over when the server sent one, and the
        // box animal is the fallback when it did not — one of the two, never
        // both, the same rule D124 set for the horse and D128 for the
        // townsman. Both channels are drawn at the same published position
        // with the same pose, so the swap changes the body and not the herd.
        if self.gltf_animal.is_some() || self.animal_model.is_some() {
            for animal in &self.animals {
                let speed = (animal.velocity[0] * animal.velocity[0]
                    + animal.velocity[2] * animal.velocity[2])
                    .sqrt();
                let pose = Pose {
                    // Drawn where this client is drawing it (D148, roadmap
                    // F28): the herd is carried between the publications —
                    // a cow that steps four times a second is the slideshow.
                    position: animal.drawn,
                    yaw: animal.yaw,
                    gait: animal.distance / ANIMAL_STRIDE,
                    stride: (speed / WALK_SPEED).clamp(0.0, 1.0),
                };
                match &self.gltf_animal {
                    Some(gltf) => {
                        out.push(gltf.mesh(&pose, &self.atlas, &self.store, &self.sun));
                        // D143, roadmap F7: the brand on its flank, at the
                        // brand the server published. The decal is the ox's
                        // own frame — its root is the ground under the chest,
                        // the same origin the body rides on — so the composite
                        // is the animal's pose, gait zeroed: the barrel does
                        // not swing, the legs do, and the brand is on the
                        // barrel. An animal whose brand the client has no
                        // decal for wears none, the way a missing GLB leaves a
                        // figure unarmed.
                        if let Some(decal) = self
                            .gltf_brands
                            .get(animal.brand as usize)
                            .and_then(|d| d.as_ref())
                        {
                            out.push(decal.mesh(
                                &Pose {
                                    position: animal.drawn,
                                    yaw: animal.yaw,
                                    gait: 0.0,
                                    stride: 0.0,
                                },
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                    }
                    None => {
                        if let Some(model) = &self.animal_model {
                            out.push(mesh_model(
                                model,
                                &pose,
                                &self.atlas,
                                &self.store,
                                &self.sun,
                            ));
                        }
                    }
                }
            }
        }

        // The drive's dogs (D144, roadmap F8): bodies the server owns and
        // steers at the herd's centre, drawn exactly as the herd is — the
        // rigged GLB when the server sent one, and nothing at all when it did
        // not, the way a missing GLB leaves a figure unarmed. There is no box
        // channel for the dog: it was born through the general pipeline (D122)
        // and it does not predate it.
        if let Some(gltf) = &self.gltf_dog {
            for dog in &self.dogs {
                let speed =
                    (dog.velocity[0] * dog.velocity[0] + dog.velocity[2] * dog.velocity[2]).sqrt();
                let pose = Pose {
                    // Drawn where this client is drawing it (D148, roadmap
                    // F28): the dog is carried between the publications,
                    // the way the herd it herds is.
                    position: dog.drawn,
                    yaw: dog.yaw,
                    gait: dog.distance / DOG_STRIDE,
                    stride: (speed / WALK_SPEED).clamp(0.0, 1.0),
                };
                out.push(gltf.mesh(&pose, &self.atlas, &self.store, &self.sun));
            }
        }

        // The town's claim stakes (D145, roadmap F9): bodies the server
        // placed at startup and publishes the way the herd and the dogs are
        // (D30). A stake is static — the pose carries the published position
        // and yaw, gait and stride zero, and there is nothing for the client
        // to advance. There is no box channel for the stake: it was born
        // through the general pipeline (D122).
        if let Some(gltf) = &self.gltf_stake {
            for stake in &self.stakes {
                out.push(gltf.mesh(
                    &Pose {
                        position: stake.position,
                        yaw: stake.yaw,
                        gait: 0.0,
                        stride: 0.0,
                    },
                    &self.atlas,
                    &self.store,
                    &self.sun,
                ));
            }
        }

        // The surveyor's station (D146, roadmap F9): a static body the
        // server set up beside the stakes it published. The pose carries the
        // published position and yaw, gait and stride zero — a tripod does
        // not walk.
        if let Some(gltf) = &self.gltf_station {
            for station in &self.stations {
                out.push(gltf.mesh(
                    &Pose {
                        position: station.position,
                        yaw: station.yaw,
                        gait: 0.0,
                        stride: 0.0,
                    },
                    &self.atlas,
                    &self.store,
                    &self.sun,
                ));
            }
        }

        // The town's telegraph sounder (D147, roadmap F11): a static body the
        // server set up at the foot of its own line. The pose carries the
        // published position and yaw, gait and stride zero — an instrument
        // does not walk, and its lever does not swing until the server has a
        // click to publish.
        if let Some(gltf) = &self.gltf_sounder {
            for sounder in &self.sounders {
                out.push(gltf.mesh(
                    &Pose {
                        position: sounder.position,
                        yaw: sounder.yaw,
                        gait: 0.0,
                        stride: 0.0,
                    },
                    &self.atlas,
                    &self.store,
                    &self.sun,
                ));
            }
        }

        // The saloon's swinging doors (D112's mechanism, roadmap F6). The
        // server owns the angle and the flap; this client draws the angle it
        // is told at the hinge it is told, and predicts nothing (D24, D30).
        //
        // The yaw is derived, not published: the leaf's GLB is built in its
        // closed orientation with the pin at the model origin and the leaf
        // running out along +x, and the pose carries yaw only. Leaf 0 hangs
        // on the south jamb and reaches across the opening (+z when closed),
        // so closed is -π/2 and the server's positive angle — swung toward
        // the room — carries it past that; leaf 1 hangs on the north jamb and
        // reaches back (-z when closed), so closed is +π/2 and the same
        // angle carries it the other way round the pin. Both leaves are the
        // same GLB: the leaf is symmetric front to back, and a second model
        // for the second leaf would be a second thing to keep in step.
        if let Some(door) = &self.gltf_door {
            for d in &self.doors {
                let yaw = if d.leaf == 0 {
                    -std::f32::consts::FRAC_PI_2 - d.drawn_angle
                } else {
                    std::f32::consts::FRAC_PI_2 + d.drawn_angle
                };
                out.push(door.mesh(
                    &Pose {
                        position: d.hinge,
                        yaw,
                        gait: 0.0,
                        stride: 0.0,
                    },
                    &self.atlas,
                    &self.store,
                    &self.sun,
                ));
            }
        }

        // The other players. A body on foot is drawn here; a body on a horse
        // is drawn as that horse's rider above, because one man on one horse
        // drawn twice is two men on one horse.
        if let Some(model) = &self.player_model {
            for player in &self.players {
                if player.mounted.is_some() {
                    continue;
                }
                let speed = (player.velocity[0] * player.velocity[0]
                    + player.velocity[2] * player.velocity[2])
                    .sqrt();
                let pose = Pose {
                    position: player.drawn,
                    yaw: player.yaw,
                    gait: player.distance / NPC_STRIDE,
                    stride: (speed / WALK_SPEED).clamp(0.0, 1.0),
                };
                out.push(mesh_model(
                    model,
                    &pose,
                    &self.atlas,
                    &self.store,
                    &self.sun,
                ));
            }
        }
        out
    }

    /// Put the player somewhere, standing still. The server says where; this
    /// is the client's copy of that answer.
    pub fn teleport(&mut self, position: [f32; 3]) {
        self.sim.teleport(position);
    }

    /// A chunk arrived from the server. It becomes part of the world the
    /// client draws, and its ground becomes part of the world the player
    /// stands on — a chunk that arrives brings its ground with it (D33).
    pub fn on_chunk(&mut self, chunk: Chunk) {
        let key = (chunk.cx, chunk.cz);
        let blocks = to_column_major(&chunk);
        self.store.insert(chunk);
        self.sim.set_chunk(key.0, key.1, blocks);
        self.streamer.on_chunk(key);
    }

    /// A chunk changed on the server and came back. The old ground goes and
    /// the new ground arrives with it (D33).
    pub fn on_chunk_changed(&mut self, chunk: Chunk) {
        let key = (chunk.cx, chunk.cz);
        let blocks = to_column_major(&chunk);
        self.store.insert(chunk);
        self.sim.set_chunk(key.0, key.1, blocks);
        self.streamer.on_edit(key);
    }

    /// A chunk went out of range: its geometry and its ground go with it.
    pub fn drop_chunk(&mut self, key: (i32, i32)) {
        self.store.remove(key.0, key.1);
        self.sim.remove_chunk(key.0, key.1);
        self.streamer.on_drop(key);
    }

    /// Advance the player's body by one tick.
    pub fn tick(&mut self, input: &PlayerInput) -> PlayerState {
        self.yaw = input.yaw;
        self.sim.step(input)
    }

    /// Advance the body by one tick without turning the head. A replay of
    /// inputs the server has not seen must not drag the camera back to where
    /// the player was looking when it produced them.
    pub fn replay(&mut self, input: &PlayerInput) -> PlayerState {
        self.sim.step(input)
    }

    /// Whether the client has the ground under the player yet. A body with no
    /// ground under it falls through the world, and a prediction that falls
    /// into the void is worse than no prediction at all: the client waits for
    /// the chunk it is standing on (D33).
    pub fn has_ground(&self) -> bool {
        let p = self.sim.state().position;
        let (cx, cz) = chunk_of(p[0], p[2]);
        self.store.get(cx, cz).is_some()
    }

    /// Apply a reconciliation (D30): put the body where the server says it
    /// is, replay the inputs the server has not seen on top of that, and ease
    /// the camera over the difference so a correction is not a visible jump.
    pub fn reconcile(&mut self, predictor: &mut Predictor, plan: &Plan) {
        let before = self.eye();
        self.sim.set_state(plan.position, plan.velocity);
        for sent in &plan.replay {
            let state = self.replay(&sent.input);
            predictor.rerecord(sent.seq, state);
        }
        let after = self.eye();
        if plan.snap {
            // More than two blocks is not lag, it is a different world: the
            // camera goes with the body rather than being dragged across it.
            predictor.ease = [0.0; 3];
        } else {
            for axis in 0..3 {
                predictor.ease[axis] += before[axis] - after[axis];
            }
        }
    }

    /// The chunk the camera is in.
    pub fn camera_chunk(&self) -> (i32, i32) {
        let p = self.sim.state().position;
        chunk_of(p[0], p[2])
    }

    /// The chunks to ask the server for, nearest first.
    pub fn wanted(&self) -> Vec<(i32, i32)> {
        self.streamer.to_request(&self.store, self.camera_chunk())
    }

    /// The chunks to mesh this frame.
    pub fn mesh_jobs(&mut self, budget: usize) -> Vec<((i32, i32), Mesh)> {
        let centre = self.camera_chunk();
        let keys = self.streamer.take_mesh_jobs(&self.store, centre, budget);
        let mut out = Vec::with_capacity(keys.len());
        for key in keys {
            let mesh = mesh_chunk(&self.store, key.0, key.1, &self.atlas, &self.sun);
            self.meshes_built += 1;
            self.quads += mesh.quads();
            out.push((key, mesh));
        }
        out
    }

    /// The chunks that have left the keep radius.
    pub fn chunks_to_drop(&self) -> Vec<(i32, i32)> {
        let held: Vec<(i32, i32)> = self.store.keys().collect();
        self.streamer.to_drop(self.camera_chunk(), &held)
    }

    /// The eye: the player's feet plus the eye height (D27 — the camera is
    /// the body's eyes, not a free-flying thing). A rider's eyes are higher:
    /// the camera sits in the rider's head, not in the horse's neck.
    pub fn eye(&self) -> [f32; 3] {
        let p = self.sim.state().position;
        [p[0], p[1] + eye_height(self.sim.mounted()), p[2]]
    }

    /// The direction the camera looks.
    pub fn forward(&self) -> [f32; 3] {
        view_direction(self.yaw, self.pitch)
    }

    /// The view-projection matrix.
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.view_proj_at(aspect, [0.0; 3])
    }

    /// The view-projection matrix for an eye displaced by `ease` — the camera
    /// catching up with a body the server moved (D30).
    pub fn view_proj_at(&self, aspect: f32, ease: [f32; 3]) -> Mat4 {
        let eye = self.eye();
        let eye = [eye[0] + ease[0], eye[1] + ease[1], eye[2] + ease[2]];
        let view = look_at(eye, self.forward(), [0.0, 1.0, 0.0]);
        let proj = perspective(FOV, aspect, NEAR, FAR);
        multiply(&proj, &view)
    }

    /// The frame to draw. The haze ramp is tied to the streaming radius, so
    /// it ends where the world ends (D28) and starts a sixth of the way back
    /// (D88), so the midground dissolves while the near country stays crisp.
    /// The end is `WANT_RADIUS * CHUNK_W` — the *nearest* the streamed
    /// world's edge can ever be, because the camera sits inside its own
    /// chunk (D89). The old `(WANT_RADIUS + 1) * CHUNK_W` assumed the edge
    /// was a whole chunk past the last wanted one, but the camera can be
    /// right at that border, and there the edge stood up through two
    /// thirds of the ramp as a hard line.
    pub fn frame(&self, aspect: f32) -> Frame {
        self.frame_at(aspect, [0.0; 3])
    }

    /// The frame to draw, with the camera eased by `ease`.
    pub fn frame_at(&self, aspect: f32, ease: [f32; 3]) -> Frame {
        // D89: the nearest the world's edge can ever be. The wanted chunks
        // span WANT_RADIUS chunks each way from the camera's chunk, and the
        // camera is somewhere inside its own chunk, so the edge is between
        // WANT_RADIUS * CHUNK_W and (WANT_RADIUS + 1) * CHUNK_W blocks away
        // — never closer than the former. The ramp ends at the former, so
        // the edge is always at full sky.
        let edge = WANT_RADIUS as f32 * CHUNK_W as f32;
        let eye = self.eye();
        let eye = [eye[0] + ease[0], eye[1] + ease[1], eye[2] + ease[2]];
        // The camera's basis, the same one `look_at` builds the view matrix
        // from: forward is where the eye looks, right is perpendicular to it
        // and to the world's up, and up completes the triple.
        let forward = self.forward();
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        Frame {
            view_proj: self.view_proj_at(aspect, ease),
            eye,
            right,
            up,
            forward,
            sun_dir: self.sun.dir,
            // D88: the ramp starts a sixth of the way back from the world's
            // edge, not half. Measured off the town frames: the vision reads
            // kept the 20-35 block band "crisp and saturated" — the half-way
            // ramp put only 3-26% of the sky there, and the one-third ramp
            // still left the far street's dark masses "sharp, high-contrast,
            // and saturated". A sixth back puts the ramp's midpoint at 28
            // blocks, which is where reading 09 carries its main
            // desaturation — "the first major desaturation appears in the
            // distant street and buildings at the end of the canyon" — so
            // 24 blocks take over a third of the sky, 32 take nearly two
            // thirds, and the near country inside 8 blocks stays crisp. The
            // ramp still finishes exactly where the world ends (D28's
            // coupling).
            haze_start: edge / 6.0,
            haze_end: edge,
        }
    }

    pub fn stats(&self) -> StreamStats {
        self.streamer.stats(&self.store)
    }

    /// Record a frame time, smoothed so the HUD shows a number a person can
    /// read rather than a flicker (D39).
    pub fn record_frame(&mut self, ms: f32) {
        if self.frame_ms <= 0.0 {
            self.frame_ms = ms;
        } else {
            self.frame_ms = self.frame_ms * 0.9 + ms * 0.1;
        }
    }
}

/// The wire format is y-outermost; the simulation's ground is column-major.
/// One conversion, in one place, so the two cannot drift apart.
pub fn to_column_major(chunk: &Chunk) -> Arc<Vec<BlockId>> {
    let mut out = vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H];
    for y in 0..CHUNK_H {
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                out[(z * CHUNK_W + x) * CHUNK_H + y] =
                    chunk.blocks[y * CHUNK_W * CHUNK_W + z * CHUNK_W + x];
            }
        }
    }
    Arc::new(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::haze_amount;
    use westworld_core::block_id;
    use westworld_sim::EYE_HEIGHT;

    fn manifest() -> AtlasManifest {
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json"))
            .expect("the manifest parses")
    }

    fn ground_chunk(cx: i32, cz: i32, ground: usize) -> Chunk {
        let mut c = Chunk::empty(cx, cz);
        let stone = block_id("red_sandstone");
        for y in 0..=ground {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.set(x, y, z, stone);
                }
            }
        }
        for y in ground + 1..CHUNK_H {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        c
    }

    #[test]
    fn a_chunk_that_arrives_brings_its_ground_with_it() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        assert_eq!(game.sim.collider_count(), CHUNK_W * CHUNK_W);
        game.teleport([8.5, 45.0, 8.5]);
        let mut state = game.sim.state();
        for _ in 0..180 {
            state = game.tick(&PlayerInput::default());
        }
        assert!(
            state.grounded,
            "the player never landed on the arrived chunk"
        );
    }

    #[test]
    fn a_chunk_that_goes_takes_its_ground_away() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.drop_chunk((0, 0));
        assert_eq!(game.sim.collider_count(), 0);
        assert_eq!(game.store.len(), 0);
    }

    #[test]
    fn the_camera_is_the_bodys_eyes() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        let eye = game.eye();
        let feet = game.sim.state().position;
        assert!((eye[1] - (feet[1] + EYE_HEIGHT)).abs() < 1e-6);
        assert!((eye[0] - feet[0]).abs() < 1e-6);
    }

    #[test]
    fn the_haze_ends_where_the_world_ends() {
        let game = Game::new(manifest());
        let frame = game.frame(1.6);
        // D89: the end is WANT_RADIUS * CHUNK_W — the nearest the streamed
        // world's edge can ever be — not (WANT_RADIUS + 1) * CHUNK_W. At the
        // old end the closest possible edge stood up through two thirds of
        // the ramp as a hard line (the foundation frame's horizon).
        assert_eq!(frame.haze_end, WANT_RADIUS as f32 * 16.0);
        // D88: a sixth of the way back, not half — the ramp still derives
        // from the streaming radius, so the two cannot drift apart.
        assert_eq!(frame.haze_start, frame.haze_end / 6.0);
    }

    #[test]
    fn the_world_always_reaches_at_least_the_hazes_end() {
        // D89's coupling, stated as geometry: the wanted chunks span
        // WANT_RADIUS chunks each way from the camera's chunk, and the
        // camera is inside its own chunk, so the nearest world edge is
        // never closer than WANT_RADIUS * CHUNK_W — which is exactly where
        // the ramp finishes. Walk the camera to every position in its chunk
        // and in every chunk of the wanted square, and the edge stays past
        // the ramp's end.
        let lamp = crate::game::Game::new(manifest()).frame(1.6);
        for cx in -WANT_RADIUS..=WANT_RADIUS {
            for cz in -WANT_RADIUS..=WANT_RADIUS {
                // The camera in this chunk, at its four extreme positions.
                for (ox, oz) in [(0.0, 0.0), (15.999, 0.0), (0.0, 15.999), (15.999, 15.999)] {
                    let cam = [cx as f32 * 16.0 + ox, 0.0, cz as f32 * 16.0 + oz];
                    // The wanted chunks are the square of WANT_RADIUS around
                    // the camera's chunk; the world ends at their far side.
                    let cc = chunk_of(cam[0], cam[2]);
                    let near_x = (cc.0 - WANT_RADIUS) as f32 * 16.0;
                    let far_x = (cc.0 + WANT_RADIUS + 1) as f32 * 16.0;
                    let near_z = (cc.1 - WANT_RADIUS) as f32 * 16.0;
                    let far_z = (cc.1 + WANT_RADIUS + 1) as f32 * 16.0;
                    let edge = (cam[0] - near_x)
                        .min(far_x - cam[0])
                        .min(cam[2] - near_z)
                        .min(far_z - cam[2]);
                    assert!(
                        edge >= lamp.haze_end,
                        "the world ended at {edge} blocks, inside the ramp's end at {}",
                        lamp.haze_end
                    );
                    // And the edge is fully dissolved: the ramp has finished.
                    assert_eq!(haze_amount(edge, lamp.haze_start, lamp.haze_end), 1.0);
                }
            }
        }
    }

    #[test]
    fn the_midground_desaturates_where_the_old_ramp_left_it_crisp() {
        // D88: the vision reads of the town frames kept the 20-35 block band
        // "crisp and saturated" — the old half-way ramp (24 to 48) put only
        // 3-26% of the sky across it, and a third-of-the-way ramp still left
        // the far street's dark masses sharp. A sixth back puts the ramp's
        // midpoint at 28 blocks — reading 09's main desaturation band — while
        // the near country stays crisp and the ramp still finishes at the
        // world's edge.
        let game = Game::new(manifest());
        let frame = game.frame(1.6);
        let (start, end) = (frame.haze_start, frame.haze_end);
        // The near country is untouched: crisp at the ramp's start and
        // anywhere inside it.
        assert_eq!(haze_amount(0.0, start, end), 0.0);
        assert_eq!(haze_amount(start, start, end), 0.0);
        // The measured crisp band: 24 blocks take over a third of the sky
        // and 32 take nearly two thirds. Under the old half-way ramp (24 to
        // 48) these were 0.0 and 0.26 — the read's "crisp".
        let near_mid = haze_amount(24.0, start, end);
        assert!(
            near_mid >= 0.3,
            "the near midground is still crisp: {near_mid} at 24 blocks"
        );
        let mid = haze_amount(32.0, start, end);
        assert!(
            mid >= 0.6,
            "the midground is still crisp: {mid} at 32 blocks"
        );
        // The ramp's midpoint sits at 28 blocks — reading 09's main
        // desaturation band — and it is exactly half sky there.
        let half = haze_amount((start + end) / 2.0, start, end);
        assert!((half - 0.5).abs() < 1e-6);
        // And the far country still dissolves completely by the edge.
        assert_eq!(haze_amount(end, start, end), 1.0);
        // The old ramp's value at the same midground point, for the record:
        // the new one more than doubles the carry where the read saw crisp.
        let old_mid = haze_amount(32.0, end * 0.5, end);
        assert!(
            mid > old_mid * 2.0,
            "the midground carry barely moved: {mid} vs {old_mid}"
        );
    }

    #[test]
    fn meshing_a_chunk_produces_geometry() {
        let mut game = Game::new(manifest());
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.on_chunk(ground_chunk(dx, dz, 40));
            }
        }
        game.teleport([8.5, 41.0, 8.5]);
        let mut jobs = Vec::new();
        loop {
            let mut more = game.mesh_jobs(4);
            if more.is_empty() {
                break;
            }
            jobs.append(&mut more);
        }
        assert!(!jobs.is_empty(), "nothing was meshed");
        assert!(game.quads > 0);
        assert_eq!(game.meshes_built, jobs.len());
    }

    #[test]
    fn the_client_asks_for_the_chunks_around_the_camera() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        let wanted = game.wanted();
        assert!(!wanted.contains(&(0, 0)));
        assert!(wanted.contains(&(1, 0)));
    }

    #[test]
    fn the_wire_order_becomes_the_simulations_order() {
        let mut c = Chunk::empty(0, 0);
        c.set(1, 2, 3, 7);
        let column = to_column_major(&c);
        assert_eq!(column[(3 * CHUNK_W + 1) * CHUNK_H + 2], 7);
    }

    #[test]
    fn a_frame_time_is_smoothed_rather_than_flickering() {
        let mut game = Game::new(manifest());
        game.record_frame(20.0);
        assert_eq!(game.frame_ms, 20.0);
        game.record_frame(40.0);
        assert!(game.frame_ms > 20.0 && game.frame_ms < 40.0);
    }

    #[test]
    fn a_changed_chunk_replaces_the_old_one_and_remeshes_its_neighbours() {
        let mut game = Game::new(manifest());
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.on_chunk(ground_chunk(dx, dz, 40));
            }
        }
        while !game.mesh_jobs(8).is_empty() {}
        let mut changed = ground_chunk(0, 0, 40);
        changed.set(8, 41, 8, block_id("plank"));
        game.on_chunk_changed(changed);
        assert!(game.streamer.dirty_len() > 0);
        // The new block is solid in the client's world.
        assert!(game.store.solid(8, 41, 8));
    }

    #[test]
    fn a_reconciliation_puts_the_body_where_the_server_says_it_is() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        for _ in 0..120 {
            game.tick(&PlayerInput::default());
        }
        let mut predictor = Predictor::new();
        let input = PlayerInput {
            forward: 1.0,
            ..Default::default()
        };
        let state = game.tick(&input);
        predictor.record(input, state);
        let state = game.tick(&input);
        predictor.record(input, state);
        let plan = predictor
            .plan(&crate::predict::Answer {
                seq: Some(1),
                position: [11.5, 41.0, 8.5],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert!(plan.snap, "three blocks is not lag");
        game.reconcile(&mut predictor, &plan);
        let p = game.sim.state().position;
        // Three blocks over, and the one input the server had not seen has
        // been replayed on top of it — walking forward at yaw 0 is `-z`.
        assert!((p[0] - 11.5).abs() < 1e-3, "the body was not moved: {p:?}");
        assert!(
            p[2] < 8.5,
            "the replayed input did not move the body: {p:?}"
        );
        assert_eq!(predictor.ease, [0.0, 0.0, 0.0], "a snap is not eased");
        assert_eq!(predictor.corrections, 1);
    }

    #[test]
    fn a_small_correction_eases_the_camera_rather_than_jumping_it() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        for _ in 0..120 {
            game.tick(&PlayerInput::default());
        }
        let mut predictor = Predictor::new();
        let state = game.tick(&PlayerInput::default());
        predictor.record(PlayerInput::default(), state);
        let before = game.eye();
        let plan = predictor
            .plan(&crate::predict::Answer {
                seq: Some(1),
                position: [8.9, 41.0, 8.5],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert!(!plan.snap);
        game.reconcile(&mut predictor, &plan);
        // The camera is drawn where it was, and the ease carries it to the
        // body's new place over the next frames.
        let eased = game.eye();
        for axis in 0..3 {
            assert!(
                (eased[axis] + predictor.ease[axis] - before[axis]).abs() < 1e-3,
                "the camera jumped on axis {axis}"
            );
        }
        for _ in 0..200 {
            predictor.decay(1.0 / 60.0);
        }
        assert_eq!(predictor.ease, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_client_waits_for_the_ground_under_the_player() {
        let mut game = Game::new(manifest());
        game.teleport([8.5, 41.0, 8.5]);
        assert!(!game.has_ground(), "there is no chunk yet");
        game.on_chunk(ground_chunk(0, 0, 40));
        assert!(game.has_ground());
    }

    fn models() -> (Model, Model) {
        (
            serde_json::from_str(include_str!("../../../assets/models/horse.json"))
                .expect("the horse model parses"),
            serde_json::from_str(include_str!("../../../assets/models/rider.json"))
                .expect("the rider model parses"),
        )
    }

    fn npc(id: u32, position: [f32; 3]) -> NpcEntity {
        NpcEntity {
            id,
            position,
            yaw: 0.0,
            velocity: [0.0; 3],
            distance: 0.0,
            stop: "bank".to_string(),
            walking: false,
            hour: 10.0,
            drawn: position,
            age: 0.0,
        }
    }

    #[test]
    fn the_townsman_is_drawn_once_from_either_channel() {
        // The box channel on its own: one townsman.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let townsman: Model =
            serde_json::from_str(include_str!("../../../assets/models/townsman.json")).unwrap();
        game.set_townsman(townsman);
        game.set_world_state(vec![npc(0, [8.5, 41.0, 8.5])], WorldClock::default());
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "the box townsman was not drawn"
        );
        // D128: the GLB takes over when the server sent one — still one
        // townsman, never both, the same rule D124 set for the horse.
        game.set_gltf_townsman(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/townsman/townsman-rigged.glb"
            ))
            .expect("the committed townsman GLB parses"),
        );
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "the townsman was drawn twice, or not at all, with both channels here"
        );
    }

    #[test]
    fn the_townsman_wears_the_revolver_on_his_hip() {
        // D140: the revolver is composited, not baked — the GLB townsman
        // plus the revolver GLB is two meshes, the figure and the gun, and
        // the gun sits at the hip the townsman's spec wears. A revolver with
        // no GLB townsman to wear it stays sheathed: the box townsman is
        // drawn alone, because the box channel has no holster to hang it
        // from, and a gun floating beside a box figure is worse than an
        // unarmed one.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_world_state(vec![npc(0, [8.5, 41.0, 8.5])], WorldClock::default());
        let townsman: Model =
            serde_json::from_str(include_str!("../../../assets/models/townsman.json")).unwrap();
        game.set_townsman(townsman);
        game.set_gltf_revolver(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/revolver/revolver-rigged.glb"
            ))
            .expect("the committed revolver GLB parses"),
        );
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "the box townsman must not wear a floating revolver"
        );
        game.set_gltf_townsman(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/townsman/townsman-rigged.glb"
            ))
            .expect("the committed townsman GLB parses"),
        );
        let meshes = game.entity_meshes();
        assert_eq!(
            meshes.len(),
            2,
            "the townsman and his revolver were not both drawn"
        );

        // The gun's centroid rides the hip offset at every heading: +x is the
        // figure's right, and the offset turns with his yaw exactly as the
        // mesh's own vertices do — the same rotation, pulled out of
        // `GltfModel::mesh` and applied to [0.172, 1.03, 0.06].
        let centroid = |m: &Mesh| {
            let n = m.vertices_count() as f32;
            let mut c = [0.0f32; 3];
            for v in 0..m.vertices_count() {
                let base = v * crate::mesh::VERTEX_FLOATS;
                for (k, slot) in c.iter_mut().enumerate() {
                    *slot += m.vertices[base + k];
                }
            }
            [c[0] / n, c[1] / n, c[2] / n]
        };
        let gun = &meshes[1];
        let at_yaw_zero = centroid(gun);
        let hip_zero = [8.5 + 0.172, 41.0 + 1.03, 8.5 + 0.06];
        let d0 = ((at_yaw_zero[0] - hip_zero[0]).powi(2)
            + (at_yaw_zero[1] - hip_zero[1]).powi(2)
            + (at_yaw_zero[2] - hip_zero[2]).powi(2))
        .sqrt();
        assert!(
            d0 < 0.12,
            "the revolver's centre is {d0:.3} m from the hip it should hang from at yaw 0"
        );
        let mut turned = npc(0, [8.5, 41.0, 8.5]);
        turned.yaw = std::f32::consts::FRAC_PI_2;
        game.set_world_state(vec![turned], WorldClock::default());
        let meshes = game.entity_meshes();
        let at_yaw_quarter = centroid(&meshes[1]);
        // yaw = pi/2 turns the offset [0.172, 1.03, 0.06] to [0.06, 1.03,
        // -0.172]: the gun stays on his right hip as he faces a new way.
        let hip_quarter = [8.5 + 0.06, 41.0 + 1.03, 8.5 - 0.172];
        let d1 = ((at_yaw_quarter[0] - hip_quarter[0]).powi(2)
            + (at_yaw_quarter[1] - hip_quarter[1]).powi(2)
            + (at_yaw_quarter[2] - hip_quarter[2]).powi(2))
        .sqrt();
        assert!(
            d1 < 0.12,
            "the revolver's centre is {d1:.3} m from the hip it should hang from at yaw pi/2"
        );
    }

    #[test]
    fn the_surveyors_station_is_drawn_where_the_server_put_it() {
        // D146, roadmap F9: the station is a static body — the committed GLB
        // parses, a published station is drawn at its published position, and
        // a country with no surveyor draws nothing.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_gltf_station(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/survey-theodolite/survey-theodolite-rigged.glb"
            ))
            .expect("the committed surveyor's theodolite GLB parses"),
        );
        assert!(
            game.entity_meshes().is_empty(),
            "a country with no station must draw nothing"
        );
        game.set_stations(vec![StationEntity {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
        }]);
        let meshes = game.entity_meshes();
        assert_eq!(meshes.len(), 1, "the published station was not drawn");
        let m = &meshes[0];
        let n = m.vertices_count() as f32;
        let mut cy = 0.0f32;
        for v in 0..m.vertices_count() {
            cy += m.vertices[v * crate::mesh::VERTEX_FLOATS + 1];
        }
        assert!(
            cy / n > 41.0,
            "the tripod's centroid sits at or below the ground it stands on"
        );
    }

    #[test]
    fn the_towns_sounder_is_drawn_where_the_server_put_it() {
        // D147, roadmap F11: the sounder is a static body — the committed GLB
        // parses, a published sounder is drawn at its published position, and
        // a country with no town draws nothing (the negative control the herd,
        // the dogs, the stakes and the station all use).
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_gltf_sounder(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/telegraph-sounder/telegraph-sounder-rigged.glb"
            ))
            .expect("the committed telegraph sounder GLB parses"),
        );
        assert!(
            game.entity_meshes().is_empty(),
            "a country with no town has no wire and no instrument"
        );
        game.set_sounders(vec![SounderEntity {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
        }]);
        let meshes = game.entity_meshes();
        assert_eq!(meshes.len(), 1, "the published sounder was not drawn");
        // The stand stands ON the surface it is published at (D148): its
        // origin is the base of the plinth, and the server publishes the top
        // of the boardwalk block — the convention the stake and the station
        // carry.
        let m = &meshes[0];
        let n = m.vertices_count() as f32;
        let mut cy = 0.0f32;
        for v in 0..m.vertices_count() {
            cy += m.vertices[v * crate::mesh::VERTEX_FLOATS + 1];
        }
        assert!(
            cy / n > 41.0,
            "the stand's centroid sits at or below the ground it stands on"
        );
        // And the instrument is TALLER than the ground it stands on by about
        // its own height: 1.212 m of model, so its top is above 42.0.
        let mut top = f32::MIN;
        for v in 0..m.vertices_count() {
            top = top.max(m.vertices[v * crate::mesh::VERTEX_FLOATS + 1]);
        }
        assert!(
            top > 42.0 && top < 42.4,
            "the sounder's top is at {top}, not about 1.2 m above the stand"
        );
    }

    #[test]
    fn the_plats_stakes_are_drawn_where_the_server_put_them() {
        // D145, roadmap F9: the stakes are static bodies — the committed
        // GLB parses, a published stake is drawn at its published position
        // and yaw, and an unpublished country draws nothing (the negative
        // control the herd and the dogs use).
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_gltf_stake(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/claim-stake/claim-stake-rigged.glb"
            ))
            .expect("the committed claim stake GLB parses"),
        );
        assert!(
            game.entity_meshes().is_empty(),
            "a country with no stakes must draw nothing"
        );
        game.set_stakes(vec![StakeEntity {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
        }]);
        let meshes = game.entity_meshes();
        assert_eq!(meshes.len(), 1, "the published stake was not drawn");
        // The stake stands ON the ground it is published at: its origin is
        // the ground under the post and the post runs a little below it into
        // the soil, but the body of the stake — its centroid — stands above
        // the ground, not sunk in it and not floating over it.
        let m = &meshes[0];
        let n = m.vertices_count() as f32;
        let mut cy = 0.0f32;
        for v in 0..m.vertices_count() {
            cy += m.vertices[v * crate::mesh::VERTEX_FLOATS + 1];
        }
        assert!(
            cy / n > 41.0,
            "the stake's centroid sits at or below the ground it stands on"
        );
    }

    #[test]
    fn the_townsman_wears_the_hat_and_carries_the_iron() {
        // D143, roadmap F7: the cattleman's hat rides the head and the
        // branding iron rides the left hand — the hand opposite the revolver's
        // hip — through the posed frame of the forearm that carries it. Two
        // props on one figure: three meshes, the figure and the two things it
        // wears, and neither prop floats free of the body it belongs to.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_world_state(vec![npc(0, [8.5, 41.0, 8.5])], WorldClock::default());
        let townsman: Model =
            serde_json::from_str(include_str!("../../../assets/models/townsman.json")).unwrap();
        game.set_townsman(townsman);
        game.set_gltf_townsman(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/townsman/townsman-rigged.glb"
            ))
            .expect("the committed townsman GLB parses"),
        );
        game.set_gltf_hat(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/cattleman-hat/cattleman-hat-rigged.glb"
            ))
            .expect("the committed cattleman hat GLB parses"),
        );
        game.set_gltf_iron(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/branding-iron/branding-iron-rigged.glb"
            ))
            .expect("the committed branding iron GLB parses"),
        );
        let meshes = game.entity_meshes();
        assert_eq!(
            meshes.len(),
            3,
            "the townsman, his hat and his iron were not all drawn"
        );

        let centroid = |m: &Mesh| {
            let n = m.vertices_count() as f32;
            let mut c = [0.0f32; 3];
            for v in 0..m.vertices_count() {
                let base = v * crate::mesh::VERTEX_FLOATS;
                for (k, slot) in c.iter_mut().enumerate() {
                    *slot += m.vertices[base + k];
                }
            }
            [c[0] / n, c[1] / n, c[2] / n]
        };

        // The hat rides the crown: its centre sits a hand's breadth above the
        // head offset, on the body's centre line, at every heading.
        let hat = &meshes[1];
        let at = centroid(hat);
        assert!(
            at[1] > 42.7 && at[1] < 43.15,
            "the hat's centre is at y {}, not on the head at yaw 0",
            at[1]
        );
        assert!(
            (at[0] - 8.5).abs() < 0.2 && (at[2] - 8.5).abs() < 0.2,
            "the hat is at ({}, {}), not on the head at yaw 0",
            at[0],
            at[2]
        );

        // The iron hangs from the left fist: below the waist, on the side
        // opposite the revolver's hip, a hand's breadth ahead of the body's
        // centre — the grip the spec's own hand coordinates name.
        let iron = &meshes[2];
        let at = centroid(iron);
        assert!(
            at[0] > 7.95 && at[0] < 8.55,
            "the iron's centre is at x {}, not in the left hand at yaw 0",
            at[0]
        );
        assert!(
            at[1] > 41.1 && at[1] < 41.75,
            "the iron's centre is at y {}, not hanging from the fist at yaw 0",
            at[1]
        );
        assert!(
            at[2] > 8.05 && at[2] < 8.6,
            "the iron's centre is at z {}, not in the left hand at yaw 0",
            at[2]
        );

        // And it turns with him: yaw = pi/2 carries the grip [−0.21, 0.87,
        // −0.14] to [−0.14, 0.87, 0.21], the same rotation the figure's own
        // vertices ride — the iron stays in the hand as he faces a new way.
        let mut turned = npc(0, [8.5, 41.0, 8.5]);
        turned.yaw = std::f32::consts::FRAC_PI_2;
        game.set_world_state(vec![turned], WorldClock::default());
        let meshes = game.entity_meshes();
        let at = centroid(&meshes[2]);
        assert!(
            at[0] > 8.15 && at[0] < 8.6 && at[2] > 8.55 && at[2] < 9.0,
            "the iron is at ({}, {}) after the turn, not in the hand",
            at[0],
            at[2]
        );
    }

    #[test]
    fn the_herd_wears_the_brand_it_is_given() {
        // D143, roadmap F7: the brand is the server's, drawn on the flank the
        // client is told to draw it on. An animal whose brand has a decal
        // wears two meshes — body and brand; one whose brand has none wears
        // one, and a brand past the decals wears one: a gap never shifts the
        // herd's brands along, and a box ox never wears a decal that would
        // float beside it.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_gltf_animal(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/animal/animal-rigged.glb"
            ))
            .expect("the committed herd ox GLB parses"),
        );
        game.set_gltf_brands(vec![
            Some(
                crate::gltf::GltfModel::parse(include_bytes!(
                    "../../../assets/models/brand-ring/brand-ring-rigged.glb"
                ))
                .expect("the committed ring brand GLB parses"),
            ),
            None,
            None,
            None,
        ]);

        // Brand 0: the ring is worn, so the ox is two meshes.
        let mut branded = animal_entity(0, [8.5, 41.0, 8.5]);
        branded.brand = 0;
        game.set_animals(vec![branded]);
        assert_eq!(
            game.entity_meshes().len(),
            2,
            "the branded ox was not drawn with its brand"
        );
        // The decal rides the barrel: its centre sits on the animal's own
        // frame, above the feet and within a stride of the body — the flank,
        // not a patch floating in the air beside it.
        let n = game.entity_meshes()[1].vertices_count() as f32;
        let mut c = [0.0f32; 3];
        for v in 0..game.entity_meshes()[1].vertices_count() {
            let base = v * crate::mesh::VERTEX_FLOATS;
            for (k, slot) in c.iter_mut().enumerate() {
                *slot += game.entity_meshes()[1].vertices[base + k];
            }
        }
        let c = [c[0] / n, c[1] / n, c[2] / n];
        assert!(
            c[1] > 41.55 && c[1] < 42.0,
            "the brand's centre is at y {}, not on the barrel",
            c[1]
        );
        assert!(
            (c[0] - 8.5).abs() < 0.35 && (c[2] - 8.5).abs() < 0.35,
            "the brand is at ({}, {}), not on the barrel",
            c[0],
            c[2]
        );

        // Brand 1: the server had no bar decal, so the ox wears one mesh and
        // no brand — not the ring that sits at index 0.
        let mut unbranded = animal_entity(1, [8.5, 41.0, 8.5]);
        unbranded.brand = 1;
        game.set_animals(vec![unbranded]);
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "an animal whose brand has no decal must not wear another's"
        );

        // A brand past the decals wears nothing at all.
        let mut stranger = animal_entity(2, [8.5, 41.0, 8.5]);
        stranger.brand = 7;
        game.set_animals(vec![stranger]);
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "an unknown brand drew a mesh"
        );
    }

    #[test]
    fn mesh_at_places_exactly_as_mesh_does() {
        // D143's refactor: `mesh` now builds its placement as a matrix and
        // delegates to `mesh_at`, so a prop riding a bone frame and a cast
        // figure are placed by one rule. The two must be the same rule — the
        // same pose through either door is the same geometry, vertex for
        // vertex, or the composites drift from the figures they ride.
        let gltf = crate::gltf::GltfModel::parse(include_bytes!(
            "../../../assets/models/townsman/townsman-rigged.glb"
        ))
        .expect("the committed townsman GLB parses");
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 1.1,
            gait: 0.3,
            stride: 0.4,
        };
        let by_mesh = gltf.mesh(&pose, &game.atlas, &game.store, &game.sun);
        let (s, c) = (pose.yaw.sin(), pose.yaw.cos());
        let place =
            crate::gltf::from_parts([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], pose.position);
        let by_frame = gltf.mesh_at(
            &place,
            pose.gait,
            pose.stride,
            &game.atlas,
            &game.store,
            &game.sun,
        );
        assert_eq!(
            by_mesh.vertices.len(),
            by_frame.vertices.len(),
            "the two doors drew different geometry"
        );
        for (a, b) in by_mesh.vertices.iter().zip(by_frame.vertices.iter()) {
            assert_eq!(a, b, "the two doors placed a vertex differently");
        }
    }

    #[test]
    fn the_attach_frame_rides_the_gait() {
        // D143: the iron rides the forearm's posed frame, so the frame must
        // move with the gait — a frame that never moves would pin the iron to
        // a fist that swings past it. And a bone the model does not carry is
        // refused, not invented: the iron rides, or the townsman goes without.
        let gltf = crate::gltf::GltfModel::parse(include_bytes!(
            "../../../assets/models/townsman/townsman-rigged.glb"
        ))
        .expect("the committed townsman GLB parses");
        assert!(
            gltf.joint_of("fore_arm.R").is_some(),
            "the townsman carries no left forearm to hang the iron from"
        );
        let rest = gltf
            .attach_frame("fore_arm.R", 0.0, 0.0)
            .expect("the frame is there at rest");
        let swung = gltf
            .attach_frame("fore_arm.R", 0.7, 0.35)
            .expect("the frame is there mid-stride");
        assert_ne!(
            rest, swung,
            "the forearm's frame does not move with the gait"
        );
        assert!(
            gltf.attach_frame("fore_arm.L", 0.0, 0.0).is_some(),
            "the other forearm is missing"
        );
        assert!(gltf.attach_frame("tail", 0.0, 0.0).is_none());
    }

    #[test]
    fn the_herd_is_drawn_once_from_either_channel() {
        // The box channel on its own: one ox.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let animal: Model =
            serde_json::from_str(include_str!("../../../assets/models/animal.json")).unwrap();
        game.set_animal_model(animal);
        game.set_animals(vec![animal_entity(0, [8.5, 41.0, 8.5])]);
        assert_eq!(game.entity_meshes().len(), 1, "the box ox was not drawn");
        // D130: the rigged ox takes over when the server sent one — still one
        // ox, never both, the same rule D124 set for the horse and D128 for
        // the townsman.
        game.set_gltf_animal(
            crate::gltf::GltfModel::parse(include_bytes!(
                "../../../assets/models/animal/animal-rigged.glb"
            ))
            .expect("the committed herd ox GLB parses"),
        );
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "the ox was drawn twice, or not at all, with both channels here"
        );
    }

    #[test]
    fn every_animal_of_the_herd_is_drawn() {
        // The server publishes eight, and the client draws eight: the herd is
        // the point of the unit, not one ox at the origin.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let animal: Model =
            serde_json::from_str(include_str!("../../../assets/models/animal.json")).unwrap();
        game.set_animal_model(animal);
        game.set_animals(vec![
            animal_entity(0, [8.5, 41.0, 8.5]),
            animal_entity(1, [12.5, 41.0, 8.5]),
            animal_entity(2, [16.5, 41.0, 12.5]),
        ]);
        assert_eq!(game.entity_meshes().len(), 3, "one mesh per ox");
    }

    fn animal_entity(id: u32, position: [f32; 3]) -> AnimalEntity {
        AnimalEntity {
            id,
            position,
            yaw: std::f32::consts::PI,
            velocity: [0.0; 3],
            distance: 0.0,
            brand: 0,
            drawn: position,
            age: 0.0,
        }
    }

    fn dog(id: u32, position: [f32; 3]) -> DogEntity {
        DogEntity {
            id,
            position,
            yaw: 0.0,
            velocity: [0.0; 3],
            distance: 0.0,
            drawn: position,
            age: 0.0,
        }
    }

    fn horse(id: u32, position: [f32; 3], rider: Option<&str>) -> HorseEntity {
        HorseEntity {
            id,
            position,
            yaw: std::f32::consts::PI,
            velocity: [0.0; 3],
            distance: 0.0,
            rider: rider.map(|r| r.to_string()),
            drawn: position,
            age: 0.0,
        }
    }

    /// One usable thing, as the server publishes it (roadmap F29): the
    /// town's board face and store counter, with the reaches the server's
    /// own validations measure with.
    fn usable(kind: &str, x: f32, z: f32, radius: f32, name: Option<&str>) -> UsableEntity {
        UsableEntity {
            kind: kind.to_string(),
            position: [x, z],
            radius,
            name: name.map(|n| n.to_string()),
        }
    }

    /// One leaf of a swinging door, as the server publishes it: at rest at
    /// the given angle, the hinge the town builder put it on.
    fn door(id: u32, leaf: u32, hinge: [f32; 3], angle: f32) -> DoorEntity {
        DoorEntity {
            id,
            leaf,
            hinge,
            angle,
            vel: 0.0,
            drawn_angle: angle,
            age: 0.0,
        }
    }

    #[test]
    fn a_client_with_no_models_draws_no_horses() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_entities(vec![horse(0, [8.5, 41.0, 8.5], None)]);
        assert!(
            game.entity_meshes().is_empty(),
            "a horse was drawn from a model the client never fetched"
        );
    }

    #[test]
    fn every_horse_the_server_owns_is_drawn() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let (horse_model, rider_model) = models();
        game.set_models(horse_model.clone(), rider_model);
        game.set_entities(vec![
            horse(0, [8.5, 41.0, 8.5], None),
            horse(1, [12.5, 41.0, 8.5], None),
        ]);
        let meshes = game.entity_meshes();
        assert_eq!(meshes.len(), 2, "one mesh per horse, and no riders");
        assert_eq!(meshes[0].quads(), horse_model.parts.len() * 6);
    }

    #[test]
    fn a_ridden_horse_gets_a_rider_but_this_clients_own_rider_is_not_drawn() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let (horse_model, rider_model) = models();
        game.set_models(horse_model, rider_model.clone());
        game.client = "me".to_string();
        game.set_entities(vec![
            horse(0, [8.5, 41.0, 8.5], Some("somebody-else")),
            horse(1, [12.5, 41.0, 8.5], Some("me")),
        ]);
        let meshes = game.entity_meshes();
        // Horse, rider, horse: the second horse's rider is this client, and
        // the camera is inside that rider's head.
        assert_eq!(meshes.len(), 3);
        assert_eq!(meshes[1].quads(), rider_model.parts.len() * 6);
    }

    #[test]
    fn the_nearest_horse_is_the_one_the_client_would_mount() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        game.set_entities(vec![
            horse(0, [20.5, 41.0, 8.5], None),
            horse(1, [10.5, 41.0, 8.5], None),
        ]);
        let (id, distance) = game.nearest_horse().expect("there are horses");
        assert_eq!(id, 1);
        assert!((distance - 2.0).abs() < 1e-3, "the distance was {distance}");
    }

    #[test]
    fn a_riders_eyes_are_higher_than_a_walkers() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        let walking = game.eye();
        game.set_mounted(Some(0));
        let riding = game.eye();
        assert!(
            riding[1] > walking[1] + 0.5,
            "the rider's eye is not above the walker's: {riding:?} against {walking:?}"
        );
        assert_eq!(game.mounted, Some(0));
        assert!(game.sim.mounted());
        game.set_mounted(None);
        assert!(!game.sim.mounted());
    }

    fn player_model() -> Model {
        serde_json::from_str(include_str!("../../../assets/models/player.json"))
            .expect("the player model parses")
    }

    fn remote(client: &str, position: [f32; 3], mounted: Option<u32>) -> RemotePlayer {
        RemotePlayer {
            client: client.to_string(),
            position,
            velocity: [0.0; 3],
            yaw: 0.0,
            mounted,
            drawn: position,
            age: 0.0,
            distance: 0.0,
        }
    }

    #[test]
    fn a_client_with_no_player_model_draws_no_other_players() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_players(vec![remote("them", [8.5, 41.0, 8.5], None)]);
        assert!(
            game.entity_meshes().is_empty(),
            "a player was drawn from a model the client never fetched"
        );
    }

    #[test]
    fn every_other_player_the_server_owns_is_drawn() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_player_model(player_model());
        game.set_players(vec![
            remote("them", [8.5, 41.0, 8.5], None),
            remote("and-them", [12.5, 41.0, 8.5], None),
        ]);
        let meshes = game.entity_meshes();
        assert_eq!(meshes.len(), 2, "one mesh per other player");
        assert_eq!(meshes[0].quads(), player_model().parts.len() * 6);
    }

    #[test]
    fn this_clients_own_body_is_not_drawn() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_player_model(player_model());
        game.client = "me".to_string();
        game.set_players(vec![
            remote("me", [8.5, 41.0, 8.5], None),
            remote("them", [12.5, 41.0, 8.5], None),
        ]);
        assert_eq!(game.players.len(), 1, "the client kept its own body");
        assert_eq!(game.players[0].client, "them");
        assert_eq!(
            game.entity_meshes().len(),
            1,
            "the camera is inside this client's own head"
        );
    }

    #[test]
    fn a_mounted_player_is_drawn_once_as_the_horses_rider() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let (horse_model, rider_model) = models();
        game.set_models(horse_model, rider_model);
        game.set_player_model(player_model());
        game.set_entities(vec![horse(0, [8.5, 41.0, 8.5], Some("them"))]);
        game.set_players(vec![remote("them", [8.5, 41.0, 8.5], Some(0))]);
        let meshes = game.entity_meshes();
        assert_eq!(
            meshes.len(),
            2,
            "the horse and its rider, and not a second rider: {}",
            meshes.len()
        );
    }

    #[test]
    fn a_player_who_has_gone_is_not_drawn() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_player_model(player_model());
        game.set_players(vec![remote("them", [8.5, 41.0, 8.5], None)]);
        assert_eq!(game.entity_meshes().len(), 1);
        // The server forgot the client (D43): the next publication has
        // nobody in it.
        game.set_players(Vec::new());
        assert!(
            game.entity_meshes().is_empty(),
            "a body the server no longer owns is still being drawn"
        );
    }

    #[test]
    fn a_new_publication_does_not_teleport_a_body_or_reset_its_gait() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_players(vec![remote("them", [8.5, 41.0, 8.5], None)]);
        game.advance_players(1.0 / 60.0);
        let walked = game.players[0].distance;
        let mut moved = remote("them", [9.5, 41.0, 8.5], None);
        moved.velocity = [3.4, 0.0, 0.0];
        game.set_players(vec![moved]);
        assert_eq!(
            game.players[0].drawn,
            [8.5, 41.0, 8.5],
            "the body jumped to the new publication"
        );
        assert_eq!(game.players[0].distance, walked);
        // A body that has stopped is drawn where the server says it is: the
        // velocity is extrapolated over the *age* of the publication, so a
        // body whose publication stops moving does not run on past it.
        let mut still = remote("them", [9.5, 41.0, 8.5], None);
        still.velocity = [3.4, 0.0, 0.0];
        game.set_players(vec![still]);
        // One poll interval with the body still walking, then it stops.
        for _ in 0..15 {
            game.advance_players(1.0 / 60.0);
        }
        game.set_players(vec![remote("them", [9.9, 41.0, 8.5], None)]);
        for _ in 0..240 {
            game.advance_players(1.0 / 60.0);
        }
        let drawn = game.players[0].drawn;
        assert!(
            (drawn[0] - 9.9).abs() < 0.05,
            "the body did not settle on the published position: {drawn:?}"
        );
        assert!(
            game.players[0].distance > walked,
            "the gait did not advance"
        );
    }

    #[test]
    fn a_walking_body_is_drawn_close_to_where_the_server_has_it() {
        // The real case: the server publishes four times a second and the
        // client draws sixty times a second. The drawn body must track where
        // the server's body *is* — the publication carried forward by its
        // velocity — and not sit a stride behind it. Measuring against the
        // stale publication instead would be measuring the extrapolation,
        // which is the point of the thing.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let mut x = 8.5;
        let mut worst = 0.0f32;
        game.set_players(vec![remote("them", [x, 41.0, 8.5], None)]);
        for _ in 0..16 {
            // The publication, then the quarter of a second of walking at
            // 3.4 blocks a second it describes.
            let mut published = remote("them", [x, 41.0, 8.5], None);
            published.velocity = [3.4, 0.0, 0.0];
            game.set_players(vec![published]);
            for _ in 0..15 {
                game.advance_players(1.0 / 60.0);
                let p = &game.players[0];
                let truth = p.position[0] + p.velocity[0] * p.age;
                worst = worst.max((p.drawn[0] - truth).abs());
            }
            x += 3.4 * 0.25;
        }
        assert!(
            worst < 0.35,
            "the drawn body strayed {worst} blocks from the server's body"
        );
        assert!(
            game.players[0].distance > 13.0,
            "the gait did not follow the walk: {}",
            game.players[0].distance
        );
    }

    #[test]
    fn a_remote_body_is_drawn_where_the_server_says_it_is() {
        // The mesh is the proof: the geometry of a body the server published
        // at a place must be at that place, not at the origin.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_player_model(player_model());
        game.set_players(vec![remote("them", [8.5, 41.0, 8.5], None)]);
        let mesh = game.entity_meshes().remove(0);
        let mut low = [f32::INFINITY; 3];
        let mut high = [f32::NEG_INFINITY; 3];
        for vertex in mesh.vertices.chunks(crate::mesh::VERTEX_FLOATS) {
            for axis in 0..3 {
                low[axis] = low[axis].min(vertex[axis]);
                high[axis] = high[axis].max(vertex[axis]);
            }
        }
        assert!(
            low[0] > 8.0 && high[0] < 9.0,
            "the body is not at x=8.5: {low:?}..{high:?}"
        );
        assert!(
            low[1] > 40.9 && low[1] < 41.2,
            "the boots are not on the published feet: {low:?}"
        );
    }

    // ---- D148, roadmap F28: the town moves like a town ----

    #[test]
    fn the_town_eases_by_default() {
        let game = Game::new(manifest());
        assert!(
            game.body_ease,
            "the smooth town is the default; ?ease=0 is the negative control"
        );
    }

    #[test]
    fn a_publication_does_not_teleport_a_body_it_was_already_drawing() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_world_state(vec![npc(0, [8.5, 41.0, 8.5])], WorldClock::default());
        game.advance_bodies(1.0 / 60.0);
        let walked = game.npcs[0].distance;
        let mut moved = npc(0, [9.5, 41.0, 8.5]);
        moved.velocity = [3.4, 0.0, 0.0];
        game.set_world_state(vec![moved], WorldClock::default());
        assert_eq!(
            game.npcs[0].drawn,
            [8.5, 41.0, 8.5],
            "the body jumped to the new publication"
        );
        assert_eq!(game.npcs[0].distance, walked);
        assert_eq!(
            game.npcs[0].age, 0.0,
            "the new publication did not reset its age"
        );
    }

    #[test]
    fn every_body_the_town_moves_is_drawn_every_frame_not_four_times_a_second() {
        // The real case, for every body the town moves: the server publishes
        // four times a second and the client draws sixty. With the ease the
        // drawn body moves on every frame — the town is a town, not a
        // slideshow (D148, roadmap F28).
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let speed = 3.4f32; // the townsman's walk
        let mut x = 8.5f32;
        let mut npc_x = Vec::new();
        let mut horse_x = Vec::new();
        let mut animal_x = Vec::new();
        let mut dog_x = Vec::new();
        for _ in 0..4 {
            let mut published = npc(0, [x, 41.0, 8.5]);
            published.velocity = [speed, 0.0, 0.0];
            game.set_world_state(vec![published], WorldClock::default());
            let mut h = horse(1, [x + 4.0, 41.0, 8.5], None);
            h.velocity = [speed, 0.0, 0.0];
            game.set_entities(vec![h]);
            let mut a = animal_entity(2, [x + 8.0, 41.0, 8.5]);
            a.velocity = [speed, 0.0, 0.0];
            game.set_animals(vec![a]);
            let mut d = dog(3, [x + 12.0, 41.0, 8.5]);
            d.velocity = [speed, 0.0, 0.0];
            game.set_dogs(vec![d]);
            // One poll interval of frames between the publications.
            for _ in 0..15 {
                game.advance_bodies(1.0 / 60.0);
                npc_x.push(game.npcs[0].drawn[0]);
                horse_x.push(game.entities[0].drawn[0]);
                animal_x.push(game.animals[0].drawn[0]);
                dog_x.push(game.dogs[0].drawn[0]);
            }
            x += speed * 0.25;
        }
        for (name, track) in [
            ("townsman", &npc_x),
            ("horse", &horse_x),
            ("animal", &animal_x),
            ("dog", &dog_x),
        ] {
            assert_eq!(track.len(), 60, "the {name} did not run the full second");
            let mut moved = 0;
            let mut worst = 0.0f32;
            for pair in track.windows(2) {
                let step = (pair[1] - pair[0]).abs();
                if step > 1e-4 {
                    moved += 1;
                }
                worst = worst.max(step);
            }
            assert!(
                moved >= 55,
                "the {name} moved on {moved} of 59 frame pairs — the slideshow"
            );
            // A walking body covers speed/60 a frame; the ease's catch-up
            // after a publication may add to it, but never a whole step of
            // the publication (speed/4 = 0.85).
            assert!(
                worst < 0.2,
                "the {name} stepped {worst} blocks at a publication"
            );
        }
    }

    #[test]
    fn a_body_that_stops_comes_to_rest_on_its_publication() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let mut published = npc(0, [8.5, 41.0, 8.5]);
        published.velocity = [3.4, 0.0, 0.0];
        game.set_world_state(vec![published], WorldClock::default());
        for _ in 0..15 {
            game.advance_bodies(1.0 / 60.0);
        }
        // It stops where the server says: the next publication has the body
        // standing still, and the extrapolation is capped, so the drawn body
        // comes to rest *on* the publication and not past it.
        let stood = 9.35f32;
        game.set_world_state(vec![npc(0, [stood, 41.0, 8.5])], WorldClock::default());
        for _ in 0..240 {
            game.advance_bodies(1.0 / 60.0);
        }
        let drawn = game.npcs[0].drawn;
        assert!(
            (drawn[0] - stood).abs() < 0.05,
            "the body did not settle on the published position: {drawn:?}"
        );
    }

    #[test]
    fn a_new_body_starts_where_the_server_says_it_is() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.set_animals(vec![animal_entity(0, [8.5, 41.0, 8.5])]);
        game.advance_bodies(1.0 / 60.0);
        // A calf the server published for the first time between frames
        // starts at its own publication, not at some other body's place.
        game.set_animals(vec![
            animal_entity(0, [8.5, 41.0, 8.5]),
            animal_entity(1, [20.5, 41.0, 8.5]),
        ]);
        assert_eq!(game.animals[0].drawn, [8.5, 41.0, 8.5]);
        assert_eq!(game.animals[1].drawn, [20.5, 41.0, 8.5]);
    }

    #[test]
    fn the_gait_of_a_carried_body_is_the_clients_own_count() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let mut published = npc(0, [8.5, 41.0, 8.5]);
        published.velocity = [3.4, 0.0, 0.0];
        published.distance = 10.0; // the server's own count
        game.set_world_state(vec![published], WorldClock::default());
        for _ in 0..15 {
            game.advance_bodies(1.0 / 60.0);
        }
        // A quarter of a second of walking at 3.4 blocks a second adds
        // 0.85 to the client's own count, which starts from the server's.
        assert!(
            (game.npcs[0].distance - 10.85).abs() < 0.01,
            "the gait did not advance with the walk: {}",
            game.npcs[0].distance
        );
        // The next publication carries the server's number again; the
        // client's count does not reset to it — the gait is continuous, not
        // a march on the spot at every poll.
        let mut again = npc(0, [9.35, 41.0, 8.5]);
        again.velocity = [3.4, 0.0, 0.0];
        again.distance = 10.0;
        game.set_world_state(vec![again], WorldClock::default());
        assert!(
            game.npcs[0].distance > 10.8,
            "the publication reset the gait: {}",
            game.npcs[0].distance
        );
    }

    #[test]
    fn a_door_swing_is_interpolated_not_snapped() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let hinge = [25.0, 41.0, 38.5];
        // The server's own flap: a shove carries the leaf over at a steady
        // angular velocity, published four times a second. The flap stays
        // inside the jamb's stop (the published angle never passes
        // MAX_SWING, and neither does the drawn one — the clamp below the
        // ease holds it there): this test is about the cadence of the
        // swing, and `the_eased_door_never_draws_past_the_jamb` is about
        // its magnitude.
        let vel = 3.0f32;
        let mut angle = 0.0f32;
        let mut drawn = Vec::new();
        for _ in 0..2 {
            let mut d = door(0, 0, hinge, angle);
            d.vel = vel;
            game.set_doors(vec![d]);
            for _ in 0..15 {
                game.advance_bodies(1.0 / 60.0);
                drawn.push(game.doors[0].drawn_angle);
            }
            angle += vel * 0.25;
        }
        // Thirty frames of swing, thirty places: the leaf moves on every
        // frame, not in two steps.
        let mut moved = 0;
        let mut worst = 0.0f32;
        for pair in drawn.windows(2) {
            let step = (pair[1] - pair[0]).abs();
            if step > 1e-4 {
                moved += 1;
            }
            worst = worst.max(step);
        }
        assert!(
            moved >= 27,
            "the door moved on {moved} of 29 frame pairs — the slideshow"
        );
        // No frame jumps a step of the publication (vel/4 = 0.75 rad).
        assert!(
            worst < 0.4,
            "the door stepped {worst} radians at a publication"
        );
        // And a door that has come to rest comes to rest on its angle: the
        // spring has carried it to 1.9 and published zero velocity.
        game.set_doors(vec![door(0, 0, hinge, 1.9)]);
        for _ in 0..240 {
            game.advance_bodies(1.0 / 60.0);
        }
        assert!(
            (game.doors[0].drawn_angle - 1.9).abs() < 0.01,
            "the leaf did not settle on its published angle: {}",
            game.doors[0].drawn_angle
        );
    }

    #[test]
    fn a_door_leaf_keeps_its_swing_across_a_publication() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let hinge = [25.0, 41.0, 38.5];
        let mut d = door(0, 0, hinge, 0.5);
        d.vel = 6.0;
        game.set_doors(vec![d]);
        for _ in 0..15 {
            game.advance_bodies(1.0 / 60.0);
        }
        let mid = game.doors[0].drawn_angle;
        // The next publication, with the leaf further along: the drawn swing
        // does not jump to it.
        let mut next = door(0, 0, hinge, 1.2);
        next.vel = 6.0;
        game.set_doors(vec![next]);
        assert_eq!(
            game.doors[0].drawn_angle, mid,
            "the leaf jumped to the new publication"
        );
        // The leaves are carried by (id, leaf): a second leaf on the same
        // door is a different body and starts at its own publication.
        let mut both = door(0, 0, hinge, 1.2);
        both.vel = 6.0;
        let mut other = door(0, 1, hinge, 0.0);
        other.vel = -6.0;
        game.set_doors(vec![both, other]);
        assert_eq!(game.doors[1].drawn_angle, 0.0);
    }

    #[test]
    fn the_eased_door_never_draws_past_the_jamb() {
        // The server stops the leaf at MAX_SWING — the jamb's bang (D112) —
        // and never publishes past it. The ease extrapolates the published
        // angle by the published velocity, and at a slow frame rate that
        // target sails past the stop (the live proof measured a drawn 2.31
        // radians against a 1.9-radian stop). The drawn angle is a picture
        // of the swing: it must not draw the leaf through a wall the world
        // never lets it into, in either direction.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        let hinge = [25.0, 41.0, 38.5];
        let mut into_the_room = door(0, 0, hinge, 1.2);
        into_the_room.vel = 12.0;
        game.set_doors(vec![into_the_room]);
        for _ in 0..60 {
            game.advance_bodies(1.0 / 30.0); // a slow client's frame
        }
        assert!(
            game.doors[0].drawn_angle <= MAX_SWING + 1e-4,
            "the ease drew the leaf {} radians — past the jamb's {}-radian stop",
            game.doors[0].drawn_angle,
            MAX_SWING
        );
        // And the other way: a leaf swinging out to the street stops at the
        // other jamb too.
        let mut to_the_street = door(0, 0, hinge, -1.2);
        to_the_street.vel = -12.0;
        game.set_doors(vec![to_the_street]);
        for _ in 0..60 {
            game.advance_bodies(1.0 / 30.0);
        }
        assert!(
            game.doors[0].drawn_angle >= -MAX_SWING - 1e-4,
            "the ease drew the leaf {} radians — past the street-side stop",
            game.doors[0].drawn_angle
        );
    }

    #[test]
    fn with_the_ease_off_the_town_is_drawn_at_its_publications() {
        // The negative control (?ease=0, D38's rule): every body is drawn
        // **at** its publication, the way the client drew the town before
        // F28 — the slideshow, kept so the proof can show both halves.
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.body_ease = false;
        let mut published = npc(0, [8.5, 41.0, 8.5]);
        published.velocity = [3.4, 0.0, 0.0];
        game.set_world_state(vec![published], WorldClock::default());
        game.advance_bodies(1.0 / 60.0);
        assert_eq!(game.npcs[0].drawn, [8.5, 41.0, 8.5]);
        // The next publication is a step, not a carry: nothing is carried
        // over and the body is drawn at it.
        let mut moved = npc(0, [9.35, 41.0, 8.5]);
        moved.velocity = [3.4, 0.0, 0.0];
        game.set_world_state(vec![moved], WorldClock::default());
        assert_eq!(
            game.npcs[0].drawn,
            [9.35, 41.0, 8.5],
            "the ease carried a body the control wants at its publication"
        );
        // The gait is the published one, not the client's own count.
        let mut gaits = npc(0, [9.35, 41.0, 8.5]);
        gaits.velocity = [3.4, 0.0, 0.0];
        gaits.distance = 7.0;
        game.set_world_state(vec![gaits], WorldClock::default());
        game.advance_bodies(1.0 / 60.0);
        assert_eq!(game.npcs[0].distance, 7.0);
        // The door snaps too.
        let hinge = [25.0, 41.0, 38.5];
        game.set_doors(vec![door(0, 0, hinge, 1.2)]);
        game.advance_bodies(1.0 / 60.0);
        assert_eq!(game.doors[0].drawn_angle, 1.2);
    }

    // ---- roadmap F29: walk up and use it. The prompt is the client's
    // guess, built only from the server's publications; these tests are
    // the guess's own arithmetic.

    #[test]
    fn a_place_within_its_reach_prompts_for_it() {
        let mut game = Game::new(manifest());
        game.teleport([31.5, 64.0, 21.5]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        assert_eq!(game.use_action(), Some(UseAction::Board));
        assert_eq!(
            game.use_prompt(),
            Some(("E — read the board".to_string(), "board"))
        );
    }

    #[test]
    fn a_place_outside_its_reach_is_silent() {
        let mut game = Game::new(manifest());
        game.teleport([-3.5, 64.0, -57.5]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        assert_eq!(game.use_action(), None);
        assert_eq!(game.use_prompt(), None);
    }

    #[test]
    fn the_reach_is_horizontal() {
        // The server's reach measures dx and dz only; a body directly
        // above or below the stand still counts, exactly as `GET /board`
        // and `GET /shop` count it.
        let mut game = Game::new(manifest());
        game.teleport([29.5, 40.0, 21.0]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        assert_eq!(game.use_action(), Some(UseAction::Board));
    }

    #[test]
    fn a_store_prompts_with_its_own_name() {
        let mut game = Game::new(manifest());
        game.teleport([27.5, 64.0, 38.5]);
        game.set_usable(vec![usable("shop", 25.0, 38.5, 5.0, Some("General Store"))]);
        assert_eq!(
            game.use_action(),
            Some(UseAction::Shop(Some("General Store".to_string())))
        );
        assert_eq!(
            game.use_prompt(),
            Some(("E — shop at the General Store".to_string(), "shop"))
        );
    }

    #[test]
    fn a_mounted_body_answers_for_its_horse_first() {
        let mut game = Game::new(manifest());
        game.teleport([31.5, 64.0, 21.5]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.set_mounted(Some(0));
        assert_eq!(game.use_action(), Some(UseAction::Dismount));
        assert_eq!(
            game.use_prompt(),
            Some(("E — dismount".to_string(), "dismount"))
        );
    }

    #[test]
    fn a_free_horse_within_the_mount_reach_prompts_for_the_ride() {
        let mut game = Game::new(manifest());
        game.teleport([33.5, 64.0, 22.5]);
        game.set_entities(vec![horse(0, [34.5, 64.0, 22.5], None)]);
        game.set_mount_reach(3.5);
        assert_eq!(game.use_action(), Some(UseAction::Ride));
        assert_eq!(game.use_prompt(), Some(("E — ride".to_string(), "horse")));
    }

    #[test]
    fn a_horse_with_a_rider_is_passed_by() {
        let mut game = Game::new(manifest());
        game.teleport([33.5, 64.0, 22.5]);
        game.set_entities(vec![horse(0, [34.5, 64.0, 22.5], Some("someone"))]);
        game.set_mount_reach(3.5);
        assert_eq!(game.use_action(), None);
    }

    #[test]
    fn a_mount_reach_the_server_has_not_published_prompts_nothing() {
        let mut game = Game::new(manifest());
        game.teleport([33.5, 64.0, 22.5]);
        game.set_entities(vec![horse(0, [34.5, 64.0, 22.5], None)]);
        assert_eq!(game.use_action(), None);
    }

    #[test]
    fn the_nearest_thing_in_reach_wins() {
        // The board and a free horse both stand in reach; the horse is
        // the nearer, and the prompt names the horse. This is the case
        // the saloon's rail makes real: its horse stands inside the
        // board's own reach, and the body at the rail is nearer the
        // horse than the board.
        let mut game = Game::new(manifest());
        game.teleport([31.5, 64.0, 21.5]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.set_entities(vec![horse(0, [32.0, 64.0, 21.5], None)]);
        game.set_mount_reach(3.5);
        assert_eq!(game.use_action(), Some(UseAction::Ride));
    }

    #[test]
    fn a_place_beats_a_horse_further_off() {
        // The reverse of the case above: the board is the nearer, and
        // the prompt names the board.
        let mut game = Game::new(manifest());
        game.teleport([30.5, 64.0, 21.2]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.set_entities(vec![horse(0, [33.5, 64.0, 22.5], None)]);
        game.set_mount_reach(3.5);
        assert_eq!(game.use_action(), Some(UseAction::Board));
    }

    // ---- roadmap F29's art half (D152): the marks over the things in
    // reach. The client owns the projection — the same camera the frame is
    // drawn with — and these tests are that arithmetic's own proof: a mark
    // lands where the anchor is, behind the camera is no mark, out of reach
    // is no mark, and a mounted body wears none.

    #[test]
    fn a_place_in_reach_wears_a_mark_over_its_face() {
        // The body stands four blocks from the board's face, looking at it.
        // The chunk has not arrived, so the ground is the player's own (the
        // D148 fallback), and the mark floats MARK_LIFT above it: the
        // anchor sits above the eye and straight ahead, so the mark lands
        // above the centre of the frame and on its centre line.
        let mut game = Game::new(manifest());
        game.teleport([29.5, 64.0, 25.0]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.yaw = 0.0;
        game.pitch = 0.0;
        let marks = game.reach_marks(16.0 / 9.0, [0.0; 3]);
        assert_eq!(marks.len(), 1, "the board in reach wears exactly one mark");
        assert_eq!(marks[0].kind, "board");
        assert!(
            marks[0].ndc[0].abs() < 0.01,
            "the mark is off the centre line: {:?}",
            marks[0].ndc
        );
        // 1/tan(35°) × 1.08 / 4.0 ≈ 0.386: the anchor is 1.08 above the
        // eye (66.7 against 65.62) and four blocks ahead.
        assert!(
            (0.30..0.48).contains(&marks[0].ndc[1]),
            "the mark is not over the board's face: {:?}",
            marks[0].ndc
        );
    }

    #[test]
    fn a_mark_behind_the_camera_is_not_drawn() {
        // The same body turned around: the board stands behind the eye, and
        // a mark behind the camera would project to a mirrored point that
        // reads as being in front — so it is no mark at all.
        let mut game = Game::new(manifest());
        game.teleport([29.5, 64.0, 25.0]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.yaw = std::f32::consts::PI;
        assert!(game.reach_marks(16.0 / 9.0, [0.0; 3]).is_empty());
    }

    #[test]
    fn a_place_outside_its_reach_wears_no_mark() {
        let mut game = Game::new(manifest());
        game.teleport([-3.5, 64.0, -57.5]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        assert!(game.reach_marks(16.0 / 9.0, [0.0; 3]).is_empty());
    }

    #[test]
    fn a_free_horse_in_the_mount_reach_wears_a_mark_over_its_back() {
        let mut game = Game::new(manifest());
        game.teleport([8.5, 64.0, 12.0]);
        game.set_entities(vec![horse(0, [8.5, 64.0, 8.6], None)]);
        game.set_mount_reach(3.5);
        game.yaw = 0.0;
        let marks = game.reach_marks(16.0 / 9.0, [0.0; 3]);
        assert_eq!(marks.len(), 1, "the free horse in reach wears one mark");
        assert_eq!(marks[0].kind, "horse");
        // The anchor is MARK_HORSE_LIFT over the hooves: 0.28 above the
        // eye at 3.4 blocks — a mark just above the centre line.
        assert!(
            (0.05..0.25).contains(&marks[0].ndc[1]),
            "the mark is not over the horse's back: {:?}",
            marks[0].ndc
        );
    }

    #[test]
    fn a_horse_somebody_rides_wears_no_mark() {
        let mut game = Game::new(manifest());
        game.teleport([8.5, 64.0, 12.0]);
        game.set_entities(vec![horse(0, [8.5, 64.0, 8.6], Some("other"))]);
        game.set_mount_reach(3.5);
        assert!(game.reach_marks(16.0 / 9.0, [0.0; 3]).is_empty());
    }

    #[test]
    fn a_mounted_body_wears_no_marks() {
        // From the saddle `E` answers for its own horse first (D151): a
        // place's mark would promise what `E` would refuse, so the mounted
        // body wears nothing — not the board in reach, not the free horse.
        let mut game = Game::new(manifest());
        game.teleport([29.5, 64.0, 25.0]);
        game.set_usable(vec![usable("board", 29.5, 21.0, 5.0, None)]);
        game.set_entities(vec![horse(0, [30.0, 64.0, 24.0], None)]);
        game.set_mount_reach(3.5);
        game.set_mounted(Some(0));
        assert!(game.reach_marks(16.0 / 9.0, [0.0; 3]).is_empty());
    }

    #[test]
    fn the_mark_follows_the_drawn_horse_not_the_publication() {
        // D148's rule, a mark's width wide: the reach is measured on the
        // published position (the server's number), and the anchor rides
        // the drawn one — so the mark sits over the horse the player sees
        // even between publications, when the drawn body has carried past.
        let mut game = Game::new(manifest());
        game.teleport([8.5, 64.0, 12.0]);
        let mut h = horse(0, [8.5, 64.0, 8.5], None);
        h.drawn = [9.5, 64.0, 8.5];
        game.set_entities(vec![h]);
        game.set_mount_reach(3.5);
        game.yaw = 0.0;
        let marks = game.reach_marks(16.0 / 9.0, [0.0; 3]);
        assert_eq!(marks.len(), 1);
        assert!(
            marks[0].ndc[0] > 0.05,
            "the mark did not follow the drawn horse to the right: {:?}",
            marks[0].ndc
        );
    }

    #[test]
    fn the_ground_scan_finds_the_surface_and_falls_back_off_chunk() {
        // A column with a plank at y 60 stands on the surface at 61 — the
        // D148 rule the placement sites hold to — and a column whose chunk
        // has not arrived falls back to the ground the player stands on.
        let mut game = Game::new(manifest());
        let mut chunk = Chunk::empty(0, 0);
        chunk.set(10, 60, 10, block_id("plank"));
        game.store.insert(chunk);
        assert_eq!(game.ground_surface(10.5, 10.5, 0.0), 61.0);
        assert_eq!(game.ground_surface(2.5, 2.5, 64.0), 64.0);
    }
}
