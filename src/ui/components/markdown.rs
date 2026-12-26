//! Vista previa sencilla de Markdown.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align, Color32, FontId, Frame, Grid, Label, Layout, Margin, ScrollArea, Stroke, Ui, pos2,
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::ui::theme::{Palette, bold, regular};

const INDENT: f32 = 20.0;
const TEXT_SIZE: f32 = 13.5;

struct Renderer<'a> {
    palette: &'a Palette,
    job: LayoutJob,
    strong: usize,
    emphasis: usize,
    strike: usize,
    link: usize,
    heading: Option<HeadingLevel>,
    /// Número siguiente de cada lista abierta; `None` si no va numerada.
    lists: Vec<Option<u64>>,
    marker: Option<String>,
    quotes: usize,
    code: Option<String>,
    table: Vec<Vec<LayoutJob>>,
    tables: usize,
}

pub fn show(ui: &mut Ui, palette: &Palette, text: &str) {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut renderer = Renderer {
        palette,
        job: LayoutJob::default(),
        strong: 0,
        emphasis: 0,
        strike: 0,
        link: 0,
        heading: None,
        lists: Vec::new(),
        marker: None,
        quotes: 0,
        code: None,
        table: Vec::new(),
        tables: 0,
    };
    // Las columnas justifican el texto; aquí se quiere alineado a la izquierda.
    ui.with_layout(Layout::top_down(Align::Min), |ui| {
        for event in Parser::new_ext(text, options) {
            renderer.event(ui, event);
        }
        renderer.flush(ui);
    });
}

impl Renderer<'_> {
    fn event(&mut self, ui: &mut Ui, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(ui, tag),
            Event::End(tag) => self.end(ui, tag),
            Event::Text(text) => match &mut self.code {
                Some(code) => code.push_str(&text),
                None => self.push(&text, false),
            },
            Event::Code(text) => self.push(&text, true),
            Event::Html(text) | Event::InlineHtml(text) => self.push(&text, true),
            Event::SoftBreak => self.push(" ", false),
            Event::HardBreak => self.push("\n", false),
            Event::Rule => {
                self.flush(ui);
                ui.separator();
            }
            Event::TaskListMarker(done) => {
                self.marker = Some(if done { "[x]" } else { "[ ]" }.to_owned());
            }
            _ => {}
        }
    }

    fn start(&mut self, ui: &mut Ui, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush(ui);
                self.heading = Some(level);
            }
            Tag::List(first) => {
                self.flush(ui);
                self.lists.push(first);
            }
            Tag::Item => {
                self.flush(ui);
                self.marker = Some(match self.lists.last_mut() {
                    Some(Some(number)) => {
                        *number += 1;
                        format!("{}.", *number - 1)
                    }
                    _ => "•".to_owned(),
                });
            }
            Tag::BlockQuote(_) => {
                self.flush(ui);
                self.quotes += 1;
            }
            Tag::CodeBlock(_) => {
                self.flush(ui);
                self.code = Some(String::new());
            }
            Tag::Strong => self.strong += 1,
            Tag::Emphasis => self.emphasis += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Link { .. } | Tag::Image { .. } => self.link += 1,
            Tag::Table(_) => self.flush(ui),
            Tag::TableHead => {
                self.strong += 1;
                self.table.push(Vec::new());
            }
            Tag::TableRow => self.table.push(Vec::new()),
            _ => {}
        }
    }

    fn end(&mut self, ui: &mut Ui, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Item | TagEnd::HtmlBlock => self.flush(ui),
            TagEnd::Heading(_) => {
                self.flush(ui);
                self.heading = None;
            }
            TagEnd::List(_) => {
                self.flush(ui);
                self.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush(ui);
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                if let Some(code) = self.code.take() {
                    self.codeBlock(ui, code.trim_end());
                }
            }
            TagEnd::Strong => self.strong = self.strong.saturating_sub(1),
            TagEnd::Emphasis => self.emphasis = self.emphasis.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Link | TagEnd::Image => self.link = self.link.saturating_sub(1),
            TagEnd::TableHead => self.strong = self.strong.saturating_sub(1),
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.job);
                if let Some(row) = self.table.last_mut() {
                    row.push(cell);
                }
            }
            TagEnd::Table => self.showTable(ui),
            _ => {}
        }
    }

    fn push(&mut self, text: &str, isCode: bool) {
        let size = match self.heading {
            Some(HeadingLevel::H1) => 23.0,
            Some(HeadingLevel::H2) => 19.5,
            Some(_) => 17.0,
            None => TEXT_SIZE,
        };
        let fontId = if isCode {
            FontId::monospace(size - 1.0)
        } else if self.strong > 0 || self.heading.is_some() {
            bold(size)
        } else {
            regular(size)
        };
        let color = if self.quotes > 0 { self.palette.textMuted } else { self.palette.text };
        let line = |active: usize| if active > 0 { Stroke::new(1.0, color) } else { Stroke::NONE };
        let format = TextFormat {
            font_id: fontId,
            color,
            background: if isCode { self.palette.background } else { Color32::TRANSPARENT },
            italics: self.emphasis > 0,
            underline: line(self.link),
            strikethrough: line(self.strike),
            ..TextFormat::default()
        };
        self.job.append(text, 0.0, format);
    }

    fn margin(&self) -> Margin {
        let depth = self.lists.len() + self.quotes;
        Margin { left: (INDENT * depth.min(6) as f32) as i8, ..Margin::ZERO }
    }

    /// Dibuja el párrafo acumulado con su sangría y su marca de lista.
    fn flush(&mut self, ui: &mut Ui) {
        if self.job.is_empty() {
            return;
        }
        let job = std::mem::take(&mut self.job);
        if self.heading.is_some() {
            ui.add_space(6.0);
        }
        Frame::new().inner_margin(self.margin()).show(ui, |ui| {
            let rect = ui.add(Label::new(job).wrap()).rect;
            if let Some(marker) = self.marker.take() {
                let color = self.palette.textMuted;
                let galley = ui.painter().layout_no_wrap(marker, regular(TEXT_SIZE), color);
                let x = rect.left() - 6.0 - galley.size().x;
                ui.painter().galley(pos2(x, rect.top()), galley, color);
            }
        });
    }

    fn codeBlock(&self, ui: &mut Ui, code: &str) {
        Frame::new().inner_margin(self.margin()).show(ui, |ui| {
            Frame::new().fill(self.palette.background).corner_radius(3).inner_margin(12).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let job = LayoutJob::simple(
                    code.to_owned(),
                    FontId::monospace(TEXT_SIZE - 1.5),
                    self.palette.text,
                    ui.available_width(),
                );
                ui.add(Label::new(job).wrap());
            });
        });
    }

    fn showTable(&mut self, ui: &mut Ui) {
        let rows = std::mem::take(&mut self.table);
        self.tables += 1;
        ui.push_id(("table", self.tables), |ui| {
            ScrollArea::horizontal().show(ui, |ui| {
                Grid::new("cells").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                    for row in rows {
                        for cell in row {
                            ui.label(cell);
                        }
                        ui.end_row();
                    }
                });
            });
        });
    }
}
