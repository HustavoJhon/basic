//! Mecanografía: lista de ejercicios, texto en curso y resultado.

use std::ops::Range;
use std::time::{Duration, Instant};

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::widgets::page_header;
use crate::app::typing::TypingResult;
use crate::app::{App, format_clock};
use crate::domain::format_duration;
use crate::route::LessonKey;
use crate::typing::catalog::DRILLS;
use crate::typing::keyboard::Stroke;
use crate::typing::{
    Category, KeyCount, Layout, Mark, PASS_ACCURACY, Score, Session, Task, WeakKey, Writing,
};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Hint, Row, STAT_HEIGHT, Stat, card, hints_line, inset, progress, sparkline,
    split_columns, stat_row, take_bottom, take_top, wrap,
};
use crate::ui::keymap::typing_next;
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

/// Ancho cómodo para seguir una línea con la vista.
const TEXT_WIDTH: u16 = 76;
/// Cuatro filas, la barra espaciadora, una de aire y el dedo.
const KEYBOARD_HEIGHT: u16 = 7;
const KEY_WIDTH: u16 = 4;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, _ui: &UiState, theme: &Theme) {
    match (&app.typing.session, &app.typing.result) {
        (Some(session), Some(result)) => summary(frame, area, app, session, result, theme),
        (Some(session), None) => practice(frame, area, app, session, theme),
        _ => menu(frame, area, app, theme),
    }
}

fn percent(ratio: f64) -> String {
    // Sin redondear hacia arriba: 94,6 % no llega al 95 %.
    format!("{} %", (ratio * 100.0 + 1e-9).floor() as i64)
}

fn wpm(value: f64) -> String {
    format!("{value:.0} ppm")
}

fn accuracy_color(accuracy: f64, theme: &Theme) -> Color {
    if accuracy >= PASS_ACCURACY {
        theme.green
    } else if accuracy >= 0.85 {
        theme.warning
    } else {
        theme.red
    }
}

// ── Lista ───────────────────────────────────────────────────────────────

fn menu(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let wide = Breakpoint::of(area.width).at_least(Breakpoint::Compact);
    let right = if wide {
        vec![Span::styled(
            format!("Teclado: {}", app.typing.layout.label()),
            theme.muted(),
        )]
    } else {
        Vec::new()
    };
    let subtitle = vec![Span::styled(
        "Primero la precisión; la velocidad llega sola.",
        theme.muted(),
    )];
    let mut body = page_header(frame, area, theme, "Mecanografía", subtitle, right);
    if body.height >= 18 && area.width >= 70 {
        let (tiles, rest) = take_top(body, STAT_HEIGHT);
        stat_row(frame, tiles, theme, &stats(app, theme));
        body = rest;
    }
    if wide {
        let (left, side) = split_columns(body, 55, 3);
        drills(frame, left, app, theme);
        detail(frame, side, app, theme);
    } else {
        drills(frame, body, app, theme);
    }
}

/// Título de un ejercicio o de la lección cuyas frases se escribieron.
fn title_of(slug: &str) -> Option<&'static str> {
    let drill = DRILLS.iter().find(|drill| drill.slug == slug);
    drill.map(|drill| drill.title).or_else(|| {
        let (lesson, _) = slug.rsplit_once('/')?;
        Some(LessonKey::parse(lesson)?.spec().title)
    })
}

fn stats(app: &App, theme: &Theme) -> Vec<Stat> {
    let stats = &app.typing.stats;
    let faint = |text: String| vec![Span::styled(text, theme.faint())];
    let average = stats.average();
    let best = stats.best();
    let count = stats.recent.len();
    vec![
        Stat {
            label: "Velocidad",
            value: average.map_or("—".into(), |(speed, _)| wpm(speed)),
            detail: faint(match count {
                0 => "sin sesiones".into(),
                1 => "una sesión".into(),
                _ => format!("media de {count}"),
            }),
            color: theme.blue,
        },
        Stat {
            label: "Precisión",
            value: average.map_or("—".into(), |(_, accuracy)| percent(accuracy)),
            detail: faint(format!("objetivo {}", percent(PASS_ACCURACY))),
            color: average.map_or(theme.fg, |(_, accuracy)| accuracy_color(accuracy, theme)),
        },
        Stat {
            label: "Mejor marca",
            value: best.map_or("—".into(), |(speed, _)| wpm(speed)),
            detail: faint(
                best.and_then(|(_, slug)| title_of(slug))
                    .unwrap_or("supera un ejercicio")
                    .into(),
            ),
            color: theme.primary,
        },
        Stat {
            label: "Práctica",
            value: format_duration(stats.seconds),
            detail: faint(match stats.sessions {
                1 => "1 sesión".into(),
                sessions => format!("{sessions} sesiones"),
            }),
            color: theme.aqua,
        },
    ]
}

