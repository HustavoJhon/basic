//! Pomodoro: el reloj es el protagonista, rodeado solo de lo útil: fase,
//! progreso, ciclo, qué se está estudiando y el historial reciente.

use chrono::{Local, TimeZone};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, PomodoroPhase, format_clock};
use crate::domain::format_duration;

use super::widgets::page_header;
use crate::ui::UiState;
use crate::ui::components::{
    Breakpoint, Hint, card, card_height, fit, hints_line, pad, pill, split_columns, take_top,
};
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

/// Dígitos de 3×5 píxeles; cada píxel se dibuja con dos columnas.
const DIGITS: [[&str; 5]; 10] = [
    ["###", "#.#", "#.#", "#.#", "###"],
    ["..#", "..#", "..#", "..#", "..#"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", "###", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", "..#", "..#", "..#"],
    ["###", "#.#", "###", "#.#", "###"],
    ["###", "#.#", "###", "..#", "###"],
];
const COLON: [&str; 5] = [".", "#", ".", "#", "."];

fn big_clock(clock: &str, color: Color) -> Vec<Line<'static>> {
    (0..5)
        .map(|row| {
            let mut spans = Vec::new();
            for character in clock.chars() {
                let pattern = match character {
                    ':' => COLON[row],
                    digit => DIGITS[digit.to_digit(10).unwrap_or(0) as usize][row],
                };
                let text: String = pattern
                    .chars()
                    .map(|pixel| if pixel == '#' { "██" } else { "  " })
                    .collect();
                spans.push(Span::styled(text, Style::default().fg(color)));
                spans.push(Span::raw("  "));
            }
            spans.pop();
            Line::from(spans)
        })
        .collect()
}

fn phase_color(phase: PomodoroPhase, theme: &Theme) -> Color {
    match phase {
        PomodoroPhase::Focus => theme.blue,
        PomodoroPhase::ShortBreak => theme.green,
        PomodoroPhase::LongBreak => theme.green,
    }
}

pub fn draw(frame: &mut Frame, area: Rect, app: &App, _ui: &UiState, theme: &Theme) {
    let pomodoro = &app.pomodoro;
    let color = phase_color(pomodoro.phase, theme);
    let subtitle = vec![Span::styled(
        match pomodoro.phase {
            PomodoroPhase::Focus => "Una tarea, sin interrupciones.",
            PomodoroPhase::ShortBreak => "Levántate, estira, bebe agua.",
            PomodoroPhase::LongBreak => "Descanso largo: aléjate de la pantalla.",
        },
        theme.muted(),
    )];
    let right = vec![
        Span::styled(
            format!("{} hoy", app.stats.pomodoros_today),
            Style::default().fg(theme.green),
        ),
        Span::styled(
            format!(
                "  {}  {} esta semana  {}  {} en total",
                glyph::SEP,
                app.pomodoro_totals.0,
                glyph::SEP,
                app.pomodoro_totals.1
            ),
            theme.muted(),
        ),
    ];
    let right = if Breakpoint::of(area.width).at_least(Breakpoint::Compact) {
        right
    } else {
        Vec::new()
    };
    let body = page_header(frame, area, theme, "Pomodoro", subtitle, right);

    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let (timer_area, side) = if wide {
        let (left, right) = split_columns(body, 58, 3);
        (left, Some(right))
    } else {
        (body, None)
    };
    timer(frame, timer_area, app, color, theme);
    if let Some(side) = side {
        context(frame, side, app, theme);
    }
}

