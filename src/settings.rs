use medieval_heroes::sim::{Class, Difficulty, Mode, Spec};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub const RESOLUTIONS: [(u32, u32); 16] = [
    (960, 540),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    // Keep saved indices 0..5 stable.
    (2560, 1080),
    (3440, 1440),
    (3840, 1600),
    (3840, 1080),
    (5120, 1440),
    (5120, 2160),
    (7680, 2160),
    (1920, 1200),
    (2560, 1600),
    (1280, 800),
];
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub spanish: bool,
    pub mode: Mode,
    pub class: Class,
    pub spec: Spec,
    pub difficulty: Difficulty,
    pub female: bool,
    pub skin: u8,
    pub eyes: u8,
    pub fullscreen: bool,
    pub resolution: usize,
    pub vsync: bool,
    pub cap: u32,
    pub scale: u32,
    pub quality: u8,
    pub aa: bool,
    pub shadows: bool,
    pub fg: bool,
    pub fps: u8,
    pub fov: f32,
    pub brightness: f32,
    pub sensitivity: f32,
    pub music: f32,
    pub sfx: f32,
    pub ambient: f32,
    pub alerts: f32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            spanish: true,
            mode: Mode::Flags,
            class: Class::Mage,
            spec: Spec::Frost,
            difficulty: Difficulty::Normal,
            female: true,
            skin: 1,
            eyes: 0,
            fullscreen: false,
            resolution: 1,
            vsync: true,
            cap: 120,
            scale: 100,
            quality: 2,
            aa: true,
            shadows: true,
            fg: false,
            fps: 0,
            fov: 58.,
            brightness: 1.,
            sensitivity: 1.,
            music: 0.48,
            sfx: 0.78,
            ambient: 0.55,
            alerts: 0.85,
        }
    }
}
fn path() -> PathBuf {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .unwrap_or_else(std::env::temp_dir)
        .join("MedievalHeroes")
        .join("settings.json")
}
impl Settings {
    pub fn load() -> Self {
        let mut s: Self = std::fs::read(path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        s.resolution = s.resolution.min(RESOLUTIONS.len() - 1);
        s.skin = s.skin.min(4);
        s.eyes = s.eyes.min(4);
        s.fov = s.fov.clamp(45., 85.);
        s.scale = s.scale.clamp(50, 125);
        s.quality = s.quality.min(2);
        s.fps = s.fps.min(2);
        s.brightness = s.brightness.clamp(0.7, 1.3);
        s.sensitivity = s.sensitivity.clamp(0.3, 2.);
        s.music = s.music.clamp(0., 1.);
        s.sfx = s.sfx.clamp(0., 1.);
        s.ambient = s.ambient.clamp(0., 1.);
        s.alerts = s.alerts.clamp(0., 1.);
        if s.cap != 0 {
            s.cap = s.cap.clamp(30, 240);
        }
        s
    }
    pub fn save(self) {
        let p = path();
        if let Err(e) = std::fs::create_dir_all(p.parent().unwrap())
            .and_then(|_| std::fs::write(p, serde_json::to_vec_pretty(&self)?))
        {
            eprintln!("Cannot save settings: {e}");
        }
    }
}
