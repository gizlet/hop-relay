//! All rendering for Hop Relay: Title, Stage Select, 2x integer pixel-art world,
//! HUD, non-blocking portrait toasts, Stage Clear card, and Pause menu.

use crate::app::{App, Screen, PAUSE_ITEMS};
use crate::assets::Assets;
use crate::gfx::{self, fade, rgb, Align, Face};
use crate::input::{Button, Controls};
use crate::ldtk::{Biome, Cell, NpcWho, TILE, TILE_F};
use crate::sim::{PortraitId, Sim};
use crate::text::{npc_line, Lang};
use raylib_sys::{Color, Rectangle, Vector2};

const WORLD_W: f32 = 320.0;
const WORLD_H: f32 = 240.0;
const PIXEL_SCALE: f32 = 2.0; // Exact 2x on 640x480 canvas (320x240 -> 640x480)

pub fn clear_color(app: &App) -> Color {
    match app.screen {
        Screen::Title => rgb(0x132824),
        Screen::Stages => rgb(0x101F1C),
        Screen::Play | Screen::Clear => app
            .sim
            .as_ref()
            .map(|s| biome_sky(s.level.biome).0)
            .unwrap_or(rgb(0x18304A)),
    }
}

fn biome_sky(b: Biome) -> (Color, Color) {
    match b {
        Biome::Meadow => (rgb(0x28568A), rgb(0x7CC5E3)),
        Biome::Canyon => (rgb(0x4F2D54), rgb(0xD97D54)),
        Biome::Frost => (rgb(0x1E2A54), rgb(0x5E8CC2)),
        Biome::Clockwork => (rgb(0x1B2236), rgb(0x4A4E69)),
    }
}

fn biome_accent(b: Biome) -> Color {
    match b {
        Biome::Meadow => rgb(0x38D399),
        Biome::Canyon => rgb(0xF08A4B),
        Biome::Frost => rgb(0x66D2F5),
        Biome::Clockwork => rgb(0xF6C445),
    }
}

fn portrait_src(p: PortraitId) -> Rectangle {
    let (x, y) = match p {
        PortraitId::HopHappy => (0.0, 0.0),
        PortraitId::HopFocus => (128.0, 0.0),
        PortraitId::HopClear => (256.0, 0.0),
        PortraitId::HopBonk => (384.0, 0.0),
        PortraitId::KeeperCalm => (0.0, 128.0),
        PortraitId::KeeperCheer => (128.0, 128.0),
        PortraitId::BitEureka => (256.0, 128.0),
        PortraitId::BitProud => (384.0, 128.0),
    };
    Rectangle { x, y, width: 128.0, height: 128.0 }
}

fn portrait_border(p: PortraitId) -> Color {
    match p {
        PortraitId::HopHappy | PortraitId::HopFocus | PortraitId::HopClear => rgb(0x38D399),
        PortraitId::HopBonk => rgb(0xF25573),
        PortraitId::KeeperCalm | PortraitId::KeeperCheer => rgb(0xF6C445),
        PortraitId::BitEureka | PortraitId::BitProud => rgb(0x4EC8F4),
    }
}

pub fn draw(app: &App, assets: &Assets, controls: &Controls) {
    match app.screen {
        Screen::Title => draw_title(app, assets, controls),
        Screen::Stages => draw_stages(app, assets, controls),
        Screen::Play => {
            if let Some(sim) = &app.sim {
                draw_world(app, sim, assets);
                draw_hud(app, sim, assets, controls);
                if let Some(sel) = app.paused {
                    draw_pause(app, sel);
                }
            }
        }
        Screen::Clear => {
            if let Some(sim) = &app.sim {
                draw_world(app, sim, assets);
                draw_clear_card(app, sim, assets, controls);
            }
        }
    }
}

