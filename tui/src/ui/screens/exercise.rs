//! Ejercicio: un pequeño IDE. Enunciado a la izquierda, editor a la derecha
//! y salida abajo (plegable). En pantallas estrechas los paneles se apilan
//! como pestañas y solo se ve el que tiene el foco.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, ExerciseWorkspace};
use crate::code_lab::domain::{Exercise, NoteItemType};
use crate::code_lab::runners::split_case;

use super::code_lab::status_glyph;
use crate::ui::components::{
    Breakpoint, card, card_height, empty_state, fit, fit_spans, justify, pad, panel, take_bottom,
    take_top, text_width, wrap,
};
use crate::ui::markdown;
use crate::ui::mouse::{self, Click};
use crate::ui::theme::{Theme, glyph};
use crate::ui::{ExercisePane, UiState};

/// Nombre del archivo que el runner crea para cada lenguaje.
fn file_name(language: &str) -> &'static str {
    match language {
        "csharp" => "Program.cs",
        "rust" => "main.rs",
        "python" => "main.py",
        "javascript" => "main.js",
        "typescript" => "main.ts",
        "java" => "Main.java",
        "html-css" => "index.html",
        "sql" => "consulta.sql",
        "cpp" => "main.cpp",
        "linux" => "script.sh",
        _ => "main",
    }
}

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let Some(workspace) = &app.code_lab.workspace else {
        empty_state(
            frame,
            area,
            theme,
            "No hay un ejercicio abierto",
            "Esc para volver.",
        );
        return;
    };
    let (header, body) = take_top(area, 2);
    draw_header(frame, header, app, workspace, theme);

    let breakpoint = Breakpoint::of(area.width);
    let output_height = if ui.output_expanded {
        (body.height * 2 / 5)
            .max(8)
            .min(body.height.saturating_sub(6))
    } else {
        // Una fila, más el aviso cuando se ha revelado la solución.
        card_height(1 + u16::from(workspace.solution.is_some()))
    };

    if !breakpoint.at_least(Breakpoint::Compact) {
        // Apilado: una pestaña por panel.
        let (tabs, rest) = take_top(body, 2);
        pane_tabs(frame, Rect { height: 1, ..tabs }, ui, theme);
        match ui.exercise_pane {
            ExercisePane::Problem => problem(frame, rest, app, workspace, ui, theme),
            ExercisePane::Editor => {
                let (editor_area, output_area) =
                    take_bottom(rest, output_height.min(rest.height / 2).max(3));
                editor(frame, editor_area, workspace, ui, theme);
                output(frame, output_area, app, workspace, ui, theme);
            }
            ExercisePane::Output => output(frame, rest, app, workspace, ui, theme),
        }
        return;
    }

    let (top, output_area) = take_bottom(body, output_height);
    let left_width = ((top.width as u32 * 38 / 100) as u16).clamp(34, 64);
    let problem_area = Rect {
        width: left_width,
        ..top
    };
    let editor_area = Rect {
        x: top.x + left_width + 3,
        width: top.width.saturating_sub(left_width + 3),
        ..top
    };
    problem(frame, problem_area, app, workspace, ui, theme);
    editor(frame, editor_area, workspace, ui, theme);
    output(frame, output_area, app, workspace, ui, theme);
}

