//! Code Lab: catálogo de ejercicios por dificultad con su ficha.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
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
    split_columns, take_top, text_width, wrap,
};
use crate::ui::logos;
use crate::ui::markdown;
use crate::ui::mouse::{self, Click};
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
    let (tab_area, body) = take_top(body, if focus.is_some() { 2 } else { 3 });
    match focus {
        Some(lesson) => concepts_line(frame, take_top(tab_area, 1).0, lesson, theme),
        None => filters(frame, tab_area, app, theme),
    }

    if app.code_lab.exercises.is_empty() {
        empty_state(
            frame,
            body,
            theme,
            "No hay ejercicios con estos filtros",
            "Pulsa x para quitarlos. Si no aparece ninguno, ejecuta `basic code-lab seed`.",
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

/// Opción de un filtro: lo que muestra, si está elegida y qué deja al pulsarla.
struct Choice {
    /// De más a menos detalle; se usa el primero que quepa.
    labels: [Vec<Span<'static>>; 2],
    active: bool,
    click: Click,
}

/// Dificultad y lenguaje, una fila cada uno. La cifra de cada opción cuenta
/// lo que quedaría al elegirla sin tocar el otro filtro.
fn filters(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let (language, difficulty) = (app.code_lab.language, app.code_lab.difficulty);
    let name = |text: &str, active: bool| {
        Span::styled(
            text.to_string(),
            if active {
                theme.strong()
            } else {
                theme.muted()
            },
        )
    };
    let count = |language, difficulty| {
        Span::styled(
            format!(" {}", app.count_exercises(language, difficulty)),
            theme.faint(),
        )
    };

    let levels = std::iter::once(None)
        .chain(Difficulty::ALL.map(Some))
        .map(|option| {
            let active = option == difficulty;
            let short = match option {
                Some(level) => vec![
                    Span::styled(
                        format!("{} ", glyph::DOT),
                        theme.fg(theme.difficulty(level)),
                    ),
                    name(level.label(), active),
                ],
                None => vec![name("todas", active)],
            };
            let mut full = short.clone();
            full.push(count(language, option));
            Choice {
                labels: [full, short],
                active,
                click: Click::Exercises(language, option),
            }
        })
        .collect();
    let languages = std::iter::once(None)
        .chain(app.lab_languages().into_iter().map(Some))
        .map(|option| {
            let active = option == language;
            let short = match option {
                Some(id) if active => vec![
                    logos::mark(id, theme, false),
                    name(&format!(" {}", id.name()), true),
                ],
                Some(id) => vec![logos::mark_soft(id, theme)],
                None => vec![name("todos", active)],
            };
            let mut full = short.clone();
            full.push(count(option, difficulty));
            Choice {
                labels: [full, short],
                active,
                click: Click::Exercises(option, difficulty),
            }
        })
        .collect();

    let (first, second) = take_top(area, 1);
    let (second, _) = take_top(second, 1);
    choices(frame, first, "dificultad", "←→", levels, theme);
    choices(frame, second, "lenguaje", "Tab", languages, theme);
}

fn choices(
    frame: &mut Frame,
    area: Rect,
    title: &'static str,
    key: &'static str,
    choices: Vec<Choice>,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    // La tecla va junto al nombre del filtro que mueve.
    let mut x = area.x + 16;
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(pad(key, 4), theme.key()),
            Span::styled(title, theme.faint()),
        ])),
        area,
    );
    mouse::hints(frame, area, &[Hint::new(key, title)]);

    let room = area.right().saturating_sub(x);
    let width = |label: &[Span]| {
        label
            .iter()
            .map(|span| text_width(&span.content) as u16)
            .sum::<u16>()
            + 2
    };
    let total = |detail: usize| -> u16 {
        choices
            .iter()
            .map(|choice| width(&choice.labels[detail]))
            .sum()
    };
    let detail = usize::from(total(0) > room);
    // Si ni así caben, se esconden las primeras hasta que se vea la elegida.
    let active = choices.iter().position(|choice| choice.active).unwrap_or(0);
    let mut first = 0;
    while first < active
        && choices[first..=active]
            .iter()
            .map(|choice| width(&choice.labels[detail]))
            .sum::<u16>()
            > room
    {
        first += 1;
    }
    let more = |frame: &mut Frame, x: u16, symbol: &'static str| {
        let cell = Rect {
            x,
            width: 1,
            height: 1,
            ..area
        };
        frame.render_widget(Paragraph::new(Span::styled(symbol, theme.muted())), cell);
    };
    if first > 0 {
        more(frame, x - 1, "‹");
    }
    for choice in choices.into_iter().skip(first) {
        let [full, short] = choice.labels;
        let label = if detail == 0 { full } else { short };
        let chip = Rect {
            x,
            width: width(&label),
            height: 1,
            ..area
        };
        if chip.right() > area.right() {
            more(frame, x.min(area.right() - 1), "›");
            break;
        }
        if choice.active {
            components::fill(frame, chip, Style::default().bg(theme.elevated));
        }
        let mut spans = vec![Span::raw(" ")];
        spans.extend(label);
        frame.render_widget(Paragraph::new(Line::from(spans)), chip);
        mouse::on(chip, choice.click);
        x = chip.right();
    }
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
            if app.code_lab.focus.is_none() && wide {
                right.push(Span::styled(fit(&exercise.topic, 18), theme.faint()));
                right.push(Span::raw("  "));
            }
            // Con la dificultad filtrada, repetirla en cada fila sobra.
            if app.code_lab.focus.is_some() || app.code_lab.difficulty.is_none() {
                right.push(Span::styled(
                    pad(exercise.difficulty.label(), 7),
                    theme.fg(theme.difficulty(exercise.difficulty)),
                ));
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