fn draw_title(app: &App, assets: &Assets, controls: &Controls) {
    let lang = app.lang;
    let t = app.time;

    // Background sky-islands artwork.
    gfx::tex(
        assets.title_bg,
        Rectangle { x: 0.0, y: 0.0, width: assets.title_bg.width as f32, height: assets.title_bg.height as f32 },
        Rectangle { x: 0.0, y: 0.0, width: gfx::W, height: gfx::H },
        rgb(0xFFFFFF),
    );
    // Soft readability vignette keeping sunlit sky islands visible behind Hop.
    gfx::grad_v(0.0, 0.0, gfx::W, gfx::H, fade(rgb(0x0B1E19), 0.14), fade(rgb(0x0B1E19), 0.44));
    gfx::rrect(16.0, 24.0, 354.0, 432.0, 22.0, fade(rgb(0x0D1E1B), 0.78));
    gfx::rrect_lines(16.0, 24.0, 354.0, 432.0, 22.0, 1.5, fade(rgb(0x38D399), 0.50));

    // Floating Hop hero illustration on the right.
    let bob = (t * 2.4).sin() * 7.0;
    let hw = 250.0;
    let hh = hw * (assets.hop_cutout.height as f32 / assets.hop_cutout.width.max(1) as f32);
    let hx = 376.0;
    let hy = 112.0 + bob;
    gfx::glow(hx + hw * 0.52, hy + hh * 0.48, 128.0, fade(rgb(0x38D399), 0.24));
    gfx::circle(hx + hw * 0.50, 386.0, 56.0 - bob * 0.6, fade(rgb(0x071310), 0.34));
    gfx::tex(
        assets.hop_cutout,
        Rectangle { x: 0.0, y: 0.0, width: assets.hop_cutout.width as f32, height: assets.hop_cutout.height as f32 },
        Rectangle { x: hx, y: hy, width: hw, height: hh },
        rgb(0xFFFFFF),
    );

    // Top-left badge pill.
    gfx::rrect(36.0, 46.0, 184.0, 26.0, 13.0, fade(rgb(0x1F6F54), 0.92));
    gfx::rrect_lines(36.0, 46.0, 184.0, 26.0, 13.0, 1.2, fade(rgb(0x86EFAC), 0.55));
    gfx::text("LDtk 1.5.3 · GIZLET", 128.0, 52.0, 13.0, rgb(0xE8FBF0), Align::Center);

    // Main title & localized subtitle.
    match lang {
        Lang::Zh => {
            gfx::text_shadow(Face::Fun, "弹跳信使", 36.0, 92.0, 62.0, rgb(0xFFF9E6), rgb(0x0A261C), 3.0, Align::Left);
            gfx::text("HOP RELAY", 40.0, 162.0, 20.0, rgb(0x7CECC0), Align::Left);
        }
        Lang::En => {
            gfx::text_shadow(Face::Fun, "HOP RELAY", 36.0, 98.0, 52.0, rgb(0xFFF9E6), rgb(0x0A261C), 3.0, Align::Left);
            gfx::text("弹跳信使 · PIXEL ISLANDS", 40.0, 158.0, 18.0, rgb(0x7CECC0), Align::Left);
        }
    }

    let tagline = lang.pick(
        "化身绿蛙信使，在 6 座 LDtk 像素浮岛上跳跃、空中冲刺、接通机关信号！",
        "Leap, air-dash, and wire signal gates across 6 handcrafted LDtk sky islands!",
    );
    gfx::text_wrapped(tagline, 38.0, 200.0, 308.0, 16.0, 23.0, rgb(0xD8EFE4), Align::Left);

    // Mini cast preview row (Keeper + Bit + Stars earned).
    let py = 270.0;
    gfx::rrect(36.0, py, 312.0, 58.0, 12.0, fade(rgb(0x132B24), 0.85));
    gfx::tex(assets.cast_atlas, portrait_src(PortraitId::HopHappy), Rectangle { x: 46.0, y: py + 7.0, width: 44.0, height: 44.0 }, rgb(0xFFFFFF));
    gfx::tex(assets.cast_atlas, portrait_src(PortraitId::KeeperCalm), Rectangle { x: 96.0, y: py + 7.0, width: 44.0, height: 44.0 }, rgb(0xFFFFFF));
    gfx::tex(assets.cast_atlas, portrait_src(PortraitId::BitEureka), Rectangle { x: 146.0, y: py + 7.0, width: 44.0, height: 44.0 }, rgb(0xFFFFFF));
    let total = app.save.total_stars();
    gfx::star(216.0, py + 29.0, 11.0, rgb(0xF6C445));
    gfx::text(&format!("{total} / 18"), 234.0, py + 19.0, 20.0, rgb(0xFFF6D6), Align::Left);

    // Primary CTA button with gentle pulse.
    let pulse = 0.5 + 0.5 * (t * 4.0).sin();
    let by = 348.0;
    gfx::rrect(36.0, by, 260.0, 50.0, 14.0, rgb(0x28A773));
    gfx::rrect_lines(36.0, by, 260.0, 50.0, 14.0, 2.5, fade(rgb(0xFFF6D6), 0.55 + 0.45 * pulse));
    let start_txt = format!("{}  {}", controls.label(Button::A), lang.pick("开始接力", "PLAY STAGES"));
    gfx::text(&start_txt, 166.0, by + 13.0, 22.0, rgb(0xFFFFFF), Align::Center);

    // Bottom hint row (Select language).
    let lang_hint = format!(
        "{} {}   ·   B {}",
        controls.label(Button::Select),
        lang.pick("切换 English", "Switch 中文"),
        lang.pick("冲刺 / 返回", "Dash / Back")
    );
    gfx::text(&lang_hint, 38.0, 416.0, 14.0, rgb(0xA6D5C0), Align::Left);
}

