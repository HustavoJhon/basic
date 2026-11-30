//! Lección: contenido legible a la izquierda y cuestionario a la derecha.
//! La cabecera resume el progreso del tema, los conceptos y el estado.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, LessonWorkspace};
use crate::code_lab::domain::NoteItemType;
use crate::domain::format_duration;

use super::widgets::relative_day;
use crate::ui::components::{
    self, Breakpoint, empty_state, fit, fit_spans, progress, rows, section, split_columns,
    take_bottom, take_top, wrap,
};
use crate::ui::markdown;
use crate::ui::theme::{Theme, glyph};
use crate::ui::{LessonPane, UiState};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let Some(lesson) = &app.code_lab.lesson else {
        empty_state(
            frame,
            area,
            theme,
            "No hay una lección abierta",
            "Esc para volver.",
        );
        return;
    };
    let detail = &lesson.view.detail.lesson;
    let progress_state = &lesson.view.progress;
    let width = area.width as usize;

    // Cabecera: título, progreso del tema y metadatos.
    let stats = &app.code_lab.stats;
    let ratio = if stats.lessons > 0 {
        stats.lessons_completed as f64 / stats.lessons as f64
    } else {
        0.0
    };
    let mut right = vec![Span::styled("tema ", theme.faint())];
    right.extend(progress(ratio, 12, theme.purple, theme));
    right.push(Span::styled(
        format!(" {}/{}", stats.lessons_completed, stats.lessons),
        theme.muted(),
    ));
    let title_line = components::justify(
        vec![
            Span::styled(
                format!("{} ", glyph::LOCK),
                Style::default().fg(theme.purple),
            ),
            Span::styled(detail.title.clone(), theme.title()),
        ],
        if width >= 90 { right } else { Vec::new() },
        width,
    );
    let status = progress_state.status;
    let mut meta = vec![
        Span::styled(format!("lección {}", detail.order_index), theme.muted()),
        Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
        Span::styled(format!("{} min", detail.estimated_minutes), theme.muted()),
        Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
        Span::styled(
            format!("{} {}", glyph::DOT, status.label()),
            Style::default().fg(theme.lesson_status(status)),
        ),
    ];
    if !detail.concepts.is_empty() {
        meta.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        for (index, concept) in detail.concepts.iter().enumerate() {
            if index > 0 {
                meta.push(Span::raw(" "));
            }
            meta.push(Span::styled(
                format!(" {concept} "),
                Style::default().fg(theme.aqua).bg(theme.surface),
            ));
        }
    }
    let (header, body) = take_top(area, 3);
    frame.render_widget(
        Paragraph::new(vec![title_line, Line::from(fit_spans(meta, width))]),
        header,
    );

    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let (content_area, quiz_area) = if wide {
        split_columns(body, 58, 4)
    } else {
        let [top, bottom] = rows(
            body,
            [
                ratatui::layout::Constraint::Percentage(50),
                ratatui::layout::Constraint::Percentage(50),
            ],
        );
        (
            top,
            Rect {
                y: bottom.y + 1,
                height: bottom.height.saturating_sub(1),
                ..bottom
            },
        )
    };
    if wide {
        components::vrule(
            frame,
            Rect {
                x: content_area.right() + 2,
                width: 1,
                ..content_area
            },
            theme,
        );
    }

    // Contenido.
    let content_focused = ui.lesson_pane == LessonPane::Content;
    let content_body = section(
        frame,
        content_area,
        theme,
        "Contenido",
        &detail.summary,
        content_focused,
    );
    let rendered = markdown::render(&detail.content_md, theme, content_body.width);
    let max_scroll = rendered
        .lines
        .len()
        .saturating_sub(content_body.height as usize);
    ui.lesson_max.set(max_scroll);
    let scroll = lesson.content_scroll.min(max_scroll);
    frame.render_widget(
        Paragraph::new(
            rendered
                .lines
                .into_iter()
                .skip(scroll)
                .take(content_body.height as usize)
                .collect::<Vec<_>>(),
        ),
        content_body,
    );

    quiz(frame, quiz_area, app, lesson, ui, theme);
}

