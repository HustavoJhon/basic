//! Marco de la aplicación: barra superior, barra de estado y ventanas
//! superpuestas (ayuda, menú de acciones, búsqueda, confirmaciones).

use chrono::{Datelike, Local};
use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

use crate::app::study::LinkPicker;
use crate::app::{App, PomodoroPhase, Prompt, QuickTarget, Screen, format_clock};

use super::components::{
    self, Breakpoint, Row, fit, fit_spans, justify, modal, pill, spans_width, text_width, wrap,
};
use super::keymap::{self, LEADER, SECTIONS};
use super::logos;
use super::mouse::{self, Click};
use super::theme::{Theme, glyph};
use super::{ConfirmAction, PaletteState, Severity, UiState};

const WEEKDAYS: [&str; 7] = ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"];
const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// Fecha corta en español: `dom 29 nov`.
pub fn short_date() -> String {
    let today = Local::now().date_naive();
    format!(
        "{} {} {}",
        WEEKDAYS[today.weekday().num_days_from_monday() as usize],
        today.day(),
        MONTHS[today.month0() as usize]
    )
}

/// Barra superior: marca, secciones e indicadores discretos.
pub fn top_bar(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    components::fill(frame, area, theme.bar());
    let width = area.width as usize;
    let breakpoint = Breakpoint::of(area.width);
    let active = keymap::section_index(app.screen);

    let mut left = vec![
        Span::styled(
            format!(" {} ", glyph::BRAND),
            theme.fg(theme.warning).add_modifier(Modifier::BOLD),
        ),
        Span::styled("basic ", theme.strong()),
        Span::styled(format!("{} ", glyph::VRULE), theme.rule()),
    ];
    for (index, (_, label)) in SECTIONS.iter().enumerate() {
        let number = (index + 1).to_string();
        if index == active {
            left.push(pill(&format!("{number} {label}"), theme.bg, theme.primary));
        } else if breakpoint == Breakpoint::Tiny {
            continue;
        } else if area.width >= 80 {
            left.push(Span::styled(format!(" {number} "), theme.faint()));
            left.push(Span::styled(format!("{label} "), theme.muted()));
        } else {
            left.push(Span::styled(format!(" {number} "), theme.faint()));
        }
    }

    let mut right = Vec::new();
    if app.pomodoro.session_id.is_some() || app.pomodoro.running {
        let color = match (app.pomodoro.running, app.pomodoro.phase) {
            (false, _) => theme.muted,
            (true, PomodoroPhase::Focus) => theme.blue,
            (true, _) => theme.green,
        };
        let symbol = if app.pomodoro.running {
            glyph::DOT
        } else {
            glyph::PAUSE
        };
        right.push(Span::styled(
            format!("{symbol} "),
            Style::default().fg(color),
        ));
        right.push(Span::styled(
            format!("{}  ", format_clock(app.pomodoro.remaining_seconds)),
            theme.text(),
        ));
    }
    let due = app.stats.due + app.code_lab.stats.concepts_due as i64;
    if due > 0 && breakpoint.at_least(Breakpoint::Minimal) {
        right.push(Span::styled(
            format!("{} {due}  ", glyph::REVIEW),
            Style::default().fg(theme.purple),
        ));
    }
    if breakpoint.at_least(Breakpoint::Compact) {
        right.push(Span::styled(format!("{} ", short_date()), theme.muted()));
    }

    // Si no cabe todo, los indicadores ceden antes que la navegación.
    while spans_width(&left) + spans_width(&right) > width && !right.is_empty() {
        right.remove(right.len() - 1);
    }
    frame.render_widget(
        Paragraph::new(justify(left, right, width)).style(theme.bar()),
        area,
    );

    mouse::text(frame, area, "basic", Click::Go(Screen::Dashboard));
    for (index, (screen, label)) in SECTIONS.iter().enumerate() {
        let number = (index + 1).to_string();
        let text = if index == active || area.width >= 80 {
            format!(" {number} {label} ")
        } else {
            format!(" {number} ")
        };
        mouse::text(frame, area, &text, Click::Go(*screen));
    }
    let clock = format_clock(app.pomodoro.remaining_seconds);
    mouse::text(frame, area, &clock, Click::Go(Screen::Pomodoro));
    let due = format!("{} {due}", glyph::REVIEW);
    mouse::text(frame, area, &due, Click::Go(Screen::Review));
}