fn draw_header(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    workspace: &ExerciseWorkspace,
    theme: &Theme,
) {
    let exercise = &workspace.exercise;
    let progress = &workspace.progress;
    let mut left = vec![
        Span::styled(
            format!("{} ", glyph::POINTER),
            Style::default().fg(theme.aqua),
        ),
        Span::styled(exercise.title.clone(), theme.title()),
        Span::styled(
            format!("  {} {}", glyph::DOT, exercise.difficulty.label()),
            Style::default().fg(theme.difficulty(exercise.difficulty)),
        ),
        Span::styled(
            format!("  {}  {}", glyph::SEP, exercise.topic),
            theme.muted(),
        ),
    ];
    if let Some(key) = app.lesson_of_exercise(exercise.id) {
        left.push(Span::styled(
            format!(
                "  {}  lección {} {}",
                glyph::SEP,
                key.number(),
                key.spec().title
            ),
            Style::default().fg(theme.blue),
        ));
    }
    let mut right = vec![Span::styled(
        format!(
            "{} {}",
            status_glyph(progress.status),
            progress.status.label()
        ),
        Style::default().fg(theme.exercise_status(progress.status)),
    )];
    if progress.attempts > 0 {
        right.push(Span::styled(
            format!(
                "  {}  {} {}  {}  mejor {:.0}%",
                glyph::SEP,
                progress.attempts,
                if progress.attempts == 1 {
                    "intento"
                } else {
                    "intentos"
                },
                glyph::SEP,
                progress.best_score * 100.0
            ),
            theme.muted(),
        ));
    }
    frame.render_widget(
        Paragraph::new(justify(left, right, area.width as usize)),
        Rect { height: 1, ..area },
    );
}

const PANES: [(ExercisePane, &str); 3] = [
    (ExercisePane::Problem, "Enunciado"),
    (ExercisePane::Editor, "Código"),
    (ExercisePane::Output, "Salida"),
];

fn pane_tabs(frame: &mut Frame, area: Rect, ui: &UiState, theme: &Theme) {
    let mut spans = Vec::new();
    for (pane, label) in PANES {
        let active = ui.exercise_pane == pane;
        spans.push(Span::styled(
            format!(" {label} "),
            if active {
                Style::default()
                    .fg(theme.fg)
                    .bg(theme.elevated)
                    .add_modifier(Modifier::BOLD)
            } else {
                theme.muted()
            },
        ));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(
        Paragraph::new(justify(
            spans,
            vec![Span::styled("Tab cambia", theme.faint())],
            area.width as usize,
        )),
        area,
    );
    for (pane, label) in PANES {
        mouse::text(frame, area, &format!(" {label} "), Click::Pane(pane));
    }
}

// ── Enunciado ───────────────────────────────────────────────────────────

fn problem(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    workspace: &ExerciseWorkspace,
    ui: &UiState,
    theme: &Theme,
) {
    let focused = ui.exercise_pane == ExercisePane::Problem && !ui.editing;
    mouse::on(area, Click::Pane(ExercisePane::Problem));
    let area = card(frame, area, theme, "Enunciado", "", focused);
    let lines = problem_lines(app, &workspace.exercise, ui, theme, area.width, focused);
    let scrollable = lines.len() > area.height as usize;
    // Si hay más contenido, la última fila indica cuánto queda.
    let height = area.height.saturating_sub(u16::from(scrollable)) as usize;
    let max = lines.len().saturating_sub(height);
    let scroll = (ui.problem_scroll as usize).min(max);
    ui.problem_max.set(max as u16);
    frame.render_widget(
        Paragraph::new(
            lines
                .into_iter()
                .skip(scroll)
                .take(height)
                .collect::<Vec<_>>(),
        ),
        area,
    );
    if scrollable {
        let text = if scroll < max {
            format!("↓ {} líneas más  ·  Tab y j/k para leer", max - scroll)
        } else {
            "fin del enunciado".to_string()
        };
        frame.render_widget(
            Paragraph::new(Span::styled(fit(&text, area.width as usize), theme.faint())),
            Rect {
                y: area.bottom() - 1,
                height: 1,
                ..area
            },
        );
    }
}

fn heading(title: &str, meta: &str, focused: bool, theme: &Theme) -> Line<'static> {
    let mut spans = vec![Span::styled(
        title.to_uppercase(),
        if focused {
            theme.section_focused()
        } else {
            theme.section()
        },
    )];
    if !meta.is_empty() {
        spans.push(Span::styled(format!("  {meta}"), theme.faint()));
    }
    Line::from(spans)
}

