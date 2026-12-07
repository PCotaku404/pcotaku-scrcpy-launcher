use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke,
    TextStyle, Vec2,
};

/// Apple-ish palette: light gray canvas, white cards, one blue accent.
#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub window: Color32,
    pub card: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub separator: Color32,
    pub accent: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub success: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            dark,
            window: Color32::from_rgb(28, 28, 30),
            card: Color32::from_rgb(44, 44, 46),
            text: Color32::from_rgb(245, 245, 247),
            text_weak: Color32::from_rgb(152, 152, 157),
            separator: Color32::from_rgb(58, 58, 60),
            accent: Color32::from_rgb(10, 132, 255),
            control: Color32::from_rgb(58, 58, 60),
            control_hover: Color32::from_rgb(72, 72, 74),
            success: Color32::from_rgb(48, 209, 88),
        }
    } else {
        Palette {
            dark,
            window: Color32::from_rgb(242, 242, 247),
            card: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(28, 28, 30),
            text_weak: Color32::from_rgb(110, 110, 115),
            separator: Color32::from_rgb(229, 229, 234),
            accent: Color32::from_rgb(10, 132, 255),
            control: Color32::from_rgb(233, 233, 235),
            control_hover: Color32::from_rgb(222, 222, 227),
            success: Color32::from_rgb(52, 199, 89),
        }
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.window;
    visuals.window_fill = p.card;
    visuals.faint_bg_color = p.control;
    visuals.extreme_bg_color = p.control;
    visuals.selection.bg_fill = p.accent.gamma_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.hyperlink_color = p.accent;
    visuals.window_stroke = Stroke::new(1.0_f32, p.separator);
    visuals.window_corner_radius = CornerRadius::same(12);

    for state in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
        &mut visuals.widgets.noninteractive,
    ] {
        state.corner_radius = CornerRadius::same(8);
        state.bg_stroke = Stroke::NONE;
    }
    visuals.widgets.inactive.weak_bg_fill = p.control;
    visuals.widgets.inactive.bg_fill = p.control;
    visuals.widgets.hovered.weak_bg_fill = p.control_hover;
    visuals.widgets.hovered.bg_fill = p.control_hover;
    visuals.widgets.active.weak_bg_fill = p.control_hover;
    visuals.widgets.active.bg_fill = p.control_hover;
    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.weak_bg_fill = p.card;

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.text_styles = [
        (TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 30.0);
    ctx.set_style(style);
}

/// White rounded card with a soft drop shadow.
pub fn card<R>(ui: &mut egui::Ui, p: Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let shadow = egui::epaint::Shadow {
        offset: [0, 2],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 70 } else { 16 }),
    };
    egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(14))
        .shadow(shadow)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn section(ui: &mut egui::Ui, p: Palette, title: &str) {
    ui.label(RichText::new(title).size(12.0).strong().color(p.text_weak));
}

pub fn caption(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(p.text_weak));
}

/// Full-width blue action button.
pub fn secondary(ui: &mut egui::Ui, p: Palette, text: &str, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).size(13.0).color(p.text))
            .fill(p.control)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// Tinted button for secondary actions inside a card.
pub fn tinted(ui: &mut egui::Ui, p: Palette, text: &str, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).size(13.0).strong().color(p.accent))
            .fill(p.accent.gamma_multiply(0.14))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// iOS-style segmented control.
pub fn segmented(ui: &mut egui::Ui, p: Palette, selected: &mut usize, labels: &[&str]) {
    let n = labels.len().max(1);
    let total = ui.available_width();
    let gap = 3.0;
    let width = ((total - 6.0 - gap * (n as f32 - 1.0)) / n as f32).max(40.0);
    egui::Frame::new()
        .fill(p.control)
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, label) in labels.iter().enumerate() {
                    let active = *selected == i;
                    let button = egui::Button::new(
                        RichText::new(*label)
                            .size(12.5)
                            .color(if active { p.text } else { p.text_weak }),
                    )
                    .fill(if active {
                        if p.dark { p.control_hover } else { p.card }
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::same(7))
                    .min_size(Vec2::new(width, 26.0));
                    if ui.add(button).clicked() {
                        *selected = i;
                    }
                }
            });
        });
}

/// iOS-style switch. Returns a changed response when toggled.
pub fn toggle(ui: &mut egui::Ui, p: Palette, on: &mut bool) -> Response {
    let size = Vec2::new(42.0, 24.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
        ui.ctx().request_repaint();
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let track = if *on { p.accent } else { p.control };
    ui.painter().rect_filled(rect, CornerRadius::same(12), track);
    let radius = 9.0;
    let travel = rect.width() - radius * 2.0 - 6.0;
    let x = rect.left() + 3.0 + radius + travel * t;
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), radius, Color32::WHITE);
    response
}

pub fn pill(ui: &mut egui::Ui, p: Palette, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(if p.dark { 0.22 } else { 0.14 }))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(color));
        });
}