/// Barra de estado: modo, aviso y acciones contextuales.
pub fn status_bar(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    components::fill(frame, area, theme.bar());
    let width = area.width as usize;

    let (mode, mode_bg) = if app.search_mode {
        ("BUSCAR", theme.blue)
    } else if app.screen == Screen::Exercise && ui.editing {
        ("EDITAR", theme.aqua)
    } else if app.typing_active() {
        ("ESCRIBIR", theme.aqua)
    } else {
        (keymap::mode_label(app.screen), theme.primary)
    };
    let mut left = vec![pill(mode, theme.bg, mode_bg), Span::raw(" ")];

    if let Some(notice) = ui.notice.as_ref().filter(|notice| notice.fresh()) {
        let (symbol, color) = match notice.severity {
            Severity::Info => (glyph::SEP, theme.muted),
            Severity::Success => (glyph::CHECK, theme.green),
            Severity::Warning => ("!", theme.warning),
            Severity::Error => (glyph::CROSS, theme.red),
        };
        left.push(Span::styled(
            format!("{symbol} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
        let text_color = if notice.severity == Severity::Info {
            theme.muted
        } else {
            theme.fg
        };
        left.push(Span::styled(
            notice.text.clone(),
            Style::default().fg(text_color),
        ));
    } else if Breakpoint::of(area.width) == Breakpoint::Tiny {
        left.push(Span::styled(
            "ventana estrecha: amplíala a 80+ columnas",
            Style::default().fg(theme.warning),
        ));
    } else if let Some(context) = context_line(app) {
        left.push(Span::styled(context, theme.faint()));
    }

    // Las acciones ocupan lo que deje libre el aviso, con un mínimo.
    let help = components::Hint::new("?", "ayuda");
    let left_width = spans_width(&left).min(width * 3 / 5);
    let available = width.saturating_sub(left_width + help.width() + 5);
    let hints = keymap::context_hints(app, ui);
    let mut right = components::hints_line(&hints, available, theme);
    // Durante la mecanografía «?» es una letra más, no abre la ayuda.
    if !app.typing_active() {
        if !right.is_empty() {
            right.push(Span::styled("   ", theme.muted()));
        }
        right.extend(help.spans(theme));
    }
    right.push(Span::raw(" "));
    frame.render_widget(
        Paragraph::new(justify(left, right, width)).style(theme.bar()),
        area,
    );
    mouse::hints(frame, area, &hints);
    if !app.typing_active() {
        mouse::hints(frame, area, &[help]);
    }
}

/// Contexto discreto para la barra de estado cuando no hay avisos.
fn context_line(app: &App) -> Option<String> {
    match app.screen {
        Screen::Reader => app
            .reader
            .as_ref()
            .map(|reader| reader.document.path.clone()),
        Screen::Exercise => app.code_lab.workspace.as_ref().map(|workspace| {
            format!(
                "{} {} {}",
                workspace.exercise.topic,
                glyph::SEP,
                workspace.exercise.language
            )
        }),
        Screen::Technology(id) => Some(format!("Aprender {} {id}", glyph::ARROW)),
        Screen::Study(key) => Some(format!(
            "Aprender {0} {1} {0} {2}",
            glyph::ARROW,
            key.technology,
            key.number()
        )),
        Screen::Documents => Some(format!(
            "{} documentos {} {}",
            app.documents.len(),
            glyph::SEP,
            app.explore_filter.label()
        )),
        _ => None,
    }
}

/// Aviso para terminales diminutas.
pub fn too_small(frame: &mut Frame, area: Rect, theme: &Theme) {
    let lines = vec![
        Line::from(Span::styled(
            format!("{} basic", glyph::BRAND),
            theme.accent_bold(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "La ventana es demasiado pequeña.",
            theme.text(),
        )),
        Line::from(Span::styled(
            format!("{}×{} · mínimo 40×12", area.width, area.height),
            theme.muted(),
        )),
    ];
    let height = 4.min(area.height);
    let y = area.y + area.height.saturating_sub(height) / 2;
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center),
        Rect::new(area.x, y, area.width, height),
    );
}

/// Ayuda contextual: primero esta pantalla, después lo global.
pub fn help(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let groups = keymap::help_groups(app, ui);
    let two_columns = area.width >= 96;
    let width = if two_columns {
        area.width.saturating_sub(8).min(100)
    } else {
        area.width.saturating_sub(4).min(64)
    };
    let column_width = if two_columns {
        (width.saturating_sub(4) / 2) as usize
    } else {
        width.saturating_sub(4) as usize
    };
    let key_width = 12;
    let render_group = |title: &str, hints: &[components::Hint]| -> Vec<Line<'static>> {
        let mut lines = vec![Line::from(Span::styled(
            title.to_uppercase(),
            theme.section_focused(),
        ))];
        for hint in hints {
            lines.push(Line::from(vec![
                Span::styled(components::pad(hint.key, key_width), theme.key()),
                Span::styled(
                    fit(hint.label, column_width.saturating_sub(key_width)),
                    theme.muted(),
                ),
            ]));
        }
        lines.push(Line::from(""));
        lines
    };
    let (left, right): (Vec<Line>, Vec<Line>) = if two_columns {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for (index, (title, hints)) in groups.iter().enumerate() {
            if index == 0 {
                left.extend(render_group(title, hints));
            } else {
                right.extend(render_group(title, hints));
            }
        }
        (left, right)
    } else {
        (
            groups
                .iter()
                .flat_map(|(title, hints)| render_group(title, hints))
                .collect(),
            Vec::new(),
        )
    };
    let content_height = left.len().max(right.len()) as u16 + 2;
    let inner = modal(
        frame,
        area,
        theme,
        "Ayuda",
        width,
        (content_height + 2).min(area.height.saturating_sub(2)),
    );
    let (body, footer) = components::take_bottom(inner, 1);
    let body = components::inset(body, 1, 0);
    let body = Rect {
        y: body.y + 1,
        height: body.height.saturating_sub(1),
        ..body
    };
    if two_columns {
        let (left_area, right_area) = components::split_columns(body, 50, 2);
        frame.render_widget(Paragraph::new(left), left_area);
        frame.render_widget(Paragraph::new(right), right_area);
    } else {
        frame.render_widget(Paragraph::new(left), body);
    }
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Esc o ? para cerrar",
            theme.faint(),
        )))
        .alignment(Alignment::Right),
        footer,
    );
}

