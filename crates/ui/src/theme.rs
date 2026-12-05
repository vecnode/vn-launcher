//! The launcher's look: colour tokens, spacing, radii and type.
//!
//! Everything visual is named here rather than written at the call site. That is
//! what keeps a status badge in the library view and the same badge in the detail
//! view from drifting apart, and it is what makes adding a second theme a matter of
//! supplying another palette rather than auditing every widget.

use egui::{Color32, CornerRadius, FontId, Margin, Stroke, Vec2, vec2};

/// The 4-pixel spacing scale. Every margin and gap is one of these.
pub const SPACE_XS: f32 = 4.0;
/// Small gap.
pub const SPACE_SM: f32 = 8.0;
/// Medium gap.
pub const SPACE_MD: f32 = 12.0;
/// Large gap.
pub const SPACE_LG: f32 = 16.0;
/// Section gap.
pub const SPACE_XL: f32 = 24.0;
/// Page gutter.
pub const SPACE_2XL: f32 = 32.0;

/// Corner radius for small controls.
pub const RADIUS_SM: u8 = 6;
/// Corner radius for cards and inputs.
pub const RADIUS_MD: u8 = 10;
/// Corner radius for large surfaces.
pub const RADIUS_LG: u8 = 14;

/// Width of the navigation rail.
///
/// The same width vn-finance and vn-ranger use. The rail carries three group labels
/// and five destinations, so it has to fit "Add repository" and a count beside it
/// without the label truncating.
pub const SIDEBAR_WIDTH: f32 = 264.0;
/// Height of the top bar, which spans the whole window above the rail.
pub const TOPBAR_HEIGHT: f32 = 64.0;
/// Height of one row in the rail, page or button.
pub const RAIL_ROW: f32 = 34.0;
/// The height of the rail's foot: the privacy line and the version.
pub const RAIL_FOOT: f32 = 62.0;
/// The page gutter inside the content panel.
pub const CONTENT_MARGIN: f32 = 24.0;
/// The widest the page content is allowed to get.
///
/// A maximum, applied as one: on anything narrower the window wins. Without it a
/// maximised window stretches a card so wide that the eye loses the row it was on.
pub const CONTENT_MAX_WIDTH: f32 = 1400.0;
/// Narrowest a library card may become before the grid drops a column.
pub const CARD_MIN_WIDTH: f32 = 300.0;
/// Height of a library card.
///
/// A compact card: the header band, the status row, one normal gap and the action row.
/// It is fixed rather than content-sized so the badge and the buttons land on the same
/// line in every card; there is no empty middle to push them apart.
pub const CARD_HEIGHT: f32 = 176.0;
/// Height reserved for a card's or row's action buttons.
pub const ACTION_ROW_HEIGHT: f32 = 32.0;

/// Which theme the person asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ThemeChoice {
    /// Follow the operating system.
    #[default]
    System,
    /// Always dark.
    Dark,
    /// Always light.
    Light,
}

impl ThemeChoice {
    /// Every choice, in menu order.
    pub const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    /// How it is written in the interface and in the settings file.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

/// Every colour the interface uses, named by role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The window background.
    pub bg_base: Color32,
    /// A recessed surface, such as the navigation rail.
    pub bg_panel: Color32,
    /// A raised surface, such as a card.
    pub bg_elevated: Color32,
    /// A raised surface under the pointer.
    pub bg_hover: Color32,
    /// A raised surface being pressed.
    pub bg_active: Color32,
    /// Text inputs and other wells.
    pub bg_input: Color32,
    /// Hairline separators.
    pub border_subtle: Color32,
    /// Borders that need to be seen.
    pub border_strong: Color32,
    /// Body text.
    pub text_primary: Color32,
    /// Supporting text.
    pub text_secondary: Color32,
    /// Hints and metadata.
    pub text_tertiary: Color32,
    /// The launcher's own accent.
    pub accent: Color32,
    /// The accent under the pointer.
    pub accent_hover: Color32,
    /// The accent being pressed.
    pub accent_pressed: Color32,
    /// Text drawn on the accent.
    pub on_accent: Color32,
    /// Something is well.
    pub success: Color32,
    /// Something needs attention soon.
    pub warning: Color32,
    /// Something is wrong.
    pub danger: Color32,
    /// Neutral information.
    pub info: Color32,
}

impl Palette {
    /// The dark palette, from the suite's azure-branded tokens.
    #[must_use]
    pub const fn dark() -> Self {
        Self::from_core(vn_ui::theme::Palette::dark(vn_ui::theme::Accent::AZURE))
    }

    /// The light palette, from the suite's azure-branded tokens.
    #[must_use]
    pub const fn light() -> Self {
        Self::from_core(vn_ui::theme::Palette::light(vn_ui::theme::Accent::AZURE))
    }

