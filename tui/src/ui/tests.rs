//! Pruebas de la interfaz: render en buffer y atajos.
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use tempfile::TempDir;

use super::input::{handle_key, handle_mouse};
use super::*;
use crate::app::explorer::TechnologyView;
use crate::app::{QuickTarget, Screen};
use crate::code_lab::domain::AttemptStatus;
use crate::code_lab::domain::{Difficulty, NoteItemType};
use crate::code_lab::runners::CaseResult;
use crate::domain::LearningStatus;
use crate::infra::sqlite::Database;
use crate::paths::Paths;
use crate::route::{LessonKey, LessonState};

fn fixture() -> (TempDir, App) {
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
    std::fs::create_dir_all(&config.vault).unwrap();
    let app = App::new(config, Database::open_in_memory().unwrap()).unwrap();
    (temp, app)
}

fn render(width: u16, height: u16, app: &App, ui: &mut UiState) -> String {
    snapshot::buffer_to_text(&render_with(app, ui, width, height))
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        state: ratatui::crossterm::event::KeyEventState::empty(),
    }
}

#[test]
fn code_lab_screen_lists_easy_exercises() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("Code Lab"));
    assert!(rendered.contains("EJERCICIOS"));
    assert!(rendered.contains("Suma de dos números"));
}

#[test]
fn difficulty_and_language_keys_filter_the_exercise_list() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    let mut ui = UiState::default();

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Right, KeyModifiers::empty()),
    )
    .unwrap();
    assert_eq!(app.code_lab.difficulty, Some(Difficulty::Easy));
    press(&mut app, &mut ui, KeyCode::Right);
    assert_eq!(app.code_lab.difficulty, Some(Difficulty::Medium));
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("medio"));
    assert!(rendered.contains("Máximo de tres números"));

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('l'), KeyModifiers::empty()),
    )
    .unwrap();
    assert_eq!(app.code_lab.difficulty, Some(Difficulty::Hard));
    let all = app.code_lab.exercises.len();
    assert!(all > 1);
    while app.code_lab.language != Some(technology("c#")) {
        press(&mut app, &mut ui, KeyCode::Tab);
    }
    assert_eq!(app.code_lab.exercises.len(), 1);
}

#[test]
fn exercise_screen_shows_statement_and_editor() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let mut ui = UiState::default();
    ui.observe(&app);
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("ENUNCIADO"));
    assert!(rendered.contains("Program.cs"));
    assert!(rendered.contains("SALIDA"));
    assert!(rendered.contains("EDITAR"));
    assert!(rendered.contains("F5"));
}

#[test]
fn hidden_case_output_is_never_rendered() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let id = app.code_lab.workspace.as_ref().unwrap().exercise.id;
    let outcome = crate::code_lab::runners::RunOutcome {
        status: AttemptStatus::Failed,
        sdk_version: Some("10.0.400".to_string()),
        compile_ok: Some(true),
        tests_passed: 1,
        tests_total: 2,
        duration_ms: 900,
        executions: Vec::new(),
        cases: vec![CaseResult {
            name: "oculto".to_string(),
            passed: false,
            visible: false,
            expected: "SECRETO_OCULTO".to_string(),
            actual: "otro".to_string(),
            duration_ms: 10,
        }],
    };
    app.apply_outcome(id, "código", outcome).unwrap();
    let mut ui = UiState::default();
    ui.observe(&app);
    let rendered = render(110, 32, &app, &mut ui);
    assert!(!rendered.contains("SECRETO_OCULTO"));
    assert!(rendered.contains("ocultos: 0/1"));
}

#[test]
fn editor_typing_and_save_are_wired_to_the_draft() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let mut ui = UiState::default();
    ui.observe(&app);
    let id = app.code_lab.workspace.as_ref().unwrap().exercise.id;

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('x'), KeyModifiers::empty()),
    )
    .unwrap();
    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    let draft = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .draft(id)
        .unwrap()
        .unwrap();
    assert!(draft.starts_with('x'));
    assert!(!ui.editor.as_ref().unwrap().dirty());
}

#[test]
fn lesson_screen_renders_the_quiz() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    let lesson_id = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .lessons()
        .unwrap()[0]
        .id;
    app.open_lesson(lesson_id).unwrap();
    let prompt = app.code_lab.lesson.as_ref().unwrap().view.detail.questions[0]
        .prompt
        .clone();
    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("CUESTIONARIO"));
    assert!(rendered.contains(&prompt.chars().take(20).collect::<String>()));
}

#[test]
fn stats_screen_shows_daily_goals() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    app.set_screen(Screen::Progress).unwrap();
    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("TU CAMINO"));
    press(&mut app, &mut ui, KeyCode::Right);
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("POR TECNOLOGÍA"));
    press(&mut app, &mut ui, KeyCode::Right);
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("ACTIVIDAD"));
    assert!(rendered.contains("OBJETIVOS DIARIOS"));
    assert!(rendered.contains("lecciones"));
    assert!(rendered.contains("ejercicios"));
}

#[test]
fn note_shortcuts_open_the_linked_note_prompt() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    let mut ui = UiState::default();

    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    ui.observe(&app);
    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('n'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(app.prompt.is_some());
    app.prompt_cancel();

    let lesson_id = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .lessons()
        .unwrap()[0]
        .id;
    app.open_lesson(lesson_id).unwrap();
    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('n'), KeyModifiers::empty()),
    )
    .unwrap();
    assert!(app.prompt.is_some());
    app.prompt_cancel();

    app.set_screen(Screen::ConceptReview).unwrap();
    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('n'), KeyModifiers::empty()),
    )
    .unwrap();
    assert!(app.prompt.is_some());
}

#[test]
fn reader_hides_the_backlink_and_navigates_with_c() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    let lesson_id = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .lessons()
        .unwrap()[0]
        .id;
    app.start_code_lab_note_prompt(NoteItemType::Lesson, lesson_id)
        .unwrap();
    app.prompt_submit().unwrap();

    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("c: origen"));
    assert!(!rendered.contains("basic-code-lab"));

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('c'), KeyModifiers::empty()),
    )
    .unwrap();
    assert_eq!(app.screen, Screen::Lesson);
}

#[test]
fn concept_review_screen_accepts_a_rating() {
    let (_temp, mut app) = fixture();
    study_first_lesson(&mut app);
    app.open_concept_review_screen().unwrap();
    let first = app.code_lab.concepts[0].concept.clone();
    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("CONCEPTOS"));
    assert!(rendered.contains(&first));

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('1'), KeyModifiers::empty()),
    )
    .unwrap();
    assert!(
        !app.code_lab
            .concepts
            .iter()
            .any(|item| item.concept == first)
    );
    assert!(app.status.contains("próximo repaso"));
}

fn lesson(key: &str) -> LessonKey {
    LessonKey::parse(key).unwrap()
}

fn technology(name: &str) -> crate::technology::TechnologyId {
    crate::technology::TechnologyId::parse(name).unwrap()
}

/// Vault pequeño con dos tecnologías y una nota suelta.
/// Abre una lección de Code Lab: sus conceptos entran en la cola de repaso.
fn study_first_lesson(app: &mut App) {
    let id = app
        .shelf(technology("c#"))
        .and_then(|shelf| shelf.lessons.first())
        .map(|lesson| lesson.id)
        .unwrap();
    app.open_lesson(id).unwrap();
    app.back().unwrap();
}

