//! The window draws.
//!
//! A headless test cannot judge a layout, but it can prove the things no amount of
//! type-checking proves: every destination lays out and paints without panicking, in
//! both palettes, at the smallest size the window allows, and the rail's last row
//! still fits above its foot. `Context::run_ui` runs one egui pass and returns the
//! shapes it produced, so this needs no window and runs on every platform in CI.
//!
//! The window's own dimensions — [`WINDOW_START`] and [`WINDOW_MIN`] — live in the
//! interface crate rather than in the binary precisely so that this file measures the
//! sizes the application actually opens with.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use egui::{Pos2, RawInput, Rect, vec2};
use vnl_core::Target;
use vnl_core::status::{AppStatus, InstallState};
use vnl_ui::model::{AppCard, Tab};
use vnl_ui::theme::{RAIL_FOOT, SIDEBAR_WIDTH};
use vnl_ui::{LauncherUpdate, LibraryView, ThemeChoice, Ui, WINDOW_MIN, WINDOW_START, World};

/// How many passes a window needs before its layout stops moving.
///
/// A panel starts from its default size and takes the size its content asked for on
/// the next pass; a window measured on its first frame is measured in a layout the
/// person never sees.
const SETTLED: usize = 4;

/// A world holding the two shipped apps, both with a build published.
fn world() -> World {
    let catalog = vnl_core::Catalog::builtin().expect("the built-in catalog");
    let apps = catalog
        .entries()
        .iter()
        .cloned()
        .map(|entry| AppCard {
            entry,
            status: AppStatus::Available {
                version: "0.1.8".to_owned(),
                tag: "v0.1.8".to_owned(),
            },
            install: InstallState::Absent,
            detection_path: None,
            detection_checked: Vec::new(),
            release: None,
            checked_at: Some(1_700_000_000),
        })
        .collect();

    World {
        apps,
        notices: Vec::new(),
        target: Some(Target::current()),
        busy: false,
        checked_at: Some(1_700_000_000),
        offline: false,
        cache_entries: 0,
        install_root: "C:\\Users\\someone\\AppData\\Local\\vn-launcher\\apps".to_owned(),
        user_catalog: "C:\\Users\\someone\\AppData\\Roaming\\vn-launcher\\apps.toml".to_owned(),
        user_catalog_exists: false,
        update: LauncherUpdate::Unknown,
    }
}

/// Install the typefaces and let egui apply them before the first measured pass.
///
/// `Context::set_fonts` lands on the *next* pass, so text drawn with a named family in
/// the same pass that registered it panics — which is the failure the shell avoids by
/// installing the fonts before its first frame.
fn install_fonts(ctx: &egui::Context) {
    vnl_ui::fonts::install(ctx);
    let mut output = ctx.run_ui(input(WINDOW_MIN[0], WINDOW_MIN[1]), |_ui| {});
    output.textures_delta.clear();
}

/// The input for one pass at a size.
fn input(width: f32, height: f32) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
        ..Default::default()
    }
}

/// One settled window: how many shapes it drew, and every string it painted.
fn draw(
    app: &mut Ui,
    ctx: &egui::Context,
    world: &World,
    width: f32,
    height: f32,
) -> (usize, Vec<(String, Rect)>) {
    let mut shapes = 0;
    let mut text = Vec::new();
    for _ in 0..SETTLED {
        let mut output = ctx.run_ui(input(width, height), |ui| {
            let _ = app.show(ui, world);
        });
        shapes = output.shapes.len();
        text = painted_text(&output);
        output.textures_delta.clear();
    }
    (shapes, text)
}

/// Every string a pass painted, with the box it occupies.
fn painted_text(output: &egui::FullOutput) -> Vec<(String, Rect)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.visual_bounding_rect()));
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, out);
                }
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// A fresh window in one palette, with its fonts applied.
fn window(choice: ThemeChoice) -> (Ui, egui::Context) {
    let app = Ui::new(choice, false, LibraryView::Grid);
    let ctx = egui::Context::default();
    install_fonts(&ctx);
    (app, ctx)
}

#[test]
fn the_window_opens_larger_than_the_smallest_size_it_allows() {
    // Compared through parameters so the check is not a constant expression clippy can
    // fold away — the same reason the sibling application's test does it this way.
    opens_above(WINDOW_START[0], WINDOW_MIN[0], "wide");
    opens_above(WINDOW_START[1], WINDOW_MIN[1], "tall");
}

/// Whether the window opens above a floor, with the sizes passed in.
fn opens_above(start: f32, floor: f32, dimension: &str) {
    assert!(
        start > floor,
        "the window opens {start} {dimension}, which is not above the floor of {floor}"
    );
}

