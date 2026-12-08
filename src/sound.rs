//! Startup-synthesized retro PCM sound effects (zero external audio files).

use raylib_sys::{self as ffi, Sound, Wave};
use std::f32::consts::TAU;

const RATE: u32 = 22_050;

fn synth(dur_sec: f32, f: impl Fn(f32, f32) -> f32) -> Sound {
    let n = ((dur_sec * RATE as f32) as usize).max(1);
    let mut pcm = Vec::<i16>::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let u = i as f32 / n as f32;
        let s = f(t, u).clamp(-1.0, 1.0);
        pcm.push((s * 24000.0) as i16);
    }
    let wave = Wave {
        frameCount: n as u32,
        sampleRate: RATE,
        sampleSize: 16,
        channels: 1,
        data: pcm.as_mut_ptr().cast(),
    };
    unsafe { ffi::LoadSoundFromWave(wave) }
}

pub struct Sounds {
    pub jump: Sound,
    pub dash: Sound,
    pub spring: Sound,
    pub crystal: Sound,
    pub badge: Sound,
    pub switch: Sound,
    pub crumble: Sound,
    pub stomp: Sound,
    pub checkpoint: Sound,
    pub hurt: Sound,
    pub clear: Sound,
    pub click: Sound,
}

impl Sounds {
    pub fn new() -> Self {
        Self {
            jump: synth(0.11, |t, u| {
                let freq = 260.0 + 380.0 * u;
                ((t * freq * TAU).sin() * 0.7 + ((t * freq * 2.0 * TAU).sin()).signum() * 0.12) * (1.0 - u)
            }),
            dash: synth(0.14, |t, u| {
                let noise = ((t * 4123.0).sin() * 43758.545).fract() * 2.0 - 1.0;
                let sweep = (t * (540.0 - 280.0 * u) * TAU).sin();
                (sweep * 0.45 + noise * 0.35) * (1.0 - u).powf(0.7)
            }),
            spring: synth(0.20, |t, u| {
                let freq = 210.0 + 620.0 * u.powf(0.6) + (t * 48.0 * TAU).sin() * 22.0;
                (t * freq * TAU).sin() * 0.8 * (1.0 - u * 0.85)
            }),
            crystal: synth(0.18, |t, u| {
                let f1 = if u < 0.45 { 660.0 } else { 990.0 };
                ((t * f1 * TAU).sin() + 0.4 * (t * f1 * 1.5 * TAU).sin()) * 0.55 * (1.0 - u)
            }),
            badge: synth(0.22, |t, u| {
                let f1 = if u < 0.38 { 587.3 } else if u < 0.72 { 784.0 } else { 1174.7 };
                ((t * f1 * TAU).sin() + 0.25 * (t * f1 * 2.0 * TAU).sin()) * 0.65 * (1.0 - u * 0.8)
            }),
            switch: synth(0.20, |t, u| {
                let f1 = if u < 0.5 { 440.0 } else { 659.3 };
                ((t * f1 * TAU).sin().signum() * 0.25 + (t * f1 * TAU).sin() * 0.55) * (1.0 - u)
            }),
            crumble: synth(0.16, |t, u| {
                let noise = ((t * 6291.0).sin() * 19381.1).fract() * 2.0 - 1.0;
                let thud = (t * (140.0 - 80.0 * u) * TAU).sin();
                (noise * 0.55 + thud * 0.55) * (1.0 - u).powf(1.2)
            }),
            stomp: synth(0.13, |t, u| {
                let freq = 340.0 - 180.0 * u + if u > 0.45 { 260.0 } else { 0.0 };
                (t * freq * TAU).sin() * 0.75 * (1.0 - u)
            }),
            checkpoint: synth(0.24, |t, u| {
                let f1 = if u < 0.4 { 523.3 } else { 784.0 };
                ((t * f1 * TAU).sin() + 0.3 * (t * f1 * 2.0 * TAU).sin()) * 0.6 * (1.0 - u * 0.85)
            }),
            hurt: synth(0.18, |t, u| {
                let freq = 240.0 - 150.0 * u;
                ((t * freq * TAU).sin().signum() * 0.35 + (t * freq * 0.5 * TAU).sin() * 0.4) * (1.0 - u)
            }),
            clear: synth(0.45, |t, u| {
                let notes = [523.25, 659.25, 783.99, 1046.5];
                let idx = ((u * 4.0) as usize).min(3);
                let f1 = notes[idx];
                ((t * f1 * TAU).sin() + 0.3 * (t * f1 * 2.0 * TAU).sin()) * 0.65 * (1.0 - u * 0.65)
            }),
            click: synth(0.055, |t, u| (t * 720.0 * TAU).sin() * 0.45 * (1.0 - u)),
        }
    }

    pub fn play(&self, s: Sound) {
        unsafe { ffi::PlaySound(s) };
    }
}

impl Drop for Sounds {
    fn drop(&mut self) {
        let all = [
            self.jump,
            self.dash,
            self.spring,
            self.crystal,
            self.badge,
            self.switch,
            self.crumble,
            self.stomp,
            self.checkpoint,
            self.hurt,
            self.clear,
            self.click,
        ];
        unsafe {
            for s in all {
                ffi::UnloadSound(s);
            }
        }
    }
}
