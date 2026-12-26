use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Mesh, Painter, Rect, Response, RichText,
    Sense, Shape, Stroke, Ui, pos2, vec2,
};

use crate::data::UiStyle;
use crate::formatters::{format_card_expiry, format_card_number};
use crate::image_loader::ImageLoader;
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn bold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(bold_font(size)).color(color)
}

pub fn set_safe_insets(ctx: &egui::Context, top: f32, bottom: f32) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique("safe_top_inset"), top);
        d.insert_temp(egui::Id::unique("safe_bottom_inset"), bottom);
    });
}

pub fn safe_top(ui: &Ui) -> f32 {
    ui.ctx()
        .data(|d| d.get_temp::<f32>(egui::Id::unique("safe_top_inset")))
        .unwrap_or(0.0)
}

pub fn safe_bottom(ui: &Ui) -> f32 {
    ui.ctx()
        .data(|d| d.get_temp::<f32>(egui::Id::unique("safe_bottom_inset")))
        .unwrap_or(0.0)
}

pub fn set_ime_bottom(ctx: &egui::Context, ime_pt: f32) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique("ime_bottom_inset"), ime_pt.max(0.0));
    });
}

pub fn ime_bottom(ui: &Ui) -> f32 {
    ui.ctx()
        .data(|d| d.get_temp::<f32>(egui::Id::unique("ime_bottom_inset")))
        .unwrap_or(0.0)
}

pub fn store_native_poll(ctx: &egui::Context, poll: crate::platform::NativeInputPoll) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique("quake_native_poll"), poll);
    });
}

pub fn get_native_poll(ctx: &egui::Context) -> crate::platform::NativeInputPoll {
    ctx.data(|d| d.get_temp::<crate::platform::NativeInputPoll>(egui::Id::unique("quake_native_poll")))
        .unwrap_or_default()
}

#[allow(unused_variables)]
pub fn bind_native_input_raw(
    ui: &Ui,
    resp: &Response,
    buf: &mut String,
    field_id: &str,
    hint: &str,
    flags: i32,
    action_label: &str,
    is_dark: bool,
    accent: Color32,
) -> bool {
    #[cfg(target_os = "android")]
    {
        let ctx = ui.ctx();
        let poll = get_native_poll(ctx);
        let mut submitted = false;
        if poll.field_id == field_id {
            if let Some(txt) = poll.new_text {
                if *buf != txt {
                    *buf = txt;
                }
            }
            if poll.submitted {
                submitted = true;
            }
            if poll.open {
                ui.painter().rect_stroke(
                    resp.rect.expand(2.0),
                    CornerRadius::same(10),
                    Stroke::new(1.2, accent),
                    egui::StrokeKind::Outside,
                );
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
        if resp.clicked() || resp.gained_focus() {
            let argb = ((accent.a() as i32) << 24)
                | ((accent.r() as i32) << 16)
                | ((accent.g() as i32) << 8)
                | (accent.b() as i32);
            crate::platform::open_native_input(
                field_id,
                buf.as_str(),
                hint,
                flags,
                is_dark,
                argb,
                action_label,
            );
            // Surrender egui focus immediately so NativeActivity doesn't compete with the real EditText InputConnection.
            ctx.memory_mut(|m| m.surrender_focus(resp.id));
        }
        return submitted;
    }
    #[cfg(not(target_os = "android"))]
    false
}

/// Bridges an egui TextEdit response to the real Android EditText dock inside QuakeActivity.
/// Returns true if the user tapped the native keyboard's submit action (Search / Send / Done).
/// On desktop targets this is a no-op and native egui editing continues normally.
pub fn bind_native_input(
    ui: &Ui,
    resp: &Response,
    buf: &mut String,
    field_id: &str,
    hint: &str,
    flags: i32,
    action_label: &str,
    palette: &Palette,
) -> bool {
    bind_native_input_raw(ui, resp, buf, field_id, hint, flags, action_label, palette.is_dark, palette.accent)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| ((x as f32) + ((y as f32) - (x as f32)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

/// Multi-stop eased vertical gradient (zero harsh top slab or mid-stop crease!).
pub fn paint_vertical_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let steps = 8;
    let mut mesh = Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        let y = rect.top() + t * rect.height();
        let c = lerp_color(top, bottom, eased);
        mesh.colored_vertex(pos2(rect.left(), y), c);
        mesh.colored_vertex(pos2(rect.right(), y), c);
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b + 1);
            mesh.add_triangle(b - 2, b + 1, b);
        }
    }
    painter.add(Shape::mesh(mesh));
}

pub fn paint_vertical_gradient_3(
    painter: &Painter,
    rect: Rect,
    top: Color32,
    mid: Color32,
    bottom: Color32,
) {
    let steps = 12;
    let mut mesh = Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let y = rect.top() + t * rect.height();
        let c = if t <= 0.45 {
            lerp_color(top, mid, t / 0.45)
        } else {
            let u = (t - 0.45) / 0.55;
            let eased = u * u * (3.0 - 2.0 * u);
            lerp_color(mid, bottom, eased)
        };
        mesh.colored_vertex(pos2(rect.left(), y), c);
        mesh.colored_vertex(pos2(rect.right(), y), c);
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b + 1);
            mesh.add_triangle(b - 2, b + 1, b);
        }
    }
    painter.add(Shape::mesh(mesh));
}

