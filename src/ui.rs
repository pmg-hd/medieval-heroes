//! Resolution-independent, immediate-mode UI. A 1280 × 720 safe area stays
//! centered, while edge controls and projected world markers use the entire view.
mod art;
mod battle;
#[cfg(test)]
mod feedback_checks;
mod flags;
mod menu;
mod panels;
mod signals;
mod words;
mod world;
use crate::{
    App, Page,
    scene::{View, ground},
    settings::RESOLUTIONS,
};
use art::Icon;
use egui::{
    Align2, Color32 as C, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, TextureId,
    pos2, vec2,
};
use glam::Vec2;
use medieval_heroes::{hero, sim::*};
use std::f32::consts::{PI, TAU};
use words::Lang;
const HOTKEYS: [&str; 5] = ["1", "2", "3", "4", "Shift"];

pub fn install(ctx: &egui::Context, image: image::RgbaImage) -> egui::TextureHandle {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            "wordmark",
            include_bytes!("../assets/Cinzel.ttf").as_slice(),
        ),
        (
            "display",
            include_bytes!("../assets/Display.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        let mut fallback = fonts.families[&FontFamily::Proportional].clone();
        fallback.insert(0, name.into());
        fonts
            .families
            .insert(FontFamily::Name(name.into()), fallback);
    }
    ctx.set_fonts(fonts);
    ctx.load_texture(
        "Crownfall",
        egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            &image,
        ),
        egui::TextureOptions::LINEAR,
    )
}

const GOLD: C = C::from_rgb(255, 213, 144);
const IVORY: C = C::from_rgb(255, 250, 231);
const FAINT: C = C::from_rgb(186, 207, 226);
const INK: C = C::from_rgb(13, 26, 48);
const CYAN: C = C::from_rgb(102, 221, 255);
const RED: C = C::from_rgb(255, 112, 107);
const GREEN: C = C::from_rgb(105, 240, 182);
const M: Align2 = Align2::CENTER_CENTER;
const L: Align2 = Align2::LEFT_CENTER;
const R: Align2 = Align2::RIGHT_CENTER;
fn team(i: usize) -> C {
    match i {
        0 => CYAN,
        1 => RED,
        _ => GOLD,
    }
}
fn accent(class: Class, spec: Spec) -> C {
    match (class, spec) {
        (Class::Warrior, _) => GOLD,
        (Class::Mage, Spec::Frost) => CYAN,
        (Class::Mage, Spec::Fire) => C::from_rgb(255, 152, 90),
        (Class::Priest, _) => GREEN,
    }
}
fn dark(a: u8) -> C {
    C::from_rgba_unmultiplied(8, 20, 42, a)
}
fn faded(c: C, a: f32) -> C {
    c.gamma_multiply(a.clamp(0., 1.))
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn center(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_center_size(pos2(x, y), vec2(w, h))
}
fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

struct Canvas {
    p: Painter,
    mouse: Pos2,
    click: bool,
    hand: bool,
    lang: Lang,
    t: f32,
    age: f32,
    full: Rect,
    art: [TextureId; 3],
}
impl Canvas {
    fn text(&self, x: f32, y: f32, align: Align2, size: f32, c: C, label: impl AsRef<str>) {
        self.p.text(
            pos2(x, y),
            align,
            label.as_ref(),
            FontId::proportional(size),
            c,
        );
    }
    fn title(&self, x: f32, y: f32, align: Align2, size: f32, c: C, label: impl AsRef<str>) {
        self.p
            .text(pos2(x, y), align, label.as_ref(), bold(size), c);
    }
    fn fit(&self, r: Rect, size: f32, c: C, label: impl AsRef<str>) {
        let text = label.as_ref();
        let w = self
            .p
            .layout_no_wrap(text.to_owned(), bold(size), c)
            .size()
            .x;
        let s = if w > r.width() {
            size * r.width() / w
        } else {
            size
        };
        self.title(r.center().x, r.center().y, M, s, c, text);
    }
    fn cap(&self, x: f32, y: f32, c: C, label: &str) {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            &label.to_uppercase(),
            0.,
            egui::TextFormat {
                font_id: bold(12.),
                color: c,
                extra_letter_spacing: 1.55,
                ..Default::default()
            },
        );
        let galley = self.p.layout_job(job);
        self.p.galley(pos2(x, y - galley.size().y * 0.5), galley, c);
    }
    fn hit(&mut self, r: Rect) -> bool {
        let hover = r.contains(self.mouse);
        self.hand |= hover;
        hover && std::mem::take(&mut self.click)
    }
    fn hover(&self, r: Rect) -> f32 {
        self.p.ctx().animate_bool_with_time(
            egui::Id::new((r.center().x as i32, r.center().y as i32, 7)),
            r.contains(self.mouse),
            0.16,
        )
    }
    fn enter(&self, delay: f32) -> f32 {
        1. - (1. - ((self.age - delay) / 0.54).clamp(0., 1.)).powi(4)
    }
    fn bar(&self, r: Rect, fraction: f32, col: C) {
        self.p.rect_filled(r, 5, dark(218));
        let mut fill = r;
        fill.set_width(r.width() * fraction.clamp(0., 1.));
        if fill.width() > 0.1 {
            self.p.rect_filled(fill, 5, col);
        }
    }
    fn skill(&self, r: Rect, class: Class, spec: Spec, i: usize) {
        if i == 4 {
            self.special_icon(r, class, spec);
            return;
        }
        let u = i as f32;
        let (texture, uv) = if class == Class::Mage {
            (
                self.art[2],
                rect(
                    (u + 0.035) / 4.,
                    if spec == Spec::Fire { 0.516 } else { 0.016 },
                    0.93 / 4.,
                    0.466,
                ),
            )
        } else {
            let row = class as usize;
            (
                self.art[1],
                rect(
                    (u + 0.035) / 4.,
                    [0.013, 0.344, 0.652][row],
                    0.93 / 4.,
                    [0.30, 0.28, 0.334][row],
                ),
            )
        };
        self.p
            .add(egui::epaint::RectShape::filled(r, 9, C::WHITE).with_texture(texture, uv));
    }
    fn fps(&self, a: &App) {
        let detailed = a.s.fps == 2;
        let combat = a.page == Page::Match && !a.board;
        let x = self.full.left() + 18.;
        let y = self.full.top() + if combat { 189. } else { 6. };
        let detailed = detailed && (combat || a.page == Page::Title);
        let r = rect(
            x,
            y,
            if detailed { 305. } else { 96. },
            if detailed { 70. } else { 25. },
        );
        self.p.rect_filled(r, 8, dark(209));
        let l = self.lang;
        self.title(
            x + 11.,
            y + 12.,
            L,
            13.,
            CYAN,
            if detailed {
                format!(
                    "{:.0} FPS    ·    {:.0} {}    ·    {:.1} ms",
                    a.stats.fps,
                    a.stats.real,
                    l.t("rendered"),
                    a.stats.ms
                )
            } else {
                format!("{:.0} FPS", a.stats.fps)
            },
        );
        if detailed {
            self.text(
                x + 11.,
                y + 34.,
                L,
                14.,
                IVORY,
                format!(
                    "{:.2} M {}   ·   {} %",
                    a.stats.triangles as f32 / 1e6,
                    l.t("triangles"),
                    a.s.scale
                ),
            );
            self.text(x + 11., y + 54., L, 13., FAINT, &a.stats.adapter);
        }
    }
}