    /// Map the kit's 30 tokens onto the names the launcher's widgets already use.
    ///
    /// This is the adapter the port keeps until the last view is on `vn_ui::widgets`;
    /// after that it is deleted with this file. The pairs are deliberate: the launcher's
    /// `bg_panel` is the kit's `surface`, its `bg_elevated` is the quieter `surface_2`,
    /// and the two status colours it names `success`/`warning` are the kit's `ok`/`warn`.
    const fn from_core(p: vn_ui::theme::Palette) -> Self {
        Self {
            bg_base: p.bg,
            bg_panel: p.surface,
            bg_elevated: p.surface_2,
            bg_hover: p.surface_3,
            bg_active: p.surface_3,
            bg_input: p.surface_2,
            border_subtle: p.border,
            border_strong: p.border_2,
            text_primary: p.text,
            text_secondary: p.text_2,
            text_tertiary: p.text_3,
            accent: p.accent,
            accent_hover: p.accent_2,
            accent_pressed: p.accent_2,
            on_accent: p.accent_fg,
            success: p.ok,
            warning: p.warn,
            danger: p.danger,
            info: p.accent,
        }
    }

    /// A translucent version of a colour, for badge and tile backgrounds.
    #[must_use]
    pub fn tint(color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    }
}

/// The type scale, resolved for the registered faces.
///
/// Not `Copy`: `FontId` carries a `FontFamily`, which can name a family through an
/// `Arc<str>`.
#[derive(Debug, Clone)]
pub struct Text {
    /// The largest text, used once per screen at most.
    pub display: FontId,
    /// A page or dialog title.
    pub title: FontId,
    /// A section heading.
    pub heading: FontId,
    /// Body text.
    pub body: FontId,
    /// A control's label.
    pub label: FontId,
    /// Supporting text.
    pub small: FontId,
    /// Hints and overlines.
    pub micro: FontId,
    /// Versions, paths and identifiers.
    pub mono: FontId,
}

/// The suite's type scale, resolved against `vn-ui`'s two faces.
///
/// The launcher used to embed four Inter weights (regular, medium, semibold, bold); the
/// kit embeds regular and semibold, and the suite draws with those two. The field names
/// stay, so a page still asks for `display`, `label` or `micro`, and the sizes are the
/// ones the launcher has always used. A weight that disappeared is a `family` choice,
/// not a fifth font file.
fn text_scale() -> Text {
    let semibold = vn_ui::fonts::semibold();
    Text {
        display: FontId::new(23.0, semibold.clone()),
        title: FontId::new(18.0, semibold.clone()),
        heading: FontId::new(15.0, semibold.clone()),
        body: FontId::proportional(13.5),
        label: FontId::new(12.5, semibold.clone()),
        small: FontId::proportional(12.0),
        micro: FontId::new(10.5, semibold),
        mono: FontId::monospace(12.0),
    }
}

/// The theme in force.
#[derive(Debug, Clone)]
pub struct Theme {
    /// The colours.
    pub palette: Palette,
    /// The type scale.
    pub text: Text,
    /// Whether this is the dark theme.
    pub dark: bool,
}

impl Theme {
    /// The dark theme.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            palette: Palette::dark(),
            text: text_scale(),
            dark: true,
        }
    }

    /// The light theme.
    #[must_use]
    pub fn light() -> Self {
        Self {
            palette: Palette::light(),
            text: text_scale(),
            dark: false,
        }
    }

    /// Resolve a choice against what the operating system prefers.
    #[must_use]
    pub fn resolve(choice: ThemeChoice, system_prefers_dark: bool) -> Self {
        let dark = match choice {
            ThemeChoice::System => system_prefers_dark,
            ThemeChoice::Dark => true,
            ThemeChoice::Light => false,
        };
        if dark { Self::dark() } else { Self::light() }
    }

    /// Register the launcher's faces and install this theme's style.
    ///
    /// Safe to call at any time, but prefer [`Self::apply`] once the fonts are in:
    /// `egui::Context::set_fonts` takes effect at the start of the *next* pass, so
    /// text laid out with a named family during the same pass that registered it
    /// panics. The shell therefore registers the fonts before the first frame.
    pub fn install(&self, ctx: &egui::Context) {
        vn_ui::fonts::install(ctx);
        self.apply(ctx);
    }

    /// Install this theme's style, leaving the registered fonts alone.
    ///
    /// egui keeps a style per theme variant, so both are written: the launcher decides
    /// every colour itself and does not want egui's light or dark defaults leaking
    /// through in either case. The preference is pinned as well as the visuals, so the
    /// desktop's own light/dark switch cannot repaint a window that was asked to stay
    /// white — the same rule vn-finance and vn-ranger follow.
    pub fn apply(&self, ctx: &egui::Context) {
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        let palette = self.palette;
        let text = self.text.clone();
        let dark = self.dark;

        ctx.all_styles_mut(move |style| {
            style.visuals = visuals(dark, palette);
            style.text_styles = [
                (egui::TextStyle::Heading, text.title.clone()),
                (egui::TextStyle::Body, text.body.clone()),
                (egui::TextStyle::Monospace, text.mono.clone()),
                (egui::TextStyle::Button, text.label.clone()),
                (egui::TextStyle::Small, text.small.clone()),
            ]
            .into();
            style.spacing.item_spacing = vec2(SPACE_SM, SPACE_SM);
            style.spacing.button_padding = vec2(SPACE_MD, 7.0);
            style.spacing.menu_margin = Margin::same(6);
            style.spacing.window_margin = Margin::same(SPACE_MD as i8);
            style.spacing.interact_size = Vec2::new(0.0, 30.0);
            style.spacing.scroll.bar_width = 10.0;
            style.spacing.scroll.floating = true;
        });
    }
}

