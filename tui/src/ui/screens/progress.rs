//! Progreso, en tres pestañas: los mapas de carrera ([`super::career`]), qué
//! se domina de cada tecnología y la actividad: heatmap anual, evolución
//! semanal, categorías y Code Lab.

use chrono::{Datelike, Duration, Local};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::app::study::TechnologyProgress;
use crate::code_lab::domain::DailyGoal;
use crate::domain::format_duration;

use super::widgets::{
    WEEKDAYS, heat_legend, heatmap, identity, longest_streak, module_lines, page_header,
    relative_day, tabs, weekday_average, weekly_seconds,
};
use crate::ui::components::{
    self, Breakpoint, Row, STAT_HEIGHT, Stat, bar_chart, card, card_height, empty_state, gauge,
    list, pad, pad_left, stat_row, take_top,
};
use crate::ui::logos;
use crate::ui::theme::{Theme, glyph};
use crate::ui::{ProgressView, UiState};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let breakpoint = Breakpoint::of(area.width);
    let active_days = app
        .activity
        .iter()
        .filter(|day| day.study_seconds > 0)
        .count();
    let subtitle = vec![Span::styled(
        match ui.progress_view {
            ProgressView::Map => "Qué aprender, y en qué orden, para cada profesión".to_string(),
            ProgressView::Technologies => "Cuánto dominas de cada tecnología".to_string(),
            ProgressView::Activity => {
                format!("Último año {} {active_days} días con estudio", glyph::SEP)
            }
        },
        theme.muted(),
    )];
    let body = page_header(frame, area, theme, "Progreso", subtitle, Vec::new());
    let (tab_area, body) = take_top(body, 2);
    frame.render_widget(
        Paragraph::new(tabs(
            &ProgressView::ALL.map(|view| (view.label(), view == ui.progress_view)),
            tab_area.width as usize,
            theme,
        )),
        Rect {
            height: 1,
            ..tab_area
        },
    );

    if ui.progress_view == ProgressView::Map {
        super::career::draw(frame, body, app, theme);
        return;
    }

    let activity_view = ui.progress_view == ProgressView::Activity;
    let (kpi_area, body) = take_top(
        body,
        // Sin sitio para dos filas y el mapa de actividad, gana el mapa.
        if breakpoint.at_least(Breakpoint::Compact)
            || !activity_view
            || body.height < STAT_HEIGHT * 2 + card_height(8)
        {
            STAT_HEIGHT
        } else {
            STAT_HEIGHT * 2
        },
    );
    kpis(frame, kpi_area, app, theme, breakpoint);
    if !activity_view {
        technologies(frame, body, app, ui, theme);
        return;
    }

    // Marco + meses + 7 días + leyenda; sin meses si falta altura.
    let heat_height = card_height(if body.height >= 20 { 9 } else { 8 });
    let (heat_area, rest) = take_top(body, heat_height.min(body.height));
    // El año completo ocupa 109 columnas; lo que sobra enseña el ritmo.
    if heat_area.width >= 109 + 3 + 28 {
        let (left, _) = components::take_left(heat_area, 109);
        let (_, right) = components::take_left(heat_area, 109 + 3);
        activity(frame, left, app, theme);
        rhythm(frame, right, app, theme);
    } else {
        activity(frame, heat_area, app, theme);
    }

    if rest.height < 5 {
        return;
    }
    if breakpoint.at_least(Breakpoint::Wide) {
        let gap = 3;
        let column = (rest.width.saturating_sub(gap * 2)) / 3;
        let areas = [0, 1, 2].map(|index| Rect {
            x: rest.x + (column + gap) * index,
            // La última columna absorbe el resto de la división.
            width: if index == 2 {
                rest.width - (column + gap) * 2
            } else {
                column
            },
            ..rest
        });
        weekly(frame, areas[0], app, theme);
        categories(frame, areas[1], app, theme);
        code_lab(frame, areas[2], app, theme);
    } else if breakpoint.at_least(Breakpoint::Compact) {
        let (left, right) = components::split_columns(rest, 50, 3);
        weekly(frame, left, app, theme);
        code_lab(frame, right, app, theme);
    } else {
        code_lab(frame, rest, app, theme);
    }
}