/// Menú de acciones estilo which-key, anclado sobre la barra de estado.
pub fn leader(frame: &mut Frame, body: Rect, theme: &Theme) {
    let columns = if body.width >= 110 {
        3
    } else if body.width >= 70 {
        2
    } else {
        1
    };
    let per_column = LEADER.len().div_ceil(columns);
    let height = (per_column as u16 + 3).min(body.height);
    let area = Rect {
        y: body.bottom().saturating_sub(height),
        height,
        ..body
    };
    frame.render_widget(Clear, area);
    components::fill(frame, area, theme.elevated());
    components::hrule(frame, area, theme);
    let inner = components::inset(
        Rect {
            y: area.y + 1,
            height: area.height.saturating_sub(1),
            ..area
        },
        2,
        0,
    );
    mouse::cover(frame.area(), area);
    let (header, list) = components::take_top(inner, 1);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("ACCIONES", theme.section_focused()),
            Span::styled("   pulsa una tecla · Esc para cerrar", theme.faint()),
        ])),
        header,
    );
    let column_width = list.width / columns as u16;
    for (column, chunk) in LEADER.chunks(per_column).enumerate() {
        let lines: Vec<Line> = chunk
            .iter()
            .map(|(key, label, _)| {
                Line::from(vec![
                    Span::styled(format!("{key}"), theme.accent_bold()),
                    Span::styled(format!("  {} ", glyph::ARROW), theme.faint()),
                    Span::styled(
                        fit(label, column_width.saturating_sub(6) as usize),
                        theme.text(),
                    ),
                ])
            })
            .collect();
        let place = Rect {
            x: list.x + column_width * column as u16,
            width: column_width,
            ..list
        };
        for (row, (key, _, _)) in chunk.iter().enumerate() {
            let line = Rect {
                y: place.y + row as u16,
                height: 1,
                ..place
            };
            mouse::press(line.intersection(list), KeyCode::Char(*key));
        }
        frame.render_widget(Paragraph::new(lines), place);
    }
}

