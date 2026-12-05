//! The library: every tracked app, as a grid of cards or a list of rows.
//!
//! The grid reflows with the window rather than scrolling sideways, and the whole
//! card is a target for opening the detail page — with the card's own buttons
//! taking precedence, because a launcher whose Launch button opens a page instead
//! would be maddening.
//!
//! The list is the same information at a different density. A card has room for a
//! tagline and a sentence; a row has room for four apps where one card would have
//! gone, which is what a library of ten repositories needs. The two views share the
//! same actions and the same buttons, so nothing is possible in one and not the other.

use egui::{RichText, Sense, Stroke, StrokeKind, vec2};
use vnl_core::status::AppStatus;

use crate::layout::{ACTION_ROW_HEIGHT, CARD_HEIGHT, CARD_MIN_WIDTH};
use crate::model::{Action, AppCard, LibraryView, Tab, World, deferred_reason, describe};
use crate::views::{self};
use crate::widgets::{self, ButtonKind};
use vn_ui::icons::Icon;
use vn_ui::theme::{TextRole, Theme};

/// The height of one row in the list view.
///
/// Tall enough for a 32-point tile and two lines of text with the card's own padding
/// top and bottom, and no taller: the point of the list is how many apps fit on a
/// screen, and every point above this one costs a row somewhere down the page.
const ROW_HEIGHT: f32 = 72.0;

/// The width the leading action of a row is given, before a narrow window shrinks it.
const ACTION_COLUMN_WIDTH: f32 = 200.0;

/// The header band of a card: the tile, the name and the About line.
///
/// Fixed, so the status row starts on the same line in every card. A card whose badge
/// moved because its neighbour's description was two lines longer made a grid of cards
/// read as a pile of cards.
const CARD_HEADER: f32 = 66.0;

/// How many lines of the repository's About line a card will show.
///
/// The text is not invented, and it is not truncated into a sentence the project never
/// wrote: it either fits this many lines or it is not drawn at all. The detail page
/// always has the whole line.
const CARD_ABOUT_ROWS: usize = 3;

/// Draw the library.
pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    world: &World,
    query: &str,
    view: LibraryView,
    confirm_remove: &mut Option<String>,
    actions: &mut Vec<Action>,
) {
    if world.apps.is_empty() {
        if widgets::empty_state(
            ui,
            theme,
            Icon::Package,
            "No apps are configured",
            "The catalog is empty. Add a repository to get started.",
            Some(("Add a repository", Icon::Plus)),
        )
        .is_some()
        {
            actions.push(Action::SetTab(Tab::Discover));
        }
        return;
    }

    let cards = views::filtered(world, query);
    if cards.is_empty() {
        if widgets::empty_state(
            ui,
            theme,
            Icon::Search,
            "Nothing matches",
            &format!("No app matches “{}”.", query.trim()),
            Some(("Clear the search", Icon::Close)),
        )
        .is_some()
        {
            actions.push(Action::SetSearch(String::new()));
        }
        return;
    }

    match view {
        LibraryView::Grid => grid(ui, theme, &cards, confirm_remove, actions),
        LibraryView::List => list(ui, theme, &cards, actions),
    }
}

/// The cards, in as many columns as the window allows.
fn grid(
    ui: &mut egui::Ui,
    theme: &Theme,
    cards: &[&AppCard],
    confirm_remove: &mut Option<String>,
    actions: &mut Vec<Action>,
) {
    // Cards are placed by hand rather than with a grid, so that the gaps are the ones the
    // arithmetic above assumed. `horizontal` adds the style's own item spacing between
    // children *on top of* any explicit space, and those extra eight points per gap are
    // what used to push the last card of a row past the right margin — the row was
    // `8 × (columns - 1)` wider than the width the columns were computed from.
    let gap = theme.spacing.lg;
    let available = ui.available_width();
    let columns = (((available + gap) / (CARD_MIN_WIDTH + gap)).floor() as usize).clamp(1, 4);
    let width = ((available - gap * columns.saturating_sub(1) as f32) / columns as f32)
        .floor()
        // Never ask for more than there is. With one narrow column the subtraction above
        // hands back the whole width, and a floor applied afterwards could only overflow.
        .min(available)
        .max(1.0);

    let rows = cards.len().div_ceil(columns);
    for (row, chunk) in cards.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, card) in chunk.iter().enumerate() {
                if index > 0 {
                    ui.add_space(gap);
                }
                card_widget(ui, theme, card, width, confirm_remove, actions);
            }
        });
        // No trailing gap after the last row: it would be space the scroll area counts
        // and nothing ever occupies.
        if row + 1 < rows {
            ui.add_space(gap);
        }
    }
}