#[test]
fn the_library_draws_in_both_palettes_at_the_smallest_size() {
    let world = world();
    for choice in [ThemeChoice::Dark, ThemeChoice::Light] {
        let (mut app, ctx) = window(choice);
        let (shapes, text) = draw(&mut app, &ctx, &world, WINDOW_MIN[0], WINDOW_MIN[1]);
        assert!(shapes > 60, "{choice:?} drew only {shapes} shapes");
        assert!(
            text.iter().any(|(painted, _)| painted == "Library"),
            "{choice:?} did not paint the page title"
        );
        assert!(
            text.iter().any(|(painted, _)| painted == "vn-finance"),
            "{choice:?} did not paint the first app"
        );
    }
}

#[test]
fn every_destination_paints_a_page() {
    let world = world();
    let (mut app, ctx) = window(ThemeChoice::Dark);
    for tab in Tab::ALL {
        app.tab = tab;
        app.selected = None;
        let (shapes, text) = draw(&mut app, &ctx, &world, WINDOW_START[0], WINDOW_START[1]);
        assert!(shapes > 40, "{} drew only {shapes} shapes", tab.label());
        assert!(
            text.iter().any(|(painted, _)| painted == tab.label()),
            "{} did not paint its own title",
            tab.label()
        );
    }
}

#[test]
fn the_detail_page_paints_the_app_it_opened() {
    let world = world();
    let (mut app, ctx) = window(ThemeChoice::Dark);
    app.tab = Tab::Library;
    app.selected = Some("vn-finance".to_owned());

    let (shapes, text) = draw(&mut app, &ctx, &world, WINDOW_START[0], WINDOW_START[1]);
    assert!(shapes > 80, "the detail page drew only {shapes} shapes");
    assert!(
        text.iter().any(|(painted, _)| painted == "vn-finance"),
        "the detail page did not name its app"
    );
    assert!(
        text.iter().any(|(painted, _)| painted == "DETAILS"),
        "the detail page did not paint its facts card"
    );
}

#[test]
fn the_cards_put_the_status_and_the_action_on_the_same_line() {
    // Two cards with About lines of different lengths still share one grid: the badge
    // row and the action row are at the same y in both. This is a layout rule, so it is
    // tested as one rather than left to a screenshot.
    let world = world();
    let (mut app, ctx) = window(ThemeChoice::Dark);
    let (_, text) = draw(&mut app, &ctx, &world, WINDOW_START[0], WINDOW_START[1]);

    let row_of = |label: &str| -> Vec<f32> {
        text.iter()
            .filter(|(painted, _)| painted == label)
            .map(|(_, rect)| rect.center().y)
            .collect()
    };

    let badges = row_of("AVAILABLE");
    assert_eq!(badges.len(), 2, "both cards should show the status badge");
    assert!(
        (badges[0] - badges[1]).abs() < 0.5,
        "the status badges are not on one line: {badges:?}"
    );

    let actions = row_of("Install");
    assert_eq!(actions.len(), 2, "both cards should show their action");
    assert!(
        (actions[0] - actions[1]).abs() < 0.5,
        "the action buttons are not on one line: {actions:?}"
    );
}

#[test]
fn an_installed_app_draws_open_update_and_uninstall() {
    let mut world = world();
    world.apps[0].install = InstallState::Managed {
        version: "0.1.7".to_owned(),
        path: None,
    };
    world.apps[0].status = AppStatus::UpToDate;

    let (mut app, ctx) = window(ThemeChoice::Dark);
    let (_, text) = draw(&mut app, &ctx, &world, WINDOW_START[0], WINDOW_START[1]);
    for label in ["Open", "Update", "Uninstall"] {
        assert!(
            text.iter().any(|(painted, _)| painted == label),
            "an installed app did not paint {label}"
        );
    }
}

#[test]
fn the_rail_fits_above_its_foot_in_the_smallest_window() {
    let world = world();
    let (mut app, ctx) = window(ThemeChoice::Dark);
    let (_, text) = draw(&mut app, &ctx, &world, WINDOW_MIN[0], WINDOW_MIN[1]);

    // The rail ends where its foot begins: a row that reached past this line would be
    // covered by the privacy sentence, and the last destination would be unreachable.
    let floor = WINDOW_MIN[1] - RAIL_FOOT;
    for tab in Tab::ALL {
        let row = text
            .iter()
            .rev()
            .find(|(painted, rect)| painted == tab.label() && rect.left() < SIDEBAR_WIDTH)
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("{} was not painted in the rail", tab.label()));
        assert!(
            row.bottom() <= floor,
            "{} ends at {}, below the foot at {}",
            tab.label(),
            row.bottom(),
            floor
        );
    }
}