fn draw_stages(app: &App, assets: &Assets, controls: &Controls) {
    let lang = app.lang;
    gfx::grad_v(0.0, 0.0, gfx::W, gfx::H, rgb(0x10221E), rgb(0x18332B));

    // Top bar.
    gfx::text_shadow(
        Face::Fun,
        lang.pick("选择浮岛关卡", "SELECT ISLAND"),
        28.0,
        22.0,
        34.0,
        rgb(0xFFF9E6),
        rgb(0x081613),
        2.0,
        Align::Left,
    );
    // Total star pill.
    gfx::rrect(488.0, 22.0, 124.0, 34.0, 17.0, rgb(0x1D3D33));
    gfx::rrect_lines(488.0, 22.0, 124.0, 34.0, 17.0, 1.5, fade(rgb(0xF6C445), 0.55));
    gfx::star(512.0, 39.0, 10.0, rgb(0xF6C445));
    gfx::text(&format!("{} / 18", app.save.total_stars()), 530.0, 29.0, 18.0, rgb(0xFFF6D6), Align::Left);

    // 2x3 grid of stage cards.
    let card_w = 186.0;
    let card_h = 152.0;
    let gap_x = 14.0;
    let gap_y = 16.0;
    let start_x = 26.0;
    let start_y = 76.0;

    for (idx, lvl) in app.world.levels.iter().enumerate().take(6) {
        let col = idx % 3;
        let row = idx / 3;
        let x = start_x + col as f32 * (card_w + gap_x);
        let y = start_y + row as f32 * (card_h + gap_y);
        let selected = app.stage_sel == idx;
        let unlocked = app.save.unlocked(idx);
        let accent = biome_accent(lvl.biome);

        let bg = if selected {
            rgb(0x1F4639)
        } else if unlocked {
            rgb(0x162E28)
        } else {
            rgb(0x121D1B)
        };
        gfx::rrect(x, y, card_w, card_h, 14.0, bg);
        gfx::rrect(x, y, card_w, 8.0, 4.0, if unlocked { accent } else { rgb(0x3B4B47) });
        if selected {
            gfx::rrect_lines(x - 2.0, y - 2.0, card_w + 4.0, card_h + 4.0, 16.0, 3.0, rgb(0x7CECC0));
        } else {
            gfx::rrect_lines(x, y, card_w, card_h, 14.0, 1.2, fade(rgb(0xFFFFFF), 0.12));
        }

        // Stage index pill.
        let code = format!("1-{}", idx + 1);
        gfx::rrect(x + 12.0, y + 18.0, 44.0, 22.0, 8.0, fade(accent, if unlocked { 0.28 } else { 0.12 }));
        gfx::text(&code, x + 34.0, y + 21.0, 14.0, if unlocked { accent } else { rgb(0x70857F) }, Align::Center);

        if selected {
            gfx::tex(
                assets.cast_atlas,
                portrait_src(PortraitId::HopHappy),
                Rectangle { x: x + card_w - 46.0, y: y + 14.0, width: 36.0, height: 36.0 },
                rgb(0xFFFFFF),
            );
        }

        let title = match lang {
            Lang::Zh => &lvl.title_zh,
            Lang::En => &lvl.title_en,
        };
        gfx::text(
            title,
            x + 12.0,
            y + 50.0,
            19.0,
            if unlocked { rgb(0xFFFFFF) } else { rgb(0x6D807A) },
            Align::Left,
        );

        // Stars row.
        let earned = app.save.stars[idx];
        for s in 0..3 {
            let sx = x + 28.0 + s as f32 * 30.0;
            let sy = y + 96.0;
            let col = if (s as u8) < earned { rgb(0xF6C445) } else { rgb(0x2E4740) };
            gfx::star(sx, sy, 11.0, col);
        }

        // Best / Par time footer.
        if unlocked {
            let best_ms = app.save.best_ms[idx];
            let foot = if best_ms > 0 {
                format!(
                    "{} {:.1}s / {:.0}s",
                    lang.pick("最佳", "BEST"),
                    best_ms as f32 / 1000.0,
                    lvl.par_time_sec
                )
            } else {
                format!("{} {:.0}s", lang.pick("标准时间", "PAR TIME"), lvl.par_time_sec)
            };
            gfx::text(&foot, x + 12.0, y + 122.0, 13.0, rgb(0xA6D5C0), Align::Left);
        } else {
            gfx::text(lang.pick("通关上一关解锁", "Clear previous"), x + 12.0, y + 122.0, 13.0, rgb(0x6B7F79), Align::Left);
        }
    }

    // Footer legend.
    gfx::rrect(26.0, 424.0, 588.0, 36.0, 10.0, fade(rgb(0x0B1613), 0.72));
    let hint = format!(
        "{} {}   ·   {} {}   ·   {} {}",
        controls.label(Button::A),
        lang.pick("出发", "Start"),
        controls.label(Button::B),
        lang.pick("返回标题", "Title"),
        controls.label(Button::Select),
        lang.pick("中/EN", "ZH/EN"),
    );
    gfx::text(&hint, 320.0, 434.0, 15.0, rgb(0xCDECE0), Align::Center);
}

