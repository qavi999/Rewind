use egui::{Color32, CornerRadius, Shadow, Stroke, Visuals};

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub window_bg: Color32,
    pub window_border: Color32,
    pub sidebar_bg: Color32,
    pub sidebar_border: Color32,
    pub content_bg: Color32,
    pub footer_bg: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub row_divider: Color32,
    pub row_hover: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub btn_bg: Color32,
    pub btn_border: Color32,
    pub btn_hover: Color32,
    pub pill_bg: Color32,
    pub pill_border: Color32,
    pub pill_fg: Color32,
    pub accent_navy: Color32,
    pub accent_navy_hover: Color32,
    pub accent_navy_border: Color32,
    pub accent_fg: Color32,
    pub accent_soft: Color32,
    pub accent_slate: Color32,
    pub status_badge_bg: Color32,
    pub status_badge_border: Color32,
    pub status_badge_fg: Color32,
    pub status_live_dot: Color32,
    pub status_paused_dot: Color32,
    pub status_paused_fg: Color32,
    pub danger_fg: Color32,
    pub close_hover_bg: Color32,
    pub toggle_off_bg: Color32,
    pub toggle_off_border: Color32,
    pub toggle_off_knob: Color32,
    pub scroll_bg: Color32,
    pub modal_backdrop: Color32,
}

