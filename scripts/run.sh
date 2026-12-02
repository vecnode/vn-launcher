#!/usr/bin/env sh
# vn-launcher - build and open the window from a source folder.
#
# The binary is the workspace's; the catalog and the release cache are created on first
# launch. Nothing is installed by this script, and no application is touched.
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p vn-launcher
exec ./target/release/vn-launcher "$@"
