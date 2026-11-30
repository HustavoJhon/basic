//! Inicio: qué estaba haciendo, qué toca hoy y accesos rápidos.
//!
//! Lo primero que se mira es «Continuar»: una lista corta y seleccionable
//! con la última lección, el último ejercicio y las notas recientes. A la
//! derecha, el contexto: actividad, repasos y accesos.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, QuickTarget};
use crate::code_lab::domain::{DailyGoal, ItemType};
use crate::domain::format_duration;

use super::widgets::{self, heatmap, learning_badge, longest_streak, page_header, relative_day};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Hint, Row, fit, list, pad, progress, section, split_columns, take_top,
};
use crate::ui::theme::{Theme, glyph};

/// Elementos de «continuar», en orden: lección, ejercicio y documentos
/// recientes. Cada uno lleva su destino y una etiqueta corta.
pub fn continue_targets(app: &App) -> Vec<(QuickTarget, &'static str)> {
    let mut targets = Vec::new();
    for (item, _) in &app.code_lab_recent {
        match item.kind {
            ItemType::Lesson => targets.push((QuickTarget::Lesson(item.id), "lección")),
            ItemType::Exercise => targets.push((QuickTarget::Exercise(item.id), "ejercicio")),
        }
    }
    for document in app.recent.iter().take(5) {
        targets.push((QuickTarget::Document(document.id), "nota"));
    }
    targets
}

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let breakpoint = Breakpoint::of(area.width);
    let name = std::env::var("USER").unwrap_or_default();
    let title = if name.is_empty() {
        widgets::greeting().to_string()
    } else {
        format!("{}, {name}", widgets::greeting())
    };
    let mut subtitle = Vec::new();
    if app.stats.streak_days > 0 {
        subtitle.push(Span::styled(
            format!("{} días de racha", app.stats.streak_days),
            Style::default().fg(theme.green),
        ));
        subtitle.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
    }
    subtitle.push(Span::styled(
        format!(
            "{} estudiados hoy",
            format_duration(app.stats.study_seconds_today)
        ),
        theme.muted(),
    ));
    let due = app.stats.due + app.code_lab.stats.concepts_due as i64;
    if due > 0 {
        subtitle.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        subtitle.push(Span::styled(
            format!("{due} repasos pendientes"),
            Style::default().fg(theme.purple),
        ));
    }
    let right = if breakpoint.at_least(Breakpoint::Compact) {
        vec![Span::styled(widgets::long_date(), theme.muted())]
    } else {
        Vec::new()
    };
    let body = page_header(frame, area, theme, &title, subtitle, right);

    if breakpoint.at_least(Breakpoint::Compact) {
        let gap = if breakpoint.at_least(Breakpoint::Wide) {
            6
        } else {
            4
        };
        let (left, right) = split_columns(body, 56, gap);
        let after = draw_continue(frame, left, app, ui, theme, 8);
        let after = draw_today(frame, after, app, theme);
        draw_week(frame, after, app, theme);
        let after = draw_activity(frame, right, app, theme);
        let after = draw_reviews(frame, after, app, theme);
        draw_shortcuts(frame, after, theme);
    } else {
        let rows = if body.height > 26 { 6 } else { 4 };
        let after = draw_continue(frame, body, app, ui, theme, rows);
        let after = draw_today(frame, after, app, theme);
        let after = draw_reviews(frame, after, app, theme);
        if after.height >= 9 {
            draw_activity(frame, after, app, theme);
        }
    }
}