fn drills(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let drills = app.typing_drills();
    let passed = drills
        .iter()
        .filter(|drill| app.typing.stats.drill(drill.slug).best.is_some())
        .count();
    let meta = format!("{passed} de {} superados", drills.len());
    let area = card(frame, area, theme, "Ejercicios", &meta, true);
    let mut rows = Vec::new();
    let mut selected = 0;
    let mut category: Option<Category> = None;
    for (index, drill) in drills.iter().enumerate() {
        if category != Some(drill.category) {
            category = Some(drill.category);
            rows.push(
                Row::new(vec![Span::styled(
                    drill.category.label(),
                    theme.muted().add_modifier(Modifier::BOLD),
                )])
                .fixed(),
            );
        }
        let current = index == app.typing.selected;
        if current {
            selected = rows.len();
        }
        let stats = app.typing.stats.drill(drill.slug);
        let (mark, color) = match (stats.best, stats.sessions) {
            (Some(_), _) => (glyph::CHECK, theme.green),
            (None, 0) => (glyph::RING, theme.faint),
            (None, _) => (glyph::HALF, theme.blue),
        };
        let title = if current {
            theme.strong()
        } else {
            theme.text()
        };
        let mut row = Row::new(vec![
            Span::styled(format!(" {mark} "), theme.fg(color)),
            Span::styled(drill.title, title),
        ]);
        if let Some(best) = stats.best {
            row = row.right(vec![Span::styled(wpm(best), theme.muted())]);
        }
        rows.push(row);
    }
    components::list(frame, area, theme, rows, Some(selected), true);
}

fn detail(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Some(drill) = app.selected_drill() else {
        return;
    };
    let stats = app.typing.stats.drill(drill.slug);
    let meta = match stats.sessions {
        0 => "sin empezar".to_string(),
        1 => "1 sesión".to_string(),
        sessions => format!("{sessions} sesiones"),
    };
    let text = if drill.needs_history() && app.typing.stats.weak.is_empty() {
        "Todavía no hay teclas débiles. Practica otros ejercicios y aparecerán aquí."
    } else {
        drill.detail
    };
    let lines: Vec<Line> = wrap(text, area.width as usize)
        .into_iter()
        .map(|line| Line::from(Span::styled(line, theme.text())))
        .chain([
            Line::from(""),
            Line::from(hints_line(
                &[Hint::new("Enter", "empezar"), Hint::new("t", "teclado")],
                area.width as usize,
                theme,
            )),
        ])
        .collect();
    let (top, mut rest) = take_top(area, lines.len() as u16 + 2);
    let inner = card(frame, top, theme, drill.title, &meta, false);
    frame.render_widget(Paragraph::new(lines), inner);
    mouse::hints(
        frame,
        inner,
        &[Hint::new("Enter", "empezar"), Hint::new("t", "teclado")],
    );

    let weak = &app.typing.stats.weak;
    if !weak.is_empty() && rest.height >= 4 {
        let (top, below) = take_top(rest, weak.len() as u16 + 2);
        let inner = card(frame, top, theme, "Teclas débiles", "fallos", false);
        weak_keys(frame, inner, weak, theme);
        rest = below;
    }
    let recent = &app.typing.stats.recent;
    if recent.len() > 1 && rest.height >= 3 {
        let meta = format!("últimas {}", recent.len());
        let (top, _) = take_top(rest, 3);
        let inner = card(frame, top, theme, "Evolución", &meta, false);
        let speeds: Vec<i64> = recent.iter().map(|(speed, _)| *speed as i64).collect();
        frame.render_widget(
            Paragraph::new(Line::from(sparkline(&speeds, theme.blue, theme))),
            inner,
        );
    }
}

