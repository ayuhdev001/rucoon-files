mod cloud;
mod fsutil;
mod oauth;
mod pane;
mod preview;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use pane::Pane;
use preview::Preview;

const APP_ID: &str = "dev.ayush.RustyFM";

const CSS: &str = r#"
.pane-bar { padding: 4px; background: rgba(0,0,0,0.05); }
.filelist row { padding: 2px 6px; }
.dim { opacity: 0.55; }
.statusbar { padding: 4px 8px; background: rgba(0,0,0,0.05); }
.sidebar { background: rgba(0,0,0,0.03); }
.preview-title { font-weight: bold; padding: 6px; }
.tagchip { background: rgba(53,132,228,0.28); border-radius: 6px; padding: 1px 6px; }
"#;

struct Tab {
    paned: gtk::Paned,
    panes: Vec<Rc<Pane>>,
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| {
        let provider = gtk::CssProvider::new();
        provider.load_from_data(CSS);
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    });
    app.connect_activate(build_ui);
    app.run()
}

fn make_tab(
    preview: Rc<Preview>,
    status: gtk::Label,
    active: Rc<RefCell<Option<Rc<Pane>>>>,
    start: PathBuf,
) -> (gtk::Paned, Rc<Pane>) {
    let p = Pane::new(preview, status, active, start);
    let paned = gtk::Paned::new(gtk::Orientation::Horizontal);
    paned.set_start_child(Some(&p.root));
    paned.set_wide_handle(true);
    paned.set_resize_start_child(true);
    paned.set_resize_end_child(true);
    (paned, p)
}

fn ask_text<F>(parent: &gtk::ApplicationWindow, title: &str, initial: &str, cb: F)
where
    F: Fn(String) + 'static,
{
    let dlg = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .default_width(420)
        .build();

    let b = gtk::Box::new(gtk::Orientation::Vertical, 8);
    b.set_margin_top(12);
    b.set_margin_bottom(12);
    b.set_margin_start(12);
    b.set_margin_end(12);

    let entry = gtk::Entry::new();
    entry.set_text(initial);
    entry.select_region(0, -1);

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let ok = gtk::Button::with_label("OK");
    ok.add_css_class("suggested-action");
    let cancel = gtk::Button::with_label("Cancel");
    ok.set_hexpand(true);
    row.append(&ok);
    row.append(&cancel);

    b.append(&entry);
    b.append(&row);
    dlg.set_child(Some(&b));

    let cb = Rc::new(cb);
    let submit: Rc<dyn Fn()> = {
        let dlg = dlg.clone();
        let entry = entry.clone();
        let cb = cb.clone();
        Rc::new(move || {
            let text = entry.text().to_string();
            dlg.close();
            (cb)(text);
        })
    };
    {
        let s = submit.clone();
        ok.connect_clicked(move |_| s());
    }
    {
        let s = submit.clone();
        entry.connect_activate(move |_| s());
    }
    {
        let d = dlg.clone();
        cancel.connect_clicked(move |_| d.close());
    }

    dlg.present();
    entry.grab_focus();
}