fn draw_continue(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    ui: &UiState,
    theme: &Theme,
    max_rows: u16,
) -> Rect {
    let targets = continue_targets(app);
    let body = section(frame, area, theme, "Continuar", "Enter abre", true);
    let rows_height = (targets.len() as u16).clamp(1, max_rows).min(body.height);
    let (list_area, rest) = take_top(body, rows_height + 1);
    if targets.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Todavía no hay actividad. Abre una nota con / o empieza en Code Lab (5).",
                theme.muted(),
            )),
            list_area,
        );
        return rest;
    }
    let kind_width = 10;
    let rows = targets
        .iter()
        .map(|(target, kind)| match target {
            QuickTarget::Lesson(id) | QuickTarget::Exercise(id) => {
                let (item, opened) = app
                    .code_lab_recent
                    .iter()
                    .find(|(item, _)| item.id == *id && kind_matches(item.kind, target))
                    .expect("elemento reciente");
                let color = if matches!(target, QuickTarget::Lesson(_)) {
                    theme.purple
                } else {
                    theme.aqua
                };
                Row::new(vec![
                    Span::styled(pad(kind, kind_width), Style::default().fg(color)),
                    Span::styled(item.title.clone(), theme.text()),
                ])
                .right(vec![
                    Span::styled(item.status.clone(), theme.muted()),
                    Span::styled(format!("  {}", relative_day(*opened)), theme.faint()),
                ])
            }
            QuickTarget::Document(id) => {
                let document = app
                    .recent
                    .iter()
                    .find(|document| document.id == *id)
                    .expect("documento reciente");
                let mut right = vec![Span::styled(document.location(), theme.faint())];
                if let Some(opened) = document.last_opened_at {
                    right.push(Span::styled(
                        format!("  {}", relative_day(opened)),
                        theme.faint(),
                    ));
                }
                right.push(Span::raw("  "));
                right.push(learning_badge(document.status, theme));
                Row::new(vec![
                    Span::styled(pad(kind, kind_width), theme.faint()),
                    Span::styled(document.title.clone(), theme.text()),
                ])
                .right(right)
            }
            QuickTarget::Screen(_) => Row::new(Vec::new()),
        })
        .collect::<Vec<_>>();
    list(
        frame,
        list_area,
        theme,
        rows,
        Some(ui.dashboard_index.min(targets.len() - 1)),
        true,
    );
    rest
}

fn kind_matches(kind: ItemType, target: &QuickTarget) -> bool {
    matches!(
        (kind, target),
        (ItemType::Lesson, QuickTarget::Lesson(_)) | (ItemType::Exercise, QuickTarget::Exercise(_))
    )
}

fn draw_today(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    if area.height < 3 {
        return Rect { height: 0, ..area };
    }
    let body = section(frame, area, theme, "Hoy", "", false);
    let label = 13;
    let bar = (body.width as usize)
        .saturating_sub(label + 12)
        .clamp(6, 24);
    let every = app.config.pomodoro.long_break_every.max(1) as i64;
    let done = app.stats.pomodoros_today;
    let mut dots = Vec::new();
    for index in 0..every.max(done) {
        let filled = index < done;
        dots.push(Span::styled(
            if filled { glyph::DOT } else { glyph::RING },
            Style::default().fg(if filled { theme.red } else { theme.border }),
        ));
        dots.push(Span::raw(" "));
    }
    dots.push(Span::styled(format!(" {done}"), theme.muted()));
    let mut lines = vec![
        Line::from(vec![
            Span::styled(pad("estudio", label), theme.muted()),
            Span::styled(
                format_duration(app.stats.study_seconds_today),
                theme.strong(),
            ),
        ]),
        Line::from(
            std::iter::once(Span::styled(pad("pomodoros", label), theme.muted()))
                .chain(dots)
                .collect::<Vec<_>>(),
        ),
    ];
    for goal in [&app.code_lab.daily.lessons, &app.code_lab.daily.exercises] {
        lines.push(goal_line(goal, label, bar, theme));
    }
    let height = (lines.len() as u16).min(body.height);
    let (used, rest) = take_top(body, height + 1);
    frame.render_widget(Paragraph::new(lines), used);
    rest
}

fn goal_line(goal: &DailyGoal, label: usize, bar: usize, theme: &Theme) -> Line<'static> {
    let ratio = if goal.target > 0 {
        goal.done as f64 / goal.target as f64
    } else {
        0.0
    };
    let color = if goal.complete() && goal.target > 0 {
        theme.green
    } else {
        theme.primary
    };
    let mut spans = vec![Span::styled(pad(goal.label, label), theme.muted())];
    spans.extend(progress(ratio, bar, color, theme));
    spans.push(Span::styled(
        format!("  {}/{}", goal.done, goal.target),
        if goal.complete() && goal.target > 0 {
            theme.success()
        } else {
            theme.text()
        },
    ));
    if goal.complete() && goal.target > 0 {
        spans.push(Span::styled(format!(" {}", glyph::CHECK), theme.success()));
    }
    Line::from(spans)
}

