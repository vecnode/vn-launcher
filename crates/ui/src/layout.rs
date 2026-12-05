//! The launcher's own layout numbers.
//!
//! The suite's spacing, radii, type and geometry are `vn_ui::theme`. These are the few
//! measurements that belong to *this* product's library grid: how narrow a card may get
//! before the grid drops a column, how tall it is, and how much of it the action row
//! owns. They are here rather than in the theme because no other application has a
//! library card, and the two-consumer rule is what keeps the theme from growing fields
//! that only one product reads.

/// Narrowest a library card may become before the grid drops a column.
pub const CARD_MIN_WIDTH: f32 = 300.0;

/// The height of a library card.
///
/// Fixed rather than content-sized so the badge and the buttons land on the same line in
/// every card; there is no empty middle to push them apart.
pub const CARD_HEIGHT: f32 = 176.0;

/// The height reserved for a card's or row's action buttons.
pub const ACTION_ROW_HEIGHT: f32 = 32.0;

/// The padding a card leaves between its edge and its contents.
pub const CARD_PADDING: f32 = 16.0;
