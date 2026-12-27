//! Skills integradas en Claude Code: se le piden en segundo plano.

use std::sync::mpsc::{TryRecvError, channel};

use eframe::egui;

use super::SkillDeckApp;
use crate::core::skill::{Origin, Skill};

impl SkillDeckApp {
    /// Vuelve a leer también las integradas, por si Claude Code se ha actualizado.
    pub(super) fn reload(&mut self, ctx: &egui::Context) {
        self.refresh();
        self.startBuiltins(ctx);
    }

    /// Va en otro hilo porque Claude Code tarda un par de segundos en responder.
    pub(super) fn startBuiltins(&mut self, ctx: &egui::Context) {
        if self.builtinsJob.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        let load = self.system.loadBuiltins;
        let workFolder = self.workspace.dataDir.join("claude");
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(load(&workFolder));
            ctx.request_repaint();
        });
        self.builtinsJob = Some(receiver);
    }

    pub(super) fn pollBuiltins(&mut self) {
        let Some(receiver) = &self.builtinsJob else { return };
        let loaded = match receiver.try_recv() {
            Ok(loaded) => loaded.ok(),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.builtinsJob = None;
        match loaded {
            Some(builtins) => {
                self.builtins = builtins;
                self.refresh();
            }
            // Se conservan las de la lectura anterior.
            None => self.notifyFailure(self.texts().builtinsFailed.to_owned()),
        }
    }

    /// Con una personal activa del mismo nombre, Claude Code no ofrece la suya.
    pub(super) fn addBuiltins(&self, skills: &mut Vec<Skill>) {
        let replaced = |builtin: &Skill| {
            skills
                .iter()
                .any(|own| own.origin == Origin::Personal && own.enabled && own.answersTo(&builtin.key))
        };
        let shown: Vec<Skill> = self.builtins.iter().filter(|skill| !replaced(skill)).cloned().collect();
        skills.extend(shown);
    }
}
