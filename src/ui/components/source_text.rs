//! Texto del archivo, con los metadatos y los títulos en color.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId};

use crate::ui::theme::Palette;

pub fn job(lines: &[String], palette: &Palette, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut add = |text: &str, color: Color32| {
        job.append(
            text,
            0.0,
            TextFormat { font_id: FontId::monospace(13.0), color, ..TextFormat::default() },
        );
    };
    let mut inHeader = false;
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            add("\n", palette.text);
        }
        if line.trim_end() == "---" && (index == 0 || inHeader) {
            inHeader = index == 0;
            add(line, palette.textMuted);
        } else if inHeader && let Some(colon) = line.find(':').filter(|_| !line.starts_with([' ', '-', '#']))
        {
            add(&line[..=colon], palette.accent);
            add(&line[colon + 1..], palette.text);
        } else if !inHeader && line.starts_with('#') {
            add(line, palette.good);
        } else {
            add(line, palette.text);
        }
    }
    job
}
