//! The interface root: the page area and the dispatcher.
//!
//! [`Ui`] holds only what is a matter of *what is on screen* — which tab, what has
//! been typed, what is selected. Everything else arrives in a [`World`] and leaves
//! as an [`Action`], so this file never reads a config file, never makes a request
//! and never starts a process.
//!
//! The window's frame — top bar, grouped rail, page header, notice and the theme
//! switch — is `vn_shell::Chrome`, drawn by the application. [`Ui::page`] draws the
//! body below that header and returns the actions it wants; the application joins the
//! two because this crate must not depend on eframe.

use egui::{Margin, RichText, vec2};

use crate::look::ThemeChoice;
use crate::model::{Action, LibraryView, ProbeReport, Tab, World};
use crate::views::{self};
use crate::widgets::{self, ButtonKind};
use vn_ui::icons::Icon;
use vn_ui::theme::{TextRole, Theme};

/// The interface's own state.
#[derive(Debug, Clone)]
pub struct Ui {
    /// The destination currently shown.
    pub tab: Tab,
    /// The search text.
    pub search: String,
    /// The app whose detail page is open.
    pub selected: Option<String>,
    /// How the library is laid out.
    pub view: LibraryView,
    /// The app whose removal is being confirmed.
    pub confirm_remove: Option<String>,
    /// The theme the person chose.
    pub theme_choice: ThemeChoice,
    /// Whether pre-releases are offered.
    pub prerelease: bool,
    /// What has been typed into the add-repository field.
    pub add_input: String,
    /// Where the app being added already lives on this machine.
    pub local_input: String,
    /// What the last probe of a repository found.
    pub probe: Option<ProbeReport>,
    /// Whether a probe is in flight.
    pub probing: bool,
    /// Whether the check-for-updates confirmation is open.
    pub confirm_check: bool,
    /// The theme last installed, so the style is not rebuilt every frame.
    applied: Option<(ThemeChoice, bool)>,
}

impl Ui {
    /// A fresh interface.
    #[must_use]
    pub fn new(theme_choice: ThemeChoice, prerelease: bool, view: LibraryView) -> Self {
        Self {
            tab: Tab::Library,
            search: String::new(),
            selected: None,
            view,
            confirm_remove: None,
            theme_choice,
            prerelease,
            add_input: String::new(),
            local_input: String::new(),
            probe: None,
            probing: false,
            confirm_check: false,
            applied: None,
        }
    }

    /// Install the theme when the choice or the system's preference has changed.
    ///
    /// Only the style is (re)applied here. The typefaces are registered once, before
    /// the first frame, by the shell: `set_fonts` lands on the next pass, and text
    /// drawn with a family that is not bound yet panics.
    fn sync_theme(&mut self, ctx: &egui::Context) -> Theme {
        let system_dark = !matches!(ctx.system_theme(), Some(egui::Theme::Light));
        let theme = crate::look::theme(self.theme_choice, system_dark);
        if self.applied != Some((self.theme_choice, system_dark)) {
            crate::look::apply(ctx, self.theme_choice, system_dark);
            self.applied = Some((self.theme_choice, system_dark));
        }
        theme
    }

    /// Whether the window should be dark, resolving a `System` choice.
    #[must_use]
    pub fn is_dark(&self, ctx: &egui::Context) -> bool {
        let system = !matches!(ctx.system_theme(), Some(egui::Theme::Light));
        crate::look::theme(self.theme_choice, system).dark
    }

    /// Record a palette chosen in the shell's top bar.
    pub fn set_dark(&mut self, dark: bool) {
        self.theme_choice = if dark {
            ThemeChoice::Dark
        } else {
            ThemeChoice::Light
        };
        self.applied = None;
    }

