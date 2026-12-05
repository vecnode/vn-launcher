//! About: what this application is, what it does with a network, and what it does not
//! do yet.
//!
//! The page exists because a launcher that installs other people's software owes a
//! plain account of itself. The same three cards appear in vn-finance and vn-ranger,
//! and the sentences here are the ones the code can actually keep: nothing is claimed
//! about a future build, and every absence is named rather than left for a person to
//! discover by pressing a button that does not exist.

use egui::{RichText, Sense, vec2};

use crate::icons::Icon;
use crate::model::{Action, LauncherUpdate, Tone, World};
use crate::theme::{SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XL, SPACE_XS, Theme};
use crate::widgets::{self, ButtonKind};

/// Draw the About page.
pub fn show(ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
    identity(ui, theme, actions);
    ui.add_space(SPACE_XL);
    behaviour(ui, theme);
    ui.add_space(SPACE_XL);
    privacy(ui, theme, world);
    ui.add_space(SPACE_XL);
    update(ui, theme, world, actions);
    ui.add_space(SPACE_XL);
    pending(ui, theme, actions);
    ui.add_space(SPACE_XL);
    colophon(ui, theme, world);
}

/// The mark, the name, and the one sentence it stands behind.
fn identity(ui: &mut egui::Ui, theme: &Theme, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
            crate::icons::paint(ui.painter(), Icon::Crystal, rect, theme.palette.text_primary, 0.0);
            ui.add_space(SPACE_MD);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("vn-launcher")
                        .font(theme.text.title.clone())
                        .color(theme.palette.text_primary),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("Version {}", vnl_core::VERSION))
                        .font(theme.text.mono.clone())
                        .color(theme.palette.text_tertiary),
                );
            });
        });

        ui.add_space(SPACE_LG);
        ui.label(
            RichText::new(
                "OSS personal application launcher in pure Rust. It shows which repositories \
                 are tracked, what each one publishes, and which of their attached files \
                 belongs on this machine.",
            )
            .font(theme.text.body.clone())
            .color(theme.palette.text_secondary),
        );

        ui.add_space(SPACE_LG);
        if widgets::button(
            ui,
            theme,
            ButtonKind::Secondary,
            Some(Icon::External),
            "The repository",
            true,
        )
        .clicked()
        {
            actions.push(Action::OpenUrl(format!(
                "https://github.com/{}",
                crate::LAUNCHER_REPO
            )));
        }
    });
}

/// What it helps with, and what it will not do.
fn behaviour(ui: &mut egui::Ui, theme: &Theme) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "What it does",
            Some("Three jobs, and no more. Everything the window shows comes from one of them."),
        );
        for line in [
            "Reads the public releases of every repository in its catalog.",
            "Picks the attached file that belongs on this machine — and says so plainly when none does.",
            "Starts an app that is already installed, and removes only what the launcher itself put there.",
        ] {
            widgets::icon_label(ui, theme, Icon::Check, line, Tone::Success);
            ui.add_space(SPACE_SM);
        }

        ui.add_space(SPACE_MD);
        widgets::overline(ui, theme, "What it does not do");
        ui.add_space(SPACE_SM);
        for line in [
            "It does not download, install or update an app yet. That is a plan, not a button.",
            "It does not ask for an account, a token or a sign-in.",
            "It does not claim to have installed something it merely found on this machine.",
        ] {
            widgets::icon_label(ui, theme, Icon::Info, line, Tone::Neutral);
            ui.add_space(SPACE_SM);
        }
    });
}

/// What happens to the network, stated as it is rather than as a slogan.
fn privacy(ui: &mut egui::Ui, theme: &Theme, world: &World) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "Privacy",
            Some("The launcher is a guest of GitHub's public API, and it behaves like one."),
        );
        for line in [
            "No account, no token, no telemetry.",
            "GitHub is read when the window opens and when you press Check for updates — never on a schedule and never in the background. The answer is kept on this computer, so a second check in a row spends no request.",
            "What leaves this machine is one HTTPS request per repository, carrying nothing that identifies you.",
        ] {
            widgets::icon_label(ui, theme, Icon::Lock, line, Tone::Info);
            ui.add_space(SPACE_SM);
        }

        ui.add_space(SPACE_LG);
        widgets::field(ui, theme, "Your catalog entries", &world.user_catalog, true);
        ui.add_space(SPACE_XS);
        ui.label(
            RichText::new(if world.user_catalog_exists {
                "This file exists and is merged over the one the launcher ships with."
            } else {
                "Nothing has been added yet, so the launcher is using only what it ships with."
            })
            .font(theme.text.small.clone())
            .color(theme.palette.text_secondary),
        );
    });
}

