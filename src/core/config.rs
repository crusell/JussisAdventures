//! Editable game data, loaded from `assets/` when the game starts.

use bevy::prelude::*;
use serde::{Deserialize, de::DeserializeOwned};
use std::path::PathBuf;

#[derive(Resource, Deserialize, Clone, Debug)]
pub struct Tuning {
    pub movement: MovementTuning,
    pub camera: CameraTuning,
    pub characters: CharacterTuning,
}

#[derive(Deserialize, Clone, Debug)]
pub struct CharacterTuning {
    /// Standing shoulder heights relative to Jussi, without ears, fur and tail.
    pub selma_shoulder: f32,
    pub mjauritz_shoulder: f32,
    pub jussi_wears_harness: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MovementTuning {
    pub run_speed: f32,
    pub sprint_speed: f32,
    pub acceleration: f32,
    pub deceleration: f32,
    pub air_control: f32,
    pub turn_rate: f32,
    pub gravity: f32,
    pub jump_speed: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub step_height: f32,
    pub radius: f32,
    pub height: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct CameraTuning {
    pub distance: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub target_height: f32,
    pub mouse_sensitivity: f32,
    pub stick_sensitivity: f32,
    pub fov_degrees: f32,
    pub sprint_fov_boost: f32,
    pub auto_center: bool,
}

/// Everything that makes one world: layout, collectibles and scenery.
#[derive(Resource, Deserialize, Clone, Debug)]
pub struct WorldDef {
    pub seed: u64,
    pub half_size: (f32, f32),
    pub spawn: (f32, f32),
    pub spawn_yaw: f32,
    pub balls: Vec<BallDef>,
    pub flat: Vec<Rectangle2>,
    pub paths: Vec<PathDef>,
    pub beds: Vec<Rectangle2>,
    pub drifts: Vec<DriftDef>,
    /// Water outside the garden: centre, half size.
    pub lake: Rectangle2,
    pub props: Vec<PropDef>,
    pub trees: Vec<TreeDef>,
    pub bushes: Vec<BushDef>,
    pub rocks: Vec<RockDef>,
}

/// Centre and half size.
pub type Rectangle2 = ((f32, f32), (f32, f32));

#[derive(Deserialize, Clone, Debug)]
pub struct BallDef {
    pub at: (f32, f32),
    pub hint: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct PathDef {
    pub points: Vec<(f32, f32)>,
    pub width: f32,
}

/// A patch of wild flowers growing in the lawn.
#[derive(Deserialize, Clone, Debug)]
pub struct DriftDef {
    pub at: (f32, f32),
    pub radius: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    House,
    Shed,
    Crates,
    Sandpit,
    VegBeds,
    Table,
    Bench,
    Flagpole,
    Birdhouse,
    WaterBowl,
    Hose,
    ToyBone,
    ToyRope,
    Wheelbarrow,
    Lamp,
}

#[derive(Deserialize, Clone, Debug)]
pub struct PropDef {
    pub kind: PropKind,
    pub at: (f32, f32),
    #[serde(default)]
    pub yaw: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeKind {
    Apple,
    Birch,
    Pine,
    /// Any big, round broadleaf tree.
    Oak,
}

#[derive(Deserialize, Clone, Debug)]
pub struct TreeDef {
    pub kind: TreeKind,
    pub at: (f32, f32),
    pub size: f32,
    pub yaw: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BushKind {
    Green,
    Lilac,
    Rose,
}

#[derive(Deserialize, Clone, Debug)]
pub struct BushDef {
    pub kind: BushKind,
    pub at: (f32, f32),
    pub size: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct RockDef {
    pub at: (f32, f32),
    pub size: f32,
    pub height: f32,
}

/// Finds `assets/` next to the project during development and next to the
/// executable in a packaged game.
pub fn asset_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("BEVY_ASSET_ROOT") {
        return PathBuf::from(dir).join("assets");
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && dir.join("assets").is_dir()
    {
        return dir.join("assets");
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if dev.is_dir() {
        dev
    } else {
        PathBuf::from("assets")
    }
}

/// Reads a RON file from `assets/`, with an error a human can act on.
pub fn load<T: DeserializeOwned>(relative: &str) -> Result<T, String> {
    let path = asset_root().join(relative);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("Mistake in {}: {e}", path.display()))
}
