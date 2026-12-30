//! Catálogo de tecnologías: qué se ve en Aprender y dentro de cada una.
//!
//! El hub y la vista de una tecnología no guardan documentos propios. Se
//! reconstruyen a partir del índice cada vez que se recarga la pantalla y
//! solo conservan búsqueda, filtros, orden y posición.

use std::collections::HashMap;

use super::{App, QuickTarget, Screen};
use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::domain::{Document, LearningStatus, SearchScope};
use crate::error::BasicError;
use crate::infra::catalog;
use crate::route::{self, LessonKey, Route};
use crate::technology::classify::{ContentKind, Evidence, Level, is_landing, tokens};
use crate::technology::library::{self, Library, Profile, Shelf};
use crate::technology::{TechnologyId, home_of};

/// Orden de las tecnologías y de los documentos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    /// El de la biblioteca: registro en el hub, ruta en los documentos.
    #[default]
    Natural,
    Alphabetical,
    Activity,
}

impl Order {
    pub fn label(self) -> &'static str {
        match self {
            Self::Natural => "biblioteca",
            Self::Alphabetical => "A–Z",
            Self::Activity => "actividad",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Natural => Self::Alphabetical,
            Self::Alphabetical => Self::Activity,
            Self::Activity => Self::Natural,
        }
    }
}

/// Filtro por estado dentro de una tecnología.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusFilter {
    #[default]
    All,
    Pending,
    InProgress,
    Learned,
    NeedsReview,
    Favorites,
}

impl StatusFilter {
    const ALL: [Self; 6] = [
        Self::All,
        Self::Pending,
        Self::InProgress,
        Self::Learned,
        Self::NeedsReview,
        Self::Favorites,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "todos",
            Self::Pending => "pendientes",
            Self::InProgress => "en curso",
            Self::Learned => "aprendidos",
            Self::NeedsReview => "por repasar",
            Self::Favorites => "favoritos",
        }
    }

    fn matches(self, status: LearningStatus, favorite: bool) -> bool {
        match self {
            Self::All => true,
            Self::Pending => status == LearningStatus::Pending,
            Self::InProgress => status == LearningStatus::InProgress,
            Self::Learned => status == LearningStatus::Learned,
            Self::NeedsReview => status == LearningStatus::NeedsReview,
            Self::Favorites => favorite,
        }
    }
}

/// Filtro por dificultad. `Unknown` son los documentos que no la declaran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LevelFilter {
    #[default]
    All,
    Only(Level),
    Unknown,
}

impl LevelFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "todos",
            Self::Only(level) => level.label(),
            Self::Unknown => "sin nivel",
        }
    }

    fn matches(self, level: Option<Level>) -> bool {
        match self {
            Self::All => true,
            Self::Only(wanted) => level == Some(wanted),
            Self::Unknown => level.is_none(),
        }
    }
}

/// Secciones de una tecnología, en orden de lectura. Las dos últimas son
/// material de Code Lab, no documentos del vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    Overview,
    Fundamentals,
    Beginner,
    Intermediate,
    Advanced,
    /// Documentación cuyo nivel no se puede deducir.
    Documentation,
    Courses,
    Projects,
    Exercises,
    References,
    Lessons,
    Problems,
}

impl Section {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Punto de partida",
            Self::Fundamentals => "Fundamentos",
            Self::Beginner => "Principiante",
            Self::Intermediate => "Intermedio",
            Self::Advanced => "Avanzado",
            Self::Documentation => "Documentación",
            Self::Courses => "Cursos",
            Self::Projects => "Proyectos",
            Self::Exercises => "Ejercicios",
            Self::References => "Referencias",
            Self::Lessons => "Lecciones · Code Lab",
            Self::Problems => "Problemas · Code Lab",
        }
    }

    pub fn is_lab(self) -> bool {
        matches!(self, Self::Lessons | Self::Problems)
    }

    fn of(document: &Document, profile: &Profile, id: TechnologyId) -> Self {
        match profile.kind {
            ContentKind::Course => Self::Courses,
            ContentKind::Project => Self::Projects,
            ContentKind::Exercise => Self::Exercises,
            ContentKind::Reference => Self::References,
            ContentKind::Document => match profile.level {
                Some(Level::Fundamentals) => Self::Fundamentals,
                Some(Level::Beginner) => Self::Beginner,
                Some(Level::Intermediate) => Self::Intermediate,
                Some(Level::Advanced) => Self::Advanced,
                None if is_landing(&document.path, id) => Self::Overview,
                None => Self::Documentation,
            },
        }
    }
}

