# Windows par RustyFM

GTK4 Windows par chalta hai, par MSYS2 ke through. Do raaste hain.

## 1. Ready binary (aasan)

GitHub repo → **Actions** tab → latest "build" run → **windows** artifact download karo.
Usme `rustyfm.exe` hai. Chalane se pehle GTK4 ki DLLs chahiye:

```powershell
# MSYS2 install karo (msys2.org), phir MSYS2 MINGW64 shell kholo:
pacman -S mingw-w64-x86_64-gtk4
# exe ko isi folder me rakho, ya:
set PATH=C:\msys64\mingw64\bin;%PATH%
rustyfm.exe
```

## 2. Khud build karna

1. <https://www.msys2.org> se MSYS2 install karo
2. **MSYS2 MINGW64** shell kholo (PowerShell nahi)
3. Ye chalao:

```bash
pacman -Syu
pacman -S mingw-w64-x86_64-gtk4 mingw-w64-x86_64-toolchain \
          mingw-w64-x86_64-pkgconf mingw-w64-x86_64-rust git
git clone https://github.com/ayuhdev001/rucoon-files.git
cd rucoon-files
cargo build --release
./target/release/rustyfm.exe
```

## DLLs ke saath share karna

`rustyfm.exe` akele nahi chalega — GTK4 aur uski DLLs chahiye. Ek folder banao:

```bash
mkdir dist && cp target/release/rustyfm.exe dist/
ldd dist/rustyfm.exe | awk '{print $3}' | grep mingw64 | xargs -I{} cp {} dist/
```

Ab `dist/` folder zip karke kisi ko bhi de sakte ho.

## Kya kaam karta hai / kya nahi

| Feature | Windows |
| --- | --- |
| Browsing, tabs, dual pane, preview | Haan |
| Copy / move / rename / trash | Haan (Recycle Bin `gio` se) |
| Tags, search | Haan |
| Cloud (rclone mount) | Nahi — rclone Windows par drive letter deta hai, mount nahi |
| GVfs network shares (smb://) | Nahi — Windows par `\\server\share` use karo |

## Problems

- **"libgtk-4-1.dll not found"** → `C:\msys64\mingw64\bin` PATH me daalo
- **Window khulta hai par khali** → GTK4 ka version purana hai, `pacman -Syu` karo
- **Fonts ajeeb** → `pacman -S mingw-w64-x86_64-ttf-dejavu`
