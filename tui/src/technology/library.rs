//! Biblioteca: guarda en SQLite a qué tecnología pertenece cada documento y
//! resume el estado de cada una. Lee solo del índice, nunca del vault.

use std::collections::HashMap;

use rusqlite::{OptionalExtension, params};

use super::TechnologyId;
use super::classify::{ContentKind, Evidence, Level, Subject, classify};
use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::code_lab::infra as lab;
use crate::config::TechnologiesConfig;
use crate::domain::{Document, LearningStatus};
use crate::error::BasicError;
use crate::infra::sqlite::Database;

/// Súbela al cambiar las reglas de `classify`: obliga a reclasificar.
const RULES_VERSION: u32 = 1;
const RULES_KEY: &str = "technologies.rules";

/// Reclasifica todos los documentos vivos.
pub fn sync(database: &mut Database, manual: &TechnologiesConfig) -> Result<(), BasicError> {
    struct Source {
        id: i64,
        path: String,
        title: String,
        body: String,
        tags: Vec<String>,
        metadata: HashMap<String, String>,
    }

    let transaction = database.connection_mut().transaction()?;
    let mut sources: Vec<Source> = {
        let mut statement = transaction.prepare(
            "SELECT d.id, d.path, d.title, COALESCE(f.body, '')
             FROM documents d LEFT JOIN documents_fts f ON f.rowid = d.id
             WHERE d.missing_at IS NULL",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Source {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                body: row.get(3)?,
                tags: Vec::new(),
                metadata: HashMap::new(),
            })
        })?;
        rows.collect::<Result<_, _>>()?
    };
    let positions: HashMap<i64, usize> = sources
        .iter()
        .enumerate()
        .map(|(index, source)| (source.id, index))
        .collect();
    {
        let mut statement = transaction.prepare(
            "SELECT dt.document_id, t.name FROM document_tags dt JOIN tags t ON t.id = dt.tag_id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            if let Some(index) = positions.get(&row.get::<_, i64>(0)?) {
                sources[*index].tags.push(row.get(1)?);
            }
        }
        let mut statement =
            transaction.prepare("SELECT document_id, key, value FROM document_metadata")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            if let Some(index) = positions.get(&row.get::<_, i64>(0)?) {
                sources[*index].metadata.insert(row.get(1)?, row.get(2)?);
            }
        }
    }

    transaction.execute("DELETE FROM document_technologies", [])?;
    transaction.execute("DELETE FROM document_profiles", [])?;
    for source in &sources {
        let declared: Vec<String> = source
            .metadata
            .get("technology")
            .map(|value| {
                value
                    .split(',')
                    .map(|item| item.trim().to_string())
                    .collect()
            })
            .unwrap_or_default();
        let fixed = manual.for_path(&source.path);
        let result = classify(
            &Subject {
                path: &source.path,
                title: &source.title,
                tags: &source.tags,
                technologies: &declared,
                level: source.metadata.get("level").map(String::as_str),
                kind: source.metadata.get("type").map(String::as_str),
                body: &source.body,
            },
            fixed.as_deref(),
        );
        for (id, evidence) in &result.technologies {
            transaction.execute(
                "INSERT OR IGNORE INTO document_technologies (document_id, technology, evidence)
                 VALUES (?1, ?2, ?3)",
                params![source.id, id.slug(), evidence.as_str()],
            )?;
        }
        transaction.execute(
            "INSERT INTO document_profiles (document_id, kind, level) VALUES (?1, ?2, ?3)",
            params![
                source.id,
                result.kind.as_str(),
                result.level.map(Level::as_str)
            ],
        )?;
    }
    transaction.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![RULES_KEY, fingerprint(manual)],
    )?;
    transaction.commit()?;
    Ok(())
}

/// Reclasifica solo si cambiaron las reglas o las asociaciones manuales
/// desde la última vez. No hace falta reindexar el vault.
pub fn ensure(database: &mut Database, manual: &TechnologiesConfig) -> Result<(), BasicError> {
    let stored: Option<String> = database
        .connection()
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [RULES_KEY],
            |row| row.get(0),
        )
        .optional()?;
    if stored.as_deref() == Some(fingerprint(manual).as_str()) {
        return Ok(());
    }
    sync(database, manual)
}

fn fingerprint(manual: &TechnologiesConfig) -> String {
    format!("{RULES_VERSION}:{:?}", manual.paths)
}

