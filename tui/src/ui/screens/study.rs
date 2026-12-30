//! Una lección: qué se aprende, qué falta y la explicación al lado.
//!
//! La columna izquierda es el recorrido (comprender, practicar, repasar) y
//! la derecha muestra el documento del vault que la explica.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::app::study::{LessonNext, StudyStep, next_in};
use crate::code_lab::domain::ExerciseStatus;
use crate::domain::LearningStatus;
use crate::route::{Lesson, LessonKey, LessonState};
use crate::typing::Writing;

use super::code_lab::status_glyph;
use super::widgets::{learning_badge, page_header, state_badge, state_color};
use crate::ui::UiState;
use crate::ui::components::{
    self, Row, card, empty_state, fit, fit_spans, list, split_columns, take_bottom, take_top, wrap,
};
use crate::ui::logos;
use crate::ui::markdown;
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

pub fn draw(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    _ui: &UiState,
    theme: &Theme,
    key: LessonKey,
) {
    let Some(lesson) = app.lesson(key) else {
        return;
    };
    let spec = key.spec();
    let separator = || Span::styled(format!(" {} ", glyph::ARROW), theme.faint());
    let subtitle = vec![
        Span::styled(
            key.technology.name(),
            Style::default().fg(logos::tint(key.technology, theme)),
        ),
        separator(),
        Span::styled(
            format!("{:02} {}", key.module_index() + 1, key.module().title),
            theme.muted(),
        ),
        separator(),
        Span::styled(key.module().stage.label(), theme.muted()),
    ];
    let right = vec![
        state_badge(lesson.state, theme),
        Span::styled(
            format!(" {}", lesson.state.label()),
            Style::default().fg(state_color(lesson.state, theme)),
        ),
    ];
    let title = format!("{}  {}", key.number(), spec.title);
    let body = page_header(frame, area, theme, &title, subtitle, right);

    let (left, preview_area) = if area.width >= 96 {
        let (left, right) = split_columns(body, 44, 3);
        (left, Some(right))
    } else {
        (body, None)
    };
    path(frame, left, app, lesson, preview_area.is_none(), theme);
    if let Some(preview_area) = preview_area {
        preview(frame, preview_area, app, lesson, theme);
    }
}

/// Pasos de la lección con su estado: leer, comprender, practicar.
fn stepper(lesson: &Lesson, theme: &Theme) -> Vec<Span<'static>> {
    let primary = || lesson.readings.iter().filter(|reading| reading.primary);
    let mut steps = Vec::new();
    if primary().next().is_some() {
        steps.push((
            "leer",
            primary().all(|reading| reading.status != LearningStatus::Pending),
        ));
        steps.push((
            "comprender",
            primary().all(|reading| {
                matches!(
                    reading.status,
                    LearningStatus::Learned | LearningStatus::NeedsReview
                )
            }),
        ));
    }
    if let Some(quiz) = &lesson.quiz {
        steps.push((
            "cuestionario",
            quiz.status == crate::code_lab::domain::LessonStatus::Completed,
        ));
    }
    if !lesson.exercises.is_empty() {
        steps.push(("practicar", lesson.practice_left() == 0));
    }
    if !lesson.key.spec().phrases.is_empty() {
        steps.push(("escribir", !lesson.writing_left()));
    }
    steps.push(("completar", lesson.state == LessonState::Completed));
    let current = steps.iter().position(|(_, done)| !done);
    let mut spans = Vec::new();
    for (index, (label, done)) in steps.into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::styled(format!(" {} ", glyph::ARROW), theme.faint()));
        }
        let style = if done {
            theme.success()
        } else if Some(index) == current {
            theme.info().add_modifier(Modifier::BOLD)
        } else {
            theme.faint()
        };
        let mark = if done {
            format!("{} ", glyph::CHECK)
        } else {
            String::new()
        };
        spans.push(Span::styled(format!("{mark}{label}"), style));
    }
    spans
}

/// Qué hará `c` ahora mismo.
fn next_label(app: &App, lesson: &Lesson) -> String {
    match next_in(lesson) {
        LessonNext::Read(..) => "leer la explicación".to_string(),
        LessonNext::Understand(..) => "seguir leyendo".to_string(),
        LessonNext::Quiz(_) => "responder el cuestionario".to_string(),
        LessonNext::Exercise(id) => lesson
            .exercises
            .iter()
            .find(|exercise| exercise.id == id)
            .map(|exercise| format!("resolver «{}»", exercise.title))
            .unwrap_or_default(),
        LessonNext::Write(_) => "escribir sus frases".to_string(),
        LessonNext::Done => app
            .route(lesson.key.technology)
            .and_then(|route| route.after(lesson.key))
            .map(|next| {
                format!(
                    "siguiente lección: {} {}",
                    next.key.number(),
                    next.key.spec().title
                )
            })
            .unwrap_or_else(|| "fin de la ruta".to_string()),
    }
}

