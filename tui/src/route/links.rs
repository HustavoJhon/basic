//! Lo único que la ruta guarda por su cuenta: a qué lección pertenece un
//! documento cuando lo decide el usuario, y qué secciones ya se comprendieron
//! cuando varias lecciones comparten documento.

use std::collections::{HashMap, HashSet};

use rusqlite::params;

use super::LessonKey;
use crate::error::BasicError;
use crate::infra::sqlite::Database;
use crate::technology::TechnologyId;
use crate::typing::{Task, Writing, store};

/// Asociaciones manuales y secciones comprendidas.
#[derive(Debug, Clone, Default)]
pub struct Links {
    /// `None` significa «en ninguna lección», no «sin decidir».
    lessons: HashMap<(i64, TechnologyId), Option<LessonKey>>,
    sections: HashSet<LessonKey>,
    /// Prácticas de escritura superadas.
    written: HashSet<String>,
}

impl Links {
    /// Lee el frontmatter (`lesson: javascript/const`) y las asociaciones
    /// hechas desde la aplicación, que tienen prioridad.
    pub fn load(database: &Database) -> Result<Self, BasicError> {
        let connection = database.connection();
        let mut links = Self {
            written: store::passed_phrases(database)?,
            ..Self::default()
        };
        let mut statement = connection
            .prepare("SELECT document_id, value FROM document_metadata WHERE key = 'lesson'")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let document: i64 = row.get(0)?;
            for key in row.get::<_, String>(1)?.split(',') {
                if let Some(key) = LessonKey::parse(key) {
                    links.lessons.insert((document, key.technology), Some(key));
                }
            }
        }
        let mut statement =
            connection.prepare("SELECT document_id, technology, lesson FROM lesson_documents")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let Some(id) = TechnologyId::parse(&row.get::<_, String>(1)?) else {
                continue;
            };
            let lesson = match row.get::<_, Option<String>>(2)? {
                None => None,
                // Una lección retirada del plan vuelve a la regla automática.
                Some(slug) => match LessonKey::find(id, &slug) {
                    Some(key) => Some(key),
                    None => continue,
                },
            };
            links.lessons.insert((row.get(0)?, id), lesson);
        }
        let mut statement = connection.prepare("SELECT technology, lesson FROM lesson_sections")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            if let Some(key) = TechnologyId::parse(&row.get::<_, String>(0)?)
                .and_then(|id| Some((id, row.get::<_, String>(1).ok()?)))
                .and_then(|(id, slug)| LessonKey::find(id, &slug))
            {
                links.sections.insert(key);
            }
        }
        Ok(links)
    }

    /// Decisión del usuario sobre un documento, si la hay.
    pub fn lesson(&self, document: i64, id: TechnologyId) -> Option<Option<LessonKey>> {
        self.lessons.get(&(document, id)).copied()
    }

    pub fn written(&self, key: LessonKey, mode: Writing) -> bool {
        self.written.contains(&Task::Phrases(key, mode).slug())
    }

    pub fn section_understood(&self, key: LessonKey) -> bool {
        self.sections.contains(&key)
    }
}

/// Fija la lección de un documento; `None` lo deja fuera de la ruta.
pub fn assign(
    database: &Database,
    document: i64,
    id: TechnologyId,
    lesson: Option<LessonKey>,
    now: i64,
) -> Result<(), BasicError> {
    database.connection().execute(
        "INSERT INTO lesson_documents (document_id, technology, lesson, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (document_id, technology)
         DO UPDATE SET lesson = excluded.lesson, created_at = excluded.created_at",
        params![document, id.slug(), lesson.map(|key| key.spec().slug), now],
    )?;
    Ok(())
}

/// Vuelve a la asociación automática.
pub fn unassign(database: &Database, document: i64, id: TechnologyId) -> Result<(), BasicError> {
    database.connection().execute(
        "DELETE FROM lesson_documents WHERE document_id = ?1 AND technology = ?2",
        params![document, id.slug()],
    )?;
    Ok(())
}

/// Marca o desmarca como comprendida una lección que vive en una sección.
pub fn mark_section(
    database: &Database,
    key: LessonKey,
    understood: bool,
    now: i64,
) -> Result<(), BasicError> {
    let (technology, lesson) = (key.technology.slug(), key.spec().slug);
    if understood {
        database.connection().execute(
            "INSERT OR IGNORE INTO lesson_sections (technology, lesson, understood_at)
             VALUES (?1, ?2, ?3)",
            params![technology, lesson, now],
        )?;
    } else {
        database.connection().execute(
            "DELETE FROM lesson_sections WHERE technology = ?1 AND lesson = ?2",
            params![technology, lesson],
        )?;
    }
    Ok(())
}