pub fn palette(is_dark: bool) -> Palette {
    if is_dark {
        Palette {
            is_dark: true,
            window_bg: Color32::from_rgb(8, 8, 10),
            window_border: Color32::from_rgb(29, 31, 38),
            sidebar_bg: Color32::from_rgb(11, 11, 14),
            sidebar_border: Color32::from_rgb(27, 29, 36),
            content_bg: Color32::from_rgb(8, 8, 10),
            footer_bg: Color32::from_rgb(9, 9, 12),
            card_bg: Color32::from_rgb(16, 17, 21),
            card_border: Color32::from_rgb(29, 31, 38),
            row_divider: Color32::from_rgb(24, 26, 32),
            row_hover: Color32::from_rgb(21, 23, 29),
            text_primary: Color32::from_rgb(242, 244, 248),
            text_secondary: Color32::from_rgb(161, 167, 181),
            text_muted: Color32::from_rgb(106, 112, 128),
            input_bg: Color32::from_rgb(10, 11, 14),
            input_border: Color32::from_rgb(35, 37, 46),
            btn_bg: Color32::from_rgb(21, 22, 27),
            btn_border: Color32::from_rgb(36, 39, 49),
            btn_hover: Color32::from_rgb(28, 30, 38),
            pill_bg: Color32::from_rgb(14, 15, 19),
            pill_border: Color32::from_rgb(30, 32, 40),
            pill_fg: Color32::from_rgb(161, 167, 181),
            accent_navy: Color32::from_rgb(0, 4, 53),
            accent_navy_hover: Color32::from_rgb(8, 18, 92),
            accent_navy_border: Color32::from_rgb(37, 54, 156),
            accent_fg: Color32::WHITE,
            accent_soft: Color32::from_rgba_unmultiplied(0, 4, 53, 184),
            accent_slate: Color32::from_rgb(110, 132, 247),
            status_badge_bg: Color32::from_rgba_unmultiplied(0, 4, 53, 200),
            status_badge_border: Color32::from_rgb(34, 50, 148),
            status_badge_fg: Color32::from_rgb(203, 213, 255),
            status_live_dot: Color32::from_rgb(78, 103, 230),
            status_paused_dot: Color32::from_rgb(230, 178, 88),
            status_paused_fg: Color32::from_rgb(240, 208, 144),
            danger_fg: Color32::from_rgb(232, 134, 142),
            close_hover_bg: Color32::from_rgb(186, 68, 78),
            toggle_off_bg: Color32::from_rgb(27, 29, 36),
            toggle_off_border: Color32::from_rgb(43, 46, 56),
            toggle_off_knob: Color32::from_rgb(161, 167, 181),
            scroll_bg: Color32::from_rgb(16, 17, 21),
            modal_backdrop: Color32::from_rgba_unmultiplied(4, 4, 6, 195),
        }
    } else {
        Palette {
            is_dark: false,
            window_bg: Color32::from_rgb(244, 245, 247),
            window_border: Color32::from_rgb(212, 216, 224),
            sidebar_bg: Color32::from_rgb(235, 237, 241),
            sidebar_border: Color32::from_rgb(212, 216, 224),
            content_bg: Color32::from_rgb(244, 245, 247),
            footer_bg: Color32::from_rgb(237, 239, 243),
            card_bg: Color32::WHITE,
            card_border: Color32::from_rgb(216, 220, 228),
            row_divider: Color32::from_rgb(232, 235, 240),
            row_hover: Color32::from_rgb(246, 248, 252),
            text_primary: Color32::from_rgb(17, 19, 24),
            text_secondary: Color32::from_rgb(74, 80, 94),
            text_muted: Color32::from_rgb(122, 129, 145),
            input_bg: Color32::WHITE,
            input_border: Color32::from_rgb(203, 208, 219),
            btn_bg: Color32::WHITE,
            btn_border: Color32::from_rgb(208, 213, 223),
            btn_hover: Color32::from_rgb(241, 243, 248),
            pill_bg: Color32::from_rgb(238, 240, 245),
            pill_border: Color32::from_rgb(210, 214, 224),
            pill_fg: Color32::from_rgb(74, 80, 94),
            accent_navy: Color32::from_rgb(0, 4, 53),
            accent_navy_hover: Color32::from_rgb(13, 24, 96),
            accent_navy_border: Color32::from_rgb(26, 42, 126),
            accent_fg: Color32::WHITE,
            accent_soft: Color32::from_rgba_unmultiplied(0, 4, 53, 24),
            accent_slate: Color32::from_rgb(0, 4, 53),
            status_badge_bg: Color32::from_rgb(232, 235, 248),
            status_badge_border: Color32::from_rgb(184, 194, 236),
            status_badge_fg: Color32::from_rgb(0, 4, 53),
            status_live_dot: Color32::from_rgb(26, 56, 184),
            status_paused_dot: Color32::from_rgb(201, 138, 28),
            status_paused_fg: Color32::from_rgb(138, 86, 0),
            danger_fg: Color32::from_rgb(198, 40, 56),
            close_hover_bg: Color32::from_rgb(209, 52, 56),
            toggle_off_bg: Color32::from_rgb(212, 216, 224),
            toggle_off_border: Color32::from_rgb(186, 192, 204),
            toggle_off_knob: Color32::WHITE,
            scroll_bg: Color32::from_rgb(244, 245, 247),
            modal_backdrop: Color32::from_rgba_unmultiplied(12, 16, 24, 110),
        }
    }
}

pub fn apply_egui_visuals(ctx: &egui::Context, pal: &Palette) {
    let mut visuals = if pal.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.window_fill = pal.card_bg;
    visuals.panel_fill = pal.content_bg;
    visuals.extreme_bg_color = pal.input_bg;
    visuals.faint_bg_color = pal.row_hover;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_navy;
    visuals.selection.stroke = Stroke::new(1.0, pal.accent_fg);

    visuals.widgets.noninteractive.bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = pal.btn_bg;
    visuals.widgets.inactive.weak_bg_fill = pal.btn_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.btn_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = pal.btn_hover;
    visuals.widgets.hovered.weak_bg_fill = pal.btn_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.accent_navy_border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = pal.accent_navy;
    visuals.widgets.active.weak_bg_fill = pal.accent_navy;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, pal.accent_navy_border);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, pal.accent_fg);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.widgets.open.bg_fill = pal.btn_hover;
    visuals.widgets.open.weak_bg_fill = pal.btn_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, pal.accent_navy_border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.window_stroke = Stroke::new(1.0, pal.card_border);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if pal.is_dark { 160 } else { 55 }),
    };

    let egui_theme = if pal.is_dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(egui_theme);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals.clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
    });
}