/// Sección con sus elementos, ya filtrados y ordenados.
#[derive(Debug, Clone)]
pub struct Group {
    pub section: Section,
    pub items: Vec<QuickTarget>,
}

/// Estado del hub.
#[derive(Debug, Default)]
pub struct HubState {
    pub query: String,
    pub order: Order,
    pub selected: Option<TechnologyId>,
}

/// Cómo se mira una tecnología.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TechnologyView {
    /// Módulos y lecciones en orden de estudio.
    #[default]
    Route,
    /// Todos sus documentos y ejercicios, por tipo y nivel.
    Material,
}

/// Estado de la vista de una tecnología.
#[derive(Debug, Default)]
pub struct TechnologyState {
    pub id: Option<TechnologyId>,
    pub view: TechnologyView,
    /// Lección seleccionada en la ruta.
    pub lesson: Option<LessonKey>,
    /// Lección cerrada de la que ya se ha avisado.
    pub(super) warned: Option<LessonKey>,
    pub(super) lessons: HashMap<TechnologyId, LessonKey>,
    pub query: String,
    pub status: StatusFilter,
    pub level: LevelFilter,
    pub order: Order,
    pub groups: Vec<Group>,
    pub selected: Option<QuickTarget>,
    /// Última posición en cada tecnología, para volver al mismo sitio.
    positions: HashMap<TechnologyId, QuickTarget>,
}

impl TechnologyState {
    pub fn items(&self) -> impl Iterator<Item = &QuickTarget> {
        self.groups.iter().flat_map(|group| &group.items)
    }

    pub fn filtered(&self) -> bool {
        !self.query.trim().is_empty()
            || self.status != StatusFilter::All
            || self.level != LevelFilter::All
    }

    fn position(&self) -> usize {
        self.items()
            .position(|item| Some(item) == self.selected.as_ref())
            .unwrap_or(0)
    }
}

/// Qué hacer a continuación con una tecnología.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextStep {
    pub target: QuickTarget,
    pub title: String,
    /// Ya se había empezado: es continuar, no empezar.
    pub started: bool,
}

pub(super) fn lesson_state(status: LessonStatus) -> LearningStatus {
    match status {
        LessonStatus::NotStarted => LearningStatus::Pending,
        LessonStatus::InProgress => LearningStatus::InProgress,
        LessonStatus::Completed => LearningStatus::Learned,
        LessonStatus::NeedsReview => LearningStatus::NeedsReview,
    }
}

pub(super) fn exercise_state(status: ExerciseStatus) -> LearningStatus {
    match status {
        ExerciseStatus::NotStarted => LearningStatus::Pending,
        ExerciseStatus::Attempted => LearningStatus::InProgress,
        ExerciseStatus::Solved => LearningStatus::Learned,
        ExerciseStatus::NeedsReview => LearningStatus::NeedsReview,
    }
}

fn difficulty_level(difficulty: Difficulty) -> Level {
    match difficulty {
        Difficulty::Easy => Level::Beginner,
        Difficulty::Medium => Level::Intermediate,
        Difficulty::Hard => Level::Advanced,
    }
}

/// Clave que ordena `2 Tema` antes que `10 Tema`.
fn natural_key(path: &str) -> Vec<(u64, String)> {
    path.split('/')
        .map(|part| {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            let name = part.to_lowercase();
            // El README de una carpeta va antes que sus subcarpetas.
            let first = name == "readme.md" || name == "index.md";
            match digits.parse() {
                Ok(number) => (number, name),
                Err(_) if first => (0, String::new()),
                Err(_) => (u64::MAX, name),
            }
        })
        .collect()
}

fn normalized(value: &str) -> String {
    tokens(value).join(" ")
}

impl App {
    /// Recarga los documentos vivos y el estado de cada tecnología.
    pub(super) fn refresh_library(&mut self) -> Result<(), BasicError> {
        self.catalog = catalog::list_documents(&self.database, None)?;
        self.library = Library::load(&self.database, &self.catalog)?;
        self.routes = route::load::load(
            &self.database,
            &self.config.vault,
            &self.catalog,
            &self.library,
            &mut self.headings,
        )?;
        Ok(())
    }

    pub fn document(&self, id: i64) -> Option<&Document> {
        self.catalog.iter().find(|document| document.id == id)
    }

    pub fn shelf(&self, id: TechnologyId) -> Option<&Shelf> {
        self.library.shelf(id)
    }

