//! Filesystem helpers: listing, sizes, search, tags, file operations.
use gtk::gio;
use gtk::gio::prelude::*;
use gtk::glib;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: u64,
    pub ext: String,
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn expand(text: &str) -> String {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix("~/") {
        return format!("{}/{}", home().to_string_lossy(), rest);
    }
    if t == "~" {
        return home().to_string_lossy().to_string();
    }
    t.to_string()
}

pub fn places() -> Vec<(String, &'static str, PathBuf)> {
    let h = home();
    let mut v: Vec<(String, &'static str, PathBuf)> = vec![
        ("Home".into(), "user-home-symbolic", h.clone()),
        ("Documents".into(), "folder-documents-symbolic", h.join("Documents")),
        ("Downloads".into(), "folder-download-symbolic", h.join("Downloads")),
        ("Pictures".into(), "folder-pictures-symbolic", h.join("Pictures")),
        ("Videos".into(), "folder-videos-symbolic", h.join("Videos")),
        ("Music".into(), "folder-music-symbolic", h.join("Music")),
        ("Desktop".into(), "user-desktop-symbolic", h.join("Desktop")),
        ("Root".into(), "drive-harddisk-symbolic", PathBuf::from("/")),
    ];
    let trash = h.join(".local/share/Trash/files");
    if trash.exists() {
        v.push(("Trash".into(), "user-trash-symbolic", trash));
    }
    for base in ["/run/media", "/media", "/mnt"] {
        let b = PathBuf::from(base);
        if let Ok(rd) = fs::read_dir(&b) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                // /run/media/<user>/<drive> — ek level neeche bhi dekho
                let mut nested = Vec::new();
                if let Ok(inner) = fs::read_dir(&p) {
                    for ie in inner.flatten() {
                        if ie.path().is_dir() {
                            nested.push(ie.path());
                        }
                    }
                }
                if nested.is_empty() {
                    v.push((
                        e.file_name().to_string_lossy().to_string(),
                        "drive-removable-media-symbolic",
                        p,
                    ));
                } else {
                    for n in nested {
                        let label = n
                            .file_name()
                            .map(|x| x.to_string_lossy().to_string())
                            .unwrap_or_default();
                        v.push((label, "drive-removable-media-symbolic", n));
                    }
                }
            }
        }
    }
    // Phones (MTP), cameras aur network shares GVfs ke through aate hain
    if let Some(rt) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        if let Ok(rd) = fs::read_dir(rt.join("gvfs")) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let raw = e.file_name().to_string_lossy().to_string();
                let is_phone = raw.starts_with("mtp") || raw.starts_with("gphoto2");
                let label = raw
                    .split(":host=")
                    .next()
                    .unwrap_or(&raw)
                    .replace("mtp", "Phone")
                    .replace("gphoto2", "Camera")
                    .replace("smb-share", "SMB")
                    .replace("sftp", "SFTP")
                    .replace("google-drive", "Google Drive")
                    .replace("dav", "WebDAV");
                v.push((
                    label,
                    if is_phone { "phone-symbolic" } else { "network-workgroup-symbolic" },
                    p,
                ));
            }
        }
    }
    v
}

fn entry_from(path: &Path, name: String, md: &fs::Metadata) -> Entry {
    let is_dir = md.is_dir();
    let modified = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    Entry {
        path: path.to_path_buf(),
        name,
        is_dir,
        size: if is_dir { 0 } else { md.len() },
        modified,
        ext,
    }
}

pub fn read_dir(path: &Path, show_hidden: bool) -> Vec<Entry> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(path) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if !show_hidden && name.starts_with('.') {
                continue;
            }
            let md = match fs::symlink_metadata(&p) {
                Ok(m) => m,
                Err(_) => continue,
            };
            out.push(entry_from(&p, name, &md));
        }
    }
    sort_entries(&mut out);
    out
}

pub fn sort_entries(v: &mut [Entry]) {
    v.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

pub fn fmt_size(bytes: u64) -> String {
    const U: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut s = bytes as f64;
    let mut i = 0;
    while s >= 1024.0 && i < U.len() - 1 {
        s /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", s, U[i])
    }
}

pub fn fmt_time(secs: u64) -> String {
    if secs == 0 {
        return String::new();
    }
    glib::DateTime::from_unix_local(secs as i64)
        .ok()
        .and_then(|dt| dt.format("%d %b %Y, %H:%M").ok())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

pub fn mtime_secs(md: &fs::Metadata) -> u64 {
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn icon_for(e: &Entry) -> &'static str {
    if e.is_dir {
        return "folder";
    }
    match e.ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif" => "image-x-generic",
        "mp4" | "mkv" | "webm" | "avi" | "mov" => "video-x-generic",
        "mp3" | "flac" | "ogg" | "wav" | "m4a" => "audio-x-generic",
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "zst" | "iso" => "package-x-generic",
        "pdf" => "application-pdf",
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "sh" | "json" | "toml" | "yaml" => {
            "text-x-script"
        }
        "txt" | "md" | "log" | "csv" => "text-x-generic",
        _ => "text-x-generic",
    }
}

pub fn is_image(ext: &str) -> bool {
    matches!(
        ext,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif"
    )
}

pub fn is_text(ext: &str) -> bool {
    matches!(
        ext,
        "txt" | "md" | "rs" | "py" | "js" | "ts" | "json" | "toml" | "yaml" | "yml" | "html"
            | "css" | "sh" | "c" | "cpp" | "h" | "log" | "csv" | "ini" | "conf" | "desktop"
    )
}

/// Recursive search by name, bounded so a huge home dir cannot hang the UI.
pub fn search(root: &Path, query: &str, limit: usize) -> Vec<Entry> {
    let q = query.to_lowercase();
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rd = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            let md = match fs::symlink_metadata(&p) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if name.to_lowercase().contains(&q) {
                out.push(entry_from(&p, name.clone(), &md));
                if out.len() >= limit {
                    sort_entries(&mut out);
                    return out;
                }
            }
            if md.is_dir() && !name.starts_with('.') && !md.file_type().is_symlink() {
                stack.push(p);
            }
        }
    }
    sort_entries(&mut out);
    out
}

