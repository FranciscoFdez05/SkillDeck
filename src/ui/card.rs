//! Tarjeta de la galería: vista previa arriba, datos y acciones abajo.

use std::path::PathBuf;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Popup, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, Role, pos2, vec2,
};

use super::texts::{Texts, formatDate};
use super::theme::{Palette, bold, coverColor, regular};
use super::widgets::{BUTTON_HEIGHT, ButtonStyle, buttonAt, buttonWidth, clippedText};
use crate::core::config::Language;
use crate::core::files::displayPath;
use crate::core::precedence::Conflict;
use crate::core::skill::{Kind, Origin, Skill};

const PADDING: f32 = 24.0;
const DETAILS_HEIGHT: f32 = 222.0;
const RADIUS: u8 = 18;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CardAction {
    Select,
    Edit,
    OpenFolder,
    CopyCommand,
    Duplicate,
    Rename,
    Copy,
    Move,
    Toggle,
    Delete,
    ShowConflicts,
}

pub struct CardContext<'a> {
    pub palette: &'a Palette,
    pub texts: &'a Texts,
    pub language: Language,
    pub home: Option<&'a PathBuf>,
}

pub fn cardHeight(width: f32) -> f32 {
    coverHeight(width) + DETAILS_HEIGHT
}

fn coverHeight(width: f32) -> f32 {
    (width * 0.46).clamp(190.0, 330.0)
}

pub fn originLabel(texts: &Texts, origin: &Origin) -> String {
    match origin {
        Origin::Personal => texts.personal.to_owned(),
        Origin::Project(root) => root.file_name().unwrap_or(root.as_os_str()).to_string_lossy().into_owned(),
        Origin::Synced => texts.synced.to_owned(),
        Origin::Plugin(name) => name.clone(),
    }
}

pub fn show(
    ui: &mut Ui,
    rect: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    selected: bool,
    context: &CardContext<'_>,
) -> Option<CardAction> {
    // Un hijo suelto no mueve el cursor de la cuadrícula, que ya reservó el hueco.
    let mut child = ui.new_child(UiBuilder::new().id_salt(&skill.file).max_rect(rect));
    draw(&mut child, rect, skill, conflicts, selected, context)
}

