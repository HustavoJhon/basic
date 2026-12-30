//! Fuente única de atajos: la barra de estado, la ayuda y el menú de
//! acciones se generan desde aquí para que nunca se contradigan.

use crate::app::explorer::TechnologyView;
use crate::app::study::StudyStep;
use crate::app::{App, Screen};
use crate::technology::TechnologyId;
use crate::typing::{Task, Writing};

use super::components::Hint;
use super::{ExercisePane, LessonPane, ProgressView, UiState};

/// Secciones principales, en el orden de los dígitos 1–5.
pub const SECTIONS: [(Screen, &str); 5] = [
    (Screen::Dashboard, "Inicio"),
    (Screen::Learn, "Aprender"),
    (Screen::CodeLab, "Code Lab"),
    (Screen::Progress, "Roadmap"),
    (Screen::Typing, "Teclado"),
];

/// Sección a la que pertenece una pantalla. Las secundarias, como el repaso
/// o el pomodoro, forman parte de la sección a la que sirven.
pub fn section_index(screen: Screen) -> usize {
    match screen {
        Screen::Dashboard => 0,
        Screen::Learn
        | Screen::Technology(_)
        | Screen::Study(_)
        | Screen::Documents
        | Screen::Reader
        | Screen::Review
        | Screen::ConceptReview => 1,
        Screen::CodeLab | Screen::Exercise | Screen::Lesson => 2,
        Screen::Progress | Screen::Pomodoro => 3,
        Screen::Typing => 4,
    }
}

/// Nombre corto de la pantalla para la barra de estado.
pub fn mode_label(screen: Screen) -> &'static str {
    match screen {
        Screen::Dashboard => "INICIO",
        Screen::Learn => "APRENDER",
        Screen::Technology(_) => "RUTA",
        Screen::Study(_) => "LECCIÓN",
        Screen::Documents => "DOCUMENTOS",
        Screen::Reader => "LECTURA",
        Screen::Review => "REPASO",
        Screen::ConceptReview => "CONCEPTOS",
        Screen::CodeLab => "CODE LAB",
        Screen::Exercise => "EJERCICIO",
        Screen::Lesson => "CUESTIONARIO",
        Screen::Pomodoro => "POMODORO",
        Screen::Progress => "ROADMAP",
        Screen::Typing => "TECLADO",
    }
}

/// ¿Usa la pantalla los dígitos para calificar o responder?
pub fn digits_are_local(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Review | Screen::ConceptReview | Screen::Lesson
    )
}

/// Acciones del menú `Espacio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaderAction {
    Go(Screen),
    Search,
    NewNote,
    Reindex,
    Pomodoro,
    RandomLesson,
    Help,
    Quit,
}

pub const LEADER: [(char, &str, LeaderAction); 14] = [
    ('h', "inicio", LeaderAction::Go(Screen::Dashboard)),
    ('a', "aprender", LeaderAction::Go(Screen::Learn)),
    ('c', "code lab", LeaderAction::Go(Screen::CodeLab)),
    ('s', "roadmap", LeaderAction::Go(Screen::Progress)),
    ('m', "mecanografía", LeaderAction::Go(Screen::Typing)),
    (
        'd',
        "todos los documentos",
        LeaderAction::Go(Screen::Documents),
    ),
    ('r', "repasos pendientes", LeaderAction::Go(Screen::Review)),
    ('z', "lección al azar", LeaderAction::RandomLesson),
    ('t', "pantalla pomodoro", LeaderAction::Go(Screen::Pomodoro)),
    ('p', "iniciar/pausar pomodoro", LeaderAction::Pomodoro),
    ('/', "buscar en todo", LeaderAction::Search),
    ('n', "nueva nota", LeaderAction::NewNote),
    ('i', "reindexar el vault", LeaderAction::Reindex),
    ('q', "salir", LeaderAction::Quit),
];

pub fn leader_action(key: char) -> Option<LeaderAction> {
    if key == '?' {
        return Some(LeaderAction::Help);
    }
    LEADER
        .iter()
        .find(|(entry, _, _)| *entry == key)
        .map(|(_, _, action)| *action)
}

