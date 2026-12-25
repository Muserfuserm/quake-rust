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

            ui.label(RichText::new("Card Number").size(12.0).color(lbl_c));
            let resp = ui.add(
                egui::TextEdit::singleline(number)
                    .hint_text("1234 5678 9012 3456")
                    .text_color(text_c)
                    .desired_width(f32::INFINITY)
                    .background_color(fill),
            );
            if resp.changed() {
                *number = format_card_number(number);
            }
            ui.add_space(8.0);

            ui.label(RichText::new("Cardholder Name").size(12.0).color(lbl_c));
            ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text("JOHN DOE")
                    .text_color(text_c)
                    .desired_width(f32::INFINITY)
                    .background_color(fill),
            );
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
                if er.changed() {
                    *expiry = format_card_expiry(expiry);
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
                if cr.changed() {
                    *cvv = cvv.chars().filter(|c| c.is_ascii_digit()).take(3).collect();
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
    let title = crate::lang_packs::tx(lang, title);
    let message = crate::lang_packs::tx(lang, message);
    let painter = ui.painter();
    let w = (full_rect.width() - 32.0).min(380.0);
    let top_in = safe_top(ui);
    let box_rect = Rect::from_center_size(pos2(full_rect.center().x, full_rect.top() + top_in + 50.0), vec2(w, 60.0));
    let accent = if is_error { Color32::from_rgb(244, 67, 54) } else { Color32::from_rgb(76, 175, 80) };
    painter.rect_filled(box_rect, CornerRadius::same(14), Color32::from_rgba_unmultiplied(24, 24, 24, 242));
    painter.rect_stroke(box_rect, CornerRadius::same(14), Stroke::new(1.5, accent), egui::StrokeKind::Inside);
    let ic_pos = pos2(box_rect.left() + 24.0, box_rect.center().y);
    paint_icon(painter, if is_error { Icon::Warning } else { Icon::CheckCircle }, ic_pos, 22.0, accent);
    painter.text(
        pos2(box_rect.left() + 44.0, box_rect.top() + 19.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    painter.text(
        pos2(box_rect.left() + 44.0, box_rect.top() + 40.0),
        Align2::LEFT_CENTER,
        message,
        FontId::proportional(12.0),
        Color32::from_rgba_unmultiplied(255, 255, 255, 200),
    );
}