/// Minutos de estudio de los últimos siete días.
fn draw_week(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    if area.height < 7 {
        return;
    }
    let days: Vec<_> = app.activity.iter().rev().take(7).rev().collect();
    let total: i64 = days.iter().map(|day| day.study_seconds).sum();
    let meta = format!("{} en total", format_duration(total));
    let body = section(frame, area, theme, "Últimos 7 días", &meta, false);
    let values: Vec<i64> = days.iter().map(|day| day.study_seconds / 60).collect();
    let labels: Vec<String> = days
        .iter()
        .map(|day| {
            chrono::NaiveDate::parse_from_str(&day.day, "%Y-%m-%d")
                .map(|date| {
                    ["L", "M", "X", "J", "V", "S", "D"]
                        [chrono::Datelike::weekday(&date).num_days_from_monday() as usize]
                        .to_string()
                })
                .unwrap_or_default()
        })
        .collect();
    let height = body.height.min(6);
    let width = body.width.min(42);
    components::bar_chart(
        frame,
        Rect {
            height,
            width,
            ..body
        },
        theme,
        &values,
        &labels,
        crate::ui::theme::mix(theme.green, theme.bg, 0.7),
        Some(values.len().saturating_sub(1)),
        2,
    );
}

fn draw_activity(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    if area.height < 9 {
        return area;
    }
    let best = longest_streak(&app.activity);
    let meta = format!("racha {} · máx {best}", app.stats.streak_days);
    let body = section(frame, area, theme, "Actividad", &meta, false);
    let (map, rest) = take_top(body, 8);
    let cell = if map.width >= 30 { 2 } else { 1 };
    heatmap(
        frame,
        Rect { height: 7, ..map },
        theme,
        &app.activity,
        cell,
        false,
    );
    rest
}

fn draw_reviews(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    if area.height < 3 {
        return Rect { height: 0, ..area };
    }
    let documents = app.review_queue.len();
    let concepts = app.code_lab.concepts.len();
    let meta = if documents + concepts == 0 {
        "al día".to_string()
    } else {
        format!("{documents} notas · {concepts} conceptos")
    };
    let body = section(frame, area, theme, "Próximos repasos", &meta, false);
    let width = body.width as usize;
    let mut lines = Vec::new();
    for document in app.review_queue.iter().take(2) {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", glyph::REVIEW),
                Style::default().fg(theme.purple),
            ),
            Span::styled(fit(&document.title, width.saturating_sub(4)), theme.text()),
        ]));
    }
    let remaining = 4usize.saturating_sub(lines.len());
    for concept in app.code_lab.concepts.iter().take(remaining.min(3)) {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", glyph::LOCK),
                Style::default().fg(theme.purple),
            ),
            Span::styled(
                fit(&concept.concept, width.saturating_sub(14)),
                theme.text(),
            ),
            Span::styled(format!("  {}", concept.language), theme.faint()),
        ]));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "Nada pendiente. Buen trabajo.",
            theme.muted(),
        )));
    } else {
        lines.push(Line::from(vec![
            Span::styled("4", theme.key()),
            Span::styled(" para empezar a repasar", theme.faint()),
        ]));
    }
    let height = (lines.len() as u16).min(body.height);
    let (used, rest) = take_top(body, height + 1);
    frame.render_widget(Paragraph::new(lines), used);
    rest
}

fn draw_shortcuts(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.height < 3 {
        return;
    }
    let body = section(frame, area, theme, "Accesos", "", false);
    let hints = [
        Hint::new("/", "buscar"),
        Hint::new("n", "nueva nota"),
        Hint::new("p", "pomodoro"),
        Hint::new("3", "aprender"),
        Hint::new("5", "code lab"),
        Hint::new("Espacio", "más"),
    ];
    let column = (body.width / 3).max(1) as usize;
    let lines = hints
        .chunks(3)
        .map(|chunk| {
            Line::from(
                chunk
                    .iter()
                    .flat_map(|hint| {
                        let mut spans = hint.spans(theme);
                        spans.push(Span::raw(" ".repeat(column.saturating_sub(hint.width()))));
                        spans
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), components::inset(body, 0, 0));
}
