//! Lo que Claude sabe de cada proyecto.

use super::SkillDeckApp;
use crate::core::claude::notes;
use crate::core::claude::usage::UsageData;
use crate::ui::dialogs::{Dialog, NotesForm, NotesTab};

impl SkillDeckApp {
    pub(super) fn openNotes(&mut self) {
        let usage = match &self.usage {
            Some(UsageData::Known(usage)) => Some(usage),
            _ => None,
        };
        let projects = notes::find(&self.workspace.claudeDir, &self.config.projects, usage);
        // Se abre por donde haya algo que ver.
        let has = |tab: NotesTab| projects.iter().any(|project| tab.includes(project));
        let onlyMemory = !has(NotesTab::Instructions) && has(NotesTab::Memory);
        let tab = if onlyMemory { NotesTab::Memory } else { NotesTab::Instructions };
        self.openDialog(Dialog::Notes(NotesForm { projects, tab, project: 0, note: 0 }));
    }
}
