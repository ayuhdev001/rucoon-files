# RustyFM

A fast GTK4 file manager written in Rust for Linux and Windows.

Every disk operation (listing, sizes, timestamps, search, copy, move) runs on a
worker thread, so a slow network share or a folder with 100,000 files never freezes
the window.

![RustyFM](docs/screenshot-light.png)

**Browser preview of the UI:** <https://ayuhdev001.github.io/rucoon-files/>

---

## Quick install (one line per distro)

**Debian / Ubuntu / Mint / Pop!\_OS**
```bash
sudo apt install -y git build-essential pkg-config libgtk-4-dev libssl-dev cargo && git clone https://github.com/ayuhdev001/rucoon-files && cd rucoon-files && cargo build --release && sudo install -Dm755 target/release/rustyfm /usr/local/bin/rustyfm && rustyfm
```

**Fedora / RHEL / openSUSE**
```bash
sudo dnf install -y git gcc pkgconf-pkg-config gtk4-devel openssl-devel cargo && git clone https://github.com/ayuhdev001/rucoon-files && cd rucoon-files && cargo build --release && sudo install -Dm755 target/release/rustyfm /usr/local/bin/rustyfm && rustyfm
```

**Arch / Manjaro / EndeavourOS**
```bash
sudo pacman -S --noconfirm git base-devel gtk4 openssl rust && git clone https://github.com/ayuhdev001/rucoon-files && cd rucoon-files && cargo build --release && sudo install -Dm755 target/release/rustyfm /usr/local/bin/rustyfm && rustyfm
```

**Any distro, no install (AppImage)**
```bash
sudo apt install -y git build-essential pkg-config libgtk-4-dev libssl-dev cargo && git clone https://github.com/ayuhdev001/rucoon-files && cd rucoon-files && bash packaging/appimage.sh && chmod +x rustyfm-*.AppImage && ./rustyfm-*.AppImage
```

**Windows 10 / 11 (MSYS2 → UCRT64 shell)**
```bash
pacman -S --noconfirm git mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-rust && git clone https://github.com/ayuhdev001/rucoon-files && cd rucoon-files && cargo build --release && ./target/release/rustyfm.exe
```

Prebuilt packages (`.deb`, `.rpm`, `.AppImage`, `rustyfm.exe`) are attached to every
CI run: repo → **Actions** → latest `build` run → **Artifacts**.

---

## Full guide

### 1. Get the code

```bash
git clone https://github.com/ayuhdev001/rucoon-files
cd rucoon-files
```

No git? Download the ZIP from the repo page (**Code → Download ZIP**), extract it,
then open a terminal inside that folder.

### 2. Install build dependencies

| Distro | Command |
| --- | --- |
| Debian / Ubuntu / Mint / Pop!\_OS | `sudo apt install build-essential pkg-config libgtk-4-dev libssl-dev cargo` |
| Fedora / RHEL | `sudo dnf install gcc pkgconf-pkg-config gtk4-devel openssl-devel cargo` |
| Arch / Manjaro | `sudo pacman -S base-devel gtk4 openssl rust` |
| openSUSE | `sudo zypper install gcc pkg-config gtk4-devel libopenssl-devel cargo` |

### 3. Build and run

```bash
cargo build --release     # first build takes 10-15 minutes
./target/release/rustyfm
```

Install it system-wide so it appears in the app menu:

```bash
sudo install -Dm755 target/release/rustyfm /usr/local/bin/rustyfm
sudo install -Dm644 packaging/rustyfm.desktop /usr/share/applications/rustyfm.desktop
sudo install -Dm644 packaging/rustyfm.svg /usr/share/icons/hicolor/scalable/apps/rustyfm.svg
```

### 4. Use it

| Key | Action |
| --- | --- |
| `Ctrl+T` | New tab |
| `F3` | Toggle dual pane |
| `F7` | Toggle preview pane |
| `Ctrl+F` | Search |
| `Ctrl+L` | Focus the path bar |
| `Alt+Up` | Parent folder |
| `F5` | Refresh |
| `F2` | Rename |
| `Delete` | Move to trash |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste |
| `Ctrl+N` | New folder |
| `Ctrl+D` | Edit tags |
| `F4` | Open a terminal in this folder |

Right-click any file for the full action menu. Type `smb://server/share`,
`sftp://host` or `ftp://host` in the path bar to mount a network location.

---

## Features

- Tabs, dual pane, details / icon views
- Live preview pane: images, text and code peek, tags, file info
- Recursive name search with highlight
- Copy, cut, paste, rename, duplicate, move to trash, new folder/file
- Colour tags stored in `~/.config/rustyfm/tags.tsv`
- Network shares through GVfs (`smb://`, `sftp://`, `ftp://`, `dav://`)
- Cloud accounts through rclone, plus optional one-click OAuth sign-in
- Every disk operation runs off the UI thread

## Cloud accounts (optional)

Two paths, both optional:

- **System accounts** — anything already mounted by GNOME/KDE Online Accounts, GVfs or
  rclone shows up in the Cloud window with an **Open** button
- **One-click sign in** — header cloud icon → `Sign in · OneDrive / Google Drive /
  Dropbox` → approve in the browser → **Mount** gives you `~/Cloud/<name>`

Setup details:

- [`docs/REGISTER_APPS.md`](docs/REGISTER_APPS.md) — register the OAuth app (once)
- [`docs/CLOUD_SETUP.md`](docs/CLOUD_SETUP.md) — mount, auto-mount, troubleshooting
- [`docs/WINDOWS.md`](docs/WINDOWS.md) — Windows notes

## Packaging

| Target | Command |
| --- | --- |
| Debian package | `bash build-deb.sh` |
| RPM | `rpmbuild -bb --nodeps packaging/rustyfm.spec` |
| Arch package | `cd packaging && makepkg -si` |
| AppImage | `bash packaging/appimage.sh` |
| Flatpak | `flatpak-builder --user --install build packaging/dev.ayush.RustyFM.yml` |

CI (`.github/workflows/build.yml`) builds deb, rpm, Arch package, AppImage and the
Windows binary on every push.

## Project layout

```
src/main.rs      window, header bar, tabs, sidebar, shortcuts, dialogs
src/pane.rs      file pane: path bar + list, worker-thread loading
src/preview.rs   preview pane: picture / text peek / tags / info
src/fsutil.rs    listing, sizes, search, copy/move/trash, tags, GVfs mount
src/cloud.rs     rclone remotes: list, mount, unmount, system accounts
src/oauth.rs     one-click OAuth2 (PKCE) for OneDrive / Google Drive / Dropbox
design/          clickable UI mock (design/ui-preview.html)
packaging/       desktop entry, icon, deb/rpm/arch/appimage/flatpak files
docs/            setup guides and screenshots
```

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `error: failed to run custom build command for gtk4-sys` | GTK4 development headers missing — install `libgtk-4-dev` / `gtk4-devel` |
| `cargo: command not found` | Install Rust: `curl https://sh.rustup.rs -sSf \| sh` |
| Window opens but fonts look wrong | Install `fonts-dejavu` (Linux) or `mingw-w64-ucrt-x86_64-ttf-dejavu` (Windows) |
| `rustyfm.exe` missing DLLs on Windows | Add `C:\msys64\ucrt64\bin` to `PATH` |
| Cloud button does nothing | rclone not installed — `sudo apt install rclone` |

## License

MIT — see [LICENSE](LICENSE).
