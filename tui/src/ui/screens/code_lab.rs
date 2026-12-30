//! Code Lab: catálogo de ejercicios por dificultad con su ficha.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::code_lab::domain::{Difficulty, Exercise, ExerciseStatus};
use crate::domain::format_duration;
use crate::route::Lesson;

use super::widgets::{page_header, relative_day};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Hint, Row, card, empty_state, fit, list, pad, pad_left, progress,
    split_columns, take_top, wrap,
};
use crate::ui::logos;
use crate::ui::markdown;
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

pub fn status_glyph(status: ExerciseStatus) -> &'static str {
    match status {
        ExerciseStatus::NotStarted => glyph::RING,
        ExerciseStatus::Attempted => glyph::HALF,
        ExerciseStatus::Solved => glyph::CHECK,
        ExerciseStatus::NeedsReview => glyph::REVIEW,
    }
}

pub fn draw(frame: &mut Frame, area: Rect, app: &App, _ui: &UiState, theme: &Theme) {
    let stats = &app.code_lab.stats;
    let daily = &app.code_lab.daily;
    let focus = app.code_lab.focus.and_then(|key| app.lesson(key));
    let subtitle = if let Some(lesson) = focus {
        let key = lesson.key;
        vec![
            Span::styled(
                key.technology.name(),
                Style::default().fg(logos::tint(key.technology, theme)),
            ),
            Span::styled(format!(" {} ", glyph::ARROW), theme.faint()),
            Span::styled(
                format!("lección {} {}", key.number(), key.spec().title),
                Style::default().fg(theme.blue),
            ),
            Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
            Span::styled(
                format!("{}/{} resueltos", lesson.solved(), lesson.exercises.len()),
                theme.muted(),
            ),
        ]
    } else {
        vec![
            Span::styled(
                app.code_lab
                    .language
                    .map_or("Todos los lenguajes", |id| id.name()),
                Style::default().fg(theme.aqua),
            ),
            Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
            Span::styled(
                format!(
                    "{}/{} ejercicios resueltos",
                    stats.exercises_solved, stats.exercises
                ),
                theme.muted(),
            ),
            Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
            Span::styled(
                format!("{}/{} lecciones", stats.lessons_completed, stats.lessons),
                theme.muted(),
            ),
        ]
    };
    let mut right = vec![Span::styled("hoy ", theme.faint())];
    let goal = &daily.exercises;
    let ratio = if goal.target > 0 {
        goal.done as f64 / goal.target as f64
    } else {
        0.0
    };
    right.extend(progress(
        ratio,
        10,
        if goal.complete() {
            theme.green
        } else {
            theme.aqua
        },
        theme,
    ));
    right.push(Span::styled(
        format!(" {}/{} ejercicios", goal.done, goal.target),
        theme.muted(),
    ));
    let right = if Breakpoint::of(area.width).at_least(Breakpoint::Compact) {
        right
    } else {
        Vec::new()
    };
    let body = page_header(frame, area, theme, "Code Lab", subtitle, right);
    let (tab_area, body) = take_top(body, 2);
    let tab_area = Rect {
        height: 1,
        ..tab_area
    };
    match focus {
        Some(lesson) => concepts_line(frame, tab_area, lesson, theme),
        None => difficulty_tabs(frame, tab_area, app, theme),
    }

    if app.code_lab.exercises.is_empty() {
        empty_state(
            frame,
            body,
            theme,
            "No hay ejercicios en esta dificultad",
            "Ejecuta `basic code-lab seed` o cambia de dificultad con ←→.",
        );
        return;
    }
    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let (list_area, detail_area) = if wide {
        let (left, right) = split_columns(body, 54, 3);
        (left, Some(right))
    } else {
        (body, None)
    };
    exercise_list(frame, list_area, app, theme);
    if let Some(detail_area) = detail_area
        && let Some(exercise) = app.code_lab.exercises.get(app.code_lab.selected)
    {
        detail(frame, detail_area, app, exercise, theme);
    }
}

