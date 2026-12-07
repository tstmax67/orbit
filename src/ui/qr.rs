use gtk4::prelude::*;
use gtk4::{self as gtk, gdk, glib};
use qrcode::{Color, EcLevel, QrCode};

/// Quiet zone (in modules) kept around the code so scanners can find it.
const QUIET_ZONE: usize = 4;
/// Target edge length of the rendered code in pixels.
const TARGET_SIZE: usize = 220;

/// What the details overlay can ask the app to turn into a QR code.
#[derive(Clone, Debug)]
pub enum QrRequest {
    /// Saved WiFi profile looked up by SSID / connection id.
    WifiSsid(String),
    /// Saved WiFi profile looked up by its NetworkManager settings path.
    WifiPath(String),
}

/// Renders `data` as a crisp black-on-white QR code.
///
/// The texture is generated once at an integer pixel-per-module scale, so GTK
/// never has to resample it: no blur, no per-frame work.
pub fn build_qr_widget(data: &str) -> Result<gtk::Box, String> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M)
        .map_err(|e| format!("Could not build QR code: {}", e))?;

    let modules = code.width();
    let total = modules + QUIET_ZONE * 2;
    let scale = (TARGET_SIZE / total).max(2);
    let px = total * scale;

    // Opaque white canvas; only dark modules are painted.
    let mut buf = vec![255u8; px * px * 4];
    for (i, color) in code.to_colors().into_iter().enumerate() {
        if color != Color::Dark {
            continue;
        }
        let mx = i % modules + QUIET_ZONE;
        let my = i / modules + QUIET_ZONE;
        for dy in 0..scale {
            let row = ((my * scale + dy) * px + mx * scale) * 4;
            for dx in 0..scale {
                let o = row + dx * 4;
                buf[o] = 0;
                buf[o + 1] = 0;
                buf[o + 2] = 0;
            }
        }
    }

    let bytes = glib::Bytes::from_owned(buf);
    let texture = gdk::MemoryTexture::new(
        px as i32,
        px as i32,
        gdk::MemoryFormat::R8g8b8a8,
        &bytes,
        px * 4,
    );

    let picture = gtk::Picture::builder()
        .paintable(&texture)
        .can_shrink(false)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();

    let frame = gtk::Box::builder()
        .css_classes(["orbit-qr-frame"])
        .halign(gtk::Align::Center)
        .build();
    frame.append(&picture);
    Ok(frame)
}