    // ── Hub ──────────────────────────────────────────────────────────────

    /// Tecnologías visibles en dos bloques: con contenido y sin él. Las
    /// favoritas van primero dentro de cada bloque.
    pub fn hub_groups(&self) -> (Vec<TechnologyId>, Vec<TechnologyId>) {
        let query = normalized(&self.hub.query);
        let mut shelves: Vec<&Shelf> = self
            .library
            .shelves
            .iter()
            .filter(|shelf| {
                let technology = shelf.id.get();
                query.is_empty()
                    || normalized(technology.name).contains(&query)
                    || technology
                        .names
                        .iter()
                        .chain(technology.folders)
                        .any(|name| name.starts_with(&query))
            })
            .collect();
        match self.hub.order {
            Order::Natural => {}
            Order::Alphabetical => shelves.sort_by_key(|shelf| shelf.id.name().to_lowercase()),
            Order::Activity => shelves.sort_by_key(|shelf| std::cmp::Reverse(shelf.last_activity)),
        }
        shelves.sort_by_key(|shelf| !shelf.favorite);
        let (filled, empty): (Vec<&Shelf>, Vec<&Shelf>) =
            shelves.into_iter().partition(|shelf| !shelf.is_empty());
        let ids = |shelves: Vec<&Shelf>| shelves.into_iter().map(|shelf| shelf.id).collect();
        (ids(filled), ids(empty))
    }

    /// Tecnología seleccionada; si el filtro la oculta, la primera visible.
    pub fn hub_selected(&self) -> Option<TechnologyId> {
        let (filled, empty) = self.hub_groups();
        let mut visible = filled.iter().chain(&empty);
        self.hub
            .selected
            .filter(|id| visible.clone().any(|other| other == id))
            .or_else(|| visible.next().copied())
    }

    /// Mueve la selección del hub. `rows` salta filas de la cuadrícula, que
    /// tiene `columns` columnas y empieza una fila nueva en cada bloque.
    pub fn move_hub(&mut self, horizontal: isize, rows: isize, columns: usize) {
        let (filled, empty) = self.hub_groups();
        let grid: Vec<&[TechnologyId]> = filled
            .chunks(columns.max(1))
            .chain(empty.chunks(columns.max(1)))
            .collect();
        let flat: Vec<TechnologyId> = filled.iter().chain(&empty).copied().collect();
        let Some(current) = self.hub_selected() else {
            return;
        };
        self.hub.selected = if rows == 0 {
            let position = flat.iter().position(|id| *id == current).unwrap_or(0) as isize;
            let next = (position + horizontal).rem_euclid(flat.len() as isize);
            Some(flat[next as usize])
        } else {
            let (row, column) = grid
                .iter()
                .enumerate()
                .find_map(|(row, ids)| {
                    ids.iter()
                        .position(|id| *id == current)
                        .map(|column| (row, column))
                })
                .unwrap_or((0, 0));
            let row = (row as isize + rows).clamp(0, grid.len() as isize - 1) as usize;
            Some(grid[row][column.min(grid[row].len() - 1)])
        };
    }

    /// Va a la primera o a la última tecnología visible.
    pub fn select_hub_edge(&mut self, last: bool) {
        let (filled, empty) = self.hub_groups();
        let mut visible = filled.into_iter().chain(empty);
        self.hub.selected = if last { visible.last() } else { visible.next() };
    }

    pub fn cycle_hub_order(&mut self) {
        self.hub.order = self.hub.order.next();
        self.status = format!("Tecnologías por {}.", self.hub.order.label());
    }

    pub fn toggle_technology_favorite(&mut self, id: TechnologyId) -> Result<(), BasicError> {
        let favorite = library::toggle_favorite(&self.database, id, catalog::unix_now())?;
        self.status = if favorite {
            format!("{id} añadido a favoritos.")
        } else {
            format!("{id} quitado de favoritos.")
        };
        // Al fijarla cambia de sitio; la selección la acompaña.
        self.hub.selected = Some(id);
        self.refresh_library()
    }

    pub fn open_technology(&mut self, id: TechnologyId) -> Result<(), BasicError> {
        self.hub.selected = Some(id);
        self.set_screen(Screen::Technology(id))
    }

    /// Siguiente paso: la lección que quedó a medias o la primera por
    /// estudiar de la ruta.
    pub fn next_step(&self, id: TechnologyId) -> Option<NextStep> {
        self.route_step(id)
    }

