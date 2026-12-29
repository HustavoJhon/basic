//! Une el plan de estudios con lo que existe: documentos del vault,
//! lecciones y ejercicios de Code Lab, y su progreso.
//!
//! No guarda nada: el estado de una lección se deduce del estado de sus
//! documentos y ejercicios, así que nunca contradice al resto de pantallas.

use super::links::Links;
use super::{LessonKey, ModuleSpec, Stage, catalog};
use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::domain::{Document, LearningStatus};
use crate::technology::TechnologyId;
use crate::technology::classify::{ContentKind, is_landing, tokens};
use crate::technology::library::{LabExercise, LabLesson, Library};
use crate::typing::Writing;

/// Parte de las lecciones anteriores que hay que completar para abrir los
/// módulos avanzados y los proyectos.
const UNLOCK_PERCENT: usize = 60;
/// Parte de una etapa que hay que completar para dominarla.
const MASTERY_PERCENT: usize = 80;

/// Estado de una lección, siempre deducido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonState {
    /// Nada que la explique ni la practique todavía.
    Missing,
    Pending,
    InProgress,
    /// Explicación comprendida; falta demostrarlo en Code Lab.
    Practice,
    Completed,
}

impl LessonState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Missing => "sin contenido",
            Self::Pending => "pendiente",
            Self::InProgress => "en curso",
            Self::Practice => "falta practicar",
            Self::Completed => "completada",
        }
    }
}

/// De dónde sale el contenido de una lección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// Tiene explicación: documento, sección o lección de Code Lab.
    Explained,
    /// Solo ejercicios: falta escribir la explicación.
    PracticeOnly,
    Missing,
}

/// Documento asociado a una lección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub document: i64,
    pub kind: ContentKind,
    /// Forma parte de la explicación; el resto es material de apoyo.
    pub primary: bool,
    /// La asociación la fijó el usuario.
    pub manual: bool,
    /// Encabezado que explica la lección dentro de un documento más amplio.
    pub section: Option<String>,
    pub empty: bool,
    pub status: LearningStatus,
}

/// Lección con todo lo que hay para estudiarla.
#[derive(Debug, Clone)]
pub struct Lesson {
    pub key: LessonKey,
    pub readings: Vec<Reading>,
    /// Lección de Code Lab con cuestionario.
    pub quiz: Option<LabLesson>,
    /// Ejercicios de fácil a difícil.
    pub exercises: Vec<LabExercise>,
    /// Frases ya copiadas y ya traducidas de memoria.
    pub copied: bool,
    pub recalled: bool,
    pub state: LessonState,
    /// Tiene un repaso marcado o vencido.
    pub review: bool,
    pub last_activity: Option<i64>,
}

impl Lesson {
    pub fn availability(&self) -> Availability {
        if self.quiz.is_some() || self.readings.iter().any(|reading| !reading.empty) {
            Availability::Explained
        } else if self.exercises.is_empty() {
            Availability::Missing
        } else {
            Availability::PracticeOnly
        }
    }

    pub fn is_available(&self) -> bool {
        self.state != LessonState::Missing
    }

    /// Sección de otro documento que la explica, si no tiene uno propio.
    pub fn section(&self) -> Option<&Reading> {
        self.readings
            .iter()
            .find(|reading| reading.section.is_some())
    }

    pub fn solved(&self) -> usize {
        self.exercises
            .iter()
            .filter(|exercise| exercise.status == ExerciseStatus::Solved)
            .count()
    }

    /// Ejercicios que hay que resolver para completarla: todos los fáciles
    /// o, si no hay, uno cualquiera. Los demás suman dominio.
    pub fn practice_left(&self) -> usize {
        let solved = |exercise: &&LabExercise| exercise.status == ExerciseStatus::Solved;
        let easy: Vec<&LabExercise> = self
            .exercises
            .iter()
            .filter(|exercise| exercise.difficulty == Difficulty::Easy)
            .collect();
        if easy.is_empty() {
            usize::from(!self.exercises.is_empty() && self.solved() == 0)
        } else {
            easy.len() - easy.iter().copied().filter(solved).count()
        }
    }

    /// Falta copiar sus frases. Traducirlas de memoria suma dominio, pero no
    /// se exige.
    pub fn writing_left(&self) -> bool {
        !self.key.spec().phrases.is_empty() && !self.copied
    }