fn draw_world(app: &App, sim: &Sim, assets: &Assets) {
    let lvl = &sim.level;
    let cam_x = app.cam_x.round();
    let cam_y = app.cam_y.round();

    // 1. Sky gradient + single-quad repeating parallax background.
    let (top, bot) = biome_sky(lvl.biome);
    gfx::grad_v(0.0, 0.0, gfx::W, gfx::H, top, bot);
    let bg_tex = match lvl.biome {
        Biome::Meadow => assets.bg_green,
        Biome::Canyon => assets.bg_brown,
        Biome::Frost => assets.bg_blue,
        Biome::Clockwork => assets.bg_purple,
    };
    gfx::tex(
        bg_tex,
        Rectangle { x: cam_x * 0.25, y: cam_y * 0.15, width: WORLD_W, height: WORLD_H },
        Rectangle { x: 0.0, y: 0.0, width: gfx::W, height: gfx::H },
        fade(rgb(0xFFFFFF), 0.28),
    );

    let sx = |wx: f32| (wx - cam_x) * PIXEL_SCALE;
    let sy = |wy: f32| (wy - cam_y) * PIXEL_SCALE;
    let t = app.time;

    // 2. Column-culled water & LDtk autoLayerTiles (single terrain atlas!).
    let c0 = ((cam_x / TILE_F).floor() as i32 - 1).max(0) as usize;
    let c1 = (((cam_x + WORLD_W) / TILE_F).ceil() as i32 + 1).clamp(0, lvl.c_wid.saturating_sub(1) as i32) as usize;

    // Water strip & spikes first.
    for col in c0..=c1 {
        for row in 0..lvl.c_hei {
            match sim.grid[row * lvl.c_wid + col] {
                Cell::Water => {
                    let x = sx(col as f32 * TILE_F);
                    let y = sy(row as f32 * TILE_F);
                    gfx::rect(x, y + 4.0, TILE_F * PIXEL_SCALE, TILE_F * PIXEL_SCALE - 4.0, fade(rgb(0x2896D8), 0.78));
                    let wave = ((t * 4.0 + col as f32 * 0.8).sin() * 2.0).round();
                    gfx::rect(x, y + 3.0 + wave, TILE_F * PIXEL_SCALE, 3.0, fade(rgb(0xB8F1FF), 0.85));
                }
                Cell::Spike => {
                    gfx::tex(
                        assets.spike,
                        Rectangle { x: 0.0, y: 0.0, width: 16.0, height: 16.0 },
                        Rectangle { x: sx(col as f32 * TILE_F), y: sy(row as f32 * TILE_F), width: 32.0, height: 32.0 },
                        rgb(0xFFFFFF),
                    );
                }
                _ => {}
            }
        }
    }

    // Switch -> Gate signal wires (visualizing LDtk EntityRef!).
    for sw in &sim.switches {
        if let Some(gi) = sw.target_idx {
            if let Some(g) = sim.gates.get(gi) {
                let (x1, y1) = (sx(sw.x), sy(sw.y - 6.0));
                let (x2, y2) = (sx(g.x), sy(g.y - g.height_tiles as f32 * TILE_F * 0.5));
                let wire_col = if sw.triggered { rgb(0x38D399) } else { rgb(0xF6C445) };
                let mid_y = y1.min(y2) - 18.0;
                draw_dashed_wire(x1, y1, x1, mid_y, wire_col, t, sw.triggered);
                draw_dashed_wire(x1, mid_y, x2, mid_y, wire_col, t, sw.triggered);
                draw_dashed_wire(x2, mid_y, x2, y2, wire_col, t, sw.triggered);
            }
        }
    }

    // LDtk Auto-Layer tiles from terrain.png.
    for col in c0..=c1 {
        for tile in &lvl.tile_cols[col] {
            if tile.is_crumbly && sim.broken_crumbly.contains(&(tile.x / TILE, tile.y / TILE)) {
                continue;
            }
            let src_w = if tile.flip & 1 != 0 { -16.0 } else { 16.0 };
            let src_h = if tile.flip & 2 != 0 { -16.0 } else { 16.0 };
            gfx::tex(
                assets.terrain,
                Rectangle { x: tile.src_x as f32, y: tile.src_y as f32, width: src_w, height: src_h },
                Rectangle { x: sx(tile.x as f32), y: sy(tile.y as f32), width: 32.0, height: 32.0 },
                if tile.is_crumbly { rgb(0xE8D4FF) } else { rgb(0xFFFFFF) },
            );
            if tile.is_crumbly {
                // Subtle dash-crack icon hint on crumbly blocks.
                gfx::rrect_lines(sx(tile.x as f32) + 2.0, sy(tile.y as f32) + 2.0, 28.0, 28.0, 4.0, 1.5, fade(rgb(0xA78BFA), 0.72));
            }
        }
    }

    // 3. Checkpoints & Goal Flag.
    for cp in &sim.checkpoints {
        let (tex, frames) = if cp.active { (assets.checkpoint_idle, 10) } else { (assets.checkpoint_no, 1) };
        let frame = ((t * 14.0) as i32 % frames) as f32;
        if cp.active {
            gfx::glow(sx(cp.x), sy(cp.y - 22.0), 34.0, fade(rgb(0x4EC8F4), 0.35));
        }
        gfx::tex(
            tex,
            Rectangle { x: frame * 64.0, y: 0.0, width: 64.0, height: 64.0 },
            Rectangle { x: sx(cp.x - 16.0), y: sy(cp.y - 32.0), width: 64.0, height: 64.0 },
            rgb(0xFFFFFF),
        );
    }

    // GoalFlag
    let (gx, gy) = lvl.goal;
    gfx::glow(sx(gx), sy(gy - 18.0), 46.0, fade(rgb(0xF6C445), 0.35 + 0.12 * (t * 4.0).sin()));
    let (gtex, gframes) = if sim.cleared { (assets.goal_pressed, 8) } else { (assets.goal_idle, 1) };
    let gf = ((t * 12.0) as i32 % gframes) as f32;
    gfx::tex(
        gtex,
        Rectangle { x: gf * 64.0, y: 0.0, width: 64.0, height: 64.0 },
        Rectangle { x: sx(gx - 18.0), y: sy(gy - 36.0), width: 72.0, height: 72.0 },
        rgb(0xFFFFFF),
    );

    // 4. Gates & Switches.
    for g in &sim.gates {
        let full_h = g.height_tiles as f32 * TILE_F * PIXEL_SCALE;
        let vis_h = full_h * (1.0 - g.open_anim * 0.88);
        let x = sx(g.x - 8.0);
        let top_y = sy(g.y - g.height_tiles as f32 * TILE_F);
        gfx::rrect(x + 2.0, top_y, 28.0, vis_h, 4.0, if g.open { rgb(0x2CA577) } else { rgb(0xC93855) });
        gfx::rrect_lines(x + 2.0, top_y, 28.0, vis_h, 4.0, 2.0, rgb(0xFFF3C4));
        if !g.open {
            let bars = (vis_h / 14.0) as i32;
            for b in 0..bars {
                gfx::rect(x + 6.0, top_y + 6.0 + b as f32 * 14.0, 20.0, 4.0, fade(rgb(0xFFF3C4), 0.65));
            }
        }
    }
    for sw in &sim.switches {
        let x = sx(sw.x - 10.0);
        let y = sy(sw.y - 7.0);
        let pad_h = if sw.triggered { 5.0 } else { 10.0 };
        gfx::rrect(x, y + (14.0 - pad_h), 40.0, pad_h, 4.0, if sw.triggered { rgb(0x38D399) } else { rgb(0xF6C445) });
        gfx::rrect(x - 3.0, y + 10.0, 46.0, 6.0, 3.0, rgb(0x2D3748));
        gfx::glow(sx(sw.x), y + 4.0, 20.0, fade(if sw.triggered { rgb(0x38D399) } else { rgb(0xF6C445) }, 0.35));
    }

    // 5. MovingPlatforms & rail guide.
    for mp in &sim.platforms {
        if mp.waypoints.len() >= 2 {
            let a = mp.waypoints[0];
            let b = mp.waypoints[mp.waypoints.len() - 1];
            gfx::line(sx(a.0), sy(a.1 - 4.0), sx(b.0), sy(b.1 - 4.0), 2.5, fade(rgb(0xFFFFFF), 0.25));
            gfx::circle(sx(a.0), sy(a.1 - 4.0), 4.0, fade(rgb(0xFFFFFF), 0.35));
            gfx::circle(sx(b.0), sy(b.1 - 4.0), 4.0, fade(rgb(0xFFFFFF), 0.35));
        }
        let frame = ((t * 14.0) as i32 % 8) as f32;
        let full_w = mp.width_tiles as f32 * TILE_F * PIXEL_SCALE;
        let x0 = sx(mp.x - mp.width_tiles as f32 * TILE_F * 0.5);
        let y0 = sy(mp.y - 8.0);
        gfx::tex(
            assets.platform_on,
            Rectangle { x: frame * 32.0, y: 0.0, width: 32.0, height: 8.0 },
            Rectangle { x: x0, y: y0, width: full_w, height: 16.0 },
            rgb(0xFFFFFF),
        );
    }

    // 6. Springs, DashCrystals, Badges.
    for sp in &sim.springs {
        let (tex, frame) = if sp.anim > 0.0 {
            (assets.trampoline_jump, (((1.0 - sp.anim) * 8.0) as i32).clamp(0, 7) as f32)
        } else {
            (assets.trampoline_idle, 0.0)
        };
        gfx::tex(
            tex,
            Rectangle { x: frame * 28.0, y: 0.0, width: 28.0, height: 28.0 },
            Rectangle { x: sx(sp.x - 14.0), y: sy(sp.y - 24.0), width: 56.0, height: 48.0 },
            rgb(0xFFFFFF),
        );
    }

    for cr in &sim.crystals {
        let bob = (t * 4.5 + cr.x * 0.05).sin() * 3.0;
        let cx = sx(cr.x);
        let cy = sy(cr.y) + bob;
        if cr.cooldown <= 0.0 {
            gfx::glow(cx, cy, 26.0, fade(rgb(0xA78BFA), 0.45));
            gfx::rrect(cx - 8.0, cy - 11.0, 16.0, 22.0, 6.0, rgb(0xA78BFA));
            gfx::rrect(cx - 4.0, cy - 7.0, 8.0, 14.0, 4.0, rgb(0xF3E8FF));
        } else {
            gfx::rrect_lines(cx - 8.0, cy - 11.0, 16.0, 22.0, 6.0, 2.0, fade(rgb(0xA78BFA), 0.45));
        }
    }

    for b in &sim.badges {
        if b.got {
            continue;
        }
        let bob = (t * 4.0 + b.slot as f32 * 1.6).sin() * 4.0;
        let bx = sx(b.x);
        let by = sy(b.y) + bob;
        gfx::glow(bx, by, 26.0, fade(rgb(0xF6C445), 0.42));
        let btex = match b.slot {
            1 => assets.apple,
            2 => assets.strawberry,
            _ => assets.kiwi,
        };
        let frame = ((t * 16.0) as i32 % 17) as f32;
        gfx::tex(
            btex,
            Rectangle { x: frame * 32.0, y: 0.0, width: 32.0, height: 32.0 },
            Rectangle { x: bx - 22.0, y: by - 22.0, width: 44.0, height: 44.0 },
            rgb(0xFFFFFF),
        );
    }

    // 7. NPCs.
    for npc in &sim.npcs {
        let ntex = match npc.who {
            NpcWho::Keeper => assets.keeper_idle,
            NpcWho::Bit => assets.bit_idle,
        };
        let frame = ((t * 12.0) as i32 % 11) as f32;
        let nx = sx(npc.x);
        let ny = sy(npc.y);
        let face = if sim.player.x < npc.x { -32.0 } else { 32.0 };
        gfx::tex(
            ntex,
            Rectangle { x: frame * 32.0, y: 0.0, width: face, height: 32.0 },
            Rectangle { x: nx - 22.0, y: ny - 44.0, width: 44.0, height: 44.0 },
            rgb(0xFFFFFF),
        );
        if !npc.spoken {
            let by = ny - 54.0 + (t * 5.0).sin() * 3.0;
            gfx::rrect(nx - 12.0, by - 12.0, 24.0, 18.0, 6.0, rgb(0xFFF9E6));
            gfx::text("!", nx, by - 11.0, 14.0, rgb(0x1F6F54), Align::Center);
        }
    }

    // 8. PatrolBots (Saw).
    for bot in &sim.patrols {
        if !bot.alive {
            continue;
        }
        let frame = ((t * 20.0) as i32 % 8) as f32;
        let bx = sx(bot.x);
        let by = sy(bot.y - 8.0);
        gfx::glow(bx, by, 24.0, fade(rgb(0xF25573), 0.32));
        gfx::tex(
            assets.saw_on,
            Rectangle { x: frame * 38.0, y: 0.0, width: 38.0, height: 38.0 },
            Rectangle { x: bx - 22.0, y: by - 22.0, width: 44.0, height: 44.0 },
            rgb(0xFFFFFF),
        );
    }

    // 9. Dash Afterimages.
    for tr in &sim.trails {
        let a = (tr.life / 0.16).clamp(0.0, 1.0) * 0.55;
        let sw = if tr.facing < 0.0 { -32.0 } else { 32.0 };
        gfx::tex(
            assets.frog_double,
            Rectangle { x: 0.0, y: 0.0, width: sw, height: 32.0 },
            Rectangle { x: sx(tr.x) - 22.0, y: sy(tr.y) - 44.0, width: 44.0, height: 44.0 },
            fade(rgb(0x38D399), a),
        );
    }

    // 10. Player (Hop the Ninja Frog).
    let p = &sim.player;
    let (ptex, pframes) = if p.respawn_timer > 0.0 {
        (assets.frog_hit, 7)
    } else if p.dash_timer > 0.0 {
        (assets.frog_double, 6)
    } else if !p.on_ground && p.vy < 0.0 {
        (assets.frog_jump, 1)
    } else if !p.on_ground {
        (assets.frog_fall, 1)
    } else if p.vx.abs() > 12.0 {
        (assets.frog_run, 12)
    } else {
        (assets.frog_idle, 11)
    };
    let pf = ((p.anim_t * 16.0) as i32 % pframes) as f32;
    let dw = 44.0 * p.squash_x;
    let dh = 44.0 * p.squash_y;
    let px = sx(p.x);
    let py = sy(p.y);
    if !p.on_ground && p.can_dash {
        gfx::glow(px - p.facing * 14.0, py - 24.0, 14.0, fade(rgb(0x38D399), 0.55));
    }
    gfx::tex(
        ptex,
        Rectangle { x: pf * 32.0, y: 0.0, width: if p.facing < 0.0 { -32.0 } else { 32.0 }, height: 32.0 },
        Rectangle { x: px - dw * 0.5, y: py - dh, width: dw, height: dh },
        rgb(0xFFFFFF),
    );

    // 11. Particles.
    for pt in &sim.particles {
        let a = (pt.life / pt.max_life).clamp(0.0, 1.0);
        let sz = pt.size * PIXEL_SCALE * a.max(0.35);
        gfx::rect(sx(pt.x) - sz * 0.5, sy(pt.y) - sz * 0.5, sz, sz, fade(rgb(pt.color), a));
    }
}