pub fn apply_combo_popup_style(style: &mut egui::Style, pal: &Palette) {
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.visuals.dark_mode = pal.is_dark;
    style.visuals.window_fill = pal.card_bg;
    style.visuals.panel_fill = pal.card_bg;
    style.visuals.extreme_bg_color = pal.input_bg;
    style.visuals.faint_bg_color = pal.row_hover;
    style.visuals.override_text_color = Some(pal.text_primary);
    style.visuals.window_stroke = Stroke::new(1.0, pal.card_border);
    style.visuals.menu_corner_radius = CornerRadius::same(7);
    style.visuals.selection.bg_fill = pal.accent_navy;
    style.visuals.selection.stroke = Stroke::new(1.0, pal.accent_fg);
    style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);
    style.visuals.widgets.hovered.weak_bg_fill = pal.btn_hover;
    style.visuals.widgets.hovered.bg_fill = pal.btn_hover;
    style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text_primary);
    style.visuals.widgets.active.weak_bg_fill = pal.accent_navy;
    style.visuals.widgets.active.bg_fill = pal.accent_navy;
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, pal.accent_fg);
    style.visuals.widgets.open.bg_stroke = Stroke::NONE;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_popup_uses_dark_fill_when_dark_palette_active() {
        let ctx = egui::Context::default();
        let pal = palette(true);
        apply_egui_visuals(&ctx, &pal);

        // Simulate Windows Light system_theme in RawInput while app theme is Dark
        let mut raw = egui::RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(800.0, 600.0),
        ));
        raw.system_theme = Some(egui::Theme::Light);

        let mut btn_id = None;
        let _ = ctx.run_ui(raw.clone(), |ui| {
            let r = egui::ComboBox::from_id_salt("test_combo")
                .selected_text("Polski")
                .popup_style(egui::style::StyleModifier::from(move |s: &mut egui::Style| {
                    apply_combo_popup_style(s, &pal);
                }))
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_label(true, "Polski");
                    let _ = ui.selectable_label(false, "English");
                });
            btn_id = Some(r.response.id);
        });
        let popup_id = btn_id.unwrap().with("popup");
        egui::Popup::open_id(&ctx, popup_id);

        // First open frame is egui's invisible sizing pass; run one pass then inspect painted frame.
        let _ = ctx.run_ui(raw.clone(), |ui| {
            egui::ComboBox::from_id_salt("test_combo")
                .selected_text("Polski")
                .popup_style(egui::style::StyleModifier::from(move |s: &mut egui::Style| {
                    apply_combo_popup_style(s, &pal);
                }))
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_label(true, "Polski");
                    let _ = ui.selectable_label(false, "English");
                });
        });

        let out = ctx.run_ui(
            egui::RawInput {
                time: Some(1.0),
                ..raw
            },
            |ui| {
                egui::ComboBox::from_id_salt("test_combo")
                    .selected_text("Polski")
                    .popup_style(egui::style::StyleModifier::from(move |s: &mut egui::Style| {
                        apply_combo_popup_style(s, &pal);
                    }))
                    .show_ui(ui, |ui| {
                        let _ = ui.selectable_label(true, "Polski");
                        let _ = ui.selectable_label(false, "English");
                    });
            },
        );

        fn collect_rect_fills(shape: &egui::Shape, out: &mut Vec<Color32>) {
            match shape {
                egui::Shape::Rect(r) => out.push(r.fill),
                egui::Shape::Vec(v) => {
                    for s in v {
                        collect_rect_fills(s, out);
                    }
                }
                _ => {}
            }
        }
        let mut fills = Vec::new();
        for cs in &out.shapes {
            collect_rect_fills(&cs.shape, &mut fills);
        }
        assert!(fills.len() >= 2, "popup should draw popup frame & items");
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        assert_eq!(ctx.global_style().visuals.window_fill, pal.card_bg);
        assert!(fills.contains(&pal.card_bg));
        assert!(fills.contains(&pal.accent_navy));
        assert!(!fills.contains(&Color32::from_gray(248)));
        assert!(!fills.contains(&Color32::WHITE));
    }
}
