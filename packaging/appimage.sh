#!/usr/bin/env bash
# AppImage banane ke liye: bash packaging/appimage.sh
set -euo pipefail
APP=rustyfm
VER=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')
cargo build --release

APPDIR=$(mktemp -d)/AppDir
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
         "$APPDIR/usr/share/icons/hicolor/scalable/apps"
install -Dm755 target/release/$APP "$APPDIR/usr/bin/$APP"
install -Dm644 packaging/rustyfm.desktop "$APPDIR/usr/share/applications/$APP.desktop"
install -Dm644 packaging/rustyfm.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/$APP.svg"
cp "$APPDIR/usr/share/applications/$APP.desktop" "$APPDIR/$APP.desktop"
cp "$APPDIR/usr/share/icons/hicolor/scalable/apps/$APP.svg" "$APPDIR/$APP.svg"
cat > "$APPDIR/AppRun" <<'INNER'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$HERE/usr/lib:$LD_LIBRARY_PATH"
exec "$HERE/usr/bin/rustyfm" "$@"
INNER
chmod +x "$APPDIR/AppRun"

if command -v appimagetool >/dev/null 2>&1; then
  ARCH=$(uname -m) appimagetool "$APPDIR" "${APP}-${VER}-$(uname -m).AppImage"
else
  echo "appimagetool nahi mila — AppDir yahan hai: $APPDIR"
fi