/// The launcher's own version, and the one button that asks about a newer one.
fn update(ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "The launcher's own release",
            Some(
                "This is not a schedule. Nothing is asked in the background; the question is \
                 put only when this button is pressed.",
            ),
        );

        let checking = world.update.is_checking();
        let (icon, tone, message) = describe_update(&world.update);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                widgets::icon_label(ui, theme, icon, &message, tone);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let response = widgets::button(
                    ui,
                    theme,
                    ButtonKind::Primary,
                    Some(Icon::Download),
                    "Update",
                    !checking && !world.offline,
                );
                if response.clicked() {
                    actions.push(Action::CheckLauncherUpdate);
                }
                if world.offline {
                    response.on_hover_text("Offline mode is on, so GitHub will not be asked");
                } else if checking {
                    response.on_hover_text("Already asking GitHub");
                } else {
                    response.on_hover_text("Ask whether a newer release of vn-launcher exists");
                }
            });
        });

        if let LauncherUpdate::Available { url, .. } = &world.update
            && widgets::button(
                ui,
                theme,
                ButtonKind::Secondary,
                Some(Icon::External),
                "Open the release page",
                true,
            )
            .clicked()
        {
            actions.push(Action::OpenUrl(url.clone()));
        }
    });
}

/// How the launcher's own update check should read.
fn describe_update(update: &LauncherUpdate) -> (Icon, Tone, String) {
    match update {
        LauncherUpdate::Unknown => (
            Icon::Info,
            Tone::Neutral,
            "Press Update to ask whether a newer release exists.".to_owned(),
        ),
        LauncherUpdate::Checking => (Icon::Refresh, Tone::Info, "Asking GitHub…".to_owned()),
        LauncherUpdate::UpToDate => (
            Icon::Check,
            Tone::Success,
            format!("{} is the newest release.", vnl_core::VERSION),
        ),
        LauncherUpdate::Available { version, .. } => (
            Icon::Download,
            Tone::Accent,
            format!("vn-launcher {version} has been released."),
        ),
        LauncherUpdate::NoReleases => (
            Icon::Info,
            Tone::Neutral,
            "This repository publishes no releases yet, so there is nothing to compare \
             against."
                .to_owned(),
        ),
        LauncherUpdate::Failed(reason) => (Icon::Alert, Tone::Danger, format!("Could not check: {reason}")),
    }
}

/// What is deliberately not switched on, with the documents that explain why.
fn pending(ui: &mut egui::Ui, theme: &Theme, actions: &mut Vec<Action>) {
    widgets::card(ui, theme, |ui| {
        widgets::section(
            ui,
            theme,
            "Not switched on yet",
            Some(
                "Downloading, installing and updating arrive together, once every repository \
                 publishes releases the same way. Removing an app is available today.",
            ),
        );
        ui.horizontal(|ui| {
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
            ui.add_space(SPACE_SM);
            if widgets::button(
                ui,
                theme,
                ButtonKind::Ghost,
                Some(Icon::External),
                "Read the release convention",
                true,
            )
            .clicked()
            {
                actions.push(Action::OpenUrl(crate::RELEASE_CONVENTION_URL.to_owned()));
            }
        });
    });
}

/// The small print: licence, typefaces, and the machine this build is for.
fn colophon(ui: &mut egui::Ui, theme: &Theme, world: &World) {
    widgets::card(ui, theme, |ui| {
        widgets::overline(ui, theme, "Colophon");
        ui.add_space(SPACE_SM);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                widgets::field(ui, theme, "Licence", "AGPL-3.0-only", false);
                ui.add_space(SPACE_MD);
                widgets::field(
                    ui,
                    theme,
                    "This machine",
                    &world
                        .target
                        .map_or_else(|| "unknown".to_owned(), |target| {
                            format!("{} ({})", target.os.token(), target.arch.token())
                        }),
                    false,
                );
            });
            ui.add_space(SPACE_XL);
            ui.vertical(|ui| {
                widgets::field(ui, theme, "Typefaces", "Inter · JetBrains Mono", false);
                ui.add_space(SPACE_MD);
                widgets::field(ui, theme, "Their licence", "SIL Open Font License 1.1", false);
            });
        });
        ui.add_space(SPACE_LG);
        ui.label(
            RichText::new(
                "The mark, the icons and the whole interface are drawn by the application. \
                 There is no web view, no bundled browser and no JavaScript build step.",
            )
            .font(theme.text.small.clone())
            .color(theme.palette.text_tertiary),
        );
    });
}