fn timer(frame: &mut Frame, area: Rect, app: &App, color: Color, theme: &Theme) {
    let pomodoro = &app.pomodoro;
    let meta = if pomodoro.running { "en marcha" } else { "" };
    let area = card(frame, area, theme, "Temporizador", meta, pomodoro.running);
    let width = area.width as usize;
    let running = pomodoro.running;
    let active = pomodoro.session_id.is_some();
    let clock_color = if running { color } else { theme.fg };
    let elapsed = (pomodoro.planned_seconds - pomodoro.remaining_seconds).max(0);
    let ratio = if pomodoro.planned_seconds > 0 {
        elapsed as f64 / pomodoro.planned_seconds as f64
    } else {
        0.0
    };

    let mut lines = vec![Line::from(pill(
        &pomodoro.phase.label().to_uppercase(),
        theme.bg,
        color,
    ))];
    lines.push(Line::from(""));
    let clock = format_clock(pomodoro.remaining_seconds);
    if width >= 36 && area.height >= 16 {
        lines.extend(big_clock(&clock, clock_color));
    } else {
        lines.push(Line::from(Span::styled(
            clock,
            Style::default()
                .fg(clock_color)
                .add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(""));

    // Progreso: un segmento por minuto planificado (máximo 30).
    let segments = ((pomodoro.planned_seconds / 60).clamp(1, 30) as usize).min(width / 2);
    let filled = (ratio * segments as f64).floor() as usize;
    let mut bar = Vec::new();
    for index in 0..segments {
        let style = if index < filled {
            Style::default().fg(color)
        } else if index == filled && running {
            Style::default().fg(theme.muted)
        } else {
            Style::default().fg(theme.border)
        };
        bar.push(Span::styled("▮ ", style));
    }
    lines.push(Line::from(bar));
    lines.push(Line::from(Span::styled(
        format!(
            "{} de {}  {}  {:.0}%",
            format_duration(elapsed),
            format_duration(pomodoro.planned_seconds),
            glyph::SEP,
            ratio * 100.0
        ),
        theme.faint(),
    )));
    lines.push(Line::from(""));

    // Ciclo hasta el descanso largo.
    let every = app.config.pomodoro.long_break_every.max(1) as i64;
    let position = pomodoro.cycle % every;
    let mut cycle = Vec::new();
    for index in 0..every {
        let (symbol, style) = if index < position {
            (glyph::DOT, Style::default().fg(theme.green))
        } else if index == position && pomodoro.phase == PomodoroPhase::Focus {
            (
                if running { glyph::HALF } else { glyph::RING },
                Style::default().fg(if running { theme.blue } else { theme.muted }),
            )
        } else {
            (glyph::RING, Style::default().fg(theme.border))
        };
        cycle.push(Span::styled(format!("{symbol} "), style));
    }
    cycle.push(Span::styled(
        format!(" ciclo {} de {every}", position + 1),
        theme.muted(),
    ));
    lines.push(Line::from(cycle));
    lines.push(Line::from(""));

    let state = if running {
        Span::styled(
            format!("{} en marcha", glyph::DOT),
            Style::default().fg(color),
        )
    } else if active {
        Span::styled(format!("{} en pausa", glyph::PAUSE), theme.muted())
    } else {
        Span::styled("listo para empezar", theme.muted())
    };
    lines.push(Line::from(state));
    lines.push(Line::from(""));
    let mut hints = vec![Hint::new(
        "Espacio",
        if running { "pausar" } else { "iniciar" },
    )];
    if active || pomodoro.cycle > 0 {
        hints.push(Hint::new("s", "saltar"));
        hints.push(Hint::new("x", "reiniciar"));
    }
    hints.push(Hint::new("p", "desde cualquier pantalla"));
    lines.push(Line::from(hints_line(&hints, width, theme)));

    let height = (lines.len() as u16).min(area.height);
    let top = area.y + area.height.saturating_sub(height) / 3;
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center),
        Rect::new(area.x, top, area.width, height),
    );
    mouse::hints(frame, area, &hints);
}

fn context(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let pomodoro = &app.pomodoro;
    let (current, rest) = take_top(area, card_height(6));
    let body = card(frame, current, theme, "Actividad actual", "", false);
    let width = body.width as usize;
    let label = 12;
    let mut lines = Vec::new();
    match &pomodoro.label {
        Some(label_text) => {
            lines.push(Line::from(Span::styled(
                fit(label_text, width),
                theme.title(),
            )));
            if let Some(category) = &pomodoro.category {
                lines.push(Line::from(Span::styled(category.clone(), theme.faint())));
            }
        }
        None => {
            lines.push(Line::from(Span::styled(
                "Sin documento ni ejercicio asociado.",
                theme.muted(),
            )));
            lines.push(Line::from(Span::styled(
                fit(
                    "Abre una nota o un ejercicio y pulsa p para vincularlo.",
                    width,
                ),
                theme.faint(),
            )));
        }
    }
    lines.push(Line::from(""));
    let focus_minutes = if pomodoro.phase == PomodoroPhase::Focus {
        (pomodoro.planned_seconds - pomodoro.remaining_seconds).max(0)
    } else {
        0
    };
    lines.push(Line::from(vec![
        Span::styled(pad("concentrado", label), theme.muted()),
        Span::styled(format_duration(focus_minutes), theme.text()),
    ]));
    lines.push(Line::from(vec![
        Span::styled(pad("hoy", label), theme.muted()),
        Span::styled(
            format!(
                "{} pomodoros {} {}",
                app.stats.pomodoros_today,
                glyph::SEP,
                format_duration(app.stats.study_seconds_today)
            ),
            theme.text(),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(pad("duraciones", label), theme.muted()),
        Span::styled(
            format!(
                "{} / {} / {} min",
                app.config.pomodoro.focus_minutes,
                app.config.pomodoro.short_break_minutes,
                app.config.pomodoro.long_break_minutes
            ),
            theme.faint(),
        ),
    ]));
    frame.render_widget(Paragraph::new(lines), body);

    let history = card(frame, rest, theme, "Historial", "", false);
    let mut lines = Vec::new();
    if app.pomodoro_history.is_empty() {
        lines.push(Line::from(Span::styled(
            "Aún no hay sesiones registradas.",
            theme.faint(),
        )));
    }
    for entry in app.pomodoro_history.iter().take(history.height as usize) {
        let completed = entry.status == "completed";
        let (symbol, color) = if completed {
            (glyph::CHECK, theme.green)
        } else {
            (glyph::CROSS, theme.faint)
        };
        let when = Local
            .timestamp_opt(entry.started_at, 0)
            .single()
            .map(|time| time.format("%d/%m %H:%M").to_string())
            .unwrap_or_default();
        let subject = entry
            .document_title
            .clone()
            .or_else(|| entry.category.clone())
            .unwrap_or_else(|| "sin asociar".to_string());
        lines.push(Line::from(vec![
            Span::styled(format!("{symbol} "), Style::default().fg(color)),
            Span::styled(format!("{when}  "), theme.faint()),
            Span::styled(
                format!("{:>4}  ", format_duration(entry.actual_seconds)),
                if completed {
                    theme.text()
                } else {
                    theme.faint()
                },
            ),
            Span::styled(fit(&subject, width.saturating_sub(22)), theme.muted()),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), history);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_clock_has_five_rows_of_equal_width() {
        let lines = big_clock("25:00", Color::Reset);
        assert_eq!(lines.len(), 5);
        let widths: Vec<usize> = lines.iter().map(Line::width).collect();
        assert!(widths.iter().all(|width| *width == widths[0]));
    }
}