pub fn paint_diagonal_gradient(
    painter: &Painter,
    rect: Rect,
    tl: Color32,
    tr: Color32,
    br: Color32,
    bl: Color32,
) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), tl);
    mesh.colored_vertex(rect.right_top(), tr);
    mesh.colored_vertex(rect.right_bottom(), br);
    mesh.colored_vertex(rect.left_bottom(), bl);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub fn toggle_switch(ui: &mut Ui, on: bool, track_on: Color32, track_off: Color32, interactive: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(50.0, 30.0), if interactive { Sense::click() } else { Sense::hover() });
    let track = if on { track_on } else { track_off };
    ui.painter().rect_filled(rect, CornerRadius::same(15), track);
    let knob_x = if on { rect.right() - 15.0 } else { rect.left() + 15.0 };
    ui.painter().circle_filled(pos2(knob_x, rect.center().y), 13.0, Color32::WHITE);
    resp
}

pub fn paint_radial_circle(painter: &Painter, center: egui::Pos2, radius: f32, inner: Color32, outer: Color32) {
    let steps = 36;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, inner);
    for i in 0..=steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let pt = pos2(center.x + a.cos() * radius, center.y + a.sin() * radius);
        mesh.colored_vertex(pt, outer);
    }
    for i in 1..=steps {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// Draws a cover-cropped cached image with smooth shimmer skeleton while loading and 220ms fade-in.
pub fn paint_cached_image(
    ui: &Ui,
    loader: &mut ImageLoader,
    url: &str,
    rect: Rect,
    rounding: f32,
    tint_alpha: u8,
    max_dim: u32,
    fallback_bg: Color32,
) -> bool {
    let painter = ui.painter();
    let cr = CornerRadius::same(rounding as u8);
    painter.rect_filled(rect, cr, fallback_bg);

    if let Some((tex_id, (tw, th), fade)) = loader.get_or_request(url, max_dim, ui.ctx()) {
        // Exact center cover-crop UV math (matches React Native resizeMode="cover").
        let img_aspect = (tw / th.max(1.0)).max(0.01);
        let rect_aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let uv = if img_aspect > rect_aspect {
            let visible_w = rect_aspect / img_aspect;
            let pad = (1.0 - visible_w) * 0.5;
            egui::Rect::from_min_max(pos2(pad, 0.0), pos2(1.0 - pad, 1.0))
        } else {
            let visible_h = img_aspect / rect_aspect;
            let pad = (1.0 - visible_h) * 0.5;
            egui::Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
        };
        let final_alpha = ((tint_alpha as f32) * fade).clamp(0.0, 255.0) as u8;
        let tint = Color32::from_rgba_unmultiplied(255, 255, 255, final_alpha);
        painter.add(
            egui::epaint::RectShape::filled(rect, cr, tint)
                .with_texture(tex_id, uv),
        );
        true
    } else {
        // Subtle animated shimmer bar while loading on worker thread.
        let t = ui.input(|i| i.time) as f32;
        let pulse = 0.5 + 0.5 * (t * 3.0).sin();
        let shim = Color32::from_rgba_unmultiplied(255, 255, 255, (14.0 + pulse * 18.0) as u8);
        painter.rect_filled(rect, cr, shim);
        false
    }
}

/// Flowing chromatic northern-lights ribbons visible in Aurora mode (completely skipped in Default!).
pub fn paint_aurora_ribbons(painter: &Painter, rect: Rect, time: f64, alpha_scale: f32) {
    let t = time as f32;
    let ribbons = [
        (0.28f32, 0.14f32, 1.0f32, Color32::from_rgb(0, 229, 195), 0.24f32),
        (0.52f32, 0.18f32, -0.78f32, Color32::from_rgb(139, 92, 246), 0.22f32),
        (0.74f32, 0.15f32, 0.62f32, Color32::from_rgb(56, 189, 248), 0.20f32),
    ];
    let clipped = painter.with_clip_rect(rect);
    let segs = 18;
    for (y_frac, h_frac, speed, col, base_a) in ribbons {
        let mut mesh = Mesh::default();
        let half_h = rect.height() * h_frac;
        let peak_a = (255.0 * base_a * alpha_scale).clamp(0.0, 95.0) as u8;
        let edge_c = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 0);
        for i in 0..=segs {
            let u = i as f32 / segs as f32;
            let x = rect.left() + u * rect.width();
            let wave = (u * 5.2 + t * speed * 0.85).sin() * half_h * 0.65
                + (u * 2.8 - t * speed * 0.55).cos() * half_h * 0.45;
            let env = (u * std::f32::consts::PI).sin().max(0.0);
            let cy = rect.top() + rect.height() * y_frac + wave;
            let mid_c = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), ((peak_a as f32) * (0.45 + 0.55 * env)) as u8);
            mesh.colored_vertex(pos2(x, cy - half_h), edge_c);
            mesh.colored_vertex(pos2(x, cy), mid_c);
            mesh.colored_vertex(pos2(x, cy + half_h), edge_c);
            if i > 0 {
                let b = (i * 3) as u32;
                mesh.add_triangle(b - 3, b - 2, b + 1);
                mesh.add_triangle(b - 3, b + 1, b);
                mesh.add_triangle(b - 2, b - 1, b + 2);
                mesh.add_triangle(b - 2, b + 2, b + 1);
            }
        }
        clipped.add(Shape::mesh(mesh));
    }
}