/// Lo que la biblioteca sabe de un documento.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    pub technologies: Vec<(TechnologyId, Evidence)>,
    pub kind: ContentKind,
    pub level: Option<Level>,
}

impl Profile {
    pub fn evidence(&self, id: TechnologyId) -> Option<Evidence> {
        self.technologies
            .iter()
            .find(|(technology, _)| *technology == id)
            .map(|(_, evidence)| *evidence)
    }

    /// Tecnología principal: la primera del registro.
    pub fn technology(&self) -> Option<TechnologyId> {
        self.technologies.first().map(|(id, _)| *id)
    }
}

/// Lección estructurada de Code Lab con su progreso.
#[derive(Debug, Clone)]
pub struct LabLesson {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub minutes: i32,
    pub status: LessonStatus,
    pub last_opened_at: Option<i64>,
}

/// Problema de Code Lab con su progreso.
#[derive(Debug, Clone)]
pub struct LabExercise {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub topic: String,
    pub difficulty: Difficulty,
    pub status: ExerciseStatus,
    pub last_opened_at: Option<i64>,
}

/// Resumen de una tecnología para la biblioteca.
#[derive(Debug, Clone)]
pub struct Shelf {
    pub id: TechnologyId,
    pub documents: usize,
    pub learned: usize,
    pub in_progress: usize,
    pub pending: usize,
    pub review: usize,
    pub lessons: Vec<LabLesson>,
    pub exercises: Vec<LabExercise>,
    pub last_activity: Option<i64>,
    /// Último documento abierto, para continuar.
    pub last_document: Option<i64>,
    pub favorite: bool,
}

impl Shelf {
    fn new(id: TechnologyId) -> Self {
        Self {
            id,
            documents: 0,
            learned: 0,
            in_progress: 0,
            pending: 0,
            review: 0,
            lessons: Vec::new(),
            exercises: Vec::new(),
            last_activity: None,
            last_document: None,
            favorite: false,
        }
    }

    pub fn lessons_done(&self) -> usize {
        self.lessons
            .iter()
            .filter(|lesson| lesson.status == LessonStatus::Completed)
            .count()
    }

    pub fn exercises_done(&self) -> usize {
        self.exercises
            .iter()
            .filter(|exercise| exercise.status == ExerciseStatus::Solved)
            .count()
    }

    pub fn has_lab(&self) -> bool {
        !self.lessons.is_empty() || !self.exercises.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.documents == 0 && !self.has_lab()
    }

    /// Documentos, lecciones y problemas terminados, y el total.
    pub fn progress(&self) -> (usize, usize) {
        (
            self.learned + self.lessons_done() + self.exercises_done(),
            self.documents + self.lessons.len() + self.exercises.len(),
        )
    }

    pub fn ratio(&self) -> f64 {
        let (done, total) = self.progress();
        if total == 0 {
            0.0
        } else {
            done as f64 / total as f64
        }
    }

    /// Siguiente problema por resolver; si están todos, el primero.
    pub fn next_exercise(&self) -> Option<&LabExercise> {
        self.exercises
            .iter()
            .find(|exercise| exercise.status != ExerciseStatus::Solved)
            .or(self.exercises.first())
    }
}

/// Estado completo de la biblioteca.
#[derive(Debug, Clone, Default)]
pub struct Library {
    /// Una entrada por tecnología, en el orden del registro.
    pub shelves: Vec<Shelf>,
    profiles: HashMap<i64, Profile>,
}

