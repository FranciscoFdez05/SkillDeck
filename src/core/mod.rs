//! Lógica sin interfaz. Todo recibe sus carpetas como parámetro.
//!
//! - `skill`: qué es una skill y sus reglas, sin acceso a disco.
//! - `storage`: archivos, copias de seguridad y ajustes de SkillDeck.
//! - `claude`: lo que se lee y escribe en la configuración de Claude Code.
//! - `diff`: diferencias entre dos textos.
//! - `package`: skills en `.zip`, con sus comprobaciones.
//! - `update`: búsqueda e instalación de versiones nuevas de SkillDeck.
//! - `workspace`: acciones del usuario, que combinan todo lo anterior.

pub mod claude;
pub mod cleanup;
pub mod diff;
pub mod error;
pub mod package;
pub mod skill;
pub mod storage;
pub mod update;
pub mod workspace;
