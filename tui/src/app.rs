//! Estado de la aplicación y transiciones entre pantallas.
//!
//! La UI es un adaptador: aquí viven las acciones y la persistencia, sin
//! depender de Ratatui ni de Crossterm.

pub mod career;
pub mod explorer;
pub mod study;
pub mod typing;

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use crate::code_lab::app::{CodeLabService, LessonView};
use crate::code_lab::domain::{
    AttemptSummary, CodeLabItem, CodeLabStats, ConceptReview, DEFAULT_LANGUAGE, DailyProgress,
    Difficulty, Exercise, ExerciseProgress, NoteBacklink, NoteItemType, NoteLink, QuizResult,
    note_template,
};
use crate::code_lab::runners::{self, RunOutcome, RunRequest};
use crate::config::Config;
use crate::domain::{ActivityDay, DashboardStats, Document, LearningStatus, ReviewRating};
use crate::error::BasicError;
use crate::infra::catalog::{self, PomodoroEntry};
use crate::infra::index;
use crate::infra::notes;
use crate::infra::sqlite::Database;
use crate::route::load::Headings;
use crate::route::{LessonKey, Route};
use crate::technology::TechnologyId;
use crate::technology::library::{self, Library};

use explorer::{HubState, TechnologyState, TechnologyView};
use study::{LabClock, LinkPicker, ReviewScope, StudyState, TechnologyProgress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    /// Aprender: catálogo de tecnologías.
    Learn,
    /// Una tecnología: su ruta y todo su material.
    Technology(TechnologyId),
    /// Una lección de la ruta.
    Study(LessonKey),
    /// Lista plana del vault por categorías.
    Documents,
    Reader,
    Review,
    Pomodoro,
    Progress,
    CodeLab,
    Exercise,
    /// Lección de Code Lab con cuestionario.
    Lesson,
    ConceptReview,
    /// Práctica de mecanografía.
    Typing,
}

impl Screen {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "inicio",
            Self::Learn => "aprender",
            Self::Technology(id) => id.name(),
            Self::Study(key) => key.spec().title,
            Self::Documents => "todos los documentos",
            Self::Reader => "lectura",
            Self::Review => "repaso",
            Self::Pomodoro => "pomodoro",
            Self::Progress => "progreso",
            Self::CodeLab => "code lab",
            Self::Exercise => "ejercicio",
            Self::Lesson => "lección",
            Self::ConceptReview => "repaso de conceptos",
            Self::Typing => "mecanografía",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroPhase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl PomodoroPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Focus => "focus",
            Self::ShortBreak => "short_break",
            Self::LongBreak => "long_break",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Focus => "concentración",
            Self::ShortBreak => "descanso corto",
            Self::LongBreak => "descanso largo",
        }
    }
}

#[derive(Debug)]
pub struct ReaderState {
    pub document: Document,
    pub body: String,
    pub scroll: u16,
    /// Elemento de Code Lab del que procede la nota, si la nota lo declara.
    pub source: Option<NoteBacklink>,
    /// Lección de la ruta que se está estudiando con este documento.
    pub lesson: Option<LessonKey>,
    /// Encabezado al que ir en cuanto se dibuje.
    pub anchor: Option<String>,
}

/// Espacio de trabajo de un ejercicio de Code Lab.
#[derive(Debug)]
pub struct ExerciseWorkspace {
    pub exercise: Exercise,
    pub progress: ExerciseProgress,
    /// Código actual del borrador. La UI lo actualiza antes de guardar o ejecutar.
    pub code: String,
    pub result: Option<RunOutcome>,
    pub solution: Option<String>,
    pub status: String,
}

/// Espacio de trabajo de una lección con su cuestionario.
#[derive(Debug)]
pub struct LessonWorkspace {
    pub view: LessonView,
    pub answers: Vec<Option<usize>>,
    pub question: usize,
    pub content_scroll: usize,
    pub result: Option<QuizResult>,
    pub status: String,
}

/// Estado de la práctica. El editor vive en la UI; aquí solo está su texto.
#[derive(Debug, Default)]
pub struct CodeLabState {
    pub exercises: Vec<Exercise>,
    pub progress: HashMap<i64, ExerciseProgress>,
    pub stats: CodeLabStats,
    pub daily: DailyProgress,
    pub concepts: Vec<ConceptReview>,
    pub concept_index: usize,
    /// Dificultad visible; `None` muestra todas.
    pub difficulty: Option<Difficulty>,
    /// Lenguaje visible; `None` muestra todos.
    pub language: Option<TechnologyId>,
    /// Lenguaje y dificultad de cada ejercicio del catálogo, para contar lo
    /// que hay detrás de cada filtro.
    pub facets: Vec<(Option<TechnologyId>, Difficulty)>,
    /// Lección que se está practicando: solo sus ejercicios, en orden.
    pub focus: Option<LessonKey>,
    pub selected: usize,
    pub workspace: Option<ExerciseWorkspace>,
    pub lesson: Option<LessonWorkspace>,
    pub pending_run: bool,
}

#[derive(Debug)]
pub struct Pomodoro {
    pub phase: PomodoroPhase,
    pub planned_seconds: i64,
    pub remaining_seconds: i64,
    pub running: bool,
    pub cycle: i64,
    pub session_id: Option<i64>,
    pub document_id: Option<i64>,
    pub category: Option<String>,
    /// Documento o ejercicio asociado, para mostrarlo en la pantalla.
    pub label: Option<String>,
    last_tick: Instant,
}

impl Pomodoro {
    fn new(config: &Config) -> Self {
        let phase = PomodoroPhase::Focus;
        let seconds = phase_seconds(config, phase);
        Self {
            phase,
            planned_seconds: seconds,
            remaining_seconds: seconds,
            running: false,
            cycle: 0,
            session_id: None,
            document_id: None,
            category: None,
            label: None,
            last_tick: Instant::now(),
        }
    }
}

/// Datos necesarios para crear una nota enlazada con un elemento de Code Lab.
#[derive(Debug, Clone)]
pub struct CodeLabNoteDraft {
    pub language: String,
    pub item_type: NoteItemType,
    pub item_id: i64,
    pub title: String,
    pub body: String,
    pub default_path: String,
}

#[derive(Debug, Clone)]
pub enum PromptKind {
    NewNote,
    CodeLabNote(CodeLabNoteDraft),
}

#[derive(Debug)]
pub struct Prompt {
    pub kind: PromptKind,
    pub title: &'static str,
    pub input: String,
}

/// Filtro de la lista de documentos.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ExploreFilter {
    #[default]
    All,
    Favorites,
    /// Documentos que no pertenecen a ninguna tecnología.
    Unassigned,
    Category(String),
}

impl ExploreFilter {
    pub fn label(&self) -> &str {
        match self {
            Self::All => "todo",
            Self::Favorites => "favoritos",
            Self::Unassigned => "sin tecnología",
            Self::Category(category) => category,
        }
    }

    fn matches(&self, document: &Document, library: &Library) -> bool {
        match self {
            Self::All => true,
            Self::Favorites => document.favorite,
            Self::Unassigned => library.technology_of(document.id).is_none(),
            Self::Category(category) => &document.category == category,
        }
    }
}

/// Destino de la búsqueda global.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickTarget {
    Screen(Screen),
    Document(i64),
    Exercise(i64),
    Lesson(i64),
    Technology(TechnologyId),
    Study(LessonKey),
}

/// Resultado de la búsqueda global.
#[derive(Debug, Clone)]
pub struct QuickResult {
    pub target: QuickTarget,
    pub title: String,
    pub detail: String,
}

/// Estado completo de la TUI.
pub struct App {
    pub config: Config,
    pub database: Database,
    pub screen: Screen,
    pub previous: Vec<Screen>,
    pub documents: Vec<Document>,
    pub selected: usize,
    pub query: String,
    pub search_mode: bool,
    pub reader: Option<ReaderState>,
    pub pomodoro: Pomodoro,
    pub stats: DashboardStats,
    pub activity: Vec<ActivityDay>,
    pub recent: Vec<Document>,
    pub review_queue: Vec<Document>,
    pub review_index: usize,
    pub code_lab: CodeLabState,
    pub explore_filter: ExploreFilter,
    /// Todos los documentos vivos y su reparto por tecnologías.
    pub catalog: Vec<Document>,
    pub library: Library,
    pub hub: HubState,
    pub technology: TechnologyState,
    /// Ruta de cada tecnología, deducida del vault y de Code Lab.
    pub routes: Vec<Route>,
    headings: Headings,
    pub study: StudyState,
    pub review_scope: Option<ReviewScope>,
    pub link_picker: Option<LinkPicker>,
    progress: Vec<TechnologyProgress>,
    lab_clock: LabClock,
    pub typing: typing::TypingState,
    career: career::CareerState,
    pub pomodoro_history: Vec<PomodoroEntry>,
    /// Pomodoros completados en los últimos 7 días y en total.
    pub pomodoro_totals: (i64, i64),
    /// Última lección y último ejercicio abiertos, con su fecha.
    pub code_lab_recent: Vec<(CodeLabItem, i64)>,
    pub prompt: Option<Prompt>,
    pub help_visible: bool,
    pub status: String,
    pub should_quit: bool,
    pub editor_request: Option<PathBuf>,
}

