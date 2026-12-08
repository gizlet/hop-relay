//! Pure-Rust LDtk v1.5.3 JSON loader and level-integrity validator.
//! Zero raylib dependency so `./scripts/dev.sh test` runs headless in CI.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};

pub const TILE: i32 = 16;
pub const TILE_F: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty = 0,
    Solid = 1,
    OneWay = 2,
    Spike = 3,
    Crumbly = 4,
    Water = 5,
}

impl Cell {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Cell::Solid,
            2 => Cell::OneWay,
            3 => Cell::Spike,
            4 => Cell::Crumbly,
            5 => Cell::Water,
            _ => Cell::Empty,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biome {
    Meadow,
    Canyon,
    Frost,
    Clockwork,
}

impl Biome {
    fn from_str(s: &str) -> Self {
        match s {
            "Canyon" => Biome::Canyon,
            "Frost" => Biome::Frost,
            "Clockwork" => Biome::Clockwork,
            _ => Biome::Meadow,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcWho {
    Keeper,
    Bit,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct AutoTile {
    pub x: i32,
    pub y: i32,
    pub src_x: i32,
    pub src_y: i32,
    pub flip: u8,
    pub col: usize,
    pub is_crumbly: bool,
}

#[derive(Clone, Debug)]
pub struct NpcDef {
    pub who: NpcWho,
    pub line_key: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct CheckpointDef {
    pub order: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct BadgeDef {
    pub slot: u8,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SpringDef {
    pub x: f32,
    pub y: f32,
    pub power: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CrystalDef {
    pub x: f32,
    pub y: f32,
    pub respawn_sec: f32,
}

#[derive(Clone, Debug)]
pub struct PatrolDef {
    pub waypoints: Vec<(f32, f32)>,
    pub speed: f32,
    pub flying: bool,
}

#[derive(Clone, Debug)]
pub struct PlatformDef {
    pub waypoints: Vec<(f32, f32)>,
    pub speed: f32,
    pub width_tiles: i32,
    pub wait_sec: f32,
}

#[derive(Clone, Debug)]
pub struct SwitchDef {
    pub iid: String,
    pub target_iid: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub struct GateDef {
    pub iid: String,
    pub x: f32,
    pub y: f32,
    pub height_tiles: i32,
    pub initially_open: bool,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub identifier: String,
    pub title_en: String,
    pub title_zh: String,
    pub biome: Biome,
    pub par_time_sec: f32,
    pub c_wid: usize,
    pub c_hei: usize,
    pub px_wid: i32,
    pub px_hei: i32,
    pub grid: Vec<Cell>,
    /// Auto-layer tiles bucketed by column for O(1) camera culling.
    pub tile_cols: Vec<Vec<AutoTile>>,
    pub spawn: (f32, f32),
    pub goal: (f32, f32),
    pub npcs: Vec<NpcDef>,
    pub checkpoints: Vec<CheckpointDef>,
    pub badges: Vec<BadgeDef>,
    pub springs: Vec<SpringDef>,
    pub crystals: Vec<CrystalDef>,
    pub patrols: Vec<PatrolDef>,
    pub platforms: Vec<PlatformDef>,
    pub switches: Vec<SwitchDef>,
    pub gates: Vec<GateDef>,
    // Raw counts preserved for schema validation.
    spawn_count: usize,
    goal_count: usize,
}

impl Level {
    pub fn cell(&self, cx: i32, cy: i32) -> Cell {
        if cx < 0 || cx >= self.c_wid as i32 {
            return Cell::Solid;
        }
        if cy < 0 {
            return Cell::Empty;
        }
        if cy >= self.c_hei as i32 {
            return Cell::Water;
        }
        self.grid[cy as usize * self.c_wid + cx as usize]
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct World {
    pub json_version: String,
    pub levels: Vec<Level>,
}

// ---- Serde mirrors for LDtk 1.5.3 JSON -----------------------------------

#[derive(Deserialize)]
struct RawWorld {
    #[serde(rename = "jsonVersion")]
    json_version: String,
    levels: Vec<RawLevel>,
}

#[derive(Deserialize)]
struct RawLevel {
    identifier: String,
    #[serde(rename = "pxWid")]
    px_wid: i32,
    #[serde(rename = "pxHei")]
    px_hei: i32,
    #[serde(rename = "fieldInstances", default)]
    field_instances: Vec<RawField>,
    #[serde(rename = "layerInstances", default)]
    layer_instances: Vec<RawLayer>,
}

#[derive(Deserialize)]
struct RawLayer {
    #[serde(rename = "__identifier")]
    identifier: String,
    #[serde(rename = "__cWid")]
    c_wid: usize,
    #[serde(rename = "__cHei")]
    c_hei: usize,
    #[serde(rename = "intGridCsv", default)]
    int_grid_csv: Vec<i32>,
    #[serde(rename = "autoLayerTiles", default)]
    auto_layer_tiles: Vec<RawTile>,
    #[serde(rename = "entityInstances", default)]
    entity_instances: Vec<RawEntity>,
}

#[derive(Deserialize)]
struct RawTile {
    px: [i32; 2],
    src: [i32; 2],
    #[serde(default)]
    f: u8,
}

#[derive(Deserialize)]
struct RawEntity {
    #[serde(rename = "__identifier")]
    identifier: String,
    iid: String,
    px: [i32; 2],
    #[serde(rename = "fieldInstances", default)]
    field_instances: Vec<RawField>,
}

#[derive(Deserialize)]
struct RawField {
    #[serde(rename = "__identifier")]
    identifier: String,
    #[serde(rename = "__value")]
    value: serde_json::Value,
}

fn find_field<'a>(fields: &'a [RawField], name: &str) -> Option<&'a serde_json::Value> {
    fields.iter().find(|f| f.identifier == name).map(|f| &f.value)
}

fn str_field(fields: &[RawField], name: &str, default: &str) -> String {
    find_field(fields, name).and_then(|v| v.as_str()).unwrap_or(default).to_string()
}

fn f32_field(fields: &[RawField], name: &str, default: f32) -> f32 {
    find_field(fields, name).and_then(|v| v.as_f64()).map(|v| v as f32).unwrap_or(default)
}

fn i32_field(fields: &[RawField], name: &str, default: i32) -> i32 {
    find_field(fields, name).and_then(|v| v.as_i64()).map(|v| v as i32).unwrap_or(default)
}

fn bool_field(fields: &[RawField], name: &str, default: bool) -> bool {
    find_field(fields, name).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn waypoints_field(fields: &[RawField], fallback: (f32, f32)) -> Vec<(f32, f32)> {
    let Some(arr) = find_field(fields, "waypoints").and_then(|v| v.as_array()) else {
        return vec![fallback];
    };
    let pts: Vec<(f32, f32)> = arr
        .iter()
        .filter_map(|p| {
            let cx = p.get("cx")?.as_f64()? as f32;
            let cy = p.get("cy")?.as_f64()? as f32;
            Some((cx * TILE_F + TILE_F * 0.5, (cy + 1.0) * TILE_F))
        })
        .collect();
    if pts.is_empty() { vec![fallback] } else { pts }
}

impl World {
    pub fn from_json(json_str: &str) -> Result<Self, String> {
        let raw: RawWorld = serde_json::from_str(json_str).map_err(|e| format!("LDtk JSON parse error: {e}"))?;
        let mut levels = Vec::with_capacity(raw.levels.len());
        for rl in raw.levels {
            let title_en = str_field(&rl.field_instances, "title_en", &rl.identifier);
            let title_zh = str_field(&rl.field_instances, "title_zh", &title_en);
            let biome = Biome::from_str(&str_field(&rl.field_instances, "biome", "Meadow"));
            let par_time_sec = f32_field(&rl.field_instances, "par_time_sec", 30.0);

            let mut c_wid = (rl.px_wid / TILE) as usize;
            let mut c_hei = (rl.px_hei / TILE) as usize;
            let mut grid = vec![Cell::Empty; c_wid * c_hei];
            let mut tile_cols: Vec<Vec<AutoTile>> = vec![Vec::new(); c_wid.max(1)];

            let mut spawn = (32.0, 160.0);
            let mut goal = (rl.px_wid as f32 - 32.0, 160.0);
            let (mut spawn_count, mut goal_count) = (0usize, 0usize);
            let mut npcs = Vec::new();
            let mut checkpoints = Vec::new();
            let mut badges = Vec::new();
            let mut springs = Vec::new();
            let mut crystals = Vec::new();
            let mut patrols = Vec::new();
            let mut platforms = Vec::new();
            let mut switches = Vec::new();
            let mut gates = Vec::new();

            for layer in rl.layer_instances {
                if layer.identifier == "Collision" {
                    c_wid = layer.c_wid;
                    c_hei = layer.c_hei;
                    grid = layer.int_grid_csv.into_iter().map(Cell::from_i32).collect();
                    tile_cols = vec![Vec::new(); c_wid.max(1)];
                    for t in layer.auto_layer_tiles {
                        let col = (t.px[0] / TILE).clamp(0, c_wid.saturating_sub(1) as i32) as usize;
                        let row = (t.px[1] / TILE).clamp(0, c_hei.saturating_sub(1) as i32) as usize;
                        let is_crumbly = grid.get(row * c_wid + col).copied() == Some(Cell::Crumbly);
                        tile_cols[col].push(AutoTile {
                            x: t.px[0],
                            y: t.px[1],
                            src_x: t.src[0],
                            src_y: t.src[1],
                            flip: t.f,
                            col,
                            is_crumbly,
                        });
                    }
                } else if layer.identifier == "Entities" {
                    for e in layer.entity_instances {
                        let (x, y) = (e.px[0] as f32, e.px[1] as f32);
                        match e.identifier.as_str() {
                            "PlayerSpawn" => {
                                spawn = (x, y);
                                spawn_count += 1;
                            }
                            "GoalFlag" => {
                                goal = (x, y);
                                goal_count += 1;
                            }
                            "Npc" => {
                                let who = match str_field(&e.field_instances, "who", "Keeper").as_str() {
                                    "Bit" => NpcWho::Bit,
                                    _ => NpcWho::Keeper,
                                };
                                let line_key = str_field(&e.field_instances, "line_key", "l1_keeper");
                                npcs.push(NpcDef { who, line_key, x, y });
                            }
                            "Checkpoint" => {
                                checkpoints.push(CheckpointDef {
                                    order: i32_field(&e.field_instances, "order", 1),
                                    x,
                                    y,
                                });
                            }
                            "Badge" => {
                                badges.push(BadgeDef {
                                    slot: i32_field(&e.field_instances, "slot", 1).clamp(1, 3) as u8,
                                    x,
                                    y: y - 8.0,
                                });
                            }
                            "Spring" => {
                                springs.push(SpringDef {
                                    x,
                                    y,
                                    power: f32_field(&e.field_instances, "power", 1.0),
                                });
                            }
                            "DashCrystal" => {
                                crystals.push(CrystalDef {
                                    x,
                                    y: y - 8.0,
                                    respawn_sec: f32_field(&e.field_instances, "respawn_sec", 2.0),
                                });
                            }
                            "PatrolBot" => {
                                patrols.push(PatrolDef {
                                    waypoints: waypoints_field(&e.field_instances, (x, y)),
                                    speed: f32_field(&e.field_instances, "speed", 48.0),
                                    flying: bool_field(&e.field_instances, "flying", false),
                                });
                            }
                            "MovingPlatform" => {
                                platforms.push(PlatformDef {
                                    waypoints: waypoints_field(&e.field_instances, (x, y)),
                                    speed: f32_field(&e.field_instances, "speed", 48.0),
                                    width_tiles: i32_field(&e.field_instances, "width_tiles", 3).max(1),
                                    wait_sec: f32_field(&e.field_instances, "wait_sec", 0.35),
                                });
                            }
                            "Switch" => {
                                let target_iid = find_field(&e.field_instances, "target")
                                    .and_then(|v| v.get("entityIid"))
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                switches.push(SwitchDef { iid: e.iid, target_iid, x, y });
                            }
                            "Gate" => {
                                gates.push(GateDef {
                                    iid: e.iid,
                                    x,
                                    y,
                                    height_tiles: i32_field(&e.field_instances, "height_tiles", 2).max(1),
                                    initially_open: bool_field(&e.field_instances, "initially_open", false),
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }

            levels.push(Level {
                identifier: rl.identifier,
                title_en,
                title_zh,
                biome,
                par_time_sec,
                c_wid,
                c_hei,
                px_wid: rl.px_wid,
                px_hei: rl.px_hei,
                grid,
                tile_cols,
                spawn,
                goal,
                npcs,
                checkpoints,
                badges,
                springs,
                crystals,
                patrols,
                platforms,
                switches,
                gates,
                spawn_count,
                goal_count,
            });
        }
        Ok(World { json_version: raw.json_version, levels })
    }

    /// Embedded default world (compiled into every native & WASM binary).
    pub fn embedded() -> Self {
        Self::from_json(include_str!("../assets/world.ldtk")).expect("embedded world.ldtk must be valid")
    }

    /// Validates all LDtk structural & gameplay invariants for CI gating.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        if self.levels.len() < 6 {
            errs.push(format!("expected at least 6 levels, got {}", self.levels.len()));
        }
        for lvl in &self.levels {
            let id = &lvl.identifier;
            if lvl.title_en.is_empty() || lvl.title_zh.is_empty() {
                errs.push(format!("{id}: missing title_en or title_zh"));
            }
            if lvl.par_time_sec <= 5.0 {
                errs.push(format!("{id}: par_time_sec too small ({})", lvl.par_time_sec));
            }
            if lvl.spawn_count != 1 {
                errs.push(format!("{id}: expected 1 PlayerSpawn, got {}", lvl.spawn_count));
            }
            if lvl.goal_count != 1 {
                errs.push(format!("{id}: expected 1 GoalFlag, got {}", lvl.goal_count));
            }
            if lvl.badges.len() != 3 {
                errs.push(format!("{id}: expected 3 Badges, got {}", lvl.badges.len()));
            }
            let slots: HashSet<u8> = lvl.badges.iter().map(|b| b.slot).collect();
            if slots.len() != 3 {
                errs.push(format!("{id}: duplicate Badge slot IDs"));
            }
            let gate_iids: HashMap<&str, usize> =
                lvl.gates.iter().enumerate().map(|(i, g)| (g.iid.as_str(), i)).collect();
            for sw in &lvl.switches {
                if !gate_iids.contains_key(sw.target_iid.as_str()) {
                    errs.push(format!("{id}: Switch {} targets missing Gate {}", sw.iid, sw.target_iid));
                }
            }
            // Spawn safety: no spike within 2 tiles, and solid/oneway floor within 4 tiles below.
            let scx = (lvl.spawn.0 / TILE_F) as i32;
            let scy = ((lvl.spawn.1 - 1.0) / TILE_F) as i32;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if lvl.cell(scx + dx, scy + dy) == Cell::Spike {
                        errs.push(format!("{id}: Spike too close to PlayerSpawn"));
                    }
                }
            }
            let has_floor = (1..=4).any(|dy| matches!(lvl.cell(scx, scy + dy), Cell::Solid | Cell::OneWay));
            if !has_floor {
                errs.push(format!("{id}: PlayerSpawn has no floor within 4 tiles below"));
            }
            // Waypoints inside bounds.
            for p in &lvl.patrols {
                for &(wx, wy) in &p.waypoints {
                    if wx < 0.0 || wx > lvl.px_wid as f32 || wy < 0.0 || wy > lvl.px_hei as f32 {
                        errs.push(format!("{id}: PatrolBot waypoint out of bounds ({wx}, {wy})"));
                    }
                }
            }
            for mp in &lvl.platforms {
                for &(wx, wy) in &mp.waypoints {
                    if wx < 0.0 || wx > lvl.px_wid as f32 || wy < 0.0 || wy > lvl.px_hei as f32 {
                        errs.push(format!("{id}: MovingPlatform waypoint out of bounds ({wx}, {wy})"));
                    }
                }
            }
            // Mali-G31 viewport vertex budget: any 22-column window must stay <= 2,200 tile vertices.
            let win = 22usize.min(lvl.tile_cols.len());
            for start in 0..=lvl.tile_cols.len().saturating_sub(win) {
                let tiles: usize = lvl.tile_cols[start..start + win].iter().map(Vec::len).sum();
                let verts = tiles * 4;
                if verts > 2200 {
                    errs.push(format!("{id}: viewport cols {start}..{} draws {verts} tile vertices (> 2200)", start + win));
                }
            }
        }
        if errs.is_empty() { Ok(()) } else { Err(errs) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_world_passes_all_invariants() {
        let world = World::embedded();
        assert_eq!(world.json_version, "1.5.3");
        if let Err(errs) = world.validate() {
            panic!("LDtk world validation failed:\n{}", errs.join("\n"));
        }
    }
}
