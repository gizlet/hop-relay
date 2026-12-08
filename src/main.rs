//! Hop Relay · 弹跳信使: LDtk-authored 2D pixel platformer with Rust + raylib.
//!
//! Environment:
//! - `GIZLET_SAVE_DIR`: progress folder; `GIZLET_LANG=en` starts in English.
//! - `GIZLET_INPUT_CONFIG`, `GIZLET_SWAP_AB`: controls (gizlet-device-input).
//! - `HOP_RELAY_WINDOW=WxH`: desktop window size.
//! - `HOP_RELAY_UNLOCK=1`: unlock all 6 stages. `HOP_RELAY_AUTOPILOT=1`: auto-play.
//! - `HOP_RELAY_MUTE=1`: disable audio. `HOP_RELAY_PROFILE=1`: log frame ms & vertices every 3s.
//! - `HOP_RELAY_CAPTURE=FILE.png` with `HOP_RELAY_SCENE` (`title`, `stages`, `level`, `dash`,
//!   `relay`, `clear`, `pause`) and `HOP_RELAY_LEVEL` (1-6): hidden-window screenshot capture.

mod app;
mod assets;
mod gfx;
mod input;
mod ldtk;
mod render;
mod save;
mod sim;
mod sound;
mod text;

use app::{App, Screen};
use raylib_sys::{self as ffi, ConfigFlags as F};
use std::ffi::CString;

const KMS: bool = cfg!(feature = "gizlet-os");

#[cfg(target_os = "emscripten")]
fn browser_framebuffer() -> (i32, i32) {
    unsafe extern "C" {
        fn hr_screen_pixels(axis: i32) -> i32;
    }
    unsafe { (hr_screen_pixels(0), hr_screen_pixels(1)) }
}

#[cfg(target_os = "emscripten")]
fn script_int(script: &std::ffi::CStr) -> i32 {
    unsafe extern "C" {
        fn emscripten_run_script_int(script: *const std::ffi::c_char) -> i32;
    }
    unsafe { emscripten_run_script_int(script.as_ptr()) }
}

#[cfg(target_os = "emscripten")]
fn window_in_front() -> bool {
    script_int(
        c"globalThis.gizletInput?.active ? (globalThis.gizletInput.active() ? 1 : 0) : (document.hasFocus() ? 1 : 0)",
    ) == 1
}

#[cfg(not(target_os = "emscripten"))]
fn window_in_front() -> bool {
    unsafe { ffi::IsWindowFocused() }
}

