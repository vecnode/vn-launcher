//! Preferences.
//!
//! Two absences here are deliberate and stated on the page: there is no token field
//! and no sign-in, because the launcher only ever reads public repositories as an
//! anonymous guest, and `docs/RELEASES.md` explains why installing is not offered
//! yet.
//!
//! There is also no update *schedule*. The launcher never asks about its own
//! releases in the background; there is one button, and it is pressed on purpose.

use egui::{RichText, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::app::Ui as State;
use crate::look::ThemeChoice;
use crate::model::{Action, World};
use crate::widgets::{self, ButtonKind};
use vn_ui::icons::Icon;
use vn_ui::theme::{TextRole, Theme};

/// Draw the settings surface.
pub fn show(ui: &mut egui::Ui, theme: &Theme, world: &World, state: &mut State, actions: &mut Vec<Action>) {
    appearance(ui, theme, state, actions);
    ui.add_space(theme.spacing.xl);
    releases(ui, theme, world, state, actions);
    ui.add_space(theme.spacing.xl);
    storage(ui, theme, world, actions);
}

/// Theme choice.
fn appearance(ui: &mut egui::Ui, theme: &Theme, state: &mut State, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        widgets::section(ui, theme, "Appearance", None);
        ui.horizontal(|ui| {
            for choice in ThemeChoice::ALL {
                let selected = state.theme_choice == choice;
                if segmented(ui, theme, selected, choice.label()) {
                    state.theme_choice = choice;
                    actions.push(Action::SetTheme(choice));
                }
                ui.add_space(theme.spacing.sm);
            }
        });
        ui.add_space(theme.spacing.sm);
        ui.label(
            RichText::new("System follows whatever the operating system is set to.")
                .font(theme.font(TextRole::Caption))
                .color(theme.palette.text_3),
        );
    });
}

/// What is read, and how it is cached.
fn releases(ui: &mut egui::Ui, theme: &Theme, world: &World, state: &mut State, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "Releases",
            Some(
                "Apart from the check when the window opens, nothing is read on a schedule. A \
                 repository is asked when you press Check for updates, and the answer is kept \
                 so that asking twice in a row does not spend a second request.",
            ),
        );

        let mut prerelease = state.prerelease;
        if ui
            .checkbox(&mut prerelease, "Offer pre-releases as well as finished releases")
            .changed()
        {
            state.prerelease = prerelease;
            actions.push(Action::SetPrerelease(prerelease));
        }

        let mut offline = world.offline;
        if ui
            .checkbox(&mut offline, "Offline mode — never contact GitHub")
            .changed()
        {
            actions.push(Action::SetOffline(offline));
        }

        ui.add_space(theme.spacing.lg);
        widgets::separator(ui, theme);

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Cached release feeds")
                        .font(theme.strong(TextRole::Label))
                        .color(theme.palette.text),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("{} response(s) held locally.", world.cache_entries))
                        .font(theme.font(TextRole::Caption))
                        .color(theme.palette.text_2),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(
                    ui,
                    theme,
                    ButtonKind::Secondary,
                    Some(Icon::Trash),
                    "Forget cached feeds",
                    true,
                )
                .clicked()
                {
                    actions.push(Action::ClearCache);
                }
            });
        });
    });
}

/// Where things live, and where they deliberately do not.
fn storage(ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "Storage",
            Some("Where the launcher keeps what it knows — and the one folder it will never touch."),
        );

        widgets::field(ui, theme, "Your catalog entries", &world.user_catalog, true);
        ui.add_space(theme.spacing.sm);
        ui.label(
            RichText::new(if world.user_catalog_exists {
                "This file exists and is merged over the built-in catalog."
            } else {
                "This file does not exist yet; the launcher is using only what it ships with."
            })
            .font(theme.font(TextRole::Caption))
            .color(theme.palette.text_2),
        );

        ui.add_space(theme.spacing.lg);
        widgets::separator(ui, theme);
        ui.add_space(theme.spacing.lg);

        widgets::overline(ui, theme, "Installing");
        ui.add_space(theme.spacing.sm);
        ui.label(
            RichText::new(
                "Not switched on in this build. The plan puts programs in one per-user suite \
                 folder — a versioned directory per release and a `current` pointer — while each \
                 application keeps its own data where it already does: .vn-finance, .vn-ranger, \
                 and so on. The launcher will never delete an application's data folder.",
            )
            .font(theme.font(TextRole::Caption))
            .color(theme.palette.text_2),
        );
        ui.add_space(theme.spacing.md);
        if widgets::button(
            ui,
            theme,
            ButtonKind::Secondary,
            Some(Icon::External),
            "Read the plan",
            true,
        )
        .clicked()
        {
            actions.push(Action::OpenUrl(crate::PLAN_URL.to_owned()));
        }
    });
}

/// One option in a segmented control.
fn segmented(ui: &mut egui::Ui, theme: &Theme, selected: bool, label: &str) -> bool {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme.strong(TextRole::Label),
        theme.palette.text,
    );
    let size = vec2(galley.size().x + theme.spacing.lg * 2.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let (fill, stroke, foreground) = if selected {
            (theme.palette.accent, Stroke::NONE, theme.palette.accent_fg)
        } else if response.hovered() {
            (
                theme.palette.surface_3,
                Stroke::new(1.0, theme.palette.border_2),
                theme.palette.text,
            )
        } else {
            (
                theme.palette.surface_2,
                Stroke::new(1.0, theme.palette.border),
                theme.palette.text_2,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            theme.radii.corner_medium(),
            fill,
            stroke,
            StrokeKind::Inside,
        );
        painter.galley(
            pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            foreground,
        );
    }

    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if selected {
        response.on_hover_text("Selected")
    } else {
        response
    }
    .clicked()
}