/// The rows: one app per row, the same columns in the same place down the page.
fn list(ui: &mut egui::Ui, theme: &Theme, cards: &[&AppCard], actions: &mut Vec<Action>) {
    let rows = cards.len();
    for (index, card) in cards.iter().enumerate() {
        row_widget(ui, theme, card, actions);
        if index + 1 < rows {
            ui.add_space(theme.spacing.sm);
        }
    }
}

/// One card in the grid.
fn card_widget(
    ui: &mut egui::Ui,
    theme: &Theme,
    card: &AppCard,
    width: f32,
    confirm_remove: &mut Option<String>,
    actions: &mut Vec<Action>,
) {
    // The background is allocated first, so the buttons placed inside it are
    // registered later and therefore win the click.
    let (rect, response) = ui.allocate_exact_size(vec2(width, CARD_HEIGHT), Sense::click());

    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            theme.radii.corner_large(),
            theme.palette.surface_2,
            Stroke::new(1.0, theme.palette.border),
            StrokeKind::Inside,
        );
    }

    let padding = theme.spacing.lg;
    let content_rect = rect.shrink(padding);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    card_contents(&mut child, theme, card, content_rect, confirm_remove, actions);

    if response.hovered() {
        ui.painter().rect_stroke(
            rect,
            theme.radii.corner_large(),
            Stroke::new(1.0, theme.palette.border_2),
            StrokeKind::Inside,
        );
    }

    if response.clicked() {
        actions.push(Action::Select(card.id().to_owned()));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
}

