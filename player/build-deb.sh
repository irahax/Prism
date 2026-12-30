#!/bin/sh
# Builds dist/prism-player_<version>_<arch>.deb on Debian (or a derivative).
set -eu
cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(dpkg --print-architecture)
cargo build --release --locked

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/pkg"
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/prism-player" "$root/usr/bin/prism-player"
install -Dm644 data/ir.prism.Player.desktop "$root/usr/share/applications/ir.prism.Player.desktop"
install -Dm644 data/ir.prism.Player.svg "$root/usr/share/icons/hicolor/scalable/apps/ir.prism.Player.svg"

# Let dpkg work out the exact library dependencies for this Debian release.
mkdir -p "$work/debian"
printf 'Source: prism-player\n\nPackage: prism-player\nArchitecture: any\n' > "$work/debian/control"
libs=$(cd "$work" && dpkg-shlibdeps -O pkg/usr/bin/prism-player | sed 's/^shlibs:Depends=//')

mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: prism-player
Version: $version
Architecture: $arch
Maintainer: IrahaX <noreply@github.com>
Section: sound
Priority: optional
Depends: $libs, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, adwaita-icon-theme, librsvg2-common
Recommends: gstreamer1.0-libav, gstreamer1.0-pulseaudio | gstreamer1.0-pipewire, fonts-vazirmatn
Description: light local music player with synced lyrics
 Plays local music, fetches lyrics from LRCLIB and offers several visual styles.
CONTROL
dpkg-deb --root-owner-group --build "$root" "dist/prism-player_${version}_${arch}.deb"