fn difficulty_tabs(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let mut spans = Vec::new();
    for difficulty in Difficulty::ALL {
        let active = difficulty == app.code_lab.difficulty;
        let color = theme.difficulty(difficulty);
        let background = if active { theme.elevated } else { theme.bg };
        spans.push(Span::styled(
            format!(" {} ", glyph::DOT),
            Style::default().fg(color).bg(background),
        ));
        spans.push(Span::styled(
            format!("{} ", difficulty.label()),
            if active {
                Style::default()
                    .fg(theme.fg)
                    .bg(background)
                    .add_modifier(Modifier::BOLD)
            } else {
                theme.muted()
            },
        ));
        spans.push(Span::raw("  "));
    }
    frame.render_widget(
        Paragraph::new(components::justify(
            spans,
            vec![
                Span::styled("←→ ", theme.key()),
                Span::styled("dificultad  ", theme.faint()),
                Span::styled("Tab ", theme.key()),
                Span::styled("lenguaje", theme.faint()),
            ],
            area.width as usize,
        )),
        area,
    );
    let current = Difficulty::ALL
        .iter()
        .position(|difficulty| *difficulty == app.code_lab.difficulty)
        .unwrap_or(0);
    for (index, difficulty) in Difficulty::ALL.iter().enumerate() {
        let label = format!(" {} {} ", glyph::DOT, difficulty.label());
        if let Some(found) = mouse::find(frame, area, &label) {
            mouse::steps(
                found,
                KeyCode::Left,
                KeyCode::Right,
                index as isize - current as isize,
            );
        }
    }
    mouse::hints(
        frame,
        area,
        &[Hint::new("←→", "dificultad"), Hint::new("Tab", "lenguaje")],
    );
}

