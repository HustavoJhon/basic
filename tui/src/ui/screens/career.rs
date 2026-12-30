//! Mapas de carrera: un camino vertical por etapas, con el avance de cada
//! paso y, al lado, para qué sirve y qué lecciones lo forman. Arriba, el
//! mapa entero de un vistazo.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::widgets::{identity, module_lines};
use crate::app::App;
use crate::career::catalog::CAREERS;
use crate::career::{Map, Need, Step};
use crate::ui::components::{
    self, Hint, Row, card, fit, gauge, inset, justify, list, pad, pill, spans_width, take_bottom,
    take_top, text_width, wrap,
};
use crate::ui::logos;
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

/// Columnas a partir de las que el detalle va al lado y no debajo.
const SIDE_BY_SIDE: u16 = 96;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let map = app.career_map();
    let selected = app.career_step(&map);
    let roomy = area.height >= 28 && area.width >= 72;
    let (head, body) = take_top(area, if roomy { 10 } else { 4 });
    let (names, summary) = take_top(head, if roomy { 2 } else { 1 });
    careers(frame, names, app, &map, theme);
    if roomy {
        overview(frame, take_bottom(summary, 1).0, &map, selected, theme);
    } else {
        brief(frame, summary, &map, theme);
    }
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

/// Profesiones, con la elegida en una placa.
fn careers(frame: &mut Frame, area: Rect, app: &App, map: &Map, theme: &Theme) {
    let width = area.width as usize;
    let hint = vec![
        Span::styled("[ ] ", theme.key()),
        Span::styled("profesión", theme.faint()),
    ];
    let mut names = Vec::new();
    for (index, career) in CAREERS.iter().enumerate() {
        names.push(if index == app.career_index() {
            pill(career.name, theme.bg, theme.primary)
        } else {
            Span::styled(format!(" {} ", career.name), theme.muted())
        });
    }
    if spans_width(&names) + spans_width(&hint) + 1 > width {
        names = vec![
            pill(map.career.name, theme.bg, theme.primary),
            Span::styled(
                format!(" {}/{}", app.career_index() + 1, CAREERS.len()),
                theme.faint(),
            ),
        ];
    }
    frame.render_widget(Paragraph::new(justify(names, hint, width)), area);
    let line = Rect { height: 1, ..area };
    for (index, career) in CAREERS.iter().enumerate() {
        if let Some(name) = mouse::find(frame, line, &format!(" {} ", career.name)) {
            mouse::steps(
                name,
                KeyCode::Char('['),
                KeyCode::Char(']'),
                index as isize - app.career_index() as isize,
            );
        }
    }
    mouse::hints(frame, line, &[Hint::new("[ ]", "profesión")]);
}

fn percent(ratio: f64) -> String {
    format!("{}%", (ratio * 100.0).floor())
}

fn ratio((done, total): (usize, usize)) -> f64 {
    done as f64 / total.max(1) as f64
}

/// Resumen de dos filas para terminales pequeñas.
fn brief(frame: &mut Frame, area: Rect, map: &Map, theme: &Theme) {
    let width = area.width as usize;
    let lessons = map.lessons();
    let mut bar = vec![Span::raw(" ")];
    bar.extend(gauge(
        ratio(lessons),
        width.saturating_sub(24).min(30),
        theme.green,
        theme,
    ));
    bar.push(Span::styled(
        format!(" {}/{} lecciones", lessons.0, lessons.1),
        theme.text(),
    ));
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                format!(" {}", fit(map.career.summary, width.saturating_sub(1))),
                theme.text(),
            )),
            Line::from(bar),
        ]),
        area,
    );
}