fn library_fixture() -> (TempDir, App) {
    let (temp, mut app) = fixture();
    let js = "development/javascript";
    for (path, body) in [
        (format!("{js}/README.md"), "# Javascript\n\nTexto.\n"),
        (
            format!("{js}/1 Fundamentals/variables.md"),
            "# Variables\n\nTexto con hoisting.\n",
        ),
        (
            format!("{js}/2 Funciones/closures.md"),
            "# Closures\n\nTexto.\n",
        ),
        (
            format!("{js}/Ejercicios/promedio.md"),
            "# Promedio\n\nTexto.\n",
        ),
        ("tools/docker/README.md".into(), "# Docker\n\nTexto.\n"),
        (
            "notas/diario.md".into(),
            "# Diario\n\nHoy tocó JavaScript.\n",
        ),
    ] {
        let path = app.config.vault.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    crate::infra::index::index_vault(&mut app.database, &app.config).unwrap();
    app.reload().unwrap();
    (temp, app)
}

fn press(app: &mut App, ui: &mut UiState, code: KeyCode) {
    handle_key(app, ui, key(code, KeyModifiers::empty())).unwrap();
}

#[test]
fn five_sections_answer_to_digits_and_h_l() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    for (digit, screen) in [
        ('2', Screen::Learn),
        ('3', Screen::CodeLab),
        ('4', Screen::Progress),
        ('5', Screen::Typing),
        ('1', Screen::Dashboard),
    ] {
        press(&mut app, &mut ui, KeyCode::Char(digit));
        assert_eq!(app.screen, screen);
    }
    press(&mut app, &mut ui, KeyCode::Char('H'));
    assert_eq!(app.screen, Screen::Typing);
    press(&mut app, &mut ui, KeyCode::Char('L'));
    assert_eq!(app.screen, Screen::Dashboard);
    let rendered = render(120, 35, &app, &mut ui);
    let bar = rendered.lines().next().unwrap();
    assert!(!bar.contains("Explorar") && !bar.contains("Repasar"));
    assert!(bar.contains("Aprender") && bar.contains("Roadmap"));
    let rendered = render(80, 24, &app, &mut ui);
    assert!(rendered.lines().next().unwrap().contains("5 Teclado"));

    // El repaso, el pomodoro y la lista de documentos siguen a mano.
    for (character, screen, section) in [
        ('r', Screen::Review, 1),
        ('d', Screen::Documents, 1),
        ('t', Screen::Pomodoro, 3),
        ('m', Screen::Typing, 4),
    ] {
        press(&mut app, &mut ui, KeyCode::Char('H'));
        press(&mut app, &mut ui, KeyCode::Char(' '));
        press(&mut app, &mut ui, KeyCode::Char(character));
        assert_eq!(app.screen, screen);
        assert_eq!(keymap::section_index(screen), section);
    }
}

#[test]
fn leader_menu_runs_the_chosen_action() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char(' '));
    assert!(matches!(ui.overlay, Overlay::Leader));
    let rendered = render(120, 35, &app, &mut ui);
    assert!(rendered.contains("ACCIONES"));
    press(&mut app, &mut ui, KeyCode::Char('s'));
    assert!(matches!(ui.overlay, Overlay::None));
    assert_eq!(app.screen, Screen::Progress);
}

#[test]
fn palette_searches_and_opens_an_exercise() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('/'));
    assert!(matches!(ui.overlay, Overlay::Palette(_)));
    for character in "suma".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    let rendered = render(120, 35, &app, &mut ui);
    assert!(rendered.contains("Suma de dos números"));
    let Overlay::Palette(palette) = &mut ui.overlay else {
        unreachable!()
    };
    palette.selected = palette
        .results
        .iter()
        .position(|result| matches!(result.target, crate::app::QuickTarget::Exercise(_)))
        .unwrap();
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Exercise);
}

#[test]
fn quitting_with_unsaved_code_asks_for_confirmation() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let mut ui = UiState::default();
    ui.observe(&app);
    press(&mut app, &mut ui, KeyCode::Char('x'));
    press(&mut app, &mut ui, KeyCode::Esc);
    assert!(!ui.editing);
    press(&mut app, &mut ui, KeyCode::Char('q'));
    assert!(matches!(ui.overlay, Overlay::Confirm(ConfirmAction::Quit)));
    assert!(!app.should_quit);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert!(matches!(ui.overlay, Overlay::None));
    press(&mut app, &mut ui, KeyCode::Char('q'));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(app.should_quit);
}

#[test]
fn every_screen_renders_at_every_breakpoint() {
    let (_temp, mut app) = library_fixture();
    app.refresh_code_lab().unwrap();
    let sizes = [
        (160, 45),
        (120, 35),
        (100, 30),
        (80, 24),
        (66, 22),
        (50, 14),
        (30, 8),
    ];
    let setups: Vec<fn(&mut App)> = vec![
        |_| {},
        |app| app.set_screen(Screen::Learn).unwrap(),
        |app| app.set_screen(Screen::Documents).unwrap(),
        |app| app.open_technology(technology("csharp")).unwrap(),
        |app| app.open_technology(technology("rust")).unwrap(),
        |app| {
            app.open_technology(technology("js")).unwrap();
            app.toggle_technology_view();
        },
        |app| app.open_study(lesson("js/arreglos")).unwrap(),
        |app| app.open_study(lesson("js/dom")).unwrap(),
        |app| app.open_study(lesson("js/variables")).unwrap(),
        |app| app.pick_document_for(lesson("js/variables")),
        |app| {
            app.link_picker = None;
            app.practice_lesson(lesson("js/metodos-array")).unwrap();
        },
        |app| app.set_screen(Screen::Review).unwrap(),
        |app| app.open_concept_review_screen().unwrap(),
        |app| app.set_screen(Screen::Pomodoro).unwrap(),
        |app| app.set_screen(Screen::Progress).unwrap(),
        |app| app.set_screen(Screen::Typing).unwrap(),
        |app| app.start_typing(),
        |app| type_everything(app),
        |app| app.open_code_lab_screen().unwrap(),
        |app| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
        },
        |app| {
            let id = crate::code_lab::app::CodeLabService::new(&mut app.database)
                .lessons()
                .unwrap()[0]
                .id;
            app.open_lesson(id).unwrap();
        },
        |app| app.help_visible = true,
    ];
    for setup in setups {
        setup(&mut app);
        for (width, height) in sizes {
            let mut ui = UiState::default();
            render(width, height, &app, &mut ui);
        }
        app.help_visible = false;
    }
}

/// Escribe el texto de la sesión entero y sin errores.
fn type_everything(app: &mut App) {
    let mut now = std::time::Instant::now();
    while let Some(next) = app
        .typing
        .session
        .as_ref()
        .and_then(|session| session.expected())
    {
        now += std::time::Duration::from_millis(200);
        app.typing_press(next, now).unwrap();
    }
}

#[test]
fn typing_takes_every_key_until_it_ends() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('5'));
    let rendered = render(120, 40, &app, &mut ui);
    for text in ["Mecanografía", "Teclas guía", "Inglés (EE. UU.)", "0 de 29"] {
        assert!(rendered.contains(text), "falta {text}");
    }
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(app.typing_active());
    // Los atajos globales son texto; ni salen ni abren ventanas.
    for character in ['q', '/', '?', '1', ' ', 'H', 'p'] {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('k'), KeyModifiers::CONTROL),
    )
    .unwrap();
    // Intro no cuenta si no hay un salto de línea.
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(app.typing_active() && !app.should_quit && !app.help_visible);
    assert!(matches!(ui.overlay, Overlay::None));
    assert_eq!(app.typing.session.as_ref().unwrap().position(), 7);
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("ESCRIBIR") && rendered.contains("Tab reiniciar"));
    assert!(!rendered.contains("? ayuda"));

    // Reiniciar conserva el texto; Esc sale sin guardar.
    press(&mut app, &mut ui, KeyCode::Tab);
    assert_eq!(app.typing.session.as_ref().unwrap().position(), 0);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert!(app.typing.session.is_none());
    assert_eq!((app.screen, app.typing.stats.sessions), (Screen::Typing, 0));
}

