//! The launcher's look: its brand, and the light/dark policy.
//!
//! The look itself is `vn_ui::theme` — the palette, the type scale, the spacing, the
//! radii and the geometry all live upstream and are values, not files. What stays here
//! is the two things that are the *launcher's*: the brand it supplies (its name, its
//! azure accent, its crystal inlay, the few geometry numbers it disagrees with) and the
//! three-way choice between light, dark and following the desktop, which is a setting
//! this application offers and the suite's pinned preference does not.

use vn_ui::theme::{Accent, Brand, Geometry, Mark, Theme};

/// The launcher's identity.
///
/// The geometry is the suite's compact layout with the launcher's own rail and top bar:
/// its rail carries three group labels and five destinations, so it is the wider 264
/// points rather than the compact 232, and its top bar holds the mark, the tagline and
/// two toolbar buttons, so it is 64 points rather than 56.
pub const BRAND: Brand = Brand {
    name: "vn-launcher",
    tagline: "One window for the personal applications.",
    accent: Accent::AZURE,
    mark: Mark::AZURE,
    geometry: Geometry {
        sidebar_width: 264.0,
        top_bar: 64.0,
        rail_row: 34.0,
        rail_foot: 62.0,
        content_margin: 24.0,
        content_max_width: 1400.0,
        ..Geometry::COMPACT
    },
};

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

    /// Whether this choice means dark, given what the desktop prefers.
    #[must_use]
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Dark => true,
            Self::Light => false,
        }
    }
}

/// The theme this choice resolves to.
#[must_use]
pub fn theme(choice: ThemeChoice, system_dark: bool) -> Theme {
    Theme::new(&BRAND, choice.is_dark(system_dark))
}

/// Install the brand and this theme into a context.
///
/// The fonts are registered by the shell before the first frame; this only installs the
/// brand and applies the theme's visuals, spacing and type.
pub fn apply(ctx: &egui::Context, choice: ThemeChoice, system_dark: bool) {
    vn_ui::theme::install(ctx, BRAND);
    vn_ui::theme::apply_theme(ctx, &theme(choice, system_dark));
}
