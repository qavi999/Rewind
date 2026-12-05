use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Film,
    Video,
    Volume,
    Keyboard,
    Sliders,
    Search,
    Folder,
    Play,
    Scissors,
    Trash,
    Check,
    Close,
    Minimize,
    Sun,
    Moon,
    Pause,
    RecordDot,
    Cloud,
    CloudUpload,
    CloudCheck,
}

pub fn draw_icon(painter: &Painter, center: Pos2, size: f32, kind: IconKind, color: Color32) {
    let s = size / 24.0;
    let p = |x: f32, y: f32| Pos2::new(center.x + (x - 12.0) * s, center.y + (y - 12.0) * s);
    let sw = (1.65 * s).max(1.2);
    let stroke = Stroke::new(sw, color);

    match kind {
        IconKind::Film => {
            let r = Rect::from_min_max(p(3.0, 4.0), p(21.0, 20.0));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            painter.line_segment([p(7.5, 4.0), p(7.5, 20.0)], stroke);
            painter.line_segment([p(16.5, 4.0), p(16.5, 20.0)], stroke);
            painter.line_segment([p(3.0, 12.0), p(21.0, 12.0)], stroke);
            painter.line_segment([p(3.0, 8.0), p(7.5, 8.0)], stroke);
            painter.line_segment([p(3.0, 16.0), p(7.5, 16.0)], stroke);
            painter.line_segment([p(16.5, 8.0), p(21.0, 8.0)], stroke);
            painter.line_segment([p(16.5, 16.0), p(21.0, 16.0)], stroke);
        }
        IconKind::Video => {
            let body = Rect::from_min_max(p(2.5, 6.0), p(15.5, 18.0));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            let pts = vec![p(15.5, 10.5), p(21.5, 7.0), p(21.5, 17.0), p(15.5, 13.5)];
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Volume => {
            let speaker = vec![
                p(3.5, 9.5),
                p(7.5, 9.5),
                p(12.0, 5.5),
                p(12.0, 18.5),
                p(7.5, 14.5),
                p(3.5, 14.5),
            ];
            painter.add(Shape::closed_line(speaker, stroke));
            painter.line_segment([p(15.5, 9.0), p(16.8, 12.0)], stroke);
            painter.line_segment([p(16.8, 12.0), p(15.5, 15.0)], stroke);
            painter.line_segment([p(18.5, 6.8), p(20.2, 12.0)], stroke);
            painter.line_segment([p(20.2, 12.0), p(18.5, 17.2)], stroke);
        }
        IconKind::Keyboard => {
            let outer = Rect::from_min_max(p(2.0, 5.5), p(22.0, 18.5));
            painter.rect_stroke(outer, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            for (x1, x2) in [(6.0, 7.5), (10.0, 11.5), (14.0, 15.5), (18.0, 18.8)] {
                painter.line_segment([p(x1, 9.5), p(x2, 9.5)], stroke);
                painter.line_segment([p(x1, 12.5), p(x2, 12.5)], stroke);
            }
            painter.line_segment([p(7.5, 15.5), p(16.5, 15.5)], stroke);
        }
        IconKind::Sliders => {
            for (y, kx) in [(6.5, 9.5), (12.0, 15.5), (17.5, 8.0)] {
                painter.line_segment([p(3.0, y), p(21.0, y)], stroke);
                painter.circle_filled(p(kx, y), 2.1 * s, color);
            }
        }
        IconKind::Search => {
            painter.circle_stroke(p(10.5, 10.5), 6.2 * s, stroke);
            painter.line_segment([p(15.2, 15.2), p(20.5, 20.5)], stroke);
        }
        IconKind::Folder => {
            let pts = vec![
                p(3.0, 6.0),
                p(9.5, 6.0),
                p(11.5, 8.5),
                p(21.0, 8.5),
                p(21.0, 19.0),
                p(3.0, 19.0),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Play => {
            let tri = vec![p(7.5, 5.5), p(19.0, 12.0), p(7.5, 18.5)];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        IconKind::Scissors => {
            painter.circle_stroke(p(6.5, 6.5), 2.6 * s, stroke);
            painter.circle_stroke(p(6.5, 17.5), 2.6 * s, stroke);
            painter.line_segment([p(8.8, 8.4), p(20.0, 18.5)], stroke);
            painter.line_segment([p(8.8, 15.6), p(20.0, 5.5)], stroke);
        }
        IconKind::Trash => {
            painter.line_segment([p(4.0, 6.5), p(20.0, 6.5)], stroke);
            painter.line_segment([p(9.0, 6.5), p(9.5, 4.0)], stroke);
            painter.line_segment([p(9.5, 4.0), p(14.5, 4.0)], stroke);
            painter.line_segment([p(14.5, 4.0), p(15.0, 6.5)], stroke);
            let body = Rect::from_min_max(p(6.0, 6.5), p(18.0, 20.0));
            painter.rect_stroke(body, CornerRadius::same(1), stroke, egui::StrokeKind::Middle);
            painter.line_segment([p(10.0, 10.0), p(10.0, 16.8)], stroke);
            painter.line_segment([p(14.0, 10.0), p(14.0, 16.8)], stroke);
        }
        IconKind::Check => {
            painter.line_segment([p(4.5, 12.5), p(9.5, 17.5)], stroke);
            painter.line_segment([p(9.5, 17.5), p(19.5, 7.0)], stroke);
        }
        IconKind::Close => {
            painter.line_segment([p(6.0, 6.0), p(18.0, 18.0)], stroke);
            painter.line_segment([p(18.0, 6.0), p(6.0, 18.0)], stroke);
        }
        IconKind::Minimize => {
            painter.line_segment([p(5.5, 12.5), p(18.5, 12.5)], stroke);
        }
        IconKind::Sun => {
            painter.circle_stroke(center, 4.2 * s, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * (6.8 * s), center + dir * (9.5 * s)],
                    stroke,
                );
            }
        }
        IconKind::Moon => {
            let mut pts = Vec::with_capacity(20);
            let outer_c = p(12.2, 12.2);
            let outer_r = 7.4 * s;
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let a = -0.40 * std::f32::consts::PI - t * (1.20 * std::f32::consts::PI);
                pts.push(outer_c + Vec2::new(a.cos(), a.sin()) * outer_r);
            }
            let inner_c = p(15.6, 9.2);
            let inner_r = 6.2 * s;
            for i in 0..=8 {
                let t = i as f32 / 8.0;
                let a = 0.68 * std::f32::consts::PI + t * (0.64 * std::f32::consts::PI);
                pts.push(inner_c + Vec2::new(a.cos(), a.sin()) * inner_r);
            }
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Pause => {
            let b1 = Rect::from_min_max(p(6.5, 5.5), p(9.5, 18.5));
            let b2 = Rect::from_min_max(p(14.5, 5.5), p(17.5, 18.5));
            painter.rect_filled(b1, CornerRadius::same(1), color);
            painter.rect_filled(b2, CornerRadius::same(1), color);
        }
        IconKind::RecordDot => {
            painter.circle_stroke(center, 7.5 * s, stroke);
            painter.circle_filled(center, 3.6 * s, color);
        }
        IconKind::Cloud => {
            let outline = [
                p(6.5, 17.5),
                p(4.0, 16.6),
                p(3.2, 13.8),
                p(4.8, 11.4),
                p(7.5, 10.8),
                p(9.0, 7.4),
                p(12.6, 6.4),
                p(15.8, 8.0),
                p(16.8, 10.6),
                p(19.6, 11.2),
                p(20.8, 13.8),
                p(19.8, 16.6),
                p(17.5, 17.5),
            ];
            painter.add(Shape::closed_line(outline.to_vec(), stroke));
        }
        IconKind::CloudUpload => {
            let outline = [
                p(8.2, 17.2),
                p(5.2, 17.2),
                p(3.2, 14.8),
                p(4.0, 11.8),
                p(6.8, 10.6),
                p(8.5, 6.8),
                p(12.5, 5.8),
                p(15.8, 7.5),
                p(16.8, 10.4),
                p(19.8, 11.2),
                p(20.8, 14.2),
                p(18.8, 17.2),
                p(15.8, 17.2),
            ];
            painter.add(Shape::line(outline.to_vec(), stroke));
            painter.line_segment([p(12.0, 19.5), p(12.0, 11.5)], stroke);
            painter.line_segment([p(9.2, 14.2), p(12.0, 11.3)], stroke);
            painter.line_segment([p(14.8, 14.2), p(12.0, 11.3)], stroke);
        }
        IconKind::CloudCheck => {
            let outline = [
                p(7.5, 17.2),
                p(4.8, 17.2),
                p(3.2, 14.6),
                p(4.2, 11.6),
                p(7.0, 10.6),
                p(8.8, 6.8),
                p(12.6, 5.8),
                p(15.8, 7.6),
                p(16.8, 10.5),
                p(19.8, 11.3),
                p(20.8, 14.2),
                p(18.8, 17.2),
                p(16.2, 17.2),
            ];
            painter.add(Shape::line(outline.to_vec(), stroke));
            painter.line_segment([p(9.0, 15.2), p(11.3, 17.6)], stroke);
            painter.line_segment([p(11.3, 17.6), p(15.6, 12.8)], stroke);
        }
    }
}