#[test]
fn finished_typing_is_saved_and_leads_to_the_next_drill() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('5'));
    press(&mut app, &mut ui, KeyCode::Enter);
    type_everything(&mut app);
    assert_eq!(app.typing.stats.sessions, 1);
    let result = app.typing.result.as_ref().unwrap();
    assert!(result.score.passed() && result.is_record());
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("Ejercicio superado") && rendered.contains("100 %"));

    // Una tecla de más no se salta el resultado.
    let now = std::time::Instant::now();
    if !app.typing.result.as_ref().unwrap().settled(now) {
        press(&mut app, &mut ui, KeyCode::Char('s'));
        assert!(app.typing.result.is_some());
    }
    app.start_next_drill();
    assert!(app.typing_active());
    assert_eq!(app.selected_drill().unwrap().slug, "fila-central");

    // Al salir de la pantalla no queda una sesión a medias.
    app.set_screen(Screen::Dashboard).unwrap();
    app.set_screen(Screen::Typing).unwrap();
    assert!(!app.typing_active());
    assert_eq!(app.selected_drill().unwrap().slug, "fila-central");
}

#[test]
fn the_typing_screen_suggests_a_drill_and_shows_progress() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('5'));
    // El primero sin superar; al superarlo, el siguiente.
    app.move_typing(5);
    let rendered = render(170, 48, &app, &mut ui);
    assert!(rendered.contains("continuar: Teclas guía"), "{rendered}");
    assert!(!rendered.contains("EVOLUCIÓN"));
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert!(app.typing_active());
    assert_eq!(app.selected_drill().unwrap().slug, "teclas-guia");
    let rendered = render(170, 48, &app, &mut ui);
    assert!(rendered.contains("sin marca todavía") && rendered.contains("índice"));
    type_everything(&mut app);
    let rendered = render(170, 48, &app, &mut ui);
    assert!(rendered.contains("TU RITMO"), "{rendered}");
    assert!(rendered.contains("siguiente: Fila central"), "{rendered}");

    app.close_typing();
    assert_eq!(app.suggested_drill().unwrap().slug, "fila-central");
    let rendered = render(170, 48, &app, &mut ui);
    for text in ["EVOLUCIÓN", "superado", "1/8", "siguiente", "desde 10 %"] {
        assert!(rendered.contains(text), "falta {text}:\n{rendered}");
    }
}

#[test]
fn a_timed_english_test_counts_words_and_ends_by_itself() {
    use std::time::{Duration, Instant};
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('5'));
    app.typing.selected = app
        .typing_drills()
        .iter()
        .position(|drill| drill.slug == "en-1-min-palabras")
        .unwrap();
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("Inglés contrarreloj") && rendered.contains("3 minutos"));
    press(&mut app, &mut ui, KeyCode::Enter);

    // Sin haber empezado, el tiempo no corre.
    let start = Instant::now();
    app.tick_typing(start + Duration::from_secs(300)).unwrap();
    assert!(app.typing_active());
    let text: String = app.typing.session.as_ref().unwrap().text().iter().collect();
    let typed: Vec<&str> = text.split(' ').take(12).collect();
    for character in format!("{} ", typed.join(" ")).chars() {
        app.typing_press(character, start).unwrap();
    }
    assert!(render(120, 40, &app, &mut ui).contains("quedan 01:00"));
    app.tick_typing(start + Duration::from_secs(59)).unwrap();
    assert!(app.typing_active());

    let end = start + Duration::from_secs(60);
    app.tick_typing(end).unwrap();
    app.tick_typing(end + Duration::from_secs(1)).unwrap();
    assert_eq!(app.typing.stats.sessions, 1);
    let result = app.typing.result.as_ref().unwrap();
    assert!(!result.settled(end + Duration::from_secs(1)));
    assert!(result.settled(end + Duration::from_secs(2)));
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("Has escrito 12 palabras en 01:00"));
}

#[test]
fn an_english_lesson_is_practised_by_copying_and_recalling_its_phrases() {
    use crate::app::study::{LessonNext, StudyStep, next_in};
    use crate::typing::Writing;
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    let key = lesson("ingles/to-be");
    app.open_study(key).unwrap();
    let rendered = render(160, 45, &app, &mut ui);
    for text in ["El verbo to be", "Copiar las frases", "Traducir de memoria"] {
        assert!(rendered.contains(text), "falta {text}");
    }
    let write = StudyStep::Write(Writing::Copy);
    assert!(app.study.steps.contains(&write));
    // Sin ejercicios de Code Lab, practicar es escribir.
    press(&mut app, &mut ui, KeyCode::Char('x'));
    assert!(app.typing_active());
    for (width, height) in [(160, 45), (80, 24), (50, 14), (24, 8)] {
        render(width, height, &app, &mut ui);
    }
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("no hay límite de tiempo"));
    type_everything(&mut app);
    assert!(app.typing.result.as_ref().unwrap().score.passed());
    assert!(render(120, 40, &app, &mut ui).contains("traducirlas de memoria"));

    app.continue_typing().unwrap();
    assert!(app.typing_active());
    let session = app.typing.session.as_ref().unwrap();
    let text: String = session.text().iter().collect();
    let rendered = render(120, 40, &app, &mut ui);
    assert!(text.lines().all(|phrase| !rendered.contains(phrase)));
    assert!(rendered.contains("Tengo veinte años.") && rendered.contains("__"));
    assert!(!rendered.contains("meñique"));
    type_everything(&mut app);
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("10/10"));
    assert!(text.lines().next().is_some_and(|it| rendered.contains(it)));

    // El vocabulario se reparte: se traducen las mismas que se han copiado.
    let sorted = |app: &App| {
        let text: String = app.typing.session.as_ref().unwrap().text().iter().collect();
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        lines.sort();
        lines
    };
    app.start_writing(lesson("ingles/v-familia"), Writing::Copy)
        .unwrap();
    let copied = sorted(&app);
    assert_eq!(copied.len(), 12);
    type_everything(&mut app);
    app.continue_typing().unwrap();
    assert_eq!(sorted(&app), copied);
    app.start_writing(key, Writing::Recall).unwrap();
    type_everything(&mut app);

    // Vuelve a la lección con las dos prácticas hechas.
    app.continue_typing().unwrap();
    assert_eq!(app.screen, Screen::Study(key));
    let done = app.lesson(key).unwrap();
    assert!(done.copied && done.recalled && !done.writing_left());
    assert!(!matches!(next_in(done), LessonNext::Write(_)));

    // Salir a medias también vuelve a la lección, y no guarda nada.
    let sessions = app.typing.stats.sessions;
    app.start_writing(key, Writing::Recall).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('q'));
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Study(key));
    app.set_screen(Screen::Typing).unwrap();
    assert_eq!(app.typing.stats.sessions, sessions);
}

#[test]
fn weak_keys_wait_for_mistakes_and_the_keyboard_is_remembered() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('5'));
    let select = |app: &mut App, slug: &str| {
        app.typing.selected = app
            .typing_drills()
            .iter()
            .position(|drill| drill.slug == slug)
            .unwrap();
    };
    select(&mut app, "teclas-debiles");
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(app.typing.session.is_none());
    assert!(app.status.contains("no hay teclas débiles"));

    // El teclado español añade las tildes sin perder el ejercicio elegido.
    press(&mut app, &mut ui, KeyCode::Char('t'));
    assert_eq!(app.selected_drill().unwrap().slug, "teclas-debiles");
    assert_eq!(app.typing_drills().len(), 30);
    app.typing.layout = Default::default();
    app.reload().unwrap();
    assert_eq!(app.typing.layout, crate::typing::Layout::Spain);

    // Con veinte fallos entre cuatro teclas, alguna queda como débil.
    select(&mut app, "teclas-guia");
    app.start_typing();
    for _ in 0..20 {
        press(&mut app, &mut ui, KeyCode::Char('0'));
    }
    type_everything(&mut app);
    let result = app.typing.result.as_ref().unwrap();
    assert!(!result.score.passed() && !result.is_record());
    let weak = app.typing.stats.weak.clone();
    assert!(!weak.is_empty());
    app.close_typing();
    assert!(render(160, 45, &app, &mut ui).contains("TECLAS DÉBILES"));
    select(&mut app, "teclas-debiles");
    press(&mut app, &mut ui, KeyCode::Enter);
    let session = app.typing.session.as_ref().unwrap();
    assert!(weak.iter().all(|weak| session.text().contains(&weak.key)));
}