    /// Draw the page area only, for a host that owns the chrome.
    ///
    /// `vn-shell::Chrome` draws the top bar, the rail and the page header; this is the
    /// body below the header, returned as actions. `vnl-ui` cannot call the shell itself
    /// (it must not depend on eframe), so the application joins the two.
    pub fn page(&mut self, ui: &mut egui::Ui, world: &World) -> Vec<Action> {
        let mut actions = Vec::new();
        let ctx = ui.ctx().clone();
        let theme = self.sync_theme(&ctx);
        self.content(ui, &theme, world, &mut actions);
        if self.confirm_check {
            self.confirm_window(&ctx, &theme, world, &mut actions);
        }
        if self.confirm_remove.is_some() {
            self.remove_window(&ctx, &theme, world, &mut actions);
        }
        actions
    }

    fn content(&mut self, ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
        let detail =
            self.tab == Tab::Library && self.selected.as_deref().is_some_and(|id| world.app(id).is_some());
        if self.tab == Tab::Library && self.selected.is_some() && !detail {
            // The app was removed between the click and this frame.
            self.selected = None;
        }

        match self.tab {
            Tab::Library => match self.selected.clone() {
                Some(_) if detail => views::detail::show(ui, theme, world, self, actions),
                _ => views::library::show(
                    ui,
                    theme,
                    world,
                    &self.search,
                    self.view,
                    &mut self.confirm_remove,
                    actions,
                ),
            },
            Tab::Updates => views::updates::show(ui, theme, world, actions),
            // The application draws `vn_shell::logs::Logs` for this screen; the
            // interface crate cannot depend on the shell.
            Tab::Log => {}
            Tab::Discover => views::discover::show(ui, theme, world, self, actions),
            Tab::Settings => views::settings::show(ui, theme, world, self, actions),
            Tab::About => views::about::show(ui, theme, world, actions),
        }
    }