/// Al practicar una lección, qué conceptos se trabajan.
fn concepts_line(frame: &mut Frame, area: Rect, lesson: &Lesson, theme: &Theme) {
    let mut spans = vec![Span::styled("SE PRACTICA  ", theme.section())];
    for concept in lesson.key.spec().concepts {
        spans.push(Span::styled(
            format!(" {concept} "),
            Style::default().fg(theme.aqua).bg(theme.surface),
        ));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(
        Paragraph::new(components::justify(
            spans,
            vec![
                Span::styled("←→ ", theme.key()),
                Span::styled("todos los ejercicios", theme.faint()),
            ],
            area.width as usize,
        )),
        area,
    );
    mouse::hints(frame, area, &[Hint::new("←→", "todos los ejercicios")]);
}

fn exercise_list(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let solved = app
        .code_lab
        .exercises
        .iter()
        .filter(|exercise| {
            app.code_lab
                .progress
                .get(&exercise.id)
                .is_some_and(|progress| progress.status.is_solved())
        })
        .count();
    let meta = format!("{solved}/{} resueltos", app.code_lab.exercises.len());
    let body = card(frame, area, theme, "Ejercicios", &meta, true);
    let wide = body.width >= 56;
    let rows = app
        .code_lab
        .exercises
        .iter()
        .map(|exercise| {
            let progress = app.code_lab.progress.get(&exercise.id);
            let status = progress
                .map(|progress| progress.status)
                .unwrap_or(ExerciseStatus::NotStarted);
            let mut right = Vec::new();
            let locked = app.exercise_requires(exercise.id);
            if let Some(difficulty) = locked {
                right.push(Span::styled(
                    format!("tras un {}  ", difficulty.label()),
                    theme.faint(),
                ));
            }
            if app.code_lab.focus.is_some() {
                right.push(Span::styled(
                    exercise.difficulty.label(),
                    Style::default().fg(theme.difficulty(exercise.difficulty)),
                ));
            } else if wide {
                right.push(Span::styled(fit(&exercise.topic, 18), theme.faint()));
            }
            let attempts = progress.map(|progress| progress.attempts).unwrap_or(0);
            let best = progress.map(|progress| progress.best_score).unwrap_or(0.0);
            right.push(Span::styled(
                pad_left(
                    &if attempts > 0 {
                        format!("{attempts}× {:>3.0}%", best * 100.0)
                    } else {
                        "—".to_string()
                    },
                    10,
                ),
                if status.is_solved() {
                    theme.success()
                } else {
                    theme.muted()
                },
            ));
            right.push(Span::raw(" "));
            Row::new(vec![
                Span::styled(
                    format!("{} ", status_glyph(status)),
                    Style::default().fg(theme.exercise_status(status)),
                ),
                logos::mark_of(&exercise.language, theme),
                Span::raw(" "),
                Span::styled(
                    exercise.title.clone(),
                    if locked.is_some() {
                        theme.faint()
                    } else {
                        theme.text()
                    },
                ),
            ])
            .right(right)
        })
        .collect();
    list(frame, body, theme, rows, Some(app.code_lab.selected), true);
}

fn detail(frame: &mut Frame, area: Rect, app: &App, exercise: &Exercise, theme: &Theme) {
    let body = card(frame, area, theme, "Ficha", "", false);
    let width = body.width as usize;
    let mut lines = Vec::new();
    for line in wrap(&exercise.title, width) {
        lines.push(Line::from(Span::styled(line, theme.title())));
    }
    lines.push(Line::from(vec![
        Span::styled(
            format!("{} {}", glyph::DOT, exercise.difficulty.label()),
            Style::default().fg(theme.difficulty(exercise.difficulty)),
        ),
        Span::styled(
            format!(
                "  {}  nivel {}  {}  {}",
                glyph::SEP,
                exercise.level,
                glyph::SEP,
                exercise.topic
            ),
            theme.muted(),
        ),
    ]));
    lines.push(Line::from(""));
    let description = markdown::render(&exercise.description_md, theme, body.width);
    lines.extend(description.lines.into_iter().take(8));
    lines.push(Line::from(""));
    if !exercise.concepts.is_empty() {
        let mut chips = Vec::new();
        for concept in &exercise.concepts {
            chips.push(Span::styled(
                format!(" {concept} "),
                Style::default().fg(theme.aqua).bg(theme.surface),
            ));
            chips.push(Span::raw(" "));
        }
        lines.push(Line::from(components::fit_spans(chips, width)));
        lines.push(Line::from(""));
    }
    let label = 11;
    if let Some(key) = app.lesson_of_exercise(exercise.id) {
        lines.push(Line::from(vec![
            Span::styled(pad("lección", label), theme.muted()),
            Span::styled(
                fit(
                    &format!("{} {}", key.number(), key.spec().title),
                    width.saturating_sub(label),
                ),
                Style::default().fg(theme.blue),
            ),
        ]));
    }
    lines.push(Line::from(vec![
        Span::styled(pad("casos", label), theme.muted()),
        Span::styled(
            format!(
                "{} visibles {} {} ocultos",
                exercise.visible_cases().count(),
                glyph::SEP,
                exercise.hidden_case_count()
            ),
            theme.text(),
        ),
    ]));
    if let Some(progress) = app.code_lab.progress.get(&exercise.id) {
        let color = theme.exercise_status(progress.status);
        lines.push(Line::from(vec![
            Span::styled(pad("estado", label), theme.muted()),
            Span::styled(
                format!(
                    "{} {}",
                    status_glyph(progress.status),
                    progress.status.label()
                ),
                Style::default().fg(color),
            ),
        ]));
        if progress.attempts > 0 {
            lines.push(Line::from(vec![
                Span::styled(pad("intentos", label), theme.muted()),
                Span::styled(
                    format!(
                        "{} {} mejor {}/{}",
                        progress.attempts,
                        glyph::SEP,
                        progress.best_tests_passed,
                        progress.tests_total
                    ),
                    theme.text(),
                ),
            ]));
        }
        if progress.seconds_spent > 0 {
            lines.push(Line::from(vec![
                Span::styled(pad("tiempo", label), theme.muted()),
                Span::styled(format_duration(progress.seconds_spent), theme.text()),
            ]));
        }
        if let Some(solved) = progress.solved_at {
            lines.push(Line::from(vec![
                Span::styled(pad("resuelto", label), theme.muted()),
                Span::styled(relative_day(solved), theme.success()),
            ]));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Enter", theme.key()),
        Span::styled(" abre el editor", theme.faint()),
    ]));
    frame.render_widget(Paragraph::new(lines), body);
    mouse::hints(frame, body, &[Hint::new("Enter", "abre el editor")]);
}
