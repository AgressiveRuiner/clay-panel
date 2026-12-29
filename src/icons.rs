//! Знаки разделов: светлая линия и одна терракотовая деталь. Рисуются в сетке 24×24.

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

use crate::catalog::Icon;

struct Pen<'a> {
    p: &'a Painter,
    at: Rect,
    k: f32,
}

impl Pen<'_> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.at.min + eframe::egui::vec2(x, y) * self.k
    }

    fn stroke(&self, c: Color32) -> Stroke {
        Stroke::new((1.7 * self.k).max(1.2), c)
    }

    fn line(&self, points: &[(f32, f32)], c: Color32) {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.pt(x, y)).collect();
        // Круглые концы: сама линия egui их не рисует.
        for end in [points[0], points[points.len() - 1]] {
            self.p.circle_filled(end, self.stroke(c).width / 2.0, c);
        }
        self.p.add(Shape::line(points, self.stroke(c)));
    }

    /// Дуга в градусах, 0 справа, по часовой стрелке.
    fn arc(&self, (x, y): (f32, f32), r: f32, from: f32, to: f32, c: Color32) {
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|i| (from + (to - from) * i as f32 / 24.0).to_radians())
            .map(|a| (x + r * a.cos(), y + r * a.sin()))
            .collect();
        self.line(&points, c);
    }

    fn ring(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_stroke(self.pt(x, y), r * self.k, self.stroke(c));
    }

    fn dot(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_filled(self.pt(x, y), r * self.k, c);
    }

    fn area(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.pt(x, y), self.pt(x + w, y + h))
    }

    fn corner(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.k).round() as u8)
    }

    fn frame(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) {
        self.p.rect_stroke(self.area(x, y, w, h), self.corner(r), self.stroke(c), StrokeKind::Middle);
    }

    fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) {
        self.p.rect_filled(self.area(x, y, w, h), self.corner(r), c);
    }
}

pub fn draw(p: &Painter, at: Rect, icon: Icon, ink: Color32, accent: Color32) {
    let d = Pen { p, at, k: at.width() / 24.0 };
    match icon {
        Icon::Home => {
            d.line(&[(3.5, 11.5), (12.0, 4.0), (20.5, 11.5)], ink);
            d.line(&[(6.0, 10.0), (6.0, 20.0), (18.0, 20.0), (18.0, 10.0)], ink);
            d.fill(10.2, 14.0, 3.6, 6.0, 0.8, accent);
        }
        Icon::Shield => {
            let left = [(12.0, 3.0), (8.6, 4.9), (4.8, 5.8), (4.8, 11.5), (6.0, 15.4), (8.4, 18.6), (12.0, 21.0)];
            let right = left.map(|(x, y)| (24.0 - x, y));
            d.line(&left, ink);
            d.line(&right, ink);
            d.line(&[(8.6, 12.0), (11.1, 14.5), (15.6, 9.6)], accent);
        }
        Icon::Network => {
            d.arc((12.0, 18.5), 13.0, 226.0, 314.0, ink);
            d.arc((12.0, 18.5), 8.0, 226.0, 314.0, ink);
            d.dot(12.0, 17.6, 2.4, accent);
        }
        Icon::Printer => {
            d.line(&[(7.0, 8.0), (7.0, 3.5), (17.0, 3.5), (17.0, 8.0)], ink);
            d.line(&[(7.0, 17.0), (3.5, 17.0), (3.5, 8.0), (20.5, 8.0), (20.5, 17.0), (17.0, 17.0)], ink);
            d.fill(7.0, 13.2, 10.0, 7.6, 1.0, accent);
        }
        Icon::Programs => {
            d.frame(4.0, 4.0, 6.5, 6.5, 1.6, ink);
            d.frame(4.0, 13.5, 6.5, 6.5, 1.6, ink);
            d.frame(13.5, 13.5, 6.5, 6.5, 1.6, ink);
            d.fill(12.8, 3.2, 8.0, 8.0, 2.2, accent);
        }
        Icon::Person => {
            d.dot(12.0, 7.6, 4.0, accent);
            d.arc((12.0, 21.0), 7.6, 180.0, 360.0, ink);
            d.line(&[(4.4, 21.0), (19.6, 21.0)], ink);
        }
        Icon::Palette => {
            // Полукруг заливаем веером: он выпуклый.
            let half = (0..=24).map(|i| (-90.0 + 180.0 * i as f32 / 24.0f32).to_radians());
            let points = half.map(|a| d.pt(12.0 + 8.5 * a.cos(), 12.0 + 8.5 * a.sin())).collect();
            d.p.add(Shape::convex_polygon(points, accent, Stroke::NONE));
            d.ring(12.0, 12.0, 8.5, ink);
        }
        Icon::Clock => {
            d.ring(12.0, 12.0, 8.7, ink);
            d.line(&[(12.0, 7.2), (12.0, 12.0), (15.4, 14.2)], accent);
        }
        Icon::Access => {
            d.dot(12.0, 4.6, 2.3, accent);
            d.line(&[(4.8, 8.6), (9.6, 9.9), (14.4, 9.9), (19.2, 8.6)], ink);
            d.line(&[(9.6, 9.9), (9.6, 14.0), (7.6, 20.6)], ink);
            d.line(&[(14.4, 9.9), (14.4, 14.0), (16.4, 20.6)], ink);
            d.line(&[(9.6, 14.0), (14.4, 14.0)], ink);
        }
        Icon::Extra => {
            d.frame(4.0, 4.0, 16.0, 16.0, 3.4, ink);
            d.line(&[(12.0, 8.4), (12.0, 15.6)], accent);
            d.line(&[(8.4, 12.0), (15.6, 12.0)], accent);
        }
    }
}

/// Щит у пунктов, которые откроются с правами администратора.
pub fn admin(p: &Painter, at: Rect, ink: Color32) {
    let d = Pen { p, at, k: at.width() / 24.0 };
    let left = [(12.0, 3.0), (4.8, 5.8), (4.8, 11.5), (6.6, 16.6), (12.0, 21.0)];
    d.line(&left, ink);
    d.line(&left.map(|(x, y)| (24.0 - x, y)), ink);
}
