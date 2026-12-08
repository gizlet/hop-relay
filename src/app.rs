//! Application screen state machine, fixed-step simulation loop, audio dispatch,
//! smooth camera tracking, and desktop Debug LDtk hot-reload watcher.

use crate::input::{Button, Controls};
use crate::ldtk::World;
use crate::save::Save;
use crate::sim::{Autopilot, Sim, SimInput, DT};
use crate::sound::Sounds;
use crate::text::Lang;
use std::time::SystemTime;

pub const PAUSE_ITEMS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Stages,
    Play,
    Clear,
}

pub struct App {
    pub screen: Screen,
    pub world: World,
    pub save: Save,
    pub lang: Lang,
    pub stage_sel: usize,
    pub sim: Option<Sim>,
    pub paused: Option<usize>,
    pub autopilot: bool,
    pub bot: Autopilot,
    pub sounds: Option<Sounds>,
    pub time: f32,
    pub accum: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub shake: f32,
    pub reload_banner: f32,
    #[allow(dead_code)]
    pub ldtk_mtime: Option<SystemTime>,
    #[allow(dead_code)]
    pub ldtk_check_t: f32,
}

impl App {
    pub fn new(save: Save, sounds: Option<Sounds>) -> Self {
        let lang = Lang::detect(&save.lang);
        let world = load_initial_world();
        let ldtk_mtime = std::fs::metadata("assets/world.ldtk").and_then(|m| m.modified()).ok();
        Self {
            screen: Screen::Title,
            world,
            save,
            lang,
            stage_sel: 0,
            sim: None,
            paused: None,
            autopilot: false,
            bot: Autopilot::default(),
            sounds,
            time: 0.0,
            accum: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            shake: 0.0,
            reload_banner: 0.0,
            ldtk_mtime,
            ldtk_check_t: 0.0,
        }
    }

    pub fn play_click(&self) {
        if let Some(s) = &self.sounds {
            s.play(s.click);
        }
    }

    pub fn toggle_lang(&mut self) {
        self.lang = self.lang.toggle();
        self.save.lang = self.lang.code().to_string();
        self.save.store();
        self.play_click();
    }

    pub fn start_stage(&mut self, idx: usize) {
        let idx = idx.min(self.world.levels.len().saturating_sub(1));
        self.stage_sel = idx;
        let sim = Sim::new(self.world.levels[idx].clone(), idx);
        let (cx, cy) = desired_camera(&sim);
        self.cam_x = cx;
        self.cam_y = cy;
        self.sim = Some(sim);
        self.bot = Autopilot::default();
        self.paused = None;
        self.accum = 0.0;
        self.screen = Screen::Play;
    }

    #[allow(dead_code)]
    pub fn hot_reload_world(&mut self) -> bool {
        let Ok(text) = std::fs::read_to_string("assets/world.ldtk") else {
            return false;
        };
        let Ok(next) = World::from_json(&text) else {
            return false;
        };
        if next.validate().is_err() {
            return false;
        }
        self.world = next;
        self.reload_banner = 2.6;
        if self.screen == Screen::Play || self.screen == Screen::Clear {
            let idx = self.stage_sel.min(self.world.levels.len().saturating_sub(1));
            self.start_stage(idx);
        }
        true
    }