fn problem_lines(
    app: &App,
    exercise: &Exercise,
    ui: &UiState,
    theme: &Theme,
    width: u16,
    focused: bool,
) -> Vec<Line<'static>> {
    let text_width = width as usize;
    let block = Style::default().fg(theme.fg).bg(theme.surface);
    let mut lines = markdown::render(&exercise.description_md, theme, width).lines;
    lines.push(Line::from(""));

    if !exercise.examples.is_empty() {
        lines.push(heading("Ejemplos", "", focused, theme));
        for (index, example) in exercise.examples.iter().enumerate() {
            if index > 0 {
                lines.push(Line::from(""));
            }
            for (label, value) in
                example_blocks(&exercise.language, &example.input, &example.output)
            {
                let room = text_width.saturating_sub(9);
                let rows = value.split('\n').flat_map(|text| fold(text, room));
                for (row, text) in rows.enumerate() {
                    let tag = if row == 0 { label } else { "" };
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!(" {}", pad(tag, 8)),
                            Style::default().fg(theme.faint).bg(theme.surface),
                        ),
                        Span::styled(pad(&text, room), block),
                    ]));
                }
            }
            if let Some(explanation) = &example.explanation {
                for text in wrap(explanation, text_width) {
                    lines.push(Line::from(Span::styled(
                        text,
                        theme.faint().add_modifier(Modifier::ITALIC),
                    )));
                }
            }
        }
        lines.push(Line::from(""));
    }

    if !exercise.constraints.is_empty() {
        lines.push(heading("Restricciones", "", focused, theme));
        let list: String = exercise
            .constraints
            .iter()
            .map(|constraint| format!("- {constraint}\n"))
            .collect();
        lines.extend(markdown::render(&list, theme, width).lines);
        lines.push(Line::from(""));
    }

    if !exercise.concepts.is_empty() {
        lines.push(heading("Conceptos", "", focused, theme));
        let mut chips = Vec::new();
        for concept in &exercise.concepts {
            chips.push(Span::styled(
                format!(" {concept} "),
                Style::default().fg(theme.aqua).bg(theme.surface),
            ));
            chips.push(Span::raw(" "));
        }
        lines.push(Line::from(fit_spans(chips, text_width)));
        lines.push(Line::from(""));
    }

    let total_hints = exercise.hints.len();
    if total_hints > 0 {
        let meta = format!("{}/{total_hints}", ui.hints_revealed.min(total_hints));
        lines.push(heading("Pistas", &meta, focused, theme));
        if ui.hints_revealed > 0 {
            let list: String = exercise
                .hints
                .iter()
                .take(ui.hints_revealed)
                .enumerate()
                .map(|(index, hint)| format!("{}. {hint}\n", index + 1))
                .collect();
            lines.extend(markdown::render(&list, theme, width).lines);
        }
        if ui.hints_revealed < total_hints {
            lines.push(Line::from(vec![
                Span::styled("h", theme.key()),
                Span::styled(
                    format!(
                        " muestra la pista {} (en modo normal)",
                        ui.hints_revealed + 1
                    ),
                    theme.faint(),
                ),
            ]));
        }
        lines.push(Line::from(""));
    }

    let visible: Vec<_> = exercise.visible_cases().collect();
    let hidden = exercise.hidden_case_count();
    lines.push(heading(
        "Casos de prueba",
        &format!("{} visibles {} {hidden} ocultos", visible.len(), glyph::SEP),
        focused,
        theme,
    ));
    for case in visible {
        // El ejemplo ya se ve entero más arriba.
        let shown = exercise.examples.iter().any(|example| {
            example.input.trim_end() == case.input.trim_end()
                && example.output.trim_end() == case.expected_output.trim_end()
        });
        if shown && case.expected_output.trim_end().contains('\n') {
            lines.push(Line::from(vec![
                Span::styled(case.name.clone(), theme.muted()),
                Span::styled("  el de arriba", theme.faint()),
            ]));
            continue;
        }
        lines.push(Line::from(Span::styled(case.name.clone(), theme.muted())));
        let input = case.input.replace('\n', " ⏎ ");
        let expected = case.expected_output.replace('\n', " ⏎ ");
        lines.push(Line::from(vec![
            Span::styled(
                fit(&input, text_width.saturating_sub(6) / 2),
                Style::default().fg(theme.fg).bg(theme.surface),
            ),
            Span::styled(format!(" {} ", "→"), theme.faint()),
            Span::styled(
                fit(&expected, text_width.saturating_sub(6) / 2),
                Style::default().fg(theme.green).bg(theme.surface),
            ),
        ]));
    }
    lines.push(Line::from(""));
    if let Ok(Some(path)) = app.linked_note_path(NoteItemType::Exercise, exercise.id) {
        lines.push(Line::from(vec![
            Span::styled("nota ", theme.faint()),
            Span::styled(fit(&path, text_width.saturating_sub(5)), theme.link()),
        ]));
    }
    lines
}

