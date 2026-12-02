//! Preferences.
//!
//! Two absences here are deliberate and stated on the page: there is no token field
//! and no sign-in, because the launcher only ever reads public repositories as an
//! anonymous guest, and `docs/RELEASES.md` explains why installing is not offered
//! yet.
//!
//! There is also no update *schedule*. The launcher never asks about its own
//! releases in the background; there is one button, and it is pressed on purpose.

use egui::{CornerRadius, RichText, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::app::Ui as State;
use crate::icons::Icon;
use crate::model::{Action, World};
use crate::theme::{RADIUS_MD, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XL, Theme, ThemeChoice};
use crate::widgets::{self, ButtonKind};

/// Draw the settings surface.
pub fn show(ui: &mut egui::Ui, theme: &Theme, world: &World, state: &mut State, actions: &mut Vec<Action>) {
    appearance(ui, theme, state, actions);
    ui.add_space(SPACE_XL);
    releases(ui, theme, world, state, actions);
    ui.add_space(SPACE_XL);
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
                ui.add_space(SPACE_SM);
            }
        });
        ui.add_space(SPACE_SM);
        ui.label(
            RichText::new("System follows whatever the operating system is set to.")
                .font(theme.text.small.clone())
                .color(theme.palette.text_tertiary),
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

        ui.add_space(SPACE_LG);
        widgets::separator(ui, theme);

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Cached release feeds")
                        .font(theme.text.label.clone())
                        .color(theme.palette.text_primary),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("{} response(s) held locally.", world.cache_entries))
                        .font(theme.text.small.clone())
                        .color(theme.palette.text_secondary),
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
        ui.add_space(SPACE_SM);
        ui.label(
            RichText::new(if world.user_catalog_exists {
                "This file exists and is merged over the built-in catalog."
            } else {
                "This file does not exist yet; the launcher is using only what it ships with."
            })
            .font(theme.text.small.clone())
            .color(theme.palette.text_secondary),
        );

        ui.add_space(SPACE_LG);
        widgets::separator(ui, theme);
        ui.add_space(SPACE_LG);

        widgets::overline(ui, theme, "Installing");
        ui.add_space(SPACE_SM);
        ui.label(
            RichText::new(
                "Not switched on in this build. The plan puts programs in one per-user suite \
                 folder — a versioned directory per release and a `current` pointer — while each \
                 application keeps its own data where it already does: .vn-finance, .vn-ranger, \
                 and so on. The launcher will never delete an application's data folder.",
            )
            .font(theme.text.small.clone())
            .color(theme.palette.text_secondary),
        );
        ui.add_space(SPACE_MD);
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
        theme.text.label.clone(),
        theme.palette.text_primary,
    );
    let size = vec2(galley.size().x + SPACE_LG * 2.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let (fill, stroke, foreground) = if selected {
            (theme.palette.accent, Stroke::NONE, theme.palette.on_accent)
        } else if response.hovered() {
            (
                theme.palette.bg_hover,
                Stroke::new(1.0, theme.palette.border_strong),
                theme.palette.text_primary,
            )
        } else {
            (
                theme.palette.bg_elevated,
                Stroke::new(1.0, theme.palette.border_subtle),
                theme.palette.text_secondary,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(RADIUS_MD),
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
