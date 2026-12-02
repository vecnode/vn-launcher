# The plan — releasing vn-launcher, and managing the applications

**Status:** v0.1.2. The launcher reads releases, tracks presence and starts what is
already installed. It does **not** download, install, update or uninstall an
application yet, and it no longer prints an install path it cannot keep.
**Audience:** the maintainer, and anyone who has to decide whether to trust this
program with a disk.
**What this document is:** the release plan for this repository, and the plan for how
the launcher will manage the applications — where a program lives, where its data
lives, and which of the two the launcher is allowed to touch.

**Contents:** [1. The decision](#1-the-decision) · [2. The layout](#2-the-layout) ·
[3. Releasing vn-launcher](#3-releasing-vn-launcher) ·
[4. Managing an application](#4-managing-an-application) ·
[5. What v0.1.2 does and does not do](#5-what-v012-does-and-does-not-do) ·
[6. Open decisions](#6-open-decisions)

---

## 1. The decision

Two folders, two owners:

| Folder | Holds | Owner |
|---|---|---|
| `~/.vecnode/` | programs the launcher installed, the release cache, and the launcher's own records | **the launcher** |
| `~/.vn-finance/`, `~/.vn-ranger/` | everything the application knows: the vault, the rule pack, settings, history | **the application** |

The current build puts programs under the launcher's roaming application-data folder
(`…\AppData\Roaming\vn-launcher\apps\…`). That is wrong for three reasons and this
plan replaces it:

1. **It is a settings folder.** Roaming application data is for preferences that
   follow a person between machines. A 20 MB executable is not a preference, and
   Windows does not expect one there.
2. **It hides the program from its own conventions.** Each application in the suite
   already owns a dot-folder in the user's profile (`.vn-finance`, `.vn-ranger`). A
   suite that calls itself vecnode but scatters its programs through `AppData` is a
   suite with two conventions.
3. **It puts the launcher's install root next to the launcher's catalog, cache and
   settings.** Removal has to reason about four kinds of file in one tree. Separating
   "what I installed" from "what I know" makes the delete guard a path comparison
   instead of a judgement.

The suite root is therefore `~/.vecnode` on every platform:

| Platform | Suite root |
|---|---|
| Windows | `%USERPROFILE%\.vecnode` |
| macOS | `~/.vecnode` |
| Linux | `~/.vecnode` |

A dot-folder rather than a platform data directory is deliberate: it is the same
convention the applications already use for their own homes, it is easy to explain,
and it is easy to back up or delete as one thing. The cost is that it is hidden on
every file browser; the launcher's "open the folder" action is the answer to that.

**The application's data folder is never the launcher's.** Installing, updating and
removing a program touches `<suite>/apps/<id>/` and nothing else. If an application
keeps a vault in `~/.vn-finance`, a release of that application may migrate its own
data; the launcher does not, cannot, and must not.

## 2. The layout

```text
~/.vecnode/                          %USERPROFILE%\.vecnode on Windows
  apps/
    vn-finance/
      current                        a text file: the version in use, e.g. "0.1.7"
      0.1.7/                         one complete, working release
        vnfin.exe
        rules/
        README.md
      0.1.6/                         the previous release, kept for rollback
      install.json                   the record: what was installed, from where, when
    vn-ranger/
      …
  cache/
    downloads/                       a download in flight ends in .part here
    feeds.json                       release answers, kept until they go stale
  launcher.toml                      preferences (today: in the OS config directory)
  catalog.toml                       the user's additions and removals (today: apps.toml)
```

Three properties are load-bearing and already implemented for removal:

- **A version directory, never a mutable install.** A release unpacks into
  `apps/<id>/<version>/` and nothing writes into it afterwards. An update is a new
  directory; a rollback is a pointer flip; an interrupted install leaves the previous
  version whole.
- **`current` is a file, not a symlink.** A symlink needs developer mode or elevation
  on Windows, and the launcher never elevates. A one-line text file can be replaced by
  a rename, which is atomic on every platform.
- **`install.json` sits above the versions.** It is the only thing that can turn a
  directory the launcher finds into one it *knows it created* — the difference between
  `Found` and `Managed`, and the reason `uninstall` takes an id rather than a path.

`docs/INSTALL.md` is the step-by-step implementation plan for the pipeline; this
document is the product decision around it. Where the two disagree, this one wins and
`INSTALL.md` is corrected.

## 3. Releasing vn-launcher

### 3.1 Version and branch

- The version is **0.1.2**. It is the version in `Cargo.toml`, the window, the rail's
  foot, and the release tag (`v0.1.2`). There is no second copy of the number in code.
- **`dev` is where work happens; `main` is what ships.** `main` only moves by a pull
  request from `dev`, with a rebase merge and linear history. Force pushes and
  deletions are refused. The branch protection requires the `Windows` status check.
- The gate runs **once per change**: on the pull request into `main`. A push to `dev`
  runs nothing. A `v*` tag runs the release workflow, which calls the same gate.

### 3.2 The gate

`.github/workflows/ci.yml` is one job, named **Windows**, on `windows-latest`:

```text
cargo xtask ci
  → cargo fmt --all -- --check
  → cargo clippy --workspace --all-targets --all-features --profile ci -- -D warnings
  → cargo test --workspace --all-features --profile ci
```

Then it adds the two targets the release does not build and lints them:

```text
rustup target add x86_64-unknown-linux-gnu x86_64-apple-darwin
cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings
cargo clippy --workspace --all-targets --target x86_64-apple-darwin -- -D warnings
```

That second step is what catches a `#[cfg]` mistake without three runners. The tests
themselves run on Windows, the platform the release actually runs on.

`ci.yml` is also `workflow_call`-able: the release workflow calls it instead of
copying it, so the tree that is published is the tree the gate saw.

### 3.3 The assets

The release is created as a **draft**, the assets are attached, and it is published
last. A half-finished release is therefore invisible to the launcher and cannot be
half-installed.

| Asset | For | Contents |
|---|---|---|
| `vn-launcher-0.1.2-windows-x86_64.zip` | Windows 10/11 x86-64 | one folder: `vn-launcher.exe`, `README.md`, `LICENSE`, `SECURITY.md` |
| `vn-launcher-0.1.2-source.zip` | macOS and Linux | the tagged tree, with `scripts/run.sh` and `scripts/run.bat`, built with cargo |
| `SHA256SUMS.txt` | everyone | `sha256sum` lines for the two assets above |

There is no macOS or Linux binary. The source folder is the honest door for those
systems: a person builds the same tagged tree with the same toolchain, instead of
running a binary nobody built or tested. The launcher's asset matcher refuses an asset
whose name contains `source`, so the source folder can never be mistaken for a build
by the launcher itself.

The release workflow is the same shape as vn-ranger's:

```text
gate (ci.yml)
  → prepare  : create the draft release for the tag
  → build    : windows-latest, --locked -p vn-launcher, zip the folder
  → source   : ubuntu-latest, git archive --prefix=vn-launcher-0.1.2/ -o …-source.zip
  → checksums: download the published assets, sha256sum them, upload SHA256SUMS.txt
  → publish  : gh release edit --draft=false
```

### 3.4 The run scripts

`scripts/run.sh` and `scripts/run.bat` are the same two commands (`cargo build
--release -p vn-launcher`, then run the binary) spelled for each shell. They are what
makes the source folder usable by a person who does not want to read this document.

## 4. Managing an application

The lifecycle the launcher will implement, in order. Each step is a separate release;
none of them is in 0.1.2.

### 4.1 Install

1. Read the newest release that matches the catalog's `stems` and the current target.
   A release with no build for this system stops here and says so.
2. Download to `cache/downloads/<asset>.part`, under the byte cap, and verify the
   asset against the release's `SHA256SUMS.txt` and GitHub's own digest before the
   file is given its real name.
3. Unpack into `apps/<id>/.tmp-<version>/`, requiring exactly one top-level directory
   named `<stem>-<version>/` and the declared binary inside it.
4. Rename to `apps/<id>/<version>/`, write `install.json` beside it, and flip
   `current` last.
5. Never run an installer. Never elevate.

The application's first launch creates its own `~/.vn-*` home exactly as it does
today. The launcher does not create it, migrate it, or write into it.

### 4.2 Detect

In order, and each answer is reported so the detail page can show what was looked at:

1. `apps/<id>/current` and `install.json` — a copy the launcher installed (`Managed`).
2. The catalog's `detect.paths`, with `{install}` resolved — a copy somebody put there
   (`Found`).
3. The catalog's `detect.command` on `PATH` — a copy installed another way (`Found`).

`Found` is never promoted to `Managed`, and a `Found` app is never updated or removed.

### 4.3 Update and rollback

Install the new version beside the old one, flip `current`, then keep the last two
version directories. Rolling back is another flip, not a download. On Windows an
executable that is running cannot be replaced, so the new version is unpacked and the
flip waits; the next attempt finishes it.

### 4.4 Remove

Removal deletes `apps/<id>/` — a direct child of the suite root, named by a plain id —
and the shims the launcher created. It never deletes an application's data folder, and
it never deletes a `Found` copy. The confirmation names what will go before it goes.

### 4.5 Adopt (deliberately not planned)

A directory that looks like an install but has no `install.json` is an orphan. The
default is **no adoption**: an orphan is the launcher's problem to report, not the
person's to clean up. If this changes, it changes with a migration record, not a
guess.

## 5. What v0.1.2 does and does not do

**Does**

- ships the two applications' catalog entries, reads their public releases, and picks
  the one asset that belongs on this machine;
- distinguishes a build from a source folder, and a `Found` copy from a `Managed` one;
- starts an app that is already on the machine, opens its repository, and removes the
  launcher's own entry and copy;
- follows the suite shell: top bar, grouped rail, page header, privacy foot, and a
  title bar that follows the chosen palette.

**Does not**

- download, unpack, install, update, roll back or adopt anything;
- create, move or delete `~/.vn-finance`, `~/.vn-ranger` or any other application's
  data folder;
- print an install path as though a folder existed. The detail page shows where an app
  was **found**; the Settings page points at this plan instead of inventing a root.

## 6. Open decisions

1. **When do `launcher.toml` and `catalog.toml` move into `~/.vecnode`?** The install
   root moves first because it is the one the plan is about. Moving the config and the
   cache needs a one-time import and a release that reads both locations; it is not
   worth coupling to the first install-capable build.
2. **Does an application declare its data home in the catalog?** A `home` field would
   let the launcher show "Open data folder" without guessing `~/.<id>`. It also invites
   the launcher to create or delete that folder, which this plan forbids. If the field
   arrives, it is read-only and display-only.
3. **Shims on Windows.** A `.cmd` shim flashes a console; a `.lnk` through
   `IShellLink` is a new dependency and the first COM in a crate that forbids `unsafe`.
   Doing nothing is defensible: the launcher is the entry point.
4. **Code signing.** The Windows archive is unsigned. A signed launcher would have to
   sign what it installs too, or the signature would stop at the folder boundary.
5. **What does a person on macOS or Linux get?** A source folder and cargo, for now.
   A cross-platform build is a release decision for each application, not a launcher
   feature.