#[test]
fn explore_sidebar_filters_by_category() {
    let (temp, mut app) = fixture();
    std::fs::create_dir_all(app.config.vault.join("linux")).unwrap();
    std::fs::write(app.config.vault.join("linux/vim.md"), "# Vim\n\nModos.\n").unwrap();
    std::fs::write(app.config.vault.join("raiz.md"), "# Raíz\n").unwrap();
    crate::infra::index::index_vault(&mut app.database, &app.config).unwrap();
    app.set_screen(Screen::Documents).unwrap();
    assert_eq!(app.documents.len(), 2);
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Tab);
    assert!(ui.explore_sidebar);
    let linux = super::input::explore_filters(&app)
        .iter()
        .position(|filter| *filter == crate::app::ExploreFilter::Category("linux".into()))
        .unwrap();
    for _ in 0..linux {
        press(&mut app, &mut ui, KeyCode::Char('j'));
    }
    assert_eq!(app.documents.len(), 1);
    assert_eq!(app.documents[0].title, "Vim");
    let rendered = render(120, 35, &app, &mut ui);
    assert!(rendered.contains("CATEGORÍAS"));
    assert!(rendered.contains("Vim"));
    drop(temp);
}

#[test]
fn reader_shows_outline_and_moves_between_documents() {
    let (_temp, mut app) = fixture();
    std::fs::write(
        app.config.vault.join("a.md"),
        "# A\n\n## Primera\n\nTexto.\n\n## Segunda\n\n```rust\nfn main() {}\n```\n",
    )
    .unwrap();
    std::fs::write(app.config.vault.join("b.md"), "# B\n\nOtra.\n").unwrap();
    crate::infra::index::index_vault(&mut app.database, &app.config).unwrap();
    app.set_screen(Screen::Documents).unwrap();
    app.open_selected().unwrap();
    let first = app.reader.as_ref().unwrap().document.title.clone();
    let mut ui = UiState::default();
    let rendered = render(160, 45, &app, &mut ui);
    assert!(rendered.contains("CONTENIDO"));
    press(&mut app, &mut ui, KeyCode::Char(']'));
    assert_ne!(app.reader.as_ref().unwrap().document.title, first);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Documents);
}

#[test]
fn review_tabs_switch_between_notes_and_concepts() {
    let (_temp, mut app) = fixture();
    study_first_lesson(&mut app);
    app.set_screen(Screen::Review).unwrap();
    let mut ui = UiState::default();
    let rendered = render(120, 35, &app, &mut ui);
    assert!(rendered.contains("No hay notas para repasar"));
    press(&mut app, &mut ui, KeyCode::Right);
    assert_eq!(app.screen, Screen::ConceptReview);
    let rendered = render(120, 35, &app, &mut ui);
    assert!(rendered.contains("POR QUÉ AHORA"));
    assert!(rendered.contains("otra vez"));
    press(&mut app, &mut ui, KeyCode::Left);
    assert_eq!(app.screen, Screen::Review);
}

#[test]
fn exercise_panes_toggle_output_and_reveal_hints() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let mut ui = UiState::default();
    ui.observe(&app);
    assert!(ui.editing);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert!(!ui.editing);
    assert_eq!(app.screen, Screen::Exercise);
    press(&mut app, &mut ui, KeyCode::Char('o'));
    assert!(ui.output_expanded);
    press(&mut app, &mut ui, KeyCode::Tab);
    assert_eq!(ui.exercise_pane, ExercisePane::Output);
    press(&mut app, &mut ui, KeyCode::Char('h'));
    assert_eq!(ui.hints_revealed, 1);
    let hint = app.code_lab.workspace.as_ref().unwrap().exercise.hints[0].clone();
    let rendered = render(160, 45, &app, &mut ui);
    let hint = hint.replace('`', "");
    assert!(rendered.contains(&hint.chars().take(20).collect::<String>()));
    press(&mut app, &mut ui, KeyCode::Char('v'));
    assert!(matches!(
        ui.overlay,
        Overlay::Confirm(ConfirmAction::RevealSolution)
    ));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(app.code_lab.workspace.as_ref().unwrap().solution.is_some());
    press(&mut app, &mut ui, KeyCode::Char('i'));
    assert!(ui.editing);
    for width in [160, 100, 80, 60] {
        render(width, 30, &app, &mut ui);
    }
}

#[test]
fn hub_is_a_grid_that_leads_to_documents_and_back() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('2'));
    assert_eq!(app.screen, Screen::Learn);
    let rendered = render(160, 45, &app, &mut ui);
    for name in [
        "JavaScript",
        "Docker",
        "C#",
        "Rust",
        "█",
        "1 sin clasificar",
    ] {
        assert!(rendered.contains(name), "falta {name}");
    }
    assert!(ui.hub_columns.get() >= 4);
    // Con contenido primero: los once temas de Code Lab y Docker.
    for _ in 0..11 {
        press(&mut app, &mut ui, KeyCode::Char('l'));
    }
    assert_eq!(app.hub_selected(), Some(technology("docker")));
    press(&mut app, &mut ui, KeyCode::Char('g'));
    // El inglés abre la biblioteca; después va JavaScript.
    assert_eq!(app.hub_selected(), Some(technology("ingles")));
    press(&mut app, &mut ui, KeyCode::Char('l'));
    press(&mut app, &mut ui, KeyCode::Enter);
    let javascript = Screen::Technology(technology("javascript"));
    assert_eq!(app.screen, javascript);
    let rendered = render(160, 45, &app, &mut ui);
    for text in ["FUNDAMENTOS", "02 Variables", "02.3", "sin contenido"] {
        assert!(rendered.contains(text), "falta {text}");
    }
    press(&mut app, &mut ui, KeyCode::Right);
    assert_eq!(app.documents.len(), 4);
    let rendered = render(160, 45, &app, &mut ui);
    for text in [
        "PUNTO DE PARTIDA",
        "FUNDAMENTOS",
        "DOCUMENTACIÓN",
        "EJERCICIOS",
        "Closures",
    ] {
        assert!(rendered.contains(text), "falta {text}");
    }
    assert!(!rendered.contains("Diario") && !rendered.contains("INTERMEDIO"));

    // Leer, avanzar al siguiente y volver deja la selección en él.
    press(&mut app, &mut ui, KeyCode::Tab);
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.reader.as_ref().unwrap().document.title, "Variables");
    press(&mut app, &mut ui, KeyCode::Char(']'));
    assert_eq!(app.reader.as_ref().unwrap().document.title, "Closures");
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, javascript);
    assert_eq!(app.selected_document().unwrap().title, "Closures");
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Learn);
    assert_eq!(app.hub_selected(), Some(technology("javascript")));
}

#[test]
fn technologies_and_their_documents_can_be_searched_and_filtered() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Learn).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('/'));
    for character in "github".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    assert_eq!(app.hub_selected(), Some(technology("git")));
    press(&mut app, &mut ui, KeyCode::Esc);
    app.open_technology(technology("js")).unwrap();
    press(&mut app, &mut ui, KeyCode::Right);

    // Busca también dentro del contenido.
    press(&mut app, &mut ui, KeyCode::Char('/'));
    for character in "hoisting".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    assert_eq!(app.documents.len(), 1);
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Reader);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.technology.query, "hoisting");
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.documents.len(), 4);
    assert!(matches!(app.screen, Screen::Technology(_)));

    press(&mut app, &mut ui, KeyCode::Char('s'));
    assert_eq!(app.documents.len(), 3);
    press(&mut app, &mut ui, KeyCode::Char('s'));
    assert_eq!(app.documents[0].title, "Variables");
    press(&mut app, &mut ui, KeyCode::Esc);
    press(&mut app, &mut ui, KeyCode::Char('d'));
    assert_eq!(app.documents.len(), 1);
    press(&mut app, &mut ui, KeyCode::Esc);

    press(&mut app, &mut ui, KeyCode::Char('f'));
    assert_eq!(app.documents.iter().filter(|item| item.favorite).count(), 1);
    press(&mut app, &mut ui, KeyCode::Char('F'));
    assert!(app.shelf(technology("js")).unwrap().favorite);
    // Continuar abre la lección del documento empezado, no el documento.
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert_eq!(app.screen, Screen::Study(lesson("js/variables")));
}

