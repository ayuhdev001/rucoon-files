//! One file pane: path bar + file list. All disk work happens on a worker
//! thread, so a slow network share or a huge folder never freezes the window.
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, TryRecvError};
use std::time::Duration;

use crate::fsutil::{self, Entry};
use crate::preview::Preview;

struct State {
    cwd: PathBuf,
    entries: Vec<Entry>,
    searching: bool,
}

pub struct Pane {
    pub root: gtk::Box,
    pub list: gtk::ListBox,
    pub path_entry: gtk::Entry,
    pub status: gtk::Label,
    state: Rc<RefCell<State>>,
    preview: Rc<Preview>,
}

impl Pane {
    pub fn new(
        preview: Rc<Preview>,
        status: gtk::Label,
        active: Rc<RefCell<Option<Rc<Pane>>>>,
        start: PathBuf,
    ) -> Rc<Self> {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        bar.add_css_class("pane-bar");
        let up = gtk::Button::from_icon_name("go-up-symbolic");
        up.set_tooltip_text(Some("Upar jao (Alt+Up)"));
        let path_entry = gtk::Entry::new();
        path_entry.set_hexpand(true);
        path_entry.set_placeholder_text(Some("/path ya smb://server/share"));
        let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
        refresh.set_tooltip_text(Some("Refresh (F5)"));
        bar.append(&up);
        bar.append(&path_entry);
        bar.append(&refresh);

        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Single);
        list.add_css_class("filelist");

        let scroll = gtk::ScrolledWindow::new();
        scroll.set_child(Some(&list));
        scroll.set_vexpand(true);
        scroll.set_hexpand(true);

        root.append(&bar);
        root.append(&scroll);

        let pane = Rc::new(Pane {
            root,
            list: list.clone(),
            path_entry: path_entry.clone(),
            status: status.clone(),
            state: Rc::new(RefCell::new(State {
                cwd: start.clone(),
                entries: Vec::new(),
                searching: false,
            })),
            preview,
        });

        {
            let p = pane.clone();
            up.connect_clicked(move |_| p.go_up());
        }
        {
            let p = pane.clone();
            refresh.connect_clicked(move |_| p.reload());
        }
        {
            let p = pane.clone();
            path_entry.connect_activate(move |e| {
                let text = e.text().to_string();
                p.navigate_text(&text);
            });
        }
        {
            let p = pane.clone();
            list.connect_row_activated(move |_, row| p.activate_row(row.index() as usize));
        }
        {
            let p = pane.clone();
            let a = active.clone();
            list.connect_row_selected(move |_, row| {
                if let Some(row) = row {
                    *a.borrow_mut() = Some(p.clone());
                    p.select_row(row.index() as usize);
                }
            });
        }

