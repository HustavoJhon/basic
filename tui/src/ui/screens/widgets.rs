//! Piezas compartidas por varias pantallas que dependen de datos de la
//! aplicación (los componentes genéricos viven en `ui::components`).

use std::collections::HashMap;

use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::domain::{ActivityDay, LearningStatus, activity_level};
use crate::route::{LessonState, Module};
use crate::technology::TechnologyId;

use crate::ui::components::{self, Hint, fit, fit_spans, justify, take_top};
use crate::ui::logos;
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

pub const WEEKDAYS: [&str; 7] = [
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];
const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];
const MONTHS_SHORT: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// `domingo, 29 de noviembre`.
pub fn long_date() -> String {
    let today = Local::now().date_naive();
    format!(
        "{}, {} de {}",
        WEEKDAYS[today.weekday().num_days_from_monday() as usize],
        today.day(),
        MONTHS[today.month0() as usize]
    )
}

/// Saludo según la hora local.
pub fn greeting() -> &'static str {
    match Local::now().hour() {
        6..=11 => "Buenos días",
        12..=19 => "Buenas tardes",
        _ => "Buenas noches",
    }
}

/// Fecha relativa corta para metadatos: `hoy`, `ayer`, `hace 3 días`, `12 nov`.
pub fn relative_day(timestamp: i64) -> String {
    let Some(date) = chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|value| value.with_timezone(&Local).date_naive())
    else {
        return String::new();
    };
    let today = Local::now().date_naive();
    match (today - date).num_days() {
        ..=-2 => format!("en {} días", (date - today).num_days()),
        -1 => "mañana".to_string(),
        0 => "hoy".to_string(),
        1 => "ayer".to_string(),
        days @ 2..=6 => format!("hace {days} días"),
        _ => format!("{} {}", date.day(), MONTHS_SHORT[date.month0() as usize]),
    }
}

/// Cabecera de pantalla: título destacado y subtítulo apagado, con
/// metadatos opcionales a la derecha. Ocupa dos filas más una de aire.
pub fn page_header(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: &str,
    subtitle: Vec<Span<'static>>,
    right: Vec<Span<'static>>,
) -> Rect {
    let (header, rest) = take_top(area, 3);
    let width = header.width as usize;
    let title_line = justify(
        vec![Span::styled(title.to_string(), theme.title())],
        right,
        width,
    );
    frame.render_widget(
        Paragraph::new(vec![title_line, Line::from(fit_spans(subtitle, width))]),
        header,
    );
    rest
}

/// Campo de búsqueda de una fila. Con texto muestra cuántos resultados hay.
pub fn search_bar(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    query: &str,
    active: bool,
    placeholder: &str,
    results: usize,
) {
    let area = Rect {
        height: area.height.min(1),
        ..area
    };
    let background = if active {
        theme.elevated
    } else {
        theme.surface
    };
    components::fill(frame, area, Style::default().bg(background));
    if !active {
        mouse::press(area, KeyCode::Char('/'));
    }
    let mut spans = vec![Span::styled(
        " / ",
        Style::default()
            .fg(if active { theme.primary } else { theme.muted })
            .add_modifier(Modifier::BOLD),
    )];
    if query.is_empty() && !active {
        spans.push(Span::styled(placeholder.to_string(), theme.faint()));
    } else {
        spans.push(Span::styled(query.to_string(), theme.strong()));
        if active {
            spans.push(Span::styled("▏", theme.accent()));
        }
    }
    let right = match (query.is_empty(), results) {
        (true, _) => vec![Span::styled("pulsa / ", theme.faint())],
        (false, 1) => vec![Span::styled("1 resultado ", theme.muted())],
        (false, _) => vec![Span::styled(
            format!("{results} resultados "),
            theme.muted(),
        )],
    };
    frame.render_widget(
        Paragraph::new(justify(spans, right, area.width as usize))
            .style(Style::default().bg(background)),
        area,
    );
}

