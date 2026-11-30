//! Pantallas anteriores al rediseño. Se sustituyen una a una.
#![allow(dead_code)]

use std::collections::HashMap;

use chrono::{Datelike, Duration as ChronoDuration, NaiveDate};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Wrap};

use crate::app::{App, ExerciseWorkspace, format_clock};
use crate::code_lab::domain::{Difficulty, ExerciseStatus, NoteItemType};
use crate::domain::{activity_level, format_duration};

use crate::ui::{Theme, UiState};

pub(in crate::ui) fn draw_review(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    if app.review_queue.is_empty() {
        frame.render_widget(
            Paragraph::new(
                "No hay repasos pendientes. Vuelve mañana o marca una nota para repasar.",
            )
            .alignment(Alignment::Center)
            .style(theme.base())
            .block(legacy_block(theme, "repaso")),
            area,
        );
        return;
    }

    let document = &app.review_queue[app.review_index];
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(5)])
        .split(area);

    let body = vec![
        Line::from(Span::styled(
            document.title.clone(),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("{} · {}", document.path, document.status.label()),
            Style::default().fg(theme.muted),
        )),
        Line::from(""),
        Line::from(document.excerpt.clone()),
        Line::from(""),
        Line::from(Span::styled(
            format!(
                "{} de {} repasos · vence {}",
                app.review_index + 1,
                app.review_queue.len(),
                document
                    .review_due_at
                    .map(crate::infra::catalog::format_date)
                    .unwrap_or_else(|| "-".to_string())
            ),
            Style::default().fg(theme.muted),
        )),
    ];
    frame.render_widget(
        Paragraph::new(body)
            .wrap(Wrap { trim: false })
            .style(theme.base())
            .block(legacy_block(theme, "repaso")),
        rows[0],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  1 ", Style::default().fg(theme.red)),
            Span::styled("otra vez   ", Style::default().fg(theme.fg)),
            Span::styled("2 ", Style::default().fg(theme.primary)),
            Span::styled("difícil   ", Style::default().fg(theme.fg)),
            Span::styled("3 ", Style::default().fg(theme.green)),
            Span::styled("bien   ", Style::default().fg(theme.fg)),
            Span::styled("4 ", Style::default().fg(theme.blue)),
            Span::styled("fácil", Style::default().fg(theme.fg)),
        ]))
        .alignment(Alignment::Center)
        .style(theme.base())
        .block(legacy_block(theme, "calificar")),
        rows[1],
    );
}