/// Total size of a folder, used by the disk usage tool.
pub fn dir_size(path: &Path, depth: u32) -> u64 {
    if depth > 24 {
        return 0;
    }
    let mut total = 0;
    if let Ok(rd) = fs::read_dir(path) {
        for e in rd.flatten() {
            let p = e.path();
            let md = match fs::symlink_metadata(&p) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if md.is_dir() && !md.file_type().is_symlink() {
                total += dir_size(&p, depth + 1);
            } else if md.is_file() {
                total += md.len();
            }
        }
    }
    total
}

// ---------- file operations ----------

pub fn copy_path(src: &Path, dst: &Path) -> io::Result<()> {
    let md = fs::symlink_metadata(src)?;
    if md.is_dir() {
        fs::create_dir_all(dst)?;
        for e in fs::read_dir(src)? {
            let e = e?;
            copy_path(&e.path(), &dst.join(e.file_name()))?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
    }
    Ok(())
}

/// Destination that does not clobber an existing file: "a.txt" -> "a (copy).txt".
pub fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let mut cand = dir.join(name);
    if !cand.exists() {
        return cand;
    }
    let p = Path::new(name);
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let ext = p
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..1000 {
        let suffix = if i == 1 {
            " (copy)".to_string()
        } else {
            format!(" (copy {})", i)
        };
        cand = dir.join(format!("{}{}{}", stem, suffix, ext));
        if !cand.exists() {
            return cand;
        }
    }
    cand
}

pub fn move_path(src: &Path, dst: &Path) -> io::Result<()> {
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) => {
            copy_path(src, dst)?;
            remove_path(src)
        }
    }
}

pub fn remove_path(p: &Path) -> io::Result<()> {
    let md = fs::symlink_metadata(p)?;
    if md.is_dir() && !md.file_type().is_symlink() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
}

/// Move to the freedesktop trash through GIO, falling back to a real delete.
pub fn trash_path(p: &Path) -> Result<(), String> {
    let f = gio::File::for_path(p);
    match f.trash(None::<&gio::Cancellable>) {
        Ok(()) => Ok(()),
        Err(_) => remove_path(p).map_err(|e| e.to_string()),
    }
}

pub fn rename(p: &Path, new_name: &str) -> io::Result<PathBuf> {
    let parent = p.parent().unwrap_or_else(|| Path::new("/"));
    let dst = parent.join(new_name);
    if dst.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a file with that name already exists",
        ));
    }
    fs::rename(p, &dst)?;
    Ok(dst)
}

pub fn new_folder(dir: &Path, name: &str) -> io::Result<PathBuf> {
    let p = dir.join(name);
    fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn open_path(p: &Path) {
    if let Ok(uri) = glib::filename_to_uri(p, None) {
        let _ = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>);
    }
}

pub fn open_in_terminal(dir: &Path) {
    let uri = match glib::filename_to_uri(dir, None) {
        Ok(u) => u,
        Err(_) => return,
    };
    let _ = std::process::Command::new("x-terminal-emulator")
        .arg(format!("--working-directory={}", dir.to_string_lossy()))
        .spawn()
        .or_else(|_| {
            std::process::Command::new("gnome-terminal")
                .arg(format!("--working-directory={}", dir.to_string_lossy()))
                .spawn()
        })
        .or_else(|_| std::process::Command::new("konsole").arg("--workdir").arg(dir).spawn())
        .or_else(|_| std::process::Command::new("alacritty").arg("--working-directory").arg(dir).spawn())
        .map(|_| ())
        .map_err(|e| eprintln!("terminal: {} ({})", e, uri));
}

// ---------- network locations (GVfs) ----------

/// Mounts a URI with `gio mount` (GVfs) and returns the local path of the mount.
pub fn mount_uri(uri: &str) -> Option<PathBuf> {
    let out = std::process::Command::new("gio")
        .args(["mount", uri])
        .output()
        .ok()?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).to_string();
        eprintln!("gio mount failed: {}", msg);
    }
    gio::File::for_uri(uri).path()
}

// ---------- tags ----------

fn config_dir() -> PathBuf {
    home().join(".config").join("rustyfm")
}

fn tags_path() -> PathBuf {
    config_dir().join("tags.tsv")
}

pub fn load_tags() -> HashMap<String, Vec<String>> {
    let mut m = HashMap::new();
    if let Ok(s) = fs::read_to_string(tags_path()) {
        for line in s.lines() {
            if let Some((p, t)) = line.split_once('\t') {
                let tags: Vec<String> = t
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect();
                if !tags.is_empty() {
                    m.insert(p.to_string(), tags);
                }
            }
        }
    }
    m
}

pub fn tags_for(path: &Path) -> Vec<String> {
    load_tags()
        .get(&path.to_string_lossy().to_string())
        .cloned()
        .unwrap_or_default()
}

pub fn set_tags(path: &Path, tags: Vec<String>) {
    let mut m = load_tags();
    let key = path.to_string_lossy().to_string();
    let tags: Vec<String> = tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    if tags.is_empty() {
        m.remove(&key);
    } else {
        m.insert(key, tags);
    }
    let _ = fs::create_dir_all(config_dir());
    let mut out = String::new();
    for (k, v) in m {
        out.push_str(&k);
        out.push('\t');
        out.push_str(&v.join(","));
        out.push('\n');
    }
    let _ = fs::write(tags_path(), out);
}
