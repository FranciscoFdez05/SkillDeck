//! Usos, exportación y copia de todas las skills.

use std::path::PathBuf;
use std::sync::mpsc::{Sender, TryRecvError, channel};

use eframe::egui;

use super::SkillDeckApp;
use crate::core::claude::usage::{self, Cost, Usage, UsageData};
use crate::core::skill::{Group, Skill};
use crate::ui::dialogs::{Dialog, UsageDetail};
use crate::ui::i18n::backupText;

/// Hilo que lee los usos cada vez que se le pide; responde por el canal recibido.
/// Es uno solo porque, con una ventana abierta, algunos controladores gráficos
/// pierden memoria con cada hilo nuevo. Termina al cerrar la aplicación.
pub(super) fn usageWorker(
    ctx: egui::Context,
    claudeDir: PathBuf,
    dataDir: PathBuf,
) -> Sender<Sender<UsageData>> {
    let (requests, pending) = channel::<Sender<UsageData>>();
    std::thread::spawn(move || {
        for reply in pending {
            let _ = reply.send(usage::load(&claudeDir, &dataDir));
            ctx.request_repaint();
        }
    });
    requests
}

impl SkillDeckApp {
    /// Lee los registros en segundo plano: pueden ocupar cientos de megas.
    pub(super) fn startUsage(&mut self) {
        if self.usageJob.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        // Si el hilo ya no está, el canal se cierra y `pollUsage` lo trata como sin datos.
        let _ = self.usageWorker.send(sender);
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
        self.completeCleanup();
    }

    pub(super) fn assignUses(&mut self) {
        self.uses = match &self.usage {
            Some(UsageData::Known(usage)) => usage::assign(&self.skills, usage),
            _ => vec![Vec::new(); self.skills.len()],
        };
        self.costs = match &self.usage {
            Some(UsageData::Known(usage)) => {
                let costOf = |own: &Vec<usize>| Cost::of(own.iter().map(|&position| &usage.uses[position]));
                self.uses.iter().map(costOf).collect()
            }
            _ => vec![None; self.skills.len()],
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

    pub(super) fn backupAll(&mut self) {
        // Puede haber cambios hechos desde fuera.
        self.refresh();
        let hasSkills = self.skills.iter().any(|skill| skill.group() == Group::Own);
        if !hasSkills && self.config.blocks.is_empty() {
            self.notify(self.texts().nothingToBackUp);
            return;
        }
        let name = format!("SkillDeck-{}.zip", chrono::Local::now().format("%Y-%m-%d"));
        let Some(path) = (self.system.saveZip)(&name) else { return };
        match self.workspace.backupAll(&self.skills, &self.config, &path) {
            Ok(count) => self.notify(backupText(self.config.language, count)),
            Err(error) => self.notifyError(&error),
        }
    }

    pub(super) fn exportSkill(&mut self, skill: &Skill) {
        let Some(path) = (self.system.saveZip)(&format!("{}.zip", skill.shortName())) else { return };
        let result = self.workspace.export(skill, &path);
        self.finish(result, self.texts().exported);
    }
}
