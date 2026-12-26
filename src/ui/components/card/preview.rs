//! Icono y ventanita con las primeras líneas del archivo.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, pos2, vec2,
};

use crate::core::skill::{Kind, Skill};
use crate::ui::theme::{bold, regular};

pub(super) fn paintIcon(painter: &Painter, rect: Rect, name: &str, color: Color32) {
    painter.rect_filled(rect, CornerRadius::same((rect.width() * 0.25) as u8), color);
    let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('S').to_uppercase().to_string();
    let font = bold(rect.width() * 0.58);
    painter.text(rect.center(), Align2::CENTER_CENTER, initial, font, Color32::WHITE);
}

/// Ventanita clara con las primeras líneas del archivo.
pub(super) fn paintPreview(painter: &Painter, cover: Rect, skill: &Skill, color: Color32) {
    let ink = Color32::from_rgb(0x2B, 0x2B, 0x33);
    let window =
        Rect::from_min_max(cover.min + vec2(28.0, 26.0), pos2(cover.right() - 28.0, cover.bottom() - 22.0));
    painter.rect_filled(window, CornerRadius::same(6), Color32::from_rgb(0xFA, 0xFA, 0xFB));
    let bar = Rect::from_min_size(window.min, vec2(window.width(), 26.0));
    painter.rect_filled(
        bar,
        CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 },
        Color32::from_rgb(0xF5, 0xEC, 0xF3),
    );
    paintIcon(
        painter,
        Rect::from_center_size(pos2(bar.left() + 16.0, bar.center().y), vec2(14.0, 14.0)),
        &skill.name,
        color,
    );
    let title = match skill.kind {
        Kind::Skill => "SKILL.md".to_owned(),
        Kind::Command => skill.file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
    };
    painter.text(pos2(bar.left() + 30.0, bar.center().y), Align2::LEFT_CENTER, title, regular(12.0), ink);
    paintWindowControls(painter, bar, ink);

    let body = Rect::from_min_max(pos2(window.left(), bar.bottom()), window.max).shrink2(vec2(12.0, 8.0));
    let galley = painter.layout_job(previewJob(&skill.preview, ink));
    painter.with_clip_rect(body.intersect(painter.clip_rect())).galley(body.min, galley, ink);
}

fn paintWindowControls(painter: &Painter, bar: Rect, ink: Color32) {
    let stroke = Stroke::new(1.0, ink);
    let center = |index: f32| -> Pos2 { pos2(bar.right() - 16.0 - 26.0 * index, bar.center().y) };
    let closing = center(0.0);
    painter.line_segment([closing + vec2(-3.5, -3.5), closing + vec2(3.5, 3.5)], stroke);
    painter.line_segment([closing + vec2(-3.5, 3.5), closing + vec2(3.5, -3.5)], stroke);
    let square = Rect::from_center_size(center(1.0), vec2(7.0, 7.0));
    painter.rect_stroke(square, CornerRadius::ZERO, stroke, StrokeKind::Middle);
    let minimize = center(2.0);
    painter.line_segment([minimize - vec2(3.5, 0.0), minimize + vec2(3.5, 0.0)], stroke);
}

fn previewJob(lines: &[String], ink: Color32) -> LayoutJob {
    let muted = Color32::from_rgb(0x8B, 0x8B, 0x97);
    let keyColor = Color32::from_rgb(0x2A, 0x5D, 0xBD);
    let headingColor = Color32::from_rgb(0x5B, 0x2C, 0xB0);
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let mut add = |text: &str, color: Color32| {
        let format = TextFormat {
            font_id: FontId::monospace(12.5),
            color,
            line_height: Some(17.0),
            ..TextFormat::default()
        };
        job.append(text, 0.0, format);
    };
    let mut inHeader = false;
    for (index, line) in lines.iter().enumerate() {
        if line.trim_end() == "---" && (index == 0 || inHeader) {
            inHeader = index == 0;
            add(line, muted);
        } else if inHeader && let Some(colon) = line.find(':').filter(|_| !line.starts_with([' ', '-', '#']))
        {
            add(&line[..=colon], keyColor);
            add(&line[colon + 1..], ink);
        } else if line.starts_with('#') {
            add(line, headingColor);
        } else {
            add(line, ink);
        }
        add("\n", ink);
    }
    job
}