    /// Siguiente ejercicio sin resolver que ya se puede intentar.
    pub fn next_exercise(&self) -> Option<&LabExercise> {
        self.exercises.iter().find(|exercise| {
            exercise.status != ExerciseStatus::Solved && self.requires(exercise).is_none()
        })
    }

    /// Dificultad que hay que resolver antes de este ejercicio. Los medios
    /// piden uno fácil y los difíciles, uno del nivel anterior.
    pub fn requires(&self, exercise: &LabExercise) -> Option<Difficulty> {
        if exercise.status != ExerciseStatus::NotStarted {
            return None;
        }
        let before: &[Difficulty] = match exercise.difficulty {
            Difficulty::Easy => &[],
            Difficulty::Medium => &[Difficulty::Easy],
            Difficulty::Hard => &[Difficulty::Medium, Difficulty::Easy],
        };
        let previous = before.iter().find(|difficulty| {
            self.exercises
                .iter()
                .any(|other| other.difficulty == **difficulty)
        })?;
        let cleared = self
            .exercises
            .iter()
            .any(|other| other.difficulty == *previous && other.status == ExerciseStatus::Solved);
        (!cleared).then_some(*previous)
    }

    fn explained(&self) -> bool {
        self.availability() == Availability::Explained
    }
}

/// Módulo con sus lecciones.
#[derive(Debug, Clone)]
pub struct Module {
    pub spec: &'static ModuleSpec,
    pub lessons: Vec<Lesson>,
    /// Lecciones anteriores que faltan para abrirlo; 0 si está abierto.
    pub missing_before: usize,
}

impl Module {
    pub fn locked(&self) -> bool {
        self.missing_before > 0
    }

    /// Lecciones completadas y disponibles.
    pub fn progress(&self) -> (usize, usize) {
        count(self.lessons.iter())
    }
}

/// Nivel de dominio de una tecnología.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mastery {
    None,
    Started,
    Reached(Stage),
    Complete,
}

impl Mastery {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "sin empezar",
            Self::Started => "iniciado",
            Self::Reached(stage) => stage.label(),
            Self::Complete => "completo",
        }
    }
}

/// Ruta de una tecnología lista para mostrarse.
#[derive(Debug, Clone)]
pub struct Route {
    pub id: TechnologyId,
    pub modules: Vec<Module>,
    /// Documentos de la tecnología que no corresponden a ninguna lección.
    pub unplaced: Vec<i64>,
}

fn count<'a>(lessons: impl Iterator<Item = &'a Lesson>) -> (usize, usize) {
    lessons.fold((0, 0), |(done, total), lesson| {
        (
            done + usize::from(lesson.state == LessonState::Completed),
            total + usize::from(lesson.is_available()),
        )
    })
}

