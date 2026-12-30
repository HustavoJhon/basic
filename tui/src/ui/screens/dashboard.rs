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
use crate::domain::{ActivityDay, format_duration};

use super::widgets::{
    self, heatmap, learning_badge, longest_streak, page_header, relative_day, state_badge,
};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Hint, Row, STAT_HEIGHT, Stat, card, card_height, fit, list, pad, progress,
    sparkline, split_columns, stat_row, take_bottom, take_top,
};
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

/// Elementos de «continuar», en orden: siguiente lección de cada ruta
/// empezada, última práctica y documentos recientes. Cada uno lleva su destino y una etiqueta corta.
pub fn continue_targets(app: &App) -> Vec<(QuickTarget, &'static str)> {
    let mut targets: Vec<(QuickTarget, &'static str)> = app
        .lessons_to_continue(3)
        .into_iter()
        .map(|key| (QuickTarget::Study(key), "ruta"))
        .collect();
    for (item, _) in &app.code_lab_recent {
        match item.kind {
            ItemType::Lesson => targets.push((QuickTarget::Lesson(item.id), "code lab")),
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
    let due = app.stats.due + app.code_lab.stats.concepts_due as i64;
    let subtitle = if due > 0 {
        vec![
            Span::styled("Tienes ", theme.muted()),
            Span::styled(format!("{due} repasos"), theme.fg(theme.purple)),
            Span::styled(" esperando.", theme.muted()),
        ]
    } else {
        vec![Span::styled(
            "Todo al día. ¿Qué aprendemos hoy?",
            theme.muted(),
        )]
    };
    let right = if breakpoint.at_least(Breakpoint::Compact) {
        vec![Span::styled(widgets::long_date(), theme.muted())]
    } else {
        Vec::new()
    };
    let body = page_header(frame, area, theme, &title, subtitle, right);

    // Las métricas solo aparecen si dejan sitio a lo demás.
    let body = if body.height >= 20 {
        let (tiles, rest) = take_top(body, STAT_HEIGHT);
        let stats = summary(app, theme);
        let visible = if breakpoint == Breakpoint::Tiny { 2 } else { 4 };
        stat_row(frame, tiles, theme, &stats[..visible]);
        rest
    } else {
        body
    };

    if breakpoint.at_least(Breakpoint::Compact) {
        let (left, right) = split_columns(body, 56, 3);
        let after = draw_continue(frame, left, app, ui, theme, 8);
        let after = draw_today(frame, after, app, theme);
        draw_week(frame, after, app, theme);
        let after = draw_activity(frame, right, app, theme);
        // Los repasos absorben la altura libre; los accesos cierran la columna.
        let (reviews, shortcuts) = if after.height >= 10 {
            take_bottom(after, card_height(2))
        } else {
            (after, Rect { height: 0, ..after })
        };
        draw_reviews(frame, reviews, app, theme);
        draw_shortcuts(frame, shortcuts, theme);
    } else {
        let rows = if body.height > 26 { 6 } else { 4 };
        let after = draw_continue(frame, body, app, ui, theme, rows);
        let after = draw_today(frame, after, app, theme);
        let (reviews, activity) = if after.height >= 15 {
            take_top(after, after.height - card_height(7))
        } else {
            (after, Rect { height: 0, ..after })
        };
        draw_reviews(frame, reviews, app, theme);
        draw_activity(frame, activity, app, theme);
    }
}

/// Las cuatro cifras que resumen el día.
fn summary(app: &App, theme: &Theme) -> [Stat; 4] {
    let week: Vec<i64> = last_days(app, 7)
        .iter()
        .map(|day| day.study_seconds)
        .collect();
    let mut trend = sparkline(&week, theme.green, theme);
    trend.push(Span::styled("  7 días", theme.faint()));

    let every = app.config.pomodoro.long_break_every.max(1) as i64;
    let done = app.stats.pomodoros_today;
    let mut dots: Vec<Span<'static>> = (0..every)
        .map(|index| {
            if index < done {
                Span::styled(format!("{} ", glyph::DOT), theme.fg(theme.green))
            } else {
                Span::styled(format!("{} ", glyph::RING), theme.rule())
            }
        })
        .collect();
    dots.push(Span::styled("hoy", theme.faint()));

    let notes = app.stats.due;
    let concepts = app.code_lab.stats.concepts_due as i64;
    [
        Stat {
            label: "Estudio hoy",
            value: format_duration(app.stats.study_seconds_today),
            detail: trend,
            color: theme.green,
        },
        Stat {
            label: "Racha",
            value: days(app.stats.streak_days),
            detail: vec![Span::styled(
                format!("máximo {}", longest_streak(&app.activity)),
                theme.faint(),
            )],
            color: theme.warning,
        },
        Stat {
            label: "Pomodoros",
            value: done.to_string(),
            detail: dots,
            color: theme.fg,
        },
        Stat {
            label: "Por repasar",
            value: (notes + concepts).to_string(),
            detail: vec![Span::styled(
                format!("{notes} notas {} {concepts} conceptos", glyph::SEP),
                theme.faint(),
            )],
            color: theme.purple,
        },
    ]
}

fn days(count: i64) -> String {
    format!("{count} {}", if count == 1 { "día" } else { "días" })
}

/// Últimos `count` días de actividad, del más antiguo al actual.
fn last_days(app: &App, count: usize) -> &[ActivityDay] {
    &app.activity[app.activity.len().saturating_sub(count)..]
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
    let rows = (targets.len() as u16).clamp(1, max_rows);
    let (area, rest) = take_top(area, card_height(rows));
    let list_area = card(frame, area, theme, "Continuar", "Enter abre", true);
    if targets.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Todavía no hay actividad. Elige una tecnología en Aprender (2).",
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
                    theme.blue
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
                // El título importa más que la ruta: sin ancho, la ruta sobra.
                let mut right = Vec::new();
                if list_area.width >= 72 {
                    right.push(Span::styled(document.location(), theme.faint()));
                }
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
            QuickTarget::Study(key) => {
                let Some(lesson) = app.lesson(*key) else {
                    return Row::new(Vec::new());
                };
                Row::new(vec![
                    Span::styled(pad(kind, kind_width), theme.info()),
                    Span::styled(key.spec().title, theme.text()),
                ])
                .right(vec![
                    Span::styled(
                        format!("{} {}", key.technology, key.number()),
                        theme.faint(),
                    ),
                    Span::raw("  "),
                    state_badge(lesson.state, theme),
                ])
            }
            QuickTarget::Screen(_) | QuickTarget::Technology(_) => Row::new(Vec::new()),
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
    let (area, rest) = take_top(area, card_height(2));
    let body = card(frame, area, theme, "Objetivos de hoy", "", false);
    let label = 13;
    let bar = (body.width as usize).saturating_sub(label + 8).max(6);
    let lines: Vec<Line> = [&app.code_lab.daily.lessons, &app.code_lab.daily.exercises]
        .into_iter()
        .map(|goal| goal_line(goal, label, bar, theme))
        .collect();
    frame.render_widget(Paragraph::new(lines), body);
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
        theme.blue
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
    if area.height < 6 {
        return;
    }
    let days = last_days(app, 7);
    let total: i64 = days.iter().map(|day| day.study_seconds).sum();
    let meta = format!("{} en total", format_duration(total));
    let body = card(frame, area, theme, "Últimos 7 días", &meta, false);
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
    let bar_width = (body.width / 7).saturating_sub(3).clamp(2, 6);
    components::bar_chart(
        frame,
        body,
        theme,
        &values,
        &labels,
        theme.green,
        Some(values.len().saturating_sub(1)),
        bar_width,
    );
}

fn draw_activity(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    if area.height < 9 {
        return area;
    }
    let (area, rest) = take_top(area, card_height(7));
    let body = card(frame, area, theme, "Actividad", "", false);
    let cell = if body.width >= 30 { 2 } else { 1 };
    heatmap(frame, body, theme, &app.activity, cell, false);
    rest
}

fn draw_reviews(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    if area.height < 3 {
        return;
    }
    let documents = app.review_queue.len();
    let concepts = app.code_lab.concepts.len();
    let meta = if documents + concepts == 0 {
        "al día".to_string()
    } else {
        format!("{documents} notas · {concepts} conceptos")
    };
    let body = card(frame, area, theme, "Próximos repasos", &meta, false);
    let width = body.width as usize;
    // La última fila es la pista; las notas ceden la mitad a los conceptos.
    let capacity = (body.height as usize).saturating_sub(1);
    let note_rows = capacity.saturating_sub(concepts.min(capacity / 2));
    let mut lines = Vec::new();
    for document in app.review_queue.iter().take(note_rows) {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", glyph::REVIEW),
                Style::default().fg(theme.purple),
            ),
            Span::styled(fit(&document.title, width.saturating_sub(4)), theme.text()),
        ]));
    }
    let remaining = capacity.saturating_sub(lines.len());
    for concept in app.code_lab.concepts.iter().take(remaining) {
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
            Span::styled("Espacio r", theme.key()),
            Span::styled(" para empezar a repasar", theme.faint()),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), body);
}

fn draw_shortcuts(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.height < 3 {
        return;
    }
    let body = card(frame, area, theme, "Accesos", "", false);
    let hints = [
        Hint::new("/", "buscar"),
        Hint::new("n", "nueva nota"),
        Hint::new("p", "pomodoro"),
        Hint::new("2", "aprender"),
        Hint::new("3", "code lab"),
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
    frame.render_widget(Paragraph::new(lines), body);
    mouse::hints(frame, body, &hints);
}
