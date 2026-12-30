//! Genera capturas HTML de cada pantalla a varios tamaños.
//!
//! Trabaja sobre una copia de la base de datos: nunca toca la real ni el
//! vault. Uso:
//!
//! ```text
//! cargo run --example snapshots -- OUT_DIR [--demo] [--sizes 160x45,120x35]
//! ```
//!
//! `--demo` añade actividad sintética a la copia para revisar heatmaps y
//! gráficos con datos. `BASIC_SNAPSHOT_DOC=ruta.md` elige la nota del lector;
//! sin ella se usa la más larga.

use std::path::PathBuf;

use basic::app::{App, Screen};
use basic::code_lab::domain::{AttemptStatus, ExecutionPhase, ExecutionResult};
use basic::code_lab::runners::{CaseResult, RunOutcome};
use basic::config::Config;
use basic::infra::sqlite::Database;
use basic::paths::Paths;
use basic::route::LessonKey;
use basic::technology::TechnologyId;
use basic::ui::{self, ConfirmAction, Overlay, PaletteState, UiState, snapshot};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

type Scene = (&'static str, fn(&mut App, &mut UiState));

/// Empieza un ejercicio y escribe parte de su texto, con algún error.
fn type_sample(app: &mut App, drill: &str, length: usize) {
    app.set_screen(Screen::Typing).unwrap();
    app.close_typing();
    app.typing.selected = app
        .typing_drills()
        .iter()
        .position(|other| other.slug == drill)
        .unwrap();
    app.start_typing();
    // La última pulsación acaba de ocurrir, para que el reloj no corra.
    let pulse = std::time::Duration::from_millis(230);
    let start = std::time::Instant::now() - pulse * length.min(2600) as u32;
    for index in 0..length {
        // Contrarreloj termina el tiempo antes que el texto.
        if app.typing.result.is_some() {
            break;
        }
        let Some(next) = app
            .typing
            .session
            .as_ref()
            .and_then(|session| session.expected())
        else {
            break;
        };
        let typed = if index % 17 == 11 { '9' } else { next };
        let now = start + pulse * index as u32;
        app.typing_press(typed, now).unwrap();
    }
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or_else(|| "snapshots".into()));
    let mut demo = false;
    let mut sizes = vec![(160, 45), (120, 35), (100, 30), (80, 24), (66, 22)];
    let mut only: Option<String> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => demo = true,
            "--sizes" => {
                sizes = args
                    .next()
                    .unwrap_or_default()
                    .split(',')
                    .filter_map(|size| {
                        let (w, h) = size.split_once('x')?;
                        Some((w.parse().ok()?, h.parse().ok()?))
                    })
                    .collect();
            }
            "--only" => only = args.next(),
            other => anyhow::bail!("argumento desconocido: {other}"),
        }
    }
    std::fs::create_dir_all(&out)?;

    let paths = Paths::resolve()?;
    let real = Config::load(&paths)?.config;
    let temp = tempfile::TempDir::new()?;
    let copy = temp.path().join("basic.db");
    {
        // VACUUM INTO produce una copia coherente aunque haya WAL pendiente.
        let source = Database::open_read_only(&real.database)?;
        source
            .connection()
            .execute("VACUUM INTO ?1", [copy.to_string_lossy().as_ref()])?;
    }
    let mut config = real.clone();
    config.database = copy.clone();

    let scenes: Vec<Scene> = vec![
        ("dashboard", |_, _| {}),
        ("learn", |app, _| app.set_screen(Screen::Learn).unwrap()),
        ("documents", |app, _| {
            app.set_screen(Screen::Documents).unwrap()
        }),
        ("technology", |app, _| open_technology(app, "javascript")),
        ("technology-lab", |app, _| open_technology(app, "csharp")),
        ("technology-git", |app, _| open_technology(app, "git")),
        ("technology-empty", |app, _| open_technology(app, "rust")),
        ("material", |app, _| {
            open_technology(app, "javascript");
            app.toggle_technology_view();
        }),
        ("study", |app, _| {
            app.open_study(lesson("js/const")).unwrap()
        }),
        ("study-section", |app, _| {
            app.open_study(lesson("js/let")).unwrap()
        }),
        ("study-practice", |app, _| {
            app.open_study(lesson("js/arreglos")).unwrap()
        }),
        ("study-empty", |app, _| {
            app.open_study(lesson("js/dom")).unwrap()
        }),
        ("practice", |app, _| {
            app.practice_lesson(lesson("js/metodos-array")).unwrap()
        }),
        ("link", |app, _| {
            app.open_study(lesson("js/dom")).unwrap();
            app.pick_document_for(lesson("js/dom"));
        }),
        ("map-backend", |app, _| {
            app.set_screen(Screen::Progress).unwrap();
            while app.career_map().career.slug != "backend" {
                app.move_career(1).unwrap();
            }
        }),
        ("map-frontend", |app, _| {
            app.set_screen(Screen::Progress).unwrap();
            while app.career_map().career.slug != "frontend" {
                app.move_career(1).unwrap();
            }
        }),
        ("technologies", |app, ui| {
            app.set_screen(Screen::Progress).unwrap();
            ui.progress_view = basic::ui::ProgressView::Technologies;
        }),
        ("activity", |app, ui| {
            app.set_screen(Screen::Progress).unwrap();
            ui.progress_view = basic::ui::ProgressView::Activity;
        }),
        ("search", |app, _| {
            app.set_screen(Screen::Documents).unwrap();
            for character in "rust".chars() {
                app.search_push(character);
            }
        }),
        ("search-empty", |app, _| {
            app.set_screen(Screen::Documents).unwrap();
            for character in "zzzqqq".chars() {
                app.search_push(character);
            }
        }),
        ("reader", |app, _| {
            app.set_screen(Screen::Documents).unwrap();
            let id = app
                .documents
                .iter()
                .max_by_key(|document| {
                    let wanted = std::env::var("BASIC_SNAPSHOT_DOC").unwrap_or_default();
                    let chosen = !wanted.is_empty() && document.path.ends_with(&wanted);
                    (chosen, document.word_count)
                })
                .map(|document| document.id);
            if let Some(id) = id {
                app.open_document(id).unwrap();
            }
            app.reader_scroll(0);
        }),
        ("review", |app, _| app.set_screen(Screen::Review).unwrap()),
        ("pomodoro", |app, _| {
            app.set_screen(Screen::Pomodoro).unwrap()
        }),
        ("progress", |app, _| {
            app.set_screen(Screen::Progress).unwrap()
        }),
        ("codelab", |app, _| app.open_code_lab_screen().unwrap()),
        ("exercise", |app, _| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
        }),
        ("exercise-result", |app, _| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
            let workspace = app.code_lab.workspace.as_ref().unwrap();
            let id = workspace.exercise.id;
            let code = workspace.code.clone();
            let cases = workspace
                .exercise
                .visible_cases()
                .enumerate()
                .map(|(index, case)| CaseResult {
                    name: case.name.clone(),
                    passed: index % 2 == 0,
                    visible: true,
                    expected: case.expected_output.clone(),
                    actual: if index % 2 == 0 {
                        case.expected_output.clone()
                    } else {
                        "0".to_string()
                    },
                    duration_ms: 12 + index as u64,
                })
                .chain(std::iter::once(CaseResult {
                    name: "oculto".into(),
                    passed: true,
                    visible: false,
                    expected: String::new(),
                    actual: String::new(),
                    duration_ms: 9,
                }))
                .collect::<Vec<_>>();
            let passed = cases.iter().filter(|case| case.passed).count() as i32;
            let total = cases.len() as i32;
            app.apply_outcome(
                id,
                &code,
                RunOutcome {
                    status: AttemptStatus::Failed,
                    sdk_version: Some("10.0.100".into()),
                    compile_ok: Some(true),
                    tests_passed: passed,
                    tests_total: total,
                    duration_ms: 1840,
                    executions: Vec::new(),
                    cases,
                },
            )
            .unwrap();
        }),
        ("exercise-error", |app, ui| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
            let workspace = app.code_lab.workspace.as_mut().unwrap();
            let id = workspace.exercise.id;
            let code = "using System;\n\n// Suma los valores de una lista.\n\
                        var datos = new List<int> { 3, 5, 8 };\nint total = 0;\n\n\
                        foreach (var valor in datos)\n{\n    total += valor\n}\n\n\
                        Console.WriteLine($\"Total: {total * 1.5}\");\n\n\
                        record Punto(int X, int Y)\n{\n\
                        \x20   public double Norma() => Math.Sqrt(X * X + Y * Y);\n}\n";
            workspace.code = code.into();
            ui.observe(app);
            app.apply_outcome(
                id,
                code,
                RunOutcome {
                    status: AttemptStatus::Failed,
                    sdk_version: Some("10.0.100".into()),
                    compile_ok: Some(false),
                    tests_passed: 0,
                    tests_total: 3,
                    duration_ms: 940,
                    executions: vec![ExecutionResult {
                        phase: ExecutionPhase::Build,
                        command: "dotnet build".into(),
                        exit_code: Some(1),
                        stdout: "/tmp/x/Program.cs(9,19): error CS1002: Se esperaba ;\n\
                                 /tmp/x/Program.cs(4,5): warning CS0219: Variable sin usar\n"
                            .into(),
                        stderr: String::new(),
                        duration_ms: 940,
                    }],
                    cases: Vec::new(),
                },
            )
            .unwrap();
            // Una selección, para revisar su contraste sobre el código.
            let editor = ui.editor.as_mut().unwrap();
            for _ in 0..3 {
                editor.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
            }
            for _ in 0..14 {
                editor.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT));
            }
        }),
        ("lesson", |app, _| {
            app.refresh_code_lab().unwrap();
            let id = basic::code_lab::app::CodeLabService::new(&mut app.database)
                .lessons()
                .unwrap()[0]
                .id;
            app.open_lesson(id).unwrap();
            app.select_lesson_answer(1);
        }),
        ("concepts", |app, _| {
            app.open_concept_review_screen().unwrap()
        }),
        ("typing", |app, _| {
            for _ in 0..4 {
                type_sample(app, "fila-central", usize::MAX);
            }
            app.close_typing();
        }),
        ("typing-session", |app, _| {
            type_sample(app, "en-2-min-palabras", 60)
        }),
        ("typing-code", |app, _| {
            type_sample(app, "codigo-python", 40)
        }),
        ("typing-result", |app, _| {
            type_sample(app, "en-3-min-palabras", usize::MAX)
        }),
        ("help", |app, _| app.help_visible = true),
        ("leader", |_, ui| ui.overlay = Overlay::Leader),
        ("palette", |app, ui| {
            ui.overlay = Overlay::Palette(PaletteState {
                query: "suma".into(),
                results: app.quick_search("suma").unwrap(),
                selected: 0,
            })
        }),
        ("confirm", |app, ui| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
            ui.observe(app);
            ui.editing = false;
            ui.overlay = Overlay::Confirm(ConfirmAction::RevealSolution);
        }),
        ("exercise-normal", |app, ui| {
            app.open_code_lab_screen().unwrap();
            app.open_selected_exercise().unwrap();
            ui.observe(app);
            ui.editing = false;
            ui.hints_revealed = 1;
            ui.exercise_pane = basic::ui::ExercisePane::Problem;
        }),
        ("pomodoro-running", |app, _| {
            app.set_screen(Screen::Pomodoro).unwrap();
            app.toggle_pomodoro().unwrap();
            app.pomodoro.remaining_seconds = 17 * 60 + 42;
        }),
        ("prompt", |app, _| {
            app.start_new_note_prompt();
            for character in "learning/rust/ownership.md".chars() {
                app.prompt_push(character);
            }
        }),
    ];

    if demo {
        seed_demo(&copy)?;
    }

    for (name, setup) in &scenes {
        if only
            .as_deref()
            .is_some_and(|only| !only.split(',').any(|o| o == *name))
        {
            continue;
        }
        for (width, height) in &sizes {
            let database = Database::open(&copy)?;
            let mut app = App::new(config.clone(), database)?;
            let mut state = UiState::default();
            setup(&mut app, &mut state);
            let buffer = ui::render_with(&app, &mut state, *width, *height);
            let file = out.join(format!("{name}-{width}x{height}.html"));
            std::fs::write(&file, snapshot::buffer_to_html(&buffer, name))?;
            std::fs::write(
                out.join(format!("{name}-{width}x{height}.txt")),
                snapshot::buffer_to_text(&buffer),
            )?;
        }
    }
    println!("capturas en {}", out.display());
    Ok(())
}