impl App {
    pub fn new(config: Config, database: Database) -> Result<Self, BasicError> {
        let pomodoro = Pomodoro::new(&config);
        let mut app = Self {
            config,
            database,
            screen: Screen::Dashboard,
            previous: Vec::new(),
            documents: Vec::new(),
            selected: 0,
            query: String::new(),
            search_mode: false,
            reader: None,
            pomodoro,
            stats: DashboardStats::default(),
            activity: Vec::new(),
            recent: Vec::new(),
            review_queue: Vec::new(),
            review_index: 0,
            code_lab: CodeLabState::default(),
            explore_filter: ExploreFilter::default(),
            catalog: Vec::new(),
            library: Library::default(),
            hub: HubState::default(),
            technology: TechnologyState::default(),
            routes: Vec::new(),
            headings: Headings::default(),
            study: StudyState::default(),
            review_scope: None,
            link_picker: None,
            progress: Vec::new(),
            lab_clock: LabClock::default(),
            typing: typing::TypingState::default(),
            career: career::CareerState::default(),
            pomodoro_history: Vec::new(),
            pomodoro_totals: (0, 0),
            code_lab_recent: Vec::new(),
            prompt: None,
            help_visible: false,
            status: "Listo. Pulsa ? para ver los atajos.".to_string(),
            should_quit: false,
            editor_request: None,
        };
        library::ensure(&mut app.database, &app.config.technologies)?;
        CodeLabService::new(&mut app.database).seed()?;
        app.recover_pomodoro()?;
        app.load_career()?;
        app.reload()?;
        Ok(app)
    }

    /// Si el proceso anterior se cerró a mitad de una sesión, la reanuda en
    /// pausa; si ya habría terminado, la cierra sin duplicar el tiempo.
    fn recover_pomodoro(&mut self) -> Result<(), BasicError> {
        let Some((session_id, phase, cycle, started_at, planned, document_id, category)) =
            catalog::pomodoro_runtime(&self.database)?
        else {
            return Ok(());
        };
        let elapsed = (catalog::unix_now() - started_at).max(0);
        let remaining = (planned - elapsed).max(0);
        let Some(phase) = phase_from_str(&phase) else {
            catalog::finish_pomodoro(
                &self.database,
                session_id,
                0,
                "cancelled",
                &phase,
                document_id,
                category.as_deref(),
            )?;
            return Ok(());
        };

        if remaining > 0 && phase == PomodoroPhase::Focus {
            self.pomodoro = Pomodoro {
                phase,
                planned_seconds: planned,
                remaining_seconds: remaining,
                running: false,
                cycle: cycle.saturating_sub(1),
                session_id: Some(session_id),
                document_id,
                category,
                label: None,
                last_tick: Instant::now(),
            };
            self.status = "Sesión de Pomodoro recuperada en pausa.".to_string();
        } else {
            let completed = remaining == 0 && phase == PomodoroPhase::Focus;
            catalog::finish_pomodoro(
                &self.database,
                session_id,
                if completed {
                    planned
                } else {
                    elapsed.min(planned)
                },
                if completed { "completed" } else { "cancelled" },
                phase.as_str(),
                document_id,
                category.as_deref(),
            )?;
        }
        Ok(())
    }

    /// Recarga los datos de la pantalla actual.
    pub fn refresh(&mut self) -> Result<(), BasicError> {
        self.stats = catalog::dashboard_stats(&self.database)?;
        self.activity = catalog::activity_days(&self.database, 365)?;
        self.recent = catalog::recent_documents(&self.database, 8)?;
        self.pomodoro_history = catalog::recent_pomodoros(&self.database, 8)?;
        self.pomodoro_totals = catalog::pomodoro_totals(&self.database)?;

        self.refresh_library()?;
        if let Screen::Technology(id) = self.screen {
            return self.refresh_technology(id);
        }
        if let Screen::Study(key) = self.screen {
            self.refresh_study(key);
            self.selected = 0;
            return Ok(());
        }

        self.documents = match self.screen {
            Screen::Documents => {
                let mut documents = if self.query.trim().is_empty() {
                    catalog::list_documents(&self.database, Some(500))?
                } else {
                    catalog::search_documents(
                        &self.database,
                        &self.query,
                        crate::domain::SearchScope::All,
                    )?
                };
                documents.retain(|document| self.explore_filter.matches(document, &self.library));
                documents
            }
            Screen::Review => {
                self.review_queue = match self.scoped_reviews() {
                    Some(documents) => documents,
                    None => catalog::due_documents(&self.database)?,
                };
                self.review_queue.clone()
            }
            Screen::Dashboard => {
                self.review_queue = catalog::due_documents(&self.database)?;
                self.recent.clone()
            }
            Screen::Pomodoro => catalog::list_documents(&self.database, Some(20))?,
            Screen::Progress => {
                self.refresh_progress()?;
                Vec::new()
            }
            Screen::Typing => {
                self.refresh_typing()?;
                Vec::new()
            }
            Screen::Reader
            | Screen::Learn
            | Screen::Technology(_)
            | Screen::Study(_)
            | Screen::CodeLab
            | Screen::Exercise
            | Screen::Lesson
            | Screen::ConceptReview => Vec::new(),
        };

        if self.documents.is_empty() {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(self.documents.len() - 1);
        }
        if self.review_queue.is_empty() {
            self.review_index = 0;
        } else {
            self.review_index = self.review_index.min(self.review_queue.len() - 1);
        }
        Ok(())
    }

    /// Recarga la pantalla actual y, si la usa, el estado de Code Lab.
    pub fn reload(&mut self) -> Result<(), BasicError> {
        self.refresh()?;
        if self.needs_code_lab_refresh() {
            self.refresh_code_lab()?;
        }
        Ok(())
    }

    pub fn set_screen(&mut self, screen: Screen) -> Result<(), BasicError> {
        if screen == self.screen {
            return Ok(());
        }
        self.flush_lab_time()?;
        self.push_previous();
        self.show(screen)
    }

    fn push_previous(&mut self) {
        self.previous.push(self.screen);
        if self.previous.len() > 12 {
            self.previous.remove(0);
        }
    }

    /// Cambia de pantalla sin dejar la actual en el historial.
    fn replace_screen(&mut self, screen: Screen) -> Result<(), BasicError> {
        self.flush_lab_time()?;
        self.show(screen)
    }

    /// Va a una pantalla del recorrido. Si ya estaba en el historial vuelve
    /// a ella; entre pasos del mismo recorrido no acumula pantallas.
    fn return_to(&mut self, screen: Screen) -> Result<(), BasicError> {
        if let Some(index) = self.previous.iter().rposition(|other| *other == screen) {
            self.previous.truncate(index);
            return self.replace_screen(screen);
        }
        match (self.screen, screen) {
            (current, _) if current == screen => self.reload(),
            (
                Screen::Study(_) | Screen::Exercise | Screen::Lesson | Screen::Reader,
                Screen::Study(_),
            ) => self.replace_screen(screen),
            _ => self.set_screen(screen),
        }
    }

    fn show(&mut self, screen: Screen) -> Result<(), BasicError> {
        self.screen = screen;
        self.close_typing();
        self.search_mode = false;
        self.selected = 0;
        self.leave_review();
        self.reload()
    }

    /// El repaso de una lección termina al salir de él.
    fn leave_review(&mut self) {
        if !matches!(
            self.screen,
            Screen::Review | Screen::ConceptReview | Screen::Reader
        ) {
            self.review_scope = None;
        }
    }

    fn needs_code_lab_refresh(&self) -> bool {
        matches!(
            self.screen,
            Screen::Dashboard
                | Screen::CodeLab
                | Screen::Progress
                | Screen::Review
                | Screen::ConceptReview
        )
    }

    pub fn back(&mut self) -> Result<(), BasicError> {
        if self.search_mode {
            self.search_mode = false;
            return Ok(());
        }
        if self.help_visible {
            self.help_visible = false;
            return Ok(());
        }
        self.flush_lab_time()?;
        let read = if self.screen == Screen::Reader {
            self.reader.take().map(|reader| reader.document.id)
        } else {
            None
        };
        // Un lector ya cerrado no es un sitio al que volver.
        let target = loop {
            match self.previous.pop() {
                Some(Screen::Reader) if self.reader.is_none() => {}
                Some(screen) => break screen,
                None => break Screen::Dashboard,
            }
        };
        self.screen = target;
        self.close_typing();
        self.leave_review();
        self.reload()?;
        if let (Some(id), Screen::Technology(_)) = (read, target) {
            self.follow_document(id);
        }
        Ok(())
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.documents.is_empty() {
            return;
        }
        let len = self.documents.len() as isize;
        let next = (self.selected as isize + delta).rem_euclid(len);
        self.selected = next as usize;
    }

    pub fn selected_document(&self) -> Option<&Document> {
        if let Screen::Technology(_) = self.screen {
            if self.technology.view == TechnologyView::Route {
                return None;
            }
            return match self.technology.selected {
                Some(QuickTarget::Document(id)) => self.document(id),
                _ => None,
            };
        }
        self.documents.get(self.selected)
    }

    pub fn open_selected(&mut self) -> Result<(), BasicError> {
        let Some(document) = self.selected_document() else {
            self.status = "No hay documentos que abrir.".to_string();
            return Ok(());
        };
        self.open_document(document.id)
    }