pub(in crate::ui) fn draw_pomodoro(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(5)])
        .split(area);

    let ratio = if app.pomodoro.planned_seconds > 0 {
        (app.pomodoro.planned_seconds - app.pomodoro.remaining_seconds) as f64
            / app.pomodoro.planned_seconds as f64
    } else {
        0.0
    };
    let state = if app.pomodoro.running {
        "en marcha"
    } else if app.pomodoro.session_id.is_some() {
        "en pausa"
    } else {
        "detenido"
    };
    let lines = vec![
        Line::from(Span::styled(
            format_clock(app.pomodoro.remaining_seconds),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{} · {state}", app.pomodoro.phase.label())),
        Line::from(format!(
            "ciclo {} · {}",
            app.pomodoro.cycle + 1,
            app.pomodoro
                .document_id
                .and_then(|_| app
                    .reader
                    .as_ref()
                    .map(|reader| reader.document.title.clone()))
                .unwrap_or_else(|| "sin documento".to_string())
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .style(theme.base())
            .block(legacy_block(theme, "pomodoro")),
        rows[0],
    );

    let gauge = Gauge::default()
        .block(legacy_block(theme, "progreso"))
        .gauge_style(Style::default().fg(theme.primary).bg(theme.surface))
        .ratio(ratio.clamp(0.0, 1.0))
        .label(format!("{}%", (ratio * 100.0).round() as u32));
    frame.render_widget(gauge, rows[1]);
}

pub(in crate::ui) fn draw_stats(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let (heatmap_area, summary_area, lab_area, daily_area) = if area.width >= 100 {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(68), Constraint::Percentage(32)])
            .split(area);
        let left = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(8),
                Constraint::Length(8),
                Constraint::Length(8),
            ])
            .split(columns[0]);
        (left[0], columns[1], left[1], left[2])
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(8),
                Constraint::Length(10),
                Constraint::Length(8),
                Constraint::Length(8),
            ])
            .split(area);
        (rows[0], rows[1], rows[2], rows[3])
    };

    draw_heatmap(frame, heatmap_area, app, theme);
    draw_code_lab_stats(frame, lab_area, app, theme);
    draw_daily_goals(frame, daily_area, app, theme);

    let lines = vec![
        Line::from(vec![
            Span::styled("documentos   ", Style::default().fg(theme.muted)),
            Span::styled(
                app.stats.total.to_string(),
                Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("pendientes   ", Style::default().fg(theme.muted)),
            Span::styled(
                app.stats.pending.to_string(),
                Style::default().fg(theme.primary),
            ),
        ]),
        Line::from(vec![
            Span::styled("en curso     ", Style::default().fg(theme.muted)),
            Span::styled(
                app.stats.in_progress.to_string(),
                Style::default().fg(theme.blue),
            ),
        ]),
        Line::from(vec![
            Span::styled("para repasar ", Style::default().fg(theme.muted)),
            Span::styled(app.stats.due.to_string(), Style::default().fg(theme.red)),
        ]),
        Line::from(vec![
            Span::styled("vacíos       ", Style::default().fg(theme.muted)),
            Span::styled(
                app.stats.stubs.to_string(),
                Style::default().fg(theme.muted),
            ),
        ]),
        Line::from(vec![
            Span::styled("estudio hoy  ", Style::default().fg(theme.muted)),
            Span::styled(
                format_duration(app.stats.study_seconds_today),
                Style::default().fg(theme.green),
            ),
        ]),
        Line::from(vec![
            Span::styled("pomodoros    ", Style::default().fg(theme.muted)),
            Span::styled(
                app.stats.pomodoros_today.to_string(),
                Style::default().fg(theme.green),
            ),
        ]),
        Line::from(vec![
            Span::styled("racha        ", Style::default().fg(theme.muted)),
            Span::styled(
                format!("{} días", app.stats.streak_days),
                Style::default().fg(theme.primary),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .style(theme.base())
            .block(legacy_block(theme, "resumen")),
        summary_area,
    );
}

pub(in crate::ui) fn draw_code_lab_stats(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let stats = &app.code_lab.stats;
    let lines = vec![
        Line::from(vec![
            Span::styled("lecciones     ", Style::default().fg(theme.muted)),
            Span::styled(
                format!("{}/{}", stats.lessons_completed, stats.lessons),
                Style::default().fg(theme.primary),
            ),
        ]),
        Line::from(vec![
            Span::styled("ejercicios    ", Style::default().fg(theme.muted)),
            Span::styled(
                format!("{}/{}", stats.exercises_solved, stats.exercises),
                Style::default().fg(theme.green),
            ),
        ]),
        Line::from(vec![
            Span::styled("intentos      ", Style::default().fg(theme.muted)),
            Span::styled(
                format!("{}/{}", stats.attempts_passed, stats.attempts),
                Style::default().fg(theme.fg),
            ),
        ]),
        Line::from(vec![
            Span::styled("conceptos     ", Style::default().fg(theme.muted)),
            Span::styled(
                stats.concepts_due.to_string(),
                Style::default().fg(theme.primary),
            ),
        ]),
        Line::from(vec![
            Span::styled("tiempo lab    ", Style::default().fg(theme.muted)),
            Span::styled(
                format_duration(stats.seconds_spent),
                Style::default().fg(theme.blue),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .style(theme.base())
            .block(legacy_block(theme, "code lab")),
        area,
    );
}

pub(in crate::ui) fn draw_daily_goals(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let daily = &app.code_lab.daily;
    let lines = [&daily.lessons, &daily.exercises]
        .into_iter()
        .map(|goal| {
            let color = if goal.complete() {
                theme.green
            } else {
                theme.primary
            };
            Line::from(vec![
                Span::styled(
                    format!("{:<10} ", goal.label),
                    Style::default().fg(theme.muted),
                ),
                Span::styled(
                    format!("{}/{}", goal.done, goal.target),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
            ])
        })
        .collect::<Vec<_>>();
    let title = if daily.day.is_empty() {
        "objetivos diarios".to_string()
    } else {
        format!("objetivos diarios · {}", daily.day)
    };
    frame.render_widget(
        Paragraph::new(lines)
            .style(theme.base())
            .block(legacy_block(theme, &title)),
        area,
    );
}

pub(in crate::ui) fn draw_heatmap(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let by_day: HashMap<&str, i64> = app
        .activity
        .iter()
        .map(|day| (day.day.as_str(), day.study_seconds))
        .collect();
    let today = app
        .activity
        .last()
        .and_then(|day| NaiveDate::parse_from_str(&day.day, "%Y-%m-%d").ok())
        .unwrap_or_else(|| chrono::Local::now().date_naive());
    // Alinear las columnas al lunes para que las etiquetas de fila sean fieles.
    let mut start = today - ChronoDuration::days(364);
    start -= ChronoDuration::days(start.weekday().num_days_from_monday() as i64);
    let weeks = ((today - start).num_days() / 7 + 1) as usize;

    let labels = ["L", "M", "X", "J", "V", "S", "D"];
    let mut lines = Vec::new();
    for (row, label) in labels.iter().enumerate() {
        let mut spans = vec![Span::styled(
            format!("  {label} "),
            Style::default().fg(theme.muted),
        )];
        for week in 0..weeks {
            let date = start + ChronoDuration::days((week * 7 + row) as i64);
            if date > today {
                spans.push(Span::raw(" "));
                continue;
            }
            let key = date.format("%Y-%m-%d").to_string();
            let seconds = by_day.get(key.as_str()).copied().unwrap_or(0);
            spans.push(Span::styled(
                "■",
                Style::default().fg(heat_color(seconds, theme)),
            ));
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("  menos ", Style::default().fg(theme.muted)),
        Span::styled("■", Style::default().fg(theme.surface)),
        Span::styled("■", Style::default().fg(Color::Rgb(0x4a, 0x5a, 0x28))),
        Span::styled("■", Style::default().fg(Color::Rgb(0x7a, 0x8a, 0x2a))),
        Span::styled("■", Style::default().fg(theme.green)),
        Span::styled("■", Style::default().fg(theme.primary)),
        Span::styled(" más", Style::default().fg(theme.muted)),
    ]));

    frame.render_widget(
        Paragraph::new(lines)
            .style(theme.base())
            .block(legacy_block(theme, "actividad · últimos 365 días")),
        area,
    );
}

pub(in crate::ui) fn heat_color(seconds: i64, theme: &Theme) -> Color {
    match activity_level(seconds) {
        0 => theme.surface,
        1 => Color::Rgb(0x4a, 0x5a, 0x28),
        2 => Color::Rgb(0x7a, 0x8a, 0x2a),
        3 => theme.green,
        _ => theme.primary,
    }
}

pub(in crate::ui) fn draw_code_lab(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(4)])
        .split(area);

    let mut tabs = Vec::new();
    for (index, difficulty) in Difficulty::ALL.iter().enumerate() {
        let style = if *difficulty == app.code_lab.difficulty {
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.muted)
        };
        tabs.push(Span::styled(
            format!("[{}] {} ", index + 1, difficulty.label()),
            style,
        ));
    }
    let solved = app
        .code_lab
        .exercises
        .iter()
        .filter(|exercise| {
            app.code_lab
                .progress
                .get(&exercise.id)
                .is_some_and(|progress| progress.status == ExerciseStatus::Solved)
        })
        .count();
    tabs.push(Span::styled(
        format!(
            "· {}/{} resueltos · Enter abre",
            solved,
            app.code_lab.exercises.len()
        ),
        Style::default().fg(theme.muted),
    ));
    frame.render_widget(
        Paragraph::new(Line::from(tabs))
            .style(theme.base())
            .block(legacy_block(theme, "code lab")),
        rows[0],
    );

    if app.code_lab.exercises.is_empty() {
        frame.render_widget(
            Paragraph::new("No hay ejercicios. Ejecuta `basic code-lab seed`.")
                .alignment(Alignment::Center)
                .style(theme.base())
                .block(legacy_block(theme, "ejercicios")),
            rows[1],
        );
        return;
    }

    let items = app
        .code_lab
        .exercises
        .iter()
        .map(|exercise| {
            let progress = app
                .code_lab
                .progress
                .get(&exercise.id)
                .map(|progress| progress.status)
                .unwrap_or(ExerciseStatus::NotStarted);
            let color = match progress {
                ExerciseStatus::Solved => theme.green,
                ExerciseStatus::Attempted | ExerciseStatus::NeedsReview => theme.primary,
                ExerciseStatus::NotStarted => theme.muted,
            };
            Line::from(vec![
                Span::styled(
                    format!(" {:<3}", exercise.level),
                    Style::default().fg(theme.muted),
                ),
                Span::styled(truncate(&exercise.title, 34), Style::default().fg(theme.fg)),
                Span::styled(
                    format!(" · {}", truncate(&exercise.topic, 20)),
                    Style::default().fg(theme.muted),
                ),
                Span::styled(
                    format!("  {}", progress.label()),
                    Style::default().fg(color),
                ),
            ])
        })
        .map(ListItem::new)
        .collect::<Vec<_>>();
    let list = List::new(items)
        .block(legacy_block(theme, "ejercicios"))
        .highlight_style(
            Style::default()
                .bg(theme.elevated)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▌ ");
    let mut state = ListState::default();
    state.select(Some(app.code_lab.selected));
    frame.render_stateful_widget(list, rows[1], &mut state);
}

pub(in crate::ui) fn draw_concept_review(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Some(concept) = app.code_lab.concepts.get(app.code_lab.concept_index) else {
        frame.render_widget(
            Paragraph::new(
                "No hay conceptos pendientes. Las lecciones y ejercicios los programan.",
            )
            .alignment(Alignment::Center)
            .style(theme.base())
            .block(legacy_block(theme, "repaso de conceptos")),
            area,
        );
        return;
    };
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(6), Constraint::Min(3)])
        .split(area);
    let mut header = vec![
        Line::from(vec![
            Span::styled(
                concept.concept.clone(),
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" · {}", concept.language),
                Style::default().fg(theme.muted),
            ),
        ]),
        Line::from(Span::styled(
            format!(
                "nivel {} · intervalo {} días · facilidad {:.2} · fallos {}",
                concept.level, concept.interval_days, concept.ease_factor, concept.lapses
            ),
            Style::default().fg(theme.muted),
        )),
        Line::from(Span::styled(
            concept
                .due_at
                .map(crate::infra::catalog::format_date)
                .unwrap_or_else(|| "pendiente desde el inicio".to_string()),
            Style::default().fg(theme.primary),
        )),
    ];
    if let Some(line) = note_link_line(app, NoteItemType::Concept, concept.id, theme) {
        header.push(line);
    }
    frame.render_widget(
        Paragraph::new(header)
            .style(theme.base())
            .block(legacy_block(theme, "concepto actual")),
        rows[0],
    );

    let items = app
        .code_lab
        .concepts
        .iter()
        .map(|item| ListItem::new(Line::from(item.concept.clone())))
        .collect::<Vec<_>>();
    let list = List::new(items)
        .block(legacy_block(theme, "cola de repaso"))
        .highlight_style(
            Style::default()
                .bg(theme.elevated)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▌ ");
    let mut state = ListState::default();
    state.select(Some(app.code_lab.concept_index));
    frame.render_stateful_widget(list, rows[1], &mut state);
}

pub(in crate::ui) fn note_link_line(
    app: &App,
    item_type: NoteItemType,
    item_id: i64,
    theme: &Theme,
) -> Option<Line<'static>> {
    app.linked_note_path(item_type, item_id)
        .ok()
        .flatten()
        .map(|path| {
            Line::from(vec![
                Span::styled("nota: ", Style::default().fg(theme.muted)),
                Span::styled(truncate(&path, 58), Style::default().fg(theme.blue)),
            ])
        })
}

pub(in crate::ui) fn draw_exercise(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    ui: &UiState,
    theme: &Theme,
) {
    let Some(workspace) = &app.code_lab.workspace else {
        frame.render_widget(
            Paragraph::new("No hay un ejercicio abierto. Pulsa Esc para volver.")
                .alignment(Alignment::Center)
                .style(theme.base())
                .block(legacy_block(theme, "ejercicio")),
            area,
        );
        return;
    };

    if area.width >= 100 {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
            .split(area);
        draw_exercise_detail(frame, columns[0], workspace, app, theme);
        draw_editor_panel(frame, columns[1], workspace, ui, theme);
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(8), Constraint::Min(5)])
            .split(area);
        draw_exercise_detail(frame, rows[0], workspace, app, theme);
        draw_editor_panel(frame, rows[1], workspace, ui, theme);
    }
}

