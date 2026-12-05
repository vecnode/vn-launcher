# Port notes — vn-launcher on vn-core 0.3.0

Working notes for `port/vn-core-0.3.0`. The plan is [vn-core's
PLAN-0.2](https://github.com/vecnode/vn-core/blob/main/docs/PLAN-0.2.md); this page
records what the launcher's own code decided, so the next port does not rediscover it.

The previous pass (`port/vn-core-0.2.0` → PR #4) put the launcher on the suite's shell,
native layer and logger. This pass finishes the drawing half: the look is now a value in
`vn_ui::theme`, and the launcher's own copies of it are gone.

## What moved, and what is left

| Was | Now |
| --- | --- |
| `crates/ui/src/theme.rs` (309 lines): palette adapter, spacing, radii, type scale, `Theme` | `vn_ui::theme::Theme` — palette, `TypeScale`, `Spacing`, `Radii` and `Geometry`, as a `Copy` value |
| `crates/ui/src/icons.rs` (367 lines, 21 glyphs) | `vn_ui::icons` — 39 glyphs, including the 14 this port added upstream |
| `Palette` field names (`bg_base`, `text_primary`, …) | the kit's names (`bg`, `text`, …) at every call site |
| `theme.text.label.clone()` | `theme.strong(TextRole::Label)` |
| `CornerRadius::same(RADIUS_MD)` | `theme.radii.corner_medium()` |
| `SPACE_LG` and friends | `theme.spacing.lg` and friends |

Net: **1 052 lines deleted, 369 added**.

What stays, and why:

- `crates/ui/src/look.rs` (76 lines) — the launcher's `Brand` (its name, its azure accent,
  the four geometry numbers it disagrees with: a 264-point rail, a 64-point top bar, a
  34-point row and a 62-point foot) and its `ThemeChoice` (System / Dark / Light). The
  suite pins light or dark; this application offers "follow the desktop", so resolving
  that choice is the launcher's policy and not the kit's.
- `crates/ui/src/layout.rs` (19 lines) — the card metrics (`CARD_MIN_WIDTH`,
  `CARD_HEIGHT`, `ACTION_ROW_HEIGHT`, `CARD_PADDING`). No other application has a library
  card, and the two-consumer rule is what keeps the theme from growing fields one product
  reads.
- `crates/ui/src/widgets.rs` — the launcher's composites: its four button kinds, the
  monogram tile, the dismissible notice banner, the empty state with an action, and its
  two-part field. The primitives it used to re-implement (`card`, `badge`, `section`,
  `search_field`, `separator`, `icon_button`, `icon_toggle`, `icon_label`) now delegate in
  one line to `vn_ui::widgets`. Removing those shims means editing ~100 call sites for no
  behaviour change; it is a follow-up, not part of this release.

## Visual changes, stated rather than hidden

The suite's tokens win where the launcher had drifted:

- radii are 4 / 6 / 10 rather than 4 / 10 / 14 — a card's corner is the suite's 6;
- `MICRO` is 11 px rather than 10.5 (the suite's readable floor), `MONO` 11.5 rather than
  12, and section headings 17 rather than 15;
- the content margin stays 24 and the top bar 64, because they are in the launcher's own
  `Geometry` value.

The render tests (`tests/render.rs`) draw every destination in both palettes at the
minimum window, so the layout is checked even though the colour is not asserted.

## Order of the remaining work

The launcher is feature-complete for this wave. The follow-ups, in order of value:

1. the widget shims, when the views are next edited (one commit, mechanical);
2. the install/update pipeline, which is the launcher's own product plan
   ([docs/PLAN.md](PLAN.md)) and not part of the core port.