impl Library {
    /// Carga la biblioteca a partir de los documentos vivos del índice.
    pub fn load(database: &Database, documents: &[Document]) -> Result<Self, BasicError> {
        let connection = database.connection();
        let mut profiles: HashMap<i64, Profile> = HashMap::new();
        let mut statement =
            connection.prepare("SELECT document_id, kind, level FROM document_profiles")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            profiles.insert(
                row.get(0)?,
                Profile {
                    technologies: Vec::new(),
                    kind: ContentKind::parse(&row.get::<_, String>(1)?),
                    level: row
                        .get::<_, Option<String>>(2)?
                        .and_then(|value| Level::parse(&value)),
                },
            );
        }
        let mut statement = connection
            .prepare("SELECT document_id, technology, evidence FROM document_technologies")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let id = TechnologyId::parse(&row.get::<_, String>(1)?);
            let evidence = Evidence::parse(&row.get::<_, String>(2)?);
            if let (Some(id), Some(evidence)) = (id, evidence) {
                profiles
                    .entry(row.get(0)?)
                    .or_default()
                    .technologies
                    .push((id, evidence));
            }
        }
        for profile in profiles.values_mut() {
            profile.technologies.sort();
        }

        let mut statement = connection.prepare("SELECT technology FROM technology_favorites")?;
        let favorites = statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut shelves: Vec<Shelf> = TechnologyId::all().map(Shelf::new).collect();
        for shelf in &mut shelves {
            shelf.favorite = favorites.iter().any(|slug| slug == shelf.id.slug());
            load_lab(database, shelf)?;
        }
        for document in documents {
            let Some(profile) = profiles.get(&document.id) else {
                continue;
            };
            for (id, _) in &profile.technologies {
                add_document(&mut shelves[id.index()], document);
            }
        }
        Ok(Self { shelves, profiles })
    }

    pub fn shelf(&self, id: TechnologyId) -> Option<&Shelf> {
        self.shelves.get(id.index())
    }

    pub fn profile(&self, document_id: i64) -> Option<&Profile> {
        self.profiles.get(&document_id)
    }

    /// Tecnología principal de un documento.
    pub fn technology_of(&self, document_id: i64) -> Option<TechnologyId> {
        self.profile(document_id)?.technology()
    }

    pub fn belongs(&self, document_id: i64, id: TechnologyId) -> bool {
        self.profile(document_id)
            .is_some_and(|profile| profile.evidence(id).is_some())
    }
}

fn add_document(shelf: &mut Shelf, document: &Document) {
    shelf.documents += 1;
    match document.status {
        LearningStatus::Pending => shelf.pending += 1,
        LearningStatus::InProgress => shelf.in_progress += 1,
        LearningStatus::Learned => shelf.learned += 1,
        LearningStatus::NeedsReview => shelf.review += 1,
    }
    if document.last_opened_at.is_some() {
        shelf.last_activity = shelf.last_activity.max(document.last_opened_at);
        if shelf.last_activity == document.last_opened_at {
            shelf.last_document = Some(document.id);
        }
    }
}

/// Code Lab identifica sus lenguajes con el mismo slug que el registro.
fn load_lab(database: &Database, shelf: &mut Shelf) -> Result<(), BasicError> {
    for lesson in lab::list_lessons(database, shelf.id.slug())? {
        let progress = lab::lesson_progress(database, lesson.id)?;
        shelf.last_activity = shelf.last_activity.max(progress.last_opened_at);
        shelf.lessons.push(LabLesson {
            id: lesson.id,
            slug: lesson.slug,
            title: lesson.title,
            minutes: lesson.estimated_minutes,
            status: progress.status,
            last_opened_at: progress.last_opened_at,
        });
    }
    for exercise in lab::list_exercises(database, shelf.id.slug())? {
        let progress = lab::exercise_progress(database, exercise.id)?;
        shelf.last_activity = shelf.last_activity.max(progress.last_opened_at);
        shelf.exercises.push(LabExercise {
            id: exercise.id,
            slug: exercise.slug,
            title: exercise.title,
            topic: exercise.topic,
            difficulty: exercise.difficulty,
            status: progress.status,
            last_opened_at: progress.last_opened_at,
        });
    }
    Ok(())
}

