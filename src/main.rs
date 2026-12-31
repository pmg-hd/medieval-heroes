#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod audio;
mod benchmark;
#[cfg(test)]
mod checks;
mod gpu;
mod replay;
mod scene;
mod settings;
mod ui;
use audio::Mixer;
use glam::{Vec2, vec2};
use medieval_heroes::{mesh::Mesh, sim::*, world};
use scene::{Camera, Tracks, View};
use sdl3::{
    event::{Event, WindowEvent},
    keyboard::Keycode as Key,
    mouse::{Cursor, MouseButton, SystemCursor},
    video::{Window, WindowPos},
};
use settings::{RESOLUTIONS, Settings};
use std::{
    collections::HashSet,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Title,
    Roster,
    Match,
    Pause,
    Options,
    Guide,
    Results,
}
#[derive(Default)]
struct Metrics {
    fps: f32,
    real: f32,
    ms: f32,
    triangles: u32,
    adapter: String,
}
struct App {
    page: Page,
    back: Page,
    s: Settings,
    g: Game,
    cam: Camera,
    tracks: Tracks,
    time: f32,
    opened: f32,
    stats: Metrics,
    board: bool,
    quit: bool,
    mouse: Vec2,
    click: bool,
    left_down: bool,
    skill: Option<usize>,
    held_slots: Vec<usize>,
    dash: bool,
    release: bool,
    seed: u64,
    aspect: f32,
    keys: HashSet<Key>,
    drag: bool,
    muted: bool,
}
impl App {
    fn new(s: Settings, seed: u64) -> Self {
        Self {
            page: Page::Title,
            back: Page::Title,
            s,
            g: Game::new_with_spec(s.mode, s.class, s.difficulty, seed, s.spec),
            cam: Camera::default(),
            tracks: Tracks::default(),
            time: 0.,
            opened: 0.,
            stats: Metrics::default(),
            board: false,
            quit: false,
            mouse: Vec2::ZERO,
            click: false,
            left_down: false,
            skill: None,
            held_slots: Vec::with_capacity(4),
            dash: false,
            release: false,
            seed,
            aspect: 16. / 9.,
            keys: HashSet::new(),
            drag: false,
            muted: false,
        }
    }
    fn go(&mut self, page: Page) {
        if matches!(page, Page::Options | Page::Guide) {
            self.back = self.page;
        }
        self.page = page;
        self.opened = self.time;
        self.board = false;
        self.drag = false;
        self.left_down = false;
        self.skill = None;
        self.held_slots.clear();
        self.dash = false;
        self.release = false;
        self.keys.clear();
        if page == Page::Roster {
            self.cam = Camera::default();
        }
    }
    fn start(&mut self) {
        self.seed = self.seed.wrapping_add(1);
        self.g = Game::new_with_spec(
            self.s.mode,
            self.s.class,
            self.s.difficulty,
            self.seed,
            self.s.spec,
        );
        self.cam = Camera::default();
        self.tracks = Tracks::default();
        self.go(Page::Match);
    }
    fn escape(&mut self) {
        match self.page {
            Page::Title => {}
            Page::Match => self.go(Page::Pause),
            Page::Pause => self.go(Page::Match),
            Page::Guide | Page::Options => self.go(self.back),
            _ => self.go(Page::Title),
        }
    }
    fn cycle_visible(&mut self, friendly: bool) {
        let g = &self.g;
        let me = &g.heroes[0];
        if friendly && me.class != Class::Priest {
            return;
        }
        let v = View::new(
            &self.cam,
            g,
            &self.s,
            self.aspect,
            false,
            g.time - g.countdown,
        );
        let eye = vec2(v.eye.x, v.eye.z);
        let ranges = me.ranges();
        let mut candidates = Vec::new();
        for (i, h) in g.heroes.iter().enumerate().skip(1) {
            if !h.alive() || (h.team == me.team) != friendly {
                continue;
            }
            let d = h.pos.distance(me.pos);
            // Reach describes the kit, independent of transient cooldowns.
            let reachable = if friendly {
                d <= ranges[1].max(ranges[3])
            } else if me.class == Class::Warrior {
                d <= ranges[2] || (CHARGE_MIN..=ranges[1]).contains(&d)
            } else {
                d <= ranges[0]
            };
            if !reachable {
                continue;
            }
            let feet = scene::ground(g.mode, h.pos) + glam::Vec3::Y * h.leap_height();
            let Some(screen) = v.project(feet + glam::Vec3::Y * 1.16) else {
                continue;
            };
            if v.obstructs(feet)
                || !g.line_of_sight(me.pos, h.pos)
                || !g.visible_from(eye, v.eye.y, h.pos)
            {
                continue;
            }
            let offset = (screen - Vec2::splat(0.5)) * vec2(self.aspect, 1.);
            candidates.push((offset.length_squared() + d * 0.003, i));
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let next = candidates
            .iter()
            .position(|&(_, i)| Some(i) == g.target)
            .map_or(0, |index| (index + 1) % candidates.len());
        self.g.select(candidates.get(next).map(|&(_, i)| i));
    }
    fn key(&mut self, k: Key) {
        match k {
            Key::Escape => self.escape(),
            Key::F3 => self.s.fps = (self.s.fps + 1) % 3,
            Key::F11 => self.s.fullscreen = !self.s.fullscreen,
            Key::Return => match self.page {
                Page::Title => self.go(Page::Roster),
                Page::Roster | Page::Results => self.start(),
                Page::Pause => self.go(Page::Match),
                _ => {}
            },
            _ if self.page == Page::Match => match k {
                Key::Space if self.g.heroes[0].awaiting_release => self.release = true,
                _ if !self.g.heroes[0].alive() => {}
                Key::Tab => self.cycle_visible(
                    self.keys.contains(&Key::LCtrl) || self.keys.contains(&Key::RCtrl),
                ),
                Key::F1 => self.g.select(Some(0)),
                Key::LShift | Key::RShift => self.dash = true,
                Key::Space
                    if self.cam.jump == 0.
                        && self.g.countdown <= 0.
                        && self.g.heroes[0].alive()
                        && self.g.heroes[0].frozen <= 0.
                        && self.g.heroes[0].stun <= 0. =>
                {
                    self.cam.vertical = 5.
                }
                Key::_1 | Key::_2 | Key::_3 | Key::_4 => {
                    let i = k as usize - Key::_1 as usize;
                    self.held_slots.retain(|slot| *slot != i);
                    self.held_slots.push(i);
                    self.skill = Some(self.g.heroes[0].bindings()[i]);
                }
                _ => {}
            },
            _ => {}
        }
    }
    fn handle(&mut self, event: Event, w: &Window, qa: bool) {
        match event {
            Event::Quit { .. }
            | Event::Window {
                win_event: WindowEvent::CloseRequested,
                ..
            } => self.quit = true,
            Event::Window {
                win_event: WindowEvent::FocusLost,
                ..
            } => {
                self.keys.clear();
                self.held_slots.clear();
                self.muted = true;
                self.left_down = false;
                self.drag = false;
                if !qa && self.page == Page::Match {
                    self.go(Page::Pause);
                }
            }
            Event::Window {
                win_event: WindowEvent::FocusGained,
                ..
            } => self.muted = false,
            Event::KeyDown {
                keycode: Some(k),
                repeat: false,
                ..
            } => {
                self.keys.insert(k);
                self.key(k);
            }
            Event::KeyUp {
                keycode: Some(k), ..
            } => {
                self.keys.remove(&k);
                self.held_slots
                    .retain(|slot| *slot + Key::_1 as usize != k as usize);
            }
            Event::MouseMotion {
                x, y, xrel, yrel, ..
            } => {
                if self.drag && self.page == Page::Match {
                    self.cam.yaw -= xrel * 0.005 * self.s.sensitivity;
                    self.cam.pitch =
                        (self.cam.pitch + yrel * 0.004 * self.s.sensitivity).clamp(-0.13, 1.28);
                } else if self.drag && self.page == Page::Roster {
                    self.cam.turn += xrel * 0.012;
                } else {
                    self.mouse = vec2(x, y);
                }
            }
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Right,
                ..
            } if matches!(self.page, Page::Match | Page::Roster) => self.drag = true,
            Event::MouseButtonUp {
                mouse_btn: MouseButton::Right,
                ..
            } => self.drag = false,
            Event::MouseButtonUp {
                mouse_btn: MouseButton::Left,
                ..
            } => {
                self.left_down = false;
                if self.page == Page::Roster {
                    self.drag = false;
                }
            }
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Left,
                x,
                y,
                ..
            } => {
                self.mouse = vec2(x, y);
                self.left_down = true;
                self.click = true;
                if self.page == Page::Roster
                    && x > w.size().0 as f32 * 0.52
                    && y < w.size().1 as f32 * 0.87
                {
                    self.drag = true;
                }
            }
            Event::MouseWheel { y, .. } => {
                if self.page == Page::Match {
                    self.cam.distance = (self.cam.distance - y * 0.55).clamp(2.3, 11.);
                }
                if self.page == Page::Roster {
                    self.cam.zoom = y > 0.;
                }
            }
            _ => {}
        }
    }
    fn update(&mut self, dt: f32, mixer: &mut Option<Mixer>) {
        if self.page == Page::Roster {
            let target = if self.cam.zoom { 1. } else { 0. };
            self.cam.inspect += (target - self.cam.inspect) * (1. - (-11. * dt).exp());
        }
        if self.page != Page::Match {
            return;
        }
        if std::mem::take(&mut self.release) && self.g.release_spirit() {
            self.cam.yaw = 2.52;
            self.cam.pitch = 0.27;
            self.cam.distance = 6.;
            self.skill = None;
            self.held_slots.clear();
        }
        let down = |key| self.keys.contains(&key) as u8 as f32;
        self.cam.yaw += (down(Key::Left) - down(Key::Right)) * dt * 2.35;
        self.cam.pitch =
            (self.cam.pitch + (down(Key::Down) - down(Key::Up)) * dt * 1.45).clamp(-0.13, 1.28);
        let forward = vec2(self.cam.yaw.sin(), self.cam.yaw.cos());
        let dir = forward * (down(Key::W) - down(Key::S))
            + forward.perp() * (down(Key::D) - down(Key::A));
        let skill = self.skill.or_else(|| {
            self.held_slots
                .last()
                .map(|&key| self.g.heroes[0].bindings()[key])
        });
        self.board = self.keys.contains(&Key::M);
        let active = self.g.heroes[0].alive();
        let was = self.g.time;
        let before_countdown = self.g.countdown.ceil();
        self.g.step(
            dt,
            Input {
                movement: dir.normalize_or_zero(),
                jump: self.cam.vertical > 0. || self.cam.jump > 0.,
                yaw: self.cam.yaw,
                skill,
                mobility: std::mem::take(&mut self.dash),
            },
        );
        if self.g.time > was || self.g.countdown > 0. {
            self.skill = None;
        }
        let alive = self.g.heroes[0].alive();
        if active && !alive {
            self.cam.previous_view = Some((self.cam.pitch, self.cam.distance));
            self.cam.fall_height = self.cam.jump;
            self.held_slots.clear();
            self.skill = None;
        } else if !active && alive {
            if let Some((pitch, distance)) = self.cam.previous_view.take() {
                self.cam.pitch = pitch;
                self.cam.distance = distance;
            }
            // The local side starts west of both objectives.
            self.cam.yaw = std::f32::consts::FRAC_PI_2;
            self.cam.fall_height = 0.;
        }
        self.cam.vertical -= dt * 13.;
        self.cam.jump = (self.cam.jump + self.cam.vertical * dt).max(0.);
        if self.cam.jump == 0. || !self.g.heroes[0].alive() {
            self.cam.vertical = 0.;
            self.cam.jump = 0.;
        }
        self.tracks.update(dt, &self.g, self.cam.jump > 0.05);
        if let Some(m) = mixer {
            m.simulate(&self.g, &self.cam, was, before_countdown);
        }
        if self.g.finished {
            self.go(Page::Results);
        }
    }
    fn has_scene(&self) -> bool {
        matches!(
            self.page,
            Page::Match | Page::Roster | Page::Results | Page::Pause
        ) || (matches!(self.page, Page::Options | Page::Guide) && self.back == Page::Pause)
    }
}

