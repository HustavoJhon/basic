//! Repasar: una tarjeta con qué estudiar y por qué, la cola a la derecha y
//! la calificación siempre visible. Notas y conceptos comparten diseño.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Screen};
use crate::code_lab::domain::NoteItemType;
use crate::domain::{LearningStatus, ReviewRating};
use crate::infra::catalog::unix_now;

use super::widgets::{page_header, relative_day, tabs};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Row, card, card_height, empty_state, fit, list, split_columns, take_bottom,
    take_top, wrap,
};
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, _ui: &UiState, theme: &Theme) {
    let notes = app.review_queue.len();
    let concepts = app.code_lab.concepts.len();
    let subtitle = if notes + concepts == 0 {
        vec![Span::styled("Todo al día.", theme.success())]
    } else {
        vec![
            Span::styled(
                format!("{} pendientes", notes + concepts),
                Style::default().fg(theme.purple),
            ),
            Span::styled(
                format!(
                    " {} califica del 1 al 4 según lo bien que lo recuerdes",
                    glyph::SEP
                ),
                theme.muted(),
            ),
        ]
    };
    let scope = app.review_scope.as_ref().map(|scope| {
        Span::styled(
            format!("{} {}", scope.key.number(), scope.key.spec().title),
            Style::default().fg(theme.blue),
        )
    });
    let body = page_header(
        frame,
        area,
        theme,
        if scope.is_some() {
            "Repasar la lección"
        } else {
            "Repasar"
        },
        subtitle,
        scope.into_iter().collect(),
    );
    let (tab_area, body) = take_top(body, 2);
    let on_concepts = app.screen == Screen::ConceptReview;
    let notes_label = format!("Notas {notes}");
    let concepts_label = format!("Conceptos {concepts}");
    tabs(
        frame,
        tab_area,
        &[(&notes_label, !on_concepts), (&concepts_label, on_concepts)],
        theme,
    );

    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let (card_area, queue_area) = if wide {
        let (left, right) = split_columns(body, 62, 3);
        (left, Some(right))
    } else {
        (body, None)
    };
    let (card_area, rating_area) = take_bottom(card_area, card_height(2));

    if on_concepts {
        if app.code_lab.concepts.is_empty() {
            empty_state(
                frame,
                body,
                theme,
                "No hay conceptos pendientes",
                "Las lecciones y los ejercicios programan conceptos para repasar.",
            );
            return;
        }
        concept_card(frame, card_area, app, theme);
        if let Some(queue) = queue_area {
            concept_queue(frame, queue, app, theme);
        }
    } else {
        if app.review_queue.is_empty() {
            empty_state(
                frame,
                body,
                theme,
                "No hay notas para repasar",
                "Las notas vuelven aquí cuando toca. ←→ cambia entre notas y conceptos.",
            );
            return;
        }
        note_card(frame, card_area, app, theme);
        if let Some(queue) = queue_area {
            note_queue(frame, queue, app, theme);
        }
    }
    ratings(frame, rating_area, theme);
}

/// Botonera de calificación: tecla, etiqueta y efecto.
fn ratings(frame: &mut Frame, area: Rect, theme: &Theme) {
    let options = [
        (ReviewRating::Again, theme.red, "vuelve mañana"),
        (ReviewRating::Hard, theme.warning, "plazo corto"),
        (ReviewRating::Good, theme.green, "plazo normal"),
        (ReviewRating::Easy, theme.blue, "plazo largo"),
    ];
    let rest = card(frame, area, theme, "¿Cuánto lo recuerdas?", "", false);
    let slot = (rest.width / 4).max(1) as usize;
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    for (index, (rating, color, effect)) in options.iter().enumerate() {
        top.push(Span::styled(
            format!(" {} ", index + 1),
            Style::default()
                .fg(theme.bg)
                .bg(*color)
                .add_modifier(Modifier::BOLD),
        ));
        top.push(Span::styled(
            components::pad(&format!(" {}", rating.label()), slot.saturating_sub(3)),
            Style::default().fg(*color).add_modifier(Modifier::BOLD),
        ));
        mouse::press(
            Rect {
                x: rest.x + (slot * index) as u16,
                width: slot as u16,
                ..rest
            },
            KeyCode::Char((b'1' + index as u8) as char),
        );
        bottom.push(Span::styled(
            components::pad(&format!("    {effect}"), slot),
            theme.faint(),
        ));
    }
    frame.render_widget(
        Paragraph::new(vec![Line::from(top), Line::from(bottom)]),
        rest,
    );
}

