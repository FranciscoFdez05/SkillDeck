//! Icono y ventanita con las primeras líneas del archivo.

use eframe::egui::epaint::Shadow;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::skill::{Kind, Skill};
use crate::ui::components::controls::clippedText;
use crate::ui::theme::{bold, regular};

/// Franja de color por encima y por debajo de la ventana.
pub(super) const COVER_MARGIN: f32 = 36.0;

pub(super) fn paintIcon(painter: &Painter, rect: Rect, name: &str, color: Color32) {
    painter.rect_filled(rect, CornerRadius::same((rect.width() * 0.25) as u8), color);
    let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('S').to_uppercase().to_string();
    let font = bold(rect.width() * 0.58);
    painter.text(rect.center(), Align2::CENTER_CENTER, initial, font, Color32::WHITE);
}

/// Ventana centrada en la portada, con el texto del archivo y una barra de estado.
pub(super) fn paintPreview(painter: &Painter, cover: Rect, skill: &Skill, color: Color32, scale: f32) {
    let ink = Color32::from_rgb(0x2B, 0x2B, 0x33);
    let edge = Color32::from_rgb(0xD5, 0xD5, 0xDA);
    let window = cover.shrink2(vec2(30.0, COVER_MARGIN) * scale);
    let shadow = Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(60) };
    painter.add(shadow.as_shape(window, CornerRadius::same(6)));
    painter.rect_filled(window, CornerRadius::same(6), Color32::from_rgb(0xF0, 0xF0, 0xF1));

    let bar = Rect::from_min_size(window.min, vec2(window.width(), 28.0 * scale));
    let barCorners = CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 };
    painter.rect_filled(bar, barCorners, Color32::from_rgb(0xF9, 0xF0, 0xF3));
    let iconCenter = pos2(bar.left() + 17.0 * scale, bar.center().y);
    paintIcon(painter, Rect::from_center_size(iconCenter, Vec2::splat(15.0 * scale)), &skill.name, color);
    let title = match skill.kind {
        Kind::Skill => "SKILL.md".to_owned(),
        Kind::Command => skill.file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
    };
    let titleAt = pos2(bar.left() + 31.0 * scale, bar.center().y);
    painter.text(titleAt, Align2::LEFT_CENTER, title, regular(13.0 * scale), ink);
    paintWindowControls(painter, bar, ink, scale);

    let status = Rect::from_min_max(pos2(window.left(), window.bottom() - 22.0 * scale), window.max);
    painter.hline(status.x_range(), status.top(), Stroke::new(1.0, edge));
    let command =
        clippedText(painter, &skill.command, regular(12.0 * scale), ink, status.width() - 20.0 * scale, 1);
    painter.galley(
        pos2(status.left() + 10.0 * scale, status.center().y - command.size().y / 2.0),
        command,
        ink,
    );

    let field = Rect::from_min_max(bar.left_bottom(), status.right_top()).shrink(8.0 * scale);
    painter.rect(field, CornerRadius::same(2), Color32::WHITE, Stroke::new(1.0, edge), StrokeKind::Inside);
    let body = field.shrink2(vec2(10.0, 6.0) * scale);
    let galley = painter.layout_job(previewJob(painter, &skill.preview, ink, body.size(), scale));
    painter.with_clip_rect(body.intersect(painter.clip_rect())).galley(body.min, galley, ink);
}

fn paintWindowControls(painter: &Painter, bar: Rect, ink: Color32, scale: f32) {
    let stroke = Stroke::new(1.0, ink);
    let arm = 3.8 * scale;
    let center = |index: f32| -> Pos2 { pos2(bar.right() - (17.0 + 30.0 * index) * scale, bar.center().y) };
    let closing = center(0.0);
    painter.line_segment([closing + vec2(-arm, -arm), closing + vec2(arm, arm)], stroke);
    painter.line_segment([closing + vec2(-arm, arm), closing + vec2(arm, -arm)], stroke);
    let square = Rect::from_center_size(center(1.0), Vec2::splat(arm * 2.0));
    painter.rect_stroke(square, CornerRadius::ZERO, stroke, StrokeKind::Middle);
    let minimize = center(2.0);
    painter.line_segment([minimize - vec2(arm, 0.0), minimize + vec2(arm, 0.0)], stroke);
}

/// Los metadatos ocupan una línea cada uno; el resto del texto se ajusta al ancho.
/// Solo entran líneas completas, así nada queda cortado por la mitad.
fn previewJob(painter: &Painter, lines: &[String], ink: Color32, size: Vec2, scale: f32) -> LayoutJob {
    let muted = Color32::from_rgb(0x8B, 0x8B, 0x97);
    let keyColor = Color32::from_rgb(0x2A, 0x5D, 0xBD);
    let headingColor = Color32::from_rgb(0x5B, 0x2C, 0xB0);
    let font = FontId::monospace(13.0 * scale);
    let lineHeight = 18.0 * scale;
    let letterWidth = painter.layout_no_wrap("0".repeat(20), font.clone(), ink).size().x / 20.0;
    let columns = (size.x / letterWidth) as usize;
    let mut job = LayoutJob::default();
    job.wrap.max_width = size.x;
    job.wrap.max_rows = ((size.y / lineHeight) as usize).max(1);
    let mut add = |text: &str, color: Color32| {
        let format = TextFormat {
            font_id: font.clone(),
            color,
            line_height: Some(lineHeight),
            ..TextFormat::default()
        };
        job.append(text, 0.0, format);
    };
    let mut inHeader = false;
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            add("\n", ink);
        }
        if line.trim_end() == "---" && (index == 0 || inHeader) {
            inHeader = index == 0;
            add(line, muted);
        } else if inHeader {
            let line = shorten(line, columns);
            match line.find(':').filter(|_| !line.starts_with([' ', '-', '#'])) {
                Some(colon) => {
                    add(&line[..=colon], keyColor);
                    add(&line[colon + 1..], ink);
                }
                None => add(&line, ink),
            }
        } else if line.starts_with('#') {
            add(line, headingColor);
        } else {
            add(line, ink);
        }
    }
    job
}

fn shorten(line: &str, columns: usize) -> String {
    if line.chars().count() <= columns {
        return line.to_owned();
    }
    let mut short: String = line.chars().take(columns.saturating_sub(1)).collect();
    short.truncate(short.trim_end().len());
    short.push('…');
    short
}