fn draw(
    ui: &mut Ui,
    rect: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    selected: bool,
    context: &CardContext<'_>,
) -> Option<CardAction> {
    let CardContext { palette, texts, language, home } = *context;
    let mut action = None;
    let response = ui.interact(rect, ui.scope_id().with("card"), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, &skill.command));
    if response.clicked() {
        action = Some(CardAction::Select);
    }
    if response.double_clicked() {
        action = Some(CardAction::Edit);
    }

    let mut painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), palette.card);
    if !skill.enabled {
        painter.set_opacity(0.55);
    }
    let cover = Rect::from_min_size(rect.min, vec2(rect.width(), coverHeight(rect.width())));
    let color = coverColor(&skill.key);
    painter.rect_filled(cover, CornerRadius { nw: RADIUS, ne: RADIUS, sw: 0, se: 0 }, color);
    paintPreview(&painter, cover, skill, color);

    let left = rect.left() + PADDING;
    let right = rect.right() - PADDING;
    let mut y = cover.bottom() + 20.0;

    // Icono, nombre y etiqueta con origen y fecha.
    let icon = Rect::from_min_size(pos2(left, y), vec2(36.0, 36.0));
    paintIcon(&painter, icon, &skill.name, color);
    let mut tag = originLabel(texts, &skill.origin);
    if let Some(modified) = skill.modified {
        tag = format!("{tag} · {}", formatDate(language, modified));
    }
    let tagGalley = clippedText(&painter, &tag, bold(13.0), palette.text, rect.width() * 0.45, 1);
    let tagRect = Rect::from_min_max(
        pos2(right - tagGalley.size().x - 22.0, icon.center().y - 14.0),
        pos2(right, icon.center().y + 14.0),
    );
    painter.rect_filled(tagRect, CornerRadius::same(14), palette.tag);
    painter.galley(tagRect.center() - tagGalley.size() / 2.0, tagGalley, palette.text);
    let titleLeft = icon.right() + 14.0;
    let title =
        clippedText(&painter, &skill.name, bold(22.0), palette.text, tagRect.left() - 12.0 - titleLeft, 1);
    painter.galley(pos2(titleLeft, icon.center().y - title.size().y / 2.0), title, palette.text);
    y = icon.bottom() + 12.0;

    let description = if skill.description.is_empty() { texts.noDescription } else { &skill.description };
    let galley = clippedText(&painter, description, regular(15.5), palette.text, right - left, 2);
    painter.galley(pos2(left, y), galley, palette.text);
    y += 48.0;

    let line = format!("{} · {}", skill.command, displayPath(skill.target(), home));
    let galley = clippedText(&painter, &line, regular(13.5), palette.textMuted, right - left, 1);
    painter.galley(pos2(left, y), galley, palette.textMuted);

    // Botones.
    let buttonsTop = rect.bottom() - 20.0 - BUTTON_HEIGHT;
    let editLabel = if skill.isReadOnly() { texts.view } else { texts.edit };
    let editRect =
        Rect::from_min_size(pos2(left, buttonsTop), vec2(buttonWidth(ui, editLabel), BUTTON_HEIGHT));
    if buttonAt(ui, palette, editRect, editLabel, ButtonStyle::Primary).clicked() {
        action = Some(CardAction::Edit);
    }
    let folderRect = Rect::from_min_size(
        pos2(editRect.right() + 10.0, buttonsTop),
        vec2(buttonWidth(ui, texts.openFolder), BUTTON_HEIGHT),
    );
    if buttonAt(ui, palette, folderRect, texts.openFolder, ButtonStyle::Outline).clicked() {
        action = Some(CardAction::OpenFolder);
    }
    let menuRect = Rect::from_min_max(
        pos2(right - BUTTON_HEIGHT, buttonsTop),
        pos2(right, buttonsTop + BUTTON_HEIGHT),
    );
    action = menu(ui, menuRect, skill, context).or(action);
    action = badges(ui, cover, skill, conflicts, context).or(action);

    // El borde va al final para quedar por encima de la portada.
    let active = selected || response.has_focus() || ui.rect_contains_pointer(rect);
    let border = if active {
        Stroke::new(3.0, palette.cardBorderActive)
    } else {
        Stroke::new(1.0, palette.cardBorder)
    };
    ui.painter().rect_stroke(rect, CornerRadius::same(RADIUS), border, StrokeKind::Inside);
    action
}

fn menu(ui: &mut Ui, rect: Rect, skill: &Skill, context: &CardContext<'_>) -> Option<CardAction> {
    let CardContext { palette, texts, .. } = *context;
    let response = ui.interact(rect, ui.scope_id().with("menu"), Sense::click()).on_hover_text(texts.moreActions);
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("{}: {}", texts.moreActions, skill.command))
    });
    let fill = if response.hovered() { palette.tag } else { Color32::TRANSPARENT };
    let edge = if response.has_focus() { palette.cardBorderActive } else { palette.outline };
    ui.painter().rect(rect, CornerRadius::same(9), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    for offset in [-6.0, 0.0, 6.0] {
        ui.painter().circle_filled(rect.center() + vec2(offset, 0.0), 1.8, palette.text);
    }

    let mut action = None;
    Popup::menu(&response).show(|ui| {
        ui.set_min_width(180.0);
        let mut item = |ui: &mut Ui, enabled: bool, label: &str, value: CardAction| {
            if ui.add_enabled(enabled, eframe::egui::Button::new(label)).clicked() {
                action = Some(value);
                ui.close();
            }
        };
        let writable = !skill.isReadOnly();
        let owned = writable && !skill.linked;
        item(ui, true, texts.copyCommand, CardAction::CopyCommand);
        item(ui, true, texts.copyTo, CardAction::Copy);
        item(ui, owned, texts.moveTo, CardAction::Move);
        item(ui, writable, texts.duplicate, CardAction::Duplicate);
        item(ui, owned, texts.rename, CardAction::Rename);
        let toggle = if skill.enabled { texts.disable } else { texts.enable };
        item(ui, writable, toggle, CardAction::Toggle);
        ui.separator();
        item(ui, owned, texts.delete, CardAction::Delete);
    });
    action
}

