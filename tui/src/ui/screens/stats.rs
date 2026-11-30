//! Estadísticas: cifras clave, heatmap anual, evolución semanal,
//! distribución por categorías y progreso de Code Lab.

use chrono::{Datelike, Duration, Local};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::code_lab::domain::DailyGoal;
use crate::domain::format_duration;

use super::widgets::{heat_legend, heatmap, longest_streak, page_header, weekly_seconds};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, bar_chart, fit, meter, pad, pad_left, progress, section, take_top,
};
use crate::ui::theme::{Theme, glyph, mix};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, _ui: &UiState, theme: &Theme) {
    let breakpoint = Breakpoint::of(area.width);
    let active_days = app
        .activity
        .iter()
        .filter(|day| day.study_seconds > 0)
        .count();
    let subtitle = vec![
        Span::styled("Último año", theme.muted()),
        Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
        Span::styled(format!("{active_days} días con estudio"), theme.muted()),
    ];
    let body = page_header(frame, area, theme, "Estadísticas", subtitle, Vec::new());

    let (kpi_area, body) = take_top(
        body,
        if breakpoint.at_least(Breakpoint::Compact) {
            3
        } else {
            5
        },
    );
    kpis(frame, kpi_area, app, theme, breakpoint);

    // Encabezado + meses + 7 días + leyenda; sin meses si falta altura.
    let heat_height = if body.height >= 22 { 11 } else { 9 };
    let (heat_area, rest) = take_top(body, heat_height.min(body.height));
    activity(frame, heat_area, app, theme);

    if rest.height < 5 {
        return;
    }
    if breakpoint.at_least(Breakpoint::Wide) {
        let gap = 5;
        let column = (rest.width.saturating_sub(gap * 2)) / 3;
        let areas = [0, 1, 2].map(|index| Rect {
            x: rest.x + (column + gap) * index,
            width: column,
            ..rest
        });
        weekly(frame, areas[0], app, theme);
        categories(frame, areas[1], app, theme);
        code_lab(frame, areas[2], app, theme);
    } else if breakpoint.at_least(Breakpoint::Compact) {
        let (left, right) = components::split_columns(rest, 50, 4);
        weekly(frame, left, app, theme);
        code_lab(frame, right, app, theme);
    } else {
        code_lab(frame, rest, app, theme);
    }
}

fn kpis(frame: &mut Frame, area: Rect, app: &App, theme: &Theme, breakpoint: Breakpoint) {
    let total: i64 = app.activity.iter().map(|day| day.study_seconds).sum();
    let lab = &app.code_lab.stats;
    let items: Vec<(String, &str, Color)> = vec![
        (format_duration(total), "estudiado", theme.green),
        (app.pomodoro_totals.1.to_string(), "pomodoros", theme.red),
        (
            format!("{}/{}", lab.exercises_solved, lab.exercises),
            "ejercicios",
            theme.aqua,
        ),
        (
            format!("{}/{}", lab.lessons_completed, lab.lessons),
            "lecciones",
            theme.purple,
        ),
        (
            format!("{} días", app.stats.streak_days),
            "racha",
            theme.primary,
        ),
        (
            format!("{} días", longest_streak(&app.activity)),
            "mejor racha",
            theme.muted,
        ),
    ];
    let per_row = if breakpoint.at_least(Breakpoint::Compact) {
        6
    } else {
        3
    };
    let column = (area.width / per_row as u16).max(1);
    for (index, (value, label, color)) in items.iter().enumerate() {
        let row = index / per_row;
        let col = index % per_row;
        let cell = Rect {
            x: area.x + column * col as u16,
            y: area.y + row as u16 * 2,
            width: column.saturating_sub(2),
            height: 2,
        };
        if cell.bottom() > area.bottom() {
            break;
        }
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    fit(value, cell.width as usize),
                    Style::default().fg(*color).add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(fit(label, cell.width as usize), theme.faint())),
            ]),
            cell,
        );
    }
}

fn activity(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let today = app
        .activity
        .last()
        .map(|day| format_duration(day.study_seconds))
        .unwrap_or_default();
    let meta = format!("hoy {today}");
    let body = section(frame, area, theme, "Actividad", &meta, false);
    let (map, legend) = components::take_bottom(body, 1);
    let cell = if map.width >= 60 { 2 } else { 1 };
    heatmap(frame, map, theme, &app.activity, cell, true);
    frame.render_widget(
        Paragraph::new(Line::from(heat_legend(theme))).alignment(ratatui::layout::Alignment::Right),
        legend,
    );
}