/// El mapa entero de un vistazo: una estación por etapa, unidas por su
/// avance, y la meta al final.
fn overview(frame: &mut Frame, area: Rect, map: &Map, selected: usize, theme: &Theme) {
    components::fill(frame, area, theme.surface());
    let inner = inset(area, 2, 1);
    let width = inner.width as usize;
    let lessons = map.lessons();
    let finished = lessons.1 > 0 && lessons.0 == lessons.1;
    let mut lines = vec![
        justify(
            vec![Span::styled(map.career.summary, theme.strong())],
            vec![
                Span::styled(
                    format!("{}/{} lecciones  ", lessons.0, lessons.1),
                    theme.muted(),
                ),
                Span::styled(
                    percent(ratio(lessons)),
                    theme.fg(theme.green).add_modifier(Modifier::BOLD),
                ),
            ],
            width,
        ),
        Line::from(""),
    ];
    let count = map.career.stages.len();
    let current = map.current().map(|step| map.steps[step].stage);
    // La última columna es la de la meta.
    let usable = width.saturating_sub(1);
    let (mut track, mut names, mut steps) = (Vec::new(), Vec::new(), Vec::new());
    let mut x = inner.x;
    for (stage, spec) in map.career.stages.iter().enumerate() {
        let segment = usable / count + usize::from(stage < usable % count);
        // Pulsar una estación lleva a su primer paso.
        let place = Rect::new(x, inner.y + 2, segment as u16, 3).intersection(inner);
        x += segment as u16;
        if let Some(first) = map.steps.iter().position(|step| step.stage == stage) {
            mouse::steps(
                place,
                KeyCode::Up,
                KeyCode::Down,
                first as isize - selected as isize,
            );
        }
        let (done, total) = map.stage(stage);
        let complete = total > 0 && done == total;
        let here = current == Some(stage);
        track.push(if complete {
            Span::styled(glyph::DOT, theme.success())
        } else if here {
            Span::styled(glyph::DOT, theme.accent())
        } else {
            Span::styled(glyph::RING, theme.faint())
        });
        track.extend(gauge(
            map.stage_ratio(stage),
            segment - 1,
            theme.green,
            theme,
        ));
        names.push(Span::styled(
            pad(&fit(spec.title, segment - 2), segment),
            if complete {
                theme.success()
            } else if here {
                theme.accent_bold()
            } else {
                theme.muted()
            },
        ));
        steps.push(Span::styled(
            pad(
                &if total == 0 {
                    "sin lecciones aún".to_string()
                } else {
                    format!("{done}/{total} pasos")
                },
                segment,
            ),
            theme.faint(),
        ));
    }
    track.push(Span::styled(
        glyph::STAR,
        if finished {
            theme.success()
        } else {
            theme.fg(theme.warning)
        },
    ));
    lines.extend([Line::from(track), Line::from(names), Line::from(steps)]);
    frame.render_widget(Paragraph::new(lines), inner);
}

fn path(frame: &mut Frame, area: Rect, map: &Map, selected: usize, theme: &Theme) {
    let meta = format!("{} etapas", map.career.stages.len());
    let body = card(frame, area, theme, "Tu camino", &meta, true);
    let height = body.height as usize;
    let mut plan = Plan::new(map, selected, false, body.width as usize, theme);
    // Si sobra altura, los pasos respiran.
    let airy = Plan::new(map, selected, true, body.width as usize, theme);
    if airy.rows.len() <= height {
        plan = airy;
    }
    // Con dos o tres filas, la meta importa más que el hueco.
    if height < 4 {
        plan.rows.remove(plan.gap);
    }
    list(frame, body, theme, plan.rows, Some(plan.selected), true);
}

/// Filas del camino y cuál de ellas es el paso elegido.
struct Plan {
    rows: Vec<Row>,
    selected: usize,
    /// Tramo que separa el último paso de la meta.
    gap: usize,
}