fn has_exercises(app: &App, id: Option<TechnologyId>) -> bool {
    id.and_then(|id| app.shelf(id))
        .is_some_and(|shelf| !shelf.exercises.is_empty())
}

/// Pistas contextuales, ordenadas por importancia. La barra de estado
/// muestra tantas como quepan; la ayuda las muestra todas.
pub fn context_hints(app: &App, ui: &UiState) -> Vec<Hint> {
    if app.search_mode {
        return vec![
            Hint::new("↑↓", "mover"),
            Hint::new("Enter", "abrir"),
            Hint::new("Esc", "limpiar"),
        ];
    }
    match app.screen {
        Screen::Dashboard => vec![
            Hint::new("Enter", "continuar"),
            Hint::new("j/k", "mover"),
            Hint::new("/", "buscar"),
            Hint::new("p", "pomodoro"),
            Hint::new("n", "nueva nota"),
            Hint::new("Espacio", "acciones"),
        ],
        Screen::Learn => {
            let mut hints = vec![
                Hint::new("Enter", "entrar"),
                Hint::new("/", "buscar"),
                Hint::new("c", "continuar"),
                Hint::new("o", "orden"),
                Hint::new("f", "favorita"),
                Hint::new("a", "todos los documentos"),
                Hint::new("z", "lección al azar"),
                Hint::new("←↓↑→", "mover"),
            ];
            if has_exercises(app, app.hub_selected()) {
                hints.insert(3, Hint::new("x", "practicar"));
            }
            hints
        }
        Screen::Technology(id) => {
            let mut hints = if app.technology.view == TechnologyView::Route {
                vec![
                    Hint::new("Enter", "abrir la lección"),
                    Hint::new("c", "continuar"),
                    Hint::new("Tab", "módulo"),
                    Hint::new("←→", "ruta/material"),
                    Hint::new("/", "buscar"),
                    Hint::new("F", "fijar tecnología"),
                    Hint::new("n", "nueva nota"),
                    Hint::new("Esc", "volver"),
                ]
            } else {
                vec![
                    Hint::new("Enter", "abrir"),
                    Hint::new("←→", "ruta/material"),
                    Hint::new("/", "buscar"),
                    Hint::new("s", "estado"),
                    Hint::new("d", "nivel"),
                    Hint::new("o", "orden"),
                    Hint::new("a", "asociar a una lección"),
                    Hint::new("Tab", "sección"),
                    Hint::new("c", "continuar"),
                    Hint::new("f", "favorito"),
                    Hint::new("F", "fijar tecnología"),
                    Hint::new("n", "nueva nota"),
                    Hint::new("Esc", "volver"),
                ]
            };
            if has_exercises(app, Some(id)) {
                hints.insert(2, Hint::new("x", "practicar"));
            }
            hints
        }
        Screen::Study(key) => {
            let lesson = app.lesson(key);
            let mut hints = vec![Hint::new("c", "continuar"), Hint::new("Enter", "abrir")];
            if lesson.is_some_and(|lesson| lesson.readings.iter().any(|reading| reading.primary)) {
                hints.push(Hint::new("m", "comprendida"));
            }
            if lesson.is_some_and(|lesson| !lesson.exercises.is_empty())
                || !key.spec().phrases.is_empty()
            {
                hints.push(Hint::new("x", "practicar"));
            }
            if app.study.steps.contains(&StudyStep::Review) {
                hints.push(Hint::new("r", "repasar"));
            }
            hints.extend([
                Hint::new("a", "asociar documento"),
                Hint::new("[ ]", "lección anterior/siguiente"),
                Hint::new("n", "nueva nota"),
                Hint::new("Esc", "volver"),
            ]);
            hints
        }
        Screen::Documents => vec![
            Hint::new("/", "filtrar"),
            Hint::new("Enter", "abrir"),
            Hint::new(
                "Tab",
                if ui.explore_sidebar {
                    "documentos"
                } else {
                    "categorías"
                },
            ),
            Hint::new("j/k", "mover"),
            Hint::new("n", "nueva nota"),
        ],
        Screen::Reader => {
            let mut hints = vec![
                Hint::new("j/k", "desplazar"),
                Hint::new("[ ]", "anterior/siguiente"),
                Hint::new("s", "estado"),
                Hint::new("f", "favorito"),
                Hint::new("e", "editar"),
            ];
            if app
                .reader
                .as_ref()
                .is_some_and(|reader| reader.source.is_some())
            {
                hints.insert(1, Hint::new("c", "ir al origen"));
            }
            if app
                .reader
                .as_ref()
                .is_some_and(|reader| app.library.technology_of(reader.document.id).is_some())
            {
                hints.push(Hint::new("t", "su tecnología"));
            }
            if let Some(lesson) = app.current_lesson().and_then(|key| app.lesson(key)) {
                hints.insert(1, Hint::new("m", "comprendida"));
                hints.insert(2, Hint::new("l", "su lección"));
                if !lesson.exercises.is_empty() || !lesson.key.spec().phrases.is_empty() {
                    hints.insert(3, Hint::new("x", "practicar"));
                }
            }
            hints.push(Hint::new("a", "asociar a una lección"));
            hints.push(Hint::new("p", "pomodoro"));
            hints.push(Hint::new("Esc", "volver"));
            hints
        }
        Screen::Review => vec![
            Hint::new("1-4", "calificar"),
            Hint::new("Enter", "leer"),
            Hint::new("←→", "notas/conceptos"),
            Hint::new("j/k", "cola"),
        ],
        Screen::ConceptReview => vec![
            Hint::new("1-4", "calificar"),
            Hint::new("n", "nota"),
            Hint::new("←→", "notas/conceptos"),
            Hint::new("j/k", "cola"),
        ],
        Screen::CodeLab if app.code_lab.focus.is_some() => vec![
            Hint::new("Enter", "abrir"),
            Hint::new("j/k", "mover"),
            Hint::new("e", "la lección"),
            Hint::new("←→ Tab", "todos los ejercicios"),
            Hint::new("Esc", "volver"),
        ],
        Screen::CodeLab => vec![
            Hint::new("Enter", "abrir"),
            Hint::new("←→", "dificultad"),
            Hint::new("Tab", "lenguaje"),
            Hint::new("x", "quitar filtros"),
            Hint::new("e", "su lección"),
            Hint::new("t", "su tecnología"),
            Hint::new("j/k", "mover"),
        ],
        Screen::Exercise => {
            if ui.editing {
                vec![
                    Hint::new("Esc", "modo normal"),
                    Hint::new("F5", "ejecutar"),
                    Hint::new("Ctrl+S", "guardar"),
                    Hint::new("F6", "salida"),
                ]
            } else {
                let mut hints = vec![
                    Hint::new("i", "editar"),
                    Hint::new("r", "ejecutar"),
                    Hint::new("c", "seguir"),
                    Hint::new("s", "guardar"),
                    Hint::new("Tab", "panel"),
                    Hint::new("o", "salida"),
                    Hint::new("h", "pista"),
                    Hint::new("v", "solución"),
                    Hint::new("n", "nota"),
                    Hint::new("Esc", "volver"),
                ];
                if ui.exercise_pane != ExercisePane::Editor {
                    hints.insert(3, Hint::new("j/k", "desplazar"));
                }
                hints
            }
        }
        Screen::Lesson => vec![
            Hint::new("1-4", "responder"),
            Hint::new("Enter", "enviar"),
            Hint::new("c", "su lección"),
            Hint::new(
                "j/k",
                if ui.lesson_pane == LessonPane::Quiz {
                    "pregunta"
                } else {
                    "desplazar"
                },
            ),
            Hint::new("Tab", "panel"),
            Hint::new("n", "nota"),
            Hint::new("Esc", "volver"),
        ],
        Screen::Pomodoro => {
            let mut hints = vec![Hint::new(
                "Espacio",
                if app.pomodoro.running {
                    "pausar"
                } else {
                    "iniciar"
                },
            )];
            if app.pomodoro.session_id.is_some() || app.pomodoro.cycle > 0 {
                hints.push(Hint::new("s", "saltar fase"));
                hints.push(Hint::new("x", "reiniciar"));
            }
            hints
        }
        Screen::Progress if ui.progress_view == ProgressView::Map => vec![
            Hint::new("←→", "vista"),
            Hint::new("[ ]", "profesión"),
            Hint::new("j/k", "paso"),
            Hint::new("c", "continuar"),
            Hint::new("Enter", "abrir su ruta"),
            Hint::new("t", "pomodoro"),
        ],
        Screen::Progress if ui.progress_view == ProgressView::Activity => vec![
            Hint::new("←→", "vista"),
            Hint::new("t", "pomodoro"),
            Hint::new("i", "reindexar"),
        ],
        Screen::Progress => vec![
            Hint::new("←→", "vista"),
            Hint::new("j/k", "tecnología"),
            Hint::new("Enter", "abrir su ruta"),
            Hint::new("t", "pomodoro"),
            Hint::new("i", "reindexar"),
        ],
        Screen::Typing if app.typing_active() && writing(app) == Some(Writing::Recall) => vec![
            Hint::new("Esc", "volver a la lección"),
            Hint::new("Tab", "reiniciar"),
            Hint::new("otra tecla", "descubre la letra"),
        ],
        Screen::Typing if app.typing_active() => vec![
            Hint::new("Esc", "terminar"),
            Hint::new("Tab", "reiniciar"),
            Hint::new("Retroceso", "corregir"),
            Hint::new("Ctrl+W", "borrar palabra"),
        ],
        Screen::Typing if app.typing.result.is_some() => {
            let mut hints = vec![
                Hint::new("Enter", typing_next(app)),
                Hint::new("r", "repetir"),
            ];
            if app.next_drill().is_some() {
                hints.push(Hint::new("s", "siguiente ejercicio"));
            }
            hints.push(Hint::new(
                "Esc",
                if writing(app).is_some() {
                    "lección"
                } else {
                    "lista"
                },
            ));
            hints
        }
        Screen::Typing => vec![
            Hint::new("Enter", "empezar"),
            Hint::new("j/k", "mover"),
            Hint::new("c", "continuar"),
            Hint::new("t", "cambiar de teclado"),
        ],
    }
}