fn draw_dashed_wire(x1: f32, y1: f32, x2: f32, y2: f32, col: Color, t: f32, lit: bool) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx.hypot(dy);
    if len < 2.0 {
        return;
    }
    let step = 14.0;
    let count = (len / step).ceil() as i32;
    let offset = ((t * if lit { 36.0 } else { 14.0 }) % step) / len;
    for i in 0..count {
        let u0 = (i as f32 * step / len + offset).min(1.0);
        let u1 = (u0 + 0.52 * step / len).min(1.0);
        if u1 > u0 {
            gfx::line(
                x1 + dx * u0,
                y1 + dy * u0,
                x1 + dx * u1,
                y1 + dy * u1,
                if lit { 3.2 } else { 2.2 },
                fade(col, if lit { 0.92 } else { 0.65 }),
            );
        }
    }
}

fn draw_hud(app: &App, sim: &Sim, assets: &Assets, controls: &Controls) {
    let lang = app.lang;

    // Top-left: Stage name + 3 badge icons.
    gfx::rrect(12.0, 10.0, 248.0, 36.0, 12.0, fade(rgb(0x0D1B18), 0.84));
    gfx::rrect_lines(12.0, 10.0, 248.0, 36.0, 12.0, 1.2, fade(rgb(0x7CECC0), 0.35));
    let stage_lbl = format!(
        "1-{} {}",
        sim.level_idx + 1,
        match lang {
            Lang::Zh => &sim.level.title_zh,
            Lang::En => &sim.level.title_en,
        }
    );
    gfx::text(&stage_lbl, 22.0, 19.0, 15.0, rgb(0xFFFFFF), Align::Left);
    for (i, b) in sim.badges.iter().enumerate() {
        let bx = 180.0 + i as f32 * 24.0;
        let by = 28.0;
        gfx::circle(bx, by, 9.0, if b.got { rgb(0xF6C445) } else { rgb(0x213A33) });
        if b.got {
            gfx::star(bx, by, 6.5, rgb(0xFFFDF0));
        }
    }

    // Top-center: Timer vs Par.
    gfx::rrect(274.0, 10.0, 136.0, 36.0, 12.0, fade(rgb(0x0D1B18), 0.84));
    let under_par = sim.elapsed <= sim.level.par_time_sec;
    let time_col = if under_par { rgb(0x7CECC0) } else { rgb(0xF6C445) };
    let mins = (sim.elapsed / 60.0).floor() as u32;
    let secs = sim.elapsed % 60.0;
    gfx::text_in(Face::Seg, &format!("{mins:02}:{secs:04.1}"), 342.0, 17.0, 18.0, time_col, Align::Center);

    // Top-right: Dash readiness + quick controls.
    gfx::rrect(424.0, 10.0, 204.0, 36.0, 12.0, fade(rgb(0x0D1B18), 0.84));
    let dash_col = if sim.player.can_dash { rgb(0x38D399) } else { rgb(0x475E57) };
    gfx::circle(442.0, 28.0, 7.0, dash_col);
    let dash_txt = format!(
        "{} {} · {} {}",
        controls.label(Button::B),
        lang.pick("冲刺", "Dash"),
        controls.label(Button::X),
        lang.pick("重开", "Retry"),
    );
    gfx::text(&dash_txt, 456.0, 20.0, 13.0, rgb(0xD8EFE4), Align::Left);

    // Hot-reload confirmation banner (desktop debug editing in LDtk!).
    if app.reload_banner > 0.0 {
        let a = app.reload_banner.min(1.0);
        gfx::rrect(170.0, 54.0, 300.0, 28.0, 14.0, fade(rgb(0x1F6F54), 0.92 * a));
        gfx::text(
            lang.pick("已热重载 assets/world.ldtk！", "Hot-reloaded assets/world.ldtk!"),
            320.0,
            60.0,
            14.0,
            fade(rgb(0xFFFFFF), a),
            Align::Center,
        );
    }

    // Non-blocking Character Portrait Toast in open top sky (never obscures ground/spikes!).
    if let Some(toast) = &sim.toast {
        let enter = ((toast.duration - toast.timer) / 0.22).clamp(0.0, 1.0);
        let exit = (toast.timer / 0.28).clamp(0.0, 1.0);
        let vis = enter.min(exit);
        let slide = -(1.0 - vis) * 26.0;
        let tw = 528.0;
        let th = 78.0;
        let tx = (gfx::W - tw) * 0.5;
        let ty = 54.0 + slide;
        let border = portrait_border(toast.portrait);

        gfx::rrect(tx, ty, tw, th, 15.0, fade(rgb(0x0C1A17), 0.90 * vis));
        gfx::rrect_lines(tx, ty, tw, th, 15.0, 2.0, fade(border, 0.92 * vis));

        // Portrait frame (1 single quad from cast-atlas.png = 4 vertices!).
        gfx::rrect(tx + 8.0, ty + 6.0, 66.0, 66.0, 11.0, fade(rgb(0x17332A), vis));
        gfx::tex(
            assets.cast_atlas,
            portrait_src(toast.portrait),
            Rectangle { x: tx + 10.0, y: ty + 8.0, width: 62.0, height: 62.0 },
            fade(rgb(0xFFFFFF), vis),
        );

        let (speaker, body) = npc_line(&toast.line_key, lang);
        gfx::rrect(tx + 86.0, ty + 8.0, 76.0, 20.0, 8.0, fade(border, 0.25 * vis));
        gfx::text(speaker, tx + 124.0, ty + 10.0, 13.0, fade(border, vis), Align::Center);
        gfx::text_wrapped(body, tx + 86.0, ty + 32.0, tw - 98.0, 15.0, 20.0, fade(rgb(0xF0FAF4), vis), Align::Left);
    }
}

