//! The startup splash (`daedalus_core::splash_state`): the product's tile and
//! name, its languages, the version and a progress line, over the whole
//! window. The app shows it from the first frame and hides it when startup
//! reports ready; here it is only drawn, then faded out.

use daedalus_core::state::AppState;
use egui::{Align2, Color32, Id, LayerId, Order, Painter, Rect, Sense, Stroke, pos2, vec2};

use crate::icons::{self, Icon};
use crate::theme;

/// Languages shown by the all-languages build (an edition shows its own).
const ALL_LANGUAGES: &[&str] = &[
    "Rust",
    "Python",
    "TypeScript",
    "Go",
    "Java",
    "C++",
    "C#",
    "Kotlin",
    "Swift",
    "PHP",
];
const MAX_TILES: usize = 10;

/// The brand kit's colours (media/brand/kit/BRAND.md).
const NIGHT: Color32 = Color32::from_rgb(0x0B, 0x11, 0x20);
const STONE: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xD8);
const INK: Color32 = Color32::from_rgb(0x0E, 0x16, 0x22);
const LIGHT: Color32 = Color32::from_rgb(0xF5, 0xF1, 0xE8);

pub fn show(ctx: &egui::Context, state: &AppState) {
    let id = Id::unique("daedalus-splash");
    let fade = ctx.animate_bool_with_time(id, state.splash.visible, 0.2);
    if fade <= 0.0 {
        return;
    }
    let screen = ctx.content_rect();
    egui::Area::new(id)
        .order(Order::Tooltip)
        .fixed_pos(screen.min)
        .interactable(state.splash.visible)
        .show(ctx, |ui| {
            // Swallows clicks while it is up.
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
            let mut painter = ui.painter_at(rect);
            painter.multiply_opacity(fade);
            let progress = ctx.animate_value_with_time(
                id.with("p"),
                state.splash.percent as f32 / 100.0,
                0.25,
            );
            paint(&painter, rect, &state.splash.status, progress);
        });
    ctx.move_to_top(LayerId::new(Order::Tooltip, id));
}

fn paint(p: &Painter, rect: Rect, status: &str, progress: f32) {
    p.rect_filled(rect, 0.0, theme::bg_editor());
    let edition = daedalus_core::edition::current();
    let langs: Vec<&'static str> = edition
        .map(|e| e.languages)
        .filter(|l| !l.is_empty())
        .unwrap_or(ALL_LANGUAGES)
        .iter()
        .filter_map(|l| icons::language_logo(l))
        .fold(Vec::new(), |mut v, l| {
            if !v.contains(&l) && v.len() < MAX_TILES {
                v.push(l);
            }
            v
        });

    let mark = 96.0;
    let tile = 30.0;
    let height = mark + 22.0 + 34.0 + 22.0 + 30.0 + tile + 30.0 + 2.0 + 26.0;
    let cx = rect.center().x;
    let mut y = rect.center().y - height / 2.0;

    paint_mark(
        p,
        Rect::from_center_size(pos2(cx, y + mark / 2.0), vec2(mark, mark)),
    );
    y += mark + 22.0;

    // "Daedalus" and the edition's name in its colour.
    let product = daedalus_core::edition::product_name();
    let rest = product.strip_prefix("Daedalus").unwrap_or("").trim_start();
    let font = theme::semibold(28.0);
    let head = p.layout_no_wrap("Daedalus".into(), font.clone(), theme::text_emphasis());
    let tail =
        (!rest.is_empty()).then(|| p.layout_no_wrap(format!(" {rest}"), font, theme::accent()));
    let w = head.size().x + tail.as_ref().map_or(0.0, |g| g.size().x);
    let x0 = cx - w / 2.0;
    let head_w = head.size().x;
    p.galley(pos2(x0, y), head, theme::text_emphasis());
    if let Some(g) = tail {
        p.galley(pos2(x0 + head_w, y), g, theme::accent());
    }
    y += 34.0;
    p.text(
        pos2(cx, y),
        Align2::CENTER_TOP,
        concat!("Version ", env!("CARGO_PKG_VERSION")),
        theme::ui_font(12.5),
        theme::text_secondary(),
    );
    y += 22.0 + 30.0;

    // The languages, as small tiles.
    let gap = 8.0;
    let row = langs.len() as f32 * (tile + gap) - gap;
    for (i, &l) in langs.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(cx - row / 2.0 + i as f32 * (tile + gap), y),
            vec2(tile, tile),
        );
        p.rect_filled(r, 7.0, theme::bg_button());
        p.rect_stroke(
            r,
            7.0,
            Stroke::new(1.0, theme::border()),
            egui::StrokeKind::Inside,
        );
        icons::paint_language(p, r.shrink(6.0), l);
    }
    y += tile + 30.0;

    // The progress line and what startup is doing.
    let line = Rect::from_min_size(pos2(cx - 140.0, y), vec2(280.0, 3.0));
    p.rect_filled(line, 1.5, theme::bg_button());
    let done = Rect::from_min_size(line.min, vec2(line.width() * progress.clamp(0.0, 1.0), 3.0));
    p.rect_filled(done, 1.5, theme::accent());
    p.text(
        pos2(cx, y + 12.0),
        Align2::CENTER_TOP,
        status,
        theme::ui_font(12.0),
        theme::text_secondary(),
    );
}

/// The product's Labyrinth Tile, as the kit draws it: the tile in the
/// edition's colour with the mark in Ink (or Light on a dark colour); the
/// all-languages build gets the main mark (Night tile, Stone path, Gold
/// centre). `r` is the kit's 256 box.
fn paint_mark(p: &Painter, r: Rect) {
    let k = r.width() / 256.0;
    let tile = r.shrink(16.0 * k);
    if daedalus_core::edition::current().is_some() {
        let accent = theme::ACCENT;
        p.rect_filled(tile, 52.0 * k, accent);
        icons::paint(p, r, Icon::LogoMono, ink_on(accent));
    } else {
        p.rect_filled(tile, 52.0 * k, NIGHT);
        icons::paint(p, r, Icon::Logo, STONE);
    }
}

/// The kit's rule for the path on an app tile (build.py `ink_on`).
fn ink_on(c: Color32) -> Color32 {
    let l = 0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32;
    if l > 140.0 { INK } else { LIGHT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_colour_follows_the_kit() {
        assert_eq!(ink_on(Color32::from_rgb(0xF5, 0xD7, 0x6E)), INK); // Python
        assert_eq!(ink_on(Color32::from_rgb(0x5B, 0x7B, 0xFF)), LIGHT); // Web
    }

    #[test]
    fn every_edition_shows_its_languages() {
        for e in daedalus_core::edition::EDITIONS {
            for l in e.languages {
                assert!(
                    icons::language_logo(l).is_some(),
                    "{}: no logo for {l}",
                    e.slug
                );
            }
        }
        for l in ALL_LANGUAGES {
            assert!(icons::language_logo(l).is_some(), "no logo for {l}");
        }
    }
}
