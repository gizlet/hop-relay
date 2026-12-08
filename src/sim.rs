//! Pure-Rust fixed-60Hz deterministic platformer simulation.
//! Zero raylib dependency so `cargo test` verifies all 6 LDtk levels headlessly.

use crate::ldtk::{Cell, Level, NpcWho, TILE_F};
use std::collections::{HashMap, HashSet};

pub const DT: f32 = 1.0 / 60.0;

const HALF_W: f32 = 5.5;
const HEIGHT: f32 = 14.0;
const MAX_RUN: f32 = 130.0;
const GROUND_ACCEL: f32 = 1250.0;
const GROUND_DECEL: f32 = 1500.0;
const AIR_ACCEL: f32 = 860.0;
const AIR_DECEL: f32 = 340.0;
const GRAVITY: f32 = 720.0;
const FALL_GRAVITY: f32 = 1040.0;
const MAX_FALL: f32 = 285.0;
const JUMP_VEL: f32 = -274.0;
const SPRING_VEL: f32 = -438.0;
const DASH_SPEED: f32 = 325.0;
const DASH_DUR: f32 = 0.165;
const DASH_GRACE: f32 = 0.05;
const COYOTE_DUR: f32 = 0.105;
const JUMP_BUF_DUR: f32 = 0.105;

