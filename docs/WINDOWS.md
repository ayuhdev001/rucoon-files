# RustyFM on Windows

GTK4 runs on Windows through MSYS2. Two options.

## 1. Prebuilt binary (easiest)

Repo → **Actions** tab → latest `build` run → download the **windows** artifact.
It contains `rustyfm.exe`. GTK4 DLLs are still required:

```powershell
# Install MSYS2 from msys2.org, then open the "MSYS2 UCRT64" shell:
pacman -S mingw-w64-ucrt-x86_64-gtk4
# either run the exe from that shell, or:
set PATH=C:\msys64\ucrt64\bin;%PATH%
rustyfm.exe
```

## 2. Build it yourself

1. Install MSYS2 from <https://www.msys2.org>
2. Open the **MSYS2 UCRT64** shell (not PowerShell)
3. Run:

```bash
pacman -Syu
pacman -S mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-toolchain \
          mingw-w64-ucrt-x86_64-rust git
git clone https://github.com/ayuhdev001/rucoon-files.git
cd rucoon-files
cargo build --release
./target/release/rustyfm.exe
```

## Shipping the DLLs with the exe

`rustyfm.exe` alone will not start — it needs GTK4 and its dependencies:

```bash
mkdir dist && cp target/release/rustyfm.exe dist/
ldd dist/rustyfm.exe | awk '{print $3}' | grep ucrt64 | xargs -I{} cp {} dist/
```

Zip `dist/` and you can hand it to anyone.

## What works and what does not

| Feature | Windows |
| --- | --- |
| Browsing, tabs, dual pane, preview | Yes |
| Copy / move / rename / trash | Yes (Recycle Bin via `gio`) |
| Tags, search | Yes |
| Cloud (rclone mount) | No — rclone uses drive letters on Windows, not FUSE mounts |
| GVfs network shares (`smb://`) | No — use `\\server\share` instead |

## Problems

- **"libgtk-4-1.dll not found"** → add `C:\msys64\ucrt64\bin` to `PATH`
- **Window opens but is blank** → outdated GTK4; run `pacman -Syu`
- **Odd fonts** → `pacman -S mingw-w64-ucrt-x86_64-ttf-dejavu`
