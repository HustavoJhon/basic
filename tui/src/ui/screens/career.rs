//! Mapas de carrera: un camino vertical por etapas, con el avance de cada
//! paso y, al lado, para qué sirve y qué lecciones lo forman.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::career::catalog::CAREERS;
use crate::career::{Map, Need, Step};
use crate::ui::components::{
    self, Row, card, fit, justify, list, pad, progress, spans_width, take_bottom, take_top, wrap,
};
use crate::ui::logos;
use crate::ui::theme::{Theme, glyph};

/// Columnas a partir de las que el detalle va al lado y no debajo.
const SIDE_BY_SIDE: u16 = 96;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let map = app.career_map();
    let selected = app.career_step(&map);
    let (head, body) = take_top(area, 4);
    header(frame, head, app, &map, theme);
    let (left, right) = if area.width >= SIDE_BY_SIDE {
        components::split_columns(body, 56, 3)
    } else {
        // Con poca altura manda el camino.
        take_bottom(body, if body.height >= 18 { 8 } else { 0 })
    };
    path(frame, left, &map, selected, theme);
    if right.height > 0 {
        detail(frame, right, app, &map.steps[selected], theme);
    }
}

/// Profesiones, qué hace la elegida y cuánto falta.
fn header(frame: &mut Frame, area: Rect, app: &App, map: &Map, theme: &Theme) {
    let width = area.width as usize;
    let hint = vec![
        Span::styled("[ ] ", theme.key()),
        Span::styled("profesión", theme.faint()),
    ];
    let mut names = Vec::new();
    for (index, career) in CAREERS.iter().enumerate() {
        let chosen = index == app.career_index();
        names.push(Span::styled(
            format!(" {} ", career.name),
            if chosen {
                theme.accent_bold()
            } else {
                theme.muted()
            },
        ));
    }
    if spans_width(&names) + spans_width(&hint) + 1 > width {
        names = vec![
            Span::styled(format!(" {} ", map.career.name), theme.accent_bold()),
            Span::styled(
                format!("{}/{}", app.career_index() + 1, CAREERS.len()),
                theme.faint(),
            ),
        ];
    }
    let (done, total) = map.lessons();
    let mut bar = progress(
        done as f64 / total.max(1) as f64,
        width.saturating_sub(24).min(30),
        theme.green,
        theme,
    );
    bar.push(Span::styled(
        format!(" {done}/{total} lecciones"),
        theme.text(),
    ));
    bar.insert(0, Span::raw(" "));
    frame.render_widget(
        Paragraph::new(vec![
            justify(names, hint, width),
            Line::from(Span::styled(
                format!(" {}", fit(map.career.summary, width.saturating_sub(1))),
                theme.text(),
            )),
            Line::from(bar),
        ]),
        area,
    );
}

fn path(frame: &mut Frame, area: Rect, map: &Map, selected: usize, theme: &Theme) {
    let meta = format!("{} etapas", map.career.stages.len());
    let body = card(frame, area, theme, "Tu camino", &meta, true);
    let rail = |text: &str| Span::styled(text.to_string(), theme.rule());
    let current = map.current();
    let mut rows = Vec::new();
    let mut selected_row = 0;
    for (stage, spec) in map.career.stages.iter().enumerate() {
        let (done, total) = map.stage(stage);
        if stage > 0 {
            rows.push(Row::new(vec![rail("┃")]));
        }
        let complete = total > 0 && done == total;
        rows.push(
            Row::new(vec![
                Span::styled(
                    glyph::BRAND,
                    if complete {
                        theme.success()
                    } else {
                        theme.accent()
                    },
                ),
                Span::styled(
                    format!(" {} {}", stage + 1, spec.title.to_uppercase()),
                    theme.section(),
                ),
            ])
            .right(vec![Span::styled(
                format!("{done}/{total} pasos "),
                theme.faint(),
            )]),
        );
        let steps: Vec<(usize, &Step)> = map
            .steps
            .iter()
            .enumerate()
            .filter(|(_, step)| step.stage == stage)
            .collect();
        for (place, (index, step)) in steps.iter().enumerate() {
            let choice = step.spec.need == Need::Choice;
            let before = place
                .checked_sub(1)
                .is_some_and(|it| steps[it].1.spec.need == Need::Choice);
            let after = steps
                .get(place + 1)
                .is_some_and(|(_, next)| next.spec.need == Need::Choice);
            if choice && !before {
                rows.push(Row::new(vec![
                    rail("┣━┓ "),
                    Span::styled("elige uno", theme.muted()),
                ]));
            }
            if *index == selected {
                selected_row = rows.len();
            }
            rows.push(step_row(
                step,
                match (choice, after) {
                    (false, _) if step.spec.need == Need::Optional => "┠╌",
                    (false, _) => "┣━",
                    (true, true) => "┃ ┣━",
                    (true, false) => "┃ ┗━",
                },
                current == Some(*index),
                body.width as usize,
                theme,
            ));
        }
    }
    rows.push(Row::new(vec![rail("┃")]));
    let (done, total) = map.lessons();
    let goal = if total > 0 && done == total {
        theme.success()
    } else {
        theme.fg(theme.warning)
    };
    for (index, line) in wrap(map.career.goal, (body.width as usize).saturating_sub(7))
        .into_iter()
        .enumerate()
    {
        rows.push(Row::new(vec![
            Span::styled(if index == 0 { glyph::STAR } else { " " }, goal),
            Span::styled(format!(" {line}"), theme.text()),
        ]));
    }
    // En el último paso se enseña también la meta.
    if selected + 1 == map.steps.len() && rows.len() > body.height as usize {
        let skip = rows.len() - body.height as usize;
        rows.drain(..skip);
        selected_row = selected_row.saturating_sub(skip);
    }
    list(frame, body, theme, rows, Some(selected_row), true);
}