impl Plan {
    fn new(map: &Map, selected: usize, airy: bool, width: usize, theme: &Theme) -> Self {
        let current = map.current();
        // El tramo recorrido va en verde; el que falta, apagado.
        let walked = |index: usize| match current {
            Some(current) => index <= current,
            None => map.lessons().1 > 0,
        };
        let rail = |text: &str, index: usize| {
            Span::styled(
                text.to_string(),
                if walked(index) {
                    theme.success()
                } else {
                    theme.rule()
                },
            )
        };
        let mut plan = Self {
            rows: Vec::new(),
            selected: 0,
            gap: 0,
        };
        let mut index = 0;
        for (stage, spec) in map.career.stages.iter().enumerate() {
            if stage > 0 {
                plan.rows.push(Row::new(vec![rail("┃", index)]).fixed());
            }
            plan.rows
                .push(stage_row(map, stage, spec.title, width, theme));
            let steps = &map.steps[index..index + spec.steps.len()];
            for (place, step) in steps.iter().enumerate() {
                let is_choice = |step: &Step| step.spec.need == Need::Choice;
                let choice = is_choice(step);
                let after = steps.get(place + 1).is_some_and(is_choice);
                if choice && (place == 0 || !is_choice(&steps[place - 1])) {
                    plan.rows.push(
                        Row::new(vec![
                            rail("┣━┓ ", index),
                            Span::styled("elige uno", theme.fg(theme.aqua)),
                        ])
                        .fixed(),
                    );
                }
                if index == selected {
                    plan.selected = plan.rows.len();
                }
                let branch = match (choice, after) {
                    (false, _) if step.spec.need == Need::Optional => "┠╌",
                    (false, _) => "┣━",
                    (true, true) => "┃ ┣━",
                    (true, false) => "┃ ┗━",
                };
                plan.rows.push(step_row(
                    step,
                    rail(branch, index),
                    current == Some(index),
                    width,
                    theme,
                ));
                if airy && place + 1 < steps.len() {
                    let gap = if choice && after { "┃ ┃" } else { "┃" };
                    plan.rows.push(Row::new(vec![rail(gap, index + 1)]).fixed());
                }
                index += 1;
            }
        }
        plan.gap = plan.rows.len();
        plan.rows.push(Row::new(vec![rail("┃", index)]).fixed());
        let (done, total) = map.lessons();
        let goal = if total > 0 && done == total {
            theme.success()
        } else {
            theme.fg(theme.warning)
        };
        for (index, line) in wrap(map.career.goal, width.saturating_sub(7))
            .into_iter()
            .enumerate()
        {
            plan.rows.push(
                Row::new(vec![
                    Span::styled(if index == 0 { glyph::STAR } else { " " }, goal),
                    Span::styled(format!(" {line}"), theme.strong()),
                ])
                .fixed(),
            );
        }
        plan
    }
}

/// Cabecera de una etapa: número en una placa, nombre y regla.
fn stage_row(map: &Map, stage: usize, title: &str, width: usize, theme: &Theme) -> Row {
    let (done, total) = map.stage(stage);
    let here = map
        .current()
        .is_some_and(|step| map.steps[step].stage == stage);
    let (fg, bg) = if total > 0 && done == total {
        (theme.bg, theme.green)
    } else if here {
        (theme.bg, theme.primary)
    } else {
        (theme.fg, theme.border)
    };
    let count = if total == 0 {
        String::new()
    } else {
        format!(" {done}/{total} pasos ")
    };
    let title = title.to_uppercase();
    let rule = width.saturating_sub(text_width(&title) + text_width(&count) + 9);
    Row::new(vec![
        pill(&(stage + 1).to_string(), fg, bg),
        Span::styled(format!(" {title} "), theme.strong()),
        Span::styled("╌".repeat(rule), theme.rule()),
    ])
    .right(vec![Span::styled(count, theme.faint())])
    .fixed()
}

fn step_row(step: &Step, rail: Span<'static>, current: bool, width: usize, theme: &Theme) -> Row {
    let missing = step.spec.course.is_none() || step.lessons.1 == 0;
    let badge = if missing {
        Span::styled(glyph::LOCK, theme.faint())
    } else if step.done() {
        Span::styled(glyph::DOT, theme.success())
    } else if current {
        Span::styled(glyph::DOT, theme.accent())
    } else if step.started {
        Span::styled(glyph::HALF, theme.info())
    } else {
        Span::styled(glyph::RING, theme.faint())
    };
    let wide = width >= 56;
    let mut left = vec![rail, badge, Span::raw(" ")];
    if wide {
        left.push(match step.spec.technology() {
            Some(id) if missing => logos::mark(id, theme, true),
            Some(id) if current || step.started => logos::mark(id, theme, false),
            Some(id) => logos::mark_soft(id, theme),
            None => Span::styled("  ·  ", theme.faint().bg(theme.elevated)),
        });
        left.push(Span::raw(" "));
    }
    left.push(Span::styled(
        step.spec.title,
        if current {
            theme.accent_bold()
        } else if missing || step.spec.need == Need::Optional {
            theme.muted()
        } else {
            theme.text()
        },
    ));
    if current {
        left.push(Span::styled(
            if wide { " ◂ sigue aquí" } else { " ◂" },
            theme.accent(),
        ));
    } else if step.spec.need == Need::Optional && wide {
        left.push(Span::styled(" opcional", theme.faint()));
    }
    let right = if missing {
        vec![Span::styled(
            if step.spec.course.is_none() {
                "fuera de BASIC "
            } else {
                "sin contenido "
            },
            theme.faint(),
        )]
    } else {
        let (done, total) = step.lessons;
        let mut right = if wide {
            gauge(step.ratio(), 10, step_color(step, theme), theme)
        } else {
            Vec::new()
        };
        right.push(Span::styled(
            format!(" {:>5} ", format!("{done}/{total}")),
            if step.done() {
                theme.success()
            } else {
                theme.text()
            },
        ));
        right
    };
    Row::new(left).right(right)
}