        pane.path_entry.set_text(&start.to_string_lossy());
        pane.reload();
        pane
    }

    pub fn cwd(&self) -> PathBuf {
        self.state.borrow().cwd.clone()
    }

    pub fn selected_entry(&self) -> Option<Entry> {
        let row = self.list.selected_row()?;
        let idx = row.index() as usize;
        self.state.borrow().entries.get(idx).cloned()
    }

    pub fn focus_path(&self) {
        self.path_entry.grab_focus();
    }

    pub fn navigate(self: &Rc<Self>, path: PathBuf) {
        {
            let mut st = self.state.borrow_mut();
            st.cwd = path.clone();
            st.searching = false;
        }
        self.path_entry.set_text(&path.to_string_lossy());
        self.reload();
    }

    pub fn navigate_text(self: &Rc<Self>, text: &str) {
        let t = text.trim().to_string();
        if t.is_empty() {
            return;
        }
        if t.contains("://") {
            self.status.set_text(&format!("Mount ho raha hai: {}", t));
            let (tx, rx) = channel::<Option<PathBuf>>();
            let uri = t.clone();
            std::thread::spawn(move || {
                let _ = tx.send(fsutil::mount_uri(&uri));
            });
            let this = self.clone();
            glib::timeout_add_local(Duration::from_millis(150), move || match rx.try_recv() {
                Ok(Some(p)) => {
                    this.navigate(p);
                    glib::ControlFlow::Break
                }
                Ok(None) => {
                    this.status.set_text(
                        "Mount fail. Terminal me `gio mount smb://server/share` try karo.",
                    );
                    glib::ControlFlow::Break
                }
                Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
            });
            return;
        }
        let p = PathBuf::from(fsutil::expand(&t));
        if p.is_dir() {
            self.navigate(p);
        } else {
            self.status.set_text(&format!("Folder nahi mila: {}", p.to_string_lossy()));
        }
    }

    pub fn go_up(self: &Rc<Self>) {
        let cwd = self.cwd();
        if let Some(parent) = cwd.parent() {
            self.navigate(parent.to_path_buf());
        }
    }

    pub fn reload(self: &Rc<Self>) {
        let dir = self.cwd();
        self.status.set_text(&format!("Loading {}", dir.to_string_lossy()));
        let (tx, rx) = channel::<Vec<Entry>>();
        std::thread::spawn(move || {
            let _ = tx.send(fsutil::read_dir(&dir, true));
        });
        let this = self.clone();
        glib::timeout_add_local(Duration::from_millis(60), move || match rx.try_recv() {
            Ok(entries) => {
                this.fill(entries);
                glib::ControlFlow::Break
            }
            Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
        });
    }

    pub fn search_here(self: &Rc<Self>, query: &str) {
        let q = query.trim().to_string();
        if q.is_empty() {
            self.reload();
            return;
        }
        let root = self.cwd();
        self.status.set_text(&format!("Search: {} ({})", q, root.to_string_lossy()));
        let (tx, rx) = channel::<Vec<Entry>>();
        std::thread::spawn(move || {
            let _ = tx.send(fsutil::search(&root, &q, 2000));
        });
        let this = self.clone();
        glib::timeout_add_local(Duration::from_millis(120), move || match rx.try_recv() {
            Ok(entries) => {
                this.fill(entries);
                glib::ControlFlow::Break
            }
            Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
        });
    }

    fn fill(self: &Rc<Self>, entries: Vec<Entry>) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let n = entries.len();
        for e in entries.iter() {
            let row = gtk::ListBoxRow::new();
            let hb = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            hb.set_margin_top(1);
            hb.set_margin_bottom(1);

            let icon = gtk::Image::from_icon_name(fsutil::icon_for(e));
            icon.set_pixel_size(16);

            let name = gtk::Label::new(Some(&e.name));
            name.set_xalign(0.0);
            name.set_hexpand(true);
            name.set_ellipsize(gtk::pango::EllipsizeMode::End);

            let size_text = if e.is_dir {
                String::new()
            } else {
                fsutil::fmt_size(e.size)
            };
            let size = gtk::Label::new(Some(&size_text));
            size.add_css_class("dim");
            size.set_width_chars(9);
            size.set_xalign(1.0);

            let time = gtk::Label::new(Some(&fsutil::fmt_time(e.modified)));
            time.add_css_class("dim");

            hb.append(&icon);
            hb.append(&name);
            hb.append(&size);
            hb.append(&time);
            row.set_child(Some(&hb));
            row.set_tooltip_text(Some(&e.path.to_string_lossy()));
            self.list.append(&row);
        }
        self.state.borrow_mut().entries = entries;
        self.status.set_text(&format!(
            "{} items  ·  {}",
            n,
            self.cwd().to_string_lossy()
        ));
    }

    fn activate_row(self: &Rc<Self>, idx: usize) {
        let (path, is_dir) = {
            let st = self.state.borrow();
            match st.entries.get(idx) {
                Some(e) => (e.path.clone(), e.is_dir),
                None => return,
            }
        };
        if is_dir {
            self.navigate(path);
        } else {
            fsutil::open_path(&path);
        }
    }

    fn select_row(&self, idx: usize) {
        let entry = self.state.borrow().entries.get(idx).cloned();
        match entry {
            Some(e) => {
                self.preview.show(&e.path);
                self.status.set_text(&format!(
                    "{}  ·  {}",
                    e.path.to_string_lossy(),
                    if e.is_dir {
                        "folder".to_string()
                    } else {
                        fsutil::fmt_size(e.size)
                    }
                ));
            }
            None => self.preview.clear(),
        }
    }
}