fn splash(w: &Window, events: &sdl3::EventPump, phase: usize) -> bool {
    use sdl3::{pixels::Color, rect::Rect};
    if let Ok(mut surface) = w.surface(events) {
        let (width, height) = surface.size();
        let (x, y) = ((width / 2) as i32, (height / 2) as i32);
        let _ = surface.fill_rect(None, Color::RGB(12, 26, 51));
        for r in 0..70i32 {
            let h = (70 - r) as u32;
            for s in [-1, 1] {
                let color = if r < 3 || (r > 17 && r < 21) {
                    Color::RGB(235, 193, 126)
                } else {
                    Color::RGB(30, 58, 88)
                };
                let _ =
                    surface.fill_rect(Rect::new(x - h as i32 / 2, y + r * s, h.max(1), 1), color);
            }
        }
        for i in 0..9 {
            let c = if i <= phase {
                Color::RGB(250, 210, 146)
            } else {
                Color::RGB(71, 91, 114)
            };
            let _ = surface.fill_rect(Rect::new(x + i as i32 * 23 - 102, y + 107, 19, 3), c);
        }
        return surface.update_window().is_ok();
    }
    false
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        if std::env::args().any(|arg| matches!(arg.as_str(), "--qa" | "--benchmark")) {
            std::process::exit(1);
        }
        let _ = sdl3::messagebox::show_simple_message_box(
            sdl3::messagebox::MessageBoxFlag::ERROR,
            "Medieval Heroes",
            &e.to_string(),
            None,
        );
    }
}
fn fit(request: (u32, u32), available: (u32, u32)) -> (u32, u32) {
    let ratio = (available.0 as f64 / request.0 as f64)
        .min(available.1 as f64 / request.1 as f64)
        .min(1.);
    (
        (request.0 as f64 * ratio).round() as u32,
        (request.1 as f64 * ratio).round() as u32,
    )
}
fn apply_window_size(
    window: &mut Window,
    request: (u32, u32),
) -> Result<(), Box<dyn std::error::Error>> {
    let display = window.get_display()?;
    let desktop = display.get_bounds()?;
    if request == (desktop.width(), desktop.height()) {
        window.set_bordered(false);
        window.set_size(request.0, request.1)?;
        window.set_position(
            WindowPos::Positioned(desktop.x()),
            WindowPos::Positioned(desktop.y()),
        );
    } else {
        window.set_bordered(true);
        let work = display.get_usable_bounds()?;
        let (t, l, b, r) = window.border_size().unwrap_or((36, 8, 8, 8));
        let available = (
            work.width().saturating_sub(u32::from(l + r).max(16)),
            work.height().saturating_sub(u32::from(t + b).max(44)),
        );
        let (w, h) = fit(request, available);
        window.set_size(w, h)?;
        window.set_position(
            WindowPos::Positioned(work.x() + ((work.width() - w) / 2) as i32),
            WindowPos::Positioned(work.y() + i32::from(t) + (available.1 - h) as i32 / 2),
        );
    }
    Ok(())
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let mut benchmark = std::env::args()
        .any(|a| a == "--benchmark")
        .then(benchmark::Run::default);
    let escort = std::env::args().any(|a| a == "--escort");
    let recording = escort || std::env::args().any(|a| a == "--replay");
    let study =
        !recording && benchmark.is_none() && std::env::args().any(|a| a == "--motion-study");
    if study {
        std::fs::create_dir_all("qa/motion")?;
    }
    let qa = study || recording || benchmark.is_some() || std::env::args().any(|a| a == "--qa");
    let mut a = App::new(
        if qa {
            Settings::default()
        } else {
            Settings::load()
        },
        if qa {
            4
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs()
        },
    );
    let sdl = sdl3::init()?;
    // Let the loading surface paint before initialization of a 3D backend.
    sdl3::hint::set("SDL_FRAMEBUFFER_ACCELERATION", "0");
    let video = sdl.video()?;
    let mut events = sdl.event_pump()?;
    let (w, h) = RESOLUTIONS[a.s.resolution];
    let mut builder = video.window("Medieval Heroes", w, h);
    builder.position_centered().resizable().high_pixel_density();
    #[cfg(target_os = "macos")]
    builder.metal_view();
    let mut window = builder.build()?;
    window.set_minimum_size(800, 450)?;
    if a.s.fullscreen {
        window.set_fullscreen(true)?;
    } else if !qa {
        apply_window_size(&mut window, (w, h))?;
    }
    if splash(&window, &events, 0) {
        eprintln!("First SDL surface at {:?}", start.elapsed());
    } else {
        eprintln!("SDL loading surface unavailable");
    }
    let art = std::thread::spawn(|| {
        [
            include_bytes!("../assets/title.png").as_slice(),
            include_bytes!("../assets/skills.png").as_slice(),
            include_bytes!("../assets/mage.png").as_slice(),
            include_bytes!("../assets/heroes/vanguard.png").as_slice(),
        ]
        .map(|data| {
            image::load_from_memory(data)
                .expect("Embedded PNG")
                .into_rgba8()
        })
    });
    while !art.is_finished() {
        splash(
            &window,
            &events,
            (start.elapsed().as_millis() / 12).min(7) as usize,
        );
        for e in events.poll_iter() {
            a.handle(e, &window, qa);
        }
        if a.quit {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(6));
    }
    splash(&window, &events, 8);
    let [art, icon_map, spell_map, atlas] = art.join().expect("Title decoding failed");
    let ctx = egui::Context::default();
    let title = ui::install(&ctx, art);
    let spells = ctx.load_texture(
        "mage",
        egui::ColorImage::from_rgba_unmultiplied(
            [spell_map.width() as usize, spell_map.height() as usize],
            &spell_map,
        ),
        egui::TextureOptions::LINEAR,
    );
    let icons = ctx.load_texture(
        "skills",
        egui::ColorImage::from_rgba_unmultiplied(
            [icon_map.width() as usize, icon_map.height() as usize],
            &icon_map,
        ),
        egui::TextureOptions::LINEAR,
    );
    drop(icon_map);
    drop(spell_map);
    let host = window.clone();
    let mut gpu = gpu::Gpu::new(&host, atlas)?;
    a.stats.adapter = gpu.adapter.clone();
    let mut mesh = Mesh::default();
    let test_audio = qa && !recording && std::env::args().any(|arg| arg == "--qa-audio");
    let silent_test = test_audio && std::env::args().any(|arg| arg == "--silent");
    let capture_dir = if escort { "qa/escort" } else { "qa/replay" };
    let mut mixer = if recording {
        std::fs::create_dir_all(capture_dir)?;
        Some(Mixer::recorder(&format!("{capture_dir}/mix.f32"))?)
    } else if qa && !test_audio {
        None
    } else {
        Mixer::open(&sdl)
            .map_err(|e| eprintln!("Audio unavailable: {e}"))
            .ok()
    };
    if test_audio && mixer.is_none() {
        return Err("Cannot open SDL audio output".into());
    }
    let mut map = None;
    let mut loading: Option<((Mode, u8), std::thread::JoinHandle<Mesh>)> = None;
    let arrow = Cursor::from_system(SystemCursor::Arrow).ok();
    let pointer_cursor = Cursor::from_system(SystemCursor::Hand).ok();
    let mut pointing = false;
    let mut relative = false;
    let mut before = a.s;
    let mut last = Instant::now();
    let mut frames = 0;
    let mut count = 0;
    let mut renders = 0;
    let mut sample = last;
    let mut page = a.page;
    if qa {
        std::fs::create_dir_all("qa")?;
        a.s.vsync = false;
        a.s.cap = 0;
    }
    while !a.quit {
        let now = Instant::now();
        let dt = if qa {
            1. / 60.
        } else {
            (now - last).as_secs_f32().min(0.1)
        };
        last = now;
        a.time += dt;
        let mut snap: Option<PathBuf> = None;
        for e in events.poll_iter() {
            if matches!(
                e,
                Event::KeyDown {
                    keycode: Some(Key::F12),
                    repeat: false,
                    ..
                }
            ) {
                let folder = std::env::current_dir()?.join("captures");
                std::fs::create_dir_all(&folder)?;
                snap = Some(folder.join(format!(
                        "heroes-{}.png",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)?
                            .as_millis()
                    )));
            }
            a.handle(e, &window, qa);
        }
        if let Some(run) = &mut benchmark {
            run.prepare(&mut a);
        } else if study {
            if let Some((hero, frame)) = replay::motion_study(&mut a, frames) {
                snap = Some(PathBuf::from(format!("qa/motion/{hero}-{frame:03}.png")));
            }
        } else if recording {
            if escort {
                replay::escort(&mut a, frames);
            } else {
                replay::frame(&mut a, frames);
            }
            if frames.is_multiple_of(2) {
                snap = Some(PathBuf::from(format!(
                    "{capture_dir}/{:05}.png",
                    frames / 2
                )));
            }
        } else if qa {
            snap = checks(&mut a, frames).map(|name| PathBuf::from(format!("qa/{name}.png")));
            a.opened = a.time - 1.;
        }
        if a.quit {
            break;
        }
        if let Some(m) = &mut mixer {
            m.controls(
                a.click && a.page != Page::Match,
                &before,
                &a.s,
                a.release && a.g.heroes[0].awaiting_release,
            );
        }
        if before != a.s {
            if before.fullscreen != a.s.fullscreen {
                window.set_fullscreen(a.s.fullscreen)?;
            }
            if !a.s.fullscreen && (before.resolution != a.s.resolution || before.fullscreen) {
                let (w, h) = RESOLUTIONS[a.s.resolution];
                if qa && !recording && a.s.resolution != 7 {
                    window.set_bordered(true);
                    window.set_size(w, h)?;
                } else {
                    apply_window_size(&mut window, (w, h))?;
                }
            }
            before = a.s;
            if !qa {
                a.s.save();
            }
        }
        let (width, height) = window.size_in_pixels();
        if width == 0 || height == 0 {
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        if page != a.page {
            gpu.reset();
            page = a.page;
        }
        if relative != a.drag {
            sdl.mouse().set_relative_mouse_mode(&window, a.drag);
            relative = a.drag;
        }
        a.aspect = width as f32 / height as f32;
        gpu.resize((width, height), &a.s);
        if a.page == Page::Roster && a.s.mode != a.g.mode {
            a.g = Game::new_with_spec(a.s.mode, a.s.class, a.s.difficulty, a.seed, a.s.spec);
        }
        let wanted = (a.g.mode, a.s.quality);
        if let Some((key, job)) = loading.take() {
            if qa || job.is_finished() {
                let scene = job.join().expect("Map generation failed");
                if key == wanted {
                    gpu.map(&scene);
                    map = Some(key);
                }
            } else {
                loading = Some((key, job));
            }
        }
        if a.has_scene() && map != Some(wanted) && loading.is_none() {
            loading = Some((
                wanted,
                std::thread::spawn(move || world::build(wanted.0, wanted.1)),
            ));
        }
        let waiting = a.has_scene() && map != Some(wanted);
        if !study
            && !waiting
            && !(qa && !recording && benchmark.is_none() && (280..660).contains(&frames))
        {
            a.update(dt, &mut mixer);
        }
        if let Some(m) = &mut mixer
            && let Err(err) = m.pump(
                &a.s,
                a.page == Page::Match && !waiting,
                silent_test || (a.muted && !qa),
            )
        {
            if test_audio {
                return Err(err.into());
            }
            eprintln!("Audio stream stopped: {err}");
            mixer = None;
        }
        let view = (a.has_scene() && !waiting).then(|| {
            View::new(
                &a.cam,
                &a.g,
                &a.s,
                width as f32 / height as f32,
                a.page == Page::Roster,
                if a.page == Page::Roster {
                    a.time
                } else {
                    a.g.time - a.g.countdown
                },
            )
        });
        let fg = a.s.fg && a.page == Page::Match && view.is_some();
        if let Some(v) = &view
            && (!gpu.pending || !fg)
        {
            scene::actors(&mut mesh, v, &a.cam, &a.g, &a.s);
        }
        let factor = (width as f32 / 1280.).min(height as f32 / 720.);
        let size = egui::vec2(width as f32, height as f32) / factor;
        let mut input = egui::RawInput {
            time: Some(a.time as f64),
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(factor);
        let pointer = a.mouse
            * vec2(
                size.x / window.size().0.max(1) as f32,
                size.y / window.size().1.max(1) as f32,
            );
        let mut hand = false;
        let out = ctx.run(input, |ctx| {
            if study {
                return;
            }
            hand = ui::paint(
                ctx,
                &mut a,
                view.as_ref(),
                [title.id(), icons.id(), spells.id()],
                size,
                pointer,
                waiting,
            );
        });
        a.click = false;
        if hand != pointing && !relative {
            if let Some(cursor) = if hand { &pointer_cursor } else { &arrow } {
                cursor.set();
            }
            pointing = hand;
        }
        let rendered = gpu.present(
            &a.s,
            view.as_ref(),
            &mesh,
            &a.tracks.data,
            fg,
            &ctx,
            out,
            snap.as_deref().and_then(|p| p.to_str()),
        );
        if let Some(run) = &mut benchmark
            && !waiting
        {
            run.sample(&mut a, rendered, (width, height))?;
        }
        frames += 1;
        count += 1;
        renders += rendered as u32;
        if frames == 1 {
            eprintln!("First GPU presentation at {:?}", start.elapsed());
        }
        let elapsed = sample.elapsed().as_secs_f32();
        if elapsed >= 0.5 {
            a.stats.fps = count as f32 / elapsed;
            a.stats.real = renders as f32 / elapsed;
            a.stats.ms = 1000. * elapsed / count as f32;
            a.stats.triangles = if view.is_some() { gpu.triangles } else { 0 };
            if qa {
                eprintln!(
                    "{:?} frames {} · full {} · {:.1} ms · {} triangles",
                    a.page, count, renders, a.stats.ms, a.stats.triangles
                );
            }
            sample = Instant::now();
            count = 0;
            renders = 0;
        }
        if a.s.cap > 0 && !qa {
            let interval = Duration::from_secs_f64(1. / a.s.cap as f64);
            if let Some(wait) = interval.checked_sub(now.elapsed()) {
                std::thread::sleep(wait);
            }
        }
    }
    if test_audio {
        let frames = mixer.as_ref().map_or(0, Mixer::submitted);
        eprintln!("SDL audio accepted {frames} stereo frames");
        if frames < 4096 {
            return Err("SDL audio queue did not drain".into());
        }
    }
    if !qa {
        a.s.save();
    }
    Ok(())
}

fn checks(a: &mut App, n: u32) -> Option<&'static str> {
    use Page::*;
    match n {
        0 => a.time = 1.5,
        3 => return Some("title"),
        4 => a.go(Options),
        6 => return Some("settings"),
        7 => a.go(Roster),
        10 => return Some("hero"),
        11 => {
            a.s.class = Class::Mage;
            a.cam.zoom = true;
            a.cam.inspect = 1.;
        }
        13 => return Some("portrait"),
        14 => {
            a.s.female = false;
            a.s.class = Class::Priest;
            a.cam.zoom = false;
            a.cam.inspect = 0.;
        }
        16 => return Some("priest"),
        17 => {
            a.s.female = true;
            a.s.class = Class::Mage;
            a.start();
        }
        22 => return Some("flags"),
        23 => {
            a.g.step(
                26.1,
                Input {
                    movement: Vec2::X,
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
            a.key(Key::Tab);
            a.skill = Some(1);
        }
        30 => return Some("battle"),
        31 => {
            a.s.mode = Mode::Bases;
            a.s.class = Class::Warrior;
            a.s.spanish = false;
            a.start();
        }
        36 => return Some("bases"),
        37 => {
            a.g.step(a.g.countdown, Input::default());
            a.s.fg = true;
            a.s.fps = 2;
            a.keys.insert(Key::W);
            a.keys.insert(Key::Left);
        }
        58 => {
            a.keys.remove(&Key::Left);
        }
        77 => return Some("generated"),
        79 => {
            a.keys.clear();
            a.keys.insert(Key::M);
        }
        82 => return Some("score"),
        84 => {
            a.s.fps = 0;
            a.go(Pause);
        }
        86 => a.go(Guide),
        88 => return Some("guide"),
        89 => {
            a.g.step(600., Input::default());
            a.go(Results);
        }
        90 => return Some("results"),
        92 => {
            a.s.spanish = true;
            a.go(Guide);
        }
        94 => return Some("guide-es"),
        95 => {
            a.s.quality = 0;
            a.s.scale = 75;
            a.s.aa = false;
            a.s.shadows = false;
            a.s.fg = false;
            a.s.resolution = 0;
            a.s.class = Class::Priest;
            a.start();
        }
        99 => return Some("low"),
        100 => {
            a.s.quality = 2;
            a.s.scale = 100;
            a.s.shadows = true;
            a.s.aa = true;
            a.s.resolution = 2;
            a.s.spec = Spec::Fire;
            a.s.class = Class::Mage;
            a.s.mode = Mode::Flags;
            a.start();
        }
        103 => {
            a.g.step(
                26.6,
                Input {
                    movement: Vec2::X,
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
            a.key(Key::Tab);
            a.key(Key::_2);
        }
        122 => return Some("fire"),
        // Stage a fixed casting lane. Use the same bindings, cooldowns,
        // cancellation and projectile resolution as an interactive match.
        124 => {
            a.s.spec = Spec::Frost;
            a.s.resolution = 3;
            a.start();
            a.g.step(5.1, Input::default());
            for h in a.g.heroes.iter_mut().skip(1) {
                h.stun = 18.;
                h.vel = Vec2::ZERO;
            }
            a.g.heroes[0].pos = vec2(-20., 0.);
            a.g.heroes[10].pos = vec2(-4., 0.);
            a.g.select(Some(10));
            a.skill = Some(0);
            a.cam.distance = 4.4;
        }
        130 => {
            a.g.step(
                0.86,
                Input {
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
        }
        131 => return Some("frostbolt"),
        132 => {
            a.keys.insert(Key::W);
        }
        136 => return Some("interrupt"),
        138 => {
            a.keys.clear();
            a.skill = Some(0);
        }
        141 => a.g.step(
            1.56,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        142 => return Some("missile"),
        143 => {
            a.g.step(
                0.70,
                Input {
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
            a.g.heroes[10].pos = vec2(-14., 0.);
            a.skill = Some(2);
        }
        146 => a.g.step(
            0.52,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        147 => return Some("nova"),
        148 => {
            a.g.step(
                0.41,
                Input {
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
            a.skill = Some(1);
        }
        151 => a.g.step(
            0.29,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        152 => return Some("lance"),
        153 => {
            a.g.heroes[0].hp = 1.;
            a.g.heroes[0].stun = 5.;
            for i in 10..13 {
                a.g.heroes[i].pos = vec2(-18., (i as f32 - 11.) * 1.2);
                a.g.heroes[i].stun = 0.;
                a.g.heroes[i].frozen = 0.;
            }
            for _ in 0..60 {
                if !a.g.heroes[0].alive() {
                    break;
                }
                a.g.step(0.1, Input::default());
            }
            a.cam.yaw = 1.1;
            a.cam.distance = 4.2;
        }
        154 => a.g.step(0.22, Input::default()),
        155 => return Some("fall"),
        156 => a.g.step(0.39, Input::default()),
        157 => return Some("landing"),
        158 => a.g.step(1.08, Input::default()),
        159 => return Some("defeat"),
        160 => a.key(Key::Space),
        162 => return Some("graveyard"),
        163 => {
            a.g.step(
                a.g.heroes[0].respawn + 0.22,
                Input {
                    yaw: a.cam.yaw,
                    ..Default::default()
                },
            );
        }
        167 => return Some("respawn"),
        168 => {
            a.go(Roster);
            a.s.resolution = 7;
        }
        171 => return Some("ultrawide"),
        172 => {
            a.go(Options);
        }
        174 => return Some("ultrawide-settings"),
        175 => {
            a.s.resolution = 1;
            a.s.class = Class::Warrior;
            a.go(Roster);
        }
        178 => return Some("warrior"),
        179 => {
            a.s.class = Class::Mage;
            a.s.spec = Spec::Fire;
            a.s.eyes = 2;
            a.s.skin = 3;
        }
        181 => return Some("pyromancer"),
        182 => {
            a.go(Options);
        }
        184 => {
            a.mouse = vec2(450., 230.);
            a.click = true;
        }
        210 => return Some("sizes"),
        211 => {
            a.s.spec = Spec::Frost;
            a.start();
            a.g.step(5.2, Input::default());
            for h in &mut a.g.heroes[1..] {
                h.stun = 16.;
                h.vel = Vec2::ZERO;
            }
            a.g.heroes[0].pos = a.g.flags[0].home + vec2(-4., 0.);
            a.g.heroes[10].pos = a.g.flags[0].home;
            a.g.heroes[10].hp = 1.;
            a.g.select(Some(10));
        }
        214 => a.g.step(
            0.54,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        215 => return Some("flag-stolen"),
        216 => a.g.step(
            4.32,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        217 => return Some("flag-pursuit"),
        218 => {
            a.g.heroes[10].hp = 1.;
            a.g.heroes[10].shield = 0.;
            a.skill = Some(1);
        }
        221 => a.g.step(
            0.86,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        222 => return Some("flag-dropped"),
        223 => {
            a.g.heroes[0].pos = a.g.flags[0].home;
        }
        226 => a.g.step(
            0.53,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        227 => return Some("flag-returned"),
        228 => {
            a.g.heroes[0].pos = a.g.flags[1].home;
        }
        231 => {
            a.g.heroes[0].pos = a.g.flags[0].home;
        }
        233 => a.g.step(
            0.42,
            Input {
                yaw: a.cam.yaw,
                ..Default::default()
            },
        ),
        234 => return Some("flag-scored"),
        235 => {
            a.go(Options);
            a.mouse = vec2(924., 506.);
            a.click = true;
            a.left_down = true;
        }
        236..=247 => a.mouse.x += 10.,
        248 => return Some("audio"),
        249 => {
            a.s.class = Class::Mage;
            a.s.mode = Mode::Flags;
            a.s.female = true;
            a.start();
            a.g.step(8.6, Input::default());
            for h in &mut a.g.heroes[1..] {
                h.stun = 30.;
                h.vel = Vec2::ZERO;
            }
            a.g.heroes[0].pos = vec2(124., 0.);
            a.cam.pitch = 0.12;
        }
        252 => return Some("keep"),
        253 => {
            a.g.heroes[0].pos = vec2(146., 8.);
            a.cam.pitch = 0.18;
            a.skill = Some(3);
        }
        255 => return Some("corridor"),
        256 => {
            a.g.heroes[0].pos = vec2(158., 0.);
            a.g.heroes[0].shield = 2.;
        }
        270 => return Some("court"),
        271 => {
            a.s.class = Class::Priest;
            a.start();
            a.g.step(5.1, Input::default());
            a.g.heroes[0].mana = 18.;
        }
        275 => return Some("mana"),
        276 => {
            a.g.heroes[0].pos = vec2(-2., 0.);
            a.cam.pitch = 0.64;
            a.cam.distance = 4.3;
        }
        279 => return Some("fish"),
        280..=459 => {
            let seq = (n - 280) / 30;
            let frame = (n - 280) % 30;
            if frame == 0 {
                a.s.class = [Class::Mage, Class::Priest, Class::Warrior][seq as usize / 2];
                a.s.female = seq.is_multiple_of(2);
                a.start();
                a.g.step(8.6, Input::default());
                a.g.heroes[0].pos = vec2(-11., -2.);
                a.cam.yaw = 0.14;
                a.cam.pitch = 0.08;
                a.cam.distance = 4.15;
            }
            a.g.step(
                1. / 60.,
                Input {
                    movement: Vec2::X,
                    yaw: std::f32::consts::FRAC_PI_2,
                    ..Default::default()
                },
            );
            if frame >= 18 && frame % 4 == 2 {
                return Some(
                    [
                        ["mage-f", "mage-f2", "mage-f3"],
                        ["mage-m", "mage-m2", "mage-m3"],
                        ["priest-f", "priest-f2", "priest-f3"],
                        ["priest-m", "priest-m2", "priest-m3"],
                        ["knight-f", "knight-f2", "knight-f3"],
                        ["knight-m", "knight-m2", "knight-m3"],
                    ][seq as usize][(frame - 18) as usize / 4],
                );
            }
        }
        460..=579 => {
            let seq = (n - 460) / 30;
            let frame = (n - 460) % 30;
            if frame == 0 {
                a.s.class = [Class::Priest, Class::Warrior, Class::Mage, Class::Mage][seq as usize];
                a.s.spec = if seq == 3 { Spec::Fire } else { Spec::Frost };
                a.s.female = seq != 1;
                a.start();
                a.g.step(8.6, Input::default());
                for h in &mut a.g.heroes[1..] {
                    h.stun = 8.;
                }
                a.g.heroes[0].pos = vec2(-12., -2.);
                a.g.heroes[10].pos = vec2(2., -2.);
                a.g.select(Some(10));
                a.cam.yaw = 0.65;
                a.cam.pitch = 0.13;
                a.cam.distance = 5.4;
            }
            a.g.step(
                1. / 60.,
                Input {
                    yaw: std::f32::consts::FRAC_PI_2,
                    mobility: frame == 0,
                    movement: Vec2::X,
                    ..Default::default()
                },
            );
            if frame == [8, 22, 6, 6][seq as usize] {
                return Some(["grace", "charge", "ice-dash", "fire-dash"][seq as usize]);
            }
        }
        580..=659 => {
            let seq = (n - 580) / 40;
            let frame = (n - 580) % 40;
            if frame == 0 {
                a.s.class = if seq == 0 {
                    Class::Mage
                } else {
                    Class::Warrior
                };
                a.s.female = seq == 0;
                a.s.mode = Mode::Flags;
                a.start();
                a.g.step(8.6, Input::default());
                a.g.heroes[0].pos = vec2(-17., 0.);
                a.g.heroes[10].pos = vec2(-15., 0.);
                a.g.heroes[10].stun = 4.;
                a.g.select(Some(10));
                a.cam.yaw = 0.22;
                a.cam.distance = 4.5;
                a.cam.pitch = 0.12;
            }
            a.g.step(
                1. / 60.,
                Input {
                    yaw: std::f32::consts::FRAC_PI_2,
                    ..Default::default()
                },
            );
            if let Some(k) = [8, 17, 28].iter().position(|&f| frame == f) {
                return Some(
                    [
                        ["staff-draw", "staff-hit", "staff-recover"],
                        ["sword-draw", "sword-hit", "sword-recover"],
                    ][seq as usize][k],
                );
            }
        }
        660 => {
            a.s.mode = Mode::Bases;
            a.start();
            a.g.step(8.6, Input::default());
            a.g.heroes[0].pos = vec2(17., 74.);
            a.cam.yaw = std::f32::consts::PI + 0.2;
            a.cam.pitch = 0.44;
            a.cam.distance = 6.;
        }
        665 => return Some("overlook"),
        666 => {
            a.quit = true;
        }
        _ => {}
    }
    None
}