/// Verde al terminar; antes, el color de su tecnología.
fn step_color(step: &Step, theme: &Theme) -> Color {
    match step.spec.technology() {
        Some(id) if !step.done() => logos::tint(id, theme),
        _ => theme.green,
    }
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
    let paragraph = |text: &str, width: usize, style: Style| -> Vec<Line<'static>> {
        wrap(text, width)
            .into_iter()
            .map(|line| Line::from(Span::styled(line, style)))
            .collect()
    };
    let width = body.width as usize;
    let Some((id, route)) = step
        .spec
        .technology()
        .and_then(|id| Some((id, app.route(id)?)))
    else {
        let mut lines = paragraph(step.spec.why, width, theme.text());
        lines.push(Line::from(""));
        lines.extend(paragraph(
            "BASIC todavía no tiene lecciones de este paso. Apréndelo por tu cuenta y guarda aquí tus notas con «n». No cuenta en el avance del mapa.",
            width,
            theme.muted(),
        ));
        frame.render_widget(Paragraph::new(lines), body);
        return;
    };
    let mut rest = identity(frame, body, theme, id, |width| {
        paragraph(step.spec.why, width, theme.text())
    });
    if rest.height >= 4 {
        rest = take_top(rest, 1).1;
    }
    let (action, rest) = take_top(rest, 1);
    next_lesson(frame, action, step, theme);

    let modules: Vec<_> = step
        .spec
        .modules(route)
        .filter(|module| module.progress().1 > 0)
        .collect();
    if rest.height < 4 || modules.is_empty() {
        return;
    }
    let (_, rest) = take_top(rest, 1);
    let (title, rest) = take_top(rest, 1);
    frame.render_widget(
        Paragraph::new(justify(
            vec![Span::styled("QUÉ INCLUYE", theme.section())],
            vec![Span::styled(
                format!(
                    "{}/{} lecciones · {}",
                    step.lessons.0,
                    step.lessons.1,
                    percent(step.ratio())
                ),
                theme.faint(),
            )],
            width,
        )),
        title,
    );
    frame.render_widget(
        Paragraph::new(module_lines(
            &modules,
            width,
            rest.height as usize,
            logos::tint(id, theme),
            theme,
        )),
        rest,
    );
}

/// Franja con la lección que toca y la tecla que la abre.
fn next_lesson(frame: &mut Frame, area: Rect, step: &Step, theme: &Theme) {
    if step.next.is_some() {
        mouse::press(area, KeyCode::Char('c'));
    }
    let (left, right) = match step.next {
        Some(key) => (
            vec![
                Span::styled(format!(" {} ", glyph::PLAY), theme.accent()),
                Span::styled("sigue ", theme.muted()),
                Span::styled(
                    format!("{} {}", key.number(), key.spec().title),
                    theme.strong(),
                ),
            ],
            vec![pill("c", theme.bg, theme.primary)],
        ),
        None if step.done() => (
            vec![Span::styled(
                format!(" {} paso terminado", glyph::CHECK),
                theme.success(),
            )],
            Vec::new(),
        ),
        None => (
            vec![Span::styled(" sin lecciones todavía", theme.faint())],
            Vec::new(),
        ),
    };
    frame.render_widget(
        Paragraph::new(justify(left, right, area.width as usize)).style(theme.elevated()),
        area,
    );
}
