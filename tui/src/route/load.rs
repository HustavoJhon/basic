//! Carga de las rutas a partir del índice y del vault.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use super::Route;
use super::links::Links;
use crate::domain::Document;
use crate::error::BasicError;
use crate::infra::catalog::unix_now;
use crate::infra::markdown;
use crate::infra::sqlite::Database;
use crate::technology::TechnologyId;
use crate::technology::library::Library;

/// Encabezados ya leídos, mientras el archivo no cambie.
#[derive(Debug, Default)]
pub struct Headings(HashMap<i64, (SystemTime, Vec<String>)>);

impl Headings {
    /// Encabezados de un documento; vacío si el archivo no se puede leer.
    fn of(&mut self, vault: &Path, document: &Document) -> Vec<String> {
        let path = vault.join(&document.path);
        let Ok(modified) = fs::metadata(&path).and_then(|data| data.modified()) else {
            return Vec::new();
        };
        if let Some((seen, headings)) = self.0.get(&document.id)
            && *seen == modified
        {
            return headings.clone();
        }
        let headings = fs::read_to_string(&path)
            .map(|raw| markdown::headings(&raw))
            .unwrap_or_default();
        self.0.insert(document.id, (modified, headings.clone()));
        headings
    }
}

/// Una ruta por tecnología, en el orden del registro.
pub fn load(
    database: &Database,
    vault: &Path,
    documents: &[Document],
    library: &Library,
    headings: &mut Headings,
) -> Result<Vec<Route>, BasicError> {
    let links = Links::load(database)?;
    let now = unix_now();
    Ok(TechnologyId::all()
        .map(|id| {
            Route::build(id, documents, library, &links, now, &mut |document| {
                headings.of(vault, document)
            })
        })
        .collect())
}
