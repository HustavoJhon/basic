//! Inicio: qué estaba haciendo, qué toca hoy y accesos rápidos.
//!
//! Lo primero que se mira es la tarjeta principal, que cuenta lo elegido en
//! «Continuar»: una lista corta con la siguiente lección de cada ruta, la
//! última práctica y las notas recientes. A la derecha, el contexto: el mapa
//! de la profesión, actividad, repasos y accesos.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, QuickTarget, Screen};
use crate::code_lab::domain::{DailyGoal, ItemType};
use crate::domain::{ActivityDay, format_duration};
use crate::technology::TechnologyId;

use super::widgets::{
    self, heatmap, learning_badge, longest_streak, page_header, relative_day, state_badge,
};
use crate::ui::components::{
    self, Breakpoint, Hint, Row, STAT_HEIGHT, Stat, card, card_height, fit, gauge, inset, list,
    pad, pad_left, pill, sparkline, split_columns, stat_row, take_bottom, take_top, text_width,
    wrap,
};
use crate::ui::logos;
use crate::ui::mouse::{self, Click};
use crate::ui::theme::{Theme, glyph};
use crate::ui::{ProgressView, UiState};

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
        let tiles = stat_row(frame, tiles, theme, &stats[..visible]);
        let targets = [
            Click::Roadmap(ProgressView::Activity),
            Click::Roadmap(ProgressView::Activity),
            Click::Go(Screen::Pomodoro),
            Click::Go(Screen::Review),
        ];
        for (tile, target) in tiles.into_iter().zip(targets) {
            mouse::on(tile, target);
        }
        rest
    } else {
        body
    };

    if breakpoint.at_least(Breakpoint::Compact) {
        let (left, right) = split_columns(body, 56, 3);
        let (hero, left) = take_top(left, hero_height(left));
        draw_hero(frame, hero, app, ui, theme);
        let rows = if hero.height > 0 && left.height < 24 {
            5
        } else {
            8
        };
        let after = draw_continue(frame, left, app, ui, theme, rows);
        let after = draw_today(frame, after, app, theme);
        draw_week(frame, after, app, theme);

        let after = draw_career(frame, right, app, theme);
        let after = draw_activity(frame, after, app, theme);
        // Los accesos cierran la columna, justo debajo de los repasos.
        let (reviews, shortcuts) = if after.height >= 10 {
            let shortcuts = card_height(2);
            take_top(after, (after.height - shortcuts).min(REVIEWS))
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

/// Lo que ocupan los repasos como mucho: cinco notas, cuatro filas de
/// conceptos y la acción.
const REVIEWS: u16 = card_height(11);

/// Alto de la tarjeta principal, con su separación: entera, reducida o nada.
fn hero_height(area: Rect) -> u16 {
    match area.height {
        34.. if area.width >= 64 => logos::FULL.1 + 3,
        24.. => 7,
        _ => 0,
    }
}

/// Lo que cuenta la tarjeta principal del elemento elegido.
struct Hero {
    technology: Option<TechnologyId>,
    kicker: String,
    title: String,
    text: String,
}

fn hero_of(app: &App, target: &QuickTarget) -> Option<Hero> {
    Some(match target {
        QuickTarget::Study(key) => {
            let spec = key.spec();
            Hero {
                technology: Some(key.technology),
                kicker: format!("{} {} lección {}", key.technology, glyph::SEP, key.number()),
                title: spec.title.to_string(),
                text: spec.summary.to_string(),
            }
        }
        QuickTarget::Lesson(id) | QuickTarget::Exercise(id) => {
            let (item, _) = app
                .code_lab_recent
                .iter()
                .find(|(item, _)| item.id == *id && kind_matches(item.kind, target))?;
            let technology = technology_of(app, target);
            let kind = match item.kind {
                ItemType::Lesson => "cuestionario",
                ItemType::Exercise => "ejercicio",
            };
            Hero {
                technology,
                kicker: match technology {
                    Some(id) => format!("{id} {} {kind}", glyph::SEP),
                    None => kind.to_string(),
                },
                title: item.title.clone(),
                text: format!("Code Lab {} {}.", glyph::SEP, item.status),
            }
        }
        QuickTarget::Document(id) => {
            let document = app.recent.iter().find(|document| document.id == *id)?;
            Hero {
                technology: technology_of(app, target),
                kicker: format!(
                    "nota {} {} min {} {}",
                    glyph::SEP,
                    document.reading_minutes.max(1),
                    glyph::SEP,
                    document.location()
                ),
                title: document.title.clone(),
                text: document.excerpt.trim().to_string(),
            }
        }
        QuickTarget::Screen(_) | QuickTarget::Technology(_) => return None,
    })
}

fn technology_of(app: &App, target: &QuickTarget) -> Option<TechnologyId> {
    match target {
        QuickTarget::Study(key) => Some(key.technology),
        QuickTarget::Document(id) => app.library.technology_of(*id),
        QuickTarget::Lesson(id) => app
            .library
            .shelves
            .iter()
            .find(|shelf| shelf.lessons.iter().any(|lesson| lesson.id == *id))
            .map(|shelf| shelf.id),
        QuickTarget::Exercise(id) => app
            .library
            .shelves
            .iter()
            .find(|shelf| shelf.exercises.iter().any(|exercise| exercise.id == *id))
            .map(|shelf| shelf.id),
        QuickTarget::Screen(_) | QuickTarget::Technology(_) => None,
    }
}

/// Tarjeta principal: lo elegido en «Continuar», con el avance de su ruta.
fn draw_hero(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    if area.height < 5 {
        return;
    }
    let area = take_bottom(area, 1).0;
    components::fill(frame, area, theme.surface());
    let targets = continue_targets(app);
    let hero = targets
        .get(ui.dashboard_index.min(targets.len().saturating_sub(1)))
        .and_then(|(target, _)| hero_of(app, target));
    let Some(hero) = hero else {
        // Sin nada empezado, la tarjeta invita a elegir.
        mouse::on(area, Click::Go(Screen::Learn));
        let lines = vec![
            Line::from(Span::styled("EMPIEZA AQUÍ", theme.section_focused())),
            Line::from(Span::styled("Elige qué quieres aprender", theme.title())),
            Line::from(vec![
                pill("2", theme.bg, theme.primary),
                Span::styled(" ver las tecnologías", theme.muted()),
            ]),
        ];
        frame.render_widget(Paragraph::new(lines), inset(area, 3, 1));
        return;
    };
    let tint = hero
        .technology
        .map_or(theme.primary, |id| logos::tint(id, theme));
    for y in area.top()..area.bottom() {
        if let Some(cell) = frame.buffer_mut().cell_mut((area.x, y)) {
            cell.set_symbol(glyph::BAR).set_fg(tint);
        }
    }
    mouse::press(area, KeyCode::Enter);

    let mut inner = inset(area, 3, 1);
    if let Some(id) = hero
        .technology
        .filter(|_| inner.height >= logos::FULL.1 && inner.width >= 58)
    {
        let (width, height) = logos::measure(id, logos::Size::Full);
        // Todos los logotipos reservan lo mismo: el texto no salta al moverse.
        let art = Rect {
            x: inner.x + (logos::FULL.0 - width) / 2,
            y: inner.y + (inner.height - height) / 2,
            width,
            height,
        };
        logos::draw(
            frame,
            art,
            theme,
            id,
            logos::Size::Full,
            theme.surface,
            false,
        );
        inner = components::take_left(inner, logos::FULL.0 + 3).1;
    }
    let width = inner.width as usize;
    let route = hero.technology.and_then(|id| app.route(id));
    let extra = 3 + usize::from(route.is_some());
    let mut lines = vec![
        Line::from(Span::styled(
            fit(&hero.kicker.to_uppercase(), width),
            theme.fg(tint).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(fit(&hero.title, width), theme.title())),
    ];
    let room = (inner.height as usize).saturating_sub(extra + 1);
    let text = wrap(&hero.text, width);
    for (index, line) in text.iter().take(room).enumerate() {
        // Un texto cortado se nota.
        let line = if index + 1 == room && text.len() > room {
            fit(&format!("{line} {}", text[index + 1]), width)
        } else {
            line.clone()
        };
        lines.push(Line::from(Span::styled(line, theme.muted())));
    }
    lines.resize(
        (inner.height as usize).saturating_sub(extra - 2).max(2),
        Line::from(""),
    );
    if let Some(route) = route {
        let (done, total) = route.progress();
        let count = format!("  {done}/{total} de su ruta");
        let mut spans = gauge(
            route.ratio(),
            width.saturating_sub(text_width(&count)).min(32),
            tint,
            theme,
        );
        spans.push(Span::styled(count, theme.muted()));
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(vec![
        pill(&format!("{} Enter", glyph::PLAY), theme.bg, theme.primary),
        Span::styled(" continuar", theme.text()),
    ]));
    frame.render_widget(Paragraph::new(lines), inner);
}

/// El mapa de la profesión elegida, una línea por etapa.
fn draw_career(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    let map = app.career_map();
    let stages = map.career.stages.len() as u16;
    // Antes que el mapa van la actividad y los repasos.
    if area.height < card_height(stages + 1) + card_height(7) + 8 {
        return area;
    }
    let (area, rest) = take_top(area, card_height(stages + 1));
    mouse::on(area, Click::Roadmap(ProgressView::Map));
    let (done, total) = map.lessons();
    let meta = format!("{} {} {done}/{total}", map.career.name, glyph::SEP);
    let body = card(frame, area, theme, "Tu camino", &meta, false);
    let width = body.width as usize;
    let current = map.current();
    let here = current.map(|step| map.steps[step].stage);
    let name = (width * 2 / 5).clamp(12, 22);
    let mut lines: Vec<Line> = map
        .career
        .stages
        .iter()
        .enumerate()
        .map(|(stage, spec)| {
            let (done, total) = map.stage(stage);
            let complete = total > 0 && done == total;
            let (badge, style) = if complete {
                (glyph::DOT, theme.success())
            } else if here == Some(stage) {
                (glyph::DOT, theme.accent_bold())
            } else {
                (glyph::RING, theme.muted())
            };
            let mut spans = vec![
                Span::styled(format!("{badge} "), style),
                Span::styled(pad(spec.title, name), style),
                Span::raw(" "),
            ];
            spans.extend(gauge(
                map.stage_ratio(stage),
                width.saturating_sub(name + 3 + 11),
                theme.green,
                theme,
            ));
            spans.push(Span::styled(
                pad_left(
                    &if total == 0 {
                        "—".to_string()
                    } else {
                        format!("{done}/{total} pasos")
                    },
                    11,
                ),
                theme.faint(),
            ));
            Line::from(spans)
        })
        .collect();
    lines.push(match current {
        Some(step) => Line::from(vec![
            Span::styled(format!("{} ", glyph::POINTER), theme.accent()),
            Span::styled("ahora ", theme.faint()),
            Span::styled(
                fit(map.steps[step].spec.title, width.saturating_sub(9)),
                theme.strong(),
            ),
        ]),
        None => Line::from(Span::styled(fit(map.career.goal, width), theme.success())),
    });
    frame.render_widget(Paragraph::new(lines), body);
    rest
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
    let rows = targets
        .iter()
        .map(|(target, kind)| continue_row(app, target, kind, list_area.width, theme))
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

/// Tecnología, título y, a la derecha, qué es y cuándo se tocó.
fn continue_row(
    app: &App,
    target: &QuickTarget,
    kind: &'static str,
    width: u16,
    theme: &Theme,
) -> Row {
    let when = |at: i64| Span::styled(pad_left(&relative_day(at), 13), theme.faint());
    let (title, mut right, badge) = match target {
        QuickTarget::Lesson(id) | QuickTarget::Exercise(id) => {
            let Some((item, opened)) = app
                .code_lab_recent
                .iter()
                .find(|(item, _)| item.id == *id && kind_matches(item.kind, target))
            else {
                return Row::new(Vec::new());
            };
            let right = vec![Span::styled(kind, theme.fg(theme.aqua)), when(*opened)];
            (item.title.clone(), right, Span::raw(" "))
        }
        QuickTarget::Document(id) => {
            let Some(document) = app.recent.iter().find(|document| document.id == *id) else {
                return Row::new(Vec::new());
            };
            let mut right = vec![Span::styled(kind, theme.faint())];
            right.extend(document.last_opened_at.map(when));
            (
                document.title.clone(),
                right,
                learning_badge(document.status, theme),
            )
        }
        QuickTarget::Study(key) => {
            let Some(lesson) = app.lesson(*key) else {
                return Row::new(Vec::new());
            };
            let right = vec![
                Span::styled("lección", theme.info()),
                Span::styled(pad_left(&key.number(), 13), theme.faint()),
            ];
            (
                key.spec().title.to_string(),
                right,
                state_badge(lesson.state, theme),
            )
        }
        QuickTarget::Screen(_) | QuickTarget::Technology(_) => return Row::new(Vec::new()),
    };
    // El título importa más: sin ancho, sobra la fecha.
    if width < 60 {
        right.truncate(1);
    }
    right.extend([Span::raw(" "), badge]);
    let mark = match technology_of(app, target) {
        Some(id) if matches!(target, QuickTarget::Study(_)) => logos::mark(id, theme, false),
        Some(id) => logos::mark_soft(id, theme),
        None => Span::styled("  ·  ", theme.faint().bg(theme.elevated)),
    };
    Row::new(vec![
        mark,
        Span::raw(" "),
        Span::styled(title, theme.text()),
    ])
    .right(right)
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
    spans.extend(gauge(ratio, bar, color, theme));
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
    let slot = body.width / 7;
    // Con sitio, cada día dice también cuánto.
    let labels = if slot >= 9 {
        labels
            .iter()
            .zip(days)
            .map(|(label, day)| match day.study_seconds {
                0 => label.clone(),
                seconds => format!("{label} {}", format_duration(seconds)),
            })
            .collect()
    } else {
        labels
    };
    let body = Rect {
        height: body.height.min(9),
        ..body
    };
    let bar_width = slot.saturating_sub(3).clamp(2, 8);
    components::bar_chart(
        frame,
        body,
        theme,
        &values,
        &labels,
        theme.heat(3),
        Some(values.len().saturating_sub(1)),
        bar_width,
    );
}

fn draw_activity(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
    if area.height < 9 {
        return area;
    }
    let (area, rest) = take_top(area, card_height(7));
    mouse::on(area, Click::Roadmap(ProgressView::Activity));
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
    let concepts = app.code_lab.stats.concepts_due.max(0) as usize;
    let meta = if documents + concepts == 0 {
        "al día".to_string()
    } else {
        format!("{documents} notas · {concepts} conceptos")
    };
    mouse::on(area, Click::Go(Screen::Review));
    let body = card(frame, area, theme, "Próximos repasos", &meta, false);
    let width = body.width as usize;
    if documents + app.code_lab.concepts.len() == 0 {
        frame.render_widget(
            Paragraph::new(Span::styled("Nada pendiente. Buen trabajo.", theme.muted())),
            body,
        );
        return;
    }
    // La última fila es la acción; las notas ceden la mitad a los conceptos.
    let capacity = (body.height as usize).saturating_sub(1);
    let chips = concept_chips(app, width, capacity.div_ceil(2).min(4), theme);
    let notes = capacity.saturating_sub(chips.len()).min(5);
    let mut lines: Vec<Line> = app
        .review_queue
        .iter()
        .take(notes)
        .map(|document| {
            Line::from(vec![
                Span::styled(format!("{} ", glyph::REVIEW), theme.fg(theme.purple)),
                Span::styled(fit(&document.title, width.saturating_sub(4)), theme.text()),
            ])
        })
        .collect();
    lines.extend(chips);
    if lines.len() + 1 < capacity {
        lines.push(Line::from(""));
    }
    lines.push(Line::from(vec![
        pill("Espacio r", theme.bg, theme.purple),
        Span::styled(" empezar a repasar", theme.muted()),
    ]));
    frame.render_widget(Paragraph::new(lines), body);
}

/// Conceptos pendientes como etiquetas, en tantas filas como quepan.
fn concept_chips(app: &App, width: usize, rows: usize, theme: &Theme) -> Vec<Line<'static>> {
    let mut lines: Vec<Vec<Span>> = Vec::new();
    let mut used = width;
    for concept in &app.code_lab.concepts {
        let chip = format!(" {} ", fit(&concept.concept, 24));
        let needed = text_width(&chip) + 1;
        if used + needed > width {
            if lines.len() == rows {
                break;
            }
            lines.push(Vec::new());
            used = 0;
        }
        used += needed;
        if let Some(line) = lines.last_mut() {
            line.push(Span::styled(chip, theme.fg(theme.purple).bg(theme.surface)));
            line.push(Span::raw(" "));
        }
    }
    lines.into_iter().map(Line::from).collect()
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