fn weak_keys(frame: &mut Frame, area: Rect, weak: &[WeakKey], theme: &Theme) {
    let bar = (area.width as usize).saturating_sub(14).min(24);
    let lines: Vec<Line> = weak
        .iter()
        .map(|weak| {
            let mut spans = vec![Span::styled(
                format!(" {} ", weak.key),
                theme.elevated().add_modifier(Modifier::BOLD),
            )];
            spans.push(Span::raw("  "));
            spans.extend(progress(weak.error_rate(), bar, theme.red, theme));
            spans.push(Span::styled(
                format!("  {:>3.0} %", weak.error_rate() * 100.0),
                theme.muted(),
            ));
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), area);
}

// ── Sesión ──────────────────────────────────────────────────────────────

fn practice(frame: &mut Frame, area: Rect, app: &App, session: &Session, theme: &Theme) {
    let now = Instant::now();
    let score = session.score(now);
    let right = if session.started() {
        live(&score, session.remaining(now), theme)
    } else {
        vec![Span::styled("el reloj empieza al escribir", theme.muted())]
    };
    let subtitle = vec![Span::styled(session.task.detail(), theme.muted())];
    let body = page_header(frame, area, theme, session.task.title(), subtitle, right);

    let (bar, body) = take_top(body, 2);
    let done = match session.limit() {
        Some(limit) => score.duration.as_secs_f64() / limit.as_secs_f64(),
        None => session.position() as f64 / session.text().len().max(1) as f64,
    };
    frame.render_widget(
        Paragraph::new(Line::from(progress(
            done,
            bar.width as usize,
            theme.blue,
            theme,
        ))),
        bar,
    );

    // El teclado ayuda, pero el texto tiene prioridad.
    let layout = app.typing.layout;
    let width = keyboard_width(layout);
    let mut text_area = body;
    // De memoria no se señala la tecla: sería dar la respuesta.
    let guided = !session.task.recall();
    if guided && body.height >= KEYBOARD_HEIGHT + 6 && body.width >= width {
        let (rest, keys) = take_bottom(body, KEYBOARD_HEIGHT);
        let keys = Rect {
            x: keys.x + (keys.width - width) / 2,
            width,
            ..keys
        };
        keyboard(frame, keys, layout, session.expected(), theme);
        text_area = take_bottom(rest, 1).0;
    }
    text(frame, text_area, session, theme);
}

/// Medidas en curso. Contrarreloj el reloj va hacia atrás.
fn live(score: &Score, remaining: Option<Duration>, theme: &Theme) -> Vec<Span<'static>> {
    // Con uno o dos segundos la velocidad da saltos sin sentido.
    let speed = if score.duration.as_secs() < 2 {
        "— ppm".to_string()
    } else {
        wpm(score.wpm)
    };
    vec![
        Span::styled(speed, theme.fg(theme.blue).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!("   {}", percent(score.accuracy)),
            theme.fg(accuracy_color(score.accuracy, theme)),
        ),
        match remaining {
            // Hacia arriba: «0:00» solo aparece al terminar.
            Some(left) => Span::styled(
                format!(
                    "   quedan {}",
                    format_clock(left.as_secs_f64().ceil() as i64)
                ),
                if left.as_secs() < 10 {
                    theme.fg(theme.warning).add_modifier(Modifier::BOLD)
                } else {
                    theme.text()
                },
            ),
            None => Span::styled(
                format!("   {}", format_clock(score.duration.as_secs() as i64)),
                theme.muted(),
            ),
        },
    ]
}

/// Parte el texto en líneas de `width` columnas sin cortar palabras. Los
/// espacios y saltos de línea se quedan al final de la suya.
fn text_lines(text: &[char], width: usize) -> Vec<Range<usize>> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut start = 0;
    let mut space = None;
    for (index, character) in text.iter().enumerate() {
        match character {
            '\n' => {
                lines.push(start..index + 1);
                start = index + 1;
                space = None;
            }
            ' ' => space = Some(index),
            _ if index - start >= width => {
                let end = space.map_or(index, |space| space + 1);
                lines.push(start..end);
                start = end;
                space = None;
            }
            _ => {}
        }
    }
    if start < text.len() {
        lines.push(start..text.len());
    }
    lines
}

