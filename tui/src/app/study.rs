//! Estudiar una lección: leer, comprender, practicar, evaluar y seguir.
//!
//! La ruta dice qué hay en cada lección y en qué estado está; aquí viven las
//! acciones. Ninguna guarda un estado propio de la lección: se marca el
//! documento, se resuelve el ejercicio, y la ruta se vuelve a deducir.

use std::collections::HashSet;
use std::fs;
use std::time::{Duration, Instant};

use super::{App, QuickTarget, Screen};
use crate::code_lab::app::CodeLabService;
use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::domain::LearningStatus;
use crate::error::BasicError;
use crate::infra::{catalog, markdown};
use crate::route::{Lesson, LessonKey, LessonState, Mastery, Reading, Route, links};
use crate::technology::TechnologyId;
use crate::technology::classify::tokens;
use crate::typing::Writing;

/// Pausa a partir de la que se deja de contar tiempo en Code Lab.
const IDLE: Duration = Duration::from_secs(120);

/// Qué aporta una parte de la explicación, según su encabezado real.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facet {
    Concepts,
    Syntax,
    Examples,
    Mistakes,
    Summary,
}

impl Facet {
    const ALL: [(Self, &'static [&'static str]); 5] = [
        (
            Self::Concepts,
            &["concepto", "conceptos", "definicion", "que es", "que son"],
        ),
        (Self::Syntax, &["sintaxis", "forma basica"]),
        (Self::Examples, &["ejemplo", "ejemplos"]),
        (
            Self::Mistakes,
            &["errores", "error comun", "problemas comunes", "cuidado"],
        ),
        (
            Self::Summary,
            &["resumen", "conclusion", "conclusiones", "puntos clave"],
        ),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Concepts => "conceptos",
            Self::Syntax => "sintaxis",
            Self::Examples => "ejemplos",
            Self::Mistakes => "errores frecuentes",
            Self::Summary => "resumen",
        }
    }

    fn of(heading: &str) -> Option<Self> {
        let words = tokens(heading);
        Self::ALL
            .iter()
            .find(|(_, phrases)| {
                phrases.iter().any(|phrase| {
                    let phrase = tokens(phrase);
                    words.windows(phrase.len()).any(|window| window == phrase)
                })
            })
            .map(|(facet, _)| *facet)
    }
}

/// Elemento de una lección que se puede abrir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudyStep {
    Reading {
        document: i64,
        section: Option<String>,
    },
    /// Parte de la explicación principal.
    Part {
        document: i64,
        heading: String,
        facet: Facet,
    },
    Quiz(i64),
    Exercise(i64),
    /// Escribir las frases de la lección, sin límite de tiempo.
    Write(Writing),
    /// Repaso opcional con repetición espaciada.
    Review,
}

/// Estado de la pantalla de una lección.
#[derive(Debug, Default)]
pub struct StudyState {
    pub key: Option<LessonKey>,
    pub steps: Vec<StudyStep>,
    pub selected: usize,
    /// Explicación principal, tal como está en el vault.
    pub body: String,
}

/// Qué falta para completar una lección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LessonNext {
    /// Explicación sin abrir.
    Read(i64, Option<String>),
    /// Abierta, pero sin marcar como comprendida.
    Understand(i64, Option<String>),
    Quiz(i64),
    Exercise(i64),
    Write(Writing),
    Done,
}

/// Repaso limitado a una lección.
#[derive(Debug)]
pub struct ReviewScope {
    pub key: LessonKey,
    /// Ya calificados en esta ronda.
    pub(super) done: HashSet<i64>,
}

/// Tiempo real en un ejercicio o en un cuestionario.
#[derive(Debug, Default)]
pub struct LabClock {
    last: Option<Instant>,
    pending: Duration,
}

/// Resumen de una tecnología para la pantalla de progreso.
#[derive(Debug, Clone)]
pub struct TechnologyProgress {
    pub id: TechnologyId,
    pub modules: (usize, usize),
    pub lessons: (usize, usize),
    pub exercises: (usize, usize),
    pub mastery: Mastery,
    /// Concentración con el pomodoro sobre sus documentos.
    pub focus_seconds: i64,
    pub lab_seconds: i64,
    pub reviews: usize,
    pub last_activity: Option<i64>,
}

/// Qué hacer con un documento respecto a la ruta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkChoice {
    /// Lo decide el nombre y la carpeta del documento.
    Automatic,
    /// Fuera de la ruta: solo aparece como material.
    Outside,
    Lesson(LessonKey),
}

#[derive(Debug, Clone)]
pub struct LinkOption {
    pub label: String,
    pub detail: String,
    pub document: i64,
    pub choice: LinkChoice,
}

