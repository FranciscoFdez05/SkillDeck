//! Usos y exportación.

use std::sync::mpsc::{TryRecvError, channel};

use super::SkillDeckApp;
use crate::core::claude::usage::{self, Usage, UsageData};
use crate::core::skill::Skill;
use crate::ui::dialogs::{Dialog, UsageDetail};

impl SkillDeckApp {
    /// Lee los registros en segundo plano: pueden ocupar cientos de megas.
    pub(super) fn startUsage(&mut self) {
        if self.usageJob.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        let (claudeDir, dataDir) = (self.workspace.claudeDir.clone(), self.workspace.dataDir.clone());
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(usage::load(&claudeDir, &dataDir));
            ctx.request_repaint();
        });
        self.usageJob = Some(receiver);
    }

    pub(super) fn pollUsage(&mut self) {
        let Some(receiver) = &self.usageJob else { return };
        let data = match receiver.try_recv() {
            Ok(data) => data,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => UsageData::Unknown,
        };
        self.usageJob = None;
        self.usage = Some(data);
        self.assignUses();
    }

    pub(super) fn assignUses(&mut self) {
        self.uses = match &self.usage {
            Some(UsageData::Known(usage)) => usage::assign(&self.skills, usage),
            _ => vec![Vec::new(); self.skills.len()],
        };
    }

    pub(super) fn usageDetail(&self, index: usize) -> UsageDetail {
        match &self.usage {
            None => UsageDetail::Loading,
            Some(UsageData::Unknown) => UsageDetail::Unknown,
            Some(UsageData::Known(Usage { uses, since })) => UsageDetail::Known {
                uses: self.uses[index].iter().map(|&position| uses[position].clone()).collect(),
                since: *since,
            },
        }
    }

    pub(super) fn openExport(&mut self, skill: Skill) {
        match self.workspace.exportFiles(&skill) {
            Ok(files) => self.openDialog(Dialog::Export { skill, files }),
            Err(error) => self.notifyError(&error),
        }
    }

    pub(super) fn exportSkill(&mut self, skill: &Skill) {
        let Some(path) = (self.system.saveZip)(&format!("{}.zip", skill.shortName())) else { return };
        let result = self.workspace.export(skill, &path);
        self.finish(result, self.texts().exported);
    }
}