    pub fn open_document(&mut self, id: i64) -> Result<(), BasicError> {
        self.flush_lab_time()?;
        catalog::record_visit(&self.database, id)?;
        // La lectura cuenta desde ya para la ruta y el catálogo.
        self.refresh_library()?;
        let Some(document) = catalog::get_document(&self.database, id)? else {
            self.status = "El documento ya no existe en el índice.".to_string();
            return Ok(());
        };
        let path = self.config.vault.join(&document.path);
        let body = match fs::read_to_string(&path) {
            Ok(body) => body,
            Err(error) => {
                self.status = format!("No se pudo leer {}: {error}", document.path);
                return Ok(());
            }
        };
        self.status = format!("Abierto: {}", document.title);
        // «Anterior» y «siguiente» parten del documento abierto.
        if let Some(index) = self.documents.iter().position(|other| other.id == id) {
            self.selected = index;
        }
        let source = NoteBacklink::parse(&body);
        // Seguir leyendo dentro de una lección conserva la lección.
        let studying = match self.screen {
            Screen::Study(key) => Some(key),
            Screen::Reader => self.reader.as_ref().and_then(|reader| reader.lesson),
            _ => None,
        }
        .filter(|key| {
            self.lesson(*key)
                .is_some_and(|lesson| lesson.readings.iter().any(|reading| reading.document == id))
        });
        let lesson = studying.or_else(|| self.lesson_of_document(id));
        self.reader = Some(ReaderState {
            document,
            body,
            scroll: 0,
            source,
            lesson,
            anchor: None,
        });
        if self.screen != Screen::Reader {
            self.push_previous();
        }
        self.screen = Screen::Reader;
        self.stats = catalog::dashboard_stats(&self.database)?;
        Ok(())
    }

    pub fn reload_reader(&mut self) -> Result<(), BasicError> {
        let Some(reader) = &mut self.reader else {
            return Ok(());
        };
        let path = self.config.vault.join(&reader.document.path);
        match fs::read_to_string(&path) {
            Ok(body) => {
                reader.source = NoteBacklink::parse(&body);
                reader.body = body;
                self.status = "Nota recargada.".to_string();
            }
            Err(error) => self.status = format!("No se pudo recargar: {error}"),
        }
        Ok(())
    }

    /// Vuelve a la lección, ejercicio o concepto que originó la nota abierta.
    pub fn open_note_source(&mut self) -> Result<(), BasicError> {
        let Some(source) = self
            .reader
            .as_ref()
            .and_then(|reader| reader.source.clone())
        else {
            self.status = "Esta nota no tiene un origen de Code Lab.".to_string();
            return Ok(());
        };
        match source.item_type {
            NoteItemType::Lesson => self.open_lesson(source.item_id),
            NoteItemType::Exercise => self.open_exercise(source.item_id),
            NoteItemType::Concept => {
                self.refresh_code_lab()?;
                self.open_concept_review_screen()?;
                if let Some(index) = self
                    .code_lab
                    .concepts
                    .iter()
                    .position(|concept| concept.id == source.item_id)
                {
                    self.code_lab.concept_index = index;
                    self.status = format!(
                        "Concepto abierto: {}",
                        self.code_lab.concepts[index].concept
                    );
                } else {
                    self.status = "El concepto no está pendiente de repaso.".to_string();
                }
                Ok(())
            }
        }
    }

    pub fn reader_scroll(&mut self, delta: i32) {
        if let Some(reader) = &mut self.reader {
            reader.anchor = None;
            let next = reader.scroll as i32 + delta;
            reader.scroll = next.max(0) as u16;
        }
    }

    /// Abre el documento anterior o siguiente de la lista de origen.
    pub fn open_adjacent(&mut self, delta: isize) -> Result<(), BasicError> {
        if self.documents.len() < 2 {
            self.status = "No hay más documentos en esta lista.".to_string();
            return Ok(());
        }
        self.move_selection(delta);
        self.open_selected()
    }

    /// Cambia el filtro de los documentos y recarga la lista.
    pub fn set_explore_filter(&mut self, filter: ExploreFilter) -> Result<(), BasicError> {
        if self.explore_filter == filter {
            return Ok(());
        }
        self.explore_filter = filter;
        self.selected = 0;
        self.refresh()
    }

    /// Busca pantallas, documentos, lecciones y ejercicios a la vez.
    pub fn quick_search(&mut self, query: &str) -> Result<Vec<QuickResult>, BasicError> {
        use fuzzy_matcher::FuzzyMatcher;
        use fuzzy_matcher::skim::SkimMatcherV2;

        let query = query.trim();
        let matcher = SkimMatcherV2::default();
        let score = |text: &str| -> Option<i64> {
            if query.is_empty() {
                Some(0)
            } else {
                matcher.fuzzy_match(text, query)
            }
        };
        let mut results: Vec<(i64, QuickResult)> = Vec::new();
        for screen in [
            Screen::Dashboard,
            Screen::Learn,
            Screen::CodeLab,
            Screen::Progress,
            Screen::Review,
            Screen::Pomodoro,
            Screen::Typing,
            Screen::Documents,
        ] {
            if let Some(value) = score(screen.label()) {
                results.push((
                    value + 40,
                    QuickResult {
                        target: QuickTarget::Screen(screen),
                        title: format!("Ir a {}", screen.label()),
                        detail: "pantalla".to_string(),
                    },
                ));
            }
        }
        for id in TechnologyId::all() {
            if !query.is_empty()
                && let Some(value) = score(id.name())
            {
                results.push((
                    value + 50,
                    QuickResult {
                        target: QuickTarget::Technology(id),
                        title: id.name().to_string(),
                        detail: "tecnología".to_string(),
                    },
                ));
            }
        }
        if query.is_empty() {
            for document in self.recent.iter().take(6) {
                results.push((
                    0,
                    QuickResult {
                        target: QuickTarget::Document(document.id),
                        title: document.title.clone(),
                        detail: document.location(),
                    },
                ));
            }
            return Ok(results.into_iter().map(|(_, result)| result).collect());
        }

        let documents =
            catalog::search_documents(&self.database, query, crate::domain::SearchScope::All)?;
        for (rank, document) in documents.into_iter().take(12).enumerate() {
            results.push((
                60 - rank as i64,
                QuickResult {
                    target: QuickTarget::Document(document.id),
                    title: document.title.clone(),
                    detail: document.location(),
                },
            ));
        }
        let mut lessons: Vec<(i64, LessonKey)> = self
            .routes
            .iter()
            .flat_map(Route::lessons)
            .filter(|lesson| lesson.is_available())
            .filter_map(|lesson| {
                let spec = lesson.key.spec();
                let text = format!("{} {} {}", spec.title, spec.slug, lesson.key.technology);
                let value = score(&text)?;
                Some((value, lesson.key))
            })
            .collect();
        lessons.sort_by_key(|(value, _)| std::cmp::Reverse(*value));
        for (value, key) in lessons.into_iter().take(10) {
            results.push((
                value,
                QuickResult {
                    target: QuickTarget::Study(key),
                    title: key.spec().title.to_string(),
                    detail: format!("lección · {} {}", key.technology, key.number()),
                },
            ));
        }
        let service = CodeLabService::new(&mut self.database);
        for lesson in service.lessons()? {
            if let Some(value) = score(&lesson.title) {
                results.push((
                    value,
                    QuickResult {
                        target: QuickTarget::Lesson(lesson.id),
                        title: lesson.title.clone(),
                        detail: "cuestionario · Code Lab".to_string(),
                    },
                ));
            }
        }
        for exercise in service.exercises()? {
            if let Some(value) = score(&format!("{} {}", exercise.title, exercise.topic)) {
                results.push((
                    value,
                    QuickResult {
                        target: QuickTarget::Exercise(exercise.id),
                        title: exercise.title.clone(),
                        detail: format!(
                            "ejercicio · {} · {}",
                            language_name(&exercise.language),
                            exercise.difficulty.label()
                        ),
                    },
                ));
            }
        }
        results.sort_by_key(|result| std::cmp::Reverse(result.0));
        Ok(results
            .into_iter()
            .take(30)
            .map(|(_, result)| result)
            .collect())
    }

    /// Abre el destino elegido en la búsqueda global.
    pub fn open_quick(&mut self, target: &QuickTarget) -> Result<(), BasicError> {
        match target {
            QuickTarget::Screen(screen) => self.set_screen(*screen),
            QuickTarget::Document(id) => self.open_document(*id),
            QuickTarget::Exercise(id) => self.open_exercise(*id),
            QuickTarget::Lesson(id) => self.open_lesson(*id),
            QuickTarget::Technology(id) => self.open_technology(*id),
            QuickTarget::Study(key) => self.enter_lesson(*key),
        }
    }

    pub fn cycle_reader_status(&mut self) -> Result<(), BasicError> {
        let Some(reader) = &mut self.reader else {
            return Ok(());
        };
        let next = match reader.document.status {
            LearningStatus::Pending => LearningStatus::InProgress,
            LearningStatus::InProgress => LearningStatus::Learned,
            LearningStatus::Learned => LearningStatus::NeedsReview,
            LearningStatus::NeedsReview => LearningStatus::InProgress,
        };
        catalog::set_status(&self.database, reader.document.id, next)?;
        reader.document.status = next;
        self.status = format!("Estado: {}", next.label());
        self.stats = catalog::dashboard_stats(&self.database)?;
        Ok(())
    }

