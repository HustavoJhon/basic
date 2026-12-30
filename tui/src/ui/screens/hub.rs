//! Aprender: el catálogo de tecnologías.
//!
//! Con espacio es una cuadrícula de logotipos; en terminales medianas usa
//! marcas compactas y en las pequeñas se convierte en una lista. Un logotipo
//! nunca se recorta: cambia de tamaño.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::route::Route;
use crate::technology::TechnologyId;
use crate::technology::library::Shelf;

use super::widgets::{page_header, relative_day, search_bar};
use crate::ui::UiState;
use crate::ui::components::{
    self, Row, empty_state, fit, fit_spans, justify, list, progress, take_bottom, take_top,
    text_width,
};
use crate::ui::logos::{self, Size};
use crate::ui::mouse::{self, Click};
use crate::ui::theme::{Theme, glyph};

/// Medidas de una ficha según el tamaño del logotipo.
struct Tile {
    size: Size,
    min_width: u16,
    height: u16,
}

const FULL: Tile = Tile {
    size: Size::Full,
    min_width: logos::FULL.0 + 4,
    height: logos::FULL.1 + 3,
};
const COMPACT: Tile = Tile {
    size: Size::Compact,
    min_width: logos::COMPACT.0 + 2,
    height: logos::COMPACT.1 + 3,
};
const GAP: u16 = 1;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let (filled, empty) = app.hub_groups();
    let documents: usize = app
        .catalog
        .iter()
        .filter(|document| app.library.technology_of(document.id).is_some())
        .count();
    let lessons: usize = app.routes.iter().map(|route| route.progress().1).sum();
    let separator = || Span::styled(format!(" {} ", glyph::SEP), theme.faint());
    let subtitle = vec![
        Span::styled(
            format!("{} tecnologías", app.library.shelves.len()),
            theme.muted(),
        ),
        separator(),
        Span::styled(format!("{lessons} lecciones"), theme.muted()),
        separator(),
        Span::styled(format!("{documents} documentos"), theme.muted()),
        separator(),
        Span::styled(
            format!("{} sin clasificar", app.catalog.len() - documents),
            theme.faint(),
        ),
    ];
    let right = vec![
        Span::styled("orden ", theme.faint()),
        Span::styled(app.hub.order.label(), theme.muted()),
    ];
    let body = page_header(frame, area, theme, "Aprender", subtitle, right);
    let (search, body) = take_top(body, 2);
    search_bar(
        frame,
        search,
        theme,
        &app.hub.query,
        app.search_mode,
        "Buscar una tecnología…",
        filled.len() + empty.len(),
    );

    if filled.is_empty() && empty.is_empty() {
        ui.hub_columns.set(1);
        empty_state(
            frame,
            body,
            theme,
            "Ninguna tecnología coincide",
            "Esc limpia la búsqueda; Ctrl+K busca en todo el vault.",
        );
        return;
    }

    // En 80×24 pesa más ver la cuadrícula que el pie.
    let two_rows = COMPACT.height * 2 + GAP;
    let grid_only = area.width >= 72 && (two_rows..two_rows + 3).contains(&body.height);
    let (body, detail_area) = if body.height >= 15 && !grid_only {
        take_bottom(body, 4)
    } else {
        (body, Rect { height: 0, ..body })
    };
    let selected = app.hub_selected();
    // Sin sitio para dos filas de fichas grandes, mejor las compactas.
    let tile = if area.width >= 110 && body.height >= FULL.height * 2 + GAP {
        Some(FULL)
    } else if area.width >= 72 && body.height >= two_rows {
        Some(COMPACT)
    } else {
        None
    };
    let hidden = match tile {
        Some(tile) => grid(frame, body, app, ui, theme, &tile, &filled, &empty),
        None => {
            ui.hub_columns.set(1);
            rows(frame, body, app, theme, &filled, &empty);
            0
        }
    };
    if grid_only && hidden > 0 && body.height > two_rows {
        let more = Rect::new(body.x, body.bottom() - 1, body.width, 1);
        frame.render_widget(
            Paragraph::new(Span::styled(format!("↓ {hidden} más"), theme.muted()))
                .alignment(Alignment::Right),
            more,
        );
    }
    if let Some(id) = selected {
        detail(frame, detail_area, app, theme, id, hidden);
    }
}