fn technologies(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let items = app.technology_progress();
    if items.is_empty() {
        empty_state(
            frame,
            area,
            theme,
            "Todavía no hay contenido que seguir",
            "Elige una tecnología en Aprender (2).",
        );
        return;
    }
    let index = ui.progress_index.min(items.len() - 1);
    let (left, right) = if area.width >= 96 {
        let (left, right) = components::split_columns(area, 60, 3);
        (left, Some(right))
    } else {
        (area, None)
    };
    let done: usize = items.iter().map(|item| item.lessons.0).sum();
    let total: usize = items.iter().map(|item| item.lessons.1).sum();
    let meta = format!("{done}/{total} lecciones");
    let body = card(frame, left, theme, "Por tecnología", &meta, true);
    let wide = body.width >= 80;
    let bar = if wide {
        (body.width as usize).saturating_sub(68).clamp(8, 24)
    } else {
        8
    };
    let rows: Vec<Row> = items
        .iter()
        .map(|item| technology_row(item, wide, bar, theme))
        .collect();
    let body = if wide && body.height as usize > 4 {
        let (head, body) = take_top(body, 1);
        // La lista reserva una columna más cuando se desplaza.
        let scroll = usize::from(rows.len() > body.height as usize);
        let columns = format!(
            "{}{}{}{}{} ",
            pad("avance", bar + 6),
            pad("lecciones", 10),
            pad("ejercicios", 11),
            pad("dominio", 12),
            pad_left("tiempo", 7),
        );
        frame.render_widget(
            Paragraph::new(components::justify(
                vec![Span::styled("  tecnología", theme.faint())],
                vec![Span::styled(columns, theme.faint())],
                head.width as usize - scroll,
            )),
            head,
        );
        body
    } else {
        body
    };
    list(frame, body, theme, rows, Some(index), true);
    if let Some(right) = right {
        technology_detail(frame, right, app, &items[index], theme);
    }
}

fn technology_row(item: &TechnologyProgress, wide: bool, bar: usize, theme: &Theme) -> Row {
    let (done, total) = item.lessons;
    let ratio = done as f64 / total.max(1) as f64;
    let complete = total > 0 && done == total;
    let studied = item.focus_seconds + item.lab_seconds;
    let touched = item.last_activity.is_some() || studied > 0 || done > 0;
    let mut right = gauge(
        ratio,
        bar,
        if complete {
            theme.green
        } else {
            logos::tint(item.id, theme)
        },
        theme,
    );
    let figure = if complete {
        theme.success()
    } else if done > 0 {
        theme.text()
    } else {
        theme.muted()
    };
    if wide {
        right.push(Span::styled(
            format!("{:>4}% ", (ratio * 100.0).floor()),
            figure,
        ));
    }
    let lessons = format!("{done:>2}/{total:<3}");
    right.push(Span::styled(
        if wide {
            pad(&lessons, 10)
        } else {
            format!(" {lessons}")
        },
        figure,
    ));
    let (solved, all) = item.exercises;
    right.push(Span::styled(
        pad(
            &if all == 0 {
                String::new()
            } else {
                format!("{}{solved}/{all}", glyph::POINTER)
            },
            if wide { 11 } else { 8 },
        ),
        if solved > 0 {
            theme.fg(theme.aqua)
        } else {
            theme.faint()
        },
    ));
    if wide {
        right.push(Span::styled(pad(item.mastery.label(), 12), theme.muted()));
        right.push(Span::styled(
            pad_left(
                &if studied > 0 {
                    format_duration(studied)
                } else {
                    "—".to_string()
                },
                7,
            ),
            theme.faint(),
        ));
    }
    right.push(Span::raw(" "));
    Row::new(vec![
        if touched {
            logos::mark(item.id, theme, false)
        } else {
            logos::mark_soft(item.id, theme)
        },
        Span::raw(" "),
        Span::styled(
            item.id.name(),
            if touched {
                theme.strong()
            } else {
                theme.text()
            },
        ),
    ])
    .right(right)
}