    pub fn toggle_favorite(&mut self) -> Result<(), BasicError> {
        let Some(reader) = &mut self.reader else {
            return Ok(());
        };
        let favorite = catalog::toggle_favorite(&self.database, reader.document.id)?;
        reader.document.favorite = favorite;
        self.status = if favorite {
            "Añadido a favoritos.".to_string()
        } else {
            "Quitado de favoritos.".to_string()
        };
        Ok(())
    }

    pub fn request_editor(&mut self) {
        if let Some(reader) = &self.reader {
            self.editor_request = Some(self.config.vault.join(&reader.document.path));
        }
    }

    /// Texto que filtra la pantalla actual.
    fn active_query(&mut self) -> &mut String {
        match self.screen {
            Screen::Learn => &mut self.hub.query,
            Screen::Technology(_) => &mut self.technology.query,
            _ => &mut self.query,
        }
    }

    pub fn search_push(&mut self, character: char) {
        self.active_query().push(character);
        self.search_mode = true;
        let _ = self.refresh();
    }

    pub fn search_pop(&mut self) {
        self.active_query().pop();
        let _ = self.refresh();
    }

    pub fn search_clear(&mut self) {
        self.active_query().clear();
        self.search_mode = false;
        let _ = self.refresh();
    }

    /// Califica el documento actual de la cola de repaso.
    pub fn rate_review(&mut self, rating: crate::domain::ReviewRating) -> Result<(), BasicError> {
        let Some(document) = self.review_queue.get(self.review_index).cloned() else {
            self.status = "No hay repasos pendientes.".to_string();
            return Ok(());
        };
        let outcome = catalog::record_review(&self.database, document.id, rating)?;
        if let Some(scope) = &mut self.review_scope {
            scope.done.insert(document.id);
        }
        self.status = format!(
            "{}: {} → próximo repaso en {} días",
            document.title,
            rating.label(),
            outcome.due_in_days
        );
        if self.review_index + 1 < self.review_queue.len() {
            self.review_index += 1;
        } else {
            self.review_queue.clear();
            self.review_index = 0;
            self.status.push_str(" · cola completada");
        }
        self.stats = catalog::dashboard_stats(&self.database)?;
        Ok(())
    }

    /// Recarga el catálogo y el progreso de todas las dificultades.
    pub fn refresh_code_lab(&mut self) -> Result<(), BasicError> {
        let lesson_target = self.config.code_lab.daily_lessons;
        let exercise_target = self.config.code_lab.daily_exercises;
        let service = CodeLabService::new(&mut self.database);
        let all = service.exercises()?;
        let stats = service.stats()?;
        let daily = service.daily_progress(lesson_target, exercise_target)?;
        let concepts = service.due_concepts()?;
        let recent = service.recent_items()?;
        let mut progress = HashMap::new();
        for exercise in &all {
            progress.insert(exercise.id, service.exercise_progress(exercise.id)?);
        }
        self.code_lab.facets = all
            .iter()
            .map(|exercise| (TechnologyId::parse(&exercise.language), exercise.difficulty))
            .collect();
        let focused = self.code_lab.focus.and_then(|key| self.lesson(key));
        self.code_lab.exercises = if let Some(lesson) = focused {
            lesson
                .exercises
                .iter()
                .filter_map(|item| all.iter().find(|exercise| exercise.id == item.id))
                .cloned()
                .collect()
        } else {
            all.into_iter()
                .filter(|exercise| {
                    self.code_lab
                        .difficulty
                        .is_none_or(|difficulty| difficulty == exercise.difficulty)
                        && self
                            .code_lab
                            .language
                            .is_none_or(|language| language.slug() == exercise.language)
                })
                .collect()
        };
        self.code_lab.progress = progress;
        self.code_lab.stats = stats;
        self.code_lab.daily = daily;
        self.code_lab.concepts = concepts;
        self.code_lab_recent = recent;
        self.scope_concepts()?;
        if self.code_lab.concepts.is_empty() {
            self.code_lab.concept_index = 0;
        } else {
            self.code_lab.concept_index = self
                .code_lab
                .concept_index
                .min(self.code_lab.concepts.len() - 1);
        }
        if self.code_lab.exercises.is_empty() {
            self.code_lab.selected = 0;
        } else {
            self.code_lab.selected = self
                .code_lab
                .selected
                .min(self.code_lab.exercises.len() - 1);
        }
        Ok(())
    }

    /// Code Lab completo, sin limitarse a una lección.
    pub fn open_code_lab_screen(&mut self) -> Result<(), BasicError> {
        if self.code_lab.focus.take().is_some() {
            self.code_lab.selected = 0;
            if self.screen == Screen::CodeLab {
                return self.reload();
            }
        }
        self.set_screen(Screen::CodeLab)
    }

    /// Elige qué ejercicios se ven; `None` no filtra. Sale de la práctica de
    /// una lección y conserva el ejercicio elegido si sigue a la vista.
    pub fn filter_exercises(
        &mut self,
        language: Option<TechnologyId>,
        difficulty: Option<Difficulty>,
    ) -> Result<(), BasicError> {
        let lab = &mut self.code_lab;
        let selected = lab.exercises.get(lab.selected).map(|exercise| exercise.id);
        lab.focus = None;
        lab.language = language;
        lab.difficulty = difficulty;
        self.refresh_code_lab()?;
        let lab = &mut self.code_lab;
        lab.selected = lab
            .exercises
            .iter()
            .position(|exercise| Some(exercise.id) == selected)
            .unwrap_or(0);
        self.status = format!(
            "{} {} {}.",
            lab.exercises.len(),
            match (lab.exercises.len(), difficulty) {
                (1, None) => "ejercicio".to_string(),
                (_, None) => "ejercicios".to_string(),
                (1, Some(difficulty)) => format!("ejercicio {}", difficulty.label()),
                (_, Some(difficulty)) => format!("ejercicios de nivel {}", difficulty.label()),
            },
            language.map_or("en todos los lenguajes".to_string(), |id| format!(
                "de {id}"
            )),
        );
        Ok(())
    }

    pub fn set_difficulty(
        &mut self,
        difficulty: impl Into<Option<Difficulty>>,
    ) -> Result<(), BasicError> {
        self.filter_exercises(self.code_lab.language, difficulty.into())
    }

    /// Pasa a la dificultad siguiente o anterior; «todas» es una más.
    pub fn cycle_difficulty(&mut self, delta: isize) -> Result<(), BasicError> {
        let next = cycle(&Difficulty::ALL, self.code_lab.difficulty, delta);
        self.set_difficulty(next)
    }

    /// Ejercicios que se verían con estos filtros.
    pub fn count_exercises(
        &self,
        language: Option<TechnologyId>,
        difficulty: Option<Difficulty>,
    ) -> usize {
        self.code_lab
            .facets
            .iter()
            .filter(|(id, level)| {
                (language.is_none() || language == *id)
                    && difficulty.is_none_or(|difficulty| difficulty == *level)
            })
            .count()
    }

    /// Lenguajes que tienen ejercicios, en el orden del registro.
    pub fn lab_languages(&self) -> Vec<TechnologyId> {
        self.library
            .shelves
            .iter()
            .filter(|shelf| !shelf.exercises.is_empty())
            .map(|shelf| shelf.id)
            .collect()
    }

    /// Pasa al lenguaje siguiente o anterior; «todos» es uno más.
    pub fn cycle_lab_language(&mut self, delta: isize) -> Result<(), BasicError> {
        let next = cycle(&self.lab_languages(), self.code_lab.language, delta);
        self.filter_exercises(next, self.code_lab.difficulty)
    }

    pub fn move_exercise_selection(&mut self, delta: isize) {
        if self.code_lab.exercises.is_empty() {
            return;
        }
        let len = self.code_lab.exercises.len() as isize;
        self.code_lab.selected = (self.code_lab.selected as isize + delta).rem_euclid(len) as usize;
    }

    pub fn open_selected_exercise(&mut self) -> Result<(), BasicError> {
        let Some(exercise) = self.code_lab.exercises.get(self.code_lab.selected).cloned() else {
            self.status = "No hay ejercicios disponibles.".to_string();
            return Ok(());
        };
        if let Some(difficulty) = self.exercise_requires(exercise.id) {
            self.status = format!(
                "Todavía cerrado: resuelve antes un ejercicio {} de esta lección.",
                difficulty.label()
            );
            return Ok(());
        }
        self.open_exercise(exercise.id)
    }

    pub fn open_exercise(&mut self, exercise_id: i64) -> Result<(), BasicError> {
        self.flush_lab_time()?;
        let (exercise, progress, code) = {
            let mut service = CodeLabService::new(&mut self.database);
            let Some(exercise) = service.exercise_detail(exercise_id)? else {
                self.status = "El ejercicio ya no existe.".to_string();
                return Ok(());
            };
            let progress = service.open_exercise(exercise_id)?;
            let code = service
                .draft(exercise_id)?
                .unwrap_or_else(|| exercise.starter_code.clone());
            (exercise, progress, code)
        };
        let title = exercise.title.clone();
        self.code_lab.workspace = Some(ExerciseWorkspace {
            exercise,
            progress,
            code,
            result: None,
            solution: None,
            status: "Listo. Ctrl+Enter ejecuta, Ctrl+S guarda el borrador.".to_string(),
        });
        if self.screen != Screen::Exercise {
            self.push_previous();
        }
        self.screen = Screen::Exercise;
        self.start_lab_clock();
        self.status = format!("Ejercicio abierto: {title}");
        Ok(())
    }