/// Gentle drifting glowing motes & starlight twinkles visible in Aurora mode.
pub fn paint_aurora_particles(painter: &Painter, rect: Rect, time: f64, count: usize, alpha_scale: f32) {
    let t = time as f32;
    let clipped = painter.with_clip_rect(rect);
    let cols = [
        Color32::from_rgb(0, 245, 212),
        Color32::from_rgb(196, 181, 253),
        Color32::from_rgb(125, 211, 252),
        Color32::from_rgb(255, 255, 255),
    ];
    for i in 0..count {
        let fi = i as f32;
        let rx = ((fi * 0.618_034 + 0.17) % 1.0 + 1.0) % 1.0;
        let spd = 0.035 + (fi % 5.0) * 0.012;
        let ry = 1.0 - (((t * spd + fi * 0.27) % 1.0 + 1.0) % 1.0);
        let sway = (t * 0.9 + fi * 1.7).sin() * 14.0;
        let px = rect.left() + rx * rect.width() + sway;
        let py = rect.top() + ry * rect.height();
        let tw = 0.35 + 0.65 * (0.5 + 0.5 * (t * (1.8 + (fi % 3.0) * 0.6) + fi * 2.1).sin());
        let a = (150.0 * tw * alpha_scale).clamp(0.0, 200.0) as u8;
        let col = cols[i % cols.len()];
        let r = 1.6 + (fi % 3.0) * 0.95;
        clipped.circle_filled(pos2(px, py), r * 2.3, alpha(col, a / 4));
        clipped.circle_filled(pos2(px, py), r, alpha(col, a));
    }
}

/// Crisp diagonal specular light shimmer sweep across buttons, active pills, or cards.
pub fn paint_shimmer_sweep(painter: &Painter, rect: Rect, rounding: f32, phase: f32, strength: f32) {
    let p = phase.clamp(0.0, 1.0);
    let band_w = rect.width() * 0.34;
    let cx = rect.left() - band_w + p * (rect.width() + band_w * 2.4);
    let a = ((1.0 - (p - 0.5).abs() * 2.0).max(0.0) * 68.0 * strength).clamp(0.0, 96.0) as u8;
    if a == 0 {
        return;
    }
    let slant = rect.height() * 0.42;
    let pts = vec![
        pos2(cx - band_w * 0.5 + slant, rect.top()),
        pos2(cx + band_w * 0.5 + slant, rect.top()),
        pos2(cx + band_w * 0.5 - slant, rect.bottom()),
        pos2(cx - band_w * 0.5 - slant, rect.bottom()),
    ];
    let _ = rounding;
    painter.with_clip_rect(rect).add(Shape::convex_polygon(
        pts,
        Color32::from_rgba_unmultiplied(255, 255, 255, a),
        Stroke::NONE,
    ));
}

/// Breathing luminous outer aura border for Aurora active pills, FAB, and hero CTAs.
pub fn paint_glow_border(painter: &Painter, rect: Rect, rounding: f32, color: Color32, wave: f32) {
    let cr = CornerRadius::same(rounding as u8);
    let glow_a = (38.0 + wave * 64.0).clamp(0.0, 120.0) as u8;
    painter.rect_stroke(rect.expand(2.5), cr, Stroke::new(3.5, alpha(color, glow_a / 2)), egui::StrokeKind::Outside);
    painter.rect_stroke(rect.expand(1.0), cr, Stroke::new(1.5, alpha(color, glow_a)), egui::StrokeKind::Outside);
}

/// Draws a cover-cropped cached hero image with optional horizontal slide offset & Ken Burns drift.
#[allow(clippy::too_many_arguments)]
pub fn paint_hero_image(
    ui: &Ui,
    loader: &mut ImageLoader,
    url: &str,
    rect: Rect,
    tint_alpha: u8,
    max_dim: u32,
    fallback_bg: Color32,
    zoom: f32,
    fx: f32,
    fy: f32,
    dx_offset: f32,
) -> bool {
    let painter = ui.painter().with_clip_rect(rect);
    if fallback_bg.a() > 0 {
        painter.rect_filled(rect, CornerRadius::ZERO, fallback_bg);
    }
    if let Some((tex_id, (tw, th), fade)) = loader.get_or_request(url, max_dim, ui.ctx()) {
        let img_aspect = (tw / th.max(1.0)).max(0.01);
        let rect_aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let (base_u0, base_v0, base_uw, base_vh) = if img_aspect > rect_aspect {
            let vw = rect_aspect / img_aspect;
            ((1.0 - vw) * 0.5, 0.0, vw, 1.0)
        } else {
            let vh = img_aspect / rect_aspect;
            (0.0, (1.0 - vh) * 0.5, 1.0, vh)
        };
        let z = zoom.max(1.0);
        let uv = if z <= 1.001 {
            egui::Rect::from_min_max(pos2(base_u0, base_v0), pos2(base_u0 + base_uw, base_v0 + base_vh))
        } else {
            let win_w = base_uw / z;
            let win_h = base_vh / z;
            let cx = base_u0 + base_uw * fx.clamp(0.0, 1.0);
            let cy = base_v0 + base_vh * fy.clamp(0.0, 1.0);
            let max_u0 = (base_u0 + base_uw - win_w).max(base_u0);
            let max_v0 = (base_v0 + base_vh - win_h).max(base_v0);
            let u0 = (cx - win_w * 0.5).clamp(base_u0, max_u0);
            let v0 = (cy - win_h * 0.5).clamp(base_v0, max_v0);
            egui::Rect::from_min_max(pos2(u0, v0), pos2(u0 + win_w, v0 + win_h))
        };
        let draw_r = rect.translate(vec2(dx_offset, 0.0));
        let final_alpha = ((tint_alpha as f32) * fade).clamp(0.0, 255.0) as u8;
        let tint = Color32::from_rgba_unmultiplied(255, 255, 255, final_alpha);
        painter.add(egui::epaint::RectShape::filled(draw_r, CornerRadius::ZERO, tint).with_texture(tex_id, uv));
        true
    } else {
        if fallback_bg.a() > 0 {
            let t = ui.input(|i| i.time) as f32;
            let p = (t * 0.9) % 1.0;
            paint_shimmer_sweep(&painter, rect, 0.0, p, 0.6);
        }
        false
    }
}

