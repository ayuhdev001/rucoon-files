//! Right-hand preview pane: image thumbnail, text peek, tags and file info.
use gtk::prelude::*;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use crate::fsutil;

pub struct Preview {
    pub root: gtk::Box,
    title: gtk::Label,
    picture: gtk::Picture,
    text: gtk::Label,
    tags: gtk::Box,
    info: gtk::Label,
}

impl Preview {
    pub fn new() -> Rc<Self> {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
        root.set_size_request(300, -1);
        root.set_margin_top(6);
        root.set_margin_bottom(6);
        root.set_margin_start(6);
        root.set_margin_end(6);

        let title = gtk::Label::new(Some("Preview"));
        title.add_css_class("preview-title");
        title.set_xalign(0.0);
        title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);

        let picture = gtk::Picture::new();
        picture.set_can_shrink(true);
        picture.set_size_request(-1, 200);

        let tags = gtk::Box::new(gtk::Orientation::Horizontal, 4);

        let text = gtk::Label::new(None);
        text.set_xalign(0.0);
        text.set_wrap(true);
        text.set_selectable(true);
        text.add_css_class("dim");

        let scroll = gtk::ScrolledWindow::new();
        scroll.set_child(Some(&text));
        scroll.set_vexpand(true);
        scroll.set_hexpand(true);

        let info = gtk::Label::new(None);
        info.set_xalign(0.0);
        info.add_css_class("dim");
        info.set_wrap(true);
        info.set_selectable(true);

        root.append(&title);
        root.append(&picture);
        root.append(&tags);
        root.append(&scroll);
        root.append(&info);

        Rc::new(Preview {
            root,
            title,
            picture,
            text,
            tags,
            info,
        })
    }

    pub fn clear(&self) {
        self.title.set_text("Preview");
        self.picture.set_filename(None::<&Path>);
        self.picture.set_visible(false);
        self.text.set_text("");
        self.info.set_text("");
        while let Some(c) = self.tags.first_child() {
            self.tags.remove(&c);
        }
    }

    pub fn show(&self, path: &Path) {
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
        self.title.set_text(&name);

        while let Some(c) = self.tags.first_child() {
            self.tags.remove(&c);
        }
        for t in fsutil::tags_for(path) {
            let chip = gtk::Label::new(Some(&t));
            chip.add_css_class("tagchip");
            self.tags.append(&chip);
        }

        let ext = path
            .extension()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let md = fs::metadata(path).ok();
        let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);

        if is_dir {
            self.picture.set_filename(None::<&Path>);
            self.picture.set_visible(false);
            self.text.set_visible(true);
            let count = fs::read_dir(path).map(|r| r.count()).unwrap_or(0);
            self.text.set_text(&format!("Folder · {} items", count));
        } else if fsutil::is_image(&ext) {
            self.text.set_visible(false);
            self.picture.set_visible(true);
            self.picture.set_filename(Some(path));
        } else if fsutil::is_text(&ext) {
            self.picture.set_filename(None::<&Path>);
            self.picture.set_visible(false);
            self.text.set_visible(true);
            let content = fs::read(path)
                .map(|b| {
                    let n = b.len().min(20000);
                    String::from_utf8_lossy(&b[..n]).to_string()
                })
                .unwrap_or_default();
            self.text.set_text(&content);
        } else {
            self.picture.set_filename(None::<&Path>);
            self.picture.set_visible(false);
            self.text.set_visible(true);
            self.text
                .set_text("No inline preview for this type. Press Enter to open it in the default app.");
        }

        let mut info = String::new();
        if let Some(m) = &md {
            info.push_str(&fsutil::fmt_size(m.len()));
            let when = fsutil::fmt_time(fsutil::mtime_secs(m));
            if !when.is_empty() {
                info.push_str("  ·  ");
                info.push_str(&when);
            }
            info.push('\n');
        }
        info.push_str(&path.to_string_lossy());
        self.info.set_text(&info);
    }
}
