use gtk4::prelude::*;
use gtk4::{self as gtk, glib, Orientation};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// Longest a scan may keep spinning before the UI gives up waiting.
/// Guards against a lost "finished" event leaving the animation running
/// forever (which would keep redrawing on slow machines).
const SPIN_TIMEOUT: Duration = Duration::from_secs(20);

/// A footer button with a reload icon that spins while a scan is running.
#[derive(Clone)]
pub struct ScanButton {
    button: gtk::Button,
    icon: gtk::Image,
    label: gtk::Label,
    idle_text: Rc<str>,
    busy_text: Rc<str>,
    scanning: Rc<Cell<bool>>,
    generation: Rc<Cell<u32>>,
}

impl ScanButton {
    pub fn new(idle_text: &str, busy_text: &str, tooltip: &str) -> Self {
        let icon = gtk::Image::builder()
            .icon_name("view-refresh-symbolic")
            .css_classes(["orbit-refresh-icon"])
            .valign(gtk::Align::Center)
            .build();

        let label = gtk::Label::builder()
            .label(idle_text)
            .valign(gtk::Align::Center)
            .build();

        let content = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .halign(gtk::Align::Center)
            .build();
        content.append(&icon);
        content.append(&label);

        let button = gtk::Button::builder()
            .child(&content)
            .css_classes(["orbit-button", "primary", "flat"])
            .hexpand(true)
            .tooltip_text(tooltip)
            .build();

        Self {
            button,
            icon,
            label,
            idle_text: Rc::from(idle_text),
            busy_text: Rc::from(busy_text),
            scanning: Rc::new(Cell::new(false)),
            generation: Rc::new(Cell::new(0)),
        }
    }

    pub fn button(&self) -> &gtk::Button {
        &self.button
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning.get()
    }

    pub fn set_scanning(&self, on: bool) {
        // Any state change invalidates a pending timeout from an earlier scan.
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.scanning.set(on);

        if on {
            self.icon.add_css_class("spinning");
            self.label.set_label(&*self.busy_text);

            let this = self.clone();
            glib::timeout_add_local_once(SPIN_TIMEOUT, move || {
                if this.generation.get() == generation {
                    this.set_scanning(false);
                }
            });
        } else {
            self.icon.remove_css_class("spinning");
            self.label.set_label(&*self.idle_text);
        }
    }
}