/// Módulos de la tecnología elegida, tiempo y repasos.
fn technology_detail(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    item: &TechnologyProgress,
    theme: &Theme,
) {
    let Some(route) = app.route(item.id) else {
        return;
    };
    let meta = format!("{}/{} módulos", item.modules.0, item.modules.1);
    let body = card(frame, area, theme, item.id.name(), &meta, false);
    let width = body.width as usize;
    let label = 13;
    let facts = vec![
        components::field(
            "dominio",
            vec![Span::styled(item.mastery.label(), theme.strong())],
            label,
            theme,
        ),
        components::field(
            "tiempo",
            vec![if item.focus_seconds + item.lab_seconds == 0 {
                Span::styled("todavía ninguno", theme.faint())
            } else {
                Span::styled(
                    format!(
                        "{} pomodoro · {} Code Lab",
                        format_duration(item.focus_seconds),
                        format_duration(item.lab_seconds)
                    ),
                    theme.text(),
                )
            }],
            label,
            theme,
        ),
        components::field(
            "actividad",
            vec![match item.last_activity {
                Some(at) => Span::styled(relative_day(at), theme.text()),
                None => Span::styled("todavía ninguna", theme.faint()),
            }],
            label,
            theme,
        ),
        components::field(
            "por repasar",
            vec![if item.reviews == 0 {
                Span::styled("nada", theme.faint())
            } else {
                Span::styled(
                    match item.reviews {
                        1 => "1 lección".to_string(),
                        count => format!("{count} lecciones"),
                    },
                    Style::default().fg(theme.purple),
                )
            }],
            label,
            theme,
        ),
    ];
    let mut rest = identity(frame, body, theme, item.id, |_| facts.clone());
    if rest.height >= 6 {
        rest = take_top(rest, 1).1;
    }
    let (done, total) = item.lessons;
    let ratio = done as f64 / total.max(1) as f64;
    let (head, rest) = take_top(rest, 1);
    frame.render_widget(
        Paragraph::new(components::justify(
            vec![Span::styled("SU RUTA", theme.section())],
            vec![Span::styled(
                format!("{done}/{total} lecciones · {}%", (ratio * 100.0).floor()),
                theme.faint(),
            )],
            width,
        )),
        head,
    );
    let modules: Vec<_> = route
        .modules
        .iter()
        .filter(|module| module.progress().1 > 0)
        .collect();
    frame.render_widget(
        Paragraph::new(module_lines(
            &modules,
            width,
            rest.height as usize,
            logos::tint(item.id, theme),
            theme,
        )),
        rest,
    );
}

fn kpis(frame: &mut Frame, area: Rect, app: &App, theme: &Theme, breakpoint: Breakpoint) {
    let total: i64 = app.activity.iter().map(|day| day.study_seconds).sum();
    let lab = &app.code_lab.stats;
    let (done, available) = app.routes.iter().fold((0, 0), |sum, route| {
        let (done, available) = route.progress();
        (sum.0 + done, sum.1 + available)
    });
    let average = total / app.activity.len().max(1) as i64;
    let percent = |done: i32, total: i32| {
        if total > 0 {
            format!("{}% hecho", done * 100 / total)
        } else {
            "sin datos".to_string()
        }
    };
    let stat = |label, value, detail: String, color| Stat {
        label,
        value,
        detail: vec![Span::styled(detail, theme.faint())],
        color,
    };
    // Con sitio, la parte hecha se ve además de leerse.
    let part = |label, done: i32, total: i32, color| {
        let mut stat = stat(
            label,
            format!("{done}/{total}"),
            percent(done, total),
            color,
        );
        if breakpoint.at_least(Breakpoint::Wide) && total > 0 {
            stat.detail = gauge(done as f64 / total as f64, 10, color, theme);
            stat.detail.push(Span::styled(
                format!(" {}%", done * 100 / total),
                theme.faint(),
            ));
        }
        stat
    };
    let items = [
        stat(
            "Estudio",
            format_duration(total),
            format!("{} al día", format_duration(average)),
            theme.green,
        ),
        stat(
            "Pomodoros",
            app.pomodoro_totals.1.to_string(),
            format!("{} esta semana", app.pomodoro_totals.0),
            theme.fg,
        ),
        part(
            "Ejercicios",
            lab.exercises_solved,
            lab.exercises,
            theme.aqua,
        ),
        part("Lecciones", done as i32, available as i32, theme.blue),
        stat(
            "Racha",
            format!("{} días", app.stats.streak_days),
            "seguidos".to_string(),
            theme.warning,
        ),
        stat(
            "Mejor racha",
            format!("{} días", longest_streak(&app.activity)),
            "último año".to_string(),
            theme.fg,
        ),
    ];
    if breakpoint.at_least(Breakpoint::Compact) {
        stat_row(frame, area, theme, &items);
    } else if area.height <= STAT_HEIGHT {
        stat_row(frame, area, theme, &items[..3]);
    } else {
        let (top, bottom) = take_top(area, STAT_HEIGHT);
        stat_row(frame, top, theme, &items[..3]);
        stat_row(frame, bottom, theme, &items[3..]);
    }
}