// ── Editor ──────────────────────────────────────────────────────────────

fn editor(
    frame: &mut Frame,
    area: Rect,
    workspace: &ExerciseWorkspace,
    ui: &UiState,
    theme: &Theme,
) {
    let focused = ui.exercise_pane == ExercisePane::Editor;
    let Some(code_editor) = &ui.editor else {
        empty_state(frame, area, theme, "Preparando el editor…", "");
        return;
    };
    let mut left = vec![
        Span::styled(
            file_name(&workspace.exercise.language),
            if focused {
                theme.section_focused()
            } else {
                theme.section()
            },
        ),
        Span::styled(format!("  {}", workspace.exercise.language), theme.faint()),
    ];
    if code_editor.dirty() {
        left.push(Span::styled(
            format!("  {} sin guardar", glyph::DOT),
            Style::default().fg(theme.warning),
        ));
    }
    if workspace.solution.is_some() {
        left.push(Span::styled(
            "  solución de referencia",
            Style::default().fg(theme.warning),
        ));
    }
    let (line, column) = code_editor.cursor_position();
    let right = vec![Span::styled(
        format!("Ln {line}, Col {column}"),
        theme.faint(),
    )];
    let body = panel(frame, area, theme, left, right, focused);
    mouse::on(area, Click::Pane(ExercisePane::Editor));
    mouse::on(body, Click::Code);
    code_editor.render(frame, body, focused, ui.editing && focused);
}

// ── Salida ──────────────────────────────────────────────────────────────

