//! The launcher's look: colour tokens, spacing, radii and type.
//!
//! Everything visual is named here rather than written at the call site. That is
//! what keeps a status badge in the library view and the same badge in the detail
//! view from drifting apart, and it is what makes adding a second theme a matter of
//! supplying another palette rather than auditing every widget.

use egui::{Color32, FontId};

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

/// The launcher's whole visual identity, as the kit needs it.
pub const BRAND: vn_ui::theme::Brand = vn_ui::theme::Brand {
    name: "vn-launcher",
    tagline: "One window for the personal applications.",
    accent: vn_ui::theme::Accent::AZURE,
    mark: vn_ui::theme::Mark::AZURE,
    geometry: vn_ui::theme::Geometry::COMPACT,
};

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
        // The kit owns the visuals, the spacing and the text styles. The launcher only
        // supplies its brand; the palette it reads is the same object, mapped by
        // `Palette::from_core`, so a widget drawn with `&Theme` and one drawn with
        // `vn_ui::widgets` cannot disagree about a colour.
        vn_ui::theme::install(ctx, BRAND);
        vn_ui::theme::apply(ctx, self.dark);
    }
}

/// Whether the context is drawing the dark palette.
#[must_use]
pub fn is_dark(ctx: &egui::Context) -> bool {
    matches!(ctx.theme(), egui::Theme::Dark)
}
