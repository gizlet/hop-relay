//! Embedded pixel sprites, terrain tileset, and illustrated portraits.
//! All textures are loaded once from embedded bytes and unloaded cleanly before CloseWindow.

use raylib_sys::{self as ffi, Texture2D};

fn load_tex(bytes: &[u8], ext: &std::ffi::CStr, filter: ffi::TextureFilter) -> Texture2D {
    unsafe {
        let img = ffi::LoadImageFromMemory(ext.as_ptr(), bytes.as_ptr(), bytes.len() as i32);
        let tex = ffi::LoadTextureFromImage(img);
        ffi::UnloadImage(img);
        ffi::SetTextureFilter(tex, filter as i32);
        ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
        tex
    }
}

fn load_tex_repeat(bytes: &[u8], ext: &std::ffi::CStr) -> Texture2D {
    unsafe {
        let img = ffi::LoadImageFromMemory(ext.as_ptr(), bytes.as_ptr(), bytes.len() as i32);
        let tex = ffi::LoadTextureFromImage(img);
        ffi::UnloadImage(img);
        ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_POINT as i32);
        ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_REPEAT as i32);
        tex
    }
}

pub struct Assets {
    pub terrain: Texture2D,
    pub bg_green: Texture2D,
    pub bg_brown: Texture2D,
    pub bg_blue: Texture2D,
    pub bg_purple: Texture2D,
    pub frog_idle: Texture2D,
    pub frog_run: Texture2D,
    pub frog_jump: Texture2D,
    pub frog_fall: Texture2D,
    pub frog_double: Texture2D,
    pub frog_hit: Texture2D,
    pub keeper_idle: Texture2D,
    pub bit_idle: Texture2D,
    pub spike: Texture2D,
    pub trampoline_idle: Texture2D,
    pub trampoline_jump: Texture2D,
    pub saw_on: Texture2D,
    pub platform_on: Texture2D,
    pub checkpoint_no: Texture2D,
    pub checkpoint_idle: Texture2D,
    pub goal_idle: Texture2D,
    pub goal_pressed: Texture2D,
    pub apple: Texture2D,
    pub strawberry: Texture2D,
    pub kiwi: Texture2D,
    pub cast_atlas: Texture2D,
    pub hop_cutout: Texture2D,
    pub title_bg: Texture2D,
}

impl Assets {
    pub fn load() -> Self {
        let pt = ffi::TextureFilter::TEXTURE_FILTER_POINT;
        let bi = ffi::TextureFilter::TEXTURE_FILTER_BILINEAR;
        Self {
            terrain: load_tex(include_bytes!("../assets/tiles/terrain.png"), c".png", pt),
            bg_green: load_tex_repeat(include_bytes!("../assets/sprites/bg_green.png"), c".png"),
            bg_brown: load_tex_repeat(include_bytes!("../assets/sprites/bg_brown.png"), c".png"),
            bg_blue: load_tex_repeat(include_bytes!("../assets/sprites/bg_blue.png"), c".png"),
            bg_purple: load_tex_repeat(include_bytes!("../assets/sprites/bg_purple.png"), c".png"),
            frog_idle: load_tex(include_bytes!("../assets/sprites/frog_idle.png"), c".png", pt),
            frog_run: load_tex(include_bytes!("../assets/sprites/frog_run.png"), c".png", pt),
            frog_jump: load_tex(include_bytes!("../assets/sprites/frog_jump.png"), c".png", pt),
            frog_fall: load_tex(include_bytes!("../assets/sprites/frog_fall.png"), c".png", pt),
            frog_double: load_tex(include_bytes!("../assets/sprites/frog_double.png"), c".png", pt),
            frog_hit: load_tex(include_bytes!("../assets/sprites/frog_hit.png"), c".png", pt),
            keeper_idle: load_tex(include_bytes!("../assets/sprites/keeper_idle.png"), c".png", pt),
            bit_idle: load_tex(include_bytes!("../assets/sprites/bit_idle.png"), c".png", pt),
            spike: load_tex(include_bytes!("../assets/sprites/spike.png"), c".png", pt),
            trampoline_idle: load_tex(include_bytes!("../assets/sprites/trampoline_idle.png"), c".png", pt),
            trampoline_jump: load_tex(include_bytes!("../assets/sprites/trampoline_jump.png"), c".png", pt),
            saw_on: load_tex(include_bytes!("../assets/sprites/saw_on.png"), c".png", pt),
            platform_on: load_tex(include_bytes!("../assets/sprites/platform_on.png"), c".png", pt),
            checkpoint_no: load_tex(include_bytes!("../assets/sprites/checkpoint_no.png"), c".png", pt),
            checkpoint_idle: load_tex(include_bytes!("../assets/sprites/checkpoint_idle.png"), c".png", pt),
            goal_idle: load_tex(include_bytes!("../assets/sprites/goal_idle.png"), c".png", pt),
            goal_pressed: load_tex(include_bytes!("../assets/sprites/goal_pressed.png"), c".png", pt),
            apple: load_tex(include_bytes!("../assets/sprites/apple.png"), c".png", pt),
            strawberry: load_tex(include_bytes!("../assets/sprites/strawberry.png"), c".png", pt),
            kiwi: load_tex(include_bytes!("../assets/sprites/kiwi.png"), c".png", pt),
            cast_atlas: load_tex(include_bytes!("../assets/portraits/cast-atlas.png"), c".png", bi),
            hop_cutout: load_tex(include_bytes!("../assets/portraits/hop-cutout.png"), c".png", bi),
            title_bg: load_tex(include_bytes!("../assets/portraits/title-bg.png"), c".png", bi),
        }
    }
}

impl Drop for Assets {
    fn drop(&mut self) {
        let all = [
            self.terrain,
            self.bg_green,
            self.bg_brown,
            self.bg_blue,
            self.bg_purple,
            self.frog_idle,
            self.frog_run,
            self.frog_jump,
            self.frog_fall,
            self.frog_double,
            self.frog_hit,
            self.keeper_idle,
            self.bit_idle,
            self.spike,
            self.trampoline_idle,
            self.trampoline_jump,
            self.saw_on,
            self.platform_on,
            self.checkpoint_no,
            self.checkpoint_idle,
            self.goal_idle,
            self.goal_pressed,
            self.apple,
            self.strawberry,
            self.kiwi,
            self.cast_atlas,
            self.hop_cutout,
            self.title_bg,
        ];
        unsafe {
            for t in all {
                if t.id != 0 {
                    ffi::UnloadTexture(t);
                }
            }
        }
    }
}