/// One row in the list.
fn row_widget(ui: &mut egui::Ui, theme: &Theme, card: &AppCard, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());

    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            theme.radii.corner_medium(),
            theme.palette.surface_2,
            Stroke::new(1.0, theme.palette.border),
            StrokeKind::Inside,
        );
    }

    // Two exact regions rather than one layout, so the action keeps the same position in
    // every row whatever its label is. "Launch" and "Repository" are 54 points apart, and
    // a row whose button moved because of its own text would defeat the point of a list.
    let content = rect.shrink2(vec2(theme.spacing.lg, theme.spacing.md));
    let action_width = ACTION_COLUMN_WIDTH.min((content.width() * 0.4).max(96.0));
    let text_rect = egui::Rect::from_min_max(
        content.min,
        egui::pos2(
            content.right() - action_width - theme.spacing.md,
            content.bottom(),
        ),
    );
    let action_rect = egui::Rect::from_min_max(
        egui::pos2(content.right() - action_width, content.top()),
        content.max,
    );

    let mut text = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    let colour = egui::Color32::from_rgb(card.entry.color.r, card.entry.color.g, card.entry.color.b);
    widgets::brand_tile(&mut text, 32.0, colour, &card.entry.monogram());
    text.add_space(theme.spacing.md);

    let column_width = (text_rect.width() - 32.0 - theme.spacing.md).max(1.0);
    text.vertical(|ui| {
        ui.set_width(column_width);
        ui.add(
            egui::Label::new(
                RichText::new(&card.entry.name)
                    .font(theme.strong(TextRole::Label))
                    .color(theme.palette.text),
            )
            .wrap_mode(egui::TextWrapMode::Truncate),
        );
        ui.add_space(theme.spacing.xs);
        ui.horizontal(|ui| {
            let (label, tone) = describe(&card.status);
            widgets::badge(ui, theme, label, tone);
            if let Some(version) = card.shown_version() {
                ui.add_space(theme.spacing.sm);
                ui.label(
                    RichText::new(version)
                        .font(theme.font(TextRole::Mono))
                        .color(theme.palette.text_3),
                );
            }
        });
    });

    let mut action = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(action_rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    views::primary_button(&mut action, theme, card, actions);

    if response.hovered() {
        ui.painter().rect_stroke(
            rect,
            theme.radii.corner_medium(),
            Stroke::new(1.0, theme.palette.border_2),
            StrokeKind::Inside,
        );
    }
    if response.clicked() {
        actions.push(Action::Select(card.id().to_owned()));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
}

/// Everything drawn inside a card.
///
/// The three bands are positioned from the card's own rectangle rather than from the
/// cursor: a header, a status row and an action row, at the same y on every card. Text
/// cannot push them, because no band is allowed to grow the one below it.
fn card_contents(
    ui: &mut egui::Ui,
    theme: &Theme,
    card: &AppCard,
    content: egui::Rect,
    confirm_remove: &mut Option<String>,
    actions: &mut Vec<Action>,
) {
    let width = content.width();
    let colour = egui::Color32::from_rgb(card.entry.color.r, card.entry.color.g, card.entry.color.b);
    let about_width = (width - 40.0 - theme.spacing.md).max(1.0);

    // Band 1: the mark, the name and the repository's About line, in a fixed height.
    let header_rect = egui::Rect::from_min_size(content.min, vec2(width, CARD_HEADER));
    let mut header = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(header_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    widgets::brand_tile(&mut header, 40.0, colour, &card.entry.monogram());
    header.add_space(theme.spacing.md);
    header.vertical(|ui| {
        ui.set_width(about_width);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(
            egui::Label::new(
                RichText::new(&card.entry.name)
                    .font(theme.strong(TextRole::SectionTitle))
                    .color(theme.palette.text),
            )
            .wrap_mode(egui::TextWrapMode::Truncate),
        );

        let about = card.entry.tagline.trim();
        if !about.is_empty() {
            let galley = ui.painter().layout(
                about.to_owned(),
                theme.font(TextRole::Caption),
                theme.palette.text_2,
                about_width,
            );
            // An About that needs more than the band allows is not shown at all: it is
            // the project's own sentence, so it is not shortened into one it never
            // wrote. The detail page always has the whole line.
            if galley.rows.len() <= CARD_ABOUT_ROWS {
                ui.add_space(2.0);
                let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(rect.min, galley, theme.palette.text_2);
            }
        }
    });

    // Band 2: the verdict, on the same line in every card.
    let status_rect = egui::Rect::from_min_size(
        egui::pos2(content.left(), header_rect.bottom() + theme.spacing.sm),
        vec2(width, 20.0),
    );
    let mut status = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(status_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let (label, tone) = describe(&card.status);
    widgets::badge(&mut status, theme, label, tone);
    if let Some(version) = card.shown_version() {
        status.add_space(theme.spacing.sm);
        status.label(
            RichText::new(version)
                .font(theme.font(TextRole::Mono))
                .color(theme.palette.text_3),
        );
    }

    // The gap between the status and the actions is one normal gap, not the rest of a
    // half-empty card: the card is sized for exactly these bands, so the buttons sit
    // under the badge and every card keeps the same shape.
    let action_rect = egui::Rect::from_min_size(
        egui::pos2(content.left(), status_rect.bottom() + theme.spacing.lg),
        vec2(width, ACTION_ROW_HEIGHT),
    );
    let mut action = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(action_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    card_actions(&mut action, theme, card, confirm_remove, actions);
}

/// The buttons at the foot of a card.
///
/// One installed shape, one uninstalled shape. An installed application is a thing a
/// person opens, updates or takes out; an application that is not installed is a thing
/// a person installs. The three buttons exist now so the card does not change shape
/// when installation arrives; `Update` says on hover why it is not ready yet.
fn card_actions(
    ui: &mut egui::Ui,
    theme: &Theme,
    card: &AppCard,
    confirm_remove: &mut Option<String>,
    actions: &mut Vec<Action>,
) {
    let installed = card.install.is_managed() || matches!(card.status, AppStatus::Found { .. });

    if !installed {
        views::primary_button(ui, theme, card, actions);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, theme, Icon::ChevronRight, "Details", true).clicked() {
                actions.push(Action::Select(card.id().to_owned()));
            }
        });
        return;
    }

    let can_open = views::can_launch(card);
    let open = widgets::button(ui, theme, ButtonKind::Primary, Some(Icon::Play), "Open", can_open);
    if open.clicked() {
        actions.push(Action::Launch(card.id().to_owned()));
    }
    if !can_open {
        open.on_hover_text("This entry declares no way to start it.");
    }

    let update = widgets::button(
        ui,
        theme,
        ButtonKind::Secondary,
        Some(Icon::Download),
        "Update",
        false,
    );
    update.on_hover_text(if card.install.is_managed() {
        deferred_reason("update")
    } else {
        "The launcher did not install this copy, so it will not update it."
    });

    if widgets::button(
        ui,
        theme,
        ButtonKind::Danger,
        Some(Icon::Trash),
        "Uninstall",
        true,
    )
    .clicked()
    {
        *confirm_remove = Some(card.id().to_owned());
    }
}
