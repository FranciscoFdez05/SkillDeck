//! Partes comunes de los diálogos: títulos, campos y botones.

use eframe::egui::{
    Align, ComboBox, CornerRadius, Key, Label, Layout, Rect, RichText, Role, Sense, Stroke, TextEdit, Ui,
    UiBuilder, Vec2, WidgetInfo, vec2,
};

use super::{DIALOG_MARGIN, DialogAction, DialogView};
use crate::core::storage::files::displayPath;
use crate::core::workspace::Level;
use crate::ui::components::controls::{ButtonStyle, button, chevron, compactMenu};
use crate::ui::theme::{bold, regular};

impl DialogView<'_> {
    /// Franja de título, como la de una ventana.
    pub(super) fn title(&self, ui: &mut Ui, text: &str) {
        let palette = self.context.palette;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
        let margin = f32::from(DIALOG_MARGIN);
        let strip = Rect::from_min_max(rect.min - Vec2::splat(margin), rect.max + vec2(margin, 0.0));
        let corners = CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 };
        ui.painter().rect_filled(strip.shrink2(vec2(0.5, 0.0)), corners, palette.titleBar);
        ui.painter().hline(strip.x_range(), strip.bottom(), Stroke::new(1.0, palette.line));
        let row = Rect::from_min_max(rect.min - vec2(0.0, margin), rect.max);
        let mut inside =
            ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
        inside.add(Label::new(RichText::new(text).font(bold(13.0))).truncate());
        ui.add_space(6.0);
    }

    pub(super) fn hint(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).font(regular(12.0)).color(self.context.palette.textMuted));
    }

    pub(super) fn fieldLabel(&self, ui: &mut Ui, text: &str) {
        ui.label(text);
    }

    pub(super) fn showError(&self, ui: &mut Ui) {
        if let Some(error) = self.error {
            ui.label(RichText::new(error).color(self.context.palette.danger));
        }
    }

    /// Campo de nombre; devuelve si se pulsó Intro.
    pub(super) fn nameField(&self, ui: &mut Ui, name: &mut String) -> bool {
        let label = ui.label(self.context.texts.name);
        let edit = TextEdit::singleline(name).id_salt("name").desired_width(f32::INFINITY);
        let response = ui.add(edit).labelled_by(label.id);
        // Foco inicial, solo la primera vez que aparece el diálogo.
        let focusedId = response.id.with("focused");
        if ui.memory(|memory| memory.focused().is_none())
            && ui.data(|data| data.get_temp::<bool>(focusedId)).is_none()
        {
            response.request_focus();
            ui.data_mut(|data| data.insert_temp(focusedId, true));
        }
        self.hint(ui, self.context.texts.nameHelp);
        response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter))
    }

    pub(super) fn levelPicker(&self, ui: &mut Ui, options: &[Level], selected: &mut usize) {
        self.fieldLabel(ui, self.context.texts.location);
        *selected = (*selected).min(options.len() - 1);
        let current = self.levelLabel(&options[*selected]);
        let response = ComboBox::from_id_salt("level")
            .icon(chevron)
            .width(ui.available_width())
            .selected_text(&current)
            .show_ui(ui, |ui| {
                compactMenu(ui, 150.0);
                for (index, level) in options.iter().enumerate() {
                    ui.selectable_value(selected, index, self.levelLabel(level));
                }
            })
            .response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::ComboBox, true, format!("{}: {current}", self.context.texts.location))
        });
    }

    pub(super) fn levelLabel(&self, level: &Level) -> String {
        match level {
            Level::Personal => self.context.texts.personal.to_owned(),
            Level::Project(root) => displayPath(root, self.context.home),
        }
    }

    /// Botones de confirmar y cancelar: `Some(true)` si se confirma.
    pub(super) fn footer(
        &self,
        ui: &mut Ui,
        confirm: &str,
        style: ButtonStyle,
        entered: bool,
        enabled: bool,
    ) -> Option<bool> {
        ui.add_space(4.0);
        let mut result = (entered && enabled).then_some(true);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let confirmButton =
                ui.add_enabled_ui(enabled, |ui| button(ui, self.context.palette, confirm, style)).inner;
            if confirmButton.clicked() {
                result = Some(true);
            }
            if button(ui, self.context.palette, self.context.texts.cancel, ButtonStyle::Outline).clicked() {
                result = Some(false);
            }
        });
        result
    }

    pub(super) fn cancelFooter(&self, ui: &mut Ui) -> Option<DialogAction> {
        self.singleFooter(ui, self.context.texts.cancel, ButtonStyle::Outline)
    }

    pub(super) fn closeFooter(&self, ui: &mut Ui) -> Option<DialogAction> {
        self.singleFooter(ui, self.context.texts.close, ButtonStyle::Primary)
    }

    fn singleFooter(&self, ui: &mut Ui, label: &str, style: ButtonStyle) -> Option<DialogAction> {
        ui.add_space(4.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            button(ui, self.context.palette, label, style).clicked().then_some(DialogAction::Close)
        })
        .inner
    }
}