fn text(frame: &mut Frame, area: Rect, session: &Session, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    if let Task::Phrases(key, mode) = session.task {
        return phrases(frame, area, session, key, mode, theme);
    }
    // Una columna de más para el espacio o el salto que cierra la línea.
    let width = area.width.min(TEXT_WIDTH + 1);
    let area = Rect {
        x: area.x + (area.width - width) / 2,
        width,
        ..area
    };
    let lines = text_lines(session.text(), width as usize - 1);
    let current = lines
        .iter()
        .position(|line| line.contains(&session.position()))
        .unwrap_or(0);
    // El código se lee seguido; el texto corrido, con aire entre líneas.
    let spacing = if session
        .task
        .drill()
        .is_some_and(|drill| drill.category == Category::Code)
    {
        1
    } else {
        2
    };
    let capacity = (area.height as usize).div_ceil(spacing);
    let offset = components::scroll_offset(current, lines.len(), capacity);
    let visible = lines.len().min(capacity);
    let top = (area.height as usize).saturating_sub(visible * spacing) / 3;
    for (row, line) in lines.iter().skip(offset).take(capacity).enumerate() {
        let spans: Vec<Span> = line
            .clone()
            .map(|index| character(session, index, theme))
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans)),
            Rect {
                y: area.y + (top + row * spacing) as u16,
                height: 1,
                ..area
            },
        );
    }
}

/// Frases de una lección con su traducción, siguiendo a la que toca. De
/// memoria la traducción va antes, porque es lo que se lee.
fn phrases(
    frame: &mut Frame,
    area: Rect,
    session: &Session,
    key: LessonKey,
    mode: Writing,
    theme: &Theme,
) {
    let width = area.width.min(TEXT_WIDTH + 1);
    let area = Rect {
        x: area.x + (area.width - width) / 2,
        width,
        ..area
    };
    let mut rows: Vec<Line> = Vec::new();
    let mut current = 0;
    let mut start = 0;
    for line in session.text().split_inclusive(|it| *it == '\n') {
        let range = start..start + line.len();
        let active = range.contains(&session.position());
        let english: String = line.iter().collect();
        let spanish = key
            .spec()
            .phrases
            .iter()
            .find(|(phrase, _)| *phrase == english.trim_end())
            .map_or("", |(_, spanish)| spanish);
        let style = if active { theme.text() } else { theme.faint() };
        let translation = wrap(spanish, width as usize)
            .into_iter()
            .map(|line| Line::from(Span::styled(line, style)));
        if active {
            current = rows.len() + 1;
        }
        let typed = text_lines(line, width as usize - 1)
            .into_iter()
            .map(|part| {
                Line::from(
                    part.map(|index| character(session, range.start + index, theme))
                        .collect::<Vec<_>>(),
                )
            });
        match mode {
            Writing::Copy => rows.extend(typed.chain(translation)),
            Writing::Recall => rows.extend(translation.chain(typed)),
        }
        rows.push(Line::from(""));
        start = range.end;
    }
    rows.pop();
    if session.finished() {
        current = 0;
    }
    let height = area.height as usize;
    let offset = components::scroll_offset(current, rows.len(), height);
    let top = height.saturating_sub(rows.len()) / 3;
    frame.render_widget(
        Paragraph::new(rows.into_iter().skip(offset).collect::<Vec<_>>()),
        Rect {
            y: area.y + top as u16,
            height: area.height - top as u16,
            ..area
        },
    );
}

fn character(session: &Session, index: usize, theme: &Theme) -> Span<'static> {
    let expected = session.text()[index];
    let mark = session.marks().get(index);
    let shown = match (expected, mark) {
        ('\n', _) => '↵',
        // Un espacio fallado tiene que verse.
        (' ', Some(Mark::Miss)) => '·',
        // De memoria solo se ve cuántas letras tiene cada palabra.
        (letter, None)
            if session.task.recall()
                && letter.is_alphanumeric()
                && !(session.revealed() && index == session.position()) =>
        {
            '_'
        }
        (other, _) => other,
    };
    let style = if index == session.position() {
        Style::default()
            .fg(theme.bg)
            .bg(if session.revealed() {
                theme.red
            } else {
                theme.primary
            })
            .add_modifier(Modifier::BOLD)
    } else {
        match mark {
            Some(Mark::Miss) => theme
                .fg(theme.red)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            Some(_) if expected == '\n' => theme.faint(),
            Some(_) => theme.fg(theme.green),
            None if expected == '\n' => theme.faint(),
            None => theme.muted(),
        }
    };
    Span::styled(shown.to_string(), style)
}

/// Columnas de sangría de cada fila, como en un teclado real.
fn row_indent(layout: Layout, row: usize) -> u16 {
    match row {
        1 => KEY_WIDTH + 2,
        2 => KEY_WIDTH + 3,
        3 if layout.spanish() => KEY_WIDTH + 1,
        3 => KEY_WIDTH * 2 + 1,
        _ => 0,
    }
}

