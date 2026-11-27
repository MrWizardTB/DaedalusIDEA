//! Stroke icons drawn with the painter, ported from the artboards' inline SVGs
//! (24×24 viewBox, 1.6 stroke, round caps).

use egui::epaint::{PathShape, PathStroke, QuadraticBezierShape};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Logo,
    Folder,
    Branch,
    Structure,
    Bookmark,
    Play,
    Bug,
    Search,
    Stop,
    Close,
    ChevronRight,
    ChevronDown,
    Terminal,
    Problems,
    Profiler,
    More,
    Maximize,
    Minimize,
    Plus,
}

/// Maps the 24×24 SVG viewBox into `rect`.
struct Canvas<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    stroke: Stroke,
    color: Color32,
}

impl Canvas<'_> {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn line(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(Shape::line(pts, self.stroke));
    }

    fn closed(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter
            .add(PathShape::closed_line(pts, PathStroke::from(self.stroke)));
    }

    fn filled(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter
            .add(PathShape::convex_polygon(pts, self.color, Stroke::NONE));
    }

    fn circle(&self, x: f32, y: f32, r: f32) {
        self.painter
            .circle_stroke(self.p(x, y), r * self.scale, self.stroke);
    }

    fn quad(&self, a: (f32, f32), c: (f32, f32), b: (f32, f32)) {
        self.painter.add(QuadraticBezierShape::from_points_stroke(
            [self.p(a.0, a.1), self.p(c.0, c.1), self.p(b.0, b.1)],
            false,
            Color32::TRANSPARENT,
            self.stroke,
        ));
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        let r = Rect::from_min_max(self.p(x, y), self.p(x + w, y + h));
        self.painter.rect_stroke(
            r,
            radius * self.scale,
            self.stroke,
            egui::StrokeKind::Middle,
        );
    }
}

/// Paint `icon` centred in `rect` (drawn at the rect's smaller side).
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let scale = size / 24.0;
    let c = Canvas {
        painter,
        origin: rect.center() - vec2(size, size) / 2.0,
        scale,
        stroke: Stroke::new((1.6 * scale).max(1.0), color),
        color,
    };
    match icon {
        Icon::Logo => {
            let thick = Stroke::new(1.8 * scale, color);
            let c2 = Canvas {
                stroke: Stroke::new(1.4 * scale, color),
                ..c
            };
            c2.rect(2.0, 2.0, 20.0, 20.0, 4.0);
            let c3 = Canvas {
                stroke: thick,
                ..c2
            };
            c3.line(&[(6.0, 17.0), (6.0, 7.0), (14.0, 7.0)]);
            c3.quad((14.0, 7.0), (18.0, 7.0), (18.0, 11.0));
            c3.quad((18.0, 11.0), (18.0, 15.0), (14.0, 15.0));
            c3.line(&[(14.0, 15.0), (10.0, 15.0), (10.0, 11.0)]);
            let faint = Canvas {
                stroke: Stroke::new(1.0 * scale, color.gamma_multiply(0.5)),
                ..c3
            };
            faint.line(&[(4.0, 4.0), (9.0, 9.0)]);
            faint.line(&[(20.0, 4.0), (15.0, 9.0)]);
        }
        Icon::Folder => c.closed(&[
            (3.0, 6.0),
            (10.0, 6.0),
            (12.0, 8.0),
            (21.0, 8.0),
            (21.0, 18.0),
            (3.0, 18.0),
        ]),
        Icon::Branch => {
            c.circle(6.0, 6.0, 2.0);
            c.circle(6.0, 18.0, 2.0);
            c.circle(18.0, 12.0, 2.0);
            c.line(&[(6.0, 8.0), (6.0, 16.0)]);
            c.line(&[(8.0, 6.0), (14.0, 6.0), (16.0, 10.0)]);
        }
        Icon::Structure => {
            c.rect(4.0, 4.0, 16.0, 16.0, 0.0);
            c.line(&[(8.0, 9.0), (16.0, 9.0)]);
            c.line(&[(8.0, 13.0), (16.0, 13.0)]);
            c.line(&[(8.0, 17.0), (13.0, 17.0)]);
        }
        Icon::Bookmark => c.closed(&[
            (6.0, 3.0),
            (18.0, 3.0),
            (18.0, 21.0),
            (12.0, 17.0),
            (6.0, 21.0),
        ]),
        Icon::Play => c.filled(&[(7.0, 5.0), (19.0, 12.0), (7.0, 19.0)]),
        Icon::Bug => {
            c.rect(8.0, 6.0, 8.0, 13.0, 4.0);
            c.line(&[(4.0, 13.0), (8.0, 13.0)]);
            c.line(&[(16.0, 13.0), (20.0, 13.0)]);
            c.line(&[(8.0, 4.0), (10.0, 6.0)]);
            c.line(&[(16.0, 4.0), (14.0, 6.0)]);
        }
        Icon::Search => {
            c.circle(11.0, 11.0, 6.0);
            c.line(&[(20.0, 20.0), (15.5, 15.5)]);
        }
        Icon::Stop => c.filled(&[(7.0, 7.0), (17.0, 7.0), (17.0, 17.0), (7.0, 17.0)]),
        Icon::Close => {
            c.line(&[(7.0, 7.0), (17.0, 17.0)]);
            c.line(&[(17.0, 7.0), (7.0, 17.0)]);
        }
        Icon::ChevronRight => c.line(&[(10.0, 7.0), (15.0, 12.0), (10.0, 17.0)]),
        Icon::ChevronDown => c.line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]),
        Icon::Terminal => {
            c.rect(3.0, 5.0, 18.0, 14.0, 2.0);
            c.line(&[(7.0, 10.0), (10.0, 12.5), (7.0, 15.0)]);
            c.line(&[(12.0, 15.0), (16.0, 15.0)]);
        }
        Icon::Problems => {
            c.closed(&[(12.0, 4.0), (21.0, 19.0), (3.0, 19.0)]);
            c.line(&[(12.0, 10.0), (12.0, 14.0)]);
            c.line(&[(12.0, 16.5), (12.0, 16.6)]);
        }
        Icon::Profiler => c.line(&[
            (3.0, 16.0),
            (8.0, 11.0),
            (12.0, 14.0),
            (17.0, 7.0),
            (21.0, 10.0),
        ]),
        Icon::More => {
            for x in [6.0, 12.0, 18.0] {
                painter.circle_filled(c.p(x, 12.0), 1.4 * scale, color);
            }
        }
        Icon::Maximize => c.rect(5.0, 5.0, 14.0, 14.0, 1.0),
        Icon::Minimize => c.line(&[(5.0, 12.0), (19.0, 12.0)]),
        Icon::Plus => {
            c.line(&[(5.0, 12.0), (19.0, 12.0)]);
            c.line(&[(12.0, 5.0), (12.0, 19.0)]);
        }
    }
}

/// Small helper: allocate a square and paint an icon in it.
pub fn icon_rect(center: Pos2, size: f32) -> Rect {
    Rect::from_center_size(center, vec2(size, size))
}