/// Búsqueda global: pantallas, notas, lecciones y ejercicios.
pub fn palette(frame: &mut Frame, area: Rect, palette: &PaletteState, theme: &Theme) {
    let width = area.width.saturating_sub(6).min(84);
    let height = area.height.saturating_sub(6).min(22);
    let popup = Rect {
        y: area.y + (area.height.saturating_sub(height)) / 4,
        ..components::centered(width, height, area)
    };
    let inner = modal(frame, popup, theme, "Buscar", width, height);
    let (input, rest) = components::take_top(inner, 1);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{} ", glyph::ARROW), theme.accent_bold()),
            if palette.query.is_empty() {
                Span::styled("notas, lecciones, ejercicios o pantallas…", theme.faint())
            } else {
                Span::styled(palette.query.clone(), theme.strong())
            },
            Span::styled("▏", theme.accent()),
        ])),
        input,
    );
    let (rule, rest) = components::take_top(rest, 1);
    components::hrule(frame, rule, theme);
    let (list_area, footer) = components::take_bottom(rest, 1);
    if palette.results.is_empty() {
        components::empty_state(
            frame,
            list_area,
            theme,
            "Sin resultados",
            "Prueba con menos letras o con otra palabra.",
        );
    } else {
        let rows = palette
            .results
            .iter()
            .map(|result| {
                let (symbol, color) = match result.target {
                    QuickTarget::Screen(_) => (glyph::BRAND, theme.primary),
                    QuickTarget::Technology(id) => ("■", logos::tint(id, theme)),
                    QuickTarget::Document(_) => ("▪", theme.muted),
                    QuickTarget::Study(_) => (glyph::RING, theme.blue),
                    QuickTarget::Lesson(_) => (glyph::LOCK, theme.blue),
                    QuickTarget::Exercise(_) => (glyph::POINTER, theme.aqua),
                };
                Row::new(vec![
                    Span::styled(format!("{symbol} "), Style::default().fg(color)),
                    Span::styled(result.title.clone(), theme.text()),
                ])
                .right(vec![Span::styled(
                    format!("{} ", result.detail),
                    theme.faint(),
                )])
            })
            .collect();
        components::list(frame, list_area, theme, rows, Some(palette.selected), true);
    }
    frame.render_widget(
        Paragraph::new(Line::from(components::hints_line(
            &[
                components::Hint::new("↑↓", "mover"),
                components::Hint::new("Enter", "abrir"),
                components::Hint::new("Esc", "cerrar"),
            ],
            footer.width as usize,
            theme,
        )))
        .alignment(Alignment::Right),
        footer,
    );
    mouse::hints(
        frame,
        footer,
        &[
            components::Hint::new("Enter", "abrir"),
            components::Hint::new("Esc", "cerrar"),
        ],
    );
}

