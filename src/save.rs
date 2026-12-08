//! Progress persistence in `GIZLET_SAVE_DIR/progress.txt` (and `guest().storage` on web).

use std::path::PathBuf;

pub const LEVELS: usize = 6;
const FILE: &str = "progress.txt";

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn hr_restore_save();
    fn hr_flush_save() -> i32;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    dir: PathBuf,
    pub stars: [u8; LEVELS],
    pub best_ms: [u32; LEVELS],
    pub lang: String,
    pub failed: bool,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            dir: PathBuf::from("save"),
            stars: [0; LEVELS],
            best_ms: [0; LEVELS],
            lang: String::new(),
            failed: false,
        }
    }
}

impl Save {
    pub fn load() -> Self {
        #[cfg(target_os = "emscripten")]
        unsafe {
            hr_restore_save();
        }
        let dir = std::env::var_os("GIZLET_SAVE_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                if cfg!(target_os = "macos") {
                    std::env::var_os("HOME")
                        .map(|h| PathBuf::from(h).join("Library/Application Support/io.gizlet.hop-relay"))
                } else if cfg!(windows) {
                    std::env::var_os("LOCALAPPDATA").map(|b| PathBuf::from(b).join("HopRelay/saves"))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| PathBuf::from("save"));
        let mut s = Self { dir, ..Self::default() };
        if let Ok(text) = std::fs::read_to_string(s.dir.join(FILE)) {
            s.parse(&text);
        }
        s
    }

    pub fn parse(&mut self, text: &str) {
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["stars", n, v] => {
                    if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<u8>()) {
                        if (1..=LEVELS).contains(&n) {
                            self.stars[n - 1] = v.min(3);
                        }
                    }
                }
                ["best", n, v] => {
                    if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<u32>()) {
                        if (1..=LEVELS).contains(&n) {
                            self.best_ms[n - 1] = v;
                        }
                    }
                }
                ["lang", l] if *l == "zh" || *l == "en" => self.lang = l.to_string(),
                _ => {}
            }
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        if !self.lang.is_empty() {
            out.push_str(&format!("lang {}\n", self.lang));
        }
        for i in 0..LEVELS {
            out.push_str(&format!("stars {} {}\nbest {} {}\n", i + 1, self.stars[i], i + 1, self.best_ms[i]));
        }
        out
    }

    pub fn store(&mut self) {
        let ok = std::fs::create_dir_all(&self.dir).and_then(|_| {
            let tmp = self.dir.join("progress.tmp");
            std::fs::write(&tmp, self.text())?;
            std::fs::rename(&tmp, self.dir.join(FILE))
        });
        self.failed = ok.is_err();
        #[cfg(target_os = "emscripten")]
        {
            self.failed = self.failed || unsafe { hr_flush_save() } == 0;
        }
    }

    pub fn unlocked(&self, idx: usize) -> bool {
        idx == 0
            || self.stars.get(idx - 1).copied().unwrap_or(0) > 0
            || std::env::var("HOP_RELAY_UNLOCK").is_ok_and(|v| v == "1")
    }

    pub fn record_clear(&mut self, idx: usize, stars: u8, elapsed_sec: f32) {
        if idx >= LEVELS {
            return;
        }
        self.stars[idx] = self.stars[idx].max(stars.min(3));
        let ms = (elapsed_sec * 1000.0).round().max(1.0) as u32;
        if self.best_ms[idx] == 0 || ms < self.best_ms[idx] {
            self.best_ms[idx] = ms;
        }
        self.store();
    }

    pub fn total_stars(&self) -> u32 {
        self.stars.iter().map(|&s| s as u32).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_skips_unknown_lines() {
        let mut s = Save::default();
        s.parse("lang en\nstars 1 3\nbest 1 12450\nstars 2 2\nunknown foo bar\n");
        assert_eq!(s.lang, "en");
        assert_eq!(s.stars[0], 3);
        assert_eq!(s.best_ms[0], 12450);
        assert!(s.unlocked(0) && s.unlocked(1) && s.unlocked(2) && !s.unlocked(3));
        let mut again = Save::default();
        again.parse(&s.text());
        assert_eq!(again.stars, s.stars);
        assert_eq!(again.best_ms, s.best_ms);
        assert_eq!(again.lang, s.lang);
    }
}