enum Block<'a> {
    Heading(&'static str),
    Tiles(&'a [TechnologyId]),
}

/// Dibuja la cuadrícula y devuelve cuántas tecnologías quedan por debajo.
#[allow(clippy::too_many_arguments)]
fn grid(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    ui: &UiState,
    theme: &Theme,
    tile: &Tile,
    filled: &[TechnologyId],
    empty: &[TechnologyId],
) -> usize {
    let columns = ((area.width + GAP) / (tile.min_width + GAP)).clamp(1, 6);
    ui.hub_columns.set(columns as usize);
    let usable = area.width - (columns - 1) * GAP;
    let (width, extra) = (usable / columns, usable % columns);

    let mut blocks: Vec<Block> = filled.chunks(columns as usize).map(Block::Tiles).collect();
    if !empty.is_empty() {
        blocks.push(Block::Heading("Sin contenido todavía"));
        blocks.extend(empty.chunks(columns as usize).map(Block::Tiles));
    }
    let height = |block: &Block| match block {
        Block::Heading(_) => 2,
        Block::Tiles(_) => tile.height + GAP,
    };
    let selected = app.hub_selected();
    let current = blocks
        .iter()
        .position(|block| matches!(block, Block::Tiles(ids) if ids.iter().any(|id| Some(*id) == selected)))
        .unwrap_or(0);
    // Se desplaza lo justo para que la fila elegida quepa entera.
    let mut start = 0;
    while start < current
        && blocks[start..=current].iter().map(height).sum::<u16>() > area.height + GAP
    {
        start += 1;
    }

    let mut y = area.y;
    let mut hidden = 0;
    for block in &blocks[start..] {
        let left = area.bottom().saturating_sub(y);
        match block {
            Block::Heading(title) => {
                // Un título sin fichas debajo no dice nada.
                if left > tile.height + 1 {
                    let line = Rect::new(area.x, y, area.width, 1);
                    components::section(frame, line, theme, title, "", false);
                }
            }
            Block::Tiles(ids) if left >= tile.height && hidden == 0 => {
                let mut x = area.x;
                for (index, id) in ids.iter().enumerate() {
                    let width = width + u16::from((index as u16) < extra);
                    let cell = Rect::new(x, y, width, tile.height);
                    x = cell.right() + GAP;
                    mouse::on(cell, Click::Technology(*id));
                    if let Some(shelf) = app.shelf(*id) {
                        card(
                            frame,
                            cell,
                            app,
                            theme,
                            shelf,
                            tile.size,
                            selected == Some(*id),
                        );
                    }
                }
            }
            Block::Tiles(ids) => hidden += ids.len(),
        }
        y = (y + height(block)).min(area.bottom());
    }
    hidden
}

/// Ficha: logotipo, nombre, cantidad y progreso.
#[allow(clippy::too_many_arguments)]
fn card(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    theme: &Theme,
    shelf: &Shelf,
    size: Size,
    selected: bool,
) {
    let background = if selected {
        theme.elevated
    } else if shelf.is_empty() {
        theme.bg
    } else {
        theme.surface
    };
    components::fill(frame, area, Style::default().bg(background));
    if selected {
        for y in area.y..area.bottom() {
            if let Some(cell) = frame.buffer_mut().cell_mut((area.x, y)) {
                cell.set_symbol(glyph::BAR).set_fg(theme.primary);
            }
        }
    }
    let inner = Rect {
        x: area.x + 2,
        width: area.width.saturating_sub(3),
        ..area
    };
    let (_, inner) = take_top(inner, 1);
    let (art, text) = take_bottom(inner, 2);
    // El logotipo se apoya en el nombre: todos comparten línea de base.
    let (_, height) = logos::measure(shelf.id, size);
    let art = Rect {
        y: art.y + art.height.saturating_sub(height).div_ceil(2),
        height: height.min(art.height),
        ..art
    };
    logos::draw(
        frame,
        art,
        theme,
        shelf.id,
        size,
        background,
        shelf.is_empty(),
    );

    let width = text.width as usize;
    let name_style = if selected {
        theme.accent_bold()
    } else if shelf.is_empty() {
        theme.muted()
    } else {
        theme.strong()
    };
    let mut name = vec![Span::styled(shelf.id.name(), name_style)];
    if shelf.favorite {
        name.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.warning),
        ));
    }
    let lines = if shelf.is_empty() {
        vec![
            Line::from(fit_spans(name, width)),
            Line::from(Span::styled(fit("sin documentos", width), theme.faint())),
        ]
    } else {
        let ratio = app.route(shelf.id).map_or(0.0, Route::ratio);
        let percent = format!(" {:>3.0}%", ratio * 100.0);
        let mut bar = progress(
            ratio,
            width.saturating_sub(text_width(&percent)),
            theme.green,
            theme,
        );
        bar.push(Span::styled(percent, theme.muted()));
        vec![
            justify(name, amount(app, shelf, width, theme), width),
            Line::from(bar),
        ]
    };
    frame.render_widget(Paragraph::new(lines), text);
}

/// Lecciones con contenido e indicador de práctica en Code Lab.
fn amount(app: &App, shelf: &Shelf, width: usize, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let room =
        width.saturating_sub(text_width(shelf.id.name()) + if shelf.favorite { 3 } else { 1 });
    if shelf.has_lab() {
        spans.push(Span::styled(
            format!("{}{} ", glyph::POINTER, shelf.exercises.len()),
            Style::default().fg(theme.aqua),
        ));
    }
    let lessons = app.route(shelf.id).map_or(0, |route| route.progress().1);
    if lessons == 0 {
        return spans;
    }
    let plural = if lessons == 1 { "ón" } else { "ones" };
    let long = format!("{lessons} lecci{plural}");
    let used = components::spans_width(&spans);
    let text = if used + text_width(&long) <= room {
        long
    } else {
        lessons.to_string()
    };
    spans.push(Span::styled(text, theme.faint()));
    spans
}