fn env_size(name: &str) -> Option<(i32, i32)> {
    let v = std::env::var(name).ok()?;
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

fn env_num<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--version") => {
            println!("hop-relay {}", option_env!("GIZLET_APP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")));
            return;
        }
        Some("--check-install") => {
            let world = ldtk::World::embedded();
            if let Err(errs) = world.validate() {
                eprintln!("hop-relay: invalid embedded world:\n{}", errs.join("\n"));
                std::process::exit(1);
            }
            for (idx, lvl) in world.levels.iter().enumerate() {
                let mut s = sim::Sim::new(lvl.clone(), idx);
                let mut bot = sim::Autopilot::default();
                for _ in 0..(60 * 35) {
                    let inp = bot.next_input(&s);
                    s.step(inp);
                    if s.cleared {
                        break;
                    }
                }
                assert!(s.cleared && s.stars == 3, "stage {} failed 3-star check", idx + 1);
            }
            println!("Installed hop-relay verified all {} LDtk stages (3 stars each).", world.levels.len());
            return;
        }
        _ => {}
    }

    let capture = std::env::var("HOP_RELAY_CAPTURE").ok();
    let asked = env_size("HOP_RELAY_WINDOW");
    let mut flags = F::FLAG_VSYNC_HINT as u32;
    if !KMS && !cfg!(target_os = "emscripten") {
        flags |= F::FLAG_WINDOW_RESIZABLE as u32 | F::FLAG_WINDOW_HIGHDPI as u32;
    }
    if capture.is_some() {
        flags |= F::FLAG_WINDOW_HIDDEN as u32;
    }

    let mut batch = unsafe {
        ffi::SetTraceLogLevel(if KMS { ffi::TraceLogLevel::LOG_INFO } else { ffi::TraceLogLevel::LOG_ERROR } as i32);
        ffi::SetConfigFlags(flags);
        #[cfg(all(target_os = "macos", not(feature = "gizlet-os")))]
        if capture.is_some() {
            unsafe extern "C" {
                fn glfwInitHint(hint: i32, value: i32);
            }
            glfwInitHint(0x0005_1002, 0);
        }
        #[cfg(not(target_os = "emscripten"))]
        let (w, h) = if KMS { (0, 0) } else { asked.unwrap_or((640, 480)) };
        #[cfg(target_os = "emscripten")]
        let (w, h) = browser_framebuffer();
        ffi::InitWindow(w, h, c"弹跳信使 · Hop Relay".as_ptr());
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            eprintln!("hop-relay: could not open display");
            std::process::exit(1);
        }
        if !KMS && !cfg!(target_os = "emscripten") && asked.is_none() && capture.is_none() {
            let m = ffi::GetCurrentMonitor();
            let (mw, mh) = (ffi::GetMonitorWidth(m), ffi::GetMonitorHeight(m));
            let k = ((mw as f32 * 0.8) / 640.0).min((mh as f32 * 0.8) / 480.0).max(1.0);
            let (ww, wh) = ((640.0 * k) as i32, (480.0 * k) as i32);
            ffi::SetWindowSize(ww, wh);
            ffi::SetWindowPosition((mw - ww) / 2, ((mh - wh) / 2).max(30));
        }
        let mut batch = Box::new(ffi::rlLoadRenderBatch(24, 4096));
        ffi::rlSetRenderBatchActive(batch.as_mut());
        ffi::SetExitKey(0);
        ffi::SetTargetFPS(60);
        if !KMS && !cfg!(target_os = "emscripten") {
            ffi::SetWindowMinSize(320, 240);
        }
        batch
    };

    let audio = capture.is_none()
        && !env_on("HOP_RELAY_MUTE")
        && unsafe {
            ffi::InitAudioDevice();
            ffi::IsAudioDeviceReady()
        };
    let sounds = audio.then(sound::Sounds::new);
    let assets = assets::Assets::load();
    let mut controls = input::Controls::new();
    let mut app = App::new(save::Save::load(), sounds);
    app.autopilot = env_on("HOP_RELAY_AUTOPILOT");
    #[cfg(target_os = "emscripten")]
    let replay = script_int(c"globalThis.hrReplay === true ? 1 : 0") == 1;
    #[cfg(not(target_os = "emscripten"))]
    let replay = false;
    app.autopilot |= replay;

    let mut frames_left = capture.as_ref().map(|_| setup_capture(&mut app, &controls));

    let profile = env_on("HOP_RELAY_PROFILE");
    let (mut win_start, mut frames, mut sum, mut worst, mut most) = (0.0f64, 0u32, 0.0f32, 0.0f32, 0usize);
    let start = unsafe { ffi::GetTime() };
    #[cfg(target_os = "emscripten")]
    let mut framebuffer = unsafe { (ffi::GetScreenWidth(), ffi::GetScreenHeight()) };
    #[cfg(target_os = "emscripten")]
    let mut reported = None;

    while !unsafe { ffi::WindowShouldClose() } {
        #[cfg(target_os = "emscripten")]
        {
            let next = browser_framebuffer();
            if next != framebuffer {
                unsafe { ffi::SetWindowSize(next.0, next.1) };
                framebuffer = next;
            }
        }

        // Desktop F5 manual LDtk hot-reload shortcut.
        #[cfg(all(not(target_os = "emscripten"), not(feature = "gizlet-os")))]
        if capture.is_none() && unsafe { ffi::IsKeyPressed(ffi::KeyboardKey::KEY_F5 as i32) } {
            let _ = app.hot_reload_world();
        }

        let dt = if capture.is_some() { 1.0 / 60.0 } else { unsafe { ffi::GetFrameTime() }.min(0.1) };
        let now = unsafe { ffi::GetTime() } - start;
        controls.poll(dt, now);
        let focused = KMS || replay || capture.is_some() || window_in_front();
        if !focused && app.screen == Screen::Play && app.paused.is_none() {
            app.paused = Some(0);
        }
        if capture.is_none() || frames_left.is_some_and(|n| n > 1) {
            app.update(dt, &controls);
        }

        #[cfg(target_os = "emscripten")]
        if reported != Some((app.screen, app.paused.is_some())) {
            unsafe extern "C" {
                fn emscripten_run_script(script: *const std::ffi::c_char);
            }
            let script =
                CString::new(format!("globalThis.hrScreen?.('{:?}', {})", app.screen, app.paused.is_some())).unwrap();
            unsafe { emscripten_run_script(script.as_ptr()) };
            reported = Some((app.screen, app.paused.is_some()));
        }

        let view = gfx::begin_frame();
        let shake = if app.shake > 0.0 {
            ((app.time * 95.0).sin() * app.shake * 7.0, (app.time * 73.0).cos() * app.shake * 5.0)
        } else {
            (0.0, 0.0)
        };
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(render::clear_color(&app));
            ffi::BeginMode2D(gfx::camera(view, shake));
        }
        render::draw(&app, &assets, &controls);
        unsafe {
            ffi::EndMode2D();
            ffi::BeginMode2D(gfx::camera(view, (0.0, 0.0)));
        }
        gfx::letterbox(gfx::rgb(0x091210));
        unsafe { ffi::EndMode2D() };

        let drawn = gfx::vertices();
        if let (Some(path), Some(n)) = (&capture, &mut frames_left) {
            *n -= 1;
            if *n == 0 {
                unsafe {
                    ffi::rlDrawRenderBatchActive();
                    let image = ffi::LoadImageFromScreen();
                    if let Ok(c) = CString::new(path.as_str()) {
                        ffi::ExportImage(image, c.as_ptr());
                    }
                    ffi::UnloadImage(image);
                    ffi::EndDrawing();
                }
                eprintln!("hop-relay: {path}: {drawn} vertices");
                break;
            }
        }
        unsafe { ffi::EndDrawing() };

        if profile {
            let ms = unsafe { ffi::GetFrameTime() } * 1000.0;
            frames += 1;
            sum += ms;
            worst = worst.max(ms);
            most = most.max(drawn);
            if now - win_start >= 3.0 {
                eprintln!(
                    "hop-relay: frame {:.2} ms avg, {:.2} ms worst, {} vertices most",
                    sum / frames as f32,
                    worst,
                    most
                );
                (win_start, frames, sum, worst, most) = (now, 0, 0.0, 0.0, 0);
            }
        }
    }

    drop(app);
    drop(assets);
    gfx::unload();
    unsafe {
        if audio {
            ffi::CloseAudioDevice();
        }
        ffi::rlSetRenderBatchActive(std::ptr::null_mut());
        ffi::rlUnloadRenderBatch(*batch.as_mut());
        ffi::CloseWindow();
    }
}

