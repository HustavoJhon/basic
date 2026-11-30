//! Aprender: modos de estudio como pestañas, lista y panel de estudio.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::code_lab::domain::ItemType;
use crate::domain::LearnMode;

use super::explore::{document_list, preview};
use super::widgets::{page_header, relative_day};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Row, empty_state, fit, list, pad, progress, section, split_columns, take_top,
    wrap,
};
use crate::ui::theme::{Theme, glyph};

fn description(mode: LearnMode) -> &'static str {
    match mode {
        LearnMode::Continue => "Retoma las notas que dejaste a medias.",
        LearnMode::Explore => "Recorre el vault por categorías.",
        LearnMode::Pending => "Notas que todavía no has empezado.",
        LearnMode::Review => "Notas marcadas para repasar.",
        LearnMode::Random => "Un tema al azar para salir de la rutina.",
        LearnMode::CodeLab => "Lecciones y ejercicios de Code Lab sin terminar.",
    }
}

/// Fila de pestañas: la activa se eleva, el resto queda apagado.
pub fn tabs(labels: &[(&str, bool)], width: usize, theme: &Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for (label, active) in labels {
        if *active {
            spans.push(Span::styled(
                format!(" {label} "),
                Style::default()
                    .fg(theme.fg)
                    .bg(theme.elevated)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::styled(format!(" {label} "), theme.muted()));
        }
        spans.push(Span::raw(" "));
    }
    components::justify(
        spans,
        vec![Span::styled("←→ cambiar", theme.faint())],
        width,
    )
}

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let _ = ui;
    let subtitle = vec![Span::styled(description(app.learn_mode), theme.muted())];
    let body = page_header(frame, area, theme, "Aprender", subtitle, Vec::new());
    let (tab_area, body) = take_top(body, 2);
    let labels: Vec<(&str, bool)> = LearnMode::ALL
        .iter()
        .map(|mode| (mode.label(), *mode == app.learn_mode))
        .collect();
    frame.render_widget(
        Paragraph::new(tabs(&labels, tab_area.width as usize, theme)),
        Rect {
            height: 1,
            ..tab_area
        },
    );

    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let (list_area, side) = if wide {
        let (left, right) = split_columns(body, 56, 4);
        (left, Some(right))
    } else {
        (body, None)
    };

    if app.learn_mode == LearnMode::CodeLab {
        let meta = format!("{} pendientes", app.code_lab.items.len());
        let list_body = section(frame, list_area, theme, "Code Lab", &meta, true);
        code_lab_items(frame, list_body, app, theme);
        if let Some(side) = side {
            code_lab_panel(frame, side, app, theme);
        }
        return;
    }
    let meta = format!("{} notas", app.documents.len());
    let list_body = section(frame, list_area, theme, app.learn_mode.label(), &meta, true);
    document_list(frame, list_body, app, theme, true);
    if let Some(side) = side {
        preview(frame, side, app.selected_document(), theme);
    }
}

fn code_lab_items(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    if app.code_lab.items.is_empty() {
        empty_state(
            frame,
            area,
            theme,
            "Nada a medias en Code Lab",
            "Empieza una lección o un ejercicio desde Code Lab (5).",
        );
        return;
    }
    let rows = app
        .code_lab
        .items
        .iter()
        .map(|item| {
            let (kind, color) = match item.kind {
                ItemType::Lesson => ("lección", theme.purple),
                ItemType::Exercise => ("ejercicio", theme.aqua),
            };
            let status_color = if item.status.contains("repasar") {
                theme.purple
            } else {
                theme.blue
            };
            Row::new(vec![
                Span::styled(pad(kind, 10), Style::default().fg(color)),
                Span::styled(item.title.clone(), theme.text()),
            ])
            .right(vec![
                Span::styled(item.status.clone(), Style::default().fg(status_color)),
                Span::raw(" "),
            ])
        })
        .collect();
    list(
        frame,
        area,
        theme,
        rows,
        Some(app.selected.min(app.code_lab.items.len() - 1)),
        true,
    );
}

fn code_lab_panel(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = section(frame, area, theme, "Progreso", "", false);
    let stats = &app.code_lab.stats;
    let width = body.width as usize;
    let bar = width.saturating_sub(22).clamp(8, 28);
    let ratio = |done: i32, total: i32| {
        if total > 0 {
            done as f64 / total as f64
        } else {
            0.0
        }
    };
    let mut lines = Vec::new();
    for (label, done, total, color) in [
        (
            "lecciones",
            stats.lessons_completed,
            stats.lessons,
            theme.purple,
        ),
        (
            "ejercicios",
            stats.exercises_solved,
            stats.exercises,
            theme.aqua,
        ),
    ] {
        let mut spans = vec![Span::styled(pad(label, 12), theme.muted())];
        spans.extend(progress(ratio(done, total), bar, color, theme));
        spans.push(Span::styled(format!("  {done}/{total}"), theme.text()));
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(vec![
        Span::styled(pad("conceptos", 12), theme.muted()),
        Span::styled(
            format!("{} por repasar", stats.concepts_due),
            Style::default().fg(theme.purple),
        ),
    ]));
    lines.push(Line::from(""));

    if let Some(item) = app.code_lab.items.get(app.selected) {
        lines.push(Line::from(Span::styled("SELECCIÓN", theme.section())));
        for line in wrap(&item.title, width) {
            lines.push(Line::from(Span::styled(line, theme.title())));
        }
        for line in wrap(&item.subtitle, width).into_iter().take(4) {
            lines.push(Line::from(Span::styled(line, theme.muted())));
        }
        lines.push(Line::from(""));
        let mut meta = vec![Span::styled(item.status.clone(), theme.text())];
        if let Some(due) = item.due_at {
            meta.push(Span::styled(format!("  {}  ", glyph::SEP), theme.faint()));
            meta.push(Span::styled(
                format!("repaso {}", relative_day(due)),
                Style::default().fg(theme.purple),
            ));
        }
        lines.push(Line::from(meta));
        lines.push(Line::from(vec![
            Span::styled("Enter", theme.key()),
            Span::styled(
                fit(
                    match item.kind {
                        ItemType::Lesson => " abre la lección",
                        ItemType::Exercise => " abre el ejercicio",
                    },
                    width,
                ),
                theme.faint(),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), body);
}
