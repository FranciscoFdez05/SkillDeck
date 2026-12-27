//! Ficha de la skill elegida: resumen, propiedades y contenido.

use eframe::egui::{
    Align, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin, Rect, Response, RichText, Role,
    ScrollArea, Sense, Separator, Stroke, Ui, WidgetInfo, pos2, vec2,
};

use super::{GalleryAction, GalleryView, SkillAction};
use crate::core::claude::usage::UsageData;
use crate::core::skill::{Group, Kind};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{clippedText, strongFont};
use crate::ui::components::source_text;
use crate::ui::context::ViewContext;
use crate::ui::i18n::{formatDate, formatDateTime, originLabel, tokensText, usageLabel};
use crate::ui::theme::{TEXT_SIZE, bold, regular};

const ROW_HEIGHT: f32 = 25.0;
const NAME_WIDTH: f32 = 120.0;
const PADDING: i8 = 16;

struct Property {
    name: &'static str,
    value: String,
    color: Option<Color32>,
    help: Option<&'static str>,
    /// Con acción, el valor se dibuja como un enlace.
    action: Option<SkillAction>,
}

impl Property {
    fn new(name: &'static str, value: impl Into<String>) -> Self {
        Self { name, value: value.into(), color: None, help: None, action: None }
    }
}

impl GalleryView<'_> {
    pub(super) fn details(&self, ui: &mut Ui, index: usize) -> Option<GalleryAction> {
        let ViewContext { palette, texts, .. } = self.context;
        let mut action = None;
        let height = ui.available_height();
        let pane = Frame::new()
            .fill(palette.field)
            .stroke(Stroke::new(1.0, palette.line))
            .corner_radius(CornerRadius::same(6));
        pane.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let inner = Frame::new().inner_margin(Margin::symmetric(PADDING, 12));
            let area = ScrollArea::vertical().id_salt(("properties", index)).auto_shrink([false, true]);
            area.max_height(height * 0.6).show(ui, |ui| {
                inner.show(ui, |ui| {
                    self.summary(ui, index);
                    ui.add_space(10.0);
                    for (position, property) in self.properties(index).iter().enumerate() {
                        if self.propertyRow(ui, position, property).clicked() {
                            action = property.action.map(|chosen| GalleryAction::Skill(index, chosen));
                        }
                    }
                });
            });
            ui.add(Separator::default().spacing(1.0));
            inner.show(ui, |ui| {
                ui.label(RichText::new(texts.content).font(strongFont()));
                ui.add_space(8.0);
                if !self.skills[index].hasFile() {
                    ui.add(Label::new(RichText::new(texts.builtinContent).color(palette.textMuted)).wrap());
                    ui.add_space(ui.available_height());
                    return;
                }
                let area = ScrollArea::vertical().id_salt(("content", index)).auto_shrink([false, false]);
                area.show(ui, |ui| {
                    let width = ui.available_width() - 10.0;
                    ui.label(source_text::job(&self.skills[index].lines, palette, width));
                });
            });
        });
        action
    }

    /// Nombre, estado, comando y descripción.
    fn summary(&self, ui: &mut Ui, index: usize) {
        let ViewContext { palette, texts, .. } = self.context;
        let skill = &self.skills[index];
        let (state, stateColor) =
            if skill.enabled { (texts.enabled, palette.good) } else { (texts.disabled, palette.textMuted) };
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new(state).color(stateColor));
                let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, stateColor);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(RichText::new(&skill.name).font(bold(18.0))).truncate());
                });
            });
        });
        ui.label(RichText::new(&skill.command).font(FontId::monospace(12.5)).color(palette.textMuted));
        ui.add_space(10.0);
        if skill.description.is_empty() {
            ui.label(RichText::new(texts.noDescription).color(palette.textMuted));
        } else {
            ui.add(Label::new(&skill.description).wrap());
        }
    }

    fn properties(&self, index: usize) -> Vec<Property> {
        let ViewContext { palette, texts, language, home } = self.context;
        let skill = &self.skills[index];
        let mut list = Vec::new();
        if !self.conflicts[index].is_empty() {
            let warning = Property::new(texts.severityWarning, texts.repeatedName);
            list.push(Property { action: Some(SkillAction::ShowConflicts), ..warning });
        }
        if skill.invalidFrontmatter {
            let warning = Property::new(texts.severityWarning, texts.invalidFrontmatter);
            let help = Some(texts.invalidFrontmatterHelp);
            list.push(Property { color: Some(palette.danger), help, ..warning });
        }
        let tags = &self.marks[index].tags;
        if !tags.is_empty() {
            let tags = tags.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            list.push(Property::new(texts.tags, tags));
        }
        let kind = match skill.kind {
            Kind::Skill => "Skill",
            Kind::Command => texts.command,
            Kind::Agent => texts.agent,
        };
        let group = match skill.group() {
            Group::Own => texts.ownSkills,
            Group::Claude => texts.claudeSkills,
            Group::Plugin => texts.plugins,
        };
        list.push(Property::new(texts.group, group));
        list.push(Property::new(texts.origin, originLabel(texts, &skill.origin)));
        if skill.hasFile() {
            list.push(Property::new(texts.kind, kind));
            list.push(Property::new(texts.path, displayPath(skill.target(), home)));
        }
        if !skill.aliases.is_empty() {
            let names: Vec<String> = skill.aliases.iter().map(|alias| format!("/{alias}")).collect();
            list.push(Property::new(texts.aliases, names.join(", ")));
        }
        if !skill.arguments.is_empty() {
            list.push(Property::new(texts.arguments, skill.arguments.as_str()));
        }
        if let Some(modified) = skill.modified {
            list.push(Property::new(texts.modified, formatDateTime(language, modified)));
        }
        if !skill.isReadOnly() {
            let latest = self.latestVersions[index].get_or_init(|| self.workspace.latestVersion(skill));
            let value = latest.as_ref().and_then(|version| {
                Some(format!("v{} · {}", version.number()?, formatDate(language, version.info.time()?)))
            });
            let versions =
                Property::new(texts.versions, value.unwrap_or_else(|| texts.saveFirstVersion.into()));
            list.push(Property { action: Some(SkillAction::ShowVersions), ..versions });
        }
        list.push(Property::new(texts.readOnly, if skill.isReadOnly() { texts.yes } else { texts.no }));
        if skill.linked {
            list.push(Property { help: Some(texts.linkedHelp), ..Property::new(texts.linked, texts.yes) });
        }
        let usage = match self.usage {
            None => texts.usageLoading.to_owned(),
            Some(UsageData::Unknown) => texts.noUsageData.to_owned(),
            Some(UsageData::Known(usage)) => {
                let own = &self.uses[index];
                usageLabel(language, own.len(), own.first().map(|&position| usage.uses[position].time()))
            }
        };
        list.push(Property::new(texts.usage, usage));
        if let Some(cost) = self.costs[index] {
            let total = Property::new(texts.totalTokens, tokensText(language, cost.tokens.total()));
            // Lleva al desglose.
            let action = Some(SkillAction::ShowUsage);
            list.push(Property { action, help: Some(texts.tokensHelp), ..total });
            list.push(Property::new(texts.averageTokens, tokensText(language, cost.average())));
        } else if !self.uses[index].is_empty() {
            list.push(Property::new(texts.totalTokens, texts.noTokenData));
        }
        list
    }

    fn propertyRow(&self, ui: &mut Ui, position: usize, property: &Property) -> Response {
        let palette = self.context.palette;
        let width = ui.available_width();
        let color = match property.action {
            Some(_) => palette.accent,
            None => property.color.unwrap_or(palette.text),
        };
        let font = regular(TEXT_SIZE);
        let value = ui.painter().layout(property.value.clone(), font.clone(), color, width - NAME_WIDTH);
        let height = ROW_HEIGHT.max(value.size().y + 8.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let at = pos2(rect.left() + NAME_WIDTH, rect.top() + 4.0);
        let cell = Rect::from_min_size(at, value.size());
        let sense = if property.action.is_some() { Sense::click() } else { Sense::hover() };
        let mut response = ui.interact(cell, ui.scope_id().with(("property", position)), sense);
        response.widget_info(|| match property.action {
            Some(_) => WidgetInfo::labeled(Role::Button, true, &property.value),
            None => WidgetInfo::labeled(Role::Label, true, format!("{}: {}", property.name, property.value)),
        });
        if property.action.is_some() && (response.hovered() || response.has_focus()) {
            ui.painter().hline(cell.x_range(), cell.bottom() - 1.0, Stroke::new(1.0, color));
        }
        let name = clippedText(ui.painter(), property.name, font, palette.textMuted, NAME_WIDTH - 12.0);
        ui.painter().galley(pos2(rect.left(), at.y), name, palette.textMuted);
        ui.painter().galley(at, value, color);
        if let Some(help) = property.help {
            response = response.on_hover_text(help);
        }
        response
    }
}