pub(in crate::ui) fn draw_exercise_detail(
    frame: &mut Frame,
    area: Rect,
    workspace: &ExerciseWorkspace,
    app: &App,
    theme: &Theme,
) {
    let exercise = &workspace.exercise;
    let status_color = match workspace.progress.status {
        ExerciseStatus::Solved => theme.green,
        ExerciseStatus::Attempted | ExerciseStatus::NeedsReview => theme.primary,
        ExerciseStatus::NotStarted => theme.muted,
    };
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                truncate(&exercise.title, 30),
                Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" · {}", exercise.difficulty.label()),
                Style::default().fg(theme.primary),
            ),
        ]),
        Line::from(Span::styled(
            truncate(&exercise.description_md, 60),
            Style::default().fg(theme.muted),
        )),
    ];

    for example in exercise.examples.iter().take(2) {
        lines.push(Line::from(vec![
            Span::styled("  → ", Style::default().fg(theme.blue)),
            Span::styled(
                truncate(&format!("{} ⇒ {}", example.input, example.output), 58),
                Style::default().fg(theme.fg),
            ),
        ]));
    }
    lines.push(Line::from(vec![
        Span::styled("  casos: ", Style::default().fg(theme.muted)),
        Span::styled(
            format!(
                "{} visibles · {} ocultos",
                exercise.visible_cases().count(),
                exercise.hidden_case_count()
            ),
            Style::default().fg(theme.muted),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled("  estado: ", Style::default().fg(theme.muted)),
        Span::styled(
            workspace.progress.status.label(),
            Style::default().fg(status_color),
        ),
        Span::styled(
            format!(
                " · {} intento(s) · {:.0}%",
                workspace.progress.attempts,
                workspace.progress.best_score * 100.0
            ),
            Style::default().fg(theme.muted),
        ),
    ]));
    lines.extend(result_lines(workspace, theme));
    lines.push(Line::from(Span::styled(
        truncate(&workspace.status, 60),
        Style::default().fg(theme.primary),
    )));
    if let Some(line) = note_link_line(app, NoteItemType::Exercise, exercise.id, theme) {
        lines.push(line);
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .style(theme.surface())
            .block(legacy_block(theme, "enunciado")),
        area,
    );
}