    /// Guarda el código que hay ahora mismo en el editor.
    pub fn save_exercise_code(&mut self, code: &str) -> Result<(), BasicError> {
        let Some(workspace) = &mut self.code_lab.workspace else {
            return Ok(());
        };
        let id = workspace.exercise.id;
        CodeLabService::new(&mut self.database).save_draft(id, code)?;
        workspace.code = code.to_string();
        workspace.status = "Borrador guardado.".to_string();
        self.status = "Borrador guardado.".to_string();
        Ok(())
    }

    /// Marca la ejecución para que el bucle dibuje el estado «ejecutando»
    /// antes de bloquear la terminal con el SDK.
    pub fn request_exercise_run(&mut self, code: &str) {
        let Some(workspace) = &mut self.code_lab.workspace else {
            return;
        };
        workspace.code = code.to_string();
        self.code_lab.pending_run = true;
        self.status = "Ejecutando ejercicio…".to_string();
    }

    pub fn run_pending(&mut self) -> Result<(), BasicError> {
        if !self.code_lab.pending_run {
            return Ok(());
        }
        self.code_lab.pending_run = false;
        self.run_exercise()
    }

    fn run_exercise(&mut self) -> Result<(), BasicError> {
        let Some(workspace) = &self.code_lab.workspace else {
            return Ok(());
        };
        let exercise = workspace.exercise.clone();
        let code = workspace.code.clone();
        let runner =
            runners::runner_for(&exercise.language).ok_or_else(|| BasicError::InvalidConfig {
                path: "code_lab/runners".into(),
                message: format!("lenguaje no soportado: {}", exercise.language),
            })?;
        let request = RunRequest {
            exercise_id: exercise.id,
            language: exercise.language.clone(),
            code: code.clone(),
            test_spec: exercise.test_spec.clone(),
            timeout_secs: exercise.test_spec.timeout_secs,
            vault: self.config.vault.clone(),
        };
        let outcome = runner.run(&request)?;
        self.apply_outcome(exercise.id, &code, outcome)
    }

    #[doc(hidden)]
    pub fn apply_outcome(
        &mut self,
        exercise_id: i64,
        code: &str,
        outcome: RunOutcome,
    ) -> Result<(), BasicError> {
        self.flush_lab_time()?;
        let summary = AttemptSummary::from(&outcome);
        let passed = outcome.passed();
        {
            let mut service = CodeLabService::new(&mut self.database);
            service.save_draft(exercise_id, code)?;
            service.record_attempt(exercise_id, code, &summary)?;
        }
        if let Some(workspace) = &mut self.code_lab.workspace {
            workspace.code = code.to_string();
            workspace.result = Some(outcome);
            workspace.status = if passed {
                "Todos los casos superados.".to_string()
            } else {
                "Revisa los casos fallidos.".to_string()
            };
            workspace.progress =
                CodeLabService::new(&mut self.database).exercise_progress(exercise_id)?;
        }
        // El progreso de la lección se deduce de sus ejercicios.
        self.refresh_library()?;
        self.refresh_code_lab()?;
        self.status = if passed {
            "Ejercicio superado. Esc y c para seguir con la lección.".to_string()
        } else {
            "Intento registrado; revisa los casos.".to_string()
        };
        Ok(())
    }

    /// Muestra u oculta la solución de referencia solo bajo petición.
    pub fn toggle_solution(&mut self) -> Result<(), BasicError> {
        let Some(workspace) = &mut self.code_lab.workspace else {
            return Ok(());
        };
        if workspace.solution.is_some() {
            workspace.solution = None;
            return Ok(());
        }
        let id = workspace.exercise.id;
        let solution = CodeLabService::new(&mut self.database).solution(id)?;
        workspace.solution = solution;
        Ok(())
    }

    pub fn open_concept_review_screen(&mut self) -> Result<(), BasicError> {
        self.set_screen(Screen::ConceptReview)
    }

    pub fn move_concept_selection(&mut self, delta: isize) {
        if self.code_lab.concepts.is_empty() {
            return;
        }
        let len = self.code_lab.concepts.len() as isize;
        self.code_lab.concept_index =
            (self.code_lab.concept_index as isize + delta).rem_euclid(len) as usize;
    }

    /// Califica el concepto actual y lo saca de la cola de repaso.
    pub fn rate_current_concept(&mut self, rating: ReviewRating) -> Result<(), BasicError> {
        let Some(concept) = self
            .code_lab
            .concepts
            .get(self.code_lab.concept_index)
            .cloned()
        else {
            self.status = "No hay conceptos pendientes.".to_string();
            return Ok(());
        };
        let index = self.code_lab.concept_index;
        let outcome = CodeLabService::new(&mut self.database).rate_concept(concept.id, rating)?;
        self.code_lab.concepts.remove(index);
        if index >= self.code_lab.concepts.len() && !self.code_lab.concepts.is_empty() {
            self.code_lab.concept_index = self.code_lab.concepts.len() - 1;
        }
        self.code_lab.stats = CodeLabService::new(&mut self.database).stats()?;
        self.status = format!(
            "{}: próximo repaso en {} días.",
            concept.concept, outcome.due_in_days
        );
        Ok(())
    }

    pub fn open_lesson(&mut self, lesson_id: i64) -> Result<(), BasicError> {
        self.flush_lab_time()?;
        let view = {
            let mut service = CodeLabService::new(&mut self.database);
            let Some(view) = service.lesson_view(lesson_id)? else {
                self.status = "La lección ya no existe.".to_string();
                return Ok(());
            };
            service.open_lesson(lesson_id)?;
            view
        };
        let answers = vec![None; view.detail.questions.len()];
        let title = view.detail.lesson.title.clone();
        self.code_lab.lesson = Some(LessonWorkspace {
            view,
            answers,
            question: 0,
            content_scroll: 0,
            result: None,
            status: "Responde las preguntas y pulsa Enter para enviar.".to_string(),
        });
        if self.screen != Screen::Lesson {
            self.push_previous();
        }
        self.screen = Screen::Lesson;
        self.start_lab_clock();
        self.status = format!("Lección abierta: {title}");
        Ok(())
    }

    pub fn move_lesson_question(&mut self, delta: isize) {
        let Some(lesson) = &mut self.code_lab.lesson else {
            return;
        };
        if lesson.view.detail.questions.is_empty() {
            return;
        }
        let len = lesson.view.detail.questions.len() as isize;
        lesson.question = (lesson.question as isize + delta).rem_euclid(len) as usize;
    }

    pub fn select_lesson_answer(&mut self, answer: usize) {
        let Some(lesson) = &mut self.code_lab.lesson else {
            return;
        };
        if lesson
            .view
            .detail
            .questions
            .get(lesson.question)
            .is_some_and(|question| answer < question.options.len())
        {
            lesson.answers[lesson.question] = Some(answer);
        }
    }

    pub fn scroll_lesson_content(&mut self, delta: isize) {
        if let Some(lesson) = &mut self.code_lab.lesson {
            lesson.content_scroll = (lesson.content_scroll as isize + delta).max(0) as usize;
        }
    }

    pub fn submit_lesson_quiz(&mut self) -> Result<(), BasicError> {
        let Some(lesson) = &self.code_lab.lesson else {
            return Ok(());
        };
        let lesson_id = lesson.view.detail.lesson.id;
        let answers = lesson.answers.clone();
        let result = CodeLabService::new(&mut self.database).submit_quiz(lesson_id, &answers)?;
        let passed = result.perfect();
        let correct = result.correct;
        let total = result.total;
        if let Some(lesson) = &mut self.code_lab.lesson {
            lesson.result = Some(result);
            lesson.status = format!(
                "Cuestionario: {correct}/{total} · {}",
                if passed {
                    "lección completada"
                } else {
                    "repasa las respuestas falladas"
                }
            );
        }
        self.refresh_library()?;
        self.refresh_code_lab()?;
        self.status = if passed {
            "Cuestionario superado. c sigue con la lección.".to_string()
        } else {
            "Cuestionario registrado; la lección necesita repaso.".to_string()
        };
        Ok(())
    }

    pub fn start_new_note_prompt(&mut self) {
        let technology = match self.screen {
            Screen::Technology(id) => Some(id),
            Screen::Learn => self.hub_selected(),
            Screen::Study(key) => Some(key.technology),
            _ => None,
        };
        let input = technology
            .map(|id| format!("{}/", self.technology_folder(id)))
            .unwrap_or_default();
        self.prompt = Some(Prompt {
            kind: PromptKind::NewNote,
            title: "Nueva nota (ruta relativa, Enter para crear)",
            input,
        });
    }

    /// Crea una nota enlazada con un elemento de Code Lab, o abre la que ya
    /// existe. Nunca sobrescribe archivos del vault.
    pub fn start_code_lab_note_prompt(
        &mut self,
        item_type: NoteItemType,
        item_id: i64,
    ) -> Result<(), BasicError> {
        if let Some(link) = CodeLabService::new(&mut self.database).note_link(item_type, item_id)? {
            let indexed = catalog::document_by_path(&self.database, &link.note_path)?
                .map(|document| document.id);
            if let Some(id) = indexed {
                self.open_document(id)?;
            } else {
                self.status = format!("Nota enlazada, aún sin indexar: {}", link.note_path);
            }
            return Ok(());
        }

        let draft = self.code_lab_note_draft(item_type, item_id)?;
        self.prompt = Some(Prompt {
            kind: PromptKind::CodeLabNote(draft.clone()),
            title: "Nota de Code Lab (ruta relativa, Enter para crear)",
            input: draft.default_path,
        });
        Ok(())
    }