/// Lista para terminales estrechas, con la marca de cada tecnología.
fn rows(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    theme: &Theme,
    filled: &[TechnologyId],
    empty: &[TechnologyId],
) {
    let ids: Vec<TechnologyId> = filled.iter().chain(empty).copied().collect();
    let selected = app.hub_selected();
    let position = ids.iter().position(|id| Some(*id) == selected);
    let rows = ids
        .iter()
        .filter_map(|id| app.shelf(*id))
        .map(|shelf| technology_row(app, shelf, theme))
        .collect();
    list(frame, area, theme, rows, position, true);
}

/// Fila de una tecnología: marca, nombre, cantidad y progreso.
fn technology_row(app: &App, shelf: &Shelf, theme: &Theme) -> Row {
    let mut left = vec![
        logos::mark(shelf.id, theme, shelf.is_empty()),
        Span::raw("  "),
        Span::styled(
            shelf.id.name(),
            if shelf.is_empty() {
                theme.muted()
            } else {
                theme.text()
            },
        ),
    ];
    if shelf.favorite {
        left.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.warning),
        ));
    }
    let right = if shelf.is_empty() {
        vec![Span::styled("sin documentos ", theme.faint())]
    } else {
        let ratio = app.route(shelf.id).map_or(0.0, Route::ratio);
        let lessons = app.route(shelf.id).map_or(0, |route| route.progress().1);
        let mut right = Vec::new();
        if shelf.has_lab() {
            right.push(Span::styled(
                format!("{}{}  ", glyph::POINTER, shelf.exercises.len()),
                Style::default().fg(theme.aqua),
            ));
        }
        right.push(Span::styled(format!("{lessons:>3} lecc.  "), theme.faint()));
        right.extend(progress(ratio, 8, theme.green, theme));
        right.push(Span::styled(
            format!(" {:>3.0}% ", ratio * 100.0),
            theme.muted(),
        ));
        right
    };
    Row::new(left).right(right)
}

/// Pie con la descripción y el siguiente paso de la selección.
fn detail(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    theme: &Theme,
    id: TechnologyId,
    hidden: usize,
) {
    if area.height < 4 {
        return;
    }
    let width = area.width as usize;
    let more = if hidden > 0 {
        format!(" ↓ {hidden} más")
    } else {
        String::new()
    };
    let rule = glyph::HRULE.repeat(width.saturating_sub(text_width(&more)));
    let technology = id.get();
    let description = vec![
        Span::styled(
            technology.name,
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("  {}", technology.description), theme.muted()),
    ];
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(rule, theme.rule()),
                Span::styled(more, theme.muted()),
            ]),
            Line::from(fit_spans(description, width)),
            Line::from(fit_spans(facts(app, theme, id), width)),
            Line::from(fit_spans(actions(app, theme, id), width)),
        ]),
        area,
    );
}

/// Nivel, cantidad de contenido y última actividad.
fn facts(app: &App, theme: &Theme, id: TechnologyId) -> Vec<Span<'static>> {
    let (Some(route), Some(shelf)) = (app.route(id), app.shelf(id)) else {
        return Vec::new();
    };
    let (_, available) = route.progress();
    let total = route.lessons().count();
    let mut facts = vec![format!("nivel {}", route.mastery().label())];
    facts.push(if available == 0 {
        format!("{total} lecciones por documentar")
    } else {
        format!("{available} de {total} lecciones con contenido")
    });
    if shelf.documents > 0 {
        facts.push(format!("{} documentos", shelf.documents));
    }
    if let Some(at) = shelf.last_activity {
        facts.push(format!("última actividad {}", relative_day(at)));
    }
    let mut spans = Vec::new();
    for (index, fact) in facts.into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        }
        spans.push(Span::styled(fact, theme.muted()));
    }
    spans
}

/// Lo que se puede hacer ahora mismo con una tecnología.
pub fn actions(app: &App, theme: &Theme, id: TechnologyId) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if let Some(step) = app.next_step(id) {
        spans.push(Span::styled("c ", theme.key()));
        spans.push(Span::styled(
            if step.started {
                "continuar "
            } else {
                "empezar por "
            },
            theme.muted(),
        ));
        spans.push(Span::styled(fit(&step.title, 44), theme.text()));
    }
    if let Some(shelf) = app.shelf(id)
        && !shelf.exercises.is_empty()
    {
        if !spans.is_empty() {
            spans.push(Span::styled(format!("  {}  ", glyph::SEP), theme.faint()));
        }
        spans.push(Span::styled("x ", theme.key()));
        spans.push(Span::styled(
            format!(
                "practicar en Code Lab ({}/{})",
                shelf.exercises_done(),
                shelf.exercises.len()
            ),
            Style::default().fg(theme.aqua),
        ));
    }
    if spans.is_empty() {
        spans.push(Span::styled("n ", theme.key()));
        spans.push(Span::styled(
            "crear la primera nota de esta tecnología",
            theme.muted(),
        ));
    }
    spans
}