fn writing(app: &App) -> Option<Writing> {
    match app.typing.session.as_ref()?.task {
        Task::Phrases(_, mode) => Some(mode),
        Task::Drill(_) => None,
    }
}

/// Qué hace `Intro` tras el resultado de un ejercicio de escritura.
pub fn typing_next(app: &App) -> &'static str {
    match writing(app) {
        Some(Writing::Copy) => "traducirlas de memoria",
        Some(Writing::Recall) => "volver a la lección",
        None => "otro texto",
    }
}

/// Grupos de la ayuda: primero la pantalla actual, después lo global.
pub fn help_groups(app: &App, ui: &UiState) -> Vec<(&'static str, Vec<Hint>)> {
    let mut groups = vec![("En esta pantalla", context_hints(app, ui))];
    if app.screen == Screen::Exercise {
        groups.push((
            "Editor",
            vec![
                Hint::new("Ctrl+Enter", "ejecutar (si tu terminal lo envía)"),
                Hint::new("Ctrl+V", "mostrar u ocultar la solución"),
                Hint::new("Ctrl+N", "nota enlazada"),
                Hint::new("Ctrl+U/R", "deshacer / rehacer"),
            ],
        ));
    }
    groups.push((
        "Navegación",
        vec![
            Hint::new("1-5", "ir a una sección"),
            Hint::new("H / L", "sección anterior / siguiente"),
            Hint::new("Espacio", "menú de acciones"),
            Hint::new("/ Ctrl+K", "buscar en todo"),
            Hint::new("Esc", "volver o cerrar"),
        ],
    ));
    if app.config.ui.mouse {
        groups.push((
            "Ratón",
            vec![
                Hint::new("clic", "elegir; otra vez, abrir"),
                Hint::new("derecho", "volver"),
                Hint::new("rueda", "desplazar"),
                Hint::new("Mayús", "con ella se selecciona texto"),
            ],
        ));
    }
    groups.push((
        "Global",
        vec![
            Hint::new("p", "iniciar o pausar el pomodoro"),
            Hint::new("n", "nueva nota"),
            Hint::new("?", "esta ayuda"),
            Hint::new("q", "salir"),
        ],
    ));
    groups
}
