# Port notes — vn-launcher on vn-core 0.2.1

Working notes for `port/vn-core-0.2.0`. The plan is [vn-core's PLAN-0.2](https://github.com/vecnode/vn-core/blob/main/docs/PLAN-0.2.md);
this page records the decisions the launcher's own code forces, so they are not rediscovered
in the middle of a commit.

## Done

| Module | Replaced by | Commit |
| --- | --- | --- |
| `crates/core/src/color.rs` | `vn_core::color::Rgb` | `93f3183` |
| `crates/core/src/platform.rs` | `vn_core::target` | `e33975c` |
| `crates/core/src/time.rs` | `vn_core::time` | `64f53d8` |
| `crates/core/src/version.rs` (parser) | `vn_core::version::Tag` behind a label adapter | `586a8a0` |

`semver` is no longer a dependency. The pure core is now the launcher's domain only:
catalogue, manifest, asset choice, release selection, status.

## Decisions before the native layer moves

### 1. Folder layout

The launcher has three distinct folders: `config` (`%APPDATA%\vn-launcher`), `cache`
(`%LOCALAPPDATA%\vn-launcher\cache`) and `data` (`%LOCALAPPDATA%\vn-launcher\data`).
`vn_platform::Paths::for_app` has `data` and `config` in the roaming folder, `cache` in
the local one, plus `log`. Moving the launcher to it changes where `apps.toml`,
`feeds.json` and installed apps live.

**Decision:** adopt `Paths::for_app("vn-launcher", "VN_LAUNCHER")` and keep the launcher's
three *derived* paths as small helpers beside it (`user_catalog()`, `feed_cache()`,
`install_root()`). On first run of the ported build, if the old config file exists and the
new one does not, copy it once and say so in a notice. Installed apps are the one thing
that must not move silently; the install root stays `data/apps` and the migration is
stated in the pull request.

### 2. Feed cache

`vn_net::cache::ResponseCache` is a TTL JSON cache with a key and a value; the launcher's
`cache.rs` stores the parsed feed per repository. The two are close but not identical: the
launcher's cache is keyed by repository and invalidated by a `checked_at` stamp, and it
also records the ETag/`If-None-Match` from `ureq`.

**Decision:** use `ResponseCache` for the body and keep the conditional-request state in
the launcher's `feed` module (which is domain: which repository, which headers). Delete
`cache.rs`; do not teach `vn_net` about GitHub's conditional requests.

### 3. Typefaces

`vn_ui::fonts` embeds Inter Regular and SemiBold. The launcher embeds Regular, Medium,
SemiBold and Bold, and its `Text` scale names all four.

**Decision:** the suite's two faces win. `Text` keeps its field names (a page still asks
for `display`, `label`, `micro`), but the faces collapse to regular/semibold; the scale
keeps the sizes. A weight that disappears is a one-line `RichText::family` change in the
kit, not a fifth font file. If the launcher's screens read worse at the end, the answer
is a token in `vn-ui`, argued centrally — not a private font restored here.

### 4. The chrome

`vnl_ui::Ui::show` draws the top bar, rail, page header and content itself. `vn_shell`
owns those and calls a page callback with `(ui, screen)`.

**Decision:** the first shell commit replaces `Ui::show`'s frame with `Chrome::show` and
moves each view's body into the callback. The rail's footer ("Data stays on this
computer") and the library's view switch are `View::footer` and `View::header_tools`; if
`View::footer` does not exist in 0.2.1, that is the first 0.2.2 candidate, not a local
panel.

### 5. Logging

`env_logger` goes; `vn_platform::log::init` + `vn_shell::logs::Logs` arrive. The
launcher's worker already sends `Response` values to the window; log records are a
separate channel and the Log page is a fifth `Screen`, not a modal.

## Order of the remaining commits

1. fonts + theme scale (visual change isolated, tests still draw).
2. widgets: the launcher's `ButtonKind`/`card`/`badge` calls to `vn_ui::widgets`; one view per commit.
3. icons: `vn_ui::icons::Icon`; the launcher's crystal becomes `Mark`.
4. shell: `Chrome`, `Screen`, `Prefs`, `Jobs`.
5. native: `paths`, `cache`, `http`, `feed`, `launch`, `detect`.
6. log + Log screen, then the deletion table and the pull request.
