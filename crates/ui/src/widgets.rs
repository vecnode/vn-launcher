//! The interface's building blocks.
//!
//! egui's stock widgets are functional and generic; a launcher that looks finished
//! needs a smaller vocabulary used consistently. Everything here takes the
//! [`Theme`] rather than reading colours from the ambient style, so a widget looks
//! the same wherever it is placed and a second theme is a palette swap.

use egui::{
    Color32, CornerRadius, FontId, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};

use crate::model::{Notice, Tone};
use vn_ui::icons::{self, Icon};
use vn_ui::theme::{TextRole, Theme};

/// How prominent a button is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The one thing to do on a surface.
    Primary,
    /// Everything else.
    Secondary,
    /// A low-emphasis action.
    Ghost,
    /// Something destructive.
    Danger,
}

/// Draw a card filling the width available to it, and run `add_contents` inside.
///
/// The surface, the padding and the hairline are the kit's; the launcher's `theme`
/// parameter stays until the last view is on `vn_ui::widgets`, because the call sites
/// still pass it.
pub fn card<R>(ui: &mut Ui, _theme: &Theme, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    vn_ui::widgets::card(ui, add_contents)
}

/// The foreground and background for a tone.
#[must_use]
pub fn tone_colors(theme: &Theme, tone: Tone) -> (Color32, Color32) {
    let palette = &theme.palette;
    let alpha = if theme.dark { 38 } else { 26 };
    let (foreground, base) = match tone {
        Tone::Neutral => (palette.text_2, palette.border_2),
        Tone::Accent => (palette.accent, palette.accent),
        Tone::Success => (palette.ok, palette.ok),
        Tone::Warning => (palette.warn, palette.warn),
        Tone::Danger => (palette.danger, palette.danger),
        Tone::Info => (palette.accent, palette.accent),
    };
    (
        foreground,
        Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
    )
}

/// A rounded pill of small upper-case text: a status.
pub fn badge(ui: &mut Ui, _theme: &Theme, text: &str, tone: Tone) {
    vn_ui::widgets::badge(ui, text, core_tone(tone));
}

/// The launcher's status vocabulary as the kit's.
fn core_tone(tone: Tone) -> vn_ui::widgets::Tone {
    match tone {
        Tone::Neutral => vn_ui::widgets::Tone::Slate,
        Tone::Accent | Tone::Info => vn_ui::widgets::Tone::Accent,
        Tone::Success => vn_ui::widgets::Tone::Ok,
        Tone::Warning => vn_ui::widgets::Tone::Warn,
        Tone::Danger => vn_ui::widgets::Tone::Danger,
    }
}

/// A monogram tile in an app's brand colour.
///
/// The launcher has no icon per repository, so the mark is drawn: the brand colour
/// as the surface and the app's initials on it, in whichever of black or white the
/// contrast calculation prefers.
pub fn brand_tile(ui: &mut Ui, size: f32, colour: Color32, monogram: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let ink = readable_ink(colour);
    let font = FontId::new(size * 0.38, vn_ui::fonts::semibold());
    let galley = ui.painter().layout_no_wrap(monogram.to_owned(), font, ink);
    let painter = ui.painter();
    painter.rect_filled(rect, vn_ui::theme::Radii::SUITE.corner_medium(), colour);
    painter.galley(
        pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        ink,
    );
    response
}

/// Black or white, whichever reads better on `background`.
#[must_use]
pub fn readable_ink(background: Color32) -> Color32 {
    let ink = vn_core::color::Rgb::new(background.r(), background.g(), background.b()).ink();
    Color32::from_rgb(ink.r, ink.g, ink.b)
}

/// A button, drawn to the launcher's own spec.
pub fn button(
    ui: &mut Ui,
    theme: &Theme,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    enabled: bool,
) -> Response {
    button_impl(ui, theme, kind, icon, text, enabled, None)
}

/// The same button, stretched across the width available.
///
/// The rail's About sits directly above the navigation, and a button that hugged its
/// label there would read as a different kind of thing from the items beside it.
pub fn button_full(
    ui: &mut Ui,
    theme: &Theme,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    enabled: bool,
) -> Response {
    let width = ui.available_width();
    button_impl(ui, theme, kind, icon, text, enabled, Some(width))
}