/// Selector para asociar un documento con una lección.
#[derive(Debug)]
pub struct LinkPicker {
    pub title: String,
    pub technology: TechnologyId,
    pub options: Vec<LinkOption>,
    pub query: String,
    pub selected: usize,
}

impl LinkPicker {
    pub fn visible(&self) -> Vec<&LinkOption> {
        let words = tokens(&self.query);
        self.options
            .iter()
            .filter(|option| {
                let text = tokens(&format!("{} {}", option.label, option.detail)).join(" ");
                words.iter().all(|word| text.contains(word.as_str()))
            })
            .collect()
    }

    pub fn push(&mut self, character: char) {
        self.query.push(character);
        self.selected = 0;
    }

    pub fn pop(&mut self) {
        self.query.pop();
        self.selected = 0;
    }

    pub fn step(&mut self, delta: isize) {
        let len = self.visible().len() as isize;
        if len > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
        }
    }
}

/// Lo que falta en una lección, en el orden en que conviene hacerlo.
pub fn next_in(lesson: &Lesson) -> LessonNext {
    let pending = lesson
        .readings
        .iter()
        .filter(|reading| reading.primary)
        .find(|reading| {
            matches!(
                reading.status,
                LearningStatus::Pending | LearningStatus::InProgress
            )
        });
    if let Some(reading) = pending {
        let (document, section) = (reading.document, reading.section.clone());
        return if reading.status == LearningStatus::Pending {
            LessonNext::Read(document, section)
        } else {
            LessonNext::Understand(document, section)
        };
    }
    if let Some(quiz) = &lesson.quiz
        && quiz.status != LessonStatus::Completed
    {
        return LessonNext::Quiz(quiz.id);
    }
    if lesson.practice_left() > 0
        && let Some(exercise) = lesson.next_exercise()
    {
        return LessonNext::Exercise(exercise.id);
    }
    if lesson.writing_left() {
        return LessonNext::Write(Writing::Copy);
    }
    LessonNext::Done
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

impl App {
    pub fn route(&self, id: TechnologyId) -> Option<&Route> {
        self.routes.iter().find(|route| route.id == id)
    }

    pub fn lesson(&self, key: LessonKey) -> Option<&Lesson> {
        self.route(key.technology)?.lesson(key)
    }

    pub fn lesson_of_document(&self, document: i64) -> Option<LessonKey> {
        // Un documento puede servir a varias tecnologías; manda la suya.
        let own = self.library.technology_of(document);
        own.and_then(|id| self.route(id)?.lesson_of_document(document))
            .or_else(|| {
                self.routes
                    .iter()
                    .find_map(|route| route.lesson_of_document(document))
            })
    }

    pub fn lesson_of_exercise(&self, exercise: i64) -> Option<LessonKey> {
        self.routes
            .iter()
            .find_map(|route| route.lesson_of_exercise(exercise))
    }

    pub fn lesson_of_quiz(&self, quiz: i64) -> Option<LessonKey> {
        self.routes
            .iter()
            .find_map(|route| route.lesson_of_quiz(quiz))
    }

    /// Lección que corresponde a la pantalla actual, si hay alguna.
    pub fn current_lesson(&self) -> Option<LessonKey> {
        match self.screen {
            Screen::Study(key) => Some(key),
            Screen::Reader => self.reader.as_ref()?.lesson,
            Screen::Exercise => {
                self.lesson_of_exercise(self.code_lab.workspace.as_ref()?.exercise.id)
            }
            Screen::Lesson => {
                self.lesson_of_quiz(self.code_lab.lesson.as_ref()?.view.detail.lesson.id)
            }
            Screen::CodeLab => self.code_lab.focus,
            _ => None,
        }
    }

    // ── Ruta de una tecnología ───────────────────────────────────────────

    /// Lecciones visibles con la búsqueda actual, en orden.
    pub fn route_lessons(&self, id: TechnologyId) -> Vec<LessonKey> {
        let Some(route) = self.route(id) else {
            return Vec::new();
        };
        let query = tokens(&self.technology.query).join(" ");
        route
            .lessons()
            .filter(|lesson| {
                if query.is_empty() {
                    return true;
                }
                let spec = lesson.key.spec();
                let text = format!(
                    "{} {} {} {}",
                    lesson.key.module().title,
                    spec.title,
                    spec.summary,
                    spec.concepts.join(" ")
                );
                tokens(&text).join(" ").contains(&query)
                    || lesson.readings.iter().any(|reading| {
                        reading.section.is_none()
                            && self.documents.iter().any(|doc| doc.id == reading.document)
                    })
            })
            .map(|lesson| lesson.key)
            .collect()
    }

    /// Lección seleccionada; por defecto, la recomendada.
    pub fn route_selected(&self, id: TechnologyId) -> Option<LessonKey> {
        let visible = self.route_lessons(id);
        self.technology
            .lesson
            .filter(|key| visible.contains(key))
            .or_else(|| {
                let next = self.route(id)?.next()?.key;
                visible.contains(&next).then_some(next)
            })
            .or_else(|| visible.first().copied())
    }

    pub(super) fn select_lesson(&mut self, key: LessonKey) {
        self.technology.lesson = Some(key);
        self.technology.lessons.insert(key.technology, key);
        self.technology.warned = None;
    }

    pub fn move_route(&mut self, delta: isize) {
        let Some(id) = self.technology.id else {
            return;
        };
        let visible = self.route_lessons(id);
        let Some(current) = self.route_selected(id) else {
            return;
        };
        let index = visible.iter().position(|key| *key == current).unwrap_or(0) as isize;
        self.select_lesson(visible[(index + delta).rem_euclid(visible.len() as isize) as usize]);
    }

    /// Salta a la primera lección del módulo siguiente o anterior.
    pub fn move_route_module(&mut self, delta: isize) {
        let Some(id) = self.technology.id else {
            return;
        };
        let visible = self.route_lessons(id);
        let Some(current) = self.route_selected(id) else {
            return;
        };
        let mut modules: Vec<usize> = visible.iter().map(|key| key.module_index()).collect();
        modules.dedup();
        let index = modules
            .iter()
            .position(|module| *module == current.module_index())
            .unwrap_or(0) as isize;
        let module = modules[(index + delta).rem_euclid(modules.len() as isize) as usize];
        if let Some(key) = visible.iter().find(|key| key.module_index() == module) {
            self.select_lesson(*key);
        }
    }

    pub fn select_route_edge(&mut self, last: bool) {
        let Some(id) = self.technology.id else {
            return;
        };
        let visible = self.route_lessons(id);
        let edge = if last {
            visible.last()
        } else {
            visible.first()
        };
        if let Some(key) = edge {
            self.select_lesson(*key);
        }
    }

    /// Abre una lección. Si su módulo está cerrado, la primera vez explica
    /// por qué; insistir la abre para consultarla, sin darla por superada.
    pub fn enter_lesson(&mut self, key: LessonKey) -> Result<(), BasicError> {
        let missing = self
            .route(key.technology)
            .and_then(|route| route.module_of(key))
            .map_or(0, |module| module.missing_before);
        let untouched = self
            .lesson(key)
            .is_some_and(|lesson| lesson.state == LessonState::Pending);
        if missing > 0 && untouched && self.technology.warned != Some(key) {
            self.select_lesson(key);
            self.technology.warned = Some(key);
            self.status = format!(
                "Módulo cerrado: completa antes {}. Repite para consultarla igualmente.",
                plural(missing, "lección", "lecciones")
            );
            return Ok(());
        }
        self.open_study(key)
    }

    pub fn open_study(&mut self, key: LessonKey) -> Result<(), BasicError> {
        self.hub.selected = Some(key.technology);
        self.enter_technology(key.technology);
        self.select_lesson(key);
        self.return_to(Screen::Study(key))
    }

    /// Lección pendiente al azar entre las que tienen explicación.
    pub fn open_random_lesson(&mut self) -> Result<(), BasicError> {
        let keys: Vec<LessonKey> = self
            .routes
            .iter()
            .flat_map(|route| &route.modules)
            .filter(|module| !module.locked())
            .flat_map(|module| &module.lessons)
            .filter(|lesson| lesson.state == LessonState::Pending)
            .map(|lesson| lesson.key)
            .collect();
        if keys.is_empty() {
            self.status = "No hay lecciones pendientes.".to_string();
            return Ok(());
        }
        self.open_study(keys[catalog::unix_now() as usize % keys.len()])
    }

    // ── Lección ──────────────────────────────────────────────────────────

    pub(super) fn refresh_study(&mut self, key: LessonKey) {
        let Some(lesson) = self.lesson(key).cloned() else {
            return;
        };
        let mut steps = Vec::new();
        let mut body = String::new();
        self.documents = lesson
            .readings
            .iter()
            .filter_map(|reading| self.document(reading.document).cloned())
            .collect();
        for (index, reading) in lesson.readings.iter().enumerate() {
            steps.push(StudyStep::Reading {
                document: reading.document,
                section: reading.section.clone(),
            });
            if index > 0 || !reading.primary {
                continue;
            }
            body = self.explanation(reading);
            let title = self
                .document(reading.document)
                .map(|document| document.title.clone());
            let mut seen = Vec::new();
            for heading in markdown::headings(&body) {
                // El título del documento o de la sección no es una parte.
                if Some(&heading) == title.as_ref() || Some(&heading) == reading.section.as_ref() {
                    continue;
                }
                if let Some(facet) = Facet::of(&heading)
                    && !seen.contains(&facet)
                {
                    seen.push(facet);
                    steps.push(StudyStep::Part {
                        document: reading.document,
                        heading,
                        facet,
                    });
                }
            }
        }
        steps.extend(lesson.quiz.iter().map(|quiz| StudyStep::Quiz(quiz.id)));
        steps.extend(
            lesson
                .exercises
                .iter()
                .map(|exercise| StudyStep::Exercise(exercise.id)),
        );
        if !key.spec().phrases.is_empty() {
            steps.extend([Writing::Copy, Writing::Recall].map(StudyStep::Write));
        }
        if self.can_review(&lesson) {
            steps.push(StudyStep::Review);
        }
        let selected = if self.study.key == Some(key) {
            let kept = self.study.steps.get(self.study.selected);
            steps.iter().position(|step| Some(step) == kept)
        } else {
            let next = next_in(&lesson);
            steps.iter().position(|step| match (step, &next) {
                (
                    StudyStep::Reading { document, .. },
                    LessonNext::Read(id, _) | LessonNext::Understand(id, _),
                ) => document == id,
                (StudyStep::Quiz(quiz), LessonNext::Quiz(id)) => quiz == id,
                (StudyStep::Exercise(exercise), LessonNext::Exercise(id)) => exercise == id,
                (StudyStep::Write(mode), LessonNext::Write(next)) => mode == next,
                _ => false,
            })
        };
        self.study = StudyState {
            key: Some(key),
            steps,
            selected: selected.unwrap_or(0),
            body,
        };
    }

    /// Texto que explica la lección: el documento o la sección que le toca.
    fn explanation(&self, reading: &Reading) -> String {
        let Some(document) = self.document(reading.document) else {
            return String::new();
        };
        let raw = fs::read_to_string(self.config.vault.join(&document.path)).unwrap_or_default();
        match &reading.section {
            Some(heading) => markdown::section(&raw, heading).unwrap_or(raw),
            None => raw,
        }
    }

    pub fn move_study(&mut self, delta: isize) {
        let len = self.study.steps.len() as isize;
        if len > 0 {
            self.study.selected = (self.study.selected as isize + delta).rem_euclid(len) as usize;
        }
    }

    pub fn open_study_step(&mut self) -> Result<(), BasicError> {
        let Some(key) = self.study.key else {
            return Ok(());
        };
        match self.study.steps.get(self.study.selected).cloned() {
            Some(StudyStep::Reading { document, section }) => self.open_section(document, section),
            Some(StudyStep::Part {
                document, heading, ..
            }) => self.open_section(document, Some(heading)),
            Some(StudyStep::Quiz(id)) => self.open_lesson(id),
            Some(StudyStep::Exercise(id)) => self.open_practice(key, id),
            Some(StudyStep::Write(mode)) => self.start_writing(key, mode),
            Some(StudyStep::Review) => self.review_lesson(key),
            None => {
                self.status =
                    "No hay contenido todavía: a asocia un documento, n crea una nota.".to_string();
                Ok(())
            }
        }
    }

    pub(super) fn open_section(
        &mut self,
        document: i64,
        section: Option<String>,
    ) -> Result<(), BasicError> {
        self.open_document(document)?;
        if let Some(reader) = &mut self.reader {
            reader.anchor = section;
        }
        Ok(())
    }

    /// Abre un ejercicio de la lección si su nivel ya está disponible.
    fn open_practice(&mut self, key: LessonKey, id: i64) -> Result<(), BasicError> {
        let required = self.lesson(key).and_then(|lesson| {
            let exercise = lesson.exercises.iter().find(|item| item.id == id)?;
            lesson.requires(exercise)
        });
        if let Some(difficulty) = required {
            self.status = format!(
                "Todavía cerrado: resuelve antes un ejercicio {} de esta lección.",
                difficulty.label()
            );
            return Ok(());
        }
        self.open_exercise(id)
    }

    /// Lleva al siguiente paso de la lección o, si ya está completa, a la
    /// lección siguiente.
    pub fn continue_lesson(&mut self, key: LessonKey) -> Result<(), BasicError> {
        let Some(lesson) = self.lesson(key) else {
            return Ok(());
        };
        match next_in(lesson) {
            LessonNext::Read(document, section) | LessonNext::Understand(document, section) => {
                self.open_section(document, section)
            }
            LessonNext::Quiz(id) => self.open_lesson(id),
            LessonNext::Exercise(id) => self.open_exercise(id),
            LessonNext::Write(mode) => self.start_writing(key, mode),
            LessonNext::Done => match self
                .route(key.technology)
                .and_then(|route| route.after(key))
                .map(|lesson| lesson.key)
            {
                Some(next) => {
                    self.enter_lesson(next)?;
                    if self.screen == Screen::Study(next) {
                        self.status = format!("Siguiente: {} {}", next.number(), next.spec().title);
                    }
                    Ok(())
                }
                None => {
                    self.status = format!("Has llegado al final de la ruta de {}.", key.technology);
                    Ok(())
                }
            },
        }
    }

    /// Sigue desde el lector: a la nota de origen, si la hay, o al siguiente
    /// paso de la lección.
    pub fn continue_reading(&mut self) -> Result<(), BasicError> {
        let Some(reader) = &self.reader else {
            return Ok(());
        };
        if reader.source.is_some() {
            return self.open_note_source();
        }
        let current = reader.document.id;
        let Some(key) = reader.lesson else {
            self.status = "Este documento no está en ninguna lección.".to_string();
            return Ok(());
        };
        match self.lesson(key).map(next_in) {
            Some(LessonNext::Read(id, _) | LessonNext::Understand(id, _)) if id == current => {
                self.status = "Marca la explicación con m cuando la comprendas.".to_string();
                Ok(())
            }
            _ => {
                self.open_study(key)?;
                self.continue_lesson(key)
            }
        }
    }

    /// Lección anterior o siguiente con contenido, aunque falte completar
    /// la actual.
    pub fn open_adjacent_lesson(&mut self, key: LessonKey, delta: isize) -> Result<(), BasicError> {
        let target = self.route(key.technology).and_then(|route| {
            if delta > 0 {
                route.after(key)
            } else {
                route
                    .lessons()
                    .take_while(|lesson| lesson.key != key)
                    .filter(|lesson| lesson.is_available())
                    .last()
            }
        });
        match target.map(|lesson| lesson.key) {
            Some(next) => self.enter_lesson(next),
            None => {
                self.status = "No hay más lecciones en esa dirección.".to_string();
                Ok(())
            }
        }
    }

    /// Marca la explicación como comprendida, o deshace la marca. No
    /// sustituye a la práctica: la lección se completa con sus ejercicios.
    pub fn toggle_understood(&mut self, key: LessonKey) -> Result<(), BasicError> {
        let Some(lesson) = self.lesson(key).cloned() else {
            return Ok(());
        };
        let primary: Vec<&Reading> = lesson
            .readings
            .iter()
            .filter(|reading| reading.primary)
            .collect();
        if primary.is_empty() {
            self.status = if lesson.quiz.is_some() {
                "Esta lección se completa con su cuestionario y sus ejercicios."
            } else {
                "No hay una explicación que marcar todavía."
            }
            .to_string();
            return Ok(());
        }
        let unopened = primary.iter().find_map(|reading| {
            self.document(reading.document)
                .filter(|document| document.last_opened_at.is_none())
        });
        if let Some(document) = unopened {
            self.status = format!(
                "No hay lectura registrada: abre antes «{}».",
                document.title
            );
            return Ok(());
        }
        let understood = primary.iter().all(|reading| {
            matches!(
                reading.status,
                LearningStatus::Learned | LearningStatus::NeedsReview
            )
        });
        for reading in &primary {
            if reading.section.is_some() {
                links::mark_section(&self.database, key, !understood, catalog::unix_now())?;
            } else if understood {
                catalog::set_status(&self.database, reading.document, LearningStatus::InProgress)?;
            } else if reading.status != LearningStatus::NeedsReview {
                catalog::set_status(&self.database, reading.document, LearningStatus::Learned)?;
            }
        }
        self.reload()?;
        self.refresh_reader_document();
        self.status = match self.lesson(key) {
            _ if understood => "Marca de comprendida retirada.".to_string(),
            Some(lesson) if lesson.state == LessonState::Completed => {
                "Lección completada. c abre la siguiente.".to_string()
            }
            Some(lesson) if next_in(lesson) != LessonNext::Done => {
                "Explicación comprendida. Falta practicar: c abre el siguiente paso.".to_string()
            }
            _ => "Explicación comprendida.".to_string(),
        };
        Ok(())
    }

    /// Tras cambiar un estado, el lector abierto muestra el nuevo.
    fn refresh_reader_document(&mut self) {
        let fresh = self
            .reader
            .as_ref()
            .and_then(|reader| self.document(reader.document.id).cloned());
        if let (Some(reader), Some(document)) = (&mut self.reader, fresh) {
            reader.document = document;
        }
    }

    // ── Práctica ─────────────────────────────────────────────────────────

    /// Code Lab con los ejercicios de la lección, de fácil a difícil.
    pub fn practice_lesson(&mut self, key: LessonKey) -> Result<(), BasicError> {
        let Some(lesson) = self.lesson(key) else {
            return Ok(());
        };
        if lesson.exercises.is_empty() && !key.spec().phrases.is_empty() {
            let mode = if lesson.copied {
                Writing::Recall
            } else {
                Writing::Copy
            };
            return self.start_writing(key, mode);
        }
        if lesson.exercises.is_empty() {
            let quiz = lesson.quiz.as_ref().map(|quiz| quiz.id);
            return match quiz {
                Some(id) => self.open_lesson(id),
                None => {
                    self.status = "Esta lección no tiene ejercicios en Code Lab.".to_string();
                    Ok(())
                }
            };
        }
        let next = lesson.next_exercise().map(|exercise| exercise.id);
        self.code_lab.focus = Some(key);
        self.code_lab.selected = 0;
        self.return_to(Screen::CodeLab)?;
        if let Some(index) = next.and_then(|id| {
            self.code_lab
                .exercises
                .iter()
                .position(|item| item.id == id)
        }) {
            self.code_lab.selected = index;
        }
        Ok(())
    }

    /// Dificultad que falta superar antes de un ejercicio de la lección en
    /// la que se está practicando.
    pub fn exercise_requires(&self, id: i64) -> Option<Difficulty> {
        let lesson = self.lesson(self.code_lab.focus?)?;
        lesson.requires(lesson.exercises.iter().find(|item| item.id == id)?)
    }

    /// Después de un ejercicio: el siguiente de la lección o la lección.
    pub fn continue_exercise(&mut self) -> Result<(), BasicError> {
        let Some(workspace) = &self.code_lab.workspace else {
            return Ok(());
        };
        let id = workspace.exercise.id;
        let Some(key) = self.lesson_of_exercise(id) else {
            self.status = "Este ejercicio no pertenece a ninguna lección.".to_string();
            return Ok(());
        };
        let next = self.lesson(key).and_then(|lesson| {
            let current = lesson.exercises.iter().find(|item| item.id == id)?;
            // Sin resolver el actual no se avanza: se vuelve a la lección.
            (current.status == ExerciseStatus::Solved)
                .then(|| lesson.next_exercise().map(|item| item.id))?
        });
        match next {
            Some(next) => self.open_exercise(next),
            None => {
                self.open_study(key)?;
                if self
                    .lesson(key)
                    .is_some_and(|lesson| lesson.state == LessonState::Completed)
                {
                    self.status = "Lección completada. c abre la siguiente.".to_string();
                }
                Ok(())
            }
        }
    }

    // ── Repaso opcional ──────────────────────────────────────────────────

    /// Conceptos de Code Lab que trabaja una lección.
    fn lab_concepts(&self, key: LessonKey) -> Result<HashSet<String>, BasicError> {
        let mut concepts = HashSet::new();
        let Some(lesson) = self.lesson(key) else {
            return Ok(concepts);
        };
        for exercise in &lesson.exercises {
            if let Some(detail) =
                crate::code_lab::infra::exercise_detail(&self.database, exercise.id)?
            {
                concepts.extend(detail.concepts);
            }
        }
        if let Some(quiz) = &lesson.quiz
            && let Some(detail) = crate::code_lab::infra::lesson_detail(&self.database, quiz.id)?
        {
            concepts.extend(detail.lesson.concepts);
        }
        Ok(concepts)
    }

    /// Solo se repasa lo que ya se ha estudiado.
    fn can_review(&self, lesson: &Lesson) -> bool {
        lesson.readings.iter().any(|reading| {
            reading.section.is_none()
                && matches!(
                    reading.status,
                    LearningStatus::Learned | LearningStatus::NeedsReview
                )
        }) || lesson
            .exercises
            .iter()
            .any(|exercise| exercise.status != ExerciseStatus::NotStarted)
            || lesson
                .quiz
                .as_ref()
                .is_some_and(|quiz| quiz.status != LessonStatus::NotStarted)
    }

    pub fn review_lesson(&mut self, key: LessonKey) -> Result<(), BasicError> {
        if !self
            .lesson(key)
            .is_some_and(|lesson| self.can_review(lesson))
        {
            self.status = "Todavía no hay nada que repasar en esta lección.".to_string();
            return Ok(());
        }
        self.review_index = 0;
        self.review_scope = Some(ReviewScope {
            key,
            done: HashSet::new(),
        });
        self.set_screen(Screen::Review)?;
        if self.review_queue.is_empty() && !self.code_lab.concepts.is_empty() {
            self.replace_screen(Screen::ConceptReview)?;
        }
        Ok(())
    }

    /// Notas de la lección ya estudiadas y sin calificar en esta ronda.
    pub(super) fn scoped_reviews(&self) -> Option<Vec<crate::domain::Document>> {
        let scope = self.review_scope.as_ref()?;
        let lesson = self.lesson(scope.key)?;
        Some(
            lesson
                .readings
                .iter()
                .filter(|reading| {
                    reading.section.is_none()
                        && !scope.done.contains(&reading.document)
                        && matches!(
                            reading.status,
                            LearningStatus::Learned | LearningStatus::NeedsReview
                        )
                })
                .filter_map(|reading| self.document(reading.document).cloned())
                .collect(),
        )
    }

    pub(super) fn scope_concepts(&mut self) -> Result<(), BasicError> {
        let Some(key) = self.review_scope.as_ref().map(|scope| scope.key) else {
            return Ok(());
        };
        let concepts = self.lab_concepts(key)?;
        self.code_lab.concepts.retain(|item| {
            item.language == key.technology.slug() && concepts.contains(&item.concept)
        });
        Ok(())
    }

    // ── Asociaciones manuales ────────────────────────────────────────────

    /// Elegir a qué lección pertenece un documento.
    pub fn pick_lesson_for(&mut self, document: i64) {
        let Some(title) = self.document(document).map(|doc| doc.title.clone()) else {
            return;
        };
        let Some(technology) = self.library.technology_of(document).or(self.technology.id) else {
            self.status = "Este documento no tiene tecnología asociada.".to_string();
            return;
        };
        let current = self
            .route(technology)
            .and_then(|route| route.lesson_of_document(document));
        let mut options = vec![
            LinkOption {
                label: "Automática".into(),
                detail: "según su nombre y su carpeta".into(),
                document,
                choice: LinkChoice::Automatic,
            },
            LinkOption {
                label: "Fuera de la ruta".into(),
                detail: "solo como material".into(),
                document,
                choice: LinkChoice::Outside,
            },
        ];
        options.extend(LessonKey::all(technology).map(|key| LinkOption {
            label: format!("{}  {}", key.number(), key.spec().title),
            detail: if Some(key) == current {
                "actual".to_string()
            } else {
                key.module().title.to_string()
            },
            document,
            choice: LinkChoice::Lesson(key),
        }));
        let selected = options
            .iter()
            .position(|option| current.is_some_and(|key| option.choice == LinkChoice::Lesson(key)))
            .unwrap_or(0);
        self.link_picker = Some(LinkPicker {
            title: format!("Lección de «{title}»"),
            technology,
            options,
            query: String::new(),
            selected,
        });
    }

    /// Elegir qué documento explica una lección. Primero los de su
    /// tecnología que no están en la ruta.
    pub fn pick_document_for(&mut self, key: LessonKey) {
        let id = key.technology;
        let mut options: Vec<(u8, LinkOption)> = self
            .catalog
            .iter()
            .filter(|document| !document.is_stub)
            .map(|document| {
                let placed = self
                    .route(id)
                    .and_then(|route| route.lesson_of_document(document.id));
                let rank = match (self.library.belongs(document.id, id), placed) {
                    (true, None) => 0,
                    (true, Some(_)) => 1,
                    _ => 2,
                };
                let option = LinkOption {
                    label: document.title.clone(),
                    detail: match placed {
                        Some(lesson) => format!("{} · {}", lesson.number(), document.location()),
                        None => document.location(),
                    },
                    document: document.id,
                    choice: LinkChoice::Lesson(key),
                };
                (rank, option)
            })
            .collect();
        if options.is_empty() {
            self.status = "No hay documentos que asociar.".to_string();
            return;
        }
        options.sort_by_key(|(rank, _)| *rank);
        self.link_picker = Some(LinkPicker {
            title: format!("Documento para {} {}", key.number(), key.spec().title),
            technology: id,
            options: options.into_iter().map(|(_, option)| option).collect(),
            query: String::new(),
            selected: 0,
        });
    }

    pub fn confirm_link(&mut self) -> Result<(), BasicError> {
        let Some(picker) = self.link_picker.take() else {
            return Ok(());
        };
        let Some(option) = picker.visible().get(picker.selected).copied().cloned() else {
            return Ok(());
        };
        let (document, id) = (option.document, picker.technology);
        let now = catalog::unix_now();
        self.status = match option.choice {
            LinkChoice::Automatic => {
                links::unassign(&self.database, document, id)?;
                "Asociación automática.".to_string()
            }
            LinkChoice::Outside => {
                links::assign(&self.database, document, id, None, now)?;
                "Guardado fuera de la ruta.".to_string()
            }
            LinkChoice::Lesson(key) => {
                links::assign(&self.database, document, id, Some(key), now)?;
                format!("Asociación guardada: {} {}", key.number(), key.spec().title)
            }
        };
        self.reload()?;
        let lesson = self.lesson_of_document(document);
        if let Some(reader) = &mut self.reader
            && reader.document.id == document
        {
            reader.lesson = lesson;
        }
        Ok(())
    }

    // ── Tiempo y progreso ────────────────────────────────────────────────

    /// Suma el tiempo activo en Code Lab. Se llama con cada tecla: una pausa
    /// larga no cuenta como práctica.
    pub fn track_lab_time(&mut self) {
        if !matches!(self.screen, Screen::Exercise | Screen::Lesson) {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.lab_clock.last.replace(now) {
            self.lab_clock.pending += (now - last).min(IDLE);
        }
    }

    /// Guarda el tiempo acumulado del ejercicio o la lección abiertos.
    pub fn flush_lab_time(&mut self) -> Result<(), BasicError> {
        self.track_lab_time();
        let seconds = self.lab_clock.pending.as_secs() as i64;
        self.lab_clock.pending -= Duration::from_secs(seconds as u64);
        if seconds == 0 {
            return Ok(());
        }
        let exercise = self.code_lab.workspace.as_ref().map(|it| it.exercise.id);
        let quiz = self
            .code_lab
            .lesson
            .as_ref()
            .map(|it| it.view.detail.lesson.id);
        let mut service = CodeLabService::new(&mut self.database);
        match (self.screen, exercise, quiz) {
            (Screen::Exercise, Some(id), _) => service.record_exercise_time(id, seconds),
            (Screen::Lesson, _, Some(id)) => service.record_time(id, seconds),
            _ => Ok(()),
        }
    }

    /// Empieza a contar al abrir un ejercicio o una lección.
    pub(super) fn start_lab_clock(&mut self) {
        self.lab_clock = LabClock {
            last: Some(Instant::now()),
            pending: Duration::ZERO,
        };
    }

    /// Progreso de cada tecnología con contenido, de la más reciente a la
    /// menos trabajada.
    pub fn technology_progress(&self) -> &[TechnologyProgress] {
        &self.progress
    }

    pub(super) fn refresh_progress(&mut self) -> Result<(), BasicError> {
        let focus = catalog::study_seconds_by_document(&self.database)?;
        let lab = crate::code_lab::infra::seconds_by_language(&self.database)?;
        self.progress = self
            .study_technologies()
            .into_iter()
            .filter_map(|id| {
                let route = self.route(id)?;
                Some(TechnologyProgress {
                    id,
                    modules: route.modules_done(),
                    lessons: route.progress(),
                    exercises: route.exercises(),
                    mastery: route.mastery(),
                    focus_seconds: focus
                        .iter()
                        .filter(|(document, _)| self.library.technology_of(*document) == Some(id))
                        .map(|(_, seconds)| seconds)
                        .sum(),
                    lab_seconds: lab
                        .iter()
                        .filter(|(language, _)| language == id.slug())
                        .map(|(_, seconds)| seconds)
                        .sum(),
                    reviews: route.reviews(),
                    last_activity: self.shelf(id).and_then(|shelf| shelf.last_activity),
                })
            })
            .collect();
        Ok(())
    }

    /// Lecciones por las que seguir: una por cada tecnología ya empezada.
    pub fn lessons_to_continue(&self, limit: usize) -> Vec<LessonKey> {
        self.study_technologies()
            .into_iter()
            .filter(|id| {
                self.shelf(*id)
                    .is_some_and(|shelf| shelf.last_activity.is_some())
            })
            .filter_map(|id| Some(self.route(id)?.next()?.key))
            .take(limit)
            .collect()
    }

    /// Documento al que se atribuye un pomodoro iniciado en esta pantalla.
    pub(super) fn focus_document(&self) -> Option<(i64, String)> {
        let id = match self.screen {
            Screen::Study(_) | Screen::Exercise | Screen::Lesson | Screen::CodeLab => self
                .lesson(self.current_lesson()?)?
                .readings
                .first()
                .map(|reading| reading.document)?,
            Screen::Reader => self.reader.as_ref()?.document.id,
            _ => self.selected_document()?.id,
        };
        let document = self.document(id)?;
        Some((id, document.category.clone()))
    }

    /// Siguiente paso de una tecnología según su ruta.
    pub(super) fn route_step(&self, id: TechnologyId) -> Option<super::explorer::NextStep> {
        let lesson = self.route(id)?.next()?;
        Some(super::explorer::NextStep {
            target: QuickTarget::Study(lesson.key),
            title: format!("{} {}", lesson.key.number(), lesson.key.spec().title),
            started: lesson.state != LessonState::Pending,
        })
    }
}