    pub fn continue_technology(&mut self, id: TechnologyId) -> Result<(), BasicError> {
        match self.next_step(id) {
            Some(step) => {
                self.hub.selected = Some(id);
                self.open_quick(&step.target)
            }
            None => {
                self.status = format!("No hay nada pendiente de {id}.");
                Ok(())
            }
        }
    }

    /// Va a Code Lab con el siguiente problema ya seleccionado.
    pub fn practice(&mut self, id: TechnologyId) -> Result<(), BasicError> {
        let next = self
            .route(id)
            .into_iter()
            .flat_map(Route::lessons)
            .find_map(|lesson| lesson.next_exercise())
            .map(|exercise| (exercise.id, exercise.difficulty));
        let Some((exercise, difficulty)) = next else {
            self.status = if self
                .shelf(id)
                .is_some_and(|shelf| !shelf.exercises.is_empty())
            {
                format!("Todos los ejercicios de {id} están completados.")
            } else {
                format!("{id} no tiene ejercicios en Code Lab todavía.")
            };
            return Ok(());
        };
        self.code_lab.difficulty = Some(difficulty);
        self.code_lab.language = Some(id);
        self.code_lab.focus = None;
        self.set_screen(Screen::CodeLab)?;
        self.code_lab.selected = self
            .code_lab
            .exercises
            .iter()
            .position(|item| item.id == exercise)
            .unwrap_or(0);
        Ok(())
    }

    /// Tecnologías con material, de la más reciente a la menos trabajada.
    pub fn study_technologies(&self) -> Vec<TechnologyId> {
        let mut shelves: Vec<&Shelf> = self
            .library
            .shelves
            .iter()
            .filter(|shelf| !shelf.is_empty())
            .collect();
        shelves.sort_by_key(|shelf| {
            (
                std::cmp::Reverse(shelf.last_activity),
                std::cmp::Reverse(shelf.progress().1),
            )
        });
        shelves.into_iter().map(|shelf| shelf.id).collect()
    }

    // ── Tecnología ───────────────────────────────────────────────────────

    /// Todos sus documentos con su sección, en orden de lectura.
    fn technology_documents(&self, id: TechnologyId) -> Vec<(&Document, Section)> {
        let mut documents: Vec<(&Document, Section)> = self
            .catalog
            .iter()
            .filter_map(|document| {
                let profile = self.library.profile(document.id)?;
                profile.evidence(id)?;
                Some((document, Section::of(document, profile, id)))
            })
            .collect();
        documents.sort_by_cached_key(|(document, section)| (*section, natural_key(&document.path)));
        documents
    }

    /// Niveles que de verdad aparecen en una tecnología: solo se ofrecen
    /// filtros que devuelven algo.
    pub fn technology_levels(&self, id: TechnologyId) -> Vec<LevelFilter> {
        let mut levels: Vec<Option<Level>> = self
            .technology_documents(id)
            .iter()
            .map(|(document, _)| {
                self.library
                    .profile(document.id)
                    .and_then(|profile| profile.level)
            })
            .collect();
        if let Some(shelf) = self.shelf(id) {
            levels.extend(shelf.lessons.iter().map(|_| None));
            levels.extend(
                shelf
                    .exercises
                    .iter()
                    .map(|exercise| Some(difficulty_level(exercise.difficulty))),
            );
        }
        let mut filters = vec![LevelFilter::All];
        filters.extend(
            Level::ALL
                .into_iter()
                .filter(|level| levels.contains(&Some(*level)))
                .map(LevelFilter::Only),
        );
        if filters.len() > 1 && levels.contains(&None) {
            filters.push(LevelFilter::Unknown);
        }
        filters
    }

    /// Prepara la vista al entrar: otra tecnología empieza sin filtros.
    pub(super) fn enter_technology(&mut self, id: TechnologyId) {
        if self.technology.id == Some(id) {
            return;
        }
        let positions = std::mem::take(&mut self.technology.positions);
        let lessons = std::mem::take(&mut self.technology.lessons);
        self.technology = TechnologyState {
            id: Some(id),
            order: self.technology.order,
            selected: positions.get(&id).cloned(),
            lesson: lessons.get(&id).copied(),
            lessons,
            positions,
            ..TechnologyState::default()
        };
    }