#[test]
fn practice_and_documentation_are_linked_but_not_mixed() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Learn).unwrap();
    app.open_technology(technology("docker")).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('x'));
    assert!(app.status.contains("no tiene ejercicios"));

    app.open_technology(technology("c#")).unwrap();
    app.toggle_technology_view();
    let rendered = render(120, 40, &app, &mut ui);
    assert!(rendered.contains("LECCIONES · CODE LAB"));
    assert!(rendered.contains("PROBLEMAS · CODE LAB"));
    assert!(app.documents.is_empty());
    press(&mut app, &mut ui, KeyCode::Char('x'));
    assert_eq!(app.screen, Screen::CodeLab);
    press(&mut app, &mut ui, KeyCode::Char('t'));
    assert_eq!(app.screen, Screen::Technology(technology("c#")));
    press(&mut app, &mut ui, KeyCode::Char('G'));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Exercise);
}

#[test]
fn new_notes_start_in_the_folder_of_the_technology() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    for (name, folder) in [
        ("js", "development/javascript/"),
        ("rust", "development/rust/"),
    ] {
        app.open_technology(technology(name)).unwrap();
        press(&mut app, &mut ui, KeyCode::Char('n'));
        assert_eq!(app.prompt.as_ref().unwrap().input, folder);
        app.prompt_cancel();
    }
}

/// Resultado de una ejecución sin lanzar el runner.
fn outcome(passed: bool) -> crate::code_lab::runners::RunOutcome {
    crate::code_lab::runners::RunOutcome {
        status: if passed {
            AttemptStatus::Passed
        } else {
            AttemptStatus::Failed
        },
        sdk_version: None,
        compile_ok: Some(true),
        tests_passed: i32::from(passed),
        tests_total: 1,
        duration_ms: 5,
        executions: Vec::new(),
        cases: Vec::new(),
    }
}

fn solve_open_exercise(app: &mut App, passed: bool) {
    let id = app.code_lab.workspace.as_ref().unwrap().exercise.id;
    app.apply_outcome(id, "código", outcome(passed)).unwrap();
}

/// Vault con la lección de arreglos documentada.
fn arrays_fixture() -> (TempDir, App) {
    let (temp, mut app) = library_fixture();
    let folder = app.config.vault.join("development/javascript/3 Arreglos");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("arreglos.md"),
        "# Arreglos\n\nIntroducción.\n\n## Sintaxis\n\n`[]`\n\n## Ejemplos\n\nUno.\n\n## Errores frecuentes\n\nDos.\n\n## Resumen\n\nTres.\n",
    )
    .unwrap();
    crate::infra::index::index_vault(&mut app.database, &app.config).unwrap();
    app.reload().unwrap();
    (temp, app)
}

#[test]
fn a_lesson_goes_from_reading_to_practice_to_the_next_one() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    let key = lesson("js/arreglos");
    let state = |app: &App| app.lesson(key).unwrap().state;
    app.open_study(key).unwrap();
    let rendered = render(140, 40, &app, &mut ui);
    for text in [
        "COMPRENDER",
        "PRACTICAR EN CODE LAB",
        "Sintaxis",
        "errores frecuentes",
    ] {
        assert!(rendered.contains(text), "falta {text}");
    }
    assert_eq!(state(&app), LessonState::Pending);

    // Sin leerla no se puede dar por comprendida.
    press(&mut app, &mut ui, KeyCode::Char('m'));
    assert!(app.status.contains("abre antes"));
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert_eq!(app.screen, Screen::Reader);
    // Abrirla no la completa.
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert_eq!(app.screen, Screen::Reader);
    assert_eq!(state(&app), LessonState::InProgress);
    press(&mut app, &mut ui, KeyCode::Char('m'));
    assert_eq!(state(&app), LessonState::Practice);
    assert_eq!(
        app.reader.as_ref().unwrap().document.status,
        LearningStatus::Learned
    );

    // Practicar muestra solo los ejercicios de la lección.
    press(&mut app, &mut ui, KeyCode::Char('x'));
    assert_eq!(app.screen, Screen::CodeLab);
    assert_eq!(app.code_lab.focus, Some(key));
    assert_eq!(
        app.code_lab.exercises.len(),
        app.lesson(key).unwrap().exercises.len()
    );
    assert!(render(140, 40, &app, &mut ui).contains("SE PRACTICA"));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Exercise);
    solve_open_exercise(&mut app, false);
    assert_eq!(state(&app), LessonState::Practice);
    solve_open_exercise(&mut app, true);
    assert_eq!(state(&app), LessonState::Completed);
    ui.observe(&app);
    press(&mut app, &mut ui, KeyCode::Esc);
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert_eq!(app.screen, Screen::Study(key));
    assert!(app.status.contains("Lección completada"));
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert_ne!(app.screen, Screen::Study(key));

    // Se puede deshacer la marca sin perder la práctica.
    app.open_study(key).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('m'));
    assert_eq!(state(&app), LessonState::InProgress);
    assert_eq!(app.lesson(key).unwrap().solved(), 1);
}

#[test]
fn the_path_back_never_shows_a_closed_reader() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Learn).unwrap();
    app.open_technology(technology("js")).unwrap();
    app.open_study(lesson("js/arreglos")).unwrap();
    for _ in 0..3 {
        press(&mut app, &mut ui, KeyCode::Char('g'));
        press(&mut app, &mut ui, KeyCode::Enter);
        assert_eq!(app.screen, Screen::Reader);
        press(&mut app, &mut ui, KeyCode::Char('l'));
        assert_eq!(app.screen, Screen::Study(lesson("js/arreglos")));
    }
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Technology(technology("js")));
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Learn);
}

#[test]
fn a_part_opens_the_reader_at_its_heading() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    let filler = "línea\n\n".repeat(60);
    let path = app
        .config
        .vault
        .join("development/javascript/3 Arreglos/arreglos.md");
    std::fs::write(
        path,
        format!("# Arreglos\n\n{filler}## Ejemplos\n\naquí\n\n{filler}"),
    )
    .unwrap();
    app.open_study(lesson("js/arreglos")).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('g'));
    press(&mut app, &mut ui, KeyCode::Char('j'));
    press(&mut app, &mut ui, KeyCode::Enter);
    let rendered = render(120, 30, &app, &mut ui);
    assert!(rendered.contains("aquí"));
    let line = ui.reader_anchor.get();
    assert!(line > 50);
    press(&mut app, &mut ui, KeyCode::Char('j'));
    assert_eq!(app.reader.as_ref().unwrap().scroll, line + 1);
}