/// Official FSSAI Veg (green circle) / Non-Veg (brown triangle/circle) mark.
pub fn paint_fssai_symbol(ui: &mut Ui, is_veg: bool, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let col = if is_veg {
        Color32::from_rgb(22, 163, 74)
    } else {
        Color32::from_rgb(146, 64, 14)
    };
    ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(1.8, col), egui::StrokeKind::Inside);
    if is_veg {
        ui.painter().circle_filled(r.center(), size * 0.28, col);
    } else {
        let s = size * 0.29;
        let c = r.center();
        let tri = vec![pos2(c.x, c.y - s), pos2(c.x + s, c.y + s * 0.85), pos2(c.x - s, c.y + s * 0.85)];
        ui.painter().add(Shape::convex_polygon(tri, col, Stroke::NONE));
    }
}

/// Draws one deterministic studio camera angle (`GalleryShot`) from the same verified cached
/// texture — zero extra network fetches and guaranteed visual continuity across gallery shots.
#[allow(clippy::too_many_arguments)]
pub fn paint_product_shot(
    ui: &Ui,
    loader: &mut ImageLoader,
    url: &str,
    rect: Rect,
    rounding: f32,
    tint_alpha: u8,
    max_dim: u32,
    fallback_bg: Color32,
    shot: crate::data::GalleryShot,
) -> bool {
    let painter = ui.painter();
    let cr = CornerRadius::same(rounding as u8);
    if fallback_bg.a() > 0 {
        painter.rect_filled(rect, cr, fallback_bg);
    }

    if let Some((tex_id, (tw, th), fade)) = loader.get_or_request(url, max_dim, ui.ctx()) {
        // First compute standard cover-crop window so aspect ratio is never distorted.
        let img_aspect = (tw / th.max(1.0)).max(0.01);
        let rect_aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let (base_u0, base_v0, base_uw, base_vh) = if img_aspect > rect_aspect {
            let vw = rect_aspect / img_aspect;
            ((1.0 - vw) * 0.5, 0.0, vw, 1.0)
        } else {
            let vh = img_aspect / rect_aspect;
            (0.0, (1.0 - vh) * 0.5, 1.0, vh)
        };
        let zoom = shot.zoom.max(1.0);
        let uv = if zoom <= 1.001 {
            egui::Rect::from_min_max(pos2(base_u0, base_v0), pos2(base_u0 + base_uw, base_v0 + base_vh))
        } else {
            let win_w = base_uw / zoom;
            let win_h = base_vh / zoom;
            let cx = base_u0 + base_uw * shot.fx.clamp(0.0, 1.0);
            let cy = base_v0 + base_vh * shot.fy.clamp(0.0, 1.0);
            let max_u0 = (base_u0 + base_uw - win_w).max(base_u0);
            let max_v0 = (base_v0 + base_vh - win_h).max(base_v0);
            let u0 = (cx - win_w * 0.5).clamp(base_u0, max_u0);
            let v0 = (cy - win_h * 0.5).clamp(base_v0, max_v0);
            egui::Rect::from_min_max(pos2(u0, v0), pos2(u0 + win_w, v0 + win_h))
        };

        // Gentle studio key-light nuance across shots (keeps exact product identity intact).
        let base_l = (255.0 * shot.brightness).clamp(218.0, 255.0);
        let warm = shot.warm_tint as f32;
        let r = (base_l + warm * 0.55).clamp(210.0, 255.0) as u8;
        let g = (base_l + warm * 0.10).clamp(210.0, 255.0) as u8;
        let b = (base_l - warm * 0.65).clamp(206.0, 255.0) as u8;
        let final_alpha = ((tint_alpha as f32) * fade).clamp(0.0, 255.0) as u8;
        let tint = Color32::from_rgba_unmultiplied(r, g, b, final_alpha);

        painter.add(
            egui::epaint::RectShape::filled(rect, cr, tint)
                .with_texture(tex_id, uv),
        );
        // Very subtle soft edge framing on macro/detail views so angles feel intentional.
        if shot.zoom > 1.15 && final_alpha > 180 {
            let rim_a = ((final_alpha as f32 / 255.0) * 18.0) as u8;
            painter.rect_stroke(
                rect,
                cr,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, rim_a)),
                egui::StrokeKind::Inside,
            );
        }
        true
    } else {
        if fallback_bg.a() > 0 {
            let t = ui.input(|i| i.time) as f32;
            let pulse = 0.5 + 0.5 * (t * 2.6).sin();
            let shim = Color32::from_rgba_unmultiplied(255, 255, 255, (12.0 + pulse * 14.0) as u8);
            painter.rect_filled(rect, cr, shim);
        }
        false
    }
}

pub fn toggle_switch_animated(
    ui: &mut Ui,
    t: f32,
    track_on: Color32,
    track_off: Color32,
    interactive: bool,
) -> Response {
    let t = t.clamp(0.0, 1.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(50.0, 30.0), if interactive { Sense::click() } else { Sense::hover() });
    let track = lerp_color(track_off, track_on, t);
    ui.painter().rect_filled(rect, CornerRadius::same(15), track);
    let knob_x = rect.left() + 15.0 + (rect.width() - 30.0) * t;
    ui.painter().circle_filled(pos2(knob_x, rect.center().y + 1.0), 13.0, Color32::from_rgba_unmultiplied(0, 0, 0, 32));
    ui.painter().circle_filled(pos2(knob_x, rect.center().y), 13.0, Color32::WHITE);
    resp
}

pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, bg: Color32, fg: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let draw_bg = if resp.hovered() { alpha(bg, bg.a().saturating_add(18)) } else { bg };
    ui.painter().circle_filled(rect.center(), size * 0.5, draw_bg);
    paint_icon(ui.painter(), icon, rect.center(), size * 0.54, fg);
    resp
}

