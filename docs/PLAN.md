# The plan — releasing vn-launcher, and managing the applications

**Status:** v0.1.2. The launcher reads releases, tracks presence and starts what is
already installed. It does **not** download, install, update or uninstall an
application yet, and it no longer prints an install path it cannot keep.
**Audience:** the maintainer, and anyone who has to decide whether to trust this
program with a disk.
**What this document is:** the release plan for this repository, and the install
method for the vn-* applications — where a program lives, where its data lives, and
which of the two the launcher is allowed to touch.

**Contents:** [1. The decision](#1-the-decision) · [2. Why this method](#2-why-this-method) ·
[3. The layout](#3-the-layout) · [4. The install method](#4-the-install-method) ·
[5. Cross-platform details](#5-cross-platform-details) ·
[6. What the catalog needs](#6-what-the-catalog-needs) ·
[7. Releasing vn-launcher](#7-releasing-vn-launcher) ·
[8. What v0.1.2 does and does not do](#8-what-v012-does-and-does-not-do) ·
[9. Rollout](#9-rollout) · [10. Open decisions](#10-open-decisions)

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

## 2. Why this method

Five methods were considered for a suite of portable, self-contained Rust
applications whose data already lives in a per-app dot-folder. The table is the
decision, not a survey: the last row is the one being built.

| Method | What it is good at | Why it is not the choice |
|---|---|---|
| **OS package manager** (winget, brew, apt) | Discovery, signing policy, system-wide upgrades | The vn-* applications are not packaged. A package manager wants its own manifests, its own cadence and a system-wide install; rollback and per-user data separation become the package manager's problem, not the launcher's. Revisit if a distribution channel appears — not as the primary method. |
| **Portable folder beside the launcher** | Nothing to install; copy and run | Depends on where the launcher itself was put. A launcher in `Program Files` cannot write beside itself without elevation; two users of one machine share the folder; an update replaces the folder the running window is in. |
| **Inside the application's own `~/.vn-*` home** | One folder per product; looks like the app's own convention | Mixes program and data. An uninstall, a rollback or a repair has to distinguish the two or risk the vault. The applications already document "the data folder is yours"; putting executables there breaks that sentence. |
| **Self-update inside each application** | No central manager; each app knows itself | Four implementations of download, verify, unpack, atomic replace and rollback — four chances to get a delete guard wrong. The launcher exists so this work happens once. |
| **Per-user suite root, versioned installs, atomic pointer** | No elevation; one owner for programs; rollback for free; data untouched; the same rules on three platforms | One more convention for a person to learn, and a hidden folder on Windows. Both are mitigated by the launcher being the entry point. **This is the method.** |

The method is deliberately boring. A release is a directory. An install is a rename.
An update is a second directory and a pointer flip. A rollback is a pointer flip
back. Nothing is patched in place, nothing is executed during installation, and the
only directory the launcher is ever allowed to delete is its own child.

## 3. The layout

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

## 4. The install method

The pipeline, in the order it runs. Each numbered step is a commit point or a
refusal; nothing after a failure may leave a half-working version.

### 4.1 Resolve the release

1. Read the repository's releases (already implemented, cached, byte-capped).
2. Choose the newest non-draft release, honouring the pre-release preference.
3. Choose the asset for this operating system and CPU with the token rules in
   `docs/MANIFEST.md` — stems, platform tokens, architecture tokens, extension
   preference. A source archive is refused by name.
4. Refuse plainly when there is no build for this system. Do not fall back to a
   source folder, and do not offer an asset that names another platform.

### 4.2 Preflight

Before a byte is downloaded:

- the target version directory does not already exist (or is empty and can be
  replaced);
- the free space on the suite volume is at least the asset size plus the unpacked
  size plus a margin;
- the final path is below the platform's path-length limit;
- the app is not currently running from a version this install would replace, or the
  install is allowed to stage and defer the flip.

A failed preflight is a sentence, not a partial install.

### 4.3 Download and verify

1. Download to `cache/downloads/<asset>.part`, through the byte cap and with a
   timeout, resuming only if the server supports ranges and the previous file is
   ours.
2. Verify the asset against the release's `SHA256SUMS.txt`. If the release has no
   checksum file, the install is refused; a missing checksum is not a pass.
3. Verify the same bytes against GitHub's asset `digest` when the API reports one.
4. Rename the `.part` to its real name only after both checks pass.

### 4.4 Unpack

1. Unpack into `apps/<id>/.tmp-<version>/`, never into the final directory.
2. Reject every entry whose resolved path leaves the staging directory: absolute
   paths, `..` components and links that point outside. This is a refusal, not a
   warning.
3. Require exactly one top-level directory, named `<stem>-<version>/`.
4. Require the declared `binary` inside it, with the platform's executable extension
   considered but not invented.
5. Refuse a file where a directory is expected, a symlink where a file is expected,
   and an archive larger than the unpacked cap.

### 4.5 Commit

1. Rename the staged directory to `apps/<id>/<version>/`. This is the first moment
   the version exists under its real name.
2. Write `install.json` beside it, atomically: id, version, tag, asset name and URL,
   SHA-256, where the digest came from, the install instant, and the resolved binary
   path. The record is written **before** the pointer flips, so a crash cannot leave
   a version that is live but unrecorded.
3. Flip `current` to the new version with a temp file and a rename. This is the
   commit point: before it, the old version is still what runs; after it, the new one
   is.
4. Prune old versions beyond the last two, oldest first, and only direct children of
   `apps/<id>/`.

Never run the downloaded binary as part of installing it. A version check is not
worth executing code the launcher has not run before; the binary is checked for
presence and shape, and the application proves itself when a person opens it.

### 4.6 Update and rollback

- **Update:** if the target version is already installed, flip the pointer. Otherwise
  run §4.1–4.5. The old version stays until a later prune, so a rollback is a pointer
  flip.
- **Locked executable:** on Windows a running `.exe` cannot be replaced or removed.
  The new version is unpacked and recorded, the flip is deferred, and the next launch
  finishes it. Interrupting at any point leaves one whole version running.
- **Rollback:** flip `current` to the previous recorded version. Nothing is
  re-downloaded.

### 4.7 Remove

1. Read `install.json`; if there is none, this is a `Found` copy and the launcher
   removes only its catalog entry.
2. Delete `apps/<id>/` — a direct child of the suite root, named by a plain id. Refuse
   a path that is a link, a file, or not exactly one component below the root.
3. Delete the shims the record says the launcher created. There are none in the
   first release.
4. Never delete `~/.vn-finance`, `~/.vn-ranger`, a `PATH` copy, a clone, or a folder a
   person named.

### 4.8 Detect

In order, and each answer is reported so the detail page can show what was looked at:

1. `apps/<id>/current` and `install.json` — a copy the launcher installed (`Managed`).
2. The catalog's `detect.paths`, with `{install}` resolved — a copy somebody put there
   (`Found`).
3. The catalog's `detect.command` on `PATH` — a copy installed another way (`Found`).

`Found` is never promoted to `Managed`, and a `Found` app is never updated or removed.

### 4.9 Shims

None in the first install release. Both shipped applications are windows, and the
launcher is their entry point; a shim would be a second way to start something the
launcher already starts. When a command-line application (for example `vncli`) is
added, the plan is a generated shim in `~/.vecnode/bin`, recorded in `install.json`
and rewritten on update, never a `PATH` edit by the launcher. The user is told the
folder once; adding it to `PATH` stays the user's decision.

## 5. Cross-platform details

| Concern | Windows | macOS | Linux |
|---|---|---|---|
| Suite root | `%USERPROFILE%\.vecnode` | `~/.vecnode` | `~/.vecnode` |
| Elevation | Never; no UAC prompt | Never | Never |
| Replace while running | The `.exe` is locked; stage and defer the flip | Replaceable, but the running process keeps the old inode; flip immediately | Same as macOS |
| Executable bit | Not used | Not used | Preserved from the archive; set explicitly when the archive lost it |
| Distribution | `zip`, one top folder | `tar.gz` from the source folder until a build exists | `tar.gz` from the source folder until a build exists |
| Trust | Unsigned; SmartScreen may warn | Unsigned; Gatekeeper quarantine applies to a browser download, and the launcher must not strip the attribute | No OS gate; checksums are the only assurance |
| Data home | `%USERPROFILE%\.vn-*` | `~/.vn-*` | `~/.vn-*` |

The launcher does not remove macOS's quarantine attribute. Doing so would be a
signature bypass performed by a program that is itself unsigned; the honest answer is
that the applications need signing and notarization before macOS users get a smooth
first launch, and that is an open decision (§10).

## 6. What the catalog needs

Nothing new for the first install release. An entry already carries `stems`,
`extensions`, `binary`, `docs`, `launch` and `detect`; that is enough to choose,
unpack, record and start a release.

Two fields are worth considering later, and neither is required now:

- `home` — the application's data folder, for a read-only "Open data folder" action.
  If it arrives it is display-only: the launcher must not create, move or delete it.
- `shim` — the command name for a CLI application, when one ships.

Both are catalog data, not Rust special cases. A new field is added to
`core/src/manifest.rs`, then `catalog.rs`, then `docs/MANIFEST.md`, with a test.

## 7. Releasing vn-launcher

### 7.1 Version and branch

- The version is **0.1.2**. It is the version in `Cargo.toml`, the window, the rail's
  foot, and the release tag (`v0.1.2`). There is no second copy of the number in code.
- **Work happens on a branch, `main` is what ships.** `main` only moves by a pull
  request into it, with a rebase merge and linear history. Force pushes and deletions
  are refused. The branch protection requires the `Windows` status check.
- The gate runs **on every pull request into `main`** — never on a branch push. A `v*`
  tag runs the release workflow, which calls the same gate.

### 7.2 The gate

`.github/workflows/ci.yml` is one job, named **Windows**, on `windows-latest`:

```text
cargo xtask ci
  → cargo fmt --all -- --check
  → cargo clippy --workspace --all-targets --all-features --profile ci -- -D warnings
  → cargo test --workspace --all-features --profile ci
```

Then it adds the two targets the release does not build and lints the crates that do
not link a C library:

```text
rustup target add x86_64-unknown-linux-gnu x86_64-apple-darwin
cargo clippy -p vnl-core -p vnl-ui --all-targets --target x86_64-unknown-linux-gnu -- -D warnings
cargo clippy -p vnl-core -p vnl-ui --all-targets --target x86_64-apple-darwin -- -D warnings
```

`vnl-native` is excluded from the cross step because `ureq`/`ring` needs a Linux C
cross-compiler that a Windows runner does not have. The native crate is checked on the
platform it ships on; the interface and the pure core are checked for all three.

There is no `paths-ignore`: a documentation-only pull request still has to report the
required `Windows` check.

### 7.3 The assets

The release is created as a **draft**, the assets are attached, and it is published
last. A half-finished release is therefore invisible to the launcher and cannot be
half-installed.

| Asset | For | Contents |
|---|---|---|
| `vn-launcher-0.1.2-windows-x86_64.zip` | Windows 10/11 x86-64 | one folder: `vn-launcher.exe`, `README.md`, `LICENSE`, `NOTICE`, `SECURITY.md` |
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

### 7.4 The run scripts

`scripts/run.sh` and `scripts/run.bat` are the same two commands (`cargo build
--release -p vn-launcher`, then run the binary) spelled for each shell. They are what
makes the source folder usable by a person who does not want to read this document.

## 8. What v0.1.2 does and does not do

**Does**

- ships the two applications' catalog entries, reads their public releases, and picks
  the one asset that belongs on this machine;
- distinguishes a build from a source folder, and a `Found` copy from a `Managed` one;
- starts an app that is already on the machine, opens its repository, and removes the
  launcher's own entry and copy;
- checks for a newer vn-launcher at the same time it checks the applications;
- follows the suite shell: top bar, grouped rail, page header, privacy foot, and a
  title bar that follows the chosen palette.

**Does not**

- download, unpack, install, update, roll back or adopt anything;
- create, move or delete `~/.vn-finance`, `~/.vn-ranger` or any other application's
  data folder;
- install a shim or edit `PATH`;
- print an install path as though a folder existed. The detail page shows where an app
  was **found**; the Settings page points at this plan instead of inventing a root.

## 9. Rollout

| Release | Adds | Gate before the next one |
|---|---|---|
| 0.1.2 | Catalog, release reading, asset choice, launching, removal, the suite shell | A release of each app is read and the right asset chosen on all three platforms |
| 0.2.0 | Download, verify, unpack, record, install `Managed`, remove it | Interrupting at every step leaves the previous version working; a bad checksum installs nothing |
| 0.3.0 | Update, rollback, prune, locked-file handling | Rolling back is one flip; a running app is never replaced under itself |
| 0.4.0 | Shims for CLI applications, optional "Open data folder" | A shim is recorded, rewritten on update and deleted on uninstall; no `PATH` edit |
| 1.0.0 | Code signing and notarization, if the distribution warrants it | A signed launcher installs a signed application, or the signature stops one folder short |

The install pipeline is one release, not four small ones, because download, verify,
unpack and record are only correct together: a download without verification is
worse than no install.

## 10. Open decisions

1. **When do `launcher.toml` and `catalog.toml` move into `~/.vecnode`?** The install
   root moves first because it is the one the plan is about. Moving the config and the
   cache needs a one-time import and a release that reads both locations; it is not
   worth coupling to the first install-capable build.
2. **Does an application declare its data home in the catalog?** A `home` field would
   let the launcher show "Open data folder" without guessing `~/.<id>`. It also invites
   the launcher to create or delete that folder, which this plan forbids. If the field
   arrives, it is read-only and display-only.
3. **Shims on Windows.** The first release ships none. A `.cmd` shim flashes a
   console; a `.lnk` through `IShellLink` is a new dependency and the first COM in a
   crate that forbids `unsafe`. The launcher is the entry point; a CLI app changes the
   question.
4. **Code signing.** The Windows archive is unsigned. A signed launcher would have to
   sign what it installs too, or the signature would stop at the folder boundary.
   macOS needs notarization before a downloaded application opens without a warning.
5. **What does a person on macOS or Linux get?** A source folder and cargo, for now.
   A cross-platform build is a release decision for each application, not a launcher
   feature.