#[derive(Clone, Copy, Default, Debug)]
pub struct SimInput {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum PortraitId {
    HopHappy,
    HopFocus,
    HopClear,
    HopBonk,
    KeeperCalm,
    KeeperCheer,
    BitEureka,
    BitProud,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub portrait: PortraitId,
    pub line_key: String,
    pub timer: f32,
    pub duration: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Trail {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct SimEvents {
    pub jumped: bool,
    pub dashed: bool,
    pub sprung: bool,
    pub crystal: bool,
    pub badge: bool,
    pub switch: bool,
    pub crumbled: bool,
    pub stomped: bool,
    pub checkpoint: bool,
    pub hurt: bool,
    pub cleared: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BadgeState {
    pub slot: u8,
    pub x: f32,
    pub y: f32,
    pub got: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct SpringState {
    pub x: f32,
    pub y: f32,
    pub power: f32,
    pub anim: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CrystalState {
    pub x: f32,
    pub y: f32,
    pub cooldown: f32,
    pub respawn_sec: f32,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct PatrolState {
    pub x: f32,
    pub y: f32,
    pub seg: usize,
    pub t: f32,
    pub forward: bool,
    pub alive: bool,
    pub flying: bool,
    pub speed: f32,
    pub waypoints: Vec<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct PlatformState {
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub seg: usize,
    pub t: f32,
    pub forward: bool,
    pub wait: f32,
    pub width_tiles: i32,
    pub speed: f32,
    pub wait_sec: f32,
    pub waypoints: Vec<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct GateState {
    pub iid: String,
    pub x: f32,
    pub y: f32,
    pub height_tiles: i32,
    pub open: bool,
    pub open_anim: f32,
}

#[derive(Clone, Debug)]
pub struct SwitchState {
    pub x: f32,
    pub y: f32,
    pub target_idx: Option<usize>,
    pub triggered: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct CheckpointState {
    pub x: f32,
    pub y: f32,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct NpcState {
    pub who: NpcWho,
    pub line_key: String,
    pub x: f32,
    pub y: f32,
    pub spoken: bool,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub on_ground: bool,
    pub coyote: f32,
    pub jump_buf: f32,
    pub can_dash: bool,
    pub dash_timer: f32,
    pub dash_grace: f32,
    pub dash_vx: f32,
    pub dash_vy: f32,
    pub squash_x: f32,
    pub squash_y: f32,
    pub anim_t: f32,
    pub respawn_timer: f32,
    pub respawn: (f32, f32),
    pub was_jump_held: bool,
}

pub struct Sim {
    pub level: Level,
    pub level_idx: usize,
    pub grid: Vec<Cell>,
    pub broken_crumbly: HashSet<(i32, i32)>,
    pub player: Player,
    pub badges: Vec<BadgeState>,
    pub springs: Vec<SpringState>,
    pub crystals: Vec<CrystalState>,
    pub patrols: Vec<PatrolState>,
    pub platforms: Vec<PlatformState>,
    pub switches: Vec<SwitchState>,
    pub gates: Vec<GateState>,
    pub checkpoints: Vec<CheckpointState>,
    pub npcs: Vec<NpcState>,
    pub toast: Option<Toast>,
    pub particles: Vec<Particle>,
    pub trails: Vec<Trail>,
    pub elapsed: f32,
    pub hitstop: f32,
    pub shake: f32,
    pub deaths: u32,
    pub cleared: bool,
    pub stars: u8,
    pub tick: u32,
    pub bonk_toasted: bool,
    pub goal_anim: f32,
    rng: u32,
}

impl Sim {
    pub fn new(level: Level, level_idx: usize) -> Self {
        let grid = level.grid.clone();
        let badges = level
            .badges
            .iter()
            .map(|b| BadgeState { slot: b.slot, x: b.x, y: b.y, got: false })
            .collect();
        let springs = level
            .springs
            .iter()
            .map(|s| SpringState { x: s.x, y: s.y, power: s.power, anim: 0.0 })
            .collect();
        let crystals = level
            .crystals
            .iter()
            .map(|c| CrystalState { x: c.x, y: c.y, cooldown: 0.0, respawn_sec: c.respawn_sec })
            .collect();
        let patrols = level
            .patrols
            .iter()
            .map(|p| {
                let (x, y) = p.waypoints.first().copied().unwrap_or((0.0, 0.0));
                PatrolState {
                    x,
                    y,
                    seg: 0,
                    t: 0.0,
                    forward: true,
                    alive: true,
                    flying: p.flying,
                    speed: p.speed,
                    waypoints: p.waypoints.clone(),
                }
            })
            .collect();
        let platforms = level
            .platforms
            .iter()
            .map(|p| {
                let (x, y) = p.waypoints.first().copied().unwrap_or((0.0, 0.0));
                PlatformState {
                    x,
                    y,
                    prev_x: x,
                    prev_y: y,
                    seg: 0,
                    t: 0.0,
                    forward: true,
                    wait: 0.0,
                    width_tiles: p.width_tiles,
                    speed: p.speed,
                    wait_sec: p.wait_sec,
                    waypoints: p.waypoints.clone(),
                }
            })
            .collect();
        let gates: Vec<GateState> = level
            .gates
            .iter()
            .map(|g| GateState {
                iid: g.iid.clone(),
                x: g.x,
                y: g.y,
                height_tiles: g.height_tiles,
                open: g.initially_open,
                open_anim: if g.initially_open { 1.0 } else { 0.0 },
            })
            .collect();
        let gate_map: HashMap<&str, usize> =
            gates.iter().enumerate().map(|(i, g)| (g.iid.as_str(), i)).collect();
        let switches = level
            .switches
            .iter()
            .map(|s| SwitchState {
                x: s.x,
                y: s.y,
                target_idx: gate_map.get(s.target_iid.as_str()).copied(),
                triggered: false,
            })
            .collect();
        let checkpoints = level
            .checkpoints
            .iter()
            .map(|c| CheckpointState { x: c.x, y: c.y, active: false })
            .collect();
        let npcs = level
            .npcs
            .iter()
            .map(|n| NpcState { who: n.who, line_key: n.line_key.clone(), x: n.x, y: n.y, spoken: false })
            .collect();

        let spawn = level.spawn;
        let mut sim = Self {
            level,
            level_idx,
            grid,
            broken_crumbly: HashSet::new(),
            player: Player {
                x: spawn.0,
                y: spawn.1,
                vx: 0.0,
                vy: 0.0,
                facing: 1.0,
                on_ground: false,
                coyote: 0.0,
                jump_buf: 0.0,
                can_dash: true,
                dash_timer: 0.0,
                dash_grace: 0.0,
                dash_vx: 0.0,
                dash_vy: 0.0,
                squash_x: 1.0,
                squash_y: 1.0,
                anim_t: 0.0,
                respawn_timer: 0.0,
                respawn: spawn,
                was_jump_held: false,
            },
            badges,
            springs,
            crystals,
            patrols,
            platforms,
            switches,
            gates,
            checkpoints,
            npcs,
            toast: None,
            particles: Vec::with_capacity(96),
            trails: Vec::with_capacity(16),
            elapsed: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            deaths: 0,
            cleared: false,
            stars: 0,
            tick: 0,
            bonk_toasted: false,
            goal_anim: 0.0,
            rng: 0x5EED_1234 ^ (level_idx as u32).wrapping_mul(0x9E37_79B9),
        };
        if level_idx == 0 && sim.npcs.is_empty() {
            sim.show_toast(PortraitId::HopHappy, "hop_start", 3.0);
        }
        sim
    }

    pub fn retry_checkpoint(&mut self) {
        self.player.x = self.player.respawn.0;
        self.player.y = self.player.respawn.1;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.on_ground = false;
        self.player.coyote = 0.0;
        self.player.jump_buf = 0.0;
        self.player.can_dash = true;
        self.player.dash_timer = 0.0;
        self.player.dash_grace = 0.0;
        self.player.respawn_timer = 0.0;
        self.player.squash_x = 1.0;
        self.player.squash_y = 1.0;
        for c in &mut self.crystals {
            c.cooldown = 0.0;
        }
        self.spawn_burst(self.player.x, self.player.y - 8.0, 0x52D17A, 8, 70.0);
    }

    pub fn badges_got(&self) -> usize {
        self.badges.iter().filter(|b| b.got).count()
    }

    pub fn show_toast(&mut self, portrait: PortraitId, line_key: &str, duration: f32) {
        self.toast = Some(Toast { portrait, line_key: line_key.to_string(), timer: duration, duration });
    }

    fn cell(&self, cx: i32, cy: i32) -> Cell {
        if cx < 0 || cx >= self.level.c_wid as i32 {
            return Cell::Solid;
        }
        if cy < 0 {
            return Cell::Empty;
        }
        if cy >= self.level.c_hei as i32 {
            return Cell::Water;
        }
        self.grid[cy as usize * self.level.c_wid + cx as usize]
    }

    fn rand_f32(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 0xFFFF) as f32 / 65535.0
    }

    fn spawn_burst(&mut self, x: f32, y: f32, color: u32, n: usize, speed: f32) {
        for _ in 0..n {
            if self.particles.len() >= 120 {
                break;
            }
            let ang = self.rand_f32() * std::f32::consts::TAU;
            let spd = speed * (0.35 + 0.65 * self.rand_f32());
            let life = 0.22 + 0.26 * self.rand_f32();
            let size = 2.0 + 2.0 * self.rand_f32();
            self.particles.push(Particle {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 24.0,
                life,
                max_life: life,
                size,
                color,
            });
        }
    }

    fn break_crumbly_column(&mut self, cx: i32, cy: i32) -> bool {
        let mut broke = false;
        for dy in -2..=2 {
            let ny = cy + dy;
            if cx >= 0 && cx < self.level.c_wid as i32 && ny >= 0 && ny < self.level.c_hei as i32 {
                let idx = ny as usize * self.level.c_wid + cx as usize;
                if self.grid[idx] == Cell::Crumbly {
                    self.grid[idx] = Cell::Empty;
                    self.broken_crumbly.insert((cx, ny));
                    let wx = cx as f32 * TILE_F + 8.0;
                    let wy = ny as f32 * TILE_F + 8.0;
                    self.spawn_burst(wx, wy, 0xD99B52, 7, 110.0);
                    self.spawn_burst(wx, wy, 0xA78BFA, 4, 85.0);
                    broke = true;
                }
            }
        }
        broke
    }

    fn solid_at(&self, cx: i32, cy: i32) -> bool {
        matches!(self.cell(cx, cy), Cell::Solid | Cell::Crumbly)
    }

    fn gate_overlaps(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Option<(f32, f32, f32, f32)> {
        for g in &self.gates {
            if g.open {
                continue;
            }
            let gx0 = g.x - 8.0;
            let gx1 = g.x + 8.0;
            let gy1 = g.y;
            let gy0 = g.y - g.height_tiles as f32 * TILE_F;
            if x1 > gx0 && x0 < gx1 && y1 > gy0 && y0 < gy1 {
                return Some((gx0, gy0, gx1, gy1));
            }
        }
        None
    }

    fn trigger_hurt(&mut self, ev: &mut SimEvents) {
        if self.player.respawn_timer > 0.0 || self.cleared {
            return;
        }
        self.player.respawn_timer = 0.25;
        self.player.vx = -self.player.facing * 70.0;
        self.player.vy = -120.0;
        self.player.dash_timer = 0.0;
        self.deaths += 1;
        self.shake = 0.55;
        ev.hurt = true;
        self.spawn_burst(self.player.x, self.player.y - 7.0, 0xF25573, 14, 120.0);
        if !self.bonk_toasted {
            self.bonk_toasted = true;
            self.show_toast(PortraitId::HopBonk, "hop_bonk", 2.8);
        }
    }

    pub fn step(&mut self, input: SimInput) -> SimEvents {
        let mut ev = SimEvents::default();
        self.tick = self.tick.wrapping_add(1);

        // Update particles, trails, toast, shake even during hitstop.
        self.shake = (self.shake - DT * 2.8).max(0.0);
        if let Some(t) = &mut self.toast {
            t.timer -= DT;
            if t.timer <= 0.0 {
                self.toast = None;
            }
        }
        for p in &mut self.particles {
            p.x += p.vx * DT;
            p.y += p.vy * DT;
            p.vy += 260.0 * DT;
            p.life -= DT;
        }
        self.particles.retain(|p| p.life > 0.0);
        for tr in &mut self.trails {
            tr.life -= DT;
        }
        self.trails.retain(|tr| tr.life > 0.0);
        for s in &mut self.springs {
            s.anim = (s.anim - DT * 3.5).max(0.0);
        }
        for g in &mut self.gates {
            let target = if g.open { 1.0 } else { 0.0 };
            g.open_anim += (target - g.open_anim) * (DT * 10.0).min(1.0);
        }

        if self.cleared {
            self.goal_anim += DT;
            return ev;
        }

        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - DT).max(0.0);
            return ev;
        }

        self.elapsed += DT;

        // Recover squash & stretch smoothly.
        self.player.squash_x += (1.0 - self.player.squash_x) * 0.22;
        self.player.squash_y += (1.0 - self.player.squash_y) * 0.22;
        self.player.anim_t += DT;

        // Respawn countdown.
        if self.player.respawn_timer > 0.0 {
            self.player.respawn_timer -= DT;
            if self.player.respawn_timer <= 0.0 {
                self.retry_checkpoint();
            }
            return ev;
        }

        // 1. Advance MovingPlatforms and carry player if riding one.
        let mut riding_dx = 0.0f32;
        let mut riding_dy = 0.0f32;
        for mp in &mut self.platforms {
            mp.prev_x = mp.x;
            mp.prev_y = mp.y;
            if mp.waypoints.len() >= 2 {
                if mp.wait > 0.0 {
                    mp.wait -= DT;
                } else {
                    let a = mp.waypoints[mp.seg];
                    let next_seg = if mp.forward { mp.seg + 1 } else { mp.seg - 1 };
                    let b = mp.waypoints[next_seg];
                    let dist = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
                    mp.t += (mp.speed * DT) / dist;
                    if mp.t >= 1.0 {
                        mp.x = b.0;
                        mp.y = b.1;
                        mp.seg = next_seg;
                        mp.t = 0.0;
                        if mp.seg == mp.waypoints.len() - 1 {
                            mp.forward = false;
                            mp.wait = mp.wait_sec;
                        } else if mp.seg == 0 {
                            mp.forward = true;
                            mp.wait = mp.wait_sec;
                        }
                    } else {
                        mp.x = a.0 + (b.0 - a.0) * mp.t;
                        mp.y = a.1 + (b.1 - a.1) * mp.t;
                    }
                }
            }
            let half = mp.width_tiles as f32 * TILE_F * 0.5;
            let plat_top = mp.prev_y - 8.0;
            if self.player.on_ground
                && self.player.x + HALF_W > mp.prev_x - half
                && self.player.x - HALF_W < mp.prev_x + half
                && (self.player.y - plat_top).abs() <= 3.5
            {
                riding_dx = mp.x - mp.prev_x;
                riding_dy = mp.y - mp.prev_y;
            }
        }
        self.player.x += riding_dx;
        self.player.y += riding_dy;

        // 2. Advance PatrolBots & DashCrystal timers.
        for bot in &mut self.patrols {
            if !bot.alive || bot.waypoints.len() < 2 {
                continue;
            }
            let a = bot.waypoints[bot.seg];
            let next_seg = if bot.forward { bot.seg + 1 } else { bot.seg - 1 };
            let b = bot.waypoints[next_seg];
            let dist = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
            bot.t += (bot.speed * DT) / dist;
            if bot.t >= 1.0 {
                bot.x = b.0;
                bot.y = b.1;
                bot.seg = next_seg;
                bot.t = 0.0;
                if bot.seg == bot.waypoints.len() - 1 {
                    bot.forward = false;
                } else if bot.seg == 0 {
                    bot.forward = true;
                }
            } else {
                bot.x = a.0 + (b.0 - a.0) * bot.t;
                bot.y = a.1 + (b.1 - a.1) * bot.t;
            }
        }
        for cr in &mut self.crystals {
            if cr.cooldown > 0.0 {
                cr.cooldown = (cr.cooldown - DT).max(0.0);
            }
        }

        // 3. Player inputs: Coyote, Jump Buffer, Air-Dash.
        let move_x = (input.right as i32 - input.left as i32) as f32;
        if move_x != 0.0 {
            self.player.facing = move_x;
        }
        if self.player.on_ground {
            self.player.coyote = COYOTE_DUR;
            self.player.can_dash = true;
        } else {
            self.player.coyote = (self.player.coyote - DT).max(0.0);
        }
        if input.jump_pressed {
            self.player.jump_buf = JUMP_BUF_DUR;
        } else {
            self.player.jump_buf = (self.player.jump_buf - DT).max(0.0);
        }

        if input.dash_pressed && self.player.can_dash && self.player.dash_timer <= 0.0 {
            let mut dx = move_x;
            let mut dy = (input.down as i32 - input.up as i32) as f32;
            if dx == 0.0 && dy == 0.0 {
                dx = self.player.facing;
            }
            if dy < 0.0 {
                dy *= 0.85;
            }
            let len = dx.hypot(dy).max(1.0);
            self.player.dash_vx = (dx / len) * DASH_SPEED;
            self.player.dash_vy = (dy / len) * DASH_SPEED;
            self.player.vx = self.player.dash_vx;
            self.player.vy = self.player.dash_vy;
            self.player.dash_timer = DASH_DUR;
            self.player.dash_grace = DASH_GRACE;
            self.player.can_dash = false;
            self.player.on_ground = false;
            self.player.coyote = 0.0;
            self.player.squash_x = 1.32;
            self.player.squash_y = 0.72;
            self.shake = 0.25;
            ev.dashed = true;
            self.spawn_burst(self.player.x, self.player.y - 7.0, 0x38D399, 10, 95.0);
        }

        if self.player.dash_timer > 0.0 {
            self.player.dash_timer = (self.player.dash_timer - DT).max(0.0);
            self.player.vx = self.player.dash_vx;
            self.player.vy = self.player.dash_vy;
            if self.tick % 2 == 0 {
                self.trails.push(Trail {
                    x: self.player.x,
                    y: self.player.y,
                    facing: self.player.facing,
                    life: 0.16,
                });
            }
            if self.player.dash_timer <= 0.0 {
                self.player.vx *= 0.58;
                self.player.vy *= 0.50;
            }
        } else {
            self.player.dash_grace = (self.player.dash_grace - DT).max(0.0);
            // Horizontal acceleration & friction.
            let target_vx = move_x * MAX_RUN;
            let accel = if self.player.on_ground {
                if move_x != 0.0 { GROUND_ACCEL } else { GROUND_DECEL }
            } else if move_x != 0.0 {
                AIR_ACCEL
            } else {
                AIR_DECEL
            };
            let diff = target_vx - self.player.vx;
            let step_v = accel * DT;
            if diff.abs() <= step_v {
                self.player.vx = target_vx;
            } else {
                self.player.vx += diff.signum() * step_v;
            }

            // Jump (with coyote time + jump buffer).
            if self.player.jump_buf > 0.0 && self.player.coyote > 0.0 {
                self.player.vy = JUMP_VEL;
                self.player.on_ground = false;
                self.player.coyote = 0.0;
                self.player.jump_buf = 0.0;
                self.player.squash_x = 0.78;
                self.player.squash_y = 1.26;
                ev.jumped = true;
                self.spawn_burst(self.player.x, self.player.y, 0xE8F6EE, 5, 50.0);
            }

            // Variable jump height when button released early.
            if !input.jump_held && self.player.was_jump_held && self.player.vy < -105.0 {
                self.player.vy *= 0.54;
            }

            let grav = if self.player.vy < 0.0 { GRAVITY } else { FALL_GRAVITY };
            self.player.vy = (self.player.vy + grav * DT).min(MAX_FALL);
        }
        self.player.was_jump_held = input.jump_held;

        let dashing = self.player.dash_timer > 0.0 || self.player.dash_grace > 0.0;

        // 4. Move X & resolve tile + crumbly + closed gate collisions.
        let new_x = self.player.x + self.player.vx * DT;
        self.player.x = new_x;
        let top_row = ((self.player.y - HEIGHT + 1.0) / TILE_F).floor() as i32;
        let bot_row = ((self.player.y - 1.0) / TILE_F).floor() as i32;

        if self.player.vx > 0.0 {
            let right_col = ((self.player.x + HALF_W) / TILE_F).floor() as i32;
            let mut blocked = false;
            for r in top_row..=bot_row {
                let c = self.cell(right_col, r);
                if c == Cell::Crumbly && dashing {
                    if self.break_crumbly_column(right_col, r) {
                        self.hitstop = 0.04;
                        self.shake = 0.45;
                        ev.crumbled = true;
                    }
                } else if matches!(c, Cell::Solid | Cell::Crumbly) {
                    blocked = true;
                }
            }
            if blocked {
                self.player.x = right_col as f32 * TILE_F - HALF_W - 0.01;
                self.player.vx = 0.0;
            }
            if let Some((gx0, _, _, _)) =
                self.gate_overlaps(self.player.x - HALF_W, self.player.y - HEIGHT + 1.0, self.player.x + HALF_W, self.player.y - 1.0)
            {
                self.player.x = gx0 - HALF_W - 0.01;
                self.player.vx = 0.0;
            }
        } else if self.player.vx < 0.0 {
            let left_col = ((self.player.x - HALF_W) / TILE_F).floor() as i32;
            let mut blocked = false;
            for r in top_row..=bot_row {
                let c = self.cell(left_col, r);
                if c == Cell::Crumbly && dashing {
                    if self.break_crumbly_column(left_col, r) {
                        self.hitstop = 0.04;
                        self.shake = 0.45;
                        ev.crumbled = true;
                    }
                } else if matches!(c, Cell::Solid | Cell::Crumbly) {
                    blocked = true;
                }
            }
            if blocked {
                self.player.x = (left_col + 1) as f32 * TILE_F + HALF_W + 0.01;
                self.player.vx = 0.0;
            }
            if let Some((_, _, gx1, _)) =
                self.gate_overlaps(self.player.x - HALF_W, self.player.y - HEIGHT + 1.0, self.player.x + HALF_W, self.player.y - 1.0)
            {
                self.player.x = gx1 + HALF_W + 0.01;
                self.player.vx = 0.0;
            }
        }

        // 5. Move Y & resolve solid, one-way, moving platform, and gate collisions.
        let prev_y = self.player.y;
        let was_ground = self.player.on_ground;
        self.player.y += self.player.vy * DT;
        self.player.on_ground = false;

        let left_col = ((self.player.x - HALF_W + 0.5) / TILE_F).floor() as i32;
        let right_col = ((self.player.x + HALF_W - 0.5) / TILE_F).floor() as i32;

        if self.player.vy >= 0.0 {
            let foot_row = (self.player.y / TILE_F).floor() as i32;
            let mut landed_y: Option<f32> = None;

            for c in left_col..=right_col {
                let cell = self.cell(c, foot_row);
                let top = foot_row as f32 * TILE_F;
                if cell == Cell::Crumbly && dashing {
                    if self.break_crumbly_column(c, foot_row) {
                        self.hitstop = 0.04;
                        self.shake = 0.45;
                        ev.crumbled = true;
                    }
                } else if self.solid_at(c, foot_row) {
                    landed_y = Some(landed_y.map_or(top, |cur| cur.min(top)));
                } else if cell == Cell::OneWay && prev_y <= top + 3.0 {
                    landed_y = Some(landed_y.map_or(top, |cur| cur.min(top)));
                }
            }
            // Moving platforms (one-way top surface).
            for mp in &self.platforms {
                let half = mp.width_tiles as f32 * TILE_F * 0.5;
                let plat_top = mp.y - 8.0;
                if self.player.x + HALF_W > mp.x - half
                    && self.player.x - HALF_W < mp.x + half
                    && prev_y <= plat_top + 4.5
                    && self.player.y >= plat_top
                {
                    landed_y = Some(landed_y.map_or(plat_top, |cur| cur.min(plat_top)));
                }
            }
            // Top of closed gate.
            if let Some((_, gy0, _, _)) =
                self.gate_overlaps(self.player.x - HALF_W + 0.5, self.player.y - HEIGHT, self.player.x + HALF_W - 0.5, self.player.y)
            {
                if prev_y <= gy0 + 4.0 {
                    landed_y = Some(landed_y.map_or(gy0, |cur| cur.min(gy0)));
                }
            }

            if let Some(ly) = landed_y {
                self.player.y = ly;
                if !was_ground && self.player.vy > 110.0 {
                    self.player.squash_x = 1.24;
                    self.player.squash_y = 0.78;
                    self.spawn_burst(self.player.x, self.player.y, 0xDCE9DE, 4, 42.0);
                }
                self.player.vy = 0.0;
                self.player.on_ground = true;
            }
        } else {
            let head_row = ((self.player.y - HEIGHT) / TILE_F).floor() as i32;
            let mut hit_ceil = false;
            for c in left_col..=right_col {
                let cell = self.cell(c, head_row);
                if cell == Cell::Crumbly && dashing {
                    if self.break_crumbly_column(c, head_row) {
                        self.hitstop = 0.04;
                        self.shake = 0.45;
                        ev.crumbled = true;
                    }
                } else if self.solid_at(c, head_row) {
                    hit_ceil = true;
                }
            }
            if hit_ceil {
                self.player.y = (head_row + 1) as f32 * TILE_F + HEIGHT + 0.01;
                self.player.vy = 0.0;
            }
        }

        // 6. Entity interactions: Springs, Crystals, Badges, Switches, Checkpoints, NPCs, PatrolBots, Hazards, Goal.
        let px = self.player.x;
        let py_mid = self.player.y - HEIGHT * 0.5;

        // Springs
        for sp in &mut self.springs {
            if (px - sp.x).abs() < 13.0 && self.player.y >= sp.y - 16.0 && self.player.y <= sp.y + 4.0 && self.player.vy >= -40.0 {
                self.player.vy = SPRING_VEL * sp.power;
                self.player.on_ground = false;
                self.player.coyote = 0.0;
                self.player.can_dash = true;
                self.player.dash_timer = 0.0;
                self.player.squash_x = 0.72;
                self.player.squash_y = 1.35;
                sp.anim = 1.0;
                ev.sprung = true;
                let (sx, sy) = (sp.x, sp.y - 6.0);
                self.spawn_burst(sx, sy, 0x38D399, 10, 110.0);
                break;
            }
        }

        // DashCrystals
        for i in 0..self.crystals.len() {
            let c = self.crystals[i];
            if c.cooldown <= 0.0 && (px - c.x).hypot(py_mid - c.y) < 14.0 {
                self.crystals[i].cooldown = c.respawn_sec;
                self.player.can_dash = true;
                self.player.vy = self.player.vy.min(-80.0);
                ev.crystal = true;
                self.spawn_burst(c.x, c.y, 0xA78BFA, 12, 95.0);
            }
        }

        // Badges
        for i in 0..self.badges.len() {
            if !self.badges[i].got && (px - self.badges[i].x).hypot(py_mid - self.badges[i].y) < 15.0 {
                self.badges[i].got = true;
                ev.badge = true;
                let (bx, by) = (self.badges[i].x, self.badges[i].y);
                self.spawn_burst(bx, by, 0xF6C445, 14, 110.0);
            }
        }

        // Switches -> Gates
        let mut opened_l4 = false;
        for i in 0..self.switches.len() {
            if !self.switches[i].triggered
                && (px - self.switches[i].x).abs() < 15.0
                && (self.player.y - self.switches[i].y).abs() < 22.0
            {
                self.switches[i].triggered = true;
                ev.switch = true;
                let (sx, sy) = (self.switches[i].x, self.switches[i].y - 6.0);
                if let Some(gi) = self.switches[i].target_idx {
                    if let Some(g) = self.gates.get_mut(gi) {
                        g.open = true;
                        let (gx, gy) = (g.x, g.y - 16.0);
                        self.spawn_burst(gx, gy, 0xF6C445, 14, 100.0);
                    }
                }
                self.spawn_burst(sx, sy, 0xF6C445, 12, 95.0);
                self.shake = 0.3;
                if self.level_idx == 3 {
                    opened_l4 = true;
                }
            }
        }
        if opened_l4 {
            self.show_toast(PortraitId::KeeperCheer, "l4_gate_open", 3.2);
        }

        // Checkpoints
        for i in 0..self.checkpoints.len() {
            if !self.checkpoints[i].active
                && (px - self.checkpoints[i].x).abs() < 15.0
                && (self.player.y - self.checkpoints[i].y).abs() < 26.0
            {
                self.checkpoints[i].active = true;
                self.player.respawn = (self.checkpoints[i].x, self.checkpoints[i].y);
                ev.checkpoint = true;
                let (cx, cy) = (self.checkpoints[i].x, self.checkpoints[i].y - 16.0);
                self.spawn_burst(cx, cy, 0x4EC8F4, 14, 100.0);
            }
        }

        // NPCs (non-blocking 3.2s portrait toast!)
        for i in 0..self.npcs.len() {
            if !self.npcs[i].spoken
                && (px - self.npcs[i].x).abs() < 46.0
                && (self.player.y - self.npcs[i].y).abs() < 34.0
            {
                self.npcs[i].spoken = true;
                let portrait = match self.npcs[i].who {
                    NpcWho::Keeper => PortraitId::KeeperCalm,
                    NpcWho::Bit => PortraitId::BitEureka,
                };
                let key = self.npcs[i].line_key.clone();
                self.show_toast(portrait, &key, 3.4);
            }
        }

        // PatrolBots (stomp or hurt)
        for i in 0..self.patrols.len() {
            if !self.patrols[i].alive {
                continue;
            }
            let bx = self.patrols[i].x;
            let by = self.patrols[i].y - 8.0;
            if (px - bx).abs() < 12.0 && (py_mid - by).abs() < 12.0 {
                if self.player.vy >= 0.0 && self.player.y <= by + 4.0 {
                    self.patrols[i].alive = false;
                    self.player.vy = -255.0;
                    self.player.can_dash = true;
                    self.player.squash_x = 1.25;
                    self.player.squash_y = 0.78;
                    self.hitstop = 0.035;
                    self.shake = 0.3;
                    ev.stomped = true;
                    self.spawn_burst(bx, by, 0xF25573, 14, 120.0);
                } else {
                    self.trigger_hurt(&mut ev);
                    return ev;
                }
            }
        }

        // Hazard tiles (Spike with forgiving inner hitbox, Water, pit fall).
        if self.player.y > self.level.px_hei as f32 + 12.0 {
            self.trigger_hurt(&mut ev);
            return ev;
        }
        let hx0 = ((self.player.x - HALF_W + 2.0) / TILE_F).floor() as i32;
        let hx1 = ((self.player.x + HALF_W - 2.0) / TILE_F).floor() as i32;
        let hy0 = ((self.player.y - HEIGHT + 3.0) / TILE_F).floor() as i32;
        let hy1 = ((self.player.y - 1.0) / TILE_F).floor() as i32;
        for r in hy0..=hy1 {
            for c in hx0..=hx1 {
                let cell = self.cell(c, r);
                if cell == Cell::Water {
                    self.trigger_hurt(&mut ev);
                    return ev;
                }
                if cell == Cell::Spike {
                    let sx0 = c as f32 * TILE_F + 3.0;
                    let sx1 = (c + 1) as f32 * TILE_F - 3.0;
                    let sy0 = r as f32 * TILE_F + 6.0;
                    let sy1 = (r + 1) as f32 * TILE_F;
                    if self.player.x + HALF_W - 1.0 > sx0
                        && self.player.x - HALF_W + 1.0 < sx1
                        && self.player.y > sy0
                        && self.player.y - HEIGHT + 2.0 < sy1
                    {
                        self.trigger_hurt(&mut ev);
                        return ev;
                    }
                }
            }
        }

        // GoalFlag
        let (gx, gy) = self.level.goal;
        if (px - gx).abs() < 15.0 && (self.player.y - gy).abs() < 28.0 {
            self.cleared = true;
            let all_badges = self.badges_got() == self.badges.len();
            let par_ok = self.elapsed <= self.level.par_time_sec;
            self.stars = 1 + all_badges as u8 + par_ok as u8;
            ev.cleared = true;
            self.spawn_burst(gx, gy - 18.0, 0xF6C445, 22, 130.0);
            self.spawn_burst(gx, gy - 18.0, 0x38D399, 14, 110.0);
            if self.stars == 3 {
                self.show_toast(PortraitId::HopClear, "hop_clear_3", 4.0);
            } else {
                self.show_toast(PortraitId::HopHappy, "hop_clear", 4.0);
            }
        }

        ev
    }
}

/// Deterministic input-only autopilot for web playtests (`hrReplay`), screenshot
/// staging, and headless CI verification proving every level is 3-star beatable.
pub struct Autopilot {
    pub prev_jump: bool,
    pub prev_dash: bool,
}

impl Default for Autopilot {
    fn default() -> Self {
        Self { prev_jump: false, prev_dash: false }
    }
}

impl Autopilot {
    pub fn next_input(&mut self, sim: &Sim) -> SimInput {
        let mut inp = match sim.level_idx {
            0 => self.play_l1(sim),
            1 => self.play_l2(sim),
            2 => self.play_l3(sim),
            3 => self.play_l4(sim),
            4 => self.play_l5(sim),
            _ => self.play_l6(sim),
        };
        if inp.jump_held && !sim.player.on_ground && sim.player.vy > 15.0 {
            inp.jump_held = false;
        }
        if inp.jump_held && !self.prev_jump {
            inp.jump_pressed = true;
        }
        if inp.dash_pressed && self.prev_dash {
            inp.dash_pressed = false;
        }
        self.prev_jump = inp.jump_held;
        self.prev_dash = inp.dash_pressed;
        inp
    }

    fn go_x(&self, sim: &Sim, tx: f32) -> SimInput {
        let mut inp = SimInput::default();
        if sim.player.x < tx - 3.0 {
            inp.right = true;
        } else if sim.player.x > tx + 3.0 {
            inp.left = true;
        }
        inp
    }

    fn play_l1(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let mut inp = SimInput::default();
        inp.right = true;

        if !sim.badges[0].got {
            if g && ((px >= 80.0 && px < 100.0) || (px >= 122.0 && px < 146.0 && py > 170.0)) {
                inp.jump_held = true;
            } else if !g && px < 168.0 {
                inp.jump_held = true;
            }
        } else if !sim.badges[1].got {
            if g && px >= 180.0 && px < 196.0 {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
                if px >= 198.0 && px < 252.0 && py > 125.0 && sim.player.can_dash {
                    inp.up = true;
                    inp.dash_pressed = true;
                }
            }
        } else if !sim.badges[2].got {
            if g && ((px >= 308.0 && px < 326.0)
                || (px >= 400.0 && px < 420.0 && py <= 165.0)
                || (px >= 442.0 && px < 466.0 && py <= 132.0))
            {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
            }
        } else if g && px >= 464.0 && px < 486.0 && py > 170.0 {
            inp.jump_held = true;
        }
        inp
    }

    fn play_l2(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let mut inp = SimInput::default();
        inp.right = true;

        if !sim.badges[0].got {
            if py > 180.0 && px >= 112.0 && px < 132.0 && g {
                inp.jump_held = true;
            } else if !g && py > 140.0 && px < 168.0 {
                inp.jump_held = true;
            } else if py < 155.0 {
                inp = self.go_x(sim, 248.0);
            }
        } else if !sim.badges[1].got {
            // Walk off row 6 -> row 8 -> drop onto row 10 OneWay (400..464, y=160) for Badge 2 (424,152)
            if py > 165.0 && g && px >= 270.0 && px < 300.0 {
                inp.jump_held = true;
            }
        } else if !sim.badges[2].got {
            if px >= 548.0 {
                inp = self.go_x(sim, 568.0);
            } else if g && px >= 456.0 && px < 476.0 {
                inp.jump_held = true;
            } else if !g && px < 520.0 {
                inp.jump_held = true;
            }
        } else {
            inp = self.go_x(sim, sim.level.goal.0);
        }
        inp
    }

    fn play_l3(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let mut inp = SimInput::default();
        inp.right = true;

        if !sim.badges[0].got {
            if px >= 156.0 && px < 176.0 && sim.player.can_dash {
                inp.dash_pressed = true;
            }
        } else if !sim.badges[1].got {
            if g && px >= 244.0 && px < 260.0 {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
                if px >= 272.0 && px < 322.0 && sim.player.can_dash {
                    inp.dash_pressed = true;
                }
            }
        } else if !sim.badges[2].got {
            if !g && px >= 332.0 && px < 390.0 && sim.player.can_dash {
                inp.dash_pressed = true;
            }
            if px > 512.0 && py < 140.0 {
                inp = self.go_x(sim, 600.0);
            }
        } else if g && px >= 626.0 && px < 644.0 {
            inp.jump_held = true;
        } else if !g && px >= 630.0 && px < 660.0 {
            inp.jump_held = true;
        }
        inp
    }

    fn play_l4(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let sw_done = sim.switches.first().is_some_and(|s| s.triggered);
        let mut inp = SimInput::default();

        if !sw_done {
            if py > 140.0 {
                inp = self.go_x(sim, 88.0);
            } else {
                inp = self.go_x(sim, 168.0);
                if g && py > 100.0 {
                    inp.jump_held = true;
                }
            }
        } else if !sim.badges[0].got {
            inp.right = true;
            if g && px >= 182.0 && px < 198.0 {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
            }
        } else if !sim.badges[1].got {
            if g && py <= 132.0 {
                inp.right = true;
            } else {
                inp = self.go_x(sim, 296.0);
            }
        } else if !sim.badges[2].got {
            inp.right = true;
            if g && px >= 306.0 && px < 326.0 && py < 190.0 {
                inp.jump_held = true;
            } else if g && px >= 456.0 && px < 484.0 && py > 180.0 {
                inp.jump_held = true;
            } else if g && px >= 514.0 && px < 534.0 && py <= 180.0 && py > 148.0 {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
                if px >= 324.0 && px < 356.0 && py > 168.0 && sim.player.can_dash {
                    inp.dash_pressed = true;
                }
            }
        } else {
            inp.right = true;
        }
        inp
    }

    fn play_l5(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let mut inp = SimInput::default();

        if !sim.badges[0].got {
            inp = self.go_x(sim, if py > 160.0 { 136.0 } else { 184.0 });
        } else if !sim.badges[1].got {
            if py > 120.0 && px < 224.0 {
                inp = self.go_x(sim, 216.0);
            } else {
                inp = self.go_x(sim, 392.0);
                if g && px >= 288.0 && px < 308.0 {
                    inp.jump_held = true;
                } else if !g {
                    inp.jump_held = true;
                    if px >= 305.0 && px < 355.0 && py > 74.0 && sim.player.can_dash {
                        inp.up = true;
                        inp.right = true;
                        inp.dash_pressed = true;
                    }
                }
            }
        } else if !sim.badges[2].got {
            inp.right = true;
            if g && ((px >= 436.0 && px < 454.0) || (px >= 532.0 && px < 550.0) || (px >= 612.0 && px < 630.0)) {
                inp.jump_held = true;
            } else if !g {
                inp.jump_held = true;
            }
        } else {
            inp.right = true;
        }
        inp
    }

    fn play_l6(&mut self, sim: &Sim) -> SimInput {
        let px = sim.player.x;
        let py = sim.player.y;
        let g = sim.player.on_ground;
        let sw_done = sim.switches.first().is_some_and(|s| s.triggered);
        let mut inp = SimInput::default();

        if !sim.badges[0].got {
            inp.right = true;
            if px >= 96.0 && px < 114.0 && sim.player.can_dash {
                inp.dash_pressed = true;
            }
        } else if !sw_done || !sim.badges[1].got {
            if py > 165.0 && px < 200.0 {
                inp = self.go_x(sim, 184.0);
            } else if py < 120.0 && px >= 352.0 {
                inp = self.go_x(sim, if !sw_done { 376.0 } else { 408.0 });
            } else {
                inp.right = true;
                if g && px >= 304.0 && px < 324.0 {
                    inp.jump_held = true;
                } else if !g {
                    inp.jump_held = true;
                }
            }
        } else if !sim.badges[2].got {
            inp.right = true;
            if g && py > 220.0 && sim.patrols.iter().any(|b| b.alive && b.x > px - 12.0 && b.x - px < 52.0) {
                inp.jump_held = true;
            } else if !g && px < 590.0 {
                inp.jump_held = true;
            }
            if g && px >= 594.0 && px < 612.0 {
                inp.jump_held = true;
            } else if !g && px >= 590.0 {
                inp.jump_held = true;
                if px >= 646.0 && px < 720.0 && sim.player.can_dash && py > 168.0 {
                    inp.up = true;
                    inp.right = true;
                    inp.dash_pressed = true;
                }
            }
        } else {
            inp = self.go_x(sim, sim.level.goal.0);
        }
        inp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ldtk::World;

    #[test]
    fn all_six_levels_are_3_star_beatable_by_input_only_replay() {
        let world = World::embedded();
        let mut failures = Vec::new();
        for (idx, lvl) in world.levels.iter().enumerate() {
            let mut sim = Sim::new(lvl.clone(), idx);
            let mut bot = Autopilot::default();
            for _ in 0..(60 * 35) {
                let inp = bot.next_input(&sim);
                sim.step(inp);
                if sim.cleared {
                    break;
                }
            }
            let bflags: Vec<bool> = sim.badges.iter().map(|b| b.got).collect();
            let sflags: Vec<bool> = sim.switches.iter().map(|s| s.triggered).collect();
            println!(
                "L{} {:18} cleared={:<5} stars={} badges={:?} sw={:?} time={:5.2}s/{:4.1}s deaths={} pos=({:.0},{:.0})",
                idx + 1,
                lvl.identifier,
                sim.cleared,
                sim.stars,
                bflags,
                sflags,
                sim.elapsed,
                lvl.par_time_sec,
                sim.deaths,
                sim.player.x,
                sim.player.y
            );
            if !(sim.cleared && sim.badges_got() == 3 && sim.elapsed <= lvl.par_time_sec && sim.stars == 3) {
                failures.push(format!("L{} {}", idx + 1, lvl.identifier));
            }
        }
        assert!(failures.is_empty(), "Failed 3-star replay on: {}", failures.join(", "));
    }
}