pub fn pill_button(
    ui: &mut Ui,
    width: f32,
    height: f32,
    bg: Color32,
    fg: Color32,
    border: Option<Color32>,
    icon: Option<Icon>,
    label: &str,
    rounding: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    let cr = CornerRadius::same(rounding as u8);
    let fill = if resp.is_pointer_button_down_on() {
        alpha(bg, bg.a().saturating_sub(35))
    } else {
        bg
    };
    painter.rect_filled(rect, cr, fill);
    if let Some(bc) = border {
        painter.rect_stroke(rect, cr, Stroke::new(1.5, bc), egui::StrokeKind::Inside);
    }

    let font = bold_font(15.0);
    let galley = painter.layout_no_wrap(label.to_owned(), font, fg);
    let gap = if icon.is_some() && !label.is_empty() { 8.0 } else { 0.0 };
    let icon_sz = if icon.is_some() { 18.0 } else { 0.0 };
    let total_w = icon_sz + gap + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    if let Some(ic) = icon {
        paint_icon(painter, ic, pos2(start_x + icon_sz * 0.5, rect.center().y), icon_sz, fg);
    }
    if !label.is_empty() {
        painter.galley(
            pos2(start_x + icon_sz + gap, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
    resp
}

pub fn screen_header(
    ui: &mut Ui,
    title: &str,
    bg: Color32,
    fg: Color32,
    border: Option<Color32>,
    right_icon: Option<Icon>,
) -> (bool, bool) {
    let mut back_clicked = false;
    let mut right_clicked = false;
    let width = ui.available_width();
    let top_pad = safe_top(ui);
    let (full_hdr, _) = ui.allocate_exact_size(vec2(width, top_pad + 56.0), Sense::hover());
    if bg.a() > 0 {
        ui.painter().rect_filled(full_hdr, CornerRadius::ZERO, bg);
    }
    let rect = Rect::from_min_max(pos2(full_hdr.left(), full_hdr.top() + top_pad), full_hdr.max);
    if let Some(bc) = border {
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, bc));
    }

    let back_rect = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), vec2(44.0, 44.0));
    let back_resp = ui.interact(back_rect, ui.scope_id().with("hdr_back"), Sense::click());
    if back_resp.hovered() {
        ui.painter().circle_filled(back_rect.center(), 19.0, alpha(fg, 25));
    }
    paint_icon(ui.painter(), Icon::Back, back_rect.center(), 22.0, fg);
    if back_resp.clicked() {
        back_clicked = true;
    }

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        title,
        bold_font(20.0),
        fg,
    );

    if let Some(ric) = right_icon {
        let rr = Rect::from_center_size(pos2(rect.right() - 28.0, rect.center().y), vec2(44.0, 44.0));
        let r_resp = ui.interact(rr, ui.scope_id().with("hdr_right"), Sense::click());
        if r_resp.hovered() {
            ui.painter().circle_filled(rr.center(), 19.0, alpha(fg, 25));
        }
        paint_icon(ui.painter(), ric, rr.center(), 21.0, fg);
        if r_resp.clicked() {
            right_clicked = true;
        }
    }
    (back_clicked, right_clicked)
}

pub fn card_frame(palette: &Palette, ui_style: UiStyle, fill: Color32, rounding: u8) -> egui::Frame {
    let border_w = if ui_style == UiStyle::Pro { 1.4 } else { 1.0 };
    let border_c = if ui_style == UiStyle::Pro {
        alpha(palette.accent, 90)
    } else {
        palette.border
    };
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(rounding))
        .stroke(Stroke::new(border_w, border_c))
        .inner_margin(16.0)
}

/// Shared credit/debit card details form used in both Checkout and Buy Qwik (zero duplication).
pub fn render_card_form(
    ui: &mut Ui,
    number: &mut String,
    name: &mut String,
    expiry: &mut String,
    cvv: &mut String,
    dark: bool,
) {
    let text_c = if dark { Color32::WHITE } else { Color32::from_rgb(30, 30, 30) };
    let lbl_c = if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 180) } else { Color32::from_rgb(90, 90, 90) };
    let fill = if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 22) } else { Color32::WHITE };

    egui::Frame::new()
        .fill(if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 14) } else { Color32::from_rgb(245, 245, 245) })
        .corner_radius(14.0)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.label(RichText::new("Card Details").size(16.0).strong().color(Color32::from_rgb(76, 175, 80)));
            ui.add_space(8.0);

            let green = Color32::from_rgb(76, 175, 80);
            ui.label(RichText::new("Card Number").size(12.0).color(lbl_c));
            let resp = ui.add(
                egui::TextEdit::singleline(number)
                    .hint_text("1234 5678 9012 3456")
                    .text_color(text_c)
                    .desired_width(f32::INFINITY)
                    .background_color(fill),
            );
            bind_native_input_raw(ui, &resp, number, "card_number", "1234 5678 9012 3456", crate::platform::INPUT_NUMBER, "Done", dark, green);
            if resp.changed() || !number.is_empty() {
                let fmt = format_card_number(number);
                if *number != fmt {
                    *number = fmt;
                }
            }
            ui.add_space(8.0);

            ui.label(RichText::new("Cardholder Name").size(12.0).color(lbl_c));
            let nr = ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text("JOHN DOE")
                    .text_color(text_c)
                    .desired_width(f32::INFINITY)
                    .background_color(fill),
            );
            bind_native_input_raw(ui, &nr, name, "card_name", "JOHN DOE", 0, "Done", dark, green);
            ui.add_space(8.0);

            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Expiry Date").size(12.0).color(lbl_c));
                let er = cols[0].add(
                    egui::TextEdit::singleline(expiry)
                        .hint_text("MM/YY")
                        .text_color(text_c)
                        .desired_width(f32::INFINITY)
                        .background_color(fill),
                );
                bind_native_input_raw(&cols[0], &er, expiry, "card_expiry", "MM/YY", crate::platform::INPUT_NUMBER, "Done", dark, green);
                if er.changed() || !expiry.is_empty() {
                    let fmt = format_card_expiry(expiry);
                    if *expiry != fmt {
                        *expiry = fmt;
                    }
                }

                cols[1].label(RichText::new("CVV").size(12.0).color(lbl_c));
                let cr = cols[1].add(
                    egui::TextEdit::singleline(cvv)
                        .hint_text("123")
                        .password(true)
                        .text_color(text_c)
                        .desired_width(f32::INFINITY)
                        .background_color(fill),
                );
                bind_native_input_raw(&cols[1], &cr, cvv, "card_cvv", "123", crate::platform::INPUT_NUMBER | crate::platform::INPUT_PASSWORD, "Done", dark, green);
                if cr.changed() || !cvv.is_empty() {
                    let fmt: String = cvv.chars().filter(|c| c.is_ascii_digit()).take(3).collect();
                    if *cvv != fmt {
                        *cvv = fmt;
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                paint_icon(ui.painter(), Icon::Shield, ir.center(), 16.0, Color32::from_rgb(76, 175, 80));
                ui.label(
                    RichText::new("Your card details are validated locally and kept safe")
                        .size(12.0)
                        .color(Color32::from_rgb(76, 175, 80)),
                );
            });
        });
}

