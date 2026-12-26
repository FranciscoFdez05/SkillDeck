//! Formulario del frontmatter. Cada cambio toca solo las líneas de su campo.

use eframe::egui::{ComboBox, FontId, RichText, Role, TextEdit, Ui, WidgetInfo};

use crate::core::skill::Kind;
use crate::core::skill::frontmatter::{self, FieldValue, Style};
use crate::core::skill::review::{EFFORTS, KNOWN_FIELDS, SHELLS, isTrue};
use crate::ui::components::controls::chevron;
use crate::ui::context::ViewContext;
use crate::ui::i18n::{Texts, fieldHelp};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Line,
    Paragraph,
    Boolean,
    Choice(&'static [&'static str]),
}

const INPUTS: [(&str, Input); 16] = [
    ("name", Input::Line),
    ("description", Input::Paragraph),
    ("when_to_use", Input::Paragraph),
    ("argument-hint", Input::Line),
    ("arguments", Input::Line),
    ("disable-model-invocation", Input::Boolean),
    ("user-invocable", Input::Boolean),
    ("allowed-tools", Input::Line),
    ("disallowed-tools", Input::Line),
    ("model", Input::Line),
    ("effort", Input::Choice(&EFFORTS)),
    ("context", Input::Choice(&["fork"])),
    ("agent", Input::Line),
    ("background", Input::Boolean),
    ("paths", Input::Line),
    ("shell", Input::Choice(&SHELLS)),
];

#[derive(Default)]
struct Field {
    value: String,
    /// Listas anidadas o mapas: solo se editan como texto.
    isComplex: bool,
}

#[derive(Default)]
pub struct FieldsForm {
    fields: Vec<Field>,
    /// Texto del que salen los valores mostrados.
    source: Option<String>,
    others: Vec<String>,
    invalid: Option<String>,
    /// Campo que no se pudo cambiar sin riesgo.
    rejected: Option<&'static str>,
}

impl FieldsForm {
    fn sync(&mut self, text: &str) {
        if self.source.as_deref() == Some(text) {
            return;
        }
        self.source = Some(text.to_owned());
        self.rejected = None;
        self.others.clear();
        self.fields = INPUTS.iter().map(|_| Field::default()).collect();
        let values = match frontmatter::readFields(text) {
            Ok(values) => values,
            Err(detail) => {
                self.invalid = Some(detail);
                return;
            }
        };
        self.invalid = None;
        for (key, value) in values {
            let Some(index) = INPUTS.iter().position(|(name, _)| *name == key) else {
                self.others.push(key);
                continue;
            };
            let separator = if key == "arguments" { " " } else { ", " };
            self.fields[index] = match value {
                FieldValue::Text(value) => Field { value, isComplex: false },
                FieldValue::List(items) => Field { value: items.join(separator), isComplex: false },
                FieldValue::Other => Field { value: String::new(), isComplex: true },
            };
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        kind: Kind,
        text: &mut String,
        enabled: bool,
    ) {
        self.sync(text);
        let ViewContext { palette, texts, language, .. } = *context;
        if let Some(detail) = &self.invalid {
            ui.label(RichText::new(texts.formUnavailable).color(palette.danger));
            ui.label(RichText::new(detail).font(FontId::monospace(13.0)).color(palette.textMuted));
            return;
        }
        for (index, (key, input)) in INPUTS.iter().enumerate() {
            // Los comandos no admiten estos dos campos.
            if kind == Kind::Command && (*key == "name" || *key == "paths") {
                continue;
            }
            let field = &mut self.fields[index];
            let label = ui.label(RichText::new(*key).font(FontId::monospace(13.0)));
            ui.label(RichText::new(fieldHelp(language, key)).small().color(palette.textMuted));
            if field.isComplex {
                ui.label(RichText::new(texts.complexField).small().color(palette.textMuted));
            } else {
                let changed = ui
                    .add_enabled_ui(enabled, |ui| match input {
                        Input::Line => {
                            let edit = TextEdit::singleline(&mut field.value)
                                .id_salt(key)
                                .desired_width(f32::INFINITY);
                            ui.add(edit).labelled_by(label.id).changed()
                        }
                        Input::Paragraph => {
                            let edit = TextEdit::multiline(&mut field.value)
                                .id_salt(key)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY);
                            ui.add(edit).labelled_by(label.id).changed()
                        }
                        Input::Boolean => booleanInput(ui, texts, key, &mut field.value),
                        Input::Choice(options) => {
                            let options: Vec<(&str, &str)> =
                                options.iter().map(|option| (*option, *option)).collect();
                            choiceInput(ui, texts, key, &mut field.value, &options)
                        }
                    })
                    .inner;
                if changed {
                    let style = match input {
                        Input::Boolean | Input::Choice(_) => Style::Plain,
                        _ => Style::Text,
                    };
                    match frontmatter::setField(text, key, &field.value, style) {
                        Some(updated) => {
                            self.rejected = None;
                            self.source = Some(updated.clone());
                            *text = updated;
                        }
                        None => self.rejected = Some(key),
                    }
                }
            }
            if self.rejected == Some(key) {
                ui.label(RichText::new(texts.fieldRejected).color(palette.danger));
            }
            ui.add_space(4.0);
        }
        if !self.others.is_empty() {
            debug_assert!(KNOWN_FIELDS.len() > INPUTS.len());
            ui.label(RichText::new(texts.otherFields).color(palette.textMuted));
            ui.label(RichText::new(self.others.join(", ")).font(FontId::monospace(13.0)));
        }
    }
}

fn booleanInput(ui: &mut Ui, texts: &Texts, key: &str, value: &mut String) -> bool {
    // `yes`, `on` o `1` valen igual que `true`: se muestran como tal sin tocarlos.
    let mut shown = match value.as_str() {
        "" => String::new(),
        other => isTrue(other).to_string(),
    };
    let changed = choiceInput(ui, texts, key, &mut shown, &[("true", texts.yes), ("false", texts.no)]);
    if changed {
        *value = shown;
    }
    changed
}

/// Desplegable de valores fijos; la primera opción quita el campo.
fn choiceInput(ui: &mut Ui, texts: &Texts, key: &str, value: &mut String, options: &[(&str, &str)]) -> bool {
    let current = match options.iter().find(|(option, _)| option == value) {
        Some((_, label)) => (*label).to_owned(),
        None if value.is_empty() => texts.byDefault.to_owned(),
        None => value.clone(),
    };
    let before = value.clone();
    let response = ComboBox::from_id_salt(key)
        .icon(chevron)
        .width(180.0)
        .selected_text(&current)
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), texts.byDefault);
            for (option, label) in options {
                ui.selectable_value(value, (*option).to_owned(), *label);
            }
        })
        .response;
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, format!("{key}: {current}")));
    *value != before
}
