//! Inicio: qué estaba haciendo, qué toca hoy y accesos rápidos.

use crate::app::{App, QuickTarget};
use crate::code_lab::domain::ItemType;

/// Elementos de «continuar», en orden: lección, ejercicio y documentos
/// recientes. Cada uno lleva su destino y una etiqueta corta.
pub fn continue_targets(app: &App) -> Vec<(QuickTarget, &'static str)> {
    let mut targets = Vec::new();
    for (item, _) in &app.code_lab_recent {
        match item.kind {
            ItemType::Lesson => targets.push((QuickTarget::Lesson(item.id), "lección")),
            ItemType::Exercise => targets.push((QuickTarget::Exercise(item.id), "ejercicio")),
        }
    }
    for document in app.recent.iter().take(5) {
        targets.push((QuickTarget::Document(document.id), "nota"));
    }
    targets
}