    /// Ruta de la nota enlazada, para mostrarla en la cabecera.
    pub fn linked_note_path(
        &self,
        item_type: NoteItemType,
        item_id: i64,
    ) -> Result<Option<String>, BasicError> {
        use crate::code_lab::infra::{item_language, note_link};
        let Some(language) = item_language(&self.database, item_type, item_id)? else {
            return Ok(None);
        };
        Ok(note_link(&self.database, &language, item_type, item_id)?.map(|link| link.note_path))
    }

    fn code_lab_note_draft(
        &mut self,
        item_type: NoteItemType,
        item_id: i64,
    ) -> Result<CodeLabNoteDraft, BasicError> {
        let service = CodeLabService::new(&mut self.database);
        let language = service
            .item_language(item_type, item_id)?
            .unwrap_or_else(|| DEFAULT_LANGUAGE.to_string());
        let template = note_template(&language);
        let marker = NoteBacklink {
            language: language.clone(),
            item_type,
            item_id,
        }
        .marker();
        let (title, body, default_path) = match item_type {
            NoteItemType::Lesson => {
                let view = service
                    .lesson_view(item_id)?
                    .ok_or_else(|| note_target_error("lección", item_id))?;
                let lesson = &view.detail.lesson;
                let body = format!(
                    "{marker}\n\n> Lección de {} · {}\n\n{}\n\n## {}\n\n{}\n\n## Contenido de la lección\n\n{}\n",
                    template.language,
                    lesson.display(),
                    lesson.summary,
                    template.concepts_heading,
                    bullet_list(&lesson.concepts),
                    lesson.content_md
                );
                (
                    lesson.title.clone(),
                    body,
                    format!("code-lab/{language}/{}.md", lesson.slug),
                )
            }
            NoteItemType::Exercise => {
                let exercise = service
                    .exercise_detail(item_id)?
                    .ok_or_else(|| note_target_error("ejercicio", item_id))?;
                let body = format!(
                    "{marker}\n\n> Ejercicio de {} · nivel {}\n\n{}\n\n## {}\n\n{}\n\n## Pistas\n\n{}\n\n## Código inicial\n\n```{}\n{}\n```\n\n## {}\n\nEscribe aquí tus pruebas y resultados.\n",
                    template.language,
                    exercise.level,
                    exercise.description_md,
                    template.concepts_heading,
                    bullet_list(&exercise.concepts),
                    bullet_list(&exercise.hints),
                    template.code_fence,
                    exercise.starter_code,
                    template.practice_heading
                );
                (
                    exercise.title.clone(),
                    body,
                    format!("code-lab/{language}/ejercicio-{}.md", exercise.slug),
                )
            }
            NoteItemType::Concept => {
                let concept = service
                    .concept(item_id)?
                    .ok_or_else(|| note_target_error("concepto", item_id))?;
                let body = format!(
                    "{marker}\n\n> Concepto de {} · nivel {} · repasado {} vez/veces\n\nEste concepto aparece en lecciones y ejercicios. Añade aquí tus propias notas y ejemplos.\n\n## {}\n\n```{}\n{}\n```\n",
                    concept.language,
                    concept.level,
                    concept.lapses,
                    template.practice_heading,
                    template.code_fence,
                    template.example_comment()
                );
                (
                    concept.concept.clone(),
                    body,
                    format!("code-lab/{}/concepto-{}.md", concept.language, concept.id),
                )
            }
        };
        Ok(CodeLabNoteDraft {
            language,
            item_type,
            item_id,
            title,
            body,
            default_path,
        })
    }

    pub fn prompt_push(&mut self, character: char) {
        if let Some(prompt) = &mut self.prompt {
            prompt.input.push(character);
        }
    }

    pub fn prompt_pop(&mut self) {
        if let Some(prompt) = &mut self.prompt {
            prompt.input.pop();
        }
    }

    pub fn prompt_cancel(&mut self) {
        self.prompt = None;
    }

    pub fn prompt_submit(&mut self) -> Result<(), BasicError> {
        let Some(prompt) = self.prompt.take() else {
            return Ok(());
        };
        match prompt.kind {
            PromptKind::NewNote => {
                let created = notes::create_note(&self.config, &prompt.input, None)?;
                let report = index::index_vault(&mut self.database, &self.config)?;
                self.status = format!("Nota creada: {} · {}", created.relative, report.summary());
                let id = self
                    .database
                    .connection()
                    .query_row(
                        "SELECT id FROM documents WHERE path = ?1",
                        [&created.relative],
                        |row| row.get::<_, i64>(0),
                    )
                    .ok();
                if let Some(id) = id {
                    self.open_document(id)?;
                } else {
                    self.refresh()?;
                }
            }
            PromptKind::CodeLabNote(draft) => {
                let relative = notes::normalize_note_path(&prompt.input)?;
                let body = notes::render_note_body(&self.config, &draft.title, &draft.body);
                let created = notes::create_note_with_body(&self.config, &relative, &body)?;
                let report = index::index_vault(&mut self.database, &self.config)?;
                let document_id = catalog::document_by_path(&self.database, &created.relative)?
                    .map(|document| document.id);
                let link = NoteLink {
                    language: draft.language,
                    item_type: draft.item_type,
                    item_id: draft.item_id,
                    note_path: created.relative.clone(),
                    document_id,
                };
                CodeLabService::new(&mut self.database).save_note_link(&link)?;
                self.status = format!(
                    "Nota de Code Lab creada: {} · {}",
                    created.relative,
                    report.summary()
                );
                if let Some(id) = document_id {
                    self.open_document(id)?;
                } else {
                    self.refresh()?;
                }
            }
        }
        Ok(())
    }

    pub fn toggle_pomodoro(&mut self) -> Result<(), BasicError> {
        if self.pomodoro.running {
            self.pomodoro.running = false;
            self.status = "Pomodoro en pausa.".to_string();
            return Ok(());
        }

        if self.pomodoro.session_id.is_none() {
            self.pomodoro.label = match self.screen {
                Screen::Exercise => self
                    .code_lab
                    .workspace
                    .as_ref()
                    .map(|workspace| workspace.exercise.title.clone()),
                Screen::Lesson => self
                    .code_lab
                    .lesson
                    .as_ref()
                    .map(|lesson| lesson.view.title().to_string()),
                Screen::Study(key) => Some(key.spec().title.to_string()),
                _ => None,
            };
            let (document_id, category) = self.focus_document().unzip();
            if self.pomodoro.label.is_none() {
                self.pomodoro.label = document_id
                    .and_then(|id| self.document(id))
                    .map(|document| document.title.clone());
            }
            self.pomodoro.document_id = document_id;
            self.pomodoro.category = category;
            self.pomodoro.session_id = Some(catalog::start_pomodoro(
                &self.database,
                self.pomodoro.phase.as_str(),
                self.pomodoro.planned_seconds,
                self.pomodoro.cycle + 1,
                self.pomodoro.document_id,
                self.pomodoro.category.as_deref(),
            )?);
        }
        self.pomodoro.running = true;
        self.pomodoro.last_tick = Instant::now();
        self.status = format!("{} en marcha.", self.pomodoro.phase.label());
        Ok(())
    }

    pub fn reset_pomodoro(&mut self) -> Result<(), BasicError> {
        self.finish_pomodoro("cancelled")?;
        self.pomodoro.phase = PomodoroPhase::Focus;
        self.pomodoro.running = false;
        self.pomodoro.cycle = 0;
        self.pomodoro.label = None;
        self.reset_phase_duration();
        self.status = "Pomodoro reiniciado.".to_string();
        Ok(())
    }

    pub fn skip_pomodoro(&mut self) -> Result<(), BasicError> {
        self.finish_pomodoro("cancelled")?;
        self.advance_phase(false)?;
        self.status = "Fase saltada.".to_string();
        Ok(())
    }

    /// Avanza el reloj del Pomodoro; la UI llama a este método cada 250 ms.
    pub fn tick(&mut self) -> Result<(), BasicError> {
        if !self.pomodoro.running {
            return Ok(());
        }
        let elapsed = self.pomodoro.last_tick.elapsed().as_secs() as i64;
        if elapsed <= 0 {
            return Ok(());
        }
        self.pomodoro.last_tick = Instant::now();
        self.pomodoro.remaining_seconds -= elapsed;
        if self.pomodoro.remaining_seconds <= 0 {
            self.pomodoro.remaining_seconds = 0;
            self.finish_pomodoro("completed")?;
            self.advance_phase(true)?;
        }
        Ok(())
    }

    fn finish_pomodoro(&mut self, status: &str) -> Result<(), BasicError> {
        let Some(session_id) = self.pomodoro.session_id.take() else {
            return Ok(());
        };
        let actual = (self.pomodoro.planned_seconds - self.pomodoro.remaining_seconds).max(0);
        catalog::finish_pomodoro(
            &self.database,
            session_id,
            actual,
            status,
            self.pomodoro.phase.as_str(),
            self.pomodoro.document_id,
            self.pomodoro.category.as_deref(),
        )?;
        if status == "completed" {
            self.stats = catalog::dashboard_stats(&self.database)?;
        }
        Ok(())
    }

