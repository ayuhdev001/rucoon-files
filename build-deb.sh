#!/usr/bin/env bash
# RustyFM -> .deb builder.
#   ./build-deb.sh                # cargo build --release, phir .deb
#   RUSTYFM_BIN=/path/to/bin ./build-deb.sh   # pehle se bane binary se package
set -euo pipefail

APP=rustyfm
VER=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')
ARCH=${ARCH:-$(dpkg --print-architecture 2>/dev/null || echo amd64)}
BIN=${RUSTYFM_BIN:-target/release/rustyfm}

if [ -z "${RUSTYFM_BIN:-}" ]; then
  echo "==> cargo build --release"
  cargo build --release
fi

if [ ! -x "$BIN" ]; then
  echo "binary nahi mila: $BIN" >&2
  exit 1
fi

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 "$BIN" "$STAGE/usr/bin/$APP"
install -Dm644 packaging/rustyfm.desktop "$STAGE/usr/share/applications/$APP.desktop"
install -Dm644 packaging/rustyfm.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/$APP.svg"
install -Dm644 packaging/rustyfm.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/dev.ayush.RustyFM.svg"
if [ -f LICENSE ]; then
  install -Dm644 LICENSE "$STAGE/usr/share/doc/$APP/copyright"
fi

mkdir -p "$STAGE/DEBIAN"
sed -e "s/@VER@/$VER/" -e "s/@ARCH@/$ARCH/" packaging/control.in > "$STAGE/DEBIAN/control"
echo "Installed-Size: $(du -sk "$STAGE" | cut -f1)" >> "$STAGE/DEBIAN/control"

OUT="${APP}_${VER}_${ARCH}.deb"
if dpkg-deb --help 2>/dev/null | grep -q -- '--root-owner-group'; then
  dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
else
  dpkg-deb --build "$STAGE" "$OUT"
fi

echo "==> bana: $OUT"
echo "    install: sudo apt install ./$OUT"
