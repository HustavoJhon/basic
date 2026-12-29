//! Planes de estudio, uno por tecnología del registro.
//!
//! El orden de los módulos y de las lecciones es el orden de estudio: lo que
//! hace falta para entender una lección siempre va antes. Los identificadores
//! son estables; para ampliar una ruta se añaden lecciones, no se renombran.

mod english;
mod javascript;
mod languages;
mod tools;
mod topics;

use super::ModuleSpec;
use crate::technology::TechnologyId;

/// Módulos de una tecnología en orden de estudio.
pub fn modules(id: TechnologyId) -> &'static [ModuleSpec] {
    match id.slug() {
        "ingles" => english::MODULES,
        "javascript" => javascript::MODULES,
        "typescript" => languages::TYPESCRIPT,
        "csharp" => languages::CSHARP,
        "cpp" => languages::CPP,
        "rust" => languages::RUST,
        "python" => languages::PYTHON,
        "php" => languages::PHP,
        "java" => languages::JAVA,
        "html-css" => topics::HTML_CSS,
        "sql" => topics::SQL,
        "linux" => tools::LINUX,
        "docker" => tools::DOCKER,
        "git" => tools::GIT,
        "latex" => tools::LATEX,
        "api" => topics::API,
        "arquitectura" => topics::ARCHITECTURE,
        "blockchain" => topics::BLOCKCHAIN,
        _ => &[],
    }
}