    pub fn update(&mut self, dt: f32, controls: &Controls) {
        self.time += dt;
        self.reload_banner = (self.reload_banner - dt).max(0.0);

        // Desktop live hot-reload watcher for assets/world.ldtk (every 0.5s).
        #[cfg(all(not(target_os = "emscripten"), not(feature = "gizlet-os")))]
        {
            self.ldtk_check_t += dt;
            if self.ldtk_check_t >= 0.5 {
                self.ldtk_check_t = 0.0;
                if let Ok(mt) = std::fs::metadata("assets/world.ldtk").and_then(|m| m.modified()) {
                    if self.ldtk_mtime.is_some_and(|prev| prev != mt) {
                        self.ldtk_mtime = Some(mt);
                        let _ = self.hot_reload_world();
                    }
                }
            }
        }

        match self.screen {
            Screen::Title => {
                if controls.pressed(Button::Select) {
                    self.toggle_lang();
                } else if controls.pressed(Button::A) || controls.pressed(Button::Start) {
                    self.play_click();
                    self.screen = Screen::Stages;
                }
            }
            Screen::Stages => {
                let n = self.world.levels.len().min(6);
                if controls.nav(Button::Right) {
                    self.stage_sel = (self.stage_sel + 1) % n;
                    self.play_click();
                } else if controls.nav(Button::Left) {
                    self.stage_sel = (self.stage_sel + n - 1) % n;
                    self.play_click();
                } else if controls.nav(Button::Down) {
                    self.stage_sel = (self.stage_sel + 3) % n;
                    self.play_click();
                } else if controls.nav(Button::Up) {
                    self.stage_sel = (self.stage_sel + n - 3) % n;
                    self.play_click();
                } else if controls.pressed(Button::Select) {
                    self.toggle_lang();
                } else if controls.pressed(Button::B) {
                    self.play_click();
                    self.screen = Screen::Title;
                } else if controls.pressed(Button::A) || controls.pressed(Button::Start) {
                    if self.save.unlocked(self.stage_sel) {
                        self.play_click();
                        self.start_stage(self.stage_sel);
                    }
                }
            }
            Screen::Play => {
                if let Some(sel) = self.paused {
                    if controls.nav(Button::Down) {
                        self.paused = Some((sel + 1) % PAUSE_ITEMS);
                        self.play_click();
                    } else if controls.nav(Button::Up) {
                        self.paused = Some((sel + PAUSE_ITEMS - 1) % PAUSE_ITEMS);
                        self.play_click();
                    } else if controls.pressed(Button::B) || controls.pressed(Button::Start) {
                        self.paused = None;
                        self.play_click();
                    } else if controls.pressed(Button::A) {
                        self.play_click();
                        match sel {
                            0 => self.paused = None,
                            1 => {
                                if let Some(s) = &mut self.sim {
                                    s.retry_checkpoint();
                                }
                                self.paused = None;
                            }
                            2 => self.start_stage(self.stage_sel),
                            3 => self.toggle_lang(),
                            _ => {
                                self.paused = None;
                                self.screen = Screen::Stages;
                            }
                        }
                    }
                    return;
                }

                if controls.pressed(Button::Start) || controls.pressed(Button::Select) {
                    self.paused = Some(0);
                    self.play_click();
                    return;
                }
                if controls.pressed(Button::X) {
                    if let Some(s) = &mut self.sim {
                        s.retry_checkpoint();
                    }
                    self.play_click();
                    return;
                }

                // Fixed 60Hz simulation accumulator.
                let mut jump_pressed = controls.pressed(Button::A);
                let mut dash_pressed = controls.pressed(Button::B);
                self.accum = (self.accum + dt).min(0.08);
                while self.accum >= DT {
                    self.accum -= DT;
                    let Some(sim) = &mut self.sim else { break };
                    let inp = if self.autopilot {
                        self.bot.next_input(sim)
                    } else {
                        let i = SimInput {
                            left: controls.down(Button::Left),
                            right: controls.down(Button::Right),
                            up: controls.down(Button::Up),
                            down: controls.down(Button::Down),
                            jump_held: controls.down(Button::A),
                            jump_pressed,
                            dash_pressed,
                        };
                        jump_pressed = false;
                        dash_pressed = false;
                        i
                    };
                    let ev = sim.step(inp);
                    if let Some(snd) = &self.sounds {
                        if ev.jumped { snd.play(snd.jump); }
                        if ev.dashed { snd.play(snd.dash); }
                        if ev.sprung { snd.play(snd.spring); }
                        if ev.crystal { snd.play(snd.crystal); }
                        if ev.badge { snd.play(snd.badge); }
                        if ev.switch { snd.play(snd.switch); }
                        if ev.crumbled { snd.play(snd.crumble); }
                        if ev.stomped { snd.play(snd.stomp); }
                        if ev.checkpoint { snd.play(snd.checkpoint); }
                        if ev.hurt { snd.play(snd.hurt); }
                        if ev.cleared { snd.play(snd.clear); }
                    }
                    let (tx, ty) = desired_camera(sim);
                    self.cam_x += (tx - self.cam_x) * 0.16;
                    self.cam_y += (ty - self.cam_y) * 0.16;
                    self.shake = sim.shake;

                    if ev.cleared {
                        let idx = sim.level_idx;
                        let stars = sim.stars;
                        let elapsed = sim.elapsed;
                        self.save.record_clear(idx, stars, elapsed);
                        self.screen = Screen::Clear;
                        break;
                    }
                }
            }
            Screen::Clear => {
                if let Some(sim) = &mut self.sim {
                    sim.goal_anim += dt;
                }
                if controls.pressed(Button::A) || controls.pressed(Button::Start) {
                    self.play_click();
                    if self.stage_sel + 1 < self.world.levels.len() {
                        self.start_stage(self.stage_sel + 1);
                    } else {
                        self.screen = Screen::Stages;
                    }
                } else if controls.pressed(Button::X) {
                    self.play_click();
                    self.start_stage(self.stage_sel);
                } else if controls.pressed(Button::B) {
                    self.play_click();
                    self.screen = Screen::Stages;
                }
            }
        }
    }
}

fn desired_camera(sim: &Sim) -> (f32, f32) {
    let max_x = (sim.level.px_wid as f32 - 320.0).max(0.0);
    let max_y = (sim.level.px_hei as f32 - 240.0).max(0.0);
    let tx = (sim.player.x + sim.player.facing * 24.0 - 160.0).clamp(0.0, max_x);
    let ty = (sim.player.y - 138.0).clamp(0.0, max_y);
    (tx, ty)
}

fn load_initial_world() -> World {
    #[cfg(all(not(target_os = "emscripten"), not(feature = "gizlet-os")))]
    if let Ok(text) = std::fs::read_to_string("assets/world.ldtk") {
        if let Ok(w) = World::from_json(&text) {
            if w.validate().is_ok() {
                return w;
            }
        }
    }
    World::embedded()
}
