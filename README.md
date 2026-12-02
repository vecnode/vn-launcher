<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo/vn-launcher-white-512.png">
  <img src="assets/logo/vn-launcher-512.png" alt="vn-launcher" width="112">
</picture>

# vn-launcher

**One window for the personal applications.** See what is on your machine.

vn-launcher is a native desktop application optimised for vecnode/vn apps but designed for all apps. It ships with **vn-finance** and **vn-ranger**, reads their public GitHub releases, and starts what is already installed. The window is the same frame as its siblings: a top bar, a grouped rail, and one page at a time.

[![License: AGPL-3.0-only](https://img.shields.io/badge/license-AGPL--3.0--only-3fb950.svg)](LICENSE)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-dea584.svg?logo=rust&logoColor=white)](#build)
[![Edition 2024](https://img.shields.io/badge/edition-2024-dea584.svg)](#build)
[![egui 0.36](https://img.shields.io/badge/UI-egui%200.36-8b5cf6.svg)](https://github.com/emilk/egui)
[![Platforms](https://img.shields.io/badge/release-Windows%20%C2%B7%20macOS%2FLinux%20from%20source-4c8dff.svg)](#install)

</div>

---

## Install

**Windows 10/11, 64 bits.** Download `vn-launcher-<version>-windows-x86_64.zip` from the
[releases](https://github.com/vecnode/vn-launcher/releases), check it against the
`SHA256SUMS.txt` that comes with it, unpack it and run `vn-launcher.exe`. There is no
installer and no setup step.

**macOS and Linux.** Download `vn-launcher-<version>-source.zip`, which is the tagged
tree with `scripts/run.sh` and a Rust toolchain requirement (1.95 or newer):

```bash
unzip vn-launcher-<version>-source.zip
cd vn-launcher-<version>
./scripts/run.sh
```

The launcher keeps its catalog and release cache in the platform's own configuration
directory. It has not installed an application yet, and it never writes into an
application's own data folder — [docs/PLAN.md](docs/PLAN.md) is the plan for both.

## Build

```bash
cargo build --release            # build it without running it
cargo run --release              # build and run the launcher
```

`cargo xtask` runs the same checks CI does:

```bash
cargo xtask ci                   # formatting, lints and tests — exactly what CI runs
cargo xtask fmt-fix              # apply formatting
cargo xtask lint                 # clippy over the workspace, warnings denied
cargo xtask test                 # the test suite
cargo xtask check                # type-check without building binaries
cargo xtask doc                  # build the documentation
cargo xtask version              # print the workspace version
```

The tests that read the real GitHub API are ignored by default:

```bash
cargo test -p vnl-native --test live -- --ignored --nocapture
```

## Branches

`main` ships and is protected: pull requests only, linear history, and the `Windows`
status check required. `dev` is where work happens, and a push to it runs nothing — a
change is verified once, by the pull request that brings it to `main`. A `v*` tag on
`main` runs the release workflow, which calls the same gate before it publishes.

## Repository layout

```text
crates/
  core      vnl-core     pure: catalog, release parsing, asset choice, versions, status
  native    vnl-native   desktop: paths, HTTP, feed cache, detection, process launching
  ui        vnl-ui       egui: theme, fonts, icons, widgets, the six surfaces
apps/
  vn-launcher            the eframe shell that ties them together
xtask/                   cargo xtask ci | fmt | lint | test | version
scripts/                 run.sh and run.bat for the source folder
assets/
  catalog/apps.toml      the catalog that ships
  fonts/                 Inter and JetBrains Mono, under the SIL OFL
docs/                    ARCHITECTURE, CATALOG, INSTALL, MANIFEST, PLAN, RELEASES
```

## Documentation

| Document | What it answers |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Why the crates are split the way they are |
| [docs/CATALOG.md](docs/CATALOG.md) | Where the catalog lives and how the layers merge |
| [docs/MANIFEST.md](docs/MANIFEST.md) | Every field an app entry can set |
| [docs/PLAN.md](docs/PLAN.md) | **The release plan, and where programs and application data live** |
| [docs/INSTALL.md](docs/INSTALL.md) | The step-by-step plan for downloading, installing, updating and removing an app |
| [docs/RELEASES.md](docs/RELEASES.md) | **The release convention every repository must follow** |
| [SECURITY.md](SECURITY.md) | The threat model, the audit findings, and what is still owed |

## Licence

vn-launcher is licensed **AGPL-3.0-only** — see [LICENSE](LICENSE) and [NOTICE](NOTICE).
The source of every published release is the tag it was built from, in this repository.

The bundled typefaces are **Inter** and **JetBrains Mono**, both under the SIL Open
Font License 1.1; their licence texts are in [`assets/fonts/`](assets/fonts) and they are
not covered by the AGPL.