fn weekly(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let weeks = if area.width >= 48 { 12 } else { 8 };
    let values = weekly_seconds(&app.activity, weeks);
    let this_week = values.last().copied().unwrap_or(0);
    let average = values.iter().sum::<i64>() / weeks as i64;
    let meta = format!(
        "{} esta semana · media {}",
        format_duration(this_week),
        format_duration(average)
    );
    let body = section(frame, area, theme, "Evolución semanal", &meta, false);
    let today = Local::now().date_naive();
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let labels: Vec<String> = (0..weeks)
        .rev()
        .map(|back| {
            let start = monday - Duration::weeks(back as i64);
            if back % 2 == 0 {
                format!("{}", start.day())
            } else {
                String::new()
            }
        })
        .collect();
    let minutes: Vec<i64> = values.iter().map(|seconds| seconds / 60).collect();
    let chart = Rect {
        height: body.height.min(7),
        ..body
    };
    let bar_width = ((chart.width / weeks as u16).saturating_sub(2)).clamp(1, 2);
    bar_chart(
        frame,
        chart,
        theme,
        &minutes,
        &labels,
        mix(theme.green, theme.bg, 0.7),
        Some(weeks - 1),
        bar_width,
    );
}

fn categories(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = section(frame, area, theme, "Por categoría", "documentos", false);
    let max = app
        .stats
        .categories
        .iter()
        .map(|(_, count)| *count)
        .max()
        .unwrap_or(1)
        .max(1);
    let width = body.width as usize;
    let name_width = 14.min(width / 3);
    let bar_width = width.saturating_sub(name_width + 6).max(4);
    let lines: Vec<Line> = app
        .stats
        .categories
        .iter()
        .take(body.height as usize)
        .map(|(category, count)| {
            let mut spans = vec![Span::styled(pad(category, name_width), theme.muted())];
            spans.push(Span::raw(" "));
            spans.extend(meter(
                *count as f64 / max as f64,
                bar_width,
                mix(theme.blue, theme.bg, 0.8),
                theme,
            ));
            spans.push(Span::styled(pad_left(&count.to_string(), 4), theme.text()));
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), body);
}

fn code_lab(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let stats = &app.code_lab.stats;
    let meta = format!("{} en el lab", format_duration(stats.seconds_spent));
    let body = section(frame, area, theme, "Code Lab", &meta, false);
    let width = body.width as usize;
    let label = 12;
    let bar = width.saturating_sub(label + 8).clamp(4, 30);
    let ratio = |done: i32, total: i32| {
        if total > 0 {
            done as f64 / total as f64
        } else {
            0.0
        }
    };
    let mut lines = Vec::new();
    for (name, done, total, color) in [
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
        (
            "intentos ok",
            stats.attempts_passed,
            stats.attempts,
            theme.green,
        ),
    ] {
        let mut spans = vec![Span::styled(pad(name, label), theme.muted())];
        spans.extend(progress(ratio(done, total), bar, color, theme));
        spans.push(Span::styled(format!(" {done}/{total}"), theme.text()));
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(vec![
        Span::styled(pad("conceptos", label), theme.muted()),
        Span::styled(
            format!("{} por repasar", stats.concepts_due),
            Style::default().fg(theme.purple),
        ),
    ]));
    lines.push(Line::from(""));
    let day = if app.code_lab.daily.day.is_empty() {
        String::new()
    } else {
        format!("  {}", app.code_lab.daily.day)
    };
    lines.push(Line::from(vec![
        Span::styled("OBJETIVOS DIARIOS", theme.section()),
        Span::styled(day, theme.faint()),
    ]));
    for goal in [&app.code_lab.daily.lessons, &app.code_lab.daily.exercises] {
        lines.push(goal_line(goal, label, bar, theme));
    }
    frame.render_widget(Paragraph::new(lines), body);
}

fn goal_line(goal: &DailyGoal, label: usize, bar: usize, theme: &Theme) -> Line<'static> {
    let done = goal.complete() && goal.target > 0;
    let mut spans = vec![Span::styled(pad(goal.label, label), theme.muted())];
    let ratio = if goal.target > 0 {
        goal.done as f64 / goal.target as f64
    } else {
        0.0
    };
    spans.extend(progress(
        ratio,
        bar,
        if done { theme.green } else { theme.primary },
        theme,
    ));
    spans.push(Span::styled(
        format!(" {}/{}", goal.done, goal.target),
        if done { theme.success() } else { theme.text() },
    ));
    if done {
        spans.push(Span::styled(format!(" {}", glyph::CHECK), theme.success()));
    }
    Line::from(spans)
}