/// The one implementation behind [`button`] and [`button_full`].
fn button_impl(
    ui: &mut Ui,
    theme: &Theme,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    enabled: bool,
    width_override: Option<f32>,
) -> Response {
    let palette = &theme.palette;
    let (base, hover, pressed, foreground, stroke) = match kind {
        ButtonKind::Primary => (
            palette.accent,
            palette.accent_2,
            palette.accent_2,
            palette.accent_fg,
            Stroke::NONE,
        ),
        ButtonKind::Secondary => (
            palette.surface_2,
            palette.surface_3,
            palette.surface_3,
            palette.text,
            Stroke::new(1.0, palette.border),
        ),
        ButtonKind::Ghost => (
            Color32::TRANSPARENT,
            palette.surface_3,
            palette.surface_3,
            palette.text_2,
            Stroke::NONE,
        ),
        ButtonKind::Danger => (
            palette.surface_2,
            vn_ui::theme::Palette::tint(palette.danger, 46),
            vn_ui::theme::Palette::tint(palette.danger, 74),
            palette.danger,
            Stroke::new(1.0, vn_ui::theme::Palette::tint(palette.danger, 90)),
        ),
    };

    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme.strong(TextRole::Label), foreground);

    let icon_size = 15.0;
    let gap = if icon.is_some() { theme.spacing.sm } else { 0.0 };
    let width = galley.size().x + if icon.is_some() { icon_size + gap } else { 0.0 } + theme.spacing.md * 2.0;
    let size = vec2(width_override.unwrap_or(width.max(64.0)), 32.0);

    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);

    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let fill = if !enabled {
            base.gamma_multiply(0.5)
        } else if response.is_pointer_button_down_on() {
            pressed
        } else if hovered {
            hover
        } else {
            base
        };
        // The pointer has to change something a person can see without hunting for it:
        // a secondary button's hairline becomes a boundary, a ghost button's label
        // brightens, and a primary button lifts one step. A hover that only changes a
        // shade nobody has memorised reads as a button that did not notice the pointer.
        let stroke = match (kind, hovered) {
            (ButtonKind::Secondary, true) => Stroke::new(1.0, palette.border_2),
            (ButtonKind::Primary, true) => Stroke::new(1.0, palette.accent_2),
            (ButtonKind::Danger, true) => Stroke::new(1.0, vn_ui::theme::Palette::tint(palette.danger, 140)),
            _ => stroke,
        };
        let foreground = if !enabled {
            palette.text_3
        } else if hovered && matches!(kind, ButtonKind::Ghost) {
            palette.text
        } else {
            foreground
        };

        let painter = ui.painter();
        painter.rect(
            rect,
            theme.radii.corner_medium(),
            fill,
            stroke,
            StrokeKind::Inside,
        );

        let mut left = rect.left() + theme.spacing.md;
        if let Some(icon) = icon {
            let icon_rect = Rect::from_min_size(
                pos2(left, rect.center().y - icon_size / 2.0),
                vec2(icon_size, icon_size),
            );
            icons::draw(painter, icon_rect, foreground, icon);
            left += icon_size + gap;
        }
        painter.galley(
            pos2(left, rect.center().y - galley.size().y / 2.0),
            galley,
            foreground,
        );
    }

    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// A square button holding only an icon.
pub fn icon_button(ui: &mut Ui, theme: &Theme, icon: Icon, tooltip: &str, enabled: bool) -> Response {
    let size = 32.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), sense);

    if ui.is_rect_visible(rect) {
        let palette = &theme.palette;
        if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
            ui.painter()
                .rect_filled(rect, theme.radii.corner_medium(), palette.surface_3);
        }
        let colour = if enabled {
            if response.hovered() {
                palette.text
            } else {
                palette.text_2
            }
        } else {
            palette.text_3
        };
        let inner = rect.shrink(8.0);
        icons::draw(ui.painter(), inner, colour, icon);
    }

    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// A square icon button that shows whether it is the chosen one.
///
/// [`icon_button`] cannot say "this is the current one": a hover and a selection would
/// look the same. The chosen one therefore gets the rail's own treatment — an accent
/// tint behind it and accent ink on it — which is how a person already reads the
/// selected tab in the rail.
pub fn icon_toggle(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    selected: bool,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let size = 32.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), sense);

    if ui.is_rect_visible(rect) {
        let palette = &theme.palette;
        let fill = if selected {
            vn_ui::theme::Palette::tint(palette.accent, if theme.dark { 46 } else { 30 })
        } else if enabled && (response.is_pointer_button_down_on() || response.hovered()) {
            palette.surface_3
        } else {
            Color32::TRANSPARENT
        };
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, theme.radii.corner_medium(), fill);
        }

        let colour = if selected {
            palette.accent
        } else if !enabled {
            palette.text_3
        } else if response.hovered() {
            palette.text
        } else {
            palette.text_2
        };
        icons::draw(ui.painter(), rect.shrink(8.0), colour, icon);
    }

    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// A small upper-case label above a group.
pub fn overline(ui: &mut Ui, theme: &Theme, text: &str) {
    micro_label(ui, theme, text, theme.palette.text_3);
}

