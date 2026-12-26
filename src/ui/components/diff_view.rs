//! Diferencias línea a línea, con bloques que se pueden aceptar.

use eframe::egui::{Checkbox, Color32, FontId, Frame, Label, Margin, RichText, Ui};

use crate::core::diff::Block;
use crate::ui::context::ViewContext;

const CONTEXT_LINES: usize = 3;
/// Translúcidos, para que valgan sobre los dos temas.
const ADDED: (u8, u8, u8) = (46, 190, 110);
const REMOVED: (u8, u8, u8) = (240, 80, 95);

pub fn show(ui: &mut Ui, context: &ViewContext<'_>, blocks: &mut [Block], selectable: bool) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let last = blocks.len().saturating_sub(1);
    for (index, block) in blocks.iter_mut().enumerate() {
        ui.push_id(index, |ui| match block {
            Block::Same(lines) => showSame(ui, context, lines, index == 0, index == last),
            Block::Change { removed, added, accepted } => {
                if selectable {
                    ui.add_space(6.0);
                    ui.add(Checkbox::new(accepted, context.texts.acceptChange));
                    ui.add_space(3.0);
                }
                for line in removed.iter() {
                    showLine(ui, "-", line, context.palette.text, tint(REMOVED));
                }
                for line in added.iter() {
                    showLine(ui, "+", line, context.palette.text, tint(ADDED));
                }
                ui.add_space(4.0);
            }
        });
    }
}

fn tint((red, green, blue): (u8, u8, u8)) -> Color32 {
    Color32::from_rgba_unmultiplied(red, green, blue, 60)
}

/// Líneas sin cambios: solo las cercanas a un cambio.
fn showSame(ui: &mut Ui, context: &ViewContext<'_>, lines: &[String], isFirst: bool, isLast: bool) {
    let color = context.palette.textMuted;
    let head = if isFirst { 0 } else { CONTEXT_LINES };
    let tail = if isLast { 0 } else { CONTEXT_LINES };
    let hidden = lines.len().saturating_sub(head + tail);
    if hidden < 2 {
        for line in lines {
            showLine(ui, " ", line, color, Color32::TRANSPARENT);
        }
        return;
    }
    for line in &lines[..head] {
        showLine(ui, " ", line, color, Color32::TRANSPARENT);
    }
    ui.label(RichText::new(format!("... {hidden} {}", context.texts.sameLines)).small().color(color));
    for line in &lines[lines.len() - tail..] {
        showLine(ui, " ", line, color, Color32::TRANSPARENT);
    }
}

fn showLine(ui: &mut Ui, sign: &str, line: &str, color: Color32, fill: Color32) {
    Frame::new().fill(fill).inner_margin(Margin::symmetric(8, 1)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let text = format!("{sign} {}", line.trim_end_matches(['\r', '\n']));
        ui.add(Label::new(RichText::new(text).font(FontId::monospace(13.5)).color(color)).wrap());
    });
}
