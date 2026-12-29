//! Ventana principal: menús, barra de herramientas, lista y propiedades.

use std::cell::OnceCell;
use std::path::PathBuf;

use eframe::egui::{CentralPanel, CornerRadius, Frame, Key, Margin, Modifiers, Panel, Stroke, Ui};

use crate::core::claude::usage::{Cost, UsageData};
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::storage::backup::Version;
use crate::core::storage::config::SortOrder;
use crate::core::storage::marks::Mark;
use crate::core::workspace::Workspace;
use crate::ui::context::ViewContext;

mod details;
mod filters;
mod menus;
mod table;
mod toolbar;

pub use filters::Filters;

/// Con menos ancho, las propiedades van debajo de la lista.
const SIDE_BY_SIDE_FROM: f32 = 820.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillAction {
    Select,
    Edit,
    /// Sustituir el contenido por otro pegado o de un archivo.
    Replace,
    ShowVersions,
    OpenFolder,
    CopyCommand,
    Duplicate,
    Rename,
    Copy,
    Move,
    Toggle,
    Export,
    ShowUsage,
    Favorite,
    Tags,
    Delete,
    ShowConflicts,
}

pub enum GalleryAction {
    AddSkill,
    Import,
    Refresh,
    Cleanup,
    /// Probar qué skill elegiría Claude.
    Trial,
    /// Lo que Claude sabe de cada proyecto.
    Notes,
    /// Pantalla para cambiar instrucciones, memoria, plugins y ajustes.
    Claude,
    OpenBackups,
    BackupAll,
    RestoreBackup,
    Settings,
    Licenses,
    CheckUpdates,
    About,
    Quit,
    SortChanged,
    Skill(usize, SkillAction),
}

pub struct GalleryView<'a> {
    pub context: ViewContext<'a>,
    pub skills: &'a [Skill],
    pub conflicts: &'a [Vec<Conflict>],
    pub marks: &'a [Mark],
    /// `None` mientras se leen los registros.
    pub usage: Option<&'a UsageData>,
    pub uses: &'a [Vec<usize>],
    pub costs: &'a [Option<Cost>],
    pub workspace: &'a Workspace,
    /// Última versión guardada de cada skill. Se lee del disco al mostrar su ficha.
    pub latestVersions: &'a [OnceCell<Option<Version>>],
    pub selected: Option<&'a PathBuf>,
    /// Lleva la lista hasta la skill elegida.
    pub reveal: bool,
}

impl GalleryView<'_> {
    pub fn show(&self, ui: &mut Ui, filters: &mut Filters, order: &mut SortOrder) -> Option<GalleryAction> {
        let palette = self.context.palette;
        let visible = filters.apply(self.skills, self.conflicts, self.uses, self.costs, self.marks, *order);
        // Siempre hay una elegida, para que las propiedades no queden vacías.
        let current = visible
            .iter()
            .copied()
            .find(|&index| self.selected == Some(&self.skills[index].file))
            .or(visible.first().copied());

        let bar = |margin: Margin| Frame::new().fill(palette.bar).inner_margin(margin);
        let mut action = Panel::top("menus")
            .frame(bar(Margin::symmetric(10, 1)))
            .show_separator_line(false)
            .show(ui, |ui| self.menuBar(ui, current))
            .inner;
        let toolAction = Panel::top("tools")
            .frame(bar(Margin { left: 4, right: 4, top: 2, bottom: 6 }))
            .show(ui, |ui| self.toolbar(ui, current))
            .inner;
        action = toolAction.or(action);

        let area = ui.available_size();
        let sideBySide = area.x >= SIDE_BY_SIDE_FROM;
        let (panel, size, limits) = if sideBySide {
            (Panel::left("list"), area.x * 0.46, 340.0..=(area.x - 360.0))
        } else {
            (Panel::top("listAbove"), area.y * 0.45, 100.0..=(area.y - 100.0).max(100.0))
        };
        let outer = Frame::new().fill(palette.background);
        let listMargin = if sideBySide {
            Margin { left: 12, right: 6, top: 10, bottom: 12 }
        } else {
            Margin { left: 12, right: 12, top: 10, bottom: 4 }
        };
        let listAction = panel
            .resizable(true)
            .default_size(size)
            .size_range(limits)
            .show_separator_line(false)
            .frame(outer.inner_margin(listMargin))
            .show(ui, |ui| {
                self.groupBar(ui, filters);
                self.filterBar(ui, filters);
                self.tagBar(ui, filters);
                ui.add_space(2.0);
                let field = Frame::new()
                    .fill(palette.field)
                    .stroke(Stroke::new(1.0, palette.line))
                    .corner_radius(CornerRadius::same(6))
                    // Para que las filas no pisen el borde redondeado.
                    .inner_margin(Margin::same(4));
                field.show(ui, |ui| self.table(ui, &visible, current, filters, order)).inner
            })
            .inner;
        action = listAction.or(action);
        let detailsMargin = Margin { left: if sideBySide { 6 } else { 12 }, right: 12, top: 10, bottom: 12 };
        let detailsAction = CentralPanel::default()
            .frame(outer.inner_margin(detailsMargin))
            .show(ui, |ui| current.and_then(|index| self.details(ui, index)))
            .inner;
        action = detailsAction.or(action);

        // Flechas para recorrer la lista cuando no se está escribiendo.
        if ui.memory(|memory| memory.focused().is_none() && memory.top_modal_layer().is_none())
            && let Some(position) = visible.iter().position(|&index| Some(index) == current)
        {
            let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
            let next = if pressed(Key::ArrowDown) {
                visible.get(position + 1)
            } else if pressed(Key::ArrowUp) {
                position.checked_sub(1).and_then(|before| visible.get(before))
            } else {
                None
            };
            if let Some(&index) = next {
                action = Some(GalleryAction::Skill(index, SkillAction::Select));
            }
        }
        action
    }
}