fn note_card(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Some(document) = app.review_queue.get(app.review_index) else {
        return;
    };
    let meta = format!("{} de {}", app.review_index + 1, app.review_queue.len());
    let body = card(frame, area, theme, "Tarjeta", &meta, true);
    let width = body.width as usize;
    let mut lines = Vec::new();
    for line in wrap(&document.title, width) {
        lines.push(Line::from(Span::styled(
            line,
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(Span::styled(
        fit(&document.path, width),
        theme.faint(),
    )));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled("POR QUÉ AHORA", theme.section())));
    let mut reasons = Vec::new();
    if document.status == LearningStatus::NeedsReview {
        reasons.push("La marcaste para repasar.".to_string());
    }
    if let Some(due) = document.review_due_at {
        let when = relative_day(due);
        reasons.push(if due <= unix_now() {
            format!("El repaso espaciado lo programó para {when}.")
        } else {
            format!("Próximo repaso {when}.")
        });
    }
    if reasons.is_empty() {
        reasons.push("Está en la cola de repaso.".to_string());
    }
    for reason in reasons {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", glyph::REVIEW),
                Style::default().fg(theme.purple),
            ),
            Span::styled(fit(&reason, width.saturating_sub(2)), theme.text()),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("QUÉ RECORDAR", theme.section())));
    let remaining = (body.height as usize).saturating_sub(lines.len() + 2);
    let excerpt = if document.excerpt.trim().is_empty() {
        "Sin extracto: abre la nota para repasarla.".to_string()
    } else {
        document.excerpt.trim().to_string()
    };
    for line in wrap(&excerpt, width).into_iter().take(remaining.max(1)) {
        lines.push(Line::from(Span::styled(line, theme.muted())));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Enter", theme.key()),
        Span::styled(" lee la nota completa antes de calificar", theme.faint()),
    ]));
    frame.render_widget(Paragraph::new(lines), body);
}

fn note_queue(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = card(frame, area, theme, "Cola", "", false);
    let rows = app
        .review_queue
        .iter()
        .map(|document| {
            Row::new(vec![
                Span::styled(
                    format!("{} ", glyph::REVIEW),
                    Style::default().fg(theme.purple),
                ),
                Span::styled(document.title.clone(), theme.text()),
            ])
            .right(vec![Span::styled(
                format!(
                    "{} ",
                    document.review_due_at.map(relative_day).unwrap_or_default()
                ),
                theme.faint(),
            )])
        })
        .collect();
    list(frame, body, theme, rows, Some(app.review_index), false);
}

fn concept_card(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Some(concept) = app.code_lab.concepts.get(app.code_lab.concept_index) else {
        return;
    };
    let meta = format!(
        "{} de {}",
        app.code_lab.concept_index + 1,
        app.code_lab.concepts.len()
    );
    let body = card(frame, area, theme, "Concepto", &meta, true);
    let width = body.width as usize;
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                concept.concept.clone(),
                Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(
                format!(" {} ", concept.language),
                Style::default().fg(theme.aqua).bg(theme.surface),
            ),
        ]),
        Line::from(Span::styled(
            format!(
                "nivel {} {} intervalo {} días {} facilidad {:.2}",
                concept.level,
                glyph::SEP,
                concept.interval_days,
                glyph::SEP,
                concept.ease_factor
            ),
            theme.faint(),
        )),
        Line::from(""),
        Line::from(Span::styled("POR QUÉ AHORA", theme.section())),
    ];
    let mut reasons = Vec::new();
    match concept.due_at {
        None => reasons.push("Concepto nuevo: todavía no lo has repasado.".to_string()),
        Some(due) => reasons.push(format!("Le toca repaso desde {}.", relative_day(due))),
    }
    if concept.lapses > 0 {
        reasons.push(format!(
            "Lo has olvidado {} {}.",
            concept.lapses,
            if concept.lapses == 1 { "vez" } else { "veces" }
        ));
    }
    if let Some(last) = concept.last_reviewed_at {
        reasons.push(format!("Último repaso: {}.", relative_day(last)));
    }
    for reason in reasons {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", glyph::REVIEW),
                Style::default().fg(theme.purple),
            ),
            Span::styled(fit(&reason, width.saturating_sub(2)), theme.text()),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("CÓMO REPASARLO", theme.section())));
    for line in wrap(
        "Explica el concepto con tus palabras y escribe un ejemplo mínimo. Califica según lo fácil que te resultó.",
        width,
    ) {
        lines.push(Line::from(Span::styled(line, theme.muted())));
    }
    lines.push(Line::from(""));
    if let Ok(Some(path)) = app.linked_note_path(NoteItemType::Concept, concept.id) {
        lines.push(Line::from(vec![
            Span::styled("nota ", theme.faint()),
            Span::styled(fit(&path, width.saturating_sub(6)), theme.link()),
            Span::styled("  n abre", theme.faint()),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("n", theme.key()),
            Span::styled(" crea una nota con tus ejemplos", theme.faint()),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), body);
}

fn concept_queue(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = card(frame, area, theme, "Cola", "", false);
    let rows = app
        .code_lab
        .concepts
        .iter()
        .map(|concept| {
            let color = if concept.lapses > 0 {
                theme.red
            } else {
                theme.purple
            };
            Row::new(vec![
                Span::styled(format!("{} ", glyph::LOCK), Style::default().fg(color)),
                Span::styled(concept.concept.clone(), theme.text()),
            ])
            .right(vec![Span::styled(
                format!("{} ", concept.language),
                theme.faint(),
            )])
        })
        .collect();
    list(
        frame,
        body,
        theme,
        rows,
        Some(app.code_lab.concept_index),
        false,
    );
}