/// Renders lightweight **bold** and *italic* segments inside AI chat bubbles.
pub fn render_formatted_text(ui: &mut Ui, text: &str, color: Color32) {
    let mut job = egui::text::LayoutJob::default();
    let mut remaining = text;
    while !remaining.is_empty() {
        if let Some(rest) = remaining.strip_prefix("**") {
            if let Some(end) = rest.find("**") {
                job.append(
                    &rest[..end],
                    0.0,
                    egui::TextFormat {
                        font_id: FontId::proportional(13.0),
                        color,
                        ..Default::default()
                    },
                );
                remaining = &rest[end + 2..];
                continue;
            }
        }
        if let Some(rest) = remaining.strip_prefix('*') {
            if let Some(end) = rest.find('*') {
                job.append(
                    &rest[..end],
                    0.0,
                    egui::TextFormat {
                        font_id: FontId::proportional(13.0),
                        italics: true,
                        color,
                        ..Default::default()
                    },
                );
                remaining = &rest[end + 1..];
                continue;
            }
        }
        let next = remaining
            .char_indices()
            .skip(1)
            .find(|(_, c)| *c == '*')
            .map(|(i, _)| i)
            .unwrap_or(remaining.len());
        job.append(
            &remaining[..next],
            0.0,
            egui::TextFormat {
                font_id: FontId::proportional(13.0),
                color,
                ..Default::default()
            },
        );
        remaining = &remaining[next..];
    }
    ui.label(job);
}

pub fn render_success_overlay(ui: &Ui, rect: Rect, lang: crate::data::Language, title: &str, subtitle: &str) {
    let title = crate::lang_packs::tx(lang, title);
    let subtitle = crate::lang_packs::tx(lang, subtitle);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 228));
    let badge_center = pos2(rect.center().x, rect.center().y - 36.0);
    painter.circle_filled(badge_center, 40.0, Color32::from_rgb(76, 175, 80));
    paint_icon(painter, Icon::Check, badge_center, 46.0, Color32::WHITE);
    painter.text(
        pos2(rect.center().x, rect.center().y + 28.0),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(23.0),
        Color32::WHITE,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y + 58.0),
        Align2::CENTER_CENTER,
        subtitle,
        FontId::proportional(15.0),
        Color32::from_rgba_unmultiplied(255, 255, 255, 190),
    );
}

pub fn metric_tile(ui: &mut Ui, width: f32, icon: Icon, color: Color32, value: &str, label: &str, dark: bool) {
    let bg = if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 14) } else { Color32::from_rgb(248, 248, 248) };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(14.0)
        .stroke(Stroke::new(1.0, alpha(color, 45)))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width((width - 24.0).max(80.0));
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                ui.painter().circle_filled(ir.center(), 17.0, alpha(color, 40));
                paint_icon(ui.painter(), icon, ir.center(), 18.0, color);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(label)
                            .size(11.0)
                            .color(if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 160) } else { Color32::from_rgb(105, 105, 105) }),
                    );
                    ui.label(
                        RichText::new(value)
                            .size(14.0)
                            .strong()
                            .color(if dark { Color32::WHITE } else { Color32::from_rgb(35, 35, 35) }),
                    );
                });
            });
        });
}