fn setup_capture(app: &mut App, controls: &input::Controls) -> u32 {
    let scene = std::env::var("HOP_RELAY_SCENE").unwrap_or_else(|_| "level".into());
    let lvl_num = env_num::<usize>("HOP_RELAY_LEVEL").unwrap_or(1).clamp(1, 6);
    let step_bot = |app: &mut App, ticks: usize| {
        app.autopilot = true;
        for _ in 0..ticks {
            app.update(sim::DT, controls);
            if app.screen == Screen::Clear {
                break;
            }
        }
        app.autopilot = false;
    };

    match scene.as_str() {
        "title" => {
            app.screen = Screen::Title;
            app.save.stars = [3, 3, 2, 0, 0, 0];
            app.time = 1.4;
        }
        "stages" => {
            app.screen = Screen::Stages;
            app.save.stars = [3, 3, 2, 1, 0, 0];
            app.save.best_ms = [11400, 15200, 19800, 24100, 0, 0];
            app.stage_sel = 2;
        }
        "level" => {
            // Stage 1: mid-leap right after talking to Keeper with portrait toast active!
            app.start_stage(lvl_num - 1);
            step_bot(app, 68);
        }
        "dash" => {
            // Stage 3: air-dashing through the crumbly wall with Bit's toast visible!
            app.start_stage(2);
            step_bot(app, 70);
        }
        "relay" => {
            // Stage 4: high platform after flipping the Switch with glowing wire & Keeper toast!
            app.start_stage(3);
            step_bot(app, 118);
        }
        "clear" => {
            // Stage 1: complete 3-star Stage Clear card!
            app.start_stage(lvl_num - 1);
            step_bot(app, 60 * 25);
            if let Some(s) = &mut app.sim {
                s.goal_anim = 1.0;
            }
        }
        "pause" => {
            app.start_stage(lvl_num - 1);
            step_bot(app, 60);
            app.paused = Some(0);
        }
        other => eprintln!("hop-relay: unknown capture scene {other}"),
    }
    3
}
