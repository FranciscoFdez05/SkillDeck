use std::path::PathBuf;

use super::i18n::Texts;
use crate::core::storage::config::Language;
use crate::ui::theme::Palette;

/// Lo que necesita cualquier parte de la interfaz para dibujarse.
#[derive(Clone, Copy)]
pub struct ViewContext<'a> {
    pub palette: &'a Palette,
    pub texts: &'a Texts,
    pub language: Language,
    pub home: Option<&'a PathBuf>,
}
