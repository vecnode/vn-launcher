//! The interface root: the frame, the rail and the dispatcher.
//!
//! [`Ui`] holds only what is a matter of *what is on screen* — which tab, what has
//! been typed, what is selected. Everything else arrives in a [`World`] and leaves
//! as an [`Action`], so this file never reads a config file, never makes a request
//! and never starts a process.
//!
//! The frame is the suite's: a top bar carrying the mark and the product name, a rail
//! of grouped destinations below it, a page header inside the content, and a foot that
//! states what the window does with a network. vn-finance and vn-ranger draw the same
//! frame, which is what makes the three applications feel like one family rather than
//! three programs that happen to be written in Rust.
//!
//! egui 0.36 lays panels out *inside a `Ui`* rather than against a `Context`, which
//! is why [`Ui::show`] takes one: the shell's `eframe::App::ui` hands it the root.

use egui::{CornerRadius, Layout, Margin, Rect, RichText, Sense, pos2, vec2};

use crate::icons::{self, Icon};
use crate::model::{Action, LibraryView, ProbeReport, Tab, Tone, World};
use crate::theme::{
    CONTENT_MARGIN, CONTENT_MAX_WIDTH, Palette, RADIUS_LG, RAIL_FOOT, RAIL_ROW, SIDEBAR_WIDTH, SPACE_LG,
    SPACE_MD, SPACE_SM, SPACE_XL, SPACE_XS, TOPBAR_HEIGHT, Theme, ThemeChoice,
};
use crate::views::{self};
use crate::widgets::{self, ButtonKind};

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

    /// Draw a frame and collect what was asked for.
    pub fn show(&mut self, root: &mut egui::Ui, world: &World) -> Vec<Action> {
        let mut actions = Vec::new();
        let ctx = root.ctx().clone();
        let theme = self.sync_theme(&ctx);
        // The title bar is the one surface egui does not paint; on Windows its caption
        // needs a second message once the window is up. See `vn-ui`'s theme module.
        vn_ui::theme::refresh_window_theme(&ctx);

        // The top bar first, so it runs the whole width of the window and the rail
        // starts beneath it — the arrangement vn-finance and vn-ranger use.
        egui::Panel::top("vnl-top")
            .exact_size(TOPBAR_HEIGHT)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme.palette.bg_panel)
                    .inner_margin(Margin::symmetric(SPACE_XL as i8, SPACE_SM as i8)),
            )
            .show(root, |ui| self.top_bar(ui, &theme, world));

        egui::Panel::left("vnl-nav")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme.palette.bg_panel)
                    .inner_margin(Margin::ZERO),
            )
            .show(root, |ui| self.rail(ui, &theme, world, &mut actions));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme.palette.bg_base)
                    .inner_margin(Margin::symmetric(CONTENT_MARGIN as i8, SPACE_LG as i8)),
            )
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // A maximum, not a width: on a narrower window the viewport wins.
                        ui.set_max_width(ui.available_width().min(CONTENT_MAX_WIDTH));
                        self.content(ui, &theme, world, &mut actions, true);
                    });
            });

        if self.confirm_check {
            self.confirm_window(&ctx, &theme, world, &mut actions);
        }
        if self.confirm_remove.is_some() {
            self.remove_window(&ctx, &theme, world, &mut actions);
        }

        self.shortcuts(&ctx);
        actions
    }

    /// Install the theme when the choice or the system's preference has changed.
    ///
    /// Only the style is (re)applied here. The typefaces are registered once, before
    /// the first frame, by the shell: `set_fonts` lands on the next pass, and text
    /// drawn with a family that is not bound yet panics.
    fn sync_theme(&mut self, ctx: &egui::Context) -> Theme {
        let system_dark = !matches!(ctx.system_theme(), Some(egui::Theme::Light));
        let theme = Theme::resolve(self.theme_choice, system_dark);
        if self.applied != Some((self.theme_choice, system_dark)) {
            theme.apply(ctx);
            self.applied = Some((self.theme_choice, system_dark));
        }
        theme
    }

    /// The bar above the whole window: the product, and the one action that reads it.
    ///
    /// The page's own title lives in the content header, not here. Two titles for one
    /// window was the old arrangement, and it made the page look as though it started
    /// twice.
    fn top_bar(&mut self, ui: &mut egui::Ui, theme: &Theme, world: &World) {
        let palette = theme.palette;
        ui.horizontal_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            icons::paint(ui.painter(), Icon::Crystal, rect, palette.text_primary, 0.0);
            ui.add_space(SPACE_MD);

            ui.vertical(|ui| {
                // Two lines that belong together: the window's gap is a paragraph gap,
                // and here it would separate a name from its own sentence.
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new("vn-launcher")
                        .font(theme.text.title.clone())
                        .color(palette.text_primary),
                );
                ui.label(
                    RichText::new("OSS personal application launcher in pure Rust")
                        .font(theme.text.small.clone())
                        .color(palette.text_tertiary),
                );
            });

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                // One action, two questions: the tracked applications and the launcher
                // itself are both releases in a repository. A person pressing this is
                // asking "is anything newer", not "is any application newer".
                let checking = world.busy || world.update.is_checking();
                let check = widgets::button(
                    ui,
                    theme,
                    ButtonKind::Primary,
                    Some(Icon::Refresh),
                    "Check for updates",
                    !checking,
                );
                if check.clicked() {
                    // Reading every repository is one request each against an anonymous
                    // rate limit, so it asks first rather than spending them on a click
                    // that was only meant to look.
                    self.confirm_check = true;
                }
                check.on_hover_text(
                    "Read every repository's public releases, and check for a newer \
                     vn-launcher. It asks before spending a request.",
                );

                if checking {
                    ui.add_space(SPACE_MD);
                    ui.spinner();
                    ui.label(
                        RichText::new("Checking…")
                            .font(theme.text.small.clone())
                            .color(palette.text_tertiary),
                    );
                } else if let Some(at) = world.checked_at {
                    ui.add_space(SPACE_MD);
                    ui.label(
                        RichText::new(format!("Checked {}", vn_core::time::Age::between(now_unix(), at)))
                            .font(theme.text.small.clone())
                            .color(palette.text_tertiary),
                    );
                }

                if world.offline {
                    ui.add_space(SPACE_MD);
                    widgets::badge(ui, theme, "Offline", Tone::Warning);
                }
            });
        });
    }

    /// The rail: three groups of destinations, then the foot that states the privacy.
    ///
    /// No brand here. The top bar already says "vn-launcher", and a second copy at the
    /// top of the rail was two titles for one window. The foot is a panel of its own,
    /// so the version stays at the bottom however many groups the rail holds.
    fn rail(&mut self, ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
        // A navigation list is not a page of prose: the rows are 34 high on their own,
        // and the 8-point gap the rest of the window uses turns five rows into a list
        // that needs the height of a laptop.
        ui.spacing_mut().item_spacing.y = 2.0;

        egui::Panel::bottom("vnl-rail-foot")
            .exact_size(RAIL_FOOT)
            .frame(
                egui::Frame::new()
                    .fill(theme.palette.bg_panel)
                    .inner_margin(Margin::symmetric(18, 10)),
            )
            .show(ui, |ui| self.rail_foot(ui, theme));

        let counters = Counters::new(world);
        let mut previous_group = "";
        for tab in Tab::ALL {
            if tab.group() != previous_group {
                ui.add_space(SPACE_MD);
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    widgets::micro_label(ui, theme, tab.group(), theme.palette.text_tertiary);
                });
                ui.add_space(2.0);
                previous_group = tab.group();
            }
            self.rail_item(ui, theme, tab, counters.count_for(tab), actions);
        }
    }

    /// One destination in the rail.
    ///
    /// Selected is a tinted row with a three-point bar at the very left, which is the
    /// same treatment vn-ranger gives its rail. The row does not round its corners:
    /// the bar has to reach the rail's edge to read as a margin marker rather than as
    /// a floating button.
    fn rail_item(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        tab: Tab,
        count: Option<(usize, bool)>,
        actions: &mut Vec<Action>,
    ) {
        let palette = theme.palette;
        let selected = self.tab == tab;
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), RAIL_ROW), Sense::click());

        if ui.is_rect_visible(rect) {
            if selected {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::ZERO,
                    Palette::tint(palette.accent, if theme.dark { 42 } else { 28 }),
                );
                ui.painter().rect_filled(
                    Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
                    CornerRadius::ZERO,
                    palette.accent,
                );
            } else if response.hovered() {
                ui.painter()
                    .rect_filled(rect, CornerRadius::ZERO, palette.bg_hover);
            }

            let foreground = if selected {
                palette.accent
            } else {
                palette.text_secondary
            };
            let icon_rect =
                Rect::from_min_size(pos2(rect.left() + 18.0, rect.center().y - 7.5), vec2(15.0, 15.0));
            icons::paint(
                ui.painter(),
                tab.icon(),
                icon_rect,
                if selected {
                    palette.accent
                } else {
                    palette.text_tertiary
                },
                1.5,
            );

            let label =
                ui.painter()
                    .layout_no_wrap(tab.label().to_owned(), theme.text.body.clone(), foreground);
            let label_left = rect.left() + 43.0;
            let label_width = label.size().x;
            ui.painter().galley(
                pos2(label_left, rect.center().y - label.size().y / 2.0),
                label,
                foreground,
            );

            if let Some((value, urgent)) = count.filter(|(value, _)| *value > 0) {
                let (ink, fill) = if urgent {
                    (palette.danger, Palette::tint(palette.danger, 40))
                } else {
                    (palette.text_secondary, palette.bg_active)
                };
                let badge = ui
                    .painter()
                    .layout_no_wrap(value.to_string(), theme.text.micro.clone(), ink);
                let size = badge.size() + vec2(12.0, 3.0);
                let badge_rect = Rect::from_min_size(
                    pos2(rect.right() - 18.0 - size.x, rect.center().y - size.y / 2.0),
                    size,
                );
                // Only if there is room between the label and the edge. A badge that
                // landed on the word it counts would be worse than no badge.
                if badge_rect.left() > label_left + label_width + SPACE_SM {
                    ui.painter().rect_filled(badge_rect, CornerRadius::same(9), fill);
                    ui.painter().galley(
                        pos2(
                            badge_rect.left() + 6.0,
                            badge_rect.center().y - badge.size().y / 2.0,
                        ),
                        badge,
                        ink,
                    );
                }
            }
        }

        if response.clicked() {
            self.tab = tab;
            if tab == Tab::Library {
                // Pressing the destination you are already inside means "show me the
                // library", not "keep the detail page I left open".
                self.selected = None;
            }
            actions.push(Action::SetTab(tab));
        }
        response
            .on_hover_text(tab.subtitle())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    /// The foot of the rail: what leaves this machine, and which build this is.
    fn rail_foot(&self, ui: &mut egui::Ui, theme: &Theme) {
        let palette = theme.palette;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
            icons::paint(ui.painter(), Icon::Lock, rect, palette.success, 1.4);
            ui.add_space(SPACE_XS);
            ui.label(
                RichText::new("No account · no telemetry")
                    .font(theme.text.micro.clone())
                    .color(palette.text_tertiary),
            );
        });
        ui.add_space(2.0);
        ui.label(
            RichText::new(format!("vn-launcher {}", vnl_core::VERSION))
                .font(theme.text.micro.clone())
                .color(palette.text_tertiary),
        );
    }

    /// The page's heading: its title, one line saying what it answers, and the
    /// controls that belong to the page itself.
    fn page_header(&mut self, ui: &mut egui::Ui, theme: &Theme, actions: &mut Vec<Action>) {
        let title = self.tab.label();
        // The Library is a collection, not a question: its title and its cards are the
        // whole page, and a sentence explaining that repositories are repositories was
        // text between a person and what they came for. Every other page keeps the one
        // line that says what it answers.
        let subtitle = if self.tab == Tab::Library {
            ""
        } else {
            self.tab.subtitle()
        };
        let palette = theme.palette;

        ui.horizontal(|ui| {
            // The library's own controls sit at the right end of this row, so the
            // heading is told how much of the width is not its own. Without that the
            // title runs beneath the search field on a narrow window.
            let trailing = if self.tab == Tab::Library { 340.0 } else { 0.0 };
            let heading_width = (ui.available_width() - trailing).max(220.0);
            ui.vertical(|ui| {
                ui.set_width(heading_width);
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new(title)
                        .font(theme.text.display.clone())
                        .color(palette.text_primary),
                );
                if !subtitle.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(subtitle)
                                .font(theme.text.small.clone())
                                .color(palette.text_secondary),
                        )
                        .wrap_mode(egui::TextWrapMode::Truncate),
                    );
                }
            });

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if self.tab != Tab::Library {
                    return;
                }
                // The layout applies to the library itself, so the toggle is offered
                // beside the library and not on a page that is not a collection.
                for view in LibraryView::ALL.into_iter().rev() {
                    let selected = self.view == view;
                    let response = widgets::icon_toggle(ui, theme, view.icon(), selected, view.label(), true);
                    if response.clicked() && !selected {
                        self.view = view;
                        actions.push(Action::SetLibraryView(view));
                    }
                    ui.add_space(SPACE_XS);
                }
                ui.add_space(SPACE_SM);
                widgets::search_field(ui, theme, &mut self.search, 240.0);
            });
        });
        ui.add_space(SPACE_LG);
    }

    /// Messages from the shell.
    fn notices(&mut self, ui: &mut egui::Ui, theme: &Theme, world: &World, actions: &mut Vec<Action>) {
        if world.notices.is_empty() {
            return;
        }
        for (index, notice) in world.notices.iter().enumerate() {
            if widgets::notice_banner(ui, theme, notice).clicked() {
                actions.push(Action::DismissNotice(index));
            }
            ui.add_space(SPACE_SM);
        }
        ui.add_space(SPACE_XS);
    }

    /// The page itself, or the one app's detail page.
    /// Whether the window should be dark, resolving a `System` choice.
    #[must_use]
    pub fn is_dark(&self, ctx: &egui::Context) -> bool {
        let system = !matches!(ctx.system_theme(), Some(egui::Theme::Light));
        Theme::resolve(self.theme_choice, system).dark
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
        let theme = self.sync_theme(ui.ctx());
        self.content(ui, &theme, world, &mut actions, false);
        actions
    }

    fn content(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        world: &World,
        actions: &mut Vec<Action>,
        header: bool,
    ) {
        let detail =
            self.tab == Tab::Library && self.selected.as_deref().is_some_and(|id| world.app(id).is_some());
        if self.tab == Tab::Library && self.selected.is_some() && !detail {
            // The app was removed between the click and this frame.
            self.selected = None;
        }

        if header && !detail {
            self.page_header(ui, theme, actions);
        }
        self.notices(ui, theme, world, actions);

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
            Tab::Discover => views::discover::show(ui, theme, world, self, actions),
            Tab::Settings => views::settings::show(ui, theme, world, self, actions),
            Tab::About => views::about::show(ui, theme, world, actions),
        }
    }

    /// Ctrl+1..5 walks the rail, which is what a keyboard-first person expects of a
    /// list of five destinations.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = ctx.input_mut(|input| {
            (1..=Tab::ALL.len()).find(|number| input.consume_key(egui::Modifiers::COMMAND, key_for(*number)))
        });
        if let Some(index) = pressed
            && let Some(tab) = Tab::ALL.get(index - 1).copied()
        {
            self.tab = tab;
            if tab == Tab::Library {
                self.selected = None;
            }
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
            .fill(theme.palette.bg_elevated)
            .stroke(egui::Stroke::new(1.0, theme.palette.border_subtle))
            .corner_radius(CornerRadius::same(RADIUS_LG))
            .inner_margin(Margin::same(SPACE_XL as i8));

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
                    .font(theme.text.body.clone())
                    .color(theme.palette.text_primary),
                );
                ui.add_space(SPACE_SM);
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
                    .font(theme.text.small.clone())
                    .color(theme.palette.text_secondary),
                );
                ui.add_space(SPACE_LG);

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
            .fill(theme.palette.bg_elevated)
            .stroke(egui::Stroke::new(1.0, theme.palette.border_subtle))
            .corner_radius(CornerRadius::same(RADIUS_LG))
            .inner_margin(Margin::same(SPACE_XL as i8));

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
                    .font(theme.text.body.clone())
                    .color(theme.palette.text_primary),
                );

                ui.add_space(SPACE_MD);
                if managed {
                    widgets::field(ui, theme, "Files it would delete", &install_dir, true);
                    ui.add_space(SPACE_XS);
                    ui.label(
                        RichText::new(
                            "Only the copy the launcher installed, in that folder. An app found \
                             on PATH, in a folder you named, or in a clone is never deleted.",
                        )
                        .font(theme.text.small.clone())
                        .color(theme.palette.text_secondary),
                    );
                } else {
                    ui.label(
                        RichText::new(
                            "Nothing was installed by the launcher, so no files are deleted — only \
                             the entry goes. An app found on PATH, in a folder you named, or in a \
                             clone is never touched.",
                        )
                        .font(theme.text.small.clone())
                        .color(theme.palette.text_secondary),
                    );
                }

                ui.add_space(SPACE_LG);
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

/// The key for a rail position: 1..9, then 0 for the tenth.
fn key_for(number: usize) -> egui::Key {
    match number {
        1 => egui::Key::Num1,
        2 => egui::Key::Num2,
        3 => egui::Key::Num3,
        4 => egui::Key::Num4,
        5 => egui::Key::Num5,
        6 => egui::Key::Num6,
        7 => egui::Key::Num7,
        8 => egui::Key::Num8,
        9 => egui::Key::Num9,
        _ => egui::Key::Num0,
    }
}

/// What the rail shows beside each destination.
#[derive(Debug, Clone, Copy, Default)]
struct Counters {
    apps: usize,
    attention: usize,
}

impl Counters {
    fn new(world: &World) -> Self {
        Self {
            apps: world.apps.len(),
            attention: world.attention_count(),
        }
    }

    /// The number beside a destination — and whether it is urgent.
    fn count_for(&self, tab: Tab) -> Option<(usize, bool)> {
        match tab {
            Tab::Library => Some((self.apps, false)),
            Tab::Updates => Some((self.attention, true)),
            Tab::Discover | Tab::Settings | Tab::About => None,
        }
        .filter(|(value, _)| *value > 0)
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
