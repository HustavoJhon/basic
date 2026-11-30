//! Pruebas de la interfaz: render en buffer y atajos.
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use tempfile::TempDir;

use super::input::handle_key;
use super::*;
use crate::app::Screen;
use crate::code_lab::domain::AttemptStatus;
use crate::code_lab::domain::{Difficulty, NoteItemType};
use crate::code_lab::runners::CaseResult;
use crate::domain::LearnMode;
use crate::infra::sqlite::Database;
use crate::paths::Paths;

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
fn difficulty_keys_switch_the_exercise_list() {
    let (_temp, mut app) = fixture();
    app.open_code_lab_screen().unwrap();
    let mut ui = UiState::default();

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Right, KeyModifiers::empty()),
    )
    .unwrap();
    assert_eq!(app.code_lab.difficulty, Difficulty::Medium);
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("medio"));
    assert!(rendered.contains("Máximo de tres números"));

    handle_key(
        &mut app,
        &mut ui,
        key(KeyCode::Char('l'), KeyModifiers::empty()),
    )
    .unwrap();
    assert_eq!(app.code_lab.difficulty, Difficulty::Hard);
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
fn learning_mode_code_lab_lists_pending_items() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
    app.set_learn_mode(LearnMode::CodeLab).unwrap();
    let lesson_id = crate::code_lab::app::CodeLabService::new(&mut app.database)
        .lessons()
        .unwrap()[0]
        .id;
    app.open_lesson(lesson_id).unwrap();
    app.set_screen(Screen::Learn).unwrap();
    app.set_learn_mode(LearnMode::CodeLab).unwrap();
    assert!(!app.code_lab.items.is_empty());

    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("CODE LAB"));
    assert!(rendered.contains("pendientes"));
    assert!(rendered.contains("lección"));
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
    app.set_screen(Screen::Stats).unwrap();
    let mut ui = UiState::default();
    let rendered = render(110, 32, &app, &mut ui);
    assert!(rendered.contains("objetivos diarios"));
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

fn press(app: &mut App, ui: &mut UiState, code: KeyCode) {
    handle_key(app, ui, key(code, KeyModifiers::empty())).unwrap();
}

#[test]
fn digits_and_h_l_move_between_sections() {
    let (_temp, mut app) = fixture();
    let mut ui = UiState::default();
    press(&mut app, &mut ui, KeyCode::Char('7'));
    assert_eq!(app.screen, Screen::Stats);
    press(&mut app, &mut ui, KeyCode::Char('L'));
    assert_eq!(app.screen, Screen::Dashboard);
    press(&mut app, &mut ui, KeyCode::Char('H'));
    assert_eq!(app.screen, Screen::Stats);
    press(&mut app, &mut ui, KeyCode::Char('5'));
    assert_eq!(app.screen, Screen::CodeLab);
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
    assert_eq!(app.screen, Screen::Stats);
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
    let (_temp, mut app) = fixture();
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
        |app| app.set_screen(Screen::Explore).unwrap(),
        |app| app.set_screen(Screen::Learn).unwrap(),
        |app| {
            app.set_screen(Screen::Learn).unwrap();
            app.set_learn_mode(LearnMode::CodeLab).unwrap();
        },
        |app| app.set_screen(Screen::Review).unwrap(),
        |app| app.open_concept_review_screen().unwrap(),
        |app| app.set_screen(Screen::Pomodoro).unwrap(),
        |app| app.set_screen(Screen::Stats).unwrap(),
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

#[test]
fn explore_sidebar_filters_by_category() {
    let (temp, mut app) = fixture();
    std::fs::create_dir_all(app.config.vault.join("linux")).unwrap();
    std::fs::write(app.config.vault.join("linux/vim.md"), "# Vim\n\nModos.\n").unwrap();
    std::fs::write(app.config.vault.join("raiz.md"), "# Raíz\n").unwrap();
    crate::infra::index::index_vault(&mut app.database, &app.config).unwrap();
    app.set_screen(Screen::Explore).unwrap();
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
    app.set_screen(Screen::Explore).unwrap();
    app.open_selected().unwrap();
    let first = app.reader.as_ref().unwrap().document.title.clone();
    let mut ui = UiState::default();
    let rendered = render(160, 45, &app, &mut ui);
    assert!(rendered.contains("CONTENIDO"));
    press(&mut app, &mut ui, KeyCode::Char(']'));
    assert_ne!(app.reader.as_ref().unwrap().document.title, first);
    press(&mut app, &mut ui, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Explore);
}

#[test]
fn review_tabs_switch_between_notes_and_concepts() {
    let (_temp, mut app) = fixture();
    app.refresh_code_lab().unwrap();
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