#[test]
fn advanced_modules_and_harder_exercises_wait_for_real_progress() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    // «Clases core» está en un módulo avanzado y solo tiene práctica.
    let advanced = lesson("js/core");
    app.open_technology(technology("js")).unwrap();
    app.technology.lesson = Some(advanced);
    press(&mut app, &mut ui, KeyCode::Enter);
    assert!(matches!(app.screen, Screen::Technology(_)));
    assert!(app.status.contains("Módulo cerrado"));
    // Insistir la abre para consultarla, pero sigue pendiente.
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Study(advanced));
    assert_eq!(app.lesson(advanced).unwrap().state, LessonState::Pending);

    app.practice_lesson(lesson("js/metodos-array")).unwrap();
    let difficulties: Vec<_> = app
        .code_lab
        .exercises
        .iter()
        .map(|exercise| exercise.difficulty)
        .collect();
    assert_eq!(difficulties, [Difficulty::Easy, Difficulty::Hard]);
    press(&mut app, &mut ui, KeyCode::Char('G'));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::CodeLab);
    assert!(app.status.contains("cerrado"));
    // Por libre, Code Lab no impone el orden de la lección.
    press(&mut app, &mut ui, KeyCode::Tab);
    assert_eq!(app.code_lab.focus, None);
    app.set_difficulty(Difficulty::Hard).unwrap();
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Exercise);
}

#[test]
fn documents_can_be_linked_to_a_lesson_by_hand() {
    let (_temp, mut app) = library_fixture();
    let mut ui = UiState::default();
    let key = lesson("js/dom");
    app.open_study(key).unwrap();
    assert_eq!(app.lesson(key).unwrap().state, LessonState::Missing);
    let before = std::fs::read_to_string(app.config.vault.join("notas/diario.md")).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('a'));
    for character in "diario".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    assert!(render(120, 35, &app, &mut ui).contains("Documento para"));
    press(&mut app, &mut ui, KeyCode::Enter);
    let linked = app.lesson(key).unwrap();
    assert_eq!(linked.state, LessonState::Pending);
    assert!(linked.readings[0].manual);
    assert_eq!(app.screen, Screen::Study(key));

    // Desde el lector se devuelve a la regla automática.
    press(&mut app, &mut ui, KeyCode::Char('g'));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.reader.as_ref().unwrap().lesson, Some(key));
    press(&mut app, &mut ui, KeyCode::Char('a'));
    for character in "auto".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.lesson(key).unwrap().state, LessonState::Missing);
    assert_eq!(app.reader.as_ref().unwrap().lesson, None);
    let after = std::fs::read_to_string(app.config.vault.join("notas/diario.md")).unwrap();
    assert_eq!(before, after);
}

#[test]
fn a_lesson_review_is_optional_and_limited_to_it() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    let key = lesson("js/arreglos");
    app.open_study(key).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('r'));
    assert_eq!(app.screen, Screen::Study(key));
    assert!(app.status.contains("nada que repasar"));

    let document = app.lesson(key).unwrap().readings[0].document;
    app.open_document(document).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('m'));
    press(&mut app, &mut ui, KeyCode::Char('l'));
    press(&mut app, &mut ui, KeyCode::Char('r'));
    assert_eq!(app.screen, Screen::Review);
    assert_eq!(app.review_queue.len(), 1);
    assert!(render(120, 35, &app, &mut ui).contains("Repasar la lección"));
    press(&mut app, &mut ui, KeyCode::Char('3'));
    app.reload().unwrap();
    assert!(app.review_queue.is_empty());
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Study(key));
    assert!(app.review_scope.is_none());
}

#[test]
fn progress_is_counted_per_technology() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    let key = lesson("js/arreglos");
    let document = app.lesson(key).unwrap().readings[0].document;
    app.open_study(key).unwrap();
    app.toggle_pomodoro().unwrap();
    assert_eq!(app.pomodoro.document_id, Some(document));
    app.pomodoro.remaining_seconds = 0;
    app.pomodoro.running = true;
    std::thread::sleep(std::time::Duration::from_millis(1050));
    app.tick().unwrap();
    app.practice_lesson(key).unwrap();
    app.open_selected_exercise().unwrap();
    solve_open_exercise(&mut app, true);

    app.set_screen(Screen::Progress).unwrap();
    let js = &app.technology_progress()[0];
    assert_eq!(js.id, technology("js"));
    assert_eq!(js.exercises.0, 1);
    assert_eq!(
        js.focus_seconds,
        app.config.pomodoro.focus_minutes as i64 * 60
    );
    press(&mut app, &mut ui, KeyCode::Right);
    let rendered = render(150, 45, &app, &mut ui);
    assert!(rendered.contains("JavaScript") && rendered.contains("dominio"));
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Technology(technology("js")));
    assert_eq!(app.technology.view, TechnologyView::Route);
}

#[test]
fn career_maps_lead_to_the_next_lesson() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    let rendered = render(150, 60, &app, &mut ui);
    assert!(rendered.contains("Frontend") && rendered.contains("sigue aquí"));
    assert!(
        rendered.contains("fuera de BASIC"),
        "React no se enseña aquí"
    );

    // Cambiar de profesión se recuerda en la base de datos.
    press(&mut app, &mut ui, KeyCode::Char(']'));
    assert_eq!(app.career_map().career.slug, "backend");
    let rendered = render(150, 60, &app, &mut ui);
    assert!(rendered.contains("elige uno"));
    let saved = crate::infra::catalog::meta(&app.database, "career").unwrap();
    assert_eq!(saved.as_deref(), Some("backend"));
    press(&mut app, &mut ui, KeyCode::Char('['));

    // Un paso que BASIC no enseña lo dice y no cambia de pantalla.
    let place = |app: &App, title: &str| {
        let map = app.career_map();
        map.steps
            .iter()
            .position(|step| step.spec.title == title)
            .unwrap()
    };
    let go = |app: &mut App, ui: &mut UiState, title: &str| {
        press(app, ui, KeyCode::Char('g'));
        for _ in 0..place(app, title) {
            press(app, ui, KeyCode::Char('j'));
        }
    };
    go(&mut app, &mut ui, "Un framework: React");
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Progress);
    assert!(app.status.contains("todavía no tiene lecciones"));

    // Enter abre la ruta en su lección; `c`, la propia lección.
    go(&mut app, &mut ui, "JavaScript moderno");
    let step = place(&app, "JavaScript moderno");
    let next = app.career_map().steps[step].next.unwrap();
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Technology(next.technology));
    assert_eq!(app.route_selected(next.technology), Some(next));
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Progress);
    go(&mut app, &mut ui, "JavaScript: el lenguaje");
    press(&mut app, &mut ui, KeyCode::Char('c'));
    assert!(matches!(app.screen, Screen::Study(key) if key.technology == next.technology));
}

#[test]
fn a_gauge_never_looks_empty_or_full_too_soon() {
    let theme = Theme::default();
    let filled = |ratio: f64| {
        let spans = components::gauge(ratio, 10, theme.green, &theme);
        assert_eq!(components::spans_width(&spans), 10, "{ratio}");
        components::text_width(&spans[0].content)
    };
    assert_eq!(filled(0.0), 0);
    assert_eq!(filled(0.001), 1);
    assert_eq!(filled(0.5), 5);
    assert_eq!(filled(0.999), 9);
    assert_eq!(filled(1.0), 10);
    assert_eq!(filled(f64::NAN), 0);
    for width in [0, 1] {
        let spans = components::gauge(0.5, width, theme.green, &theme);
        assert_eq!(components::spans_width(&spans), width);
    }
}

#[test]
fn a_tall_terminal_shows_the_whole_map_at_a_glance() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    let tall = render(170, 48, &app, &mut ui);
    for stage in app.career_map().career.stages {
        // En el resumen y, en mayúsculas, en el camino.
        assert!(tall.contains(stage.title), "{}", stage.title);
        assert!(tall.contains(&stage.title.to_uppercase()));
    }
    let small = render(80, 24, &app, &mut ui);
    assert!(!small.contains(app.career_map().career.stages[1].title));
}

#[test]
fn career_maps_fit_every_size() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    for _ in crate::career::catalog::CAREERS {
        press(&mut app, &mut ui, KeyCode::Char('G'));
        let goal: String = app.career_map().career.goal.chars().take(20).collect();
        for (width, height) in [(60, 16), (80, 24), (110, 32), (170, 50)] {
            assert!(
                render(width, height, &app, &mut ui).contains(&goal),
                "{goal} en {width}x{height}"
            );
        }
        press(&mut app, &mut ui, KeyCode::Tab);
    }
    assert_eq!(app.career_map().career.slug, "frontend", "da la vuelta");
}

