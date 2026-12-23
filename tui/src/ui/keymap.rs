//! Fuente única de atajos: la barra de estado, la ayuda y el menú de
//! acciones se generan desde aquí para que nunca se contradigan.

use crate::app::{App, Screen};
use crate::domain::LearnMode;
use crate::technology::TechnologyId;

use super::components::Hint;
use super::{ExercisePane, LessonPane, UiState};

/// Secciones principales, en el orden de los dígitos 1–7.
pub const SECTIONS: [(Screen, &str); 7] = [
    (Screen::Dashboard, "Inicio"),
    (Screen::Explore, "Explorar"),
    (Screen::Learn, "Aprender"),
    (Screen::Review, "Repasar"),
    (Screen::CodeLab, "Code Lab"),
    (Screen::Pomodoro, "Pomodoro"),
    (Screen::Stats, "Stats"),
];

/// Sección a la que pertenece una pantalla (las vistas de detalle heredan
/// la sección de la que vienen).
pub fn section_index(screen: Screen) -> usize {
    match screen {
        Screen::Dashboard => 0,
        Screen::Explore | Screen::Technology(_) | Screen::Documents | Screen::Reader => 1,
        Screen::Learn => 2,
        Screen::Review | Screen::ConceptReview => 3,
        Screen::CodeLab | Screen::Exercise | Screen::Lesson => 4,
        Screen::Pomodoro => 5,
        Screen::Stats => 6,
    }
}

/// Nombre corto de la pantalla para la barra de estado.
pub fn mode_label(screen: Screen) -> &'static str {
    match screen {
        Screen::Dashboard => "INICIO",
        Screen::Explore => "BIBLIOTECA",
        Screen::Technology(_) => "TECNOLOGÍA",
        Screen::Documents => "DOCUMENTOS",
        Screen::Reader => "LECTURA",
        Screen::Learn => "APRENDER",
        Screen::Review => "REPASO",
        Screen::ConceptReview => "CONCEPTOS",
        Screen::CodeLab => "CODE LAB",
        Screen::Exercise => "EJERCICIO",
        Screen::Lesson => "LECCIÓN",
        Screen::Pomodoro => "POMODORO",
        Screen::Stats => "STATS",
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
    Help,
    Quit,
}

pub const LEADER: [(char, &str, LeaderAction); 13] = [
    ('h', "inicio", LeaderAction::Go(Screen::Dashboard)),
    ('e', "biblioteca", LeaderAction::Go(Screen::Explore)),
    (
        'd',
        "todos los documentos",
        LeaderAction::Go(Screen::Documents),
    ),
    ('a', "aprender", LeaderAction::Go(Screen::Learn)),
    ('r', "repasar", LeaderAction::Go(Screen::Review)),
    ('c', "code lab", LeaderAction::Go(Screen::CodeLab)),
    ('s', "estadísticas", LeaderAction::Go(Screen::Stats)),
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
        Screen::Explore => {
            let mut hints = vec![
                Hint::new("Enter", "entrar"),
                Hint::new("/", "buscar"),
                Hint::new("c", "continuar"),
                Hint::new("o", "orden"),
                Hint::new("f", "favorita"),
                Hint::new("a", "todos los documentos"),
                Hint::new("←↓↑→", "mover"),
            ];
            if has_exercises(app, app.hub_selected()) {
                hints.insert(3, Hint::new("x", "practicar"));
            }
            hints
        }
        Screen::Technology(id) => {
            let mut hints = vec![
                Hint::new("Enter", "abrir"),
                Hint::new("/", "buscar"),
                Hint::new("s", "estado"),
                Hint::new("d", "nivel"),
                Hint::new("o", "orden"),
                Hint::new("Tab", "sección"),
                Hint::new("c", "continuar"),
                Hint::new("f", "favorito"),
                Hint::new("F", "fijar tecnología"),
                Hint::new("n", "nueva nota"),
                Hint::new("Esc", "volver"),
            ];
            if has_exercises(app, Some(id)) {
                hints.insert(2, Hint::new("x", "practicar"));
            }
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
            hints.push(Hint::new("p", "pomodoro"));
            hints.push(Hint::new("Esc", "volver"));
            hints
        }
        Screen::Learn => {
            let mut hints = vec![
                Hint::new("←→", "modo"),
                Hint::new("Enter", "abrir"),
                Hint::new("j/k", "mover"),
            ];
            if app.learn_mode == LearnMode::Explore {
                hints.insert(2, Hint::new("c", "continuar"));
                hints.insert(3, Hint::new("x", "practicar"));
            } else if app.learn_mode != LearnMode::CodeLab {
                hints.push(Hint::new("p", "pomodoro"));
            }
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
        Screen::CodeLab => vec![
            Hint::new("Enter", "abrir"),
            Hint::new("←→", "dificultad"),
            Hint::new("Tab", "lenguaje"),
            Hint::new("t", "documentación"),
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
        Screen::Stats => vec![Hint::new("i", "reindexar")],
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
            Hint::new("1-7", "ir a una sección"),
            Hint::new("H / L", "sección anterior / siguiente"),
            Hint::new("Espacio", "menú de acciones"),
            Hint::new("/ Ctrl+K", "buscar en todo"),
            Hint::new("Esc", "volver o cerrar"),
        ],
    ));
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
