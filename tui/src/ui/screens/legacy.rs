//! Pantallas anteriores al rediseño. Se sustituyen una a una.
#![allow(dead_code)]

use std::collections::HashMap;

use chrono::{Datelike, Duration as ChronoDuration, NaiveDate};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph};

use crate::app::{App, format_clock};
use crate::domain::{activity_level, format_duration};

use crate::ui::Theme;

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