/// Recorrido de la lección. `with_preview` añade la explicación debajo si
/// sobra sitio, para las terminales sin columna derecha.
fn path(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    lesson: &Lesson,
    with_preview: bool,
    theme: &Theme,
) {
    let spec = lesson.key.spec();
    let width = area.width as usize;
    let mut intro = Vec::new();
    for line in wrap(spec.summary, width) {
        intro.push(Line::from(Span::styled(line, theme.text())));
    }
    let mut chips = Vec::new();
    for concept in spec.concepts {
        chips.push(Span::styled(
            format!(" {concept} "),
            Style::default().fg(theme.blue).bg(theme.surface),
        ));
        chips.push(Span::raw(" "));
    }
    intro.push(Line::from(fit_spans(chips, width)));
    if area.height >= 14 {
        intro.push(Line::from(""));
    }
    if lesson.is_available() {
        intro.push(Line::from(fit_spans(stepper(lesson, theme), width)));
    }
    let (top, rest) = take_top(area, intro.len() as u16 + 1);
    frame.render_widget(Paragraph::new(intro), top);

    let (steps, footer) = take_bottom(rest, 2);
    let mut rows = Vec::new();
    let mut selected = None;
    let mut section = "";
    for (index, step) in app.study.steps.iter().enumerate() {
        let title = match step {
            StudyStep::Reading { .. } | StudyStep::Part { .. } => "Comprender",
            StudyStep::Quiz(_) if lesson.exercises.is_empty() => "Comprobar",
            StudyStep::Write(_) => "Practicar escribiendo · sin tiempo",
            StudyStep::Quiz(_) | StudyStep::Exercise(_) => "Practicar en Code Lab",
            StudyStep::Review => "Repasar · opcional",
        };
        if title != section {
            if !rows.is_empty() && steps.height >= 14 {
                rows.push(Row::new(Vec::new()).fixed());
            }
            section = title;
            rows.push(Row::new(vec![Span::styled(title.to_uppercase(), theme.section())]).fixed());
        }
        if index == app.study.selected {
            selected = Some(rows.len());
        }
        rows.push(step_row(app, lesson, step, theme));
    }
    if rows.is_empty() {
        empty_state(
            frame,
            steps,
            theme,
            "Esta lección todavía no tiene contenido",
            "a asocia un documento que ya tengas; n crea una nota nueva.",
        );
    } else {
        let used = rows.len() as u16 + 1;
        let steps = if with_preview && !app.study.body.trim().is_empty() && steps.height >= used + 7
        {
            let (steps, below) = take_top(steps, used);
            preview(frame, below, app, lesson, theme);
            steps
        } else {
            steps
        };
        list(frame, steps, theme, rows, selected, true);
    }
    mouse::press(footer, KeyCode::Char('c'));
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(glyph::HRULE.repeat(width), theme.rule())),
            Line::from(fit_spans(
                vec![
                    Span::styled("c ", theme.key()),
                    Span::styled(next_label(app, lesson), theme.text()),
                ],
                width,
            )),
        ]),
        footer,
    );
}

