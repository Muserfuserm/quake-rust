use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Rocket,
    Flash,
    Cart,
    Brush,
    Settings,
    Person,
    Search,
    Sparkles,
    Back,
    Close,
    Check,
    Plus,
    Minus,
    Trash,
    Heart,
    HeartOutline,
    Share,
    Calendar,
    Location,
    Thermometer,
    Leaf,
    Star,
    Water,
    Shield,
    Copy,
    Mail,
    Key,
    Lock,
    Bell,
    Language,
    Globe,
    Wallet,
    Card,
    Cash,
    TrendingDown,
    ArrowUp,
    ArrowDown,
    ChevronRight,
    Menu,
    Pulse,
    Timer,
    CheckCircle,
    CloseCircle,
    Analytics,
    Camera,
    Logout,
    Pencil,
    Sun,
    Moon,
    Layers,
    Diamond,
    Send,
    Warning,
    Flask,
    Barcode,
    Clock,
    Receipt,
    Bitcoin,
    Bank,
    Gift,
    Info,
}

/// Crisp anti-aliased vector icon painter — zero icon-font bloat, scales cleanly at any DPR.
pub fn paint_icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.42;
    let sw = (size * 0.09).clamp(1.2, 2.8);
    let st = Stroke::new(sw, color);
    let p = |dx: f32, dy: f32| pos2(center.x + dx * r, center.y + dy * r);

    match icon {
        Icon::Home => {
            painter.add(Shape::line(vec![p(-0.95, -0.05), p(0.0, -0.9), p(0.95, -0.05)], st));
            painter.add(Shape::line(
                vec![p(-0.68, -0.15), p(-0.68, 0.85), p(0.68, 0.85), p(0.68, -0.15)],
                st,
            ));
            painter.rect_stroke(
                Rect::from_min_max(p(-0.22, 0.22), p(0.22, 0.85)),
                2.0,
                st,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Rocket => {
            painter.add(Shape::closed_line(
                vec![p(0.0, -0.95), p(0.45, -0.2), p(0.42, 0.55), p(-0.42, 0.55), p(-0.45, -0.2)],
                st,
            ));
            painter.circle_stroke(p(0.0, -0.15), r * 0.2, st);
            painter.line_segment([p(-0.42, 0.35), p(-0.85, 0.72)], st);
            painter.line_segment([p(0.42, 0.35), p(0.85, 0.72)], st);
            painter.line_segment([p(-0.18, 0.58), p(0.0, 0.95)], st);
            painter.line_segment([p(0.18, 0.58), p(0.0, 0.95)], st);
        }
        Icon::Flash => {
            let pts = vec![
                p(0.15, -0.98),
                p(-0.58, 0.12),
                p(-0.02, 0.12),
                p(-0.18, 0.98),
                p(0.62, -0.16),
                p(0.06, -0.16),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Cart => {
            painter.add(Shape::line(
                vec![p(-0.98, -0.78), p(-0.62, -0.78), p(-0.35, 0.35), p(0.75, 0.35), p(0.95, -0.45), p(-0.52, -0.45)],
                st,
            ));
            painter.circle_filled(p(-0.22, 0.78), r * 0.16, color);
            painter.circle_filled(p(0.62, 0.78), r * 0.16, color);
        }
        Icon::Brush => {
            painter.line_segment([p(-0.65, 0.75), p(0.55, -0.65)], Stroke::new(sw * 1.4, color));
            painter.add(Shape::convex_polygon(
                vec![p(0.42, -0.48), p(0.85, -0.88), p(0.92, -0.45), p(0.62, -0.25)],
                color,
                Stroke::NONE,
            ));
            painter.circle_filled(p(-0.72, 0.78), r * 0.24, color);
        }
        Icon::Settings => {
            painter.circle_stroke(center, r * 0.42, st);
            painter.circle_stroke(center, r * 0.72, st);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let a1 = pos2(center.x + a.cos() * r * 0.72, center.y + a.sin() * r * 0.72);
                let a2 = pos2(center.x + a.cos() * r * 1.0, center.y + a.sin() * r * 1.0);
                painter.line_segment([a1, a2], Stroke::new(sw * 1.3, color));
            }
        }
        Icon::Person => {
            painter.circle_filled(p(0.0, -0.42), r * 0.38, color);
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = std::f32::consts::PI + (i as f32 / 10.0) * std::f32::consts::PI;
                    pos2(center.x + t.cos() * r * 0.78, center.y + r * 0.85 + t.sin() * r * 0.58)
                })
                .collect();
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Search => {
            painter.circle_stroke(p(-0.14, -0.14), r * 0.62, st);
            painter.line_segment([p(0.32, 0.32), p(0.88, 0.88)], Stroke::new(sw * 1.25, color));
        }
        Icon::Sparkles => {
            let draw_star = |c: Pos2, rad: f32| {
                let pts = vec![
                    pos2(c.x, c.y - rad),
                    pos2(c.x + rad * 0.28, c.y - rad * 0.28),
                    pos2(c.x + rad, c.y),
                    pos2(c.x + rad * 0.28, c.y + rad * 0.28),
                    pos2(c.x, c.y + rad),
                    pos2(c.x - rad * 0.28, c.y + rad * 0.28),
                    pos2(c.x - rad, c.y),
                    pos2(c.x - rad * 0.28, c.y - rad * 0.28),
                ];
                painter.add(Shape::line(
                    [pts.as_slice(), &[pts[0]]].concat(),
                    Stroke::new(sw * 0.9, color),
                ));
                painter.circle_filled(c, rad * 0.22, color);
            };
            draw_star(p(-0.08, 0.08), r * 0.82);
            draw_star(p(0.65, -0.65), r * 0.35);
        }
        Icon::Back => {
            painter.line_segment([p(-0.68, 0.0), p(0.75, 0.0)], st);
            painter.add(Shape::line(vec![p(-0.12, -0.62), p(-0.74, 0.0), p(-0.12, 0.62)], st));
        }
        Icon::Close => {
            painter.line_segment([p(-0.65, -0.65), p(0.65, 0.65)], st);
            painter.line_segment([p(0.65, -0.65), p(-0.65, 0.65)], st);
        }
        Icon::Check => {
            painter.add(Shape::line(vec![p(-0.72, 0.05), p(-0.18, 0.58), p(0.78, -0.52)], Stroke::new(sw * 1.25, color)));
        }
        Icon::Plus => {
            painter.line_segment([p(-0.72, 0.0), p(0.72, 0.0)], st);
            painter.line_segment([p(0.0, -0.72), p(0.0, 0.72)], st);
        }
        Icon::Minus => {
            painter.line_segment([p(-0.72, 0.0), p(0.72, 0.0)], st);
        }
        Icon::Trash => {
            painter.line_segment([p(-0.75, -0.52), p(0.75, -0.52)], st);
            painter.line_segment([p(-0.28, -0.82), p(0.28, -0.82)], st);
            painter.add(Shape::line(vec![p(-0.56, -0.5), p(-0.45, 0.8), p(0.45, 0.8), p(0.56, -0.5)], st));
            painter.line_segment([p(-0.16, -0.2), p(-0.14, 0.5)], st);
            painter.line_segment([p(0.16, -0.2), p(0.14, 0.5)], st);
        }
        Icon::Heart => {
            painter.circle_filled(p(-0.4, -0.28), r * 0.44, color);
            painter.circle_filled(p(0.4, -0.28), r * 0.44, color);
            painter.add(Shape::convex_polygon(vec![p(-0.82, -0.15), p(0.82, -0.15), p(0.0, 0.82)], color, Stroke::NONE));
        }
        Icon::HeartOutline => {
            painter.add(Shape::line(
                vec![
                    p(0.0, 0.82),
                    p(-0.78, 0.05),
                    p(-0.78, -0.4),
                    p(-0.42, -0.7),
                    p(0.0, -0.35),
                    p(0.42, -0.7),
                    p(0.78, -0.4),
                    p(0.78, 0.05),
                    p(0.0, 0.82),
                ],
                st,
            ));
        }
        Icon::Share => {
            painter.circle_filled(p(-0.62, 0.0), r * 0.22, color);
            painter.circle_filled(p(0.6, -0.62), r * 0.22, color);
            painter.circle_filled(p(0.6, 0.62), r * 0.22, color);
            painter.line_segment([p(-0.45, -0.1), p(0.42, -0.54)], st);
            painter.line_segment([p(-0.45, 0.1), p(0.42, 0.54)], st);
        }
        Icon::Calendar => {
            painter.rect_stroke(Rect::from_min_max(p(-0.8, -0.55), p(0.8, 0.82)), 3.0, st, egui::StrokeKind::Inside);
            painter.line_segment([p(-0.8, -0.12), p(0.8, -0.12)], st);
            painter.line_segment([p(-0.42, -0.82), p(-0.42, -0.38)], st);
            painter.line_segment([p(0.42, -0.82), p(0.42, -0.38)], st);
        }
        Icon::Location => {
            painter.circle_stroke(p(0.0, -0.25), r * 0.52, st);
            painter.circle_filled(p(0.0, -0.25), r * 0.18, color);
            painter.add(Shape::line(vec![p(-0.42, 0.12), p(0.0, 0.9), p(0.42, 0.12)], st));
        }
        Icon::Thermometer => {
            painter.circle_filled(p(0.0, 0.58), r * 0.34, color);
            painter.rect_stroke(Rect::from_min_max(p(-0.22, -0.88), p(0.22, 0.42)), 4.0, st, egui::StrokeKind::Inside);
            painter.line_segment([p(0.0, -0.18), p(0.0, 0.48)], Stroke::new(sw * 1.1, color));
        }
        Icon::Leaf => {
            painter.add(Shape::closed_line(
                vec![p(-0.72, 0.65), p(-0.68, -0.18), p(0.0, -0.78), p(0.8, -0.78), p(0.7, 0.15), p(0.05, 0.72)],
                st,
            ));
            painter.line_segment([p(-0.62, 0.58), p(0.55, -0.52)], st);
        }
        Icon::Star => {
            let mut pts = Vec::with_capacity(11);
            for i in 0..11 {
                let rad = if i % 2 == 0 { r * 0.95 } else { r * 0.42 };
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::TAU / 10.0;
                pts.push(pos2(center.x + a.cos() * rad, center.y + a.sin() * rad));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::Water => {
            painter.add(Shape::closed_line(
                vec![p(0.0, -0.9), p(0.68, 0.15), p(0.52, 0.7), p(0.0, 0.9), p(-0.52, 0.7), p(-0.68, 0.15)],
                st,
            ));
        }
        Icon::Shield => {
            painter.add(Shape::closed_line(
                vec![p(0.0, -0.92), p(0.78, -0.55), p(0.68, 0.25), p(0.0, 0.92), p(-0.68, 0.25), p(-0.78, -0.55)],
                st,
            ));
            painter.add(Shape::line(vec![p(-0.32, 0.02), p(-0.08, 0.28), p(0.38, -0.25)], st));
        }
        Icon::Copy => {
            painter.rect_stroke(Rect::from_min_max(p(-0.35, -0.78), p(0.72, 0.45)), 2.5, st, egui::StrokeKind::Inside);
            painter.rect_stroke(Rect::from_min_max(p(-0.72, -0.4), p(0.35, 0.8)), 2.5, st, egui::StrokeKind::Inside);
        }
        Icon::Mail => {
            painter.rect_stroke(Rect::from_min_max(p(-0.88, -0.58), p(0.88, 0.58)), 3.0, st, egui::StrokeKind::Inside);
            painter.add(Shape::line(vec![p(-0.85, -0.52), p(0.0, 0.14), p(0.85, -0.52)], st));
        }
        Icon::Key => {
            painter.circle_stroke(p(-0.42, 0.0), r * 0.44, st);
            painter.line_segment([p(0.02, 0.0), p(0.88, 0.0)], st);
            painter.line_segment([p(0.55, 0.0), p(0.55, 0.4)], st);
            painter.line_segment([p(0.82, 0.0), p(0.82, 0.4)], st);
        }
        Icon::Lock => {
            painter.rect_stroke(Rect::from_min_max(p(-0.66, -0.05), p(0.66, 0.82)), 3.0, st, egui::StrokeKind::Inside);
            painter.add(Shape::line(vec![p(-0.38, -0.05), p(-0.38, -0.5), p(0.0, -0.82), p(0.38, -0.5), p(0.38, -0.05)], st));
            painter.circle_filled(p(0.0, 0.36), r * 0.14, color);
        }
        Icon::Bell => {
            painter.add(Shape::closed_line(
                vec![p(0.0, -0.86), p(0.5, -0.48), p(0.62, 0.25), p(0.82, 0.52), p(-0.82, 0.52), p(-0.62, 0.25), p(-0.5, -0.48)],
                st,
            ));
            painter.circle_filled(p(0.0, 0.78), r * 0.18, color);
        }
        Icon::Language => {
            painter.circle_stroke(center, r * 0.82, st);
            painter.line_segment([p(-0.82, 0.0), p(0.82, 0.0)], st);
            painter.line_segment([p(0.0, -0.82), p(0.0, 0.82)], st);
            painter.rect_stroke(Rect::from_center_size(center, Vec2::new(r * 0.8, r * 1.62)), r * 0.4, st, egui::StrokeKind::Inside);
        }
        Icon::Globe => {
            painter.circle_stroke(center, r * 0.82, st);
            painter.line_segment([p(-0.82, 0.0), p(0.82, 0.0)], st);
            painter.line_segment([p(-0.62, -0.45), p(0.62, -0.45)], st);
            painter.line_segment([p(-0.62, 0.45), p(0.62, 0.45)], st);
        }
        Icon::Wallet => {
            painter.rect_stroke(Rect::from_min_max(p(-0.85, -0.58), p(0.85, 0.65)), 3.0, st, egui::StrokeKind::Inside);
            painter.rect_stroke(Rect::from_min_max(p(0.22, -0.14), p(0.85, 0.26)), 2.0, st, egui::StrokeKind::Inside);
            painter.circle_filled(p(0.5, 0.06), r * 0.1, color);
        }
        Icon::Card => {
            painter.rect_stroke(Rect::from_min_max(p(-0.88, -0.58), p(0.88, 0.58)), 3.0, st, egui::StrokeKind::Inside);
            painter.line_segment([p(-0.88, -0.18), p(0.88, -0.18)], Stroke::new(sw * 1.6, color));
            painter.line_segment([p(-0.56, 0.25), p(-0.1, 0.25)], st);
        }
        Icon::Cash => {
            painter.rect_stroke(Rect::from_min_max(p(-0.88, -0.54), p(0.88, 0.54)), 3.0, st, egui::StrokeKind::Inside);
            painter.circle_stroke(center, r * 0.26, st);
        }
        Icon::TrendingDown => {
            painter.add(Shape::line(vec![p(-0.88, -0.48), p(-0.22, 0.18), p(0.22, -0.12), p(0.85, 0.55)], st));
            painter.add(Shape::line(vec![p(0.45, 0.55), p(0.85, 0.55), p(0.85, 0.15)], st));
        }
        Icon::ArrowUp => {
            painter.line_segment([p(0.0, 0.78), p(0.0, -0.72)], st);
            painter.add(Shape::line(vec![p(-0.55, -0.18), p(0.0, -0.78), p(0.55, -0.18)], st));
        }
        Icon::ArrowDown => {
            painter.line_segment([p(0.0, -0.78), p(0.0, 0.72)], st);
            painter.add(Shape::line(vec![p(-0.55, 0.18), p(0.0, 0.78), p(0.55, 0.18)], st));
        }
        Icon::ChevronRight => {
            painter.add(Shape::line(vec![p(-0.28, -0.62), p(0.38, 0.0), p(-0.28, 0.62)], st));
        }
        Icon::Menu => {
            painter.line_segment([p(-0.72, -0.5), p(0.72, -0.5)], st);
            painter.line_segment([p(-0.72, 0.0), p(0.72, 0.0)], st);
            painter.line_segment([p(-0.72, 0.5), p(0.72, 0.5)], st);
        }
        Icon::Pulse => {
            painter.add(Shape::line(
                vec![p(-0.92, 0.0), p(-0.45, 0.0), p(-0.2, -0.78), p(0.18, 0.78), p(0.45, 0.0), p(0.92, 0.0)],
                st,
            ));
        }
        Icon::Timer => {
            painter.circle_stroke(p(0.0, 0.12), r * 0.72, st);
            painter.line_segment([p(-0.28, -0.82), p(0.28, -0.82)], st);
            painter.line_segment([p(0.0, 0.12), p(0.0, -0.32)], st);
            painter.line_segment([p(0.0, 0.12), p(0.32, 0.28)], st);
        }
        Icon::CheckCircle => {
            painter.circle_stroke(center, r * 0.86, st);
            painter.add(Shape::line(vec![p(-0.42, 0.02), p(-0.1, 0.36), p(0.46, -0.28)], st));
        }
        Icon::CloseCircle => {
            painter.circle_stroke(center, r * 0.86, st);
            painter.line_segment([p(-0.35, -0.35), p(0.35, 0.35)], st);
            painter.line_segment([p(0.35, -0.35), p(-0.35, 0.35)], st);
        }
        Icon::Analytics => {
            painter.line_segment([p(-0.82, 0.78), p(0.82, 0.78)], st);
            painter.line_segment([p(-0.5, 0.78), p(-0.5, 0.05)], Stroke::new(sw * 1.8, color));
            painter.line_segment([p(0.0, 0.78), p(0.0, -0.62)], Stroke::new(sw * 1.8, color));
            painter.line_segment([p(0.5, 0.78), p(0.5, -0.22)], Stroke::new(sw * 1.8, color));
        }
        Icon::Camera => {
            painter.rect_stroke(Rect::from_min_max(p(-0.85, -0.45), p(0.85, 0.65)), 3.0, st, egui::StrokeKind::Inside);
            painter.add(Shape::line(vec![p(-0.38, -0.45), p(-0.22, -0.75), p(0.22, -0.75), p(0.38, -0.45)], st));
            painter.circle_stroke(p(0.0, 0.1), r * 0.32, st);
        }
        Icon::Logout => {
            painter.add(Shape::line(vec![p(-0.12, -0.78), p(-0.78, -0.78), p(-0.78, 0.78), p(-0.12, 0.78)], st));
            painter.line_segment([p(-0.25, 0.0), p(0.75, 0.0)], st);
            painter.add(Shape::line(vec![p(0.32, -0.42), p(0.78, 0.0), p(0.32, 0.42)], st));
        }
        Icon::Pencil => {
            painter.add(Shape::closed_line(
                vec![p(-0.75, 0.75), p(-0.25, 0.65), p(0.75, -0.35), p(0.35, -0.75), p(-0.65, 0.25)],
                st,
            ));
        }
        Icon::Sun => {
            painter.circle_stroke(center, r * 0.38, st);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                painter.line_segment(
                    [
                        pos2(center.x + a.cos() * r * 0.62, center.y + a.sin() * r * 0.62),
                        pos2(center.x + a.cos() * r * 0.94, center.y + a.sin() * r * 0.94),
                    ],
                    st,
                );
            }
        }
        Icon::Moon => {
            painter.circle_filled(center, r * 0.74, color);
            // Cutout ring simulated via crescent stroke outline fallback
            painter.circle_stroke(p(0.32, -0.25), r * 0.56, Stroke::new(sw, Color32::from_rgba_unmultiplied(0, 0, 0, 0)));
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = 0.55 + (i as f32 / 16.0) * 5.1;
                    pos2(center.x + a.cos() * r * 0.74, center.y + a.sin() * r * 0.74)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(sw * 1.1, color)));
        }
        Icon::Layers => {
            painter.add(Shape::closed_line(vec![p(0.0, -0.82), p(0.86, -0.32), p(0.0, 0.16), p(-0.86, -0.32)], st));
            painter.add(Shape::line(vec![p(-0.86, 0.18), p(0.0, 0.66), p(0.86, 0.18)], st));
        }
        Icon::Diamond => {
            painter.add(Shape::closed_line(vec![p(-0.55, -0.68), p(0.55, -0.68), p(0.92, -0.15), p(0.0, 0.85), p(-0.92, -0.15)], st));
        }
        Icon::Send => {
            painter.add(Shape::convex_polygon(vec![p(-0.82, -0.78), p(0.9, 0.0), p(-0.82, 0.78), p(-0.42, 0.0)], color, Stroke::NONE));
        }
        Icon::Warning => {
            painter.add(Shape::closed_line(vec![p(0.0, -0.82), p(0.88, 0.78), p(-0.88, 0.78)], st));
            painter.line_segment([p(0.0, -0.25), p(0.0, 0.28)], st);
            painter.circle_filled(p(0.0, 0.52), r * 0.1, color);
        }
        Icon::Flask => {
            painter.add(Shape::closed_line(
                vec![p(-0.28, -0.82), p(0.28, -0.82), p(0.28, -0.2), p(0.78, 0.8), p(-0.78, 0.8), p(-0.28, -0.2)],
                st,
            ));
            painter.line_segment([p(-0.5, 0.35), p(0.5, 0.35)], st);
        }
        Icon::Barcode => {
            for (x, w) in [(-0.75, 1.5), (-0.42, 2.5), (-0.05, 1.2), (0.28, 2.8), (0.68, 1.4)] {
                painter.line_segment([p(x, -0.62), p(x, 0.62)], Stroke::new(w, color));
            }
        }
        Icon::Clock => {
            painter.circle_stroke(center, r * 0.82, st);
            painter.line_segment([center, p(0.0, -0.45)], st);
            painter.line_segment([center, p(0.4, 0.12)], st);
        }
        Icon::Receipt => {
            painter.rect_stroke(Rect::from_min_max(p(-0.68, -0.82), p(0.68, 0.82)), 2.5, st, egui::StrokeKind::Inside);
            painter.line_segment([p(-0.4, -0.35), p(0.4, -0.35)], st);
            painter.line_segment([p(-0.4, 0.05), p(0.4, 0.05)], st);
            painter.line_segment([p(-0.4, 0.45), p(0.18, 0.45)], st);
        }
        Icon::Bitcoin => {
            painter.circle_stroke(center, r * 0.84, st);
            painter.line_segment([p(-0.18, -0.58), p(-0.18, 0.58)], st);
            painter.add(Shape::line(vec![p(-0.22, -0.45), p(0.26, -0.45), p(0.32, -0.1), p(-0.22, 0.0)], st));
            painter.add(Shape::line(vec![p(-0.22, 0.0), p(0.35, 0.05), p(0.35, 0.42), p(-0.22, 0.45)], st));
        }
        Icon::Bank => {
            painter.add(Shape::closed_line(vec![p(0.0, -0.86), p(0.88, -0.32), p(-0.88, -0.32)], st));
            painter.line_segment([p(-0.82, 0.78), p(0.82, 0.78)], st);
            for x in [-0.52, 0.0, 0.52] {
                painter.line_segment([p(x, -0.22), p(x, 0.72)], st);
            }
        }
        Icon::Gift => {
            painter.rect_stroke(Rect::from_min_max(p(-0.78, -0.28), p(0.78, 0.82)), 2.5, st, egui::StrokeKind::Inside);
            painter.line_segment([p(-0.88, -0.28), p(0.88, -0.28)], st);
            painter.line_segment([p(0.0, -0.28), p(0.0, 0.82)], st);
            painter.circle_stroke(p(-0.26, -0.55), r * 0.25, st);
            painter.circle_stroke(p(0.26, -0.55), r * 0.25, st);
        }
        Icon::Info => {
            painter.circle_stroke(center, r * 0.84, st);
            painter.circle_filled(p(0.0, -0.38), r * 0.12, color);
            painter.line_segment([p(0.0, -0.05), p(0.0, 0.48)], st);
        }
    }
}