/// Fila de pestañas: la activa se eleva, el resto queda apagado.
pub fn tabs(frame: &mut Frame, area: Rect, labels: &[(&str, bool)], theme: &Theme) {
    let area = Rect {
        height: area.height.min(1),
        ..area
    };
    let current = labels.iter().position(|(_, active)| *active).unwrap_or(0);
    let mut x = area.x;
    let mut spans = Vec::new();
    for (index, (label, active)) in labels.iter().enumerate() {
        let tab = Rect {
            x,
            width: components::text_width(label) as u16 + 2,
            ..area
        };
        x = tab.right() + 1;
        mouse::steps(
            tab.intersection(area),
            KeyCode::Left,
            KeyCode::Right,
            index as isize - current as isize,
        );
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
    let line = justify(
        spans,
        vec![
            Span::styled("←→ ", theme.key()),
            Span::styled("cambiar", theme.faint()),
        ],
        area.width as usize,
    );
    frame.render_widget(Paragraph::new(line), area);
    mouse::hints(frame, area, &[Hint::new("←→", "cambiar")]);
}

/// Logotipo de una tecnología con texto al lado. Sin sitio para el dibujo
/// queda la marca de una línea. Devuelve el área que sobra debajo.
pub fn identity(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    id: TechnologyId,
    text: impl Fn(usize) -> Vec<Line<'static>>,
) -> Rect {
    let (logo_width, logo_height) = logos::measure(id, logos::Size::Full);
    let drawn = area.height >= 18 && area.width >= logos::FULL.0 + 26;
    if !drawn {
        let mut lines = text(area.width as usize);
        lines.truncate(area.height as usize);
        let (top, rest) = take_top(area, lines.len() as u16);
        frame.render_widget(Paragraph::new(lines), top);
        return rest;
    }
    let left = logo_width + 3;
    let lines = text((area.width - left) as usize);
    let (top, rest) = take_top(area, logo_height.max(lines.len() as u16));
    logos::draw(frame, top, theme, id, logos::Size::Full, theme.bg, false);
    let side = Rect {
        x: top.x + left,
        width: top.width - left,
        // El texto se centra a la altura del dibujo.
        y: top.y + (top.height - lines.len() as u16) / 2,
        height: lines.len() as u16,
    };
    frame.render_widget(Paragraph::new(lines), side);
    rest
}

/// Módulos con su avance, a todo el ancho. Lo que no cabe se resume.
pub fn module_lines(
    modules: &[&Module],
    width: usize,
    room: usize,
    color: Color,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let shown = if modules.len() > room {
        room.saturating_sub(1)
    } else {
        modules.len()
    };
    let bar = (width / 4).clamp(6, 18);
    let mut lines: Vec<Line> = modules[..shown]
        .iter()
        .map(|module| {
            let (done, total) = module.progress();
            let complete = done == total;
            let started = module
                .lessons
                .iter()
                .any(|lesson| !matches!(lesson.state, LessonState::Missing | LessonState::Pending));
            let badge = if complete {
                Span::styled(glyph::CHECK, theme.success())
            } else if started {
                Span::styled(glyph::HALF, theme.info())
            } else {
                Span::styled(glyph::RING, theme.faint())
            };
            let mut right = components::gauge(
                done as f64 / total.max(1) as f64,
                bar,
                if complete { theme.green } else { color },
                theme,
            );
            right.push(Span::styled(
                format!(" {:>5}", format!("{done}/{total}")),
                if complete {
                    theme.success()
                } else {
                    theme.muted()
                },
            ));
            justify(
                vec![
                    badge,
                    Span::raw(" "),
                    Span::styled(
                        module.spec.title,
                        if started { theme.text() } else { theme.muted() },
                    ),
                ],
                right,
                width,
            )
        })
        .collect();
    if shown < modules.len() && room > 0 {
        lines.push(Line::from(Span::styled(
            format!("  y {} módulos más", modules.len() - shown),
            theme.faint(),
        )));
    }
    lines
}

/// Color del estado de una lección: lo pendiente queda neutro, lo que está
/// en curso en azul, lo que pide práctica en aqua y lo completado en verde.
pub fn state_color(state: LessonState, theme: &Theme) -> Color {
    match state {
        LessonState::Missing => theme.faint,
        LessonState::Pending => theme.muted,
        LessonState::InProgress => theme.blue,
        LessonState::Practice => theme.aqua,
        LessonState::Completed => theme.green,
    }
}

pub fn state_badge(state: LessonState, theme: &Theme) -> Span<'static> {
    let symbol = match state {
        LessonState::Missing => glyph::SEP,
        LessonState::Pending => glyph::RING,
        LessonState::InProgress | LessonState::Practice => glyph::HALF,
        LessonState::Completed => glyph::CHECK,
    };
    Span::styled(symbol, Style::default().fg(state_color(state, theme)))
}

/// Glifo y color de un estado de aprendizaje.
pub fn learning_glyph(status: LearningStatus) -> &'static str {
    match status {
        LearningStatus::Pending => glyph::RING,
        LearningStatus::InProgress => glyph::HALF,
        LearningStatus::Learned => glyph::DOT,
        LearningStatus::NeedsReview => glyph::REVIEW,
    }
}

pub fn learning_badge(status: LearningStatus, theme: &Theme) -> Span<'static> {
    Span::styled(
        learning_glyph(status),
        Style::default().fg(theme.learning_status(status)),
    )
}

/// Racha más larga de días consecutivos con estudio.
pub fn longest_streak(activity: &[ActivityDay]) -> i64 {
    let mut best = 0;
    let mut current = 0;
    for day in activity {
        if day.study_seconds > 0 {
            current += 1;
            best = best.max(current);
        } else {
            current = 0;
        }
    }
    best
}

/// Segundos de estudio medios de cada día de la semana, desde el lunes. Solo
/// cuenta a partir del primer día con estudio.
pub fn weekday_average(activity: &[ActivityDay]) -> [i64; 7] {
    let mut sums = [(0i64, 0i64); 7];
    for day in activity.iter().skip_while(|day| day.study_seconds == 0) {
        if let Ok(date) = NaiveDate::parse_from_str(&day.day, "%Y-%m-%d") {
            let (seconds, days) = &mut sums[date.weekday().num_days_from_monday() as usize];
            *seconds += day.study_seconds;
            *days += 1;
        }
    }
    sums.map(|(seconds, days)| seconds / days.max(1))
}