/// Selector de lección o de documento para una asociación manual.
pub fn link_picker(frame: &mut Frame, area: Rect, picker: &LinkPicker, theme: &Theme) {
    let width = area.width.saturating_sub(6).min(84);
    let height = area.height.saturating_sub(6).min(22);
    let title = fit(&picker.title, width.saturating_sub(6) as usize);
    let inner = modal(frame, area, theme, &title, width, height);
    let (input, rest) = components::take_top(inner, 1);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{} ", glyph::ARROW), theme.accent_bold()),
            if picker.query.is_empty() {
                Span::styled("escribe para filtrar…", theme.faint())
            } else {
                Span::styled(picker.query.clone(), theme.strong())
            },
            Span::styled("▏", theme.accent()),
        ])),
        input,
    );
    let (rule, rest) = components::take_top(rest, 1);
    components::hrule(frame, rule, theme);
    let (list_area, footer) = components::take_bottom(rest, 1);
    let rows: Vec<Row> = picker
        .visible()
        .into_iter()
        .map(|option| {
            Row::new(vec![Span::styled(option.label.clone(), theme.text())]).right(vec![
                Span::styled(format!("{} ", option.detail), theme.faint()),
            ])
        })
        .collect();
    if rows.is_empty() {
        components::empty_state(
            frame,
            list_area,
            theme,
            "Sin resultados",
            "Prueba con otra palabra.",
        );
    } else {
        components::list(frame, list_area, theme, rows, Some(picker.selected), true);
    }
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Solo cambia la ruta: el archivo no se modifica.",
            theme.faint(),
        ))),
        footer,
    );
}

/// Confirmación para acciones destructivas.
pub fn confirm(
    frame: &mut Frame,
    area: Rect,
    action: ConfirmAction,
    app: &App,
    ui: &UiState,
    theme: &Theme,
) {
    let width = area.width.saturating_sub(4).min(60);
    let message = wrap(&action.message(app, ui), width.saturating_sub(4) as usize);
    let height = message.len() as u16 + 6;
    let inner = modal(frame, area, theme, action.title(), width, height);
    let mut lines = vec![Line::from("")];
    lines.extend(
        message
            .into_iter()
            .map(|line| Line::from(Span::styled(line, theme.text()))),
    );
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Enter", theme.key()),
        Span::styled(" confirmar    ", theme.muted()),
        Span::styled("Esc", theme.key()),
        Span::styled(" cancelar", theme.muted()),
    ]));
    frame.render_widget(Paragraph::new(lines), inner);
    mouse::hints(
        frame,
        inner,
        &[
            components::Hint::new("Enter", "confirmar"),
            components::Hint::new("Esc", "cancelar"),
        ],
    );
}

/// Ventana para escribir la ruta de una nota nueva.
pub fn prompt(frame: &mut Frame, area: Rect, prompt: &Prompt, theme: &Theme) {
    let width = area.width.saturating_sub(6).min(80);
    let title = prompt.title.split(" (").next().unwrap_or(prompt.title);
    let inner = modal(frame, area, theme, title, width, 6);
    let field_width = inner.width as usize;
    let input = format!(" {}", prompt.input);
    let shown = if text_width(&input) + 2 > field_width {
        // Muestra el final de la ruta, que es lo que se está escribiendo.
        let skip = text_width(&input) + 2 - field_width;
        format!("…{}", input.chars().skip(skip + 1).collect::<String>())
    } else {
        input
    };
    let lines = vec![
        Line::from(""),
        Line::from(fit_spans(
            vec![
                Span::styled(shown, Style::default().fg(theme.fg).bg(theme.surface)),
                Span::styled("▏", Style::default().fg(theme.primary).bg(theme.surface)),
            ],
            field_width,
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Enter", theme.key()),
            Span::styled(" crear    ", theme.muted()),
            Span::styled("Esc", theme.key()),
            Span::styled(" cancelar    ", theme.muted()),
            Span::styled("ruta relativa al vault, .md opcional", theme.faint()),
        ]),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
    // Un clic fuera no debe perder lo escrito.
    mouse::on(area, Click::Nothing);
    mouse::hints(
        frame,
        inner,
        &[
            components::Hint::new("Enter", "crear"),
            components::Hint::new("Esc", "cancelar"),
        ],
    );
}
