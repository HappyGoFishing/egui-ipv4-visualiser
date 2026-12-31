//! IPv4 visualiser: one `u32`, shown as binary and as dotted decimal.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::Ipv4Addr;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, Rect, Sense, Stroke, StrokeKind, vec2,
};

const BOX_W: f32 = 27.0;
const BOX_H: f32 = 44.0;
const OCTET_W: f32 = BOX_W * 8.0;
const GAP: f32 = 28.0;
const CANVAS_W: f32 = 4.0 * OCTET_W + 3.0 * GAP;
const CANVAS_H: f32 = 455.0;

const NET: Color32 = Color32::from_rgb(0x25, 0x63, 0xeb);
const HOST: Color32 = Color32::from_rgb(0xd9, 0x77, 0x06);

/// The colours that change between light and dark mode.
struct Palette {
    text: Color32,
    muted: Color32,
    error: Color32,
    line: Color32,
    /// Network and host colours for labels
    net_text: Color32,
    host_text: Color32,
    /// Fill of a bit that is off, in the network and host parts
    net_off: Color32,
    host_off: Color32,
}

const LIGHT: Palette = Palette {
    text: Color32::from_rgb(0x1d, 0x23, 0x30),
    muted: Color32::from_rgb(0x6b, 0x73, 0x85),
    error: Color32::from_rgb(0xc0, 0x39, 0x2b),
    line: Color32::from_rgb(0xd7, 0xd7, 0xd7),
    net_text: NET,
    host_text: HOST,
    net_off: Color32::from_rgb(0xe3, 0xec, 0xfd),
    host_off: Color32::from_rgb(0xfd, 0xf0, 0xdc),
};

const DARK: Palette = Palette {
    text: Color32::from_rgb(0xe6, 0xe9, 0xf0),
    muted: Color32::from_rgb(0x98, 0xa0, 0xb3),
    error: Color32::from_rgb(0xff, 0x7b, 0x6b),
    line: Color32::from_rgb(0x45, 0x45, 0x45),
    net_text: Color32::from_rgb(0x6e, 0xa0, 0xff),
    host_text: Color32::from_rgb(0xf5, 0xa5, 0x3a),
    net_off: Color32::from_rgb(0x17, 0x25, 0x45),
    host_off: Color32::from_rgb(0x3d, 0x29, 0x0e),
};