/// Semanas de estudio por semana (lunes a domingo), de la más antigua a la
/// actual. Devuelve segundos por semana.
pub fn weekly_seconds(activity: &[ActivityDay], weeks: usize) -> Vec<i64> {
    let today = Local::now().date_naive();
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let by_day: HashMap<&str, i64> = activity
        .iter()
        .map(|day| (day.day.as_str(), day.study_seconds))
        .collect();
    (0..weeks)
        .rev()
        .map(|back| {
            let start = monday - Duration::weeks(back as i64);
            (0..7)
                .map(|offset| {
                    let key = (start + Duration::days(offset))
                        .format("%Y-%m-%d")
                        .to_string();
                    by_day.get(key.as_str()).copied().unwrap_or(0)
                })
                .sum()
        })
        .collect()
}

/// Heatmap de actividad estilo GitHub que se adapta al ancho: muestra
/// tantas semanas como quepan y siempre termina en la semana actual.
/// `cell` es el ancho de cada semana (1 o 2 columnas).
pub fn heatmap(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    activity: &[ActivityDay],
    cell: u16,
    months: bool,
) {
    if area.height < 7 || area.width < 6 {
        return;
    }
    let label_width = 3u16;
    let weeks = ((area.width - label_width) / cell).clamp(1, 53) as i64;
    let today = Local::now().date_naive();
    let current_monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let start = current_monday - Duration::weeks(weeks - 1);
    let by_day: HashMap<&str, i64> = activity
        .iter()
        .map(|day| (day.day.as_str(), day.study_seconds))
        .collect();

    let mut lines = Vec::new();
    if months && area.height >= 8 {
        let mut header = " ".repeat(label_width as usize);
        let mut last_month = None;
        let mut used = 0usize;
        for week in 0..weeks {
            let date: NaiveDate = start + Duration::weeks(week);
            let column = (week as usize) * cell as usize;
            if last_month != Some(date.month0()) && column >= used {
                let name = MONTHS_SHORT[date.month0() as usize];
                header.push_str(&" ".repeat(column - used));
                header.push_str(name);
                used = column + name.len() + 1;
                header.push(' ');
                last_month = Some(date.month0());
            }
        }
        lines.push(Line::from(Span::styled(
            fit(&header, area.width as usize),
            theme.faint(),
        )));
    }
    let labels = ["L", "", "X", "", "V", "", "D"];
    for (row, label) in labels.iter().enumerate() {
        let mut spans = vec![Span::styled(
            format!("{label:<width$}", width = label_width as usize),
            theme.faint(),
        )];
        for week in 0..weeks {
            let date = start + Duration::weeks(week) + Duration::days(row as i64);
            let symbol = if cell >= 2 { "■ " } else { "■" };
            if date > today {
                spans.push(Span::raw(" ".repeat(cell as usize)));
                continue;
            }
            let key = date.format("%Y-%m-%d").to_string();
            let level = activity_level(by_day.get(key.as_str()).copied().unwrap_or(0));
            let color = if date == today && level == 0 {
                theme.border
            } else {
                theme.heat(level)
            };
            spans.push(Span::styled(symbol, Style::default().fg(color)));
        }
        lines.push(Line::from(spans));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

/// Leyenda del heatmap: `menos ■■■■■ más`.
pub fn heat_legend(theme: &Theme) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled("menos ", theme.faint())];
    for level in 0..5 {
        spans.push(Span::styled("■", Style::default().fg(theme.heat(level))));
    }
    spans.push(Span::styled(" más", theme.faint()));
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: &str, seconds: i64) -> ActivityDay {
        ActivityDay {
            day: day.to_string(),
            study_seconds: seconds,
        }
    }

    #[test]
    fn longest_streak_counts_consecutive_days() {
        let activity = vec![
            day("2026-01-01", 10),
            day("2026-01-02", 10),
            day("2026-01-03", 0),
            day("2026-01-04", 10),
            day("2026-01-05", 10),
            day("2026-01-06", 10),
        ];
        assert_eq!(longest_streak(&activity), 3);
        assert_eq!(longest_streak(&[]), 0);
    }

    #[test]
    fn weekday_average_ignores_the_days_before_starting() {
        // 2026-01-05 fue lunes.
        let activity = vec![
            day("2026-01-05", 0),
            day("2026-01-12", 60),
            day("2026-01-13", 30),
            day("2026-01-19", 0),
        ];
        assert_eq!(weekday_average(&activity), [30, 30, 0, 0, 0, 0, 0]);
        assert_eq!(weekday_average(&[]), [0; 7]);
    }

    #[test]
    fn weekly_seconds_ends_with_the_current_week() {
        let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let weeks = weekly_seconds(&[day(&today, 120)], 4);
        assert_eq!(weeks.len(), 4);
        assert_eq!(weeks[3], 120);
    }
}