#[test]
fn lessons_are_found_from_anywhere() {
    let (_temp, mut app) = arrays_fixture();
    let results = app.quick_search("arreglos").unwrap();
    assert!(
        results
            .iter()
            .any(|result| result.target == QuickTarget::Study(lesson("js/arreglos")))
    );
    let mut ui = UiState::default();
    app.open_technology(technology("js")).unwrap();
    press(&mut app, &mut ui, KeyCode::Char('/'));
    for character in "arreglos".chars() {
        press(&mut app, &mut ui, KeyCode::Char(character));
    }
    press(&mut app, &mut ui, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Study(lesson("js/arreglos")));
}

fn mouse_event(app: &mut App, ui: &mut UiState, kind: MouseEventKind, (column, row): (u16, u16)) {
    let event = MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    handle_mouse(app, ui, event).unwrap();
}

/// Celda donde empieza el primer `text` de la pantalla.
fn cell_of(app: &App, ui: &mut UiState, size: (u16, u16), text: &str) -> (u16, u16) {
    let rendered = render(size.0, size.1, app, ui);
    rendered
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            let start = line.find(text)?;
            Some((components::text_width(&line[..start]) as u16, row as u16))
        })
        .unwrap_or_else(|| panic!("«{text}» no está en pantalla:\n{rendered}"))
}

const SCREEN: (u16, u16) = (170, 48);

fn click_on(app: &mut App, ui: &mut UiState, text: &str) {
    let cell = cell_of(app, ui, SCREEN, text);
    mouse_event(app, ui, MouseEventKind::Down(MouseButton::Left), cell);
}

#[test]
fn sections_and_hints_can_be_clicked() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    for (label, screen) in [
        ("4 Roadmap", Screen::Progress),
        ("5 Teclado", Screen::Typing),
        ("3 Code Lab", Screen::CodeLab),
        ("2 Aprender", Screen::Learn),
        ("basic", Screen::Dashboard),
    ] {
        click_on(&mut app, &mut ui, label);
        assert_eq!(app.screen, screen, "{label}");
    }
    click_on(&mut app, &mut ui, "? ayuda");
    assert!(app.help_visible);
    // Fuera de una ventana, el clic la cierra y no llega a lo de debajo.
    click_on(&mut app, &mut ui, "4 Roadmap");
    assert!(!app.help_visible);
    assert_eq!(app.screen, Screen::Dashboard);

    click_on(&mut app, &mut ui, "Espacio acciones");
    click_on(&mut app, &mut ui, "repasos pendientes");
    assert_eq!(app.screen, Screen::Review);
    let anywhere = (1, 1);
    mouse_event(
        &mut app,
        &mut ui,
        MouseEventKind::Down(MouseButton::Right),
        anywhere,
    );
    assert_eq!(app.screen, Screen::Dashboard);

    // Durante la mecanografía, salir por la barra cierra la sesión.
    click_on(&mut app, &mut ui, "5 Teclado");
    click_on(&mut app, &mut ui, "Enter empezar");
    assert!(app.typing_active());
    click_on(&mut app, &mut ui, "4 Roadmap");
    assert_eq!(app.screen, Screen::Progress);
}

#[test]
fn the_roadmap_can_be_clicked() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    let step = |app: &App| {
        let map = app.career_map();
        map.steps[app.career_step(&map)].spec.title
    };

    click_on(&mut app, &mut ui, "DevOps");
    assert_eq!(app.career_map().career.slug, "devops");
    click_on(&mut app, &mut ui, "Frontend");
    assert_eq!(app.career_map().career.slug, "frontend");

    // Una estación del resumen lleva a su primer paso.
    click_on(&mut app, &mut ui, "Nivel profesional");
    assert_eq!(step(&app), "CSS avanzado");
    // Los títulos de etapa no se eligen.
    click_on(&mut app, &mut ui, "PROGRAMAR");
    assert_eq!(step(&app), "CSS avanzado");
    // El primer clic elige; el segundo, abre.
    click_on(&mut app, &mut ui, "JavaScript moderno");
    assert_eq!(step(&app), "JavaScript moderno");
    assert_eq!(app.screen, Screen::Progress);
    let lesson = app.career_map().steps[5].next;
    click_on(&mut app, &mut ui, "JavaScript moderno");
    assert!(matches!(app.screen, Screen::Technology(_)), "{lesson:?}");
    press(&mut app, &mut ui, KeyCode::Esc);
    click_on(&mut app, &mut ui, "sigue 0");
    assert!(matches!(app.screen, Screen::Study(_)));
    press(&mut app, &mut ui, KeyCode::Esc);

    click_on(&mut app, &mut ui, "Actividad");
    assert_eq!(ui.progress_view, ProgressView::Activity);
    click_on(&mut app, &mut ui, "Mapas");
    assert_eq!(ui.progress_view, ProgressView::Map);
}

#[test]
fn the_catalog_shows_the_profile_of_the_selected_technology() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Learn).unwrap();
    let js = technology("js");
    app.hub.selected = Some(js);
    let route = app.route(js).unwrap();
    let modules: Vec<&str> = route.modules.iter().map(|m| m.spec.title).collect();

    // Con espacio, la ficha enseña los módulos y las acciones.
    let wide = render(170, 48, &app, &mut ui);
    for title in &modules {
        assert!(wide.contains(title), "falta {title}:\n{wide}");
    }
    assert!(wide.contains("ver la ruta completa"), "{wide}");
    assert!(wide.contains("practicar"), "{wide}");
    // Sin él queda el pie de siempre.
    let narrow = render(100, 30, &app, &mut ui);
    assert!(!narrow.contains("ver la ruta completa"), "{narrow}");

    // Cambia con la selección y no estorba al moverse por la cuadrícula.
    press(&mut app, &mut ui, KeyCode::Right);
    let other = app.hub_selected().unwrap();
    assert_ne!(other, js);
    let title = app.route(other).unwrap().modules[0].spec.title;
    assert!(render(170, 48, &app, &mut ui).contains(title));

    // Sus acciones se pueden pulsar.
    app.hub.selected = Some(js);
    click_on(&mut app, &mut ui, "ver la ruta completa");
    assert_eq!(app.screen, Screen::Technology(js));
}

#[test]
fn lists_and_cards_open_with_a_second_click() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Learn).unwrap();
    let js = technology("js");
    app.hub.selected = app
        .library
        .shelves
        .iter()
        .map(|s| s.id)
        .find(|id| *id != js);
    click_on(&mut app, &mut ui, "JavaScript");
    assert_eq!((app.screen, app.hub_selected()), (Screen::Learn, Some(js)));
    click_on(&mut app, &mut ui, "JavaScript");
    assert_eq!(app.screen, Screen::Technology(js));

    // Un documento de la lista, aunque el foco esté en las categorías.
    app.set_screen(Screen::Documents).unwrap();
    ui.explore_sidebar = true;
    let last = app.documents.last().unwrap().title.clone();
    let row = cell_of(&app, &mut ui, SCREEN, "DOCUMENTOS ─");
    let row = (row.0, row.1 + app.documents.len() as u16);
    mouse_event(
        &mut app,
        &mut ui,
        MouseEventKind::Down(MouseButton::Left),
        row,
    );
    assert!(!ui.explore_sidebar);
    assert_eq!(app.documents[app.selected].title, last);
    render(SCREEN.0, SCREEN.1, &app, &mut ui);
    mouse_event(
        &mut app,
        &mut ui,
        MouseEventKind::Down(MouseButton::Left),
        row,
    );
    assert_eq!(app.screen, Screen::Reader);
    assert_eq!(app.reader.as_ref().unwrap().document.title, last);
}

