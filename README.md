# RustyFM

A fast GTK4 file manager written in Rust. Every disk operation — listing, sizes,
timestamps, search, copy, move — runs on a worker thread, so a slow network share
or a folder with 100k files never freezes the window.

**Browser preview:** <https://ayuhdev001.github.io/rucoon-files/> (same UI mock,
GitHub Pages se serve hota hai)

## Install (har distro)

| Distro | Kaise |
| --- | --- |
| Debian / Ubuntu / Mint / Pop | `bash build-deb.sh` → `sudo apt install ./rustyfm_0.1.0_amd64.deb` |
| Fedora / RHEL / openSUSE | `rpmbuild -bb packaging/rustyfm.spec` → `sudo dnf install rustyfm-0.1.0-1.*.rpm` |
| Arch / Manjaro / Endeavour | `cd packaging && makepkg -si` (PKGBUILD) |
| Koi bhi distro (no install) | `bash packaging/appimage.sh` → `.AppImage` chalao |
| Flatpak | `flatpak-builder --user --install build packaging/dev.ayush.RustyFM.yml` |
| Source | `cargo build --release` |
| Windows 10 / 11 | MSYS2 se build — [`docs/WINDOWS.md`](docs/WINDOWS.md) |

Sab packages GitHub Actions se bhi bante hain (`.github/workflows/build.yml`):
har push pe deb, rpm, arch package aur AppImage artifacts mil jaate hain.

## Features (v0.1)

- Tabs (Ctrl+T) and dual pane (F3)
- Sidebar with XDG folders, mounts from /media, /run/media, /mnt, trash
- Details view: icon, name, size, modified time
- Live preview pane (F7): images, text/code peek, tags, file info
- Recursive name search (Ctrl+F) from the current folder, capped at 2000 hits
- File operations: copy (Ctrl+C), cut (Ctrl+X), paste (Ctrl+V), rename (F2),
  move to trash (Delete), new folder (Ctrl+Shift+N style via Ctrl+N)
- Colour tags per file (Ctrl+D), stored in `~/.config/rustyfm/tags.tsv`
- Network locations through GVfs: type `smb://server/share`, `sftp://`, `ftp://`
  or `dav://` in the path bar and it mounts with `gio mount`
- Open in terminal (F4), open file with the default app (Enter)

## Keyboard

| Key | Action |
| --- | --- |
| Ctrl+T | New tab |
| F3 | Toggle dual pane |
| F7 | Toggle preview pane |
| Ctrl+F | Search |
| Ctrl+L | Focus the path bar |
| Alt+Up | Parent folder |
| F5 | Refresh |
| F2 | Rename |
| Delete | Move to trash |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / cut / paste |
| Ctrl+N | New folder |
| Ctrl+D | Edit tags |
| F4 | Open a terminal here |

## Build

Requirements: Rust 1.70+, GTK 4 development headers.

```bash
# Debian / Ubuntu
sudo apt install build-essential pkg-config libgtk-4-dev cargo

# Fedora
sudo dnf install gcc pkgconf-pkg-config gtk4-devel cargo

# Arch
sudo pacman -S base-devel pkgconf gtk4 rust
```

Then:

```bash
cargo run --release          # run it
./build-deb.sh               # build rustyfm_0.1.0_amd64.deb
sudo apt install ./rustyfm_0.1.0_amd64.deb
```

`build-deb.sh` also accepts a prebuilt binary, which is handy for CI:

```bash
RUSTYFM_BIN=target/release/rustyfm ./build-deb.sh
```

## Cloud accounts

Do raaste hain:

- **System accounts** — jo pehle se mounted hain (GNOME/KDE Online Accounts, GVfs,
rclone) window me "system" ke saath dikhte hain, bas **Open** dabao
- **One-click sign in** — header ka cloud icon → `Sign in · OneDrive / Google Drive /
Dropbox` → browser me Allow → token `~/.config/rustyfm/tokens.json` (0600) me, phir
**Mount** se `~/Cloud/<name>`

App registration (ek baar, developer ke liye): [`docs/REGISTER_APPS.md`](docs/REGISTER_APPS.md)
Mount / auto-mount / troubleshooting: [`docs/CLOUD_SETUP.md`](docs/CLOUD_SETUP.md)

```bash
sudo apt install rclone
```

## Design preview (browser mock)

`design/ui-preview.html` is the Finder-style UI, clickable in any browser: columns
view, list/grid views, auto-organize grouping, tags, right-click menu (Dolphin-level
actions), light/dark glass theme and the cloud sign-in flow. It is a design
reference only — the real app is the GTK4 code in `src/`.

![Light](docs/screenshot-light.png)
![Dark](docs/screenshot-dark.png)

## Push to GitHub

```bash
git init
git add .
git commit -m "RustyFM v0.1: GTK4 file manager + Finder-style UI preview"
git branch -M main
git remote add origin https://github.com/<your-user>/rustyfm.git
git push -u origin main
```

## Layout

```
src/main.rs      window, header bar, tabs, sidebar, shortcuts, dialogs
src/pane.rs      one file pane: path bar + list, worker-thread loading
src/preview.rs   preview pane: picture / text peek / tags / info
src/fsutil.rs    listing, sizes, search, copy/move/trash, tags, GVfs mount
packaging/       .desktop entry, icon, Debian control template
```

## Not in v0.1 (next up)

- Archives opened like folders (zip/7z/rar/tar/iso)
- Drag and drop between panes, and dragging files out to other apps
- Thumbnails through the system thumbnailers
- Disk usage treemap (`fsutil::dir_size` is already there, no UI yet)
- Bulk rename, undo/redo
- Sorting by clicking column headers

## License

MIT