    /// Ask before reading every repository.
    ///
    /// The top-bar button used to refresh on the spot. A check is not free — it is one
    /// request per repository against an anonymous rate limit of sixty an hour — so it
    /// asks first, and says what pressing yes will spend.
    fn confirm_window(
        &mut self,
        ctx: &egui::Context,
        theme: &Theme,
        world: &World,
        actions: &mut Vec<Action>,
    ) {
        let mut open = self.confirm_check;
        let frame = egui::Frame::new()
            .fill(theme.palette.surface_2)
            .stroke(egui::Stroke::new(1.0, theme.palette.border))
            .corner_radius(theme.radii.corner_large())
            .inner_margin(Margin::same(theme.spacing.xl as i8));

        let count = world.apps.len();
        egui::Window::new("Check for updates")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_max_width(380.0);
                ui.label(
                    RichText::new(match count {
                        0 => "Check for a newer vn-launcher?".to_owned(),
                        1 => "Check for a newer release of the one repository you track, \
                              and of vn-launcher itself?"
                            .to_owned(),
                        n => format!(
                            "Check for newer releases of all {n} repositories, and of \
                             vn-launcher itself?"
                        ),
                    })
                    .font(theme.font(TextRole::Body))
                    .color(theme.palette.text),
                );
                ui.add_space(theme.spacing.sm);
                ui.label(
                    RichText::new(if count == 0 {
                        "That is one request to GitHub's public API for the launcher, as an \
                         anonymous guest. The answer is kept, so a second check in a row does \
                         not spend a second request."
                    } else {
                        "That is one request per repository, plus one for the launcher, to \
                         GitHub's public API as an anonymous guest. Answers are kept, so a \
                         second check in a row does not spend a second request."
                    })
                    .font(theme.font(TextRole::Caption))
                    .color(theme.palette.text_2),
                );
                ui.add_space(theme.spacing.lg);

                ui.columns(2, |columns| {
                    let yes = widgets::button_full(
                        &mut columns[0],
                        theme,
                        ButtonKind::Primary,
                        Some(Icon::Refresh),
                        "Yes, check",
                        true,
                    );
                    if yes.clicked() {
                        actions.push(Action::Refresh);
                        actions.push(Action::CheckLauncherUpdate);
                        self.confirm_check = false;
                    }

                    let no = widgets::button_full(
                        &mut columns[1],
                        theme,
                        // Secondary rather than Ghost: in a two-button question an
                        // unbordered "No" reads as a label, not as something to press.
                        ButtonKind::Secondary,
                        Some(Icon::Close),
                        "No",
                        true,
                    );
                    if no.clicked() {
                        self.confirm_check = false;
                    }
                });
            });

        // The title bar's own close button flips `open` rather than calling back, so
        // without this the window would close for one frame and return the next.
        if !open {
            self.confirm_check = false;
        }
    }

    /// Ask before taking an app out of the launcher.
    ///
    /// The dialog states both halves of what removal is — the entry, and the files —
    /// because they have different consequences. The entry can be added back from the
    /// Add repository tab; the deleted copy cannot, so it is named before it goes.
    fn remove_window(
        &mut self,
        ctx: &egui::Context,
        theme: &Theme,
        world: &World,
        actions: &mut Vec<Action>,
    ) {
        let Some(id) = self.confirm_remove.clone() else {
            return;
        };
        let Some(card) = world.app(&id) else {
            // The app is already gone — the card was removed by something else between
            // the click and this frame. A dialog about nothing is worse than none.
            self.confirm_remove = None;
            return;
        };

        let name = card.entry.name.clone();
        let install_dir = format!("{}/{id}", world.install_root);
        // Only a copy the launcher recorded as its own can be deleted. Until installing
        // lands, that is no app at all — and printing a folder the plan has not settled
        // would be a promise about a layout that does not exist.
        let managed = card.install.is_managed();

        let mut open = true;
        let frame = egui::Frame::new()
            .fill(theme.palette.surface_2)
            .stroke(egui::Stroke::new(1.0, theme.palette.border))
            .corner_radius(theme.radii.corner_large())
            .inner_margin(Margin::same(theme.spacing.xl as i8));

        egui::Window::new(format!("Remove {name}?"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                ui.label(
                    RichText::new(format!(
                        "The launcher will stop tracking {name}, and will not check \
                         {} again.",
                        card.entry.repo.slug()
                    ))
                    .font(theme.font(TextRole::Body))
                    .color(theme.palette.text),
                );

                ui.add_space(theme.spacing.md);
                if managed {
                    widgets::field(ui, theme, "Files it would delete", &install_dir, true);
                    ui.add_space(theme.spacing.xs);
                    ui.label(
                        RichText::new(
                            "Only the copy the launcher installed, in that folder. An app found \
                             on PATH, in a folder you named, or in a clone is never deleted.",
                        )
                        .font(theme.font(TextRole::Caption))
                        .color(theme.palette.text_2),
                    );
                } else {
                    ui.label(
                        RichText::new(
                            "Nothing was installed by the launcher, so no files are deleted — only \
                             the entry goes. An app found on PATH, in a folder you named, or in a \
                             clone is never touched.",
                        )
                        .font(theme.font(TextRole::Caption))
                        .color(theme.palette.text_2),
                    );
                }

                ui.add_space(theme.spacing.lg);
                ui.columns(2, |columns| {
                    let remove = widgets::button_full(
                        &mut columns[0],
                        theme,
                        ButtonKind::Danger,
                        Some(Icon::Trash),
                        "Remove it",
                        true,
                    );
                    if remove.clicked() {
                        actions.push(Action::RemoveApp(id.clone()));
                        self.confirm_remove = None;
                    }

                    let keep = widgets::button_full(
                        &mut columns[1],
                        theme,
                        ButtonKind::Secondary,
                        Some(Icon::Close),
                        "Keep it",
                        true,
                    );
                    if keep.clicked() {
                        self.confirm_remove = None;
                    }
                });
            });

        if !open {
            self.confirm_remove = None;
        }
    }
}

/// Seconds since the Unix epoch.
#[must_use]
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}