/// Actividad sintética y determinista para revisar visualizaciones.
fn seed_demo(path: &std::path::Path) -> anyhow::Result<()> {
    let database = Database::open(path)?;
    let connection = database.connection();
    let today = chrono::Local::now().date_naive();
    for offset in 0..300i64 {
        let seed = (offset * 7919 + 13) % 97;
        if seed % 5 == 0 && offset > 2 {
            continue;
        }
        let seconds = (seed * 53) % 5400;
        let pomodoros = seconds / 1500;
        let day = (today - chrono::Duration::days(offset))
            .format("%Y-%m-%d")
            .to_string();
        connection.execute(
            "INSERT INTO daily_activity (day, study_seconds, pomodoros_completed, updated_at)
             VALUES (?1, ?2, ?3, 0)
             ON CONFLICT(day) DO UPDATE SET study_seconds = excluded.study_seconds,
                 pomodoros_completed = excluded.pomodoros_completed",
            rusqlite::params![day, seconds, pomodoros],
        )?;
    }
    let now = basic::infra::catalog::unix_now();
    // Algunas notas vencidas y marcadas, para la pantalla de repaso.
    connection.execute(
        "INSERT OR REPLACE INTO learning_state
         (document_id, status, last_opened_at, review_due_at, interval_days, updated_at)
         SELECT id, CASE WHEN id % 2 = 0 THEN 'needs_review' ELSE 'learned' END,
                ?1 - 86400 * 3, ?1 - 86400 * (id % 4), 3, ?1
         FROM documents WHERE is_stub = 0 AND missing_at IS NULL
         ORDER BY word_count DESC LIMIT 6",
        [now],
    )?;
    // Rutas a medias: HTML entera y el principio de otras.
    connection.execute_batch(
        "INSERT OR REPLACE INTO learning_state
         (document_id, status, last_opened_at, interval_days, updated_at)
         SELECT id, 'learned', 0, 3, 0 FROM documents
         WHERE is_stub = 0 AND missing_at IS NULL
           AND (path LIKE '%html%' OR path LIKE '%linux%' OR path LIKE '%javascript%');
         INSERT OR REPLACE INTO code_lab_lesson_progress (lesson_id, status, updated_at)
         SELECT l.id, 'completed', 0
         FROM code_lab_lessons l JOIN code_lab_paths p ON p.id = l.path_id
         WHERE p.language IN ('linux', 'cpp') AND l.order_index < 7;
         INSERT OR REPLACE INTO code_lab_exercise_progress (exercise_id, status, updated_at)
         SELECT id, 'solved', 0 FROM code_lab_exercises
         WHERE language IN ('html', 'web', 'html-css', 'css') OR (language IN ('linux', 'javascript') AND level = 1);",
    )?;
    for index in 0..6i64 {
        let started = now - 3600 * (index + 1);
        connection.execute(
            "INSERT INTO pomodoro_sessions
             (phase, planned_seconds, actual_seconds, started_at, ended_at, status,
              cycle_position, category)
             VALUES ('focus', 1500, ?1, ?2, ?3, ?4, ?5, 'development')",
            rusqlite::params![
                if index == 2 { 600 } else { 1500 },
                started,
                started + 1500,
                if index == 2 { "cancelled" } else { "completed" },
                index % 4 + 1
            ],
        )?;
    }
    Ok(())
}

fn lesson(key: &str) -> LessonKey {
    LessonKey::parse(key).unwrap()
}

fn open_technology(app: &mut App, name: &str) {
    app.set_screen(Screen::Learn).unwrap();
    app.open_technology(TechnologyId::parse(name).unwrap())
        .unwrap();
}