fn draw_clear_card(app: &App, sim: &Sim, assets: &Assets, controls: &Controls) {
    let lang = app.lang;
    gfx::rect(0.0, 0.0, gfx::W, gfx::H, fade(rgb(0x071310), 0.72));

    let cw = 488.0;
    let ch = 318.0;
    let cx = (gfx::W - cw) * 0.5;
    let cy = (gfx::H - ch) * 0.5;
    gfx::rrect(cx, cy, cw, ch, 20.0, rgb(0x112722));
    gfx::rrect_lines(cx, cy, cw, ch, 20.0, 2.5, rgb(0x38D399));

    // Left hero portrait panel (256x256 bust from cast-atlas bottom row!).
    let hero_src = if sim.level_idx == 5 {
        Rectangle { x: 256.0, y: 256.0, width: 256.0, height: 256.0 } // Bit proud for finale!
    } else {
        Rectangle { x: 0.0, y: 256.0, width: 256.0, height: 256.0 } // Hop hero bust!
    };
    gfx::rrect(cx + 18.0, cy + 20.0, 174.0, 212.0, 14.0, rgb(0x193A31));
    gfx::tex(
        assets.cast_atlas,
        hero_src,
        Rectangle { x: cx + 22.0, y: cy + 38.0, width: 166.0, height: 166.0 },
        rgb(0xFFFFFF),
    );
    let badge_lbl = if sim.stars == 3 {
        lang.pick("满星信号！", "FULL SIGNAL!")
    } else {
        lang.pick("信号接通！", "RELAY LIT!")
    };
    gfx::text(badge_lbl, cx + 105.0, cy + 208.0, 14.0, rgb(0x7CECC0), Align::Center);

    // Right stats column.
    let rx = cx + 210.0;
    gfx::text_shadow(
        Face::Fun,
        lang.pick("关卡完成！", "STAGE CLEAR!"),
        rx,
        cy + 22.0,
        34.0,
        rgb(0xFFF9E6),
        rgb(0x071612),
        2.0,
        Align::Left,
    );
    let stage_name = format!(
        "1-{} {}",
        sim.level_idx + 1,
        match lang {
            Lang::Zh => &sim.level.title_zh,
            Lang::En => &sim.level.title_en,
        }
    );
    gfx::text(&stage_name, rx, cy + 64.0, 16.0, rgb(0x88DEC0), Align::Left);

    // 3 big animated stars.
    for i in 0..3 {
        let lit = (i as u8) < sim.stars;
        let pop = ((sim.goal_anim - i as f32 * 0.14) / 0.2).clamp(0.0, 1.0);
        let r = if lit { 18.0 * (0.7 + 0.3 * pop) } else { 15.0 };
        let sx = rx + 26.0 + i as f32 * 52.0;
        let sy = cy + 114.0;
        if lit {
            gfx::glow(sx, sy, 28.0, fade(rgb(0xF6C445), 0.35));
        }
        gfx::star(sx, sy, r, if lit { rgb(0xF6C445) } else { rgb(0x28473F) });
    }

    // Metrics box.
    gfx::rrect(rx, cy + 148.0, 256.0, 86.0, 12.0, rgb(0x0C1C18));
    let badges_line = format!("{}  {}/{}", lang.pick("收集徽章", "Badges"), sim.badges_got(), sim.badges.len());
    let time_line = format!("{}  {:.1}s / {:.0}s", lang.pick("通关用时", "Time / Par"), sim.elapsed, sim.level.par_time_sec);
    let deaths_line = format!("{}  {}", lang.pick("失误次数", "Retries"), sim.deaths);
    gfx::text(&badges_line, rx + 14.0, cy + 158.0, 15.0, rgb(0xFFF3C4), Align::Left);
    gfx::text(&time_line, rx + 14.0, cy + 182.0, 15.0, if sim.elapsed <= sim.level.par_time_sec { rgb(0x7CECC0) } else { rgb(0xDCEEE6) }, Align::Left);
    gfx::text(&deaths_line, rx + 14.0, cy + 206.0, 15.0, rgb(0xA6D5C0), Align::Left);

    // Action bar at bottom of card.
    gfx::rrect(cx + 18.0, cy + 252.0, cw - 36.0, 48.0, 12.0, rgb(0x1B3E33));
    let next_lbl = if sim.level_idx + 1 < app.world.levels.len() {
        lang.pick("下一关", "Next")
    } else {
        lang.pick("回选关", "Stages")
    };
    let bar = format!(
        "{} {}    ·    {} {}    ·    {} {}",
        controls.label(Button::A),
        next_lbl,
        controls.label(Button::X),
        lang.pick("再刷三星", "Replay"),
        controls.label(Button::B),
        lang.pick("选关", "Stages"),
    );
    gfx::text(&bar, cx + cw * 0.5, cy + 266.0, 16.0, rgb(0xFFFFFF), Align::Center);
}