fn palette(ui: &egui::Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

fn mask(prefix: u32) -> u32 {
    // Shifting a u32 by 32 overflows, so /0 needs the checked version.
    u32::MAX.checked_shl(32 - prefix).unwrap_or(0)
}

/// Add `step` to one octet (0 is the leftmost), wrapping without carrying.
fn step_octet(value: u32, octet: usize, step: i8) -> u32 {
    let mut bytes = value.to_be_bytes();
    bytes[octet] = bytes[octet].wrapping_add_signed(step);
    u32::from_be_bytes(bytes)
}

fn group_thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

struct App {
    value: u32, // the only copy of the data
    prefix: u32,
    typed: String,
    invalid: bool,
    scroll: f32,
}

impl Default for App {
    fn default() -> Self {
        let start = Ipv4Addr::new(192, 168, 1, 10);
        Self {
            value: start.into(),
            prefix: 24,
            typed: start.to_string(),
            invalid: false,
            scroll: 0.0,
        }
    }
}

impl App {
    fn set(&mut self, value: u32) {
        self.value = value;
        self.typed = Ipv4Addr::from(value).to_string();
        self.invalid = false;
    }

    fn address_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 460.0).max(0.0) / 2.0);
            ui.label("Type an address:");
            let entry = ui.add(
                egui::TextEdit::singleline(&mut self.typed)
                    .font(FontId::monospace(24.0))
                    .desired_width(220.0),
            );
            if entry.changed() {
                match self.typed.trim().parse::<Ipv4Addr>() {
                    Ok(address) => {
                        self.value = address.into();
                        self.invalid = false;
                    }
                    Err(_) => self.invalid = true,
                }
            }
            if entry.lost_focus() {
                self.set(self.value);
            }
            if ui.button(" −1 ").clicked() {
                self.set(self.value.wrapping_sub(1));
            }
            if ui.button(" +1 ").clicked() {
                self.set(self.value.wrapping_add(1));
            }
        });
        let message = if self.invalid {
            "Need four numbers from 0 to 255, separated by dots"
        } else {
            " "
        };
        ui.vertical_centered(|ui| ui.colored_label(palette(ui).error, message));
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (area, _) = ui.allocate_exact_size(vec2(CANVAS_W, CANVAS_H), Sense::hover());
        let colour = palette(ui);
        let painter = ui.painter_at(area.expand(2.0));
        let at = |x: f32, y: f32| area.min + vec2(x, y);
        let text = |x: f32, y: f32, anchor: Align2, s: String, font: FontId, colour: Color32| {
            painter.text(at(x, y), anchor, s, font, colour);
        };
        let sans = FontId::proportional;
        let mono = FontId::monospace;
        let centre = Align2::CENTER_CENTER;
        let left = Align2::LEFT_CENTER;
        let mut new_value = None;

        for octet in 0..4 {
            let x0 = octet as f32 * (OCTET_W + GAP);
            let middle = x0 + OCTET_W / 2.0;
            let number = self.value.to_be_bytes()[octet];

            text(
                middle,
                16.0,
                centre,
                format!("octet {}", octet + 1),
                sans(13.0),
                colour.muted,
            );
            text(
                middle,
                62.0,
                centre,
                number.to_string(),
                mono(52.0),
                colour.text,
            );
            text(
                middle,
                104.0,
                centre,
                "↕  same 8 bits  ↕".into(),
                sans(12.0),
                colour.muted,
            );
            if octet < 3 {
                text(
                    x0 + OCTET_W + GAP / 2.0,
                    62.0,
                    centre,
                    ".".into(),
                    mono(52.0),
                    colour.text,
                );
            }

            let mut terms = Vec::new();
            for i in 0..8 {
                let position = octet as u32 * 8 + i; // 0 is the leftmost of all 32 bits
                let weight = 128u8 >> i;
                let on = number & weight != 0;
                let (on_fill, off_fill) = if position < self.prefix {
                    (NET, colour.net_off)
                } else {
                    (HOST, colour.host_off)
                };
                let x = x0 + i as f32 * BOX_W;
                if on {
                    terms.push(weight.to_string());
                }

                let weight_colour = if on { colour.text } else { colour.muted };
                text(
                    x + BOX_W / 2.0,
                    135.0,
                    centre,
                    weight.to_string(),
                    sans(11.0),
                    weight_colour,
                );

                let cell = Rect::from_min_size(at(x + 1.0, 146.0), vec2(BOX_W - 2.0, BOX_H));
                let response = ui
                    .interact(cell, ui.scope_id().with(position), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if response.clicked() {
                    new_value = Some(self.value ^ (1 << (31 - position)));
                }
                let fill = if on { on_fill } else { off_fill };
                let outline = Stroke::new(if response.hovered() { 3.0 } else { 1.0 }, on_fill);
                painter.rect(cell, 2.0, fill, outline, StrokeKind::Inside);
                let digit = if on { "1" } else { "0" };
                let digit_colour = if on { Color32::WHITE } else { colour.text };
                text(
                    x + BOX_W / 2.0,
                    168.0,
                    centre,
                    digit.into(),
                    mono(22.0),
                    digit_colour,
                );
            }

            // How the decimal number is built from the bits that are on
            let sum = if terms.is_empty() {
                "no bits on".into()
            } else {
                terms.join(" + ")
            };
            text(middle, 206.0, centre, sum, sans(11.0), colour.muted);
            text(
                middle,
                236.0,
                centre,
                format!("= {number}"),
                sans(20.0),
                colour.text,
            );

            // Scrolling over an octet counts it up or down
            let column = Rect::from_min_size(at(x0, 0.0), vec2(OCTET_W, 250.0));
            if ui.rect_contains_pointer(column) {
                self.scroll += ui.input(|input| {
                    input
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            egui::Event::MouseWheel { unit, delta, .. } => Some(match unit {
                                egui::MouseWheelUnit::Point => delta.y / 40.0,
                                _ => delta.y,
                            }),
                            _ => None,
                        })
                        .sum::<f32>()
                });
                let steps = self.scroll.trunc();
                if steps != 0.0 {
                    self.scroll -= steps;
                    new_value = Some(step_octet(self.value, octet, steps as i8));
                }
            }
        }

        painter.hline(
            area.x_range(),
            area.top() + 262.0,
            Stroke::new(1.0, colour.line),
        );

        let binary: Vec<String> = self
            .value
            .to_be_bytes()
            .iter()
            .map(|b| format!("{b:08b}"))
            .collect();
        let rows = [
            ("Dotted decimal", Ipv4Addr::from(self.value).to_string()),
            ("Binary", binary.join(".")),
            ("Hexadecimal", format!("0x{:08X}", self.value)),
            ("One plain number", group_thousands(self.value)),
        ];
        for (row, (label, shown)) in rows.into_iter().enumerate() {
            let y = 286.0 + row as f32 * 25.0;
            text(
                160.0,
                y,
                Align2::RIGHT_CENTER,
                label.into(),
                sans(14.0),
                colour.muted,
            );
            text(176.0, y, left, shown, mono(17.0), colour.text);
        }

        let prefix = self.prefix;
        let mask = mask(prefix);
        let network = self.value & mask;
        text(
            0.0,
            400.0,
            left,
            format!("■ network: first {prefix} bits"),
            sans(14.0),
            colour.net_text,
        );
        text(
            240.0,
            400.0,
            left,
            format!("■ host: last {} bits", 32 - prefix),
            sans(14.0),
            colour.host_text,
        );
        let mut line = format!(
            "mask {}     network {}/{prefix}",
            Ipv4Addr::from(mask),
            Ipv4Addr::from(network)
        );
        if prefix <= 30 {
            // /31 and /32 have no broadcast address
            line += &format!("     broadcast {}", Ipv4Addr::from(network | !mask));
        }
        text(0.0, 430.0, left, line, mono(14.0), colour.text);

        if let Some(value) = new_value {
            self.set(value);
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
            self.set(self.value.wrapping_add(1));
        }
        if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
            self.set(self.value.wrapping_sub(1));
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(8.0);
            self.address_bar(ui);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - CANVAS_W).max(0.0) / 2.0);
                self.canvas(ui);
            });
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 660.0).max(0.0) / 2.0);
                ui.label("Prefix length:");
                ui.spacing_mut().slider_width = 500.0;
                ui.add(egui::Slider::new(&mut self.prefix, 0..=32));
            });
        });

        // Theme toggle, pinned to the top right corner
        egui::Area::new(egui::Id::unique("theme toggle"))
            .anchor(Align2::RIGHT_TOP, vec2(-12.0, 12.0))
            .show(ui.ctx(), |ui| {
                let (label, other) = if ui.visuals().dark_mode {
                    ("Light mode", egui::Theme::Light)
                } else {
                    ("Dark mode", egui::Theme::Dark)
                };
                let button = egui::Button::new(label).wrap_mode(egui::TextWrapMode::Extend);
                if ui.add(button).clicked() {
                    ui.ctx().set_theme(other);
                }
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 580.0])
            .with_min_inner_size([980.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "IPv4 visualiser",
        options,
        Box::new(|context| {
            context.egui_ctx.set_theme(egui::Theme::Light);
            Ok(Box::<App>::default())
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks() {
        assert_eq!(mask(0), 0);
        assert_eq!(mask(20), 0xFFFF_F000);
        assert_eq!(mask(32), u32::MAX);
    }

    #[test]
    fn octet_wraps_without_carry() {
        assert_eq!(step_octet(0x0A00_00FF, 3, 1), 0x0A00_0000);
        assert_eq!(step_octet(0x0A00_0000, 0, -1), 0x0900_0000);
    }

    #[test]
    fn thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(2_886_741_503), "2,886,741,503");
    }
}