/// A rail group's heading: small, upper-case, and quieter than anything it names.
pub fn micro_label(ui: &mut Ui, _theme: &Theme, text: &str, colour: Color32) {
    vn_ui::widgets::micro_label(ui, text, colour);
}

/// A text field for filtering a list, sized for the right-hand end of a page header.
pub fn search_field(ui: &mut Ui, theme: &Theme, text: &mut String, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(text)
            .hint_text("Search")
            .desired_width(width)
            .font(theme.font(TextRole::Body))
            .margin(Margin::symmetric(theme.spacing.md as i8, 7)),
    )
}

/// A section heading with an optional explanation.
pub fn section(ui: &mut Ui, _theme: &Theme, title: &str, detail: Option<&str>) {
    vn_ui::widgets::section(ui, title, None, detail);
}

/// A label and its value, stacked.
pub fn field(ui: &mut Ui, theme: &Theme, label: &str, value: &str, monospace: bool) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new(label.to_uppercase())
                .font(theme.font(TextRole::Micro))
                .color(theme.palette.text_3),
        );
        ui.add_space(2.0);
        let text = RichText::new(value).color(theme.palette.text);
        ui.label(if monospace {
            text.font(theme.font(TextRole::Mono))
        } else {
            text.font(theme.font(TextRole::Body))
        });
    });
}

/// A hairline rule.
pub fn separator(ui: &mut Ui, theme: &Theme) {
    ui.add_space(theme.spacing.md);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme.palette.border);
    ui.add_space(theme.spacing.md);
}

/// A centred explanation for an empty surface.
///
/// Returns the primary action's response, when one was offered and clicked.
pub fn empty_state(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    title: &str,
    detail: &str,
    action: Option<(&str, Icon)>,
) -> Option<Response> {
    let mut clicked = None;
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing.xl * 2.0);
        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        icons::draw(ui.painter(), rect, theme.palette.text_3, icon);
        ui.add_space(theme.spacing.lg);
        ui.label(
            RichText::new(title)
                .font(theme.strong(TextRole::Title))
                .color(theme.palette.text),
        );
        ui.add_space(theme.spacing.sm);
        ui.label(
            RichText::new(detail)
                .font(theme.font(TextRole::Caption))
                .color(theme.palette.text_2),
        );
        if let Some((label, icon)) = action {
            ui.add_space(theme.spacing.xl);
            ui.vertical_centered(|ui| {
                ui.set_max_width(220.0);
                let response = button(ui, theme, ButtonKind::Primary, Some(icon), label, true);
                if response.clicked() {
                    clicked = Some(response);
                }
            });
        }
        ui.add_space(theme.spacing.xl);
    });
    clicked
}

/// A coloured banner for a message.
///
/// The returned response is the dismiss button, so the caller learns about a
/// dismissal and nothing else.
pub fn notice_banner(ui: &mut Ui, theme: &Theme, notice: &Notice) -> Response {
    let (foreground, background) = tone_colors(theme, notice.tone);
    let frame = egui::Frame::new()
        .fill(background)
        .stroke(Stroke::new(1.0, vn_ui::theme::Palette::tint(foreground, 90)))
        .corner_radius(theme.radii.corner_medium())
        .inner_margin(Margin::symmetric(theme.spacing.md as i8, theme.spacing.sm as i8));

    frame
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                icons::draw(ui.painter(), rect, foreground, Icon::Alert);
                ui.add_space(theme.spacing.sm);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dismiss = icon_button(ui, theme, Icon::Close, "Dismiss", true);
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.label(
                            RichText::new(&notice.title)
                                .font(theme.strong(TextRole::Label))
                                .color(theme.palette.text),
                        );
                        if let Some(detail) = &notice.detail {
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(detail)
                                    .font(theme.font(TextRole::Caption))
                                    .color(theme.palette.text_2),
                            );
                        }
                    });
                    dismiss
                })
                .inner
            })
            .inner
        })
        .inner
}

/// A label with an icon before it, on one line.
pub fn icon_label(ui: &mut Ui, theme: &Theme, icon: Icon, text: &str, tone: Tone) {
    let (foreground, _) = tone_colors(theme, tone);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        icons::draw(ui.painter(), rect, foreground, icon);
        ui.add_space(theme.spacing.xs);
        ui.label(
            RichText::new(text)
                .font(theme.font(TextRole::Caption))
                .color(theme.palette.text_2),
        );
    });
}

/// A heading written in a specific font and colour.
#[must_use]
pub fn text(font: FontId, colour: Color32, value: impl Into<String>) -> RichText {
    RichText::new(value).font(font).color(colour)
}