fn draw_pause(app: &App, sel: usize) {
    let lang = app.lang;
    gfx::rect(0.0, 0.0, gfx::W, gfx::H, fade(rgb(0x06100E), 0.72));
    let w = 310.0;
    let h = 286.0;
    let x = (gfx::W - w) * 0.5;
    let y = (gfx::H - h) * 0.5;
    gfx::rrect(x, y, w, h, 18.0, rgb(0x132B24));
    gfx::rrect_lines(x, y, w, h, 18.0, 2.0, rgb(0x38D399));
    gfx::text_shadow(Face::Fun, lang.pick("暂停", "PAUSED"), x + w * 0.5, y + 18.0, 30.0, rgb(0xFFF9E6), rgb(0x071410), 2.0, Align::Center);

    let labels = [
        lang.pick("继续游戏", "Resume"),
        lang.pick("从检查点重开", "Retry Checkpoint"),
        lang.pick("重新开始本关", "Restart Stage"),
        lang.pick("切换语言 (中文/EN)", "Language (EN/中文)"),
        lang.pick("返回选关", "Stage Select"),
    ];
    for (i, label) in labels.iter().enumerate().take(PAUSE_ITEMS) {
        let iy = y + 66.0 + i as f32 * 40.0;
        if i == sel {
            gfx::rrect(x + 22.0, iy, w - 44.0, 34.0, 10.0, rgb(0x28A773));
        } else {
            gfx::rrect(x + 22.0, iy, w - 44.0, 34.0, 10.0, rgb(0x0E1F1A));
        }
        gfx::text(label, x + w * 0.5, iy + 8.0, 16.0, rgb(0xFFFFFF), Align::Center);
    }
}

#[allow(dead_code)]
fn _keep_vec2(_: Vector2) {}