fn output(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    workspace: &ExerciseWorkspace,
    ui: &UiState,
    theme: &Theme,
) {
    if area.height < 2 {
        return;
    }
    let focused = ui.exercise_pane == ExercisePane::Output && !ui.editing;
    let toggle = if ui.output_expanded {
        "o contraer"
    } else {
        "o expandir"
    };
    let body = card(frame, area, theme, "Salida", toggle, focused);
    mouse::on(area, Click::Pane(ExercisePane::Output));
    // F6 vale también mientras se edita, cuando la «o» es texto.
    if let Some(found) = mouse::find(frame, Rect { height: 1, ..area }, toggle) {
        mouse::press(found, KeyCode::F(6));
    }
    let width = body.width as usize;

    let mut lines: Vec<Line<'static>> = Vec::new();
    if app.code_lab.pending_run {
        let spinner = glyph::SPINNER[(ui.tick as usize) % glyph::SPINNER.len()];
        lines.push(Line::from(vec![
            Span::styled(format!("{spinner} "), Style::default().fg(theme.blue)),
            Span::styled("Compilando y ejecutando los casos de prueba…", theme.text()),
        ]));
    } else if let Some(result) = &workspace.result {
        let passed = result.passed();
        let (label, color) = if passed {
            (format!("{} SUPERADO", glyph::CHECK), theme.green)
        } else {
            (format!("{} FALLIDO", glyph::CROSS), theme.red)
        };
        let mut summary = vec![
            Span::styled(
                format!(" {label} "),
                Style::default()
                    .fg(theme.bg)
                    .bg(color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "  {}/{} tests  {}  {:.2} s",
                    result.tests_passed,
                    result.tests_total,
                    glyph::SEP,
                    result.duration_ms as f64 / 1000.0
                ),
                theme.text(),
            ),
        ];
        let language = workspace.exercise.language.as_str();
        let compiled = matches!(language, "csharp" | "rust" | "java" | "cpp");
        // Un navegador acepta cualquier página: no hay nada que comprobar.
        match result.compile_ok.filter(|_| language != "html-css") {
            Some(true) => summary.push(Span::styled(
                format!(
                    "  {}  {} correcta",
                    glyph::SEP,
                    if compiled { "compilación" } else { "sintaxis" }
                ),
                theme.muted(),
            )),
            Some(false) => summary.push(Span::styled(
                format!(
                    "  {}  error de {}",
                    glyph::SEP,
                    if compiled { "compilación" } else { "sintaxis" }
                ),
                theme.error(),
            )),
            None => {}
        }
        if let Some(sdk) = &result.sdk_version {
            summary.push(Span::styled(
                format!(
                    "  {}  {} {sdk}",
                    glyph::SEP,
                    match language {
                        "javascript" | "typescript" => "Node.js",
                        "python" => "Python",
                        "rust" => "Rust",
                        "java" => "Java",
                        "html-css" => "Chromium",
                        "sql" => "SQLite",
                        "cpp" => "C++",
                        "linux" => "Bash",
                        _ => "SDK",
                    }
                ),
                theme.faint(),
            ));
        }
        lines.push(Line::from(fit_spans(summary, width)));

        if let Some(error) = result.first_error() {
            lines.push(Line::from(""));
            for text in compiler_messages(error).iter().take(16) {
                // Rojo solo para los errores; el resto acompaña en segundo plano.
                let (rule, style) = if text.starts_with("error") || text.contains(": error") {
                    (theme.error(), theme.text())
                } else if text.contains(": warning ") {
                    (theme.fg(theme.warning), theme.muted())
                } else {
                    (theme.rule(), theme.muted())
                };
                // Sin partir la línea se conserva la alineación de `^`.
                let room = width.saturating_sub(2);
                let chunks = if text_width(text) <= room {
                    vec![text.clone()]
                } else {
                    wrap(text, room)
                };
                for chunk in chunks {
                    lines.push(Line::from(vec![
                        Span::styled("│ ", rule),
                        Span::styled(chunk, style),
                    ]));
                }
            }
        }

        let visible: Vec<_> = result.cases.iter().filter(|case| case.visible).collect();
        if !visible.is_empty() {
            lines.push(Line::from(""));
        }
        let name_width = visible
            .iter()
            .map(|case| text_width(&case.name))
            .max()
            .unwrap_or(0)
            .clamp(6, 22);
        for case in visible {
            let (symbol, color) = if case.passed {
                (glyph::CHECK, theme.green)
            } else {
                (glyph::CROSS, theme.red)
            };
            let mut spans = vec![
                Span::styled(format!("{symbol} "), Style::default().fg(color)),
                Span::styled(pad(&case.name, name_width), theme.text()),
                Span::styled(format!("{:>6} ms  ", case.duration_ms), theme.faint()),
            ];
            let multiline = case.expected.contains('\n') || case.actual.contains('\n');
            if !case.passed && multiline && !case.actual.is_empty() {
                lines.push(Line::from(fit_spans(spans, width)));
                lines.extend(side_by_side(&case.expected, &case.actual, width, theme));
                continue;
            }
            if !case.passed {
                spans.push(Span::styled("esperado ", theme.faint()));
                spans.push(Span::styled(
                    case.expected.replace('\n', " ⏎ "),
                    Style::default().fg(theme.green),
                ));
                spans.push(Span::styled("  obtenido ", theme.faint()));
                spans.push(Span::styled(
                    if case.actual.is_empty() {
                        "(vacío)".to_string()
                    } else {
                        case.actual.replace('\n', " ⏎ ")
                    },
                    Style::default().fg(theme.red),
                ));
            }
            lines.push(Line::from(fit_spans(spans, width)));
        }
        let hidden = result.cases.iter().filter(|case| !case.visible).count();
        if hidden > 0 {
            let passed_hidden = result
                .cases
                .iter()
                .filter(|case| !case.visible && case.passed)
                .count();
            let color = if passed_hidden == hidden {
                theme.green
            } else {
                theme.red
            };
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", glyph::LOCK), Style::default().fg(color)),
                Span::styled(
                    format!("ocultos: {passed_hidden}/{hidden} superados"),
                    theme.muted(),
                ),
                Span::styled("  (su contenido no se muestra)", theme.faint()),
            ]));
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("F5", theme.key()),
            Span::styled(" o ", theme.faint()),
            Span::styled("r", theme.key()),
            Span::styled(
                " compila y ejecuta los casos de prueba. Guarda con Ctrl+S.",
                theme.muted(),
            ),
        ]));
    }
    if workspace.solution.is_some() {
        lines.push(Line::from(Span::styled(
            "La solución de referencia está en el editor; ejecutarla sí cuenta como intento.",
            Style::default().fg(theme.warning),
        )));
    }

    let max = lines.len().saturating_sub(body.height as usize);
    ui.output_max.set(max as u16);
    let scroll = (ui.output_scroll as usize).min(max);
    frame.render_widget(
        Paragraph::new(
            lines
                .into_iter()
                .skip(scroll)
                .take(body.height as usize)
                .collect::<Vec<_>>(),
        ),
        body,
    );
}