fn build_ui(app: &gtk::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("RustyFM")
        .default_width(1200)
        .default_height(720)
        .build();

    let preview = Preview::new();
    let status = gtk::Label::new(Some("Ready"));
    status.set_xalign(0.0);
    status.add_css_class("statusbar");
    status.set_ellipsize(gtk::pango::EllipsizeMode::Middle);

    let active: Rc<RefCell<Option<Rc<Pane>>>> = Rc::new(RefCell::new(None));
    let tabs: Rc<RefCell<Vec<Tab>>> = Rc::new(RefCell::new(Vec::new()));

    // ---------- header bar ----------
    let header = gtk::HeaderBar::new();
    let new_tab_btn = gtk::Button::from_icon_name("tab-new-symbolic");
    new_tab_btn.set_tooltip_text(Some("Naya tab (Ctrl+T)"));
    let split_btn = gtk::Button::from_icon_name("view-dual-symbolic");
    split_btn.set_tooltip_text(Some("Dual pane (F3)"));
    let cloud_btn = gtk::Button::from_icon_name("folder-remote-symbolic");
    cloud_btn.set_tooltip_text(Some("Cloud accounts (rclone)"));
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search (Ctrl+F)"));
    search.set_width_chars(22);
    let preview_btn = gtk::ToggleButton::new();
    preview_btn.set_icon_name("view-reveal-symbolic");
    preview_btn.set_active(true);
    preview_btn.set_tooltip_text(Some("Preview pane (F7)"));
    header.pack_start(&new_tab_btn);
    header.pack_start(&split_btn);
    header.pack_start(&cloud_btn);
    header.pack_end(&preview_btn);
    header.pack_end(&search);
    window.set_titlebar(Some(&header));

    // ---------- sidebar ----------
    let sidebar = gtk::ListBox::new();
    sidebar.add_css_class("sidebar");
    sidebar.set_selection_mode(gtk::SelectionMode::Single);
    let places = fsutil::places();
    for (label, icon, path) in places.iter() {
        let row = gtk::ListBoxRow::new();
        let hb = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        hb.set_margin_top(3);
        hb.set_margin_bottom(3);
        let img = gtk::Image::from_icon_name(icon);
        img.set_pixel_size(16);
        let l = gtk::Label::new(Some(label));
        l.set_xalign(0.0);
        hb.append(&img);
        hb.append(&l);
        row.set_child(Some(&hb));
        row.set_tooltip_text(Some(&path.to_string_lossy()));
        sidebar.append(&row);
    }
    let side_scroll = gtk::ScrolledWindow::new();
    side_scroll.set_child(Some(&sidebar));
    side_scroll.set_size_request(190, -1);
    side_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);

    // ---------- notebook ----------
    let notebook = gtk::Notebook::new();
    notebook.set_hexpand(true);
    notebook.set_vexpand(true);
    notebook.set_scrollable(true);

    let (paned, first) = make_tab(
        preview.clone(),
        status.clone(),
        active.clone(),
        fsutil::home(),
    );
    notebook.append_page(&paned, Some(&gtk::Label::new(Some("Home"))));
    tabs.borrow_mut().push(Tab {
        paned,
        panes: vec![first.clone()],
    });
    *active.borrow_mut() = Some(first);

    let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    body.append(&side_scroll);
    body.append(&notebook);
    body.append(&preview.root);

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
    vbox.append(&body);
    vbox.append(&status);
    window.set_child(Some(&vbox));

    // ---------- sidebar click ----------
    {
        let active = active.clone();
        let places = places.clone();
        sidebar.connect_row_activated(move |_, row| {
            let idx = row.index() as usize;
            if let Some((_, _, path)) = places.get(idx) {
                if let Some(p) = active.borrow().clone() {
                    p.navigate(path.clone());
                }
            }
        });
    }

    // ---------- actions ----------
    let new_tab_fn: Rc<dyn Fn()> = {
        let notebook = notebook.clone();
        let tabs = tabs.clone();
        let preview = preview.clone();
        let status = status.clone();
        let active = active.clone();
        Rc::new(move || {
            let start = active
                .borrow()
                .as_ref()
                .map(|p| p.cwd())
                .unwrap_or_else(fsutil::home);
            let (paned, p) = make_tab(preview.clone(), status.clone(), active.clone(), start);
            notebook.append_page(&paned, Some(&gtk::Label::new(Some("Tab"))));
            tabs.borrow_mut().push(Tab {
                paned,
                panes: vec![p.clone()],
            });
            let n = notebook.n_pages();
            if n > 0 {
                notebook.set_current_page(Some(n - 1));
            }
            *active.borrow_mut() = Some(p);
        })
    };

    let split_fn: Rc<dyn Fn()> = {
        let notebook = notebook.clone();
        let tabs = tabs.clone();
        let preview = preview.clone();
        let status = status.clone();
        let active = active.clone();
        Rc::new(move || {
            let idx = notebook.current_page().unwrap_or(0) as usize;
            let start = active
                .borrow()
                .as_ref()
                .map(|p| p.cwd())
                .unwrap_or_else(fsutil::home);
            let mut t = tabs.borrow_mut();
            if let Some(tab) = t.get_mut(idx) {
                if tab.panes.len() == 1 {
                    let p2 = Pane::new(preview.clone(), status.clone(), active.clone(), start);
                    tab.paned.set_end_child(Some(&p2.root));
                    tab.panes.push(p2);
                } else {
                    tab.panes.pop();
                    tab.paned.set_end_child(None::<&gtk::Widget>);
                }
            }
        })
    };

    let toggle_preview_fn: Rc<dyn Fn()> = {
        let btn = preview_btn.clone();
        Rc::new(move || btn.set_active(!btn.is_active()))
    };
    {
        let preview = preview.clone();
        preview_btn.connect_toggled(move |b| preview.root.set_visible(b.is_active()));
    }

    let rename_fn: Rc<dyn Fn()> = {
        let win = window.clone();
        let active = active.clone();
        let status = status.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            let entry = match pane.selected_entry() {
                Some(e) => e,
                None => {
                    status.set_text("Pehle koi file select karo");
                    return;
                }
            };
            let pane2 = pane.clone();
            let status2 = status.clone();
            let win2 = win.clone();
            let current_name = entry.name.clone();
            ask_text(&win2, "Rename", &current_name, move |new_name| {
                let name = new_name.trim().to_string();
                if name.is_empty() || name == entry.name {
                    return;
                }
                match fsutil::rename(&entry.path, &name) {
                    Ok(_) => {
                        status2.set_text(&format!("Renamed: {}", name));
                        pane2.reload();
                    }
                    Err(e) => status2.set_text(&format!("Rename fail: {}", e)),
                }
            });
        })
    };

    let delete_fn: Rc<dyn Fn()> = {
        let active = active.clone();
        let status = status.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            let entry = match pane.selected_entry() {
                Some(e) => e,
                None => {
                    status.set_text("Pehle koi file select karo");
                    return;
                }
            };
            match fsutil::trash_path(&entry.path) {
                Ok(()) => {
                    status.set_text(&format!("Trash me bheja: {}", entry.name));
                    pane.reload();
                }
                Err(e) => status.set_text(&format!("Delete fail: {}", e)),
            }
        })
    };

    let new_folder_fn: Rc<dyn Fn()> = {
        let win = window.clone();
        let active = active.clone();
        let status = status.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            let dir = pane.cwd();
            let pane2 = pane.clone();
            let status2 = status.clone();
            let win2 = win.clone();
            ask_text(&win2, "New folder", "untitled folder", move |name| {
                let name = name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                match fsutil::new_folder(&dir, &name) {
                    Ok(_) => {
                        status2.set_text(&format!("Folder bana: {}", name));
                        pane2.reload();
                    }
                    Err(e) => status2.set_text(&format!("Folder fail: {}", e)),
                }
            });
        })
    };

    let tag_fn: Rc<dyn Fn()> = {
        let win = window.clone();
        let active = active.clone();
        let status = status.clone();
        let preview = preview.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            let entry = match pane.selected_entry() {
                Some(e) => e,
                None => {
                    status.set_text("Pehle koi file select karo");
                    return;
                }
            };
            let current = fsutil::tags_for(&entry.path).join(", ");
            let path = entry.path.clone();
            let status2 = status.clone();
            let preview2 = preview.clone();
            let win2 = win.clone();
            ask_text(&win2, "Tags (comma se alag)", &current, move |text| {
                let tags: Vec<String> = text
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                fsutil::set_tags(&path, tags.clone());
                status2.set_text(&format!("Tags: {}", tags.join(", ")));
                preview2.show(&path);
            });
        })
    };

    // ---------- clipboard: copy / cut / paste ----------
    let clip: Rc<RefCell<Option<(PathBuf, bool)>>> = Rc::new(RefCell::new(None));

    let copy_fn: Rc<dyn Fn()> = {
        let active = active.clone();
        let status = status.clone();
        let clip = clip.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            match pane.selected_entry() {
                Some(e) => {
                    status.set_text(&format!("Copy: {}", e.name));
                    *clip.borrow_mut() = Some((e.path, false));
                }
                None => status.set_text("Pehle koi file select karo"),
            }
        })
    };

    let cut_fn: Rc<dyn Fn()> = {
        let active = active.clone();
        let status = status.clone();
        let clip = clip.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            match pane.selected_entry() {
                Some(e) => {
                    status.set_text(&format!("Cut: {}", e.name));
                    *clip.borrow_mut() = Some((e.path, true));
                }
                None => status.set_text("Pehle koi file select karo"),
            }
        })
    };

    let paste_fn: Rc<dyn Fn()> = {
        let active = active.clone();
        let status = status.clone();
        let clip = clip.clone();
        Rc::new(move || {
            let pane = match active.borrow().clone() {
                Some(p) => p,
                None => return,
            };
            let (src, is_cut) = match clip.borrow().clone() {
                Some(v) => v,
                None => {
                    status.set_text("Clipboard khali hai (Ctrl+C / Ctrl+X)");
                    return;
                }
            };
            let dst_dir = pane.cwd();
            let name = src
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() {
                return;
            }
            let dst = if is_cut {
                dst_dir.join(&name)
            } else {
                fsutil::unique_dest(&dst_dir, &name)
            };
            status.set_text(&format!("Paste: {}", dst.to_string_lossy()));
            let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
            let src2 = src.clone();
            let dst2 = dst.clone();
            let dst3 = dst.clone();
            std::thread::spawn(move || {
                let res = if is_cut {
                    fsutil::move_path(&src2, &dst2)
                } else {
                    fsutil::copy_path(&src2, &dst2)
                };
                let _ = tx.send(res.map_err(|e| e.to_string()));
            });
            let pane2 = pane.clone();
            let status2 = status.clone();
            let clip2 = clip.clone();
            glib::timeout_add_local(Duration::from_millis(100), move || match rx.try_recv() {
                Ok(Ok(())) => {
                    status2.set_text(&format!("Paste ho gaya: {}", dst3.to_string_lossy()));
                    if is_cut {
                        *clip2.borrow_mut() = None;
                    }
                    pane2.reload();
                    glib::ControlFlow::Break
                }
                Ok(Err(e)) => {
                    status2.set_text(&format!("Paste fail: {}", e));
                    glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
            });
        })
    };

    let terminal_fn: Rc<dyn Fn()> = {
        let active = active.clone();
        Rc::new(move || {
            if let Some(p) = active.borrow().clone() {
                fsutil::open_in_terminal(&p.cwd());
            }
        })
    };

    // ---------- buttons ----------
    {
        let f = new_tab_fn.clone();
        new_tab_btn.connect_clicked(move |_| f());
    }
    {
        let f = split_fn.clone();
        split_btn.connect_clicked(move |_| f());
    }
    {
        let win = window.clone();
        cloud_btn.connect_clicked(move |_| cloud::open(&win));
    }
    {
        let active = active.clone();
        search.connect_activate(move |e| {
            let q = e.text().to_string();
            if let Some(p) = active.borrow().clone() {
                p.search_here(&q);
            }
        });
    }

    // ---------- keyboard ----------
    let key = gtk::EventControllerKey::new();
    {
        let active = active.clone();
        let new_tab_fn = new_tab_fn.clone();
        let split_fn = split_fn.clone();
        let rename_fn = rename_fn.clone();
        let delete_fn = delete_fn.clone();
        let new_folder_fn = new_folder_fn.clone();
        let tag_fn = tag_fn.clone();
        let toggle_preview_fn = toggle_preview_fn.clone();
        let copy_fn = copy_fn.clone();
        let cut_fn = cut_fn.clone();
        let paste_fn = paste_fn.clone();
        let terminal_fn = terminal_fn.clone();
        let search = search.clone();
        key.connect_key_pressed(move |_, keyval, _code, state| {
            let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
            match keyval {
                gdk::Key::F5 => {
                    if let Some(p) = active.borrow().clone() {
                        p.reload();
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::F2 => {
                    rename_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::F3 => {
                    split_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::F7 => {
                    toggle_preview_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::Delete => {
                    delete_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::t if ctrl => {
                    new_tab_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::n if ctrl => {
                    new_folder_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::f if ctrl => {
                    search.grab_focus();
                    glib::Propagation::Stop
                }
                gdk::Key::l if ctrl => {
                    if let Some(p) = active.borrow().clone() {
                        p.focus_path();
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::c if ctrl => {
                    copy_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::x if ctrl => {
                    cut_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::v if ctrl => {
                    paste_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::F4 => {
                    terminal_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::d if ctrl => {
                    tag_fn();
                    glib::Propagation::Stop
                }
                gdk::Key::Up if state.contains(gdk::ModifierType::ALT_MASK) => {
                    if let Some(p) = active.borrow().clone() {
                        p.go_up();
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
    }
    window.add_controller(key);

    window.present();
}