pub(in crate::ui) fn result_lines(
    workspace: &ExerciseWorkspace,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let Some(result) = &workspace.result else {
        return Vec::new();
    };
    let mut lines = vec![Line::from(vec![
        Span::styled("  resultado: ", Style::default().fg(theme.muted)),
        Span::styled(
            format!(
                "{} · {}/{} · {} ms",
                result.status.label(),
                result.tests_passed,
                result.tests_total,
                result.duration_ms
            ),
            Style::default().fg(if result.passed() {
                theme.green
            } else {
                theme.red
            }),
        ),
    ])];
    for case in result.cases.iter().filter(|case| case.visible).take(4) {
        let color = if case.passed { theme.green } else { theme.red };
        lines.push(Line::from(vec![
            Span::styled(
                if case.passed { "  ✓ " } else { "  ✗ " },
                Style::default().fg(color),
            ),
            Span::styled(
                truncate(
                    &format!(
                        "{} · esperado «{}» · real «{}»",
                        case.name, case.expected, case.actual
                    ),
                    58,
                ),
                Style::default().fg(theme.fg),
            ),
        ]));
    }
    let hidden = result.cases.iter().filter(|case| !case.visible).count();
    if hidden > 0 {
        let passed = result
            .cases
            .iter()
            .filter(|case| !case.visible && case.passed)
            .count();
        lines.push(Line::from(Span::styled(
            format!("  ocultos: {passed}/{hidden} superados"),
            Style::default().fg(theme.muted),
        )));
    }
    if let Some(error) = result.first_error() {
        lines.push(Line::from(Span::styled(
            truncate(error, 58),
            Style::default().fg(theme.red),
        )));
    }
    lines
}

pub(in crate::ui) fn draw_editor_panel(
    frame: &mut Frame,
    area: Rect,
    workspace: &ExerciseWorkspace,
    ui: &UiState,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    if let Some(editor) = &ui.editor {
        editor.render(frame, rows[0]);
    } else {
        frame.render_widget(
            Paragraph::new("Preparando editor…")
                .alignment(Alignment::Center)
                .style(theme.base()),
            rows[0],
        );
    }
    let hint = if workspace.solution.is_some() {
        "Solución visible · Ctrl+V para ocultarla · no cuenta como intento"
    } else {
        "Ctrl+S guardar · Ctrl+Enter ejecutar · Ctrl+V solución · Esc volver"
    };
    frame.render_widget(
        Paragraph::new(Span::styled(
            truncate(hint, 78),
            Style::default().fg(theme.muted),
        )),
        rows[1],
    );
}

pub(in crate::ui) fn legacy_block(theme: &Theme, title: &str) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border))
        .title(Span::styled(
            format!(" {title} "),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ))
        .style(theme.base())
}

pub(in crate::ui) fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_string();
    }
    let mut result: String = value.chars().take(max.saturating_sub(1)).collect();
    result.push('…');
    result
}