    /// Reconstruye las secciones y deja en `documents` los documentos
    /// visibles, en el mismo orden, para leerlos seguidos.
    pub(super) fn refresh_technology(&mut self, id: TechnologyId) -> Result<(), BasicError> {
        self.enter_technology(id);
        let query = normalized(&self.technology.query);
        let matching: Vec<i64> = if query.is_empty() {
            Vec::new()
        } else {
            catalog::search_documents(&self.database, &self.technology.query, SearchScope::Content)?
                .iter()
                .map(|document| document.id)
                .collect()
        };
        let state = &self.technology;
        let (status, level) = (state.status, state.level);

        let mut documents: Vec<(Document, Section)> = self
            .technology_documents(id)
            .into_iter()
            .filter(|(document, _)| {
                let declared = self
                    .library
                    .profile(document.id)
                    .and_then(|profile| profile.level);
                status.matches(document.status, document.favorite)
                    && level.matches(declared)
                    && (query.is_empty()
                        || normalized(&document.title).contains(&query)
                        || normalized(&document.path).contains(&query)
                        || matching.contains(&document.id))
            })
            .map(|(document, section)| (document.clone(), section))
            .collect();
        match state.order {
            Order::Natural => {}
            Order::Alphabetical => documents
                .sort_by_cached_key(|(document, section)| (*section, normalized(&document.title))),
            Order::Activity => documents.sort_by_key(|(document, section)| {
                (*section, std::cmp::Reverse(document.last_opened_at))
            }),
        }

        let mut groups: Vec<Group> = Vec::new();
        let mut push = |section: Section, item: QuickTarget| match groups.last_mut() {
            Some(group) if group.section == section => group.items.push(item),
            _ => groups.push(Group {
                section,
                items: vec![item],
            }),
        };
        for (document, section) in &documents {
            push(*section, QuickTarget::Document(document.id));
        }
        if let Some(shelf) = self.library.shelf(id) {
            for lesson in &shelf.lessons {
                if status.matches(lesson_state(lesson.status), false)
                    && level.matches(None)
                    && normalized(&lesson.title).contains(&query)
                {
                    push(Section::Lessons, QuickTarget::Lesson(lesson.id));
                }
            }
            for exercise in &shelf.exercises {
                let text = format!("{} {}", exercise.title, exercise.topic);
                if status.matches(exercise_state(exercise.status), false)
                    && level.matches(Some(difficulty_level(exercise.difficulty)))
                    && normalized(&text).contains(&query)
                {
                    push(Section::Problems, QuickTarget::Exercise(exercise.id));
                }
            }
        }

        self.documents = documents
            .into_iter()
            .map(|(document, _)| document)
            .collect();
        self.technology.groups = groups;
        let kept = self
            .technology
            .selected
            .clone()
            .filter(|item| self.technology.items().any(|other| other == item));
        let selected = kept.or_else(|| self.technology.items().next().cloned());
        self.select_item(selected);
        Ok(())
    }

    fn select_item(&mut self, item: Option<QuickTarget>) {
        if let Some(QuickTarget::Document(id)) = item
            && let Some(index) = self.documents.iter().position(|other| other.id == id)
        {
            self.selected = index;
        }
        // Un filtro que no deja nada no borra la posición recordada.
        if let (Some(id), Some(item)) = (self.technology.id, &item) {
            self.technology.positions.insert(id, item.clone());
        }
        self.technology.selected = item;
    }

    /// Va a la tecnología del documento abierto, con él seleccionado.
    pub fn open_reader_technology(&mut self) -> Result<(), BasicError> {
        let Some(document) = self.reader.as_ref().map(|reader| reader.document.id) else {
            return Ok(());
        };
        let Some(id) = self.library.technology_of(document) else {
            self.status = "Este documento no tiene tecnología asociada.".to_string();
            return Ok(());
        };
        let lesson = self.lesson_of_document(document);
        if self.previous.last() == Some(&Screen::Technology(id)) {
            self.back()?;
        } else {
            self.open_technology(id)?;
        }
        self.follow_document(document);
        match lesson {
            Some(key) if key.technology == id => self.select_lesson(key),
            _ => self.technology.view = TechnologyView::Material,
        }
        Ok(())
    }

    /// Selecciona en la vista el documento que se estaba leyendo.
    pub(super) fn follow_document(&mut self, document_id: i64) {
        let item = QuickTarget::Document(document_id);
        if self.technology.items().any(|other| *other == item) {
            self.select_item(Some(item));
        }
    }

    pub fn move_technology_item(&mut self, delta: isize) {
        let items: Vec<QuickTarget> = self.technology.items().cloned().collect();
        if items.is_empty() {
            return;
        }
        let next =
            (self.technology.position() as isize + delta).rem_euclid(items.len() as isize) as usize;
        self.select_item(Some(items[next].clone()));
    }