/// Alterna una tecnología favorita y devuelve su estado final.
pub fn toggle_favorite(
    database: &Database,
    id: TechnologyId,
    now: i64,
) -> Result<bool, BasicError> {
    let connection = database.connection();
    let removed = connection.execute(
        "DELETE FROM technology_favorites WHERE technology = ?1",
        [id.slug()],
    )?;
    if removed > 0 {
        return Ok(false);
    }
    connection.execute(
        "INSERT INTO technology_favorites (technology, created_at) VALUES (?1, ?2)",
        params![id.slug(), now],
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    use crate::config::Config;
    use crate::infra::{catalog, index};
    use crate::paths::Paths;

    fn fixture() -> (TempDir, Config, Database) {
        let temp = TempDir::new().unwrap();
        let paths = Paths::from_dirs(
            temp.path(),
            &temp.path().join("config"),
            &temp.path().join("data"),
            &temp.path().join("state"),
            |_| None,
        );
        let mut config = Config::default_for(&paths);
        config.vault = temp.path().join("vault");
        for (path, body) in [
            (
                "development/javascript/README.md",
                "# Javascript\n\nTexto.\n",
            ),
            (
                "development/javascript/closures.md",
                "# Closures\n\nTexto.\n",
            ),
            ("tools/docker/README.md", "# Docker\n\nTexto.\n"),
            (
                "notas/varios.md",
                "# Varios\n\nHoy usé JavaScript y Docker.\n",
            ),
            (
                "notas/tipos.md",
                "---\ntechnology: rust\nlevel: avanzado\n---\n# Tipos\n",
            ),
        ] {
            let path = config.vault.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        }
        let mut database = Database::open_in_memory().unwrap();
        index::index_vault(&mut database, &config).unwrap();
        (temp, config, database)
    }

    fn load(database: &Database) -> Library {
        let documents = catalog::list_documents(database, None).unwrap();
        Library::load(database, &documents).unwrap()
    }

    fn count(library: &Library, name: &str) -> usize {
        library
            .shelf(TechnologyId::parse(name).unwrap())
            .unwrap()
            .documents
    }

    #[test]
    fn indexing_fills_the_shelves() {
        let (_temp, _config, database) = fixture();
        let library = load(&database);
        assert_eq!(count(&library, "javascript"), 2);
        assert_eq!(count(&library, "docker"), 1);
        assert_eq!(count(&library, "rust"), 1);
        assert_eq!(count(&library, "python"), 0);
        let note = catalog::document_by_path(&database, "notas/varios.md")
            .unwrap()
            .unwrap();
        assert_eq!(library.technology_of(note.id), None);
        let note = catalog::document_by_path(&database, "notas/tipos.md")
            .unwrap()
            .unwrap();
        let profile = library.profile(note.id).unwrap();
        assert_eq!(profile.level, Some(Level::Advanced));
        assert_eq!(profile.technologies[0].1, Evidence::Metadata);
    }

    #[test]
    fn manual_rules_apply_without_reindexing() {
        let (_temp, mut config, mut database) = fixture();
        config
            .technologies
            .paths
            .insert("notas/varios.md".into(), vec!["python".into()]);
        ensure(&mut database, &config.technologies).unwrap();
        assert_eq!(count(&load(&database), "python"), 1);
        config.technologies.paths.clear();
        ensure(&mut database, &config.technologies).unwrap();
        assert_eq!(count(&load(&database), "python"), 0);
    }

    #[test]
    fn progress_and_activity_follow_the_documents() {
        let (_temp, _config, database) = fixture();
        let id = catalog::document_by_path(&database, "development/javascript/closures.md")
            .unwrap()
            .unwrap()
            .id;
        catalog::record_visit(&database, id).unwrap();
        catalog::set_status(&database, id, LearningStatus::Learned).unwrap();
        let library = load(&database);
        let javascript = TechnologyId::parse("js").unwrap();
        let shelf = library.shelf(javascript).unwrap();
        assert_eq!(shelf.progress(), (1, 2));
        assert_eq!(shelf.last_document, Some(id));
        assert!(shelf.last_activity.is_some());
        assert!(toggle_favorite(&database, javascript, 1).unwrap());
        assert!(load(&database).shelf(javascript).unwrap().favorite);
        assert!(!toggle_favorite(&database, javascript, 1).unwrap());
    }

    #[test]
    fn code_lab_material_reaches_its_technology() {
        let (_temp, _config, mut database) = fixture();
        lab::seed_catalog(&mut database).unwrap();
        let library = load(&database);
        let csharp = library.shelf(TechnologyId::parse("c#").unwrap()).unwrap();
        assert_eq!(csharp.documents, 0);
        assert!(!csharp.lessons.is_empty() && !csharp.exercises.is_empty());
        assert!(csharp.next_exercise().is_some());
        let with_lab: Vec<&str> = library
            .shelves
            .iter()
            .filter(|shelf| shelf.has_lab())
            .map(|shelf| shelf.id.slug())
            .collect();
        assert_eq!(
            with_lab,
            [
                "ingles",
                "javascript",
                "typescript",
                "csharp",
                "cpp",
                "rust",
                "python",
                "java",
                "html-css",
                "sql",
                "linux"
            ]
        );
    }
}
