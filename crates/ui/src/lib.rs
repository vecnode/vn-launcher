//! vn-launcher's interface.
//!
//! An egui front end with no knowledge of the filesystem, the network or other
//! processes. It draws a [`World`] and returns a list of [`Action`]s; the desktop
//! shell in `apps/vn-launcher` carries them out. That boundary is what lets the
//! whole interface be exercised against a hand-written [`World`], with no server and
//! no fixtures.
//!
//! # Layout
//!
//! ```text
//!   ┌────────────────────────────────────────────────────────────┐
//!   │ mark  vn-launcher                    checked   [check]     │
//!   │       One window for the personal applications.            │
//!   ├──────────┬─────────────────────────────────────────────────┤
//!   │ LIBRARY  │  Library              [grid|list]  [search]     │
//!   │ Library  │  How many, and what each one publishes.         │
//!   │ Updates  │                                                 │
//!   │ REPOS…   │   the page                                      │
//!   │ Add repo │                                                 │
//!   │ APPLIC…  │                                                 │
//!   │ Settings │                                                 │
//!   │ About    │                                                 │
//!   │ ──────── │                                                 │
//!   │ privacy  │                                                 │
//!   └──────────┴─────────────────────────────────────────────────┘
//! ```
//!
//! The top bar is added before the rail, so it runs the full width of the window and
//! the rail begins beneath it. That is the arrangement vn-finance and vn-ranger use,
//! and the reason the three windows read as one family rather than three programs that
//! happen to share a palette.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod app;
pub mod layout;
pub mod look;
pub mod model;
pub mod views;
pub mod widgets;

pub use app::Ui;
pub use look::{BRAND, ThemeChoice};
pub use model::{Action, AppCard, LauncherUpdate, LibraryView, Notice, ProbeReport, Tab, Tone, World};
pub use vn_ui::theme::Theme;
pub use vnl_core::LAUNCHER_REPO;

/// The size the window opens at.
///
/// The same 1400 × 900 the sibling applications open at, and wide enough for four
/// summary figures above a two-column library without either wrapping. The first
/// version opened at 1180 × 780, which fits the rail but squeezed the summary row.
pub const WINDOW_START: [f32; 2] = [1400.0, 900.0];

/// The smallest the window may be made before the layout stops reflowing.
///
/// The height has to hold the five rail rows, three group labels and the foot; the
/// width has to hold the 264-point rail and a library card at its minimum. A render
/// test draws at exactly this size, so a page that stops fitting fails the build
/// rather than quietly hiding its last element.
pub const WINDOW_MIN: [f32; 2] = [1000.0, 720.0];

/// Where the plan for releasing the launcher and managing the applications is written
/// down.
///
/// The interface links to it wherever it has to explain why installing is not offered
/// yet, so the explanation is never a dead end — and never a path the build has
/// invented for a folder the plan has not settled.
pub const PLAN_URL: &str = "https://github.com/vecnode/vn-launcher/blob/main/docs/PLAN.md";

/// Where the release convention every repository must follow is written down.
///
/// The two are not the same document and not the same question: `PLAN_URL` is what
/// the launcher will do, this is what a repository has to publish for it to be possible.
pub const RELEASE_CONVENTION_URL: &str = "https://github.com/vecnode/vn-launcher/blob/main/docs/RELEASES.md";