fn step_row(step: &Step, rail: &str, current: bool, width: usize, theme: &Theme) -> Row {
    let outside = step.spec.course.is_none();
    let empty = step.lessons.1 == 0;
    let badge = if outside || empty {
        Span::styled(glyph::LOCK, theme.faint())
    } else if step.done() {
        Span::styled(glyph::DOT, theme.success())
    } else if step.started {
        Span::styled(glyph::HALF, theme.fg(theme.blue))
    } else {
        Span::styled(glyph::RING, theme.faint())
    };
    let mut left = vec![
        Span::styled(rail.to_string(), theme.rule()),
        badge,
        Span::raw(" "),
        Span::styled(
            step.spec.title,
            if current {
                theme.accent_bold()
            } else if outside || step.spec.need == Need::Optional {
                theme.muted()
            } else {
                theme.text()
            },
        ),
    ];
    let wide = width >= 56;
    if current {
        left.push(Span::styled(
            if wide { " ◂ sigue aquí" } else { " ◂" },
            theme.accent(),
        ));
    } else if step.spec.need == Need::Optional && wide {
        left.push(Span::styled(" opcional", theme.faint()));
    }
    let right = if outside || empty {
        vec![Span::styled(
            if outside {
                "fuera de BASIC "
            } else {
                "sin contenido "
            },
            theme.faint(),
        )]
    } else {
        let (done, total) = step.lessons;
        let mut right = if wide {
            progress(step.ratio(), 8, theme.green, theme)
        } else {
            Vec::new()
        };
        right.push(Span::styled(
            format!(" {:>5} ", format!("{done}/{total}")),
            theme.text(),
        ));
        right
    };
    Row::new(left).right(right)
}

/// Para qué sirve el paso y qué lecciones lo forman.
fn detail(frame: &mut Frame, area: Rect, app: &App, step: &Step, theme: &Theme) {
    let meta = match step.spec.need {
        _ if step.spec.course.is_none() => "fuera de BASIC",
        Need::Core => "imprescindible",
        Need::Choice => "elige uno",
        Need::Optional => "opcional",
    };
    let body = card(frame, area, theme, step.spec.title, meta, false);
    let width = body.width as usize;
    let height = body.height as usize;
    let mut lines: Vec<Line> = wrap(step.spec.why, width)
        .into_iter()
        .map(|line| Line::from(Span::styled(line, theme.text())))
        .collect();
    let Some(id) = step.spec.technology() else {
        lines.push(Line::from(""));
        lines.extend(
            wrap(
                "BASIC todavía no tiene lecciones de este paso. Apréndelo por tu cuenta y guarda aquí tus notas con «n». No cuenta en el avance del mapa.",
                width,
            )
            .into_iter()
            .map(|line| Line::from(Span::styled(line, theme.muted()))),
        );
        frame.render_widget(Paragraph::new(lines), body);
        return;
    };
    let mut next = vec![logos::mark(id, theme, false), Span::raw(" ")];
    match step.next {
        Some(key) => {
            next.push(Span::styled("sigue ", theme.muted()));
            next.push(Span::styled(
                fit(
                    &format!("{} {}", key.number(), key.spec().title),
                    width.saturating_sub(12),
                ),
                theme.strong(),
            ));
        }
        None if step.done() => next.push(Span::styled("paso terminado", theme.success())),
        None => next.push(Span::styled("sin lecciones todavía", theme.faint())),
    }
    if lines.len() + 2 <= height {
        lines.push(Line::from(""));
    }
    lines.truncate(height.saturating_sub(1));
    lines.push(Line::from(next));

    let Some(route) = app.route(id) else {
        frame.render_widget(Paragraph::new(lines), body);
        return;
    };
    let modules: Vec<_> = step
        .spec
        .modules(route)
        .filter(|module| module.progress().1 > 0)
        .collect();
    let room = height.saturating_sub(lines.len() + 2);
    if room >= 2 {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("QUÉ INCLUYE", theme.section())));
        let shown = if modules.len() > room {
            room - 1
        } else {
            modules.len()
        };
        let name = width.saturating_sub(18).min(34);
        for module in &modules[..shown] {
            let (done, total) = module.progress();
            let mut spans = vec![Span::styled(
                pad(&fit(module.spec.title, name), name + 1),
                if done == total {
                    theme.text()
                } else {
                    theme.muted()
                },
            )];
            spans.extend(progress(
                done as f64 / total as f64,
                width.saturating_sub(name + 8).min(12),
                theme.green,
                theme,
            ));
            spans.push(Span::styled(format!(" {done}/{total}"), theme.faint()));
            lines.push(Line::from(spans));
        }
        if shown < modules.len() {
            lines.push(Line::from(Span::styled(
                format!("y {} módulos más", modules.len() - shown),
                theme.faint(),
            )));
        }
    }
    frame.render_widget(Paragraph::new(lines), body);
}