fn keyboard_width(layout: Layout) -> u16 {
    layout
        .rows()
        .iter()
        .enumerate()
        .map(|(row, keys)| row_indent(layout, row) + keys.chars().count() as u16 * KEY_WIDTH)
        .max()
        .unwrap_or(0)
}

/// Teclado con la siguiente tecla resaltada y el dedo que la pulsa.
fn keyboard(frame: &mut Frame, area: Rect, layout: Layout, next: Option<char>, theme: &Theme) {
    let strokes = next.map(|next| layout.strokes(next)).unwrap_or_default();
    let active = Style::default()
        .fg(theme.bg)
        .bg(theme.primary)
        .add_modifier(Modifier::BOLD);
    for (row, keys) in layout.rows().iter().enumerate() {
        let mut spans = vec![Span::raw(" ".repeat(row_indent(layout, row) as usize))];
        for (column, key) in keys.chars().enumerate() {
            let pressed = strokes
                .iter()
                .any(|stroke| (stroke.row, stroke.column) == (row, column));
            let style = if pressed {
                active
            } else if row == 2 && matches!(key, 'f' | 'j') {
                // Las dos teclas con relieve.
                theme.elevated().add_modifier(Modifier::UNDERLINED)
            } else {
                theme.surface().fg(theme.muted)
            };
            spans.push(Span::styled(format!(" {key} "), style));
            spans.push(Span::raw(" "));
        }
        let line = Rect {
            y: area.y + row as u16,
            height: 1,
            ..area
        };
        frame.render_widget(Paragraph::new(Line::from(spans)), line);
    }
    let space = Rect {
        x: area.x + KEY_WIDTH * 4,
        y: area.y + 4,
        width: KEY_WIDTH * 6,
        height: 1,
    };
    let style = if next == Some(' ') {
        active
    } else {
        theme.surface()
    };
    components::fill(frame, space, style);
    frame.render_widget(
        Paragraph::new(guide(layout, next, &strokes))
            .style(theme.muted())
            .alignment(Alignment::Center),
        Rect {
            y: area.y + 6,
            height: 1,
            ..area
        },
    );
}