    pub fn select_technology_edge(&mut self, last: bool) {
        let item = if last {
            self.technology.items().last().cloned()
        } else {
            self.technology.items().next().cloned()
        };
        if item.is_some() {
            self.select_item(item);
        }
    }

    /// Salta al principio de la sección siguiente o anterior.
    pub fn move_technology_section(&mut self, delta: isize) {
        let groups = &self.technology.groups;
        if groups.is_empty() {
            return;
        }
        let current = groups
            .iter()
            .position(|group| {
                self.technology
                    .selected
                    .as_ref()
                    .is_some_and(|item| group.items.contains(item))
            })
            .unwrap_or(0);
        let next = (current as isize + delta).rem_euclid(groups.len() as isize) as usize;
        let item = groups[next].items.first().cloned();
        self.select_item(item);
    }

    pub fn cycle_technology_status(&mut self) -> Result<(), BasicError> {
        let all = StatusFilter::ALL;
        let index = all
            .iter()
            .position(|filter| *filter == self.technology.status)
            .unwrap_or(0);
        self.technology.status = all[(index + 1) % all.len()];
        self.refresh()
    }

    pub fn cycle_technology_level(&mut self) -> Result<(), BasicError> {
        let Some(id) = self.technology.id else {
            return Ok(());
        };
        let levels = self.technology_levels(id);
        if levels.len() < 2 {
            self.status = format!("Los documentos de {id} no declaran dificultad.");
            return Ok(());
        }
        let index = levels
            .iter()
            .position(|filter| *filter == self.technology.level)
            .unwrap_or(0);
        self.technology.level = levels[(index + 1) % levels.len()];
        self.refresh()
    }

    pub fn cycle_technology_order(&mut self) -> Result<(), BasicError> {
        self.technology.order = self.technology.order.next();
        self.refresh()
    }

    /// Quita búsqueda y filtros. Devuelve si había algo que quitar.
    pub fn clear_technology_filters(&mut self) -> Result<bool, BasicError> {
        if !self.technology.filtered() {
            return Ok(false);
        }
        self.technology.query.clear();
        self.technology.status = StatusFilter::All;
        self.technology.level = LevelFilter::All;
        self.refresh()?;
        Ok(true)
    }

    pub fn toggle_technology_view(&mut self) {
        self.technology.view = match self.technology.view {
            TechnologyView::Route => TechnologyView::Material,
            TechnologyView::Material => TechnologyView::Route,
        };
    }

    /// Abre la lección o el elemento seleccionado, según la vista.
    pub fn open_technology_selection(&mut self) -> Result<(), BasicError> {
        let Some(id) = self.technology.id else {
            return Ok(());
        };
        if self.technology.view == TechnologyView::Material {
            return self.open_technology_item();
        }
        match self.route_selected(id) {
            Some(key) => self.enter_lesson(key),
            None => {
                self.status = "No hay lecciones que coincidan.".to_string();
                Ok(())
            }
        }
    }

    pub fn open_technology_item(&mut self) -> Result<(), BasicError> {
        match self.technology.selected.clone() {
            Some(item) => self.open_quick(&item),
            None => {
                self.status = "No hay nada que abrir con estos filtros.".to_string();
                Ok(())
            }
        }
    }

    /// Alterna el favorito del documento seleccionado.
    pub fn toggle_item_favorite(&mut self) -> Result<(), BasicError> {
        let Some(QuickTarget::Document(id)) = self.technology.selected else {
            self.status = "Solo los documentos pueden ser favoritos.".to_string();
            return Ok(());
        };
        let favorite = catalog::toggle_favorite(&self.database, id)?;
        self.status = if favorite {
            "Añadido a favoritos.".to_string()
        } else {
            "Quitado de favoritos.".to_string()
        };
        self.refresh()
    }

    /// Por qué el documento está en la tecnología abierta.
    pub fn evidence(&self, document_id: i64) -> Option<Evidence> {
        self.library
            .profile(document_id)?
            .evidence(self.technology.id?)
    }

    /// Carpeta donde crear una nota de esta tecnología: la que ya usa el
    /// vault o, si no hay ninguna, la sugerida en el registro.
    pub(super) fn technology_folder(&self, id: TechnologyId) -> String {
        home_of(
            id,
            self.technology_documents(id)
                .iter()
                .map(|(document, _)| document.path.as_str()),
        )
    }
}