/// Partes de un ejemplo con su etiqueta. En SQL y Linux la entrada puede tener
/// datos que se preparan antes y comprobaciones que se ejecutan después.
fn example_blocks<'a>(
    language: &str,
    input: &'a str,
    output: &'a str,
) -> Vec<(&'static str, &'a str)> {
    match language {
        "html-css" => vec![("prueba", input), ("valor", output)],
        "sql" => {
            let (before, after) = match input.split_once("-- después\n") {
                Some((before, after)) => (before, after),
                None => (input, ""),
            };
            non_empty(vec![
                ("antes", before.trim_end()),
                ("después", after.trim_end()),
                ("muestra", output),
            ])
        }
        "linux" => {
            let (before, call, after) = split_case(input);
            non_empty(vec![
                ("antes", before.trim_end()),
                ("comando", call.unwrap_or("")),
                ("después", after.trim_end()),
                ("muestra", output),
            ])
        }
        _ => vec![("entrada", input), ("salida", output)],
    }
}

fn non_empty<'a>(mut blocks: Vec<(&'static str, &'a str)>) -> Vec<(&'static str, &'a str)> {
    blocks.retain(|(_, value)| !value.is_empty());
    blocks
}

/// Parte por palabras solo lo que no cabe, para conservar la sangría del resto.
fn fold(text: &str, width: usize) -> Vec<String> {
    if text_width(text) <= width {
        vec![text.to_string()]
    } else {
        wrap(text, width)
    }
}

/// Dos columnas, línea a línea, con las diferencias señaladas.
fn side_by_side(expected: &str, actual: &str, width: usize, theme: &Theme) -> Vec<Line<'static>> {
    let expected: Vec<&str> = expected.trim_end().lines().collect();
    let actual: Vec<&str> = actual.trim_end().lines().collect();
    let widest = expected
        .iter()
        .map(|text| text_width(text))
        .max()
        .unwrap_or(0);
    let column = widest.clamp(10, (width.saturating_sub(7) / 2).max(10));
    let mut lines = vec![Line::from(Span::styled(
        format!("    {}   obtenido", pad("esperado", column)),
        theme.faint(),
    ))];
    for row in 0..expected.len().max(actual.len()) {
        let (left, right) = (expected.get(row), actual.get(row));
        let same = left == right;
        let style = |color| {
            if same {
                theme.muted()
            } else {
                Style::default().fg(color)
            }
        };
        lines.push(Line::from(fit_spans(
            vec![
                Span::styled(
                    if same { "    " } else { "  ≠ " },
                    Style::default().fg(theme.red),
                ),
                Span::styled(pad(left.copied().unwrap_or(""), column), style(theme.green)),
                Span::raw("   "),
                Span::styled(right.copied().unwrap_or("").to_string(), style(theme.red)),
            ],
            width,
        )));
    }
    lines
}