fn quiz(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    lesson: &LessonWorkspace,
    ui: &UiState,
    theme: &Theme,
) {
    let questions = &lesson.view.detail.questions;
    let answered = lesson
        .answers
        .iter()
        .filter(|answer| answer.is_some())
        .count();
    let meta = format!("{answered}/{} respondidas", questions.len());
    let focused = ui.lesson_pane == LessonPane::Quiz;
    let body = section(frame, area, theme, "Cuestionario", &meta, focused);
    // En pantallas bajas el pie se reduce al estado para dejar sitio a las opciones.
    let footer_height = if body.height >= 16 { 4 } else { 2 };
    let (body, footer) = take_bottom(body, footer_height);
    let width = body.width as usize;
    let mut lines: Vec<Line<'static>> = Vec::new();

    if questions.is_empty() {
        lines.push(Line::from(Span::styled(
            "Esta lección no tiene cuestionario.",
            theme.muted(),
        )));
    }
    for (index, question) in questions.iter().enumerate() {
        let active = index == lesson.question;
        let verdict = lesson
            .result
            .as_ref()
            .and_then(|result| result.answers.get(index));
        let (mark, color) = match (verdict, lesson.answers[index]) {
            (Some(answer), _) if answer.correct => (glyph::CHECK, theme.green),
            (Some(_), _) => (glyph::CROSS, theme.red),
            (None, Some(_)) => (glyph::DOT, theme.blue),
            (None, None) => (glyph::RING, theme.faint),
        };
        let prompt_style = if active {
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
        } else {
            theme.muted()
        };
        let pointer = if active && focused {
            Span::styled(glyph::BAR, theme.accent())
        } else {
            Span::raw(" ")
        };
        let prompt_lines = wrap(
            &format!("{}. {}", index + 1, question.prompt),
            width.saturating_sub(4),
        );
        for (line_index, text) in prompt_lines.into_iter().enumerate() {
            if !active && line_index > 0 {
                break;
            }
            let text = if active {
                text
            } else {
                fit(&text, width.saturating_sub(4))
            };
            lines.push(Line::from(vec![
                pointer.clone(),
                Span::styled(
                    if line_index == 0 {
                        format!("{mark} ")
                    } else {
                        "  ".to_string()
                    },
                    Style::default().fg(color),
                ),
                Span::styled(text, prompt_style),
            ]));
        }
        if !active {
            continue;
        }
        for (option_index, option) in question.options.iter().enumerate() {
            let selected = lesson.answers[index] == Some(option_index);
            let (bullet, style) = match verdict {
                Some(answer) if option_index == answer.correct_index => {
                    (glyph::CHECK, Style::default().fg(theme.green))
                }
                Some(_) if selected => (glyph::CROSS, Style::default().fg(theme.red)),
                _ if selected => (
                    glyph::DOT,
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                _ => (glyph::RING, theme.muted()),
            };
            let text_style = if selected {
                theme.text()
            } else {
                theme.muted()
            };
            for (line_index, text) in wrap(option, width.saturating_sub(10))
                .into_iter()
                .enumerate()
            {
                lines.push(Line::from(vec![
                    Span::raw("    "),
                    Span::styled(
                        if line_index == 0 {
                            format!("{} ", option_index + 1)
                        } else {
                            "  ".to_string()
                        },
                        theme.key(),
                    ),
                    Span::styled(
                        if line_index == 0 {
                            format!("{bullet} ")
                        } else {
                            "  ".to_string()
                        },
                        style,
                    ),
                    Span::styled(text, text_style),
                ]));
            }
        }
        if let Some(answer) = verdict
            && !answer.explanation.is_empty()
        {
            for text in wrap(&answer.explanation, width.saturating_sub(4)) {
                lines.push(Line::from(vec![
                    Span::raw("    "),
                    Span::styled(text, theme.faint().add_modifier(Modifier::ITALIC)),
                ]));
            }
        }
        lines.push(Line::from(""));
    }
    frame.render_widget(Paragraph::new(lines), body);

    // Pie: resultado, próxima revisión y nota enlazada.
    let progress_state = &lesson.view.progress;
    let mut footer_lines = vec![Line::from(fit_spans(
        vec![Span::styled(
            lesson.status.clone(),
            status_style(lesson, theme),
        )],
        footer.width as usize,
    ))];
    let mut meta = Vec::new();
    if progress_state.quiz_total > 0 {
        meta.push(Span::styled(
            format!(
                "último {}/{}",
                progress_state.quiz_correct, progress_state.quiz_total
            ),
            theme.muted(),
        ));
    }
    if progress_state.seconds_spent > 0 {
        meta.push(Span::styled(
            format!(
                "  {}  {}",
                glyph::SEP,
                format_duration(progress_state.seconds_spent)
            ),
            theme.muted(),
        ));
    }
    if let Some(due) = progress_state.review_due_at {
        meta.push(Span::styled(
            format!("  {}  repaso {}", glyph::SEP, relative_day(due)),
            Style::default().fg(theme.purple),
        ));
    }
    footer_lines.push(Line::from(fit_spans(meta, footer.width as usize)));
    if let Ok(Some(path)) = app.linked_note_path(NoteItemType::Lesson, lesson.view.detail.lesson.id)
    {
        footer_lines.push(Line::from(vec![
            Span::styled("nota ", theme.faint()),
            Span::styled(
                fit(&path, footer.width.saturating_sub(6) as usize),
                theme.link(),
            ),
        ]));
    } else {
        footer_lines.push(Line::from(vec![
            Span::styled("n", theme.key()),
            Span::styled(" crea una nota enlazada en el vault", theme.faint()),
        ]));
    }
    frame.render_widget(
        Paragraph::new(footer_lines),
        Rect {
            y: footer.y + 1,
            height: footer.height.saturating_sub(1),
            ..footer
        },
    );
}

fn status_style(lesson: &LessonWorkspace, theme: &Theme) -> Style {
    match &lesson.result {
        Some(result) if result.perfect() => theme.success().add_modifier(Modifier::BOLD),
        Some(_) => Style::default().fg(theme.primary),
        None => theme.muted(),
    }
}