    fn advance_phase(&mut self, completed: bool) -> Result<(), BasicError> {
        if self.pomodoro.phase == PomodoroPhase::Focus {
            if completed {
                self.pomodoro.cycle += 1;
            }
            let long = completed
                && self.pomodoro.cycle > 0
                && self.pomodoro.cycle % self.config.pomodoro.long_break_every as i64 == 0;
            self.pomodoro.phase = if long {
                PomodoroPhase::LongBreak
            } else {
                PomodoroPhase::ShortBreak
            };
        } else {
            self.pomodoro.phase = PomodoroPhase::Focus;
        }
        self.reset_phase_duration();
        self.pomodoro.running = self.config.pomodoro.auto_start_next;
        if self.pomodoro.running {
            self.pomodoro.session_id = Some(catalog::start_pomodoro(
                &self.database,
                self.pomodoro.phase.as_str(),
                self.pomodoro.planned_seconds,
                self.pomodoro.cycle + 1,
                self.pomodoro.document_id,
                self.pomodoro.category.as_deref(),
            )?);
            self.pomodoro.last_tick = Instant::now();
        }
        Ok(())
    }

    fn reset_phase_duration(&mut self) {
        let seconds = phase_seconds(&self.config, self.pomodoro.phase);
        self.pomodoro.planned_seconds = seconds;
        self.pomodoro.remaining_seconds = seconds;
    }
}

fn phase_from_str(value: &str) -> Option<PomodoroPhase> {
    match value {
        "focus" => Some(PomodoroPhase::Focus),
        "short_break" => Some(PomodoroPhase::ShortBreak),
        "long_break" => Some(PomodoroPhase::LongBreak),
        _ => None,
    }
}

pub fn phase_seconds(config: &Config, phase: PomodoroPhase) -> i64 {
    let minutes = match phase {
        PomodoroPhase::Focus => config.pomodoro.focus_minutes,
        PomodoroPhase::ShortBreak => config.pomodoro.short_break_minutes,
        PomodoroPhase::LongBreak => config.pomodoro.long_break_minutes,
    };
    minutes as i64 * 60
}

/// Nombre visible de un lenguaje de Code Lab.
pub fn language_name(code: &str) -> &str {
    TechnologyId::parse(code).map_or(code, |id| id.name())
}

fn note_target_error(kind: &str, id: i64) -> BasicError {
    BasicError::InvalidConfig {
        path: "code-lab/notes".into(),
        message: format!("{kind} {id} no encontrado"),
    }
}