pub fn paint(
    ctx: &egui::Context,
    a: &mut App,
    view: Option<&View>,
    art: [TextureId; 3],
    size: egui::Vec2,
    pointer: Vec2,
    waiting: bool,
) -> bool {
    let offset = (size - vec2(1280., 720.)) * 0.5;
    let layer = egui::LayerId::background();
    let full = Rect::from_min_size(Pos2::ZERO - offset, size);
    let mut c = Canvas {
        p: Painter::new(ctx.clone(), layer, full),
        mouse: pos2(pointer.x, pointer.y) - offset,
        click: a.click,
        hand: false,
        lang: Lang(a.s.spanish),
        t: a.time,
        age: a.time - a.opened,
        full,
        art,
    };
    if view.is_none() {
        c.backdrop();
    }
    if a.page != Page::Options {
        ctx.data_mut(|d| d.remove::<f32>(egui::Id::new("window-size")));
    }
    if a.page != Page::Options || a.click || !a.left_down {
        ctx.data_mut(|d| d.remove::<i32>(egui::Id::new("volume-track")));
    }
    if waiting {
        c.loading(a);
    } else {
        match a.page {
            Page::Title => c.home(a),
            Page::Roster => c.roster(a),
            Page::Options => c.options(a),
            Page::Pause => c.pause(a),
            Page::Guide => c.guide(a),
            Page::Match if !a.board => {
                if let Some(v) = view {
                    c.hud(a, v);
                }
            }
            _ => c.scores(a),
        }
    }
    if a.s.fps > 0 {
        c.fps(a);
    }
    ctx.transform_layer_shapes(layer, egui::emath::TSTransform::from_translation(offset));
    c.hand
}