fn activity(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let today = app
        .activity
        .last()
        .map(|day| format_duration(day.study_seconds))
        .unwrap_or_default();
    let meta = format!("hoy {today}");
    let body = card(frame, area, theme, "Actividad", &meta, false);
    let (map, legend) = components::take_bottom(body, 1);
    let cell = if map.width >= 60 { 2 } else { 1 };
    heatmap(frame, map, theme, &app.activity, cell, true);
    frame.render_widget(
        Paragraph::new(Line::from(heat_legend(theme))).alignment(ratatui::layout::Alignment::Right),
        legend,
    );
}

/// Estudio medio de cada día de la semana, a la altura de su fila del mapa.
fn rhythm(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let averages = weekday_average(&app.activity);
    let best = (0..7)
        .max_by_key(|day| averages[*day])
        .filter(|day| averages[*day] > 0);
    let meta = best.map_or(String::new(), |day| format!("mejor día: {}", WEEKDAYS[day]));
    let body = card(frame, area, theme, "Tu semana", &meta, false);
    let max = averages.iter().copied().max().unwrap_or(0).max(1);
    let width = (body.width as usize).saturating_sub(11 + 8);
    let mut lines = vec![Line::from(Span::styled("media por día", theme.faint()))];
    if body.height < 9 {
        lines.clear();
    }
    for (day, seconds) in averages.iter().enumerate() {
        let top = best == Some(day);
        let mut spans = vec![Span::styled(
            pad(WEEKDAYS[day], 11),
            if top { theme.strong() } else { theme.muted() },
        )];
        spans.extend(gauge(
            // La barra llena es el mejor día.
            *seconds as f64 / max as f64,
            width,
            if top { theme.green } else { theme.heat(2) },
            theme,
        ));
        spans.push(Span::styled(
            pad_left(
                &if *seconds > 0 {
                    format_duration(*seconds)
                } else {
                    "—".to_string()
                },
                8,
            ),
            if top { theme.text() } else { theme.faint() },
        ));
        lines.push(Line::from(spans));
    }
    frame.render_widget(Paragraph::new(lines), body);
}

fn weekly(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let weeks = if area.width >= 48 { 12 } else { 8 };
    let values = weekly_seconds(&app.activity, weeks);
    let this_week = values.last().copied().unwrap_or(0);
    let average = values.iter().sum::<i64>() / weeks as i64;
    let meta = format!(
        "{} · media {}",
        format_duration(this_week),
        format_duration(average)
    );
    let body = card(frame, area, theme, "Evolución semanal", &meta, false);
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
        height: body.height.min(12),
        ..body
    };
    let bar_width = ((chart.width / weeks as u16).saturating_sub(1)).clamp(1, 4);
    bar_chart(
        frame,
        chart,
        theme,
        &minutes,
        &labels,
        theme.heat(3),
        Some(weeks - 1),
        bar_width,
    );
}

fn categories(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = card(frame, area, theme, "Por categoría", "documentos", false);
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
            spans.extend(gauge(
                *count as f64 / max as f64,
                bar_width,
                theme.blue,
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
    let body = card(frame, area, theme, "Code Lab", &meta, false);
    let width = body.width as usize;
    let label = 12;
    let bar = width.saturating_sub(label + 8).max(4);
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
            theme.blue,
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
        spans.extend(gauge(ratio(done, total), bar, color, theme));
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
    if body.height >= 9 {
        lines.push(Line::from(""));
    }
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
    spans.extend(gauge(
        ratio,
        bar,
        if done { theme.green } else { theme.blue },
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