fn guide(layout: Layout, next: Option<char>, strokes: &[Stroke]) -> String {
    match next {
        Some(' ') => return "Espacio: pulgar".into(),
        Some('\n') => return "Intro: meñique derecho".into(),
        _ => {}
    }
    strokes
        .iter()
        .map(|stroke| {
            let finger = layout.finger(stroke.row, stroke.column);
            match (stroke.shift, stroke.altgr) {
                (true, _) => format!("Mayús + {finger}"),
                (_, true) => format!("AltGr + {finger}"),
                _ => finger.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(", después ")
}

// ── Resultado ───────────────────────────────────────────────────────────

fn summary(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    session: &Session,
    result: &TypingResult,
    theme: &Theme,
) {
    let score = &result.score;
    let faint = |text: String| vec![Span::styled(text, theme.faint())];
    let recall = session.task.recall();
    let (message, color) = if !score.passed() && recall {
        (
            format!(
                "Repásalas y vuelve: con un {} de aciertos quedan superadas.",
                percent(score.goal)
            ),
            theme.warning,
        )
    } else if !score.passed() {
        (
            format!(
                "Baja el ritmo: con un {} de precisión queda superado.",
                percent(PASS_ACCURACY)
            ),
            theme.warning,
        )
    } else if !recall && result.is_record() && result.previous_best.is_some() {
        ("¡Nueva mejor marca!".to_string(), theme.green)
    } else {
        ("Ejercicio superado.".to_string(), theme.green)
    };
    let mut subtitle = vec![Span::styled(message, theme.fg(color))];
    let clock = format_clock(score.duration.as_secs() as i64);
    let words = session.words();
    let last = match session.limit() {
        Some(_) => {
            let plural = if words == 1 { "palabra" } else { "palabras" };
            subtitle.insert(
                0,
                Span::styled(
                    format!("Has escrito {words} {plural} en {clock}. "),
                    theme.strong(),
                ),
            );
            Stat {
                label: "Palabras",
                value: words.to_string(),
                detail: faint(format!("sin errores, en {clock}")),
                color: theme.primary,
            }
        }
        None => Stat {
            label: "Tiempo",
            value: clock,
            detail: faint("sin pausas".into()),
            color: theme.fg,
        },
    };
    let body = page_header(
        frame,
        area,
        theme,
        session.task.title(),
        subtitle,
        Vec::new(),
    );
    let (tiles, body) = take_top(body, STAT_HEIGHT);
    stat_row(
        frame,
        tiles,
        theme,
        &[
            if recall {
                let (clean, total) = session.clean_lines();
                Stat {
                    label: "Frases",
                    value: format!("{clean}/{total}"),
                    detail: faint("sin ningún fallo".into()),
                    color: theme.blue,
                }
            } else {
                Stat {
                    label: "Velocidad",
                    value: wpm(score.wpm),
                    detail: faint(match result.previous_best {
                        Some(best) => format!("mejor: {best:.0}"),
                        None => "primera marca".into(),
                    }),
                    color: theme.blue,
                }
            },
            Stat {
                label: "Precisión",
                value: percent(score.accuracy),
                detail: faint(format!("objetivo {}", percent(score.goal))),
                color: if score.passed() {
                    theme.green
                } else {
                    accuracy_color(score.accuracy, theme)
                },
            },
            Stat {
                label: "Errores",
                value: score.errors.to_string(),
                detail: faint(format!("en {} caracteres", session.position())),
                color: if score.errors == 0 {
                    theme.green
                } else {
                    theme.fg
                },
            },
            last,
        ],
    );

    let (hints_area, body) = take_top(body, 2);
    let mut hints = vec![
        Hint::new("Enter", typing_next(app)),
        Hint::new("r", "repetir este"),
    ];
    if app.next_drill().is_some() {
        hints.push(Hint::new("s", "siguiente ejercicio"));
    }
    let lesson = session.task.drill().is_none();
    hints.push(Hint::new("Esc", if lesson { "lección" } else { "lista" }));
    frame.render_widget(
        Paragraph::new(Line::from(hints_line(
            &hints,
            hints_area.width as usize,
            theme,
        ))),
        hints_area,
    );
    mouse::hints(frame, hints_area, &hints);

    // De memoria se falla la palabra, no la tecla.
    let missed = if recall {
        Vec::new()
    } else {
        missed_keys(session)
    };
    let rest = if missed.is_empty() || body.height < 4 {
        body
    } else {
        let (top, rest) = take_top(body, missed.len() as u16 + 2);
        let inner = card(frame, top, theme, "Dónde has fallado", "fallos", false);
        weak_keys(frame, inner, &missed, theme);
        rest
    };
    if rest.height >= 5 {
        let inner = card(frame, rest, theme, "Tu texto", "", false);
        text(frame, inset(inner, 0, 0), session, theme);
    }
}

/// Teclas falladas en la sesión, de más a menos errores.
fn missed_keys(session: &Session) -> Vec<WeakKey> {
    let mut missed: Vec<WeakKey> = session
        .keys()
        .iter()
        .filter(|(_, count)| count.misses > 0)
        .map(|(&key, &KeyCount { hits, misses })| WeakKey {
            key: match key {
                ' ' => '␣',
                '\n' => '↵',
                other => other,
            },
            hits,
            misses,
        })
        .collect();
    missed.sort_by_key(|key| std::cmp::Reverse(key.misses));
    missed.truncate(5);
    missed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: usize) -> Vec<String> {
        let characters: Vec<char> = text.chars().collect();
        text_lines(&characters, width)
            .into_iter()
            .map(|line| characters[line].iter().collect())
            .collect()
    }

    #[test]
    fn lines_break_after_spaces_and_keep_every_character() {
        assert_eq!(lines("uno dos tres", 7), ["uno dos ", "tres"]);
        assert_eq!(lines("a:\n  b\n\nc", 20), ["a:\n", "  b\n", "\n", "c"]);
        assert_eq!(lines("abcdefgh", 3), ["abc", "def", "gh"]);
        let text = "El café está frío y nadie lo quiere tomar.";
        for width in 1..50 {
            assert_eq!(lines(text, width).concat(), text);
            assert!(
                lines(text, width)
                    .iter()
                    .all(|line| line.chars().count() <= width + 1)
            );
        }
    }

    #[test]
    fn accuracy_is_never_rounded_up_to_the_goal() {
        assert_eq!(percent(0.9499), "94 %");
        assert_eq!(percent(0.95), "95 %");
        assert_eq!(percent(1.0), "100 %");
    }
}