fn bullet_list(items: &[String]) -> String {
    if items.is_empty() {
        return "- (ninguno)".to_string();
    }
    items
        .iter()
        .map(|item| format!("- {item}"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_clock(seconds: i64) -> String {
    let seconds = seconds.max(0);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// Vecino de `current` en una rueda formada por «todos» y las opciones.
fn cycle<T: Copy + PartialEq>(options: &[T], current: Option<T>, delta: isize) -> Option<T> {
    let index = current
        .and_then(|current| options.iter().position(|option| *option == current))
        .map_or(0, |index| index + 1);
    let next = (index as isize + delta).rem_euclid(options.len() as isize + 1) as usize;
    next.checked_sub(1).map(|index| options[index])
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    use crate::code_lab::domain::ItemType;
    use crate::paths::Paths;

    fn fixture() -> (TempDir, Config) {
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
        fs::create_dir_all(&config.vault).unwrap();
        fs::write(config.vault.join("nota.md"), "# Nota\n\nContenido.\n").unwrap();
        (temp, config)
    }

    #[test]
    fn recovers_an_interrupted_focus_session_in_pause() {
        let (_temp, config) = fixture();
        let database = Database::open_in_memory().unwrap();
        let session = catalog::start_pomodoro(&database, "focus", 300, 1, None, None).unwrap();

        let app = App::new(config, database).unwrap();
        assert_eq!(app.pomodoro.session_id, Some(session));
        assert!(!app.pomodoro.running);
        assert!(app.pomodoro.remaining_seconds > 0);
        assert!(app.status.contains("recuperada"));
    }

    #[test]
    fn closes_an_expired_focus_session_and_records_its_time() {
        let (_temp, config) = fixture();
        let database = Database::open_in_memory().unwrap();
        let session = catalog::start_pomodoro(&database, "focus", 300, 1, None, None).unwrap();
        database
            .connection()
            .execute(
                "UPDATE pomodoro_runtime SET started_at = started_at - 400 WHERE session_id = ?1",
                [session],
            )
            .unwrap();

        let app = App::new(config, database).unwrap();
        assert!(app.pomodoro.session_id.is_none());
        let recorded: i64 = app
            .database
            .connection()
            .query_row(
                "SELECT COALESCE(sum(study_seconds), 0) FROM daily_activity",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(recorded, 300, "actividad registrada");
        assert_eq!(app.stats.study_seconds_today, 300);
        assert!(catalog::pomodoro_runtime(&app.database).unwrap().is_none());
    }

    #[test]
    fn clock_is_zero_padded() {
        assert_eq!(format_clock(0), "00:00");
        assert_eq!(format_clock(65), "01:05");
    }

    #[test]
    fn code_lab_lists_easy_exercises_and_opens_without_an_attempt() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.code_lab.language = TechnologyId::parse("csharp");
        app.open_code_lab_screen().unwrap();
        // De entrada no se esconde ninguna dificultad.
        assert_eq!(app.code_lab.exercises.len(), 6);
        app.set_difficulty(Difficulty::Easy).unwrap();
        assert_eq!(app.code_lab.exercises.len(), 3);
        assert!(
            app.code_lab
                .exercises
                .iter()
                .all(|exercise| exercise.difficulty == Difficulty::Easy)
        );

        app.open_selected_exercise().unwrap();
        assert_eq!(app.screen, Screen::Exercise);
        let workspace = app.code_lab.workspace.as_ref().unwrap();
        assert_eq!(workspace.progress.attempts, 0);
        assert!(workspace.code.contains("TODO"));
        assert!(workspace.result.is_none());
    }

    #[test]
    fn code_lab_filters_all_difficulties() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.code_lab.language = TechnologyId::parse("csharp");
        app.open_code_lab_screen().unwrap();
        // De entrada no se esconde ninguna dificultad.
        assert_eq!(app.code_lab.exercises.len(), 6);
        app.set_difficulty(Difficulty::Easy).unwrap();
        assert_eq!(app.code_lab.exercises.len(), 3);

        app.set_difficulty(Difficulty::Medium).unwrap();
        assert_eq!(app.code_lab.exercises.len(), 2);
        assert!(
            app.code_lab
                .exercises
                .iter()
                .all(|exercise| exercise.difficulty == Difficulty::Medium)
        );

        app.set_difficulty(Difficulty::Hard).unwrap();
        assert_eq!(app.code_lab.exercises.len(), 1);
        assert_eq!(app.code_lab.exercises[0].slug, "frecuencias-palabras");

        // Siguen los demás lenguajes; sin ninguno elegido se ven todos.
        for language in ["cpp", "rust", "python", "java", "html-css", "sql", "linux"] {
            app.cycle_lab_language(1).unwrap();
            assert_eq!(app.code_lab.language, TechnologyId::parse(language));
        }
        app.cycle_lab_language(1).unwrap();
        assert_eq!(app.code_lab.language, None);
        assert!(app.code_lab.exercises.len() > 1);
        app.cycle_lab_language(1).unwrap();
        assert_eq!(app.code_lab.language, TechnologyId::parse("js"));
        assert!(
            app.code_lab
                .exercises
                .iter()
                .all(|exercise| exercise.language == "javascript")
        );
    }

    #[test]
    #[ignore = "requiere el SDK de .NET instalado"]
    fn real_sdk_solves_the_first_easy_exercise() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.open_code_lab_screen().unwrap();
        app.open_selected_exercise().unwrap();
        let id = app.code_lab.workspace.as_ref().unwrap().exercise.id;
        let solution = CodeLabService::new(&mut app.database)
            .solution(id)
            .unwrap()
            .unwrap();
        app.save_exercise_code(&solution).unwrap();
        app.request_exercise_run(&solution);
        app.run_pending().unwrap();

        let workspace = app.code_lab.workspace.as_ref().unwrap();
        assert!(
            workspace.result.as_ref().unwrap().passed(),
            "{:?}",
            workspace.status
        );
        assert_eq!(workspace.progress.best_tests_passed, 4);
    }

    #[test]
    #[ignore = "requiere el SDK de .NET instalado"]
    fn real_sdk_solves_every_catalogued_exercise() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.open_code_lab_screen().unwrap();

        for difficulty in Difficulty::ALL {
            app.set_difficulty(difficulty).unwrap();
            let ids: Vec<i64> = app
                .code_lab
                .exercises
                .iter()
                .map(|exercise| exercise.id)
                .collect();
            for id in ids {
                app.open_exercise(id).unwrap();
                let slug = app
                    .code_lab
                    .workspace
                    .as_ref()
                    .unwrap()
                    .exercise
                    .slug
                    .clone();
                let solution = CodeLabService::new(&mut app.database)
                    .solution(id)
                    .unwrap()
                    .unwrap();
                app.save_exercise_code(&solution).unwrap();
                app.request_exercise_run(&solution);
                app.run_pending().unwrap();
                let workspace = app.code_lab.workspace.as_ref().unwrap();
                assert!(
                    workspace.result.as_ref().unwrap().passed(),
                    "{slug}: {:?}",
                    workspace.result.as_ref().unwrap().cases
                );
            }
        }

        // Siguen los demás lenguajes; sin ninguno elegido se ven todos.
        for language in ["cpp", "rust", "python", "java", "html-css", "sql", "linux"] {
            app.cycle_lab_language(1).unwrap();
            assert_eq!(app.code_lab.language, TechnologyId::parse(language));
        }
        app.cycle_lab_language(1).unwrap();
        assert_eq!(app.code_lab.language, None);
        assert!(app.code_lab.exercises.len() > 1);
        app.cycle_lab_language(1).unwrap();
        assert_eq!(app.code_lab.language, TechnologyId::parse("js"));
        assert!(
            app.code_lab
                .exercises
                .iter()
                .all(|exercise| exercise.language == "javascript")
        );
    }

    #[test]
    fn applying_an_outcome_records_attempt_and_draft() {
        use crate::code_lab::domain::AttemptStatus;

        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.open_code_lab_screen().unwrap();
        let id = app.code_lab.exercises[0].id;
        app.open_exercise(id).unwrap();

        let outcome = RunOutcome {
            status: AttemptStatus::Passed,
            sdk_version: Some("10.0.400".to_string()),
            compile_ok: Some(true),
            tests_passed: 4,
            tests_total: 4,
            duration_ms: 500,
            executions: Vec::new(),
            cases: Vec::new(),
        };
        app.apply_outcome(id, "solución propia", outcome).unwrap();
        let workspace = app.code_lab.workspace.as_ref().unwrap();
        assert!(workspace.result.as_ref().unwrap().passed());
        assert_eq!(workspace.progress.attempts, 1);
        assert_eq!(workspace.progress.best_tests_passed, 4);
        assert_eq!(workspace.code, "solución propia");
        assert_eq!(
            CodeLabService::new(&mut app.database)
                .draft(id)
                .unwrap()
                .as_deref(),
            Some("solución propia")
        );
    }

    #[test]
    fn lesson_quiz_completes_only_when_every_answer_is_right() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        let lesson_id = {
            let mut service = CodeLabService::new(&mut app.database);
            service.seed().unwrap();
            service.lessons().unwrap()[0].id
        };
        app.open_lesson(lesson_id).unwrap();
        assert_eq!(app.screen, Screen::Lesson);
        let progress = CodeLabService::new(&mut app.database)
            .lesson_view(lesson_id)
            .unwrap()
            .unwrap()
            .progress;
        assert_ne!(
            progress.status,
            crate::code_lab::domain::LessonStatus::Completed
        );

        let correct: Vec<usize> = app
            .code_lab
            .lesson
            .as_ref()
            .unwrap()
            .view
            .detail
            .questions
            .iter()
            .map(|question| question.correct_index)
            .collect();
        for (index, answer) in correct.iter().enumerate() {
            app.code_lab.lesson.as_mut().unwrap().question = index;
            app.select_lesson_answer(*answer);
        }
        app.submit_lesson_quiz().unwrap();
        assert!(
            app.code_lab
                .lesson
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .perfect()
        );
        let progress = CodeLabService::new(&mut app.database)
            .lesson_view(lesson_id)
            .unwrap()
            .unwrap()
            .progress;
        assert_eq!(
            progress.status,
            crate::code_lab::domain::LessonStatus::Completed
        );
        assert!(progress.completed_at.is_some());
    }

    #[test]
    fn code_lab_note_prompt_creates_a_linked_markdown_note() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        let lesson_id = {
            let mut service = CodeLabService::new(&mut app.database);
            service.seed().unwrap();
            service.lessons().unwrap()[0].id
        };

        app.start_code_lab_note_prompt(NoteItemType::Lesson, lesson_id)
            .unwrap();
        assert!(app.prompt.is_some());
        app.prompt.as_mut().unwrap().input = "code-lab/mi-leccion.md".to_string();
        app.prompt_submit().unwrap();

        let path = app.config.vault.join("code-lab/mi-leccion.md");
        let body = fs::read_to_string(&path).unwrap();
        assert!(body.contains("# "));
        assert!(body.contains("Contenido de la lección"));
        assert_eq!(app.screen, Screen::Reader);
        assert_eq!(
            app.linked_note_path(NoteItemType::Lesson, lesson_id)
                .unwrap()
                .as_deref(),
            Some("code-lab/mi-leccion.md")
        );

        // Una segunda petición abre la nota existente en vez de crear otra.
        app.start_code_lab_note_prompt(NoteItemType::Lesson, lesson_id)
            .unwrap();
        assert!(app.prompt.is_none());
        assert_eq!(app.screen, Screen::Reader);
    }

    #[test]
    fn reader_can_return_to_the_note_source() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        let lesson_id = {
            let mut service = CodeLabService::new(&mut app.database);
            service.seed().unwrap();
            service.lessons().unwrap()[0].id
        };
        app.start_code_lab_note_prompt(NoteItemType::Lesson, lesson_id)
            .unwrap();
        app.prompt_submit().unwrap();

        let source = app.reader.as_ref().unwrap().source.clone().unwrap();
        assert_eq!(source.item_type, NoteItemType::Lesson);
        assert_eq!(source.item_id, lesson_id);
        app.open_note_source().unwrap();
        assert_eq!(app.screen, Screen::Lesson);
        assert_eq!(
            app.code_lab.lesson.as_ref().unwrap().view.detail.lesson.id,
            lesson_id
        );
    }

    #[test]
    fn rating_a_concept_advances_the_review_queue() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        let lesson = CodeLabService::new(&mut app.database).lessons().unwrap()[0].id;
        app.open_lesson(lesson).unwrap();
        app.open_concept_review_screen().unwrap();
        let total = app.code_lab.concepts.len();
        assert!(total > 0);
        let due_before = app.code_lab.stats.concepts_due;
        let first = app.code_lab.concepts[0].concept.clone();
        app.rate_current_concept(ReviewRating::Good).unwrap();
        assert_eq!(app.code_lab.concepts.len(), total - 1);
        assert!(
            !app.code_lab
                .concepts
                .iter()
                .any(|item| item.concept == first)
        );
        assert_eq!(app.code_lab.stats.concepts_due, due_before - 1);
    }

    #[test]
    fn back_from_the_reader_returns_to_the_list() {
        let (_temp, config) = fixture();
        let mut database = Database::open_in_memory().unwrap();
        index::index_vault(&mut database, &config).unwrap();
        let mut app = App::new(config, database).unwrap();
        app.set_screen(Screen::Documents).unwrap();
        app.open_selected().unwrap();
        assert_eq!(app.screen, Screen::Reader);
        app.back().unwrap();
        assert_eq!(app.screen, Screen::Documents);
    }

    #[test]
    fn explore_filter_keeps_only_favorites() {
        let (_temp, config) = fixture();
        fs::write(config.vault.join("otra.md"), "# Otra\n").unwrap();
        let mut database = Database::open_in_memory().unwrap();
        index::index_vault(&mut database, &config).unwrap();
        let mut app = App::new(config, database).unwrap();
        app.set_screen(Screen::Documents).unwrap();
        assert_eq!(app.documents.len(), 2);
        let id = app.documents[0].id;
        catalog::toggle_favorite(&app.database, id).unwrap();
        app.set_explore_filter(ExploreFilter::Favorites).unwrap();
        assert_eq!(app.documents.len(), 1);
        assert_eq!(app.documents[0].id, id);
    }

    #[test]
    fn quick_search_finds_screens_documents_and_exercises() {
        let (_temp, config) = fixture();
        let mut database = Database::open_in_memory().unwrap();
        index::index_vault(&mut database, &config).unwrap();
        let mut app = App::new(config, database).unwrap();
        let results = app.quick_search("suma").unwrap();
        assert!(
            results
                .iter()
                .any(|result| matches!(result.target, QuickTarget::Exercise(_)))
        );
        let results = app.quick_search("nota").unwrap();
        let document = results
            .iter()
            .find(|result| matches!(result.target, QuickTarget::Document(_)))
            .unwrap()
            .target
            .clone();
        app.open_quick(&document).unwrap();
        assert_eq!(app.screen, Screen::Reader);
        let screens = app.quick_search("").unwrap();
        assert!(
            screens
                .iter()
                .any(|result| result.target == QuickTarget::Screen(Screen::Progress))
        );
    }

    #[test]
    fn dashboard_knows_the_last_opened_exercise_and_pomodoro_history() {
        let (_temp, config) = fixture();
        let mut app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
        app.open_code_lab_screen().unwrap();
        app.open_selected_exercise().unwrap();
        let session = catalog::start_pomodoro(&app.database, "focus", 60, 1, None, None).unwrap();
        catalog::finish_pomodoro(&app.database, session, 60, "completed", "focus", None, None)
            .unwrap();
        app.set_screen(Screen::Dashboard).unwrap();
        assert!(
            app.code_lab_recent
                .iter()
                .any(|(item, _)| item.kind == ItemType::Exercise)
        );
        assert_eq!(app.pomodoro_history.len(), 1);
        assert_eq!(app.pomodoro_totals, (1, 1));
    }
}