#[test]
fn a_clicked_row_stays_under_the_pointer() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    let size = (80, 24);
    let left = MouseEventKind::Down(MouseButton::Left);
    let row = |app: &App, ui: &mut UiState, y: u16| {
        let rendered = render(size.0, size.1, app, ui);
        let line = rendered.lines().nth(y as usize).unwrap();
        // Sin la marca de la fila elegida.
        line.chars().skip(8).take(30).collect::<String>()
    };
    let start = cell_of(&app, &mut ui, size, "TU CAMINO");
    let mut chosen = 0;
    for y in start.1 + 1..size.1 - 2 {
        super::mouse::unpin();
        app.select_career_edge(false);
        let before = row(&app, &mut ui, y);
        mouse_event(&mut app, &mut ui, left, (start.0 + 4, y));
        if app.career_step(&app.career_map()) == 0 {
            // Un título, o la fila que ya estaba elegida y se abre.
            if app.screen != Screen::Progress {
                press(&mut app, &mut ui, KeyCode::Esc);
            }
            continue;
        }
        chosen += 1;
        assert_eq!(row(&app, &mut ui, y), before);
        mouse_event(&mut app, &mut ui, left, (start.0 + 4, y));
        assert!(matches!(app.screen, Screen::Technology(_)), "{before}");
        press(&mut app, &mut ui, KeyCode::Esc);
    }
    assert!(chosen >= 3, "{chosen}");
}

#[test]
fn the_wheel_stops_at_both_ends() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    app.set_screen(Screen::Progress).unwrap();
    let last = app.career_map().steps.len() - 1;
    for (kind, end) in [
        (MouseEventKind::ScrollDown, last),
        (MouseEventKind::ScrollUp, 0),
    ] {
        for size in [SCREEN, (80, 24)] {
            for _ in 0..=last + 2 {
                let cell = cell_of(&app, &mut ui, size, "TU CAMINO");
                mouse_event(&mut app, &mut ui, kind, (cell.0 + 4, cell.1 + 3));
            }
            assert_eq!(app.career_step(&app.career_map()), end, "{size:?}");
        }
    }
}

#[test]
fn the_exercise_panes_follow_the_pointer() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    app.open_selected_exercise().unwrap();
    let mut ui = UiState::default();
    click_on(&mut app, &mut ui, "ENUNCIADO");
    assert_eq!(
        (ui.exercise_pane, ui.editing),
        (ExercisePane::Problem, false)
    );
    // Bajo el título del editor empieza el código.
    let (x, y) = cell_of(&app, &mut ui, SCREEN, "Ln ");
    let cell = (x, y + 1);
    mouse_event(
        &mut app,
        &mut ui,
        MouseEventKind::Down(MouseButton::Left),
        cell,
    );
    assert_eq!((ui.exercise_pane, ui.editing), (ExercisePane::Editor, true));
    assert_eq!(ui.editor.as_ref().unwrap().cursor_position().0, 1);
    let open = ui.output_expanded;
    let code = ui.editor.as_ref().unwrap().code();
    click_on(
        &mut app,
        &mut ui,
        if open { "o contraer" } else { "o expandir" },
    );
    assert_ne!(ui.output_expanded, open);
    assert_eq!(ui.editor.as_ref().unwrap().code(), code, "no escribe");
}

#[test]
fn quiz_answers_can_be_clicked() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    let id = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .lessons()
        .unwrap()[0]
        .id;
    app.open_lesson(id).unwrap();
    let mut ui = UiState::default();
    click_on(&mut app, &mut ui, &format!("    2 {}", theme::glyph::RING));
    assert_eq!(app.code_lab.lesson.as_ref().unwrap().answers[0], Some(1));
    click_on(&mut app, &mut ui, " 2. ");
    assert_eq!(app.code_lab.lesson.as_ref().unwrap().question, 1);
}

#[test]
fn the_home_card_follows_the_chosen_item() {
    let (_temp, mut app) = arrays_fixture();
    let mut ui = UiState::default();
    // Sin nada empezado, invita a elegir una tecnología.
    assert!(render(SCREEN.0, SCREEN.1, &app, &mut ui).contains("EMPIEZA AQUÍ"));
    click_on(&mut app, &mut ui, "EMPIEZA AQUÍ");
    assert_eq!(app.screen, Screen::Learn);

    app.open_study(lesson("js/arreglos")).unwrap();
    let document = app.lesson(lesson("js/arreglos")).unwrap().readings[0].document;
    app.open_document(document).unwrap();
    app.set_screen(Screen::Dashboard).unwrap();
    let targets = crate::ui::screens::dashboard::continue_targets(&app);
    let place = |wanted: &QuickTarget| targets.iter().position(|(target, _)| target == wanted);
    let note = place(&QuickTarget::Document(document)).unwrap();
    assert!(note > 0, "antes va la ruta");
    let rendered = render(SCREEN.0, SCREEN.1, &app, &mut ui);
    assert!(rendered.contains("JAVASCRIPT · LECCIÓN") && rendered.contains("de su ruta"));
    for _ in 0..note {
        press(&mut app, &mut ui, KeyCode::Char('j'));
    }
    assert!(render(SCREEN.0, SCREEN.1, &app, &mut ui).contains("NOTA ·"));

    // La tarjeta entera abre lo que cuenta.
    click_on(&mut app, &mut ui, "NOTA ·");
    assert_eq!(app.screen, Screen::Reader);
    press(&mut app, &mut ui, KeyCode::Esc);

    ui.progress_view = ProgressView::Activity;
    app.set_screen(Screen::Dashboard).unwrap();
    click_on(&mut app, &mut ui, "TU CAMINO");
    assert_eq!(
        (app.screen, ui.progress_view),
        (Screen::Progress, ProgressView::Map)
    );
}

#[test]
fn code_lab_filters_combine_by_click_and_by_key() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    app.open_code_lab_screen().unwrap();
    let all = app.code_lab.exercises.len();
    assert_eq!(app.count_exercises(None, None), all);

    // Cada cifra anuncia lo que quedará al pulsar, con el otro filtro puesto.
    click_on(&mut app, &mut ui, " C# ");
    let sharp = Some(technology("c#"));
    assert_eq!(app.code_lab.language, sharp);
    let expected = app.count_exercises(sharp, Some(Difficulty::Medium));
    click_on(&mut app, &mut ui, &format!("medio {expected}"));
    assert_eq!(app.code_lab.language, sharp);
    assert_eq!(app.code_lab.exercises.len(), expected);
    assert!(
        expected > 0
            && app.code_lab.exercises.iter().all(|exercise| {
                exercise.language == "csharp" && exercise.difficulty == Difficulty::Medium
            })
    );

    // Quitar los filtros no pierde el ejercicio elegido.
    app.code_lab.selected = expected - 1;
    let chosen = app.code_lab.exercises[expected - 1].id;
    press(&mut app, &mut ui, KeyCode::Char('x'));
    assert_eq!(app.code_lab.exercises.len(), all);
    assert_eq!(app.code_lab.exercises[app.code_lab.selected].id, chosen);

    // «Todas» y «todos» son una parada más, también hacia atrás.
    press(&mut app, &mut ui, KeyCode::Left);
    assert_eq!(app.code_lab.difficulty, Some(Difficulty::Hard));
    press(&mut app, &mut ui, KeyCode::BackTab);
    assert_eq!(app.code_lab.language, app.lab_languages().last().copied());
    // Aunque no quepan todos, el elegido siempre se ve.
    let last = app.code_lab.language.unwrap();
    assert!(render(60, 24, &app, &mut ui).contains(last.name()));
    press(&mut app, &mut ui, KeyCode::Tab);
    press(&mut app, &mut ui, KeyCode::Right);
    assert_eq!(
        (app.code_lab.language, app.code_lab.difficulty),
        (None, None)
    );
}