pub fn toast_overlay(ui: &Ui, full_rect: Rect, lang: crate::data::Language, title: &str, message: &str, is_error: bool) {
    let mut temp = crate::state::Toast {
        title: title.to_owned(),
        message: message.to_owned(),
        is_error,
        created_at: std::time::Instant::now(),
        details: Vec::new(),
        expanded: false,
        drag_y: 0.0,
        expand_t: 0.0,
    };
    let _ = toast_pill_overlay(ui, full_rect, lang, &mut temp, 96.0 + safe_bottom(ui), false);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastPillAction {
    None,
    ToggleExpand,
    Dismiss,
}

/// Sleek bottom-centered glass capsule pill positioned above the 3-line menu button.
/// - Text reveals with a diagonal light-sweep effect on entry.
/// - Auto-dismisses after 3.0s unless tapped to expand (timeout pauses until tap outside).
/// - Swiping down (`dy > 28pt`) dismisses immediately with smooth pull-down fade.
pub fn toast_pill_overlay(
    ui: &Ui,
    full_rect: Rect,
    lang: crate::data::Language,
    toast: &mut crate::state::Toast,
    bottom_offset: f32,
    is_aurora: bool,
) -> ToastPillAction {
    let title = crate::lang_packs::tx(lang, &toast.title);
    let message = crate::lang_packs::tx(lang, &toast.message);
    let accent = if toast.is_error {
        Color32::from_rgb(248, 113, 113)
    } else {
        Color32::from_rgb(52, 211, 153)
    };
    let has_extra = !toast.details.is_empty() || !message.is_empty();

    let age = toast.created_at.elapsed().as_secs_f32();
    let enter_t = (age / 0.28).clamp(0.0, 1.0);
    let enter_eased = 1.0 - (1.0 - enter_t).powi(3);
    if enter_t < 1.0 {
        ui.ctx().request_repaint();
    }

    // Smooth height expansion transition
    let target_exp = if toast.expanded { 1.0 } else { 0.0 };
    toast.expand_t += (target_exp - toast.expand_t) * 0.26;
    if (target_exp - toast.expand_t).abs() > 0.01 {
        ui.ctx().request_repaint();
    } else {
        toast.expand_t = target_exp;
    }

    // Subtle fade on entry + pull-down swipe fade
    let drag_frac = (toast.drag_y / 72.0).clamp(0.0, 1.0);
    let exit_fade = if toast.expanded {
        1.0
    } else if age > 2.68 {
        (1.0 - (age - 2.68) / 0.32).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let vis_a = (enter_eased * (1.0 - drag_frac * 0.85) * exit_fade).clamp(0.0, 1.0);

    // Measure text so collapsed pill hugs content cleanly
    let title_galley = ui.painter().layout_no_wrap(title.to_owned(), bold_font(13.5), Color32::WHITE);
    let max_w = (full_rect.width() - 32.0).min(348.0);
    let collapsed_w = (title_galley.size().x + 68.0 + if has_extra { 16.0 } else { 0.0 }).clamp(176.0, max_w);
    let expanded_w = max_w;
    let cur_w = collapsed_w + (expanded_w - collapsed_w) * toast.expand_t;

    let detail_rows = toast.details.len().max(if !message.is_empty() { 1 } else { 0 });
    let expanded_h = 56.0 + (detail_rows as f32 * 22.0) + if !toast.details.is_empty() && !message.is_empty() { 20.0 } else { 0.0 } + 24.0;
    let collapsed_h = 44.0;
    let cur_h = collapsed_h + (expanded_h - collapsed_h) * toast.expand_t;

    let anchor_bottom = full_rect.bottom() - bottom_offset + (1.0 - enter_eased) * 18.0 + toast.drag_y;
    let pill_rect = Rect::from_center_size(
        pos2(full_rect.center().x, anchor_bottom - cur_h * 0.5),
        vec2(cur_w, cur_h),
    );

    // When expanded, tap anywhere outside dismisses the pill (and never times out!)
    let mut action = ToastPillAction::None;
    let pointer_down = ui.input(|i| i.pointer.primary_pressed());
    let press_pos = ui.input(|i| i.pointer.press_origin());
    let released = ui.input(|i| i.pointer.primary_released());
    let delta_y = ui.input(|i| i.pointer.delta().y);
    let dragging_here = ui.input(|i| i.pointer.any_down()) && press_pos.is_some_and(|p| pill_rect.expand(10.0).contains(p));

    if toast.expanded && pointer_down {
        if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
            if !pill_rect.expand(6.0).contains(p) {
                return ToastPillAction::Dismiss;
            }
        }
    }

    let id = egui::Id::unique("quake_toast_pill");
    let resp = ui.interact(pill_rect, id, Sense::click_and_drag());
    if resp.dragged() || dragging_here {
        if delta_y > 0.0 || toast.drag_y > 0.0 {
            toast.drag_y = (toast.drag_y + delta_y).max(0.0);
            ui.ctx().request_repaint();
        }
    }
    if resp.drag_stopped() || released {
        if toast.drag_y > 28.0 {
            return ToastPillAction::Dismiss;
        }
        toast.drag_y *= 0.55;
        if toast.drag_y < 1.0 {
            toast.drag_y = 0.0;
        } else {
            ui.ctx().request_repaint();
        }
    }
    if resp.clicked() && toast.drag_y < 6.0 {
        action = ToastPillAction::ToggleExpand;
    }

    // Repaint gently for live light-sweep + 3s drain
    if !toast.expanded && age < 3.05 {
        ui.ctx().request_repaint();
    }

    // Soft subtle drop shadow beneath capsule (no hard outline blocking UI behind!)
    let rounding = (22.0 + 2.0 * (1.0 - toast.expand_t)).round() as u8;
    let p = ui.painter();
    p.rect_filled(
        pill_rect.translate(vec2(0.0, 6.0)),
        CornerRadius::same(rounding),
        Color32::from_rgba_unmultiplied(0, 0, 0, (92.0 * vis_a) as u8),
    );
    p.rect_filled(
        pill_rect.translate(vec2(0.0, 2.0)),
        CornerRadius::same(rounding),
        Color32::from_rgba_unmultiplied(0, 0, 0, (54.0 * vis_a) as u8),
    );

    // Translucent dark obsidian glass capsule body (opaque enough when expanded that text behind never bleeds through)
    let bg_alpha = ((240.0 + 12.0 * toast.expand_t) * vis_a).clamp(0.0, 255.0) as u8;
    p.rect_filled(
        pill_rect,
        CornerRadius::same(rounding),
        Color32::from_rgba_unmultiplied(18, 20, 26, bg_alpha),
    );
    // Razor-thin specular inner hairline (subtle, NOT a bold outline box)
    let stroke_c = if toast.is_error {
        Color32::from_rgba_unmultiplied(248, 113, 113, (95.0 * vis_a) as u8)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, (38.0 * vis_a) as u8)
    };
    p.rect_stroke(pill_rect, CornerRadius::same(rounding), Stroke::new(1.0, stroke_c), egui::StrokeKind::Inside);

    // Subtle 1.5pt bottom hairline timer (3.0s) — completely pauses & hides while expanded
    if !toast.expanded && vis_a > 0.05 {
        let rem = (1.0 - age / 3.0).clamp(0.0, 1.0);
        let pad = 20.0;
        let bar_w = (pill_rect.width() - pad * 2.0).max(0.0) * rem;
        let bar_r = Rect::from_min_size(pos2(pill_rect.left() + pad, pill_rect.bottom() - 3.0), vec2(bar_w, 1.6));
        p.rect_filled(bar_r, CornerRadius::same(1), alpha(accent, (175.0 * vis_a) as u8));
    }

    // Header row inside pill
    let head_cy = pill_rect.top() + 22.0;
    let icon_c = pos2(pill_rect.left() + 22.0, head_cy);
    p.circle_filled(icon_c, 11.0, alpha(accent, (42.0 * vis_a) as u8));
    paint_icon(
        p,
        if toast.is_error { Icon::Warning } else { Icon::CheckCircle },
        icon_c,
        14.0,
        alpha(accent, (255.0 * vis_a) as u8),
    );

    // Title text reveal with clipped diagonal LIGHT SWEEP across the text
    let sweep_ph = (age / 0.92).clamp(0.0, 1.0);
    let text_reveal_a = (0.32 + 0.68 * (sweep_ph * 1.4).clamp(0.0, 1.0)) * vis_a;
    let title_pos = pos2(pill_rect.left() + 40.0, head_cy);
    p.text(
        title_pos,
        Align2::LEFT_CENTER,
        title,
        bold_font(13.5),
        Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * text_reveal_a) as u8),
    );

    // Diagonal light-sweep sheen strictly clipped to pill capsule on entry (or gentle aura shimmer)
    if sweep_ph < 1.0 {
        let clip_p = p.with_clip_rect(pill_rect.shrink(1.0));
        let band_x = pill_rect.left() - 60.0 + (pill_rect.width() + 120.0) * sweep_ph;
        let band_w = 54.0;
        let bell = (sweep_ph * std::f32::consts::PI).sin();
        let sa = (96.0 * bell * vis_a * if is_aurora { 1.15 } else { 1.0 }).clamp(0.0, 145.0) as u8;
        let pts = vec![
            pos2(band_x - band_w * 0.5, pill_rect.bottom()),
            pos2(band_x + band_w * 0.1, pill_rect.top()),
            pos2(band_x + band_w * 0.7, pill_rect.top()),
            pos2(band_x + band_w * 0.1, pill_rect.bottom()),
        ];
        clip_p.add(egui::Shape::convex_polygon(
            pts,
            Color32::from_rgba_unmultiplied(255, 255, 255, sa),
            Stroke::NONE,
        ));
    }

    // Subtle chevron cue on right when expandable
    if has_extra {
        let ch_c = pos2(pill_rect.right() - 18.0, head_cy);
        let dir = if toast.expanded { 1.0 } else { -1.0 };
        let cc = Color32::from_rgba_unmultiplied(255, 255, 255, (155.0 * vis_a) as u8);
        let st = Stroke::new(1.7, cc);
        p.line_segment([pos2(ch_c.x - 4.0, ch_c.y + 1.8 * dir), pos2(ch_c.x, ch_c.y - 2.2 * dir)], st);
        p.line_segment([pos2(ch_c.x, ch_c.y - 2.2 * dir), pos2(ch_c.x + 4.0, ch_c.y + 1.8 * dir)], st);
    }

    // Expanded details body (only painted once expand_t > 0.08)
    if toast.expand_t > 0.08 {
        let da = ((toast.expand_t - 0.08) / 0.92).clamp(0.0, 1.0) * vis_a;
        let clip_d = p.with_clip_rect(pill_rect.shrink(2.0));
        let sep_y = pill_rect.top() + 43.0;
        clip_d.line_segment(
            [pos2(pill_rect.left() + 16.0, sep_y), pos2(pill_rect.right() - 16.0, sep_y)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, (28.0 * da) as u8)),
        );
        let mut cy = sep_y + 14.0;
        if !toast.details.is_empty() {
            for (k, v) in &toast.details {
                clip_d.text(
                    pos2(pill_rect.left() + 18.0, cy),
                    Align2::LEFT_CENTER,
                    crate::lang_packs::tx(lang, k),
                    FontId::proportional(12.0),
                    Color32::from_rgba_unmultiplied(185, 195, 210, (235.0 * da) as u8),
                );
                clip_d.text(
                    pos2(pill_rect.right() - 18.0, cy),
                    Align2::RIGHT_CENTER,
                    v,
                    bold_font(12.5),
                    Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * da) as u8),
                );
                cy += 22.0;
            }
        }
        if !message.is_empty() {
            clip_d.text(
                pos2(pill_rect.left() + 18.0, cy),
                Align2::LEFT_CENTER,
                message,
                FontId::proportional(11.5),
                Color32::from_rgba_unmultiplied(210, 216, 228, (220.0 * da) as u8),
            );
        }
        clip_d.text(
            pos2(pill_rect.center().x, pill_rect.bottom() - 11.0),
            Align2::CENTER_CENTER,
            "Tap outside or swipe down to close",
            FontId::proportional(10.0),
            Color32::from_rgba_unmultiplied(150, 160, 178, (195.0 * da) as u8),
        );
    }

    action
}