fn step_row(app: &App, lesson: &Lesson, step: &StudyStep, theme: &Theme) -> Row {
    let unknown = || Row::new(Vec::new());
    match step {
        StudyStep::Reading { document, section } => {
            let Some(reading) = lesson
                .readings
                .iter()
                .find(|reading| reading.document == *document && reading.section == *section)
            else {
                return unknown();
            };
            let Some(document) = app.document(*document) else {
                return unknown();
            };
            let title = match section {
                Some(section) => format!("{section} · en {}", document.title),
                None => document.title.clone(),
            };
            let kind = if reading.empty {
                "vacío".to_string()
            } else if reading.primary {
                format!("{} min", document.reading_minutes.max(1))
            } else {
                reading.kind.label().to_string()
            };
            let mut right = Vec::new();
            if reading.manual {
                right.push(Span::styled("fijado  ", theme.faint()));
            }
            right.push(Span::styled(kind, theme.faint()));
            Row::new(vec![
                learning_badge(reading.status, theme),
                Span::raw(" "),
                Span::styled(
                    title,
                    if reading.primary {
                        theme.text()
                    } else {
                        theme.muted()
                    },
                ),
            ])
            .right(right)
        }
        StudyStep::Part { heading, facet, .. } => Row::new(vec![
            Span::styled(format!("  {} ", glyph::ARROW), theme.faint()),
            Span::styled(heading.clone(), theme.muted()),
        ])
        .right(vec![Span::styled(facet.label(), theme.faint())]),
        StudyStep::Quiz(_) => {
            let Some(quiz) = &lesson.quiz else {
                return unknown();
            };
            let color = theme.lesson_status(quiz.status);
            Row::new(vec![
                Span::styled(format!("{} ", glyph::LOCK), Style::default().fg(color)),
                Span::styled(quiz.title.clone(), theme.text()),
            ])
            .right(vec![Span::styled("lección y cuestionario", theme.faint())])
        }
        StudyStep::Exercise(id) => {
            let Some(exercise) = lesson.exercises.iter().find(|item| item.id == *id) else {
                return unknown();
            };
            let locked = lesson.requires(exercise);
            let mut right = Vec::new();
            if let Some(difficulty) = locked {
                right.push(Span::styled(
                    format!("tras un {}  ", difficulty.label()),
                    theme.faint(),
                ));
            } else if exercise.status == ExerciseStatus::Attempted {
                right.push(Span::styled("intentado  ", theme.info()));
            }
            right.push(Span::styled(
                exercise.difficulty.label(),
                Style::default().fg(theme.difficulty(exercise.difficulty)),
            ));
            Row::new(vec![
                Span::styled(
                    format!("{} ", status_glyph(exercise.status)),
                    Style::default().fg(theme.exercise_status(exercise.status)),
                ),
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
        }
        StudyStep::Write(mode) => {
            let (title, detail, done) = match mode {
                Writing::Copy => ("Copiar las frases", "con traducción", lesson.copied),
                Writing::Recall => ("Traducir de memoria", "del español", lesson.recalled),
            };
            let (mark, color) = if done {
                (glyph::CHECK, theme.green)
            } else {
                (glyph::RING, theme.faint)
            };
            Row::new(vec![
                Span::styled(format!("{mark} "), Style::default().fg(color)),
                Span::styled(title, theme.text()),
            ])
            .right(vec![Span::styled(detail, theme.faint())])
        }
        StudyStep::Review => Row::new(vec![
            Span::styled(
                format!("{} ", glyph::REVIEW),
                Style::default().fg(theme.purple),
            ),
            Span::styled("Repetición espaciada de esta lección", theme.muted()),
        ])
        .right(if lesson.review {
            vec![Span::styled(
                "toca repasar",
                Style::default().fg(theme.purple),
            )]
        } else {
            Vec::new()
        }),
    }
}

/// Comienzo de la explicación, tal como está escrita en el vault.
fn preview(frame: &mut Frame, area: Rect, app: &App, lesson: &Lesson, theme: &Theme) {
    let source = lesson
        .readings
        .first()
        .filter(|reading| reading.primary)
        .and_then(|reading| app.document(reading.document));
    let meta = source.map(|document| document.path.clone());
    let meta = fit(
        meta.as_deref().unwrap_or(""),
        (area.width as usize).saturating_sub(16),
    );
    let body = card(frame, area, theme, "Explicación", &meta, false);
    if app.study.body.trim().is_empty() {
        let (title, hint) = if lesson.quiz.is_some() {
            (
                "La explicación está en la lección de Code Lab",
                "c la abre con su cuestionario.",
            )
        } else {
            (
                "Falta escribir la explicación",
                "a asocia un documento que ya tengas; n crea una nota nueva.",
            )
        };
        empty_state(frame, body, theme, title, hint);
        return;
    }
    let (text, more) = take_bottom(body, 1);
    let rendered = markdown::render(&app.study.body, theme, text.width);
    let hidden = rendered.lines.len().saturating_sub(text.height as usize);
    let lines: Vec<Line> = rendered
        .lines
        .into_iter()
        .take(text.height as usize)
        .collect();
    frame.render_widget(Paragraph::new(lines), text);
    if hidden > 0 {
        frame.render_widget(
            Paragraph::new(components::justify(
                Vec::new(),
                vec![Span::styled(
                    format!("↓ {hidden} líneas más en el lector"),
                    theme.faint(),
                )],
                more.width as usize,
            )),
            more,
        );
    }
}
