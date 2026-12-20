//! Cloud accounts through rclone: list remotes, mount them as local folders,
//! unmount. No token is ever read or stored by RustyFM — rclone owns
//! `~/.config/rclone/rclone.conf`, and the mount appears as a normal folder.
use gtk::glib;
use gtk::prelude::*;
use std::path::PathBuf;
use std::process::Command;

use crate::oauth;

pub struct Remote {
    pub name: String,
    pub kind: String,
    pub mounted: bool,
}

pub fn rclone_available() -> bool {
    Command::new("rclone")
        .arg("version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn cloud_root() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    home.join("Cloud")
}

pub fn mount_point(name: &str) -> PathBuf {
    cloud_root().join(name)
}

fn remote_type(name: &str) -> String {
    Command::new("rclone")
        .args(["config", "show", name])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .find(|l| l.trim_start().starts_with("type"))
                .map(|l| l.split('=').nth(1).unwrap_or("").trim().to_string())
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

pub fn list_remotes() -> Vec<Remote> {
    let mut out = Vec::new();
    if let Ok(o) = Command::new("rclone").arg("listremotes").output() {
        if o.status.success() {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let name = line.trim().trim_end_matches(':').to_string();
                if name.is_empty() {
                    continue;
                }
                let mp = mount_point(&name);
                let mounted = std::fs::read_dir(&mp).is_ok();
                let kind = remote_type(&name);
                out.push(Remote { name, kind, mounted });
            }
        }
    }
    out
}

pub fn mount(name: &str) -> Result<PathBuf, String> {
    let mp = mount_point(name);
    std::fs::create_dir_all(&mp).map_err(|e| e.to_string())?;
    if std::fs::read_dir(&mp).is_ok() {
        return Ok(mp);
    }
    let status = Command::new("rclone")
        .arg("mount")
        .arg(format!("{}:", name))
        .arg(&mp)
        .args([
            "--vfs-cache-mode",
            "writes",
            "--dir-cache-time",
            "30s",
            "--daemon",
        ])
        .status()
        .map_err(|e| format!("rclone could not start: {}", e))?;
    if !status.success() {
        return Err("rclone mount failed - run `rclone mount` manually to see the error".into());
    }
    // daemon mode returns immediately; give FUSE a moment to appear
    for _ in 0..20 {
        if std::fs::read_dir(&mp).is_ok() {
            return Ok(mp);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(mp)
}

pub fn unmount(name: &str) -> Result<(), String> {
    let mp = mount_point(name);
    let fusermount = Command::new("fusermount").arg("-u").arg(&mp).status();
    if let Ok(s) = fusermount {
        if s.success() {
            return Ok(());
        }
    }
    let umount = Command::new("umount").arg(&mp).status();
    match umount {
        Ok(s) if s.success() => Ok(()),
        _ => Err("unmount failed".into()),
    }
}

fn open_in_file_manager(path: &std::path::Path) {
    let _ = Command::new("xdg-open").arg(path).spawn();
}

fn remote_name(i: usize) -> String {
    match i {
        0 => "onedrive".to_string(),
        1 => "gdrive".to_string(),
        _ => "dropbox".to_string(),
    }
}

fn rclone_type(i: usize) -> &'static str {
    match i {
        0 => "onedrive",
        1 => "drive",
        _ => "dropbox",
    }
}

/// Writes the OAuth token into the rclone config so Mount works.
fn register_remote(i: usize, name: &str) -> Result<(), String> {
    let key = oauth::PROVIDERS[i].key;
    let token = oauth::token_for(key).ok_or_else(|| "token not found".to_string())?;
    let (cid, secret) = oauth::client_creds(key);
    if !rclone_available() {
        return Err(
            "Signed in (token saved). rclone is needed to mount: sudo apt install rclone"
                .to_string(),
        );
    }
    let token_json = format!("{{\"refresh_token\":\"{}\"}}", token.replace('"', ""));
    let mut cmd = Command::new("rclone");
    cmd.args(["config", "create", name, rclone_type(i), "token", &token_json]);
    if !cid.is_empty() {
        cmd.args(["client_id", &cid]);
    }
    if !secret.is_empty() {
        cmd.args(["client_secret", &secret]);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Already mounted system accounts: GVfs (GNOME/KDE Online Accounts) and rclone.
pub fn system_accounts() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    if let Some(rt) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        let gvfs = rt.join("gvfs");
        if let Ok(rd) = std::fs::read_dir(&gvfs) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let name = e
                        .file_name()
                        .to_string_lossy()
                        .replace(":host=", " · ")
                        .replace(":volume=", " · ");
                    out.push((name, p));
                }
            }
        }
    }
    let root = cloud_root();
    if let Ok(rd) = std::fs::read_dir(&root) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.push((format!("rclone · {}", e.file_name().to_string_lossy()), p));
            }
        }
    }
    out
}