/// Whether the context is drawing the dark palette.
#[must_use]
pub fn is_dark(ctx: &egui::Context) -> bool {
    matches!(ctx.theme(), egui::Theme::Dark)
}

/// Tell the native title bar the palette once the window is up, if it still has to
/// hear it.
///
/// egui sends `ViewportCommand::SetTheme` with the first frame, and on Windows that
/// message arrives while the window is still coming up: it reaches the *title* and not
/// the *caption*. A dark window on a light desktop therefore opens with black text on a
/// white caption — a title bar from a different application. The same command, sent
/// once the window is up and focused, repaints the caption, and Windows keeps it in
/// step from there.
///
/// So: not on the first frame, which is the frame that is already too early, and not
/// while the window is inactive, because the caption that goes wrong is the active one.
/// The record that the window has heard it lives in the context, so this is one message
/// per window rather than one per frame.
///
/// It runs on every platform rather than inside a `cfg!(windows)`: `SetTheme` with the
/// palette already in force changes nothing where the title bar is not a Windows one,
/// and a target gate would leave a test unable to see the command.
pub fn refresh_window_theme(ctx: &egui::Context) {
    let told = egui::Id::unique("vn-launcher/title-bar-theme");
    if ctx.data(|data| data.get_temp::<bool>(told).unwrap_or(false)) {
        return;
    }
    if ctx.cumulative_frame_nr() == 0 {
        ctx.request_repaint();
        return;
    }
    if !ctx.input(|input| input.focused) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(told, true));
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if is_dark(ctx) {
        egui::SystemTheme::Dark
    } else {
        egui::SystemTheme::Light
    }));
}

/// Map the palette onto egui's own widget styling.
fn visuals(dark: bool, palette: Palette) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = palette.bg_base;
    visuals.window_fill = palette.bg_elevated;
    visuals.extreme_bg_color = palette.bg_input;
    visuals.faint_bg_color = palette.bg_panel;
    visuals.override_text_color = Some(palette.text_primary);
    visuals.hyperlink_color = palette.accent;
    visuals.window_stroke = Stroke::new(1.0, palette.border_subtle);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.selection.bg_fill = Palette::tint(palette.accent, 70);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = palette.bg_panel;
    widgets.noninteractive.weak_bg_fill = palette.bg_panel;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border_subtle);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text_secondary);
    widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_MD);

    widgets.inactive.bg_fill = palette.bg_elevated;
    widgets.inactive.weak_bg_fill = palette.bg_elevated;
    widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_subtle);
    widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_primary);
    widgets.inactive.corner_radius = CornerRadius::same(RADIUS_MD);

    widgets.hovered.bg_fill = palette.bg_hover;
    widgets.hovered.weak_bg_fill = palette.bg_hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border_strong);
    widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text_primary);
    widgets.hovered.corner_radius = CornerRadius::same(RADIUS_MD);

    widgets.active.bg_fill = palette.bg_active;
    widgets.active.weak_bg_fill = palette.bg_active;
    widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
    widgets.active.fg_stroke = Stroke::new(1.0, palette.text_primary);
    widgets.active.corner_radius = CornerRadius::same(RADIUS_MD);

    widgets.open.bg_fill = palette.bg_hover;
    widgets.open.weak_bg_fill = palette.bg_hover;
    widgets.open.bg_stroke = Stroke::new(1.0, palette.border_strong);
    widgets.open.fg_stroke = Stroke::new(1.0, palette.text_primary);
    widgets.open.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals
}