/// Limpia la salida del compilador: rutas temporales reducidas al nombre
/// del archivo y, en la de .NET y `tsc`, que dedican una línea a cada mensaje,
/// sin duplicados y con los errores antes que las advertencias. Las demás
/// señalan el código en varias líneas y se dejan como están.
fn compiler_messages(output: &str) -> Vec<String> {
    let short = |line: &str| {
        line.split(' ')
            .map(|word| match word.rfind('/') {
                Some(index) if index > 0 && word.starts_with('/') && !word.starts_with("//") => {
                    &word[index + 1..]
                }
                _ => word,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    if !output.contains("): error ") && !output.contains("): warning ") {
        return output
            .lines()
            .map(|line| short(line.trim_end()))
            .filter(|line| !line.is_empty())
            .collect();
    }
    let mut seen = std::collections::HashSet::new();
    let mut errors = Vec::new();
    let mut others = Vec::new();
    for line in output.lines() {
        let mut line = line.trim().to_string();
        if let Some(start) = line.rfind(" [")
            && line.ends_with(".csproj]")
        {
            line.truncate(start);
        }
        let line = short(&line);
        if line.is_empty() || !seen.insert(line.clone()) {
            continue;
        }
        if line.contains(": error ") {
            errors.push(line);
        } else {
            others.push(line);
        }
    }
    errors.extend(others);
    errors
}

#[cfg(test)]
mod tests {
    use super::{compiler_messages, example_blocks};

    #[test]
    fn examples_split_the_data_from_the_checks() {
        assert_eq!(
            example_blocks("sql", "", "1 | Ana"),
            [("muestra", "1 | Ana")]
        );
        assert_eq!(
            example_blocks("sql", "CREATE TABLE t (a);\n-- después\nSELECT 1;", "1"),
            [
                ("antes", "CREATE TABLE t (a);"),
                ("después", "SELECT 1;"),
                ("muestra", "1")
            ]
        );
        assert_eq!(
            example_blocks("linux", "touch a\n$ script.sh a\nls", "a"),
            [
                ("antes", "touch a"),
                ("comando", "script.sh a"),
                ("después", "ls"),
                ("muestra", "a")
            ]
        );
        assert_eq!(
            example_blocks("python", "2", "4"),
            [("entrada", "2"), ("salida", "4")]
        );
    }

    #[test]
    fn compiler_output_is_shortened_and_errors_come_first() {
        let output = "/tmp/x/project/Program.cs(2,1): warning CS1: aviso [/tmp/x/project/A.csproj]\n\
                      /tmp/x/project/Program.cs(1,1): error CS2: fallo [/tmp/x/project/A.csproj]\n\
                      /tmp/x/project/Program.cs(2,1): warning CS1: aviso [/tmp/x/project/A.csproj]";
        assert_eq!(
            compiler_messages(output),
            vec![
                "Program.cs(1,1): error CS2: fallo".to_string(),
                "Program.cs(2,1): warning CS1: aviso".to_string(),
            ]
        );
    }

    #[test]
    fn messages_that_point_to_the_code_keep_their_alignment() {
        let output = "Main.java:2: error: incompatible types\n    int x = \"a\"; // nota\n            ^\n\n1 error\n";
        assert_eq!(
            compiler_messages(output),
            vec![
                "Main.java:2: error: incompatible types",
                "    int x = \"a\"; // nota",
                "            ^",
                "1 error",
            ]
        );
        assert_eq!(
            compiler_messages("/tmp/x/project/main.js:3\n  a b\n    ^"),
            vec!["main.js:3", "  a b", "    ^"]
        );
    }
}