fn spawn_terminal(command: &str) {
    let candidates: [(&str, &[&str]); 4] = [
        ("x-terminal-emulator", &["-e", command]),
        ("gnome-terminal", &["--", command]),
        ("konsole", &["-e", command]),
        ("alacritty", &["-e", command]),
    ];
    for (bin, args) in candidates {
        if Command::new(bin).args(args).spawn().is_ok() {
            return;
        }
    }
    eprintln!("no terminal found - run it manually: {}", command);
}

/// Cloud window: accounts, mount/unmount, add account through `rclone config`.
pub fn open(parent: &gtk::ApplicationWindow) {
    let win = gtk::Window::builder()
        .title("Cloud accounts")
        .transient_for(parent)
        .modal(true)
        .default_width(560)
        .default_height(470)
        .build();

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 10);
    vbox.set_margin_top(14);
    vbox.set_margin_bottom(14);
    vbox.set_margin_start(14);
    vbox.set_margin_end(14);

    let status = gtk::Label::new(Some(""));
    status.set_xalign(0.0);
    status.add_css_class("dim");

    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_child(Some(&list));
    scroll.set_vexpand(true);

    let refresh = gtk::Button::with_label("Refresh");
    let add = gtk::Button::with_label("Add account");
    add.add_css_class("suggested-action");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    row.append(&add);
    row.append(&refresh);

    if !rclone_available() {
        let hint = gtk::Label::new(Some(
            "rclone is not installed.\n\nDebian/Ubuntu:  sudo apt install rclone\nFedora:  sudo dnf install rclone\nArch:  sudo pacman -S rclone\n\nThen use \"Add account\" to connect OneDrive / Google Drive / Dropbox.",
        ));
        hint.set_xalign(0.0);
        hint.set_wrap(true);
        vbox.append(&hint);
        vbox.append(&row);
        win.set_child(Some(&vbox));
        win.present();
        return;
    }

    // one-click sign in (OAuth + PKCE, token stays on this machine)
    let signin = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for i in 0..oauth::PROVIDERS.len() {
        let btn = gtk::Button::with_label(&format!("Sign in · {}", oauth::PROVIDERS[i].label));
        let status2 = status.clone();
        btn.connect_clicked(move |_| {
            status2.set_text(&format!(
                "{} — sign in through the browser, then press Allow...",
                oauth::PROVIDERS[i].label
            ));
            let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
            std::thread::spawn(move || {
                let res = oauth::login(&oauth::PROVIDERS[i]);
                let _ = tx.send(res);
            });
            let status3 = status2.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
                match rx.try_recv() {
                    Ok(Ok(_)) => {
                        let name = remote_name(i);
                        match register_remote(i, &name) {
                            Ok(()) => status3
                                .set_text(&format!("{} connected - press Mount", name)),
                            Err(e) => status3.set_text(&e),
                        }
                        glib::ControlFlow::Break
                    }
                    Ok(Err(e)) => {
                        status3.set_text(&e);
                        glib::ControlFlow::Break
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
                }
            });
        });
        signin.append(&btn);
    }

    vbox.append(&signin);
    vbox.append(&scroll);
    vbox.append(&row);
    vbox.append(&status);
    win.set_child(Some(&vbox));

    let fill = {
        let list = list.clone();
        let status = status.clone();
        std::rc::Rc::new(move || {
            while let Some(child) = list.first_child() {
                list.remove(&child);
            }
            let remotes = list_remotes();
            if remotes.is_empty() {
                let l = gtk::Label::new(Some("No accounts yet - use \"Add account\"."));
                l.set_xalign(0.0);
                l.set_margin_top(8);
                list.append(&l);
                status.set_text("");
                return;
            }
            for r in remotes {
                let row = gtk::ListBoxRow::new();
                let hb = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                hb.set_margin_top(4);
                hb.set_margin_bottom(4);
                hb.set_margin_start(4);
                hb.set_margin_end(4);

                let name = gtk::Label::new(Some(&format!(
                    "{}  ({}){}",
                    r.name,
                    if r.kind.is_empty() { "remote" } else { r.kind.as_str() },
                    if r.mounted { "  · mounted" } else { "" }
                )));
                name.set_xalign(0.0);
                name.set_hexpand(true);
                name.set_ellipsize(gtk::pango::EllipsizeMode::End);

                let btn_mount = gtk::Button::with_label(if r.mounted { "Unmount" } else { "Mount" });
                let btn_open = gtk::Button::with_label("Open");
                btn_open.set_sensitive(r.mounted);

                let st = status.clone();
                let fill2 = list.clone();
                {
                    let rname = r.name.clone();
                    let mounted = r.mounted;
                    let status = st.clone();
                    let fill3 = fill2.clone();
                    let open_btn = btn_open.clone();
                    btn_mount.connect_clicked(move |_| {
                        if mounted {
                            match unmount(&rname) {
                                Ok(()) => status.set_text(&format!("Unmounted {}", rname)),
                                Err(e) => status.set_text(&e),
                            }
                        } else {
                            status.set_text(&format!("Mounting {} ...", rname));
                            match mount(&rname) {
                                Ok(p) => {
                                    status.set_text(&format!("Mounted at {}", p.to_string_lossy()));
                                    open_btn.set_sensitive(true);
                                }
                                Err(e) => status.set_text(&e),
                            }
                        }
                        let _ = &fill3;
                    });
                }
                {
                    let rname = r.name.clone();
                    let status = st.clone();
                    btn_open.connect_clicked(move |_| {
                        let p = mount_point(&rname);
                        if p.exists() {
                            open_in_file_manager(&p);
                        } else {
                            status.set_text("Mount it first");
                        }
                    });
                }

                hb.append(&name);
                hb.append(&btn_mount);
                hb.append(&btn_open);
                row.set_child(Some(&hb));
                list.append(&row);
            }
            for (name, path) in system_accounts() {
                let row = gtk::ListBoxRow::new();
                let hb = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                hb.set_margin_top(4);
                hb.set_margin_bottom(4);
                hb.set_margin_start(4);
                hb.set_margin_end(4);
                let l = gtk::Label::new(Some(&format!("{}  ·  system", name)));
                l.set_xalign(0.0);
                l.set_hexpand(true);
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                let openb = gtk::Button::with_label("Open");
                let p2 = path.clone();
                openb.connect_clicked(move |_| open_in_file_manager(&p2));
                hb.append(&l);
                hb.append(&openb);
                row.set_child(Some(&hb));
                list.append(&row);
            }
        })
    };

    fill();
    {
        let fill = fill.clone();
        refresh.connect_clicked(move |_| fill());
    }
    {
        let fill = fill.clone();
        let status = status.clone();
        add.connect_clicked(move |_| {
            status.set_text("Running rclone config in a terminal - create the remote, then press Refresh");
            spawn_terminal("rclone config");
            let fill = fill.clone();
            glib::timeout_add_seconds_local(3, move || {
                fill();
                glib::ControlFlow::Break
            });
        });
    }

    win.present();
}