impl Route {
    /// Construye la ruta. `headings` devuelve los encabezados de un
    /// documento y solo se consulta para los que explican varias lecciones.
    pub fn build(
        id: TechnologyId,
        documents: &[Document],
        library: &Library,
        links: &Links,
        now: i64,
        headings: &mut dyn FnMut(&Document) -> Vec<String>,
    ) -> Self {
        let mut placed: Vec<(LessonKey, Reading, &Document)> = Vec::new();
        let mut unplaced = Vec::new();
        for document in documents {
            let link = links.lesson(document.id, id);
            if link.is_none() && !library.belongs(document.id, id) {
                continue;
            }
            let key = match link {
                Some(fixed) => fixed,
                None => assign(id, &document.path, &document.title),
            };
            let Some(key) = key else {
                unplaced.push(document.id);
                continue;
            };
            let reading = Reading {
                document: document.id,
                kind: library
                    .profile(document.id)
                    .map(|profile| profile.kind)
                    .unwrap_or_default(),
                primary: false,
                manual: link.is_some(),
                section: None,
                empty: document.is_stub,
                status: document.status,
            };
            placed.push((key, reading, document));
        }
        let shelf = library.shelf(id);
        let mut modules: Vec<Module> = catalog::modules(id)
            .iter()
            .map(|spec| Module {
                spec,
                lessons: Vec::new(),
                missing_before: 0,
            })
            .collect();
        for key in LessonKey::all(id) {
            let spec = key.spec();
            let mut own: Vec<(Reading, &Document)> = placed
                .iter()
                .filter(|(other, _, _)| *other == key)
                .map(|(_, reading, document)| (reading.clone(), *document))
                .collect();
            let best = own
                .iter()
                .filter(|(reading, _)| !reading.empty)
                .map(|(reading, _)| explanation_rank(reading.kind))
                .min();
            // Un ejercicio o un proyecto no sustituyen a la explicación: si
            // hay una sección que lo explica, esa manda.
            let section = match (spec.within, best) {
                (Some((host, heading)), None | Some(2..)) => {
                    find_section(id, host, heading, &placed, headings)
                }
                _ => None,
            };
            for (reading, _) in &mut own {
                reading.primary = section.is_none()
                    && !reading.empty
                    && Some(explanation_rank(reading.kind)) == best;
            }
            own.sort_by_key(|(reading, document)| {
                (
                    !reading.primary,
                    explanation_rank(reading.kind),
                    // La explicación más completa abre la lección.
                    std::cmp::Reverse(document.word_count),
                    document.path.to_lowercase(),
                )
            });
            let understood_section = links.section_understood(key);
            if let Some((mut reading, document)) = section {
                reading.status = if understood_section {
                    LearningStatus::Learned
                } else {
                    LearningStatus::Pending
                };
                own.insert(0, (reading, document));
            }

            let quiz = spec.lab.and_then(|slug| {
                let lessons = &shelf?.lessons;
                lessons.iter().find(|lesson| lesson.slug == slug).cloned()
            });
            let mut exercises: Vec<LabExercise> = shelf
                .map(|shelf| {
                    spec.practice
                        .iter()
                        .filter_map(|slug| shelf.exercises.iter().find(|item| item.slug == *slug))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            exercises.sort_by_key(|exercise| difficulty_rank(exercise.difficulty));

            let opened = own
                .iter()
                .filter(|(reading, _)| reading.section.is_none())
                .filter_map(|(_, document)| document.last_opened_at)
                .chain(quiz.iter().filter_map(|quiz| quiz.last_opened_at))
                .chain(exercises.iter().filter_map(|item| item.last_opened_at))
                .max();
            let review = own.iter().any(|(reading, document)| {
                reading.section.is_none()
                    && (reading.status == LearningStatus::NeedsReview
                        || document.review_due_at.is_some_and(|due| due <= now))
            }) || quiz
                .as_ref()
                .is_some_and(|quiz| quiz.status == LessonStatus::NeedsReview);
            let mut lesson = Lesson {
                key,
                readings: own.into_iter().map(|(reading, _)| reading).collect(),
                quiz,
                exercises,
                copied: links.written(key, Writing::Copy),
                recalled: links.written(key, Writing::Recall),
                state: LessonState::Missing,
                review,
                last_activity: opened,
            };
            lesson.state = state_of(&lesson);
            modules[key.module_index()].lessons.push(lesson);
        }
        lock(&mut modules);
        Self {
            id,
            modules,
            unplaced,
        }
    }

    pub fn lessons(&self) -> impl Iterator<Item = &Lesson> {
        self.modules.iter().flat_map(|module| &module.lessons)
    }

    pub fn lesson(&self, key: LessonKey) -> Option<&Lesson> {
        self.lessons().find(|lesson| lesson.key == key)
    }

    pub fn module_of(&self, key: LessonKey) -> Option<&Module> {
        self.modules.get(key.module_index())
    }

    /// Lecciones completadas y disponibles.
    pub fn progress(&self) -> (usize, usize) {
        count(self.lessons())
    }

    pub fn ratio(&self) -> f64 {
        let (done, total) = self.progress();
        if total == 0 {
            0.0
        } else {
            done as f64 / total as f64
        }
    }

    /// Lecciones sin nada que las explique.
    pub fn missing(&self) -> usize {
        self.lessons().filter(|lesson| !lesson.explained()).count()
    }

    pub fn modules_done(&self) -> (usize, usize) {
        self.modules
            .iter()
            .map(Module::progress)
            .filter(|(_, total)| *total > 0)
            .fold((0, 0), |(done, all), (completed, total)| {
                (done + usize::from(completed == total), all + 1)
            })
    }

    pub fn exercises(&self) -> (usize, usize) {
        self.lessons().fold((0, 0), |(done, total), lesson| {
            (done + lesson.solved(), total + lesson.exercises.len())
        })
    }

    pub fn reviews(&self) -> usize {
        self.lessons().filter(|lesson| lesson.review).count()
    }

    /// Lección recomendada: la última que quedó a medias o, si no hay, la
    /// primera por estudiar de un módulo abierto.
    pub fn next(&self) -> Option<&Lesson> {
        self.lessons()
            .filter(|lesson| {
                matches!(
                    lesson.state,
                    LessonState::InProgress | LessonState::Practice
                )
            })
            .max_by_key(|lesson| (lesson.last_activity, std::cmp::Reverse(lesson.key.number())))
            .or_else(|| {
                self.modules
                    .iter()
                    .filter(|module| !module.locked())
                    .flat_map(|module| &module.lessons)
                    .find(|lesson| lesson.state == LessonState::Pending)
            })
    }

    /// Siguiente lección con contenido después de `key`.
    pub fn after(&self, key: LessonKey) -> Option<&Lesson> {
        self.lessons()
            .skip_while(|lesson| lesson.key != key)
            .skip(1)
            .find(|lesson| lesson.is_available())
    }

    pub fn lesson_of_document(&self, document: i64) -> Option<LessonKey> {
        self.lessons()
            .find(|lesson| {
                lesson
                    .readings
                    .iter()
                    .any(|reading| reading.document == document && reading.section.is_none())
            })
            .map(|lesson| lesson.key)
    }

    pub fn lesson_of_exercise(&self, exercise: i64) -> Option<LessonKey> {
        self.lessons()
            .find(|lesson| lesson.exercises.iter().any(|item| item.id == exercise))
            .map(|lesson| lesson.key)
    }

    pub fn lesson_of_quiz(&self, quiz: i64) -> Option<LessonKey> {
        self.lessons()
            .find(|lesson| lesson.quiz.as_ref().is_some_and(|item| item.id == quiz))
            .map(|lesson| lesson.key)
    }

    /// Dominio: la última etapa superada sin dejar atrás ninguna anterior.
    pub fn mastery(&self) -> Mastery {
        let (done, total) = self.progress();
        if total > 0 && done == total {
            return Mastery::Complete;
        }
        let mut reached = if self
            .lessons()
            .any(|lesson| !matches!(lesson.state, LessonState::Missing | LessonState::Pending))
        {
            Mastery::Started
        } else {
            Mastery::None
        };
        for stage in Stage::ALL {
            let lessons = self
                .modules
                .iter()
                .filter(|module| module.spec.stage == stage)
                .flat_map(|module| &module.lessons);
            let (done, total) = count(lessons);
            if total == 0 {
                continue;
            }
            if done * 100 < total * MASTERY_PERCENT {
                break;
            }
            reached = Mastery::Reached(stage);
        }
        reached
    }
}

fn difficulty_rank(difficulty: Difficulty) -> usize {
    Difficulty::ALL
        .iter()
        .position(|other| *other == difficulty)
        .unwrap_or(0)
}

/// Qué tipo de documento explica mejor una lección.
fn explanation_rank(kind: ContentKind) -> u8 {
    match kind {
        ContentKind::Document => 0,
        ContentKind::Course => 1,
        ContentKind::Reference => 2,
        ContentKind::Exercise => 3,
        ContentKind::Project => 4,
    }
}

fn state_of(lesson: &Lesson) -> LessonState {
    if lesson.availability() == Availability::Missing {
        return LessonState::Missing;
    }
    let explained = lesson
        .readings
        .iter()
        .filter(|reading| reading.primary || reading.section.is_some())
        .all(|reading| {
            matches!(
                reading.status,
                LearningStatus::Learned | LearningStatus::NeedsReview
            )
        })
        && lesson
            .quiz
            .as_ref()
            .is_none_or(|quiz| quiz.status == LessonStatus::Completed);
    if explained && lesson.practice_left() == 0 && !lesson.writing_left() {
        return LessonState::Completed;
    }
    if explained && lesson.explained() {
        return LessonState::Practice;
    }
    let started = lesson
        .readings
        .iter()
        .any(|reading| !reading.empty && reading.status != LearningStatus::Pending)
        || lesson
            .quiz
            .as_ref()
            .is_some_and(|quiz| quiz.status != LessonStatus::NotStarted)
        || lesson
            .exercises
            .iter()
            .any(|exercise| exercise.status != ExerciseStatus::NotStarted)
        || lesson.copied
        || lesson.recalled;
    if started {
        LessonState::InProgress
    } else {
        LessonState::Pending
    }
}

/// Los módulos avanzados y los proyectos esperan a que se complete buena
/// parte de lo anterior. Abrir una lección no cuenta: hay que completarla.
fn lock(modules: &mut [Module]) {
    let mut done = 0;
    let mut total = 0;
    let mut stage_done = 0;
    let mut stage_total = 0;
    let mut stage = None;
    for module in modules {
        if stage != Some(module.spec.stage) {
            done += stage_done;
            total += stage_total;
            (stage_done, stage_total) = (0, 0);
            stage = Some(module.spec.stage);
        }
        if module.spec.stage >= Stage::Advanced {
            module.missing_before = (total * UNLOCK_PERCENT).div_ceil(100).saturating_sub(done);
        }
        let (completed, available) = module.progress();
        stage_done += completed;
        stage_total += available;
    }
}

/// Busca en los documentos de `host` un encabezado que contenga `heading`.
fn find_section<'a>(
    id: TechnologyId,
    host: &str,
    heading: &str,
    placed: &[(LessonKey, Reading, &'a Document)],
    headings: &mut dyn FnMut(&Document) -> Vec<String>,
) -> Option<(Reading, &'a Document)> {
    let host = LessonKey::find(id, host)?;
    let wanted = tokens(heading);
    placed
        .iter()
        .filter(|(key, reading, _)| *key == host && !reading.empty)
        .find_map(|(_, reading, document)| {
            let title = headings(document)
                .into_iter()
                // El título nombra el documento entero, no una sección.
                .find(|title| *title != document.title && contains(&tokens(title), &wanted))?;
            Some((
                Reading {
                    section: Some(title),
                    primary: true,
                    manual: false,
                    ..reading.clone()
                },
                *document,
            ))
        })
}

fn contains(words: &[String], phrase: &[String]) -> bool {
    !phrase.is_empty() && words.windows(phrase.len()).any(|window| window == phrase)
}

/// Lección a la que corresponde un documento por su nombre y su carpeta.
///
/// El propio nombre pesa más que las carpetas que lo contienen, y una frase
/// larga más que una corta. La portada de la tecnología es la introducción.
pub fn assign(id: TechnologyId, path: &str, title: &str) -> Option<LessonKey> {
    let lower = path.to_lowercase();
    let mut parts: Vec<&str> = path.split('/').collect();
    let file = parts.pop().unwrap_or("");
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let index = stem.eq_ignore_ascii_case("readme") || stem.eq_ignore_ascii_case("index");
    let leaf = if index {
        parts.pop().unwrap_or("")
    } else {
        stem
    };
    let own = [tokens(title), tokens(leaf)];
    let folders: Vec<Vec<String>> = parts.iter().map(|folder| tokens(folder)).collect();

    let mut best: Option<((u8, usize), LessonKey)> = None;
    for key in LessonKey::all(id) {
        for source in key.spec().sources {
            let score = if source.contains('/') {
                lower
                    .ends_with(&source.to_lowercase())
                    .then_some((4, source.len()))
            } else {
                let phrase = tokens(source);
                if own.iter().any(|words| contains(words, &phrase)) {
                    Some((3, phrase.len()))
                } else if folders.iter().any(|words| contains(words, &phrase)) {
                    Some((1, phrase.len()))
                } else {
                    None
                }
            };
            if let Some(score) = score
                && best.is_none_or(|(other, _)| score > other)
            {
                best = Some((score, key));
            }
        }
    }
    match best {
        Some(((place, _), key)) if place >= 3 => Some(key),
        _ if is_landing(path, id) => LessonKey::all(id).next(),
        other => other.map(|(_, key)| key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::sqlite::Database;
    use crate::route::links;

    fn technology(name: &str) -> TechnologyId {
        TechnologyId::parse(name).unwrap()
    }

    fn slug(technology_name: &str, path: &str, title: &str) -> Option<&'static str> {
        assign(technology(technology_name), path, title).map(|key| key.spec().slug)
    }

    #[test]
    fn documents_go_to_the_lesson_they_are_about() {
        for (id, path, title, expected) in [
            (
                "js",
                "development/javascript/README.md",
                "Javascript",
                "que-es",
            ),
            (
                "js",
                "development/javascript/1 Fundamentals/1 variables/const/readme.md",
                "Constante - Const",
                "const",
            ),
            (
                "js",
                "development/javascript/1 Fundamentals/1 variables/readme.md",
                "Variables",
                "variables",
            ),
            (
                "js",
                "development/javascript/1 Fundamentals/3 Compuestos/Arreglos/readme.md",
                "Arreglos",
                "arreglos",
            ),
            (
                "js",
                "development/javascript/3 Control Structure/1 Operadores/README.md",
                "1 Operadores",
                "operadores",
            ),
            (
                "js",
                "development/javascript/3 Control Structure/7 Objetos Literales/readme.md",
                "Objetos literales",
                "objetos-literales",
            ),
            (
                "js",
                "development/javascript/3 Control Structure/8 Parametrso REST & Operadores Spread/readme.md",
                "Parámetros rest y operador spread",
                "rest-spread",
            ),
            (
                "js",
                "development/javascript/etc/4 Clases Core y Modulos de JavaScript/readme.md",
                "4 Clases Core y Modulos de JavaScript",
                "core",
            ),
            (
                "git",
                "tools/git/ramas_y_flujo.md",
                "Ramas y flujo de trabajo",
                "ramas-flujo",
            ),
            (
                "git",
                "resources/platzi/git github/Curso de Git y Github/README.md",
                "Curso de Git y GitHub",
                "que-es-git",
            ),
            (
                "linux",
                "linux/command/README.md",
                "Comandos para GNU/Linux",
                "comandos",
            ),
            (
                "linux",
                "linux/security/README.md",
                "Seguridad en Linux",
                "seguridad",
            ),
            ("docker", "tools/docker/README.md", "Docker", "conceptos"),
            (
                "docker",
                "resources/platzi/docker/README.md",
                "Docker (Platzi)",
                "areas",
            ),
            (
                "arquitectura",
                "arquitecture/patrones_diseno.md",
                "Patrones de diseño",
                "patrones",
            ),
            (
                "api",
                "development/api/what_is.md",
                "API (Application Programming Interface)",
                "que-es",
            ),
        ] {
            assert_eq!(slug(id, path, title), Some(expected), "{path}");
        }
    }

    #[test]
    fn an_unrelated_document_stays_out_of_the_route() {
        assert_eq!(
            slug("js", "development/javascript/chuleta.md", "Chuleta"),
            None
        );
        // «contiene» no es «trata de»: hace falta la palabra completa.
        assert_eq!(slug("js", "notas/letra.md", "Letra pequeña"), None);
    }

    fn document(id: i64, path: &str, title: &str, words: i64) -> Document {
        Document {
            id,
            path: path.into(),
            title: title.into(),
            category: "development".into(),
            subcategory: None,
            kind: "note".into(),
            size_bytes: 1,
            word_count: words,
            reading_minutes: 1,
            excerpt: String::new(),
            is_stub: words == 0,
            missing_at: None,
            indexed_at: 0,
            status: LearningStatus::Pending,
            last_opened_at: None,
            review_due_at: None,
            favorite: false,
        }
    }

    struct Fixture {
        database: Database,
        documents: Vec<Document>,
        headings: Vec<&'static str>,
    }

    impl Fixture {
        fn new(documents: Vec<Document>) -> Self {
            let database = Database::open_in_memory().unwrap();
            for document in &documents {
                database
                    .connection()
                    .execute(
                        "INSERT INTO documents
                         (id, path, title, category, kind, size_bytes, mtime_ns, indexed_at)
                         VALUES (?1, ?2, ?3, 'development', 'note', 1, 0, 0)",
                        rusqlite::params![document.id, document.path, document.title],
                    )
                    .unwrap();
                database
                    .connection()
                    .execute(
                        "INSERT INTO document_technologies (document_id, technology, evidence)
                         VALUES (?1, 'javascript', 'folder')",
                        [document.id],
                    )
                    .unwrap();
            }
            Self {
                database,
                documents,
                headings: Vec::new(),
            }
        }

        fn route(&self) -> Route {
            let library = Library::load(&self.database, &self.documents).unwrap();
            let links = Links::load(&self.database).unwrap();
            Route::build(
                technology("js"),
                &self.documents,
                &library,
                &links,
                0,
                &mut |_| self.headings.iter().map(ToString::to_string).collect(),
            )
        }

        fn state(&self, slug: &str) -> LessonState {
            self.route().lesson(key(slug)).unwrap().state
        }
    }

    fn key(slug: &str) -> LessonKey {
        LessonKey::find(technology("js"), slug).unwrap()
    }

    #[test]
    fn a_route_without_documents_does_not_pretend_to_have_content() {
        let route = Fixture::new(Vec::new()).route();
        assert_eq!(route.progress(), (0, 0));
        assert_eq!(route.missing(), route.lessons().count());
        assert!(route.next().is_none());
        assert_eq!(route.mastery(), Mastery::None);
        assert!(route.modules.iter().all(|module| !module.locked()));
    }

    #[test]
    fn a_lesson_follows_the_state_of_its_documents() {
        let mut fixture = Fixture::new(vec![
            document(1, "development/javascript/let/readme.md", "let", 90),
            document(
                2,
                "development/javascript/objetos literales.md",
                "Objetos literales",
                90,
            ),
        ]);
        assert_eq!(fixture.state("let"), LessonState::Pending);
        fixture.documents[0].status = LearningStatus::InProgress;
        assert_eq!(fixture.state("let"), LessonState::InProgress);
        assert_eq!(fixture.route().next().unwrap().key, key("let"));
        fixture.documents[0].status = LearningStatus::Learned;
        assert_eq!(fixture.state("let"), LessonState::Completed);
        assert_eq!(fixture.route().progress(), (1, 2));
        assert_eq!(
            fixture.route().next().unwrap().key,
            key("objetos-literales")
        );
        // Un repaso pendiente no deshace lo completado.
        fixture.documents[0].status = LearningStatus::NeedsReview;
        assert_eq!(fixture.state("let"), LessonState::Completed);
        assert_eq!(fixture.route().reviews(), 1);
    }

    #[test]
    fn a_section_has_its_own_progress_and_must_exist() {
        let path = "development/javascript/funciones.md";
        let mut fixture = Fixture::new(vec![document(1, path, "Funciones", 200)]);
        assert_eq!(fixture.state("closures"), LessonState::Missing);

        fixture.headings = vec!["Funciones", "Scope y closures"];
        let route = fixture.route();
        let closures = route.lesson(key("closures")).unwrap();
        assert_eq!(
            closures.section().unwrap().section.as_deref(),
            Some("Scope y closures")
        );
        assert_eq!(closures.state, LessonState::Pending);
        assert_eq!(route.lesson_of_document(1), Some(key("funciones")));
        // No hay encabezado de recursividad: no se da por explicada.
        assert_eq!(fixture.state("recursividad"), LessonState::Missing);

        // Aprender el documento no completa sus secciones por arrastre.
        fixture.documents[0].status = LearningStatus::Learned;
        assert_eq!(fixture.state("funciones"), LessonState::Completed);
        assert_eq!(fixture.state("closures"), LessonState::Pending);
        links::mark_section(&fixture.database, key("closures"), true, 1).unwrap();
        assert_eq!(fixture.state("closures"), LessonState::Completed);
        links::mark_section(&fixture.database, key("closures"), false, 1).unwrap();
        assert_eq!(fixture.state("closures"), LessonState::Pending);
    }

    #[test]
    fn manual_associations_win_and_can_be_undone() {
        let fixture = Fixture::new(vec![document(
            1,
            "development/javascript/let/readme.md",
            "let",
            90,
        )]);
        let js = technology("js");
        links::assign(&fixture.database, 1, js, Some(key("dom")), 1).unwrap();
        let route = fixture.route();
        assert_eq!(route.lesson_of_document(1), Some(key("dom")));
        assert!(route.lesson(key("dom")).unwrap().readings[0].manual);

        links::assign(&fixture.database, 1, js, None, 2).unwrap();
        assert_eq!(fixture.route().unplaced, [1]);

        links::unassign(&fixture.database, 1, js).unwrap();
        assert_eq!(fixture.route().lesson_of_document(1), Some(key("let")));
    }

    #[test]
    fn frontmatter_places_a_document_in_a_lesson() {
        let fixture = Fixture::new(vec![document(1, "notas/apuntes.md", "Apuntes", 90)]);
        assert_eq!(fixture.route().unplaced, [1]);
        fixture
            .database
            .connection()
            .execute(
                "INSERT INTO document_metadata VALUES (1, 'lesson', 'js/eventos, rust/no-existe')",
                [],
            )
            .unwrap();
        assert_eq!(fixture.route().lesson_of_document(1), Some(key("eventos")));
    }

    #[test]
    fn advanced_modules_open_by_completing_not_by_opening() {
        let mut fixture = Fixture::new(vec![
            document(1, "development/javascript/let/readme.md", "let", 90),
            document(
                2,
                "development/javascript/objetos literales.md",
                "Objetos literales",
                90,
            ),
            document(
                3,
                "development/javascript/clases core.md",
                "Clases core",
                90,
            ),
        ]);
        let locked = |fixture: &Fixture| {
            fixture
                .route()
                .module_of(key("core"))
                .unwrap()
                .missing_before
        };
        assert_eq!(locked(&fixture), 2);
        for document in &mut fixture.documents {
            document.status = LearningStatus::InProgress;
        }
        assert_eq!(locked(&fixture), 2);
        fixture.documents[0].status = LearningStatus::Learned;
        fixture.documents[1].status = LearningStatus::Learned;
        assert_eq!(locked(&fixture), 0);
    }

    #[test]
    fn mastery_is_the_last_stage_without_gaps() {
        let mut fixture = Fixture::new(vec![
            document(1, "development/javascript/let/readme.md", "let", 90),
            document(
                2,
                "development/javascript/objetos literales.md",
                "Objetos literales",
                90,
            ),
        ]);
        fixture.documents[1].status = LearningStatus::Learned;
        assert_eq!(fixture.route().mastery(), Mastery::Started);
        fixture.documents[1].status = LearningStatus::Pending;
        fixture.documents[0].status = LearningStatus::Learned;
        assert_eq!(
            fixture.route().mastery(),
            Mastery::Reached(Stage::Fundamentals)
        );
        fixture.documents[1].status = LearningStatus::Learned;
        assert_eq!(fixture.route().mastery(), Mastery::Complete);
    }

    #[test]
    fn practice_completes_a_lesson_and_orders_the_difficulty() {
        let exercise = |id, difficulty, status| LabExercise {
            id,
            slug: String::new(),
            title: String::new(),
            topic: String::new(),
            difficulty,
            status,
            last_opened_at: None,
        };
        let mut lesson = Lesson {
            key: key("ciclos"),
            readings: vec![Reading {
                document: 1,
                kind: ContentKind::Document,
                primary: true,
                manual: false,
                section: None,
                empty: false,
                status: LearningStatus::Learned,
            }],
            quiz: None,
            exercises: vec![
                exercise(1, Difficulty::Easy, ExerciseStatus::NotStarted),
                exercise(2, Difficulty::Medium, ExerciseStatus::NotStarted),
                exercise(3, Difficulty::Hard, ExerciseStatus::NotStarted),
            ],
            copied: false,
            recalled: false,
            state: LessonState::Missing,
            review: false,
            last_activity: None,
        };
        assert_eq!(state_of(&lesson), LessonState::Practice);
        assert_eq!(lesson.next_exercise().unwrap().id, 1);
        assert_eq!(
            lesson.requires(&lesson.exercises[1]),
            Some(Difficulty::Easy)
        );
        assert_eq!(
            lesson.requires(&lesson.exercises[2]),
            Some(Difficulty::Medium)
        );

        // Abrirlo o fallarlo no basta.
        lesson.exercises[0].status = ExerciseStatus::Attempted;
        assert_eq!(state_of(&lesson), LessonState::Practice);
        assert!(lesson.requires(&lesson.exercises[1]).is_some());

        lesson.exercises[0].status = ExerciseStatus::Solved;
        assert_eq!(state_of(&lesson), LessonState::Completed);
        assert_eq!(lesson.next_exercise().unwrap().id, 2);
        // Practicar sin haber leído tampoco la completa.
        lesson.readings[0].status = LearningStatus::Pending;
        assert_eq!(state_of(&lesson), LessonState::InProgress);
    }
}