/// Avisos sobre la portada.
fn badges(
    ui: &mut Ui,
    cover: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    context: &CardContext<'_>,
) -> Option<CardAction> {
    let texts = context.texts;
    let mut items: Vec<(&str, Option<&str>)> = Vec::new();
    if !skill.enabled {
        items.push((texts.disabled, None));
    }
    if !conflicts.is_empty() {
        items.push((texts.repeatedName, None));
    }
    if skill.invalidFrontmatter {
        items.push((texts.invalidFrontmatter, Some(texts.invalidFrontmatterHelp)));
    }
    if skill.linked {
        items.push((texts.linked, Some(texts.linkedHelp)));
    }
    let mut action = None;
    let mut x = cover.left() + 14.0;
    for (label, help) in items {
        let galley = ui.painter().layout_no_wrap(label.to_owned(), bold(13.0), Color32::WHITE);
        let rect = Rect::from_min_size(pos2(x, cover.bottom() - 38.0), vec2(galley.size().x + 20.0, 26.0));
        x = rect.right() + 8.0;
        let clickable = label == texts.repeatedName;
        let sense = if clickable { Sense::click() } else { Sense::hover() };
        let mut response = ui.interact(rect, ui.scope_id().with(label), sense);
        let edge = if clickable && (response.hovered() || response.has_focus()) {
            Color32::WHITE
        } else {
            Color32::from_white_alpha(70)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(13),
            Color32::from_rgb(0x2A, 0x14, 0x32),
            Stroke::new(1.0, edge),
            StrokeKind::Inside,
        );
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
        if let Some(help) = help {
            response = response.on_hover_text(help);
        }
        if clickable {
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            if response.clicked() {
                action = Some(CardAction::ShowConflicts);
            }
        }
    }
    action
}

pub fn paintIcon(painter: &Painter, rect: Rect, name: &str, color: Color32) {
    painter.rect_filled(rect, CornerRadius::same((rect.width() * 0.25) as u8), color);
    let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('S').to_uppercase().to_string();
    let font = bold(rect.width() * 0.58);
    painter.text(rect.center(), Align2::CENTER_CENTER, initial, font, Color32::WHITE);
}

/// Ventanita clara con las primeras líneas del archivo.
fn paintPreview(painter: &Painter, cover: Rect, skill: &Skill, color: Color32) {
    let ink = Color32::from_rgb(0x2B, 0x2B, 0x33);
    let window = Rect::from_min_max(cover.min + vec2(28.0, 26.0), pos2(cover.right() - 28.0, cover.bottom() - 22.0));
    painter.rect_filled(window, CornerRadius::same(6), Color32::from_rgb(0xFA, 0xFA, 0xFB));
    let bar = Rect::from_min_size(window.min, vec2(window.width(), 26.0));
    painter.rect_filled(bar, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgb(0xF5, 0xEC, 0xF3));
    paintIcon(painter, Rect::from_center_size(pos2(bar.left() + 16.0, bar.center().y), vec2(14.0, 14.0)), &skill.name, color);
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
        let format = TextFormat { font_id: FontId::monospace(12.5), color, line_height: Some(17.0), ..TextFormat::default() };
        job.append(text, 0.0, format);
    };
    let mut inHeader = false;
    for (index, line) in lines.iter().enumerate() {
        if line.trim_end() == "---" && (index == 0 || inHeader) {
            inHeader = index == 0;
            add(line, muted);
        } else if inHeader && let Some(colon) = line.find(':').filter(|_| !line.starts_with([' ', '-', '#'])) {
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
