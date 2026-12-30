//! Aprender: el catálogo de tecnologías.
//!
//! Con espacio, todas las tecnologías a la izquierda y la ficha de la elegida
//! a la derecha: su logotipo, el avance por módulos y qué toca ahora. En
//! terminales medianas la ficha se reduce a un pie, y en las pequeñas la
//! cuadrícula se convierte en una lista. Un logotipo nunca se recorta: cambia
//! de tamaño.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::route::{Module, Route};
use crate::technology::TechnologyId;
use crate::technology::library::Shelf;

use super::widgets::{page_header, relative_day, search_bar, state_badge};
use crate::ui::UiState;
use crate::ui::components::{
    self, Row, empty_state, fit, fit_spans, gauge, inset, justify, list, pill, progress,
    take_bottom, take_left, take_top, text_width, wrap,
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
/// Ancho de la pantalla y alto libre a partir de los que cabe la ficha.
const PANEL_FROM: (u16, u16) = (114, 24);

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let (filled, empty) = app.hub_groups();
    let documents: usize = app
        .catalog
        .iter()
        .filter(|document| app.library.technology_of(document.id).is_some())
        .count();
    let (done, lessons) = app
        .routes
        .iter()
        .map(Route::progress)
        .fold((0, 0), |sum, (done, total)| (sum.0 + done, sum.1 + total));
    let separator = || Span::styled(format!(" {} ", glyph::SEP), theme.faint());
    let subtitle = vec![
        Span::styled(
            format!("{} tecnologías", app.library.shelves.len()),
            theme.muted(),
        ),
        separator(),
        Span::styled(format!("{done}/{lessons} lecciones"), theme.muted()),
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

    if area.width >= PANEL_FROM.0 && body.height >= PANEL_FROM.1 {
        let width = (body.width / 3).clamp(44, 54);
        let (left, panel) = take_left(body, body.width - width);
        let left = Rect {
            width: left.width - 2,
            ..left
        };
        let hidden = grid(frame, left, app, ui, theme, &COMPACT, &filled, &empty);
        if hidden > 0 {
            more_below(frame, left, hidden, theme);
        }
        if let Some(id) = app.hub_selected() {
            profile(frame, panel, app, theme, id);
        }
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
        more_below(frame, body, hidden, theme);
    }
    if let Some(id) = selected {
        detail(frame, detail_area, app, theme, id, hidden);
    }
}

/// Avisa, en la última fila, de las tecnologías que no caben.
fn more_below(frame: &mut Frame, area: Rect, hidden: usize, theme: &Theme) {
    let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
    frame.render_widget(
        Paragraph::new(Span::styled(format!("↓ {hidden} más"), theme.muted()))
            .alignment(Alignment::Right),
        line,
    );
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
    // Si sobra alto, las fichas respiran en vez de dejar un hueco abajo.
    let rows = blocks
        .iter()
        .filter(|block| matches!(block, Block::Tiles(_)))
        .count() as u16;
    let used = rows * (tile.height + GAP) + 2 * (blocks.len() as u16 - rows);
    let spare = (area.height + GAP).saturating_sub(used) / rows.max(1);
    // Si no caben todas, se quita el margen de arriba cuando así entra una
    // fila más.
    let fits = |height: u16| (area.height + GAP) / (height + GAP);
    let tight = used > area.height + GAP && fits(tile.height - 1) > fits(tile.height);
    let tile_height = tile.height + spare.min(2) - u16::from(tight);
    let height = |block: &Block| match block {
        Block::Heading(_) => 2,
        Block::Tiles(_) => tile_height + GAP,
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
                if left > tile_height + 1 {
                    let line = Rect::new(area.x, y, area.width, 1);
                    components::section(frame, line, theme, title, "", false);
                }
            }
            Block::Tiles(ids) if left >= tile_height && hidden == 0 => {
                let mut x = area.x;
                for (index, id) in ids.iter().enumerate() {
                    let width = width + u16::from((index as u16) < extra);
                    let cell = Rect::new(x, y, width, tile_height);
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
    let tint = logos::tint(shelf.id, theme);
    components::fill(frame, area, Style::default().bg(background));
    if selected {
        for y in area.y..area.bottom() {
            if let Some(cell) = frame.buffer_mut().cell_mut((area.x, y)) {
                cell.set_symbol(glyph::BAR).set_fg(tint);
            }
        }
    }
    let inner = Rect {
        x: area.x + 2,
        width: area.width.saturating_sub(3),
        ..area
    };
    let margin = u16::from(area.height > logos::measure(shelf.id, size).1 + 2);
    let (_, inner) = take_top(inner, margin);
    let (art, text) = take_bottom(inner, 2);
    let (width, height) = logos::measure(shelf.id, size);
    // El más ancho puede ocupar los márgenes, salvo la barra de selección.
    let art = if width > art.width {
        Rect {
            x: area.x + 1,
            width: area.width - 1,
            ..art
        }
    } else {
        art
    };
    let art = Rect {
        x: art.x + art.width.saturating_sub(width) / 2,
        y: art.y + art.height.saturating_sub(height).div_ceil(2),
        width: width.min(art.width),
        height: height.min(art.height),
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
        let route = app.route(shelf.id);
        let ratio = route.map_or(0.0, Route::ratio);
        let (done, total) = route.map_or((0, 0), Route::progress);
        let (percent, style) = if ratio >= 1.0 {
            (format!("    {}", glyph::CHECK), theme.success())
        } else if ratio > 0.0 {
            (format!(" {:>3.0}%", ratio * 100.0), theme.text())
        } else {
            ("    —".to_string(), theme.faint())
        };
        let mut bar = gauge(
            ratio,
            width.saturating_sub(text_width(&percent)),
            tint,
            theme,
        );
        bar.push(Span::styled(percent, style));
        vec![
            justify(
                name,
                vec![Span::styled(format!("{done}/{total}"), theme.muted())],
                width,
            ),
            Line::from(bar),
        ]
    };
    frame.render_widget(Paragraph::new(lines), text);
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

/// Ficha de la tecnología elegida: qué es, cuánto llevas, por dónde va cada
/// módulo y las acciones, que quedan siempre abajo.
fn profile(frame: &mut Frame, area: Rect, app: &App, theme: &Theme, id: TechnologyId) {
    let (Some(route), Some(shelf)) = (app.route(id), app.shelf(id)) else {
        return;
    };
    let tint = logos::tint(id, theme);
    components::fill(frame, area, theme.surface());
    for y in area.top()..area.bottom() {
        if let Some(cell) = frame.buffer_mut().cell_mut((area.x, y)) {
            cell.set_symbol(glyph::BAR).set_fg(tint);
        }
    }
    mouse::press(area, KeyCode::Enter);
    let mut inner = inset(area, 3, 1);

    let step = app.next_step(id);
    let mut actions: Vec<(KeyCode, Line)> = Vec::new();
    let mut action = |key: char, verb: &str, what: String, main: bool| {
        let key = if key == '\n' {
            KeyCode::Enter
        } else {
            KeyCode::Char(key)
        };
        let name = match key {
            KeyCode::Char(key) => key.to_string(),
            _ => "Enter".to_string(),
        };
        let color = if main { theme.primary } else { theme.muted };
        let room = (inner.width as usize).saturating_sub(text_width(&name) + text_width(verb) + 5);
        actions.push((
            key,
            Line::from(vec![
                pill(&name, theme.bg, color),
                Span::styled(format!(" {verb} "), theme.muted()),
                Span::styled(fit(&what, room), theme.text()),
            ]),
        ));
    };
    if let Some(step) = &step {
        let verb = if step.started { "continuar" } else { "empezar" };
        action('c', verb, step.title.clone(), true);
    }
    if !shelf.exercises.is_empty() {
        let count = format!("{}/{}", shelf.exercises_done(), shelf.exercises.len());
        action('x', "practicar", count, false);
    }
    if shelf.is_empty() {
        action('n', "crear", "la primera nota".to_string(), true);
    }
    action('\n', "ver", "la ruta completa".to_string(), false);

    let (top, bottom) = take_bottom(inner, actions.len() as u16 + 1);
    inner = top;
    for (index, (key, line)) in actions.into_iter().enumerate() {
        let row = Rect::new(bottom.x, bottom.y + 1 + index as u16, bottom.width, 1);
        frame.render_widget(Paragraph::new(line), row);
        mouse::press(row, key);
    }

    let modules = route.modules.len();
    // El logotipo solo si no quita sitio a los módulos.
    if inner.height as usize >= logos::FULL.1 as usize + 8 + modules.min(10) {
        let (art, rest) = take_top(inner, logos::FULL.1 + 1);
        let (width, height) = logos::measure(id, Size::Full);
        let art = Rect {
            x: art.x + art.width.saturating_sub(width) / 2,
            y: art.y + (logos::FULL.1 - height) / 2,
            width,
            height,
        };
        logos::draw(
            frame,
            art,
            theme,
            id,
            Size::Full,
            theme.surface,
            shelf.is_empty(),
        );
        inner = rest;
    }

    let width = inner.width as usize;
    let technology = id.get();
    let (done, available) = route.progress();
    let mut name = vec![Span::styled(technology.name, theme.title())];
    if shelf.favorite {
        name.push(Span::styled(
            format!(" {}", glyph::STAR),
            theme.fg(theme.warning),
        ));
    }
    let mastery = vec![Span::styled(route.mastery().label(), theme.fg(tint))];
    let mut lines = vec![justify(name, mastery, width)];
    for line in wrap(technology.description, width).into_iter().take(2) {
        lines.push(Line::from(Span::styled(line, theme.muted())));
    }
    lines.push(Line::from(""));
    let count = format!("  {done}/{available} lecciones");
    let mut bar = gauge(
        route.ratio(),
        width.saturating_sub(text_width(&count)),
        tint,
        theme,
    );
    bar.push(Span::styled(count, theme.muted()));
    lines.push(Line::from(bar));
    if let Some(at) = shelf.last_activity {
        lines.push(Line::from(Span::styled(
            format!("última actividad {}", relative_day(at)),
            theme.faint(),
        )));
    }
    lines.push(Line::from(""));

    let current = app
        .route(id)
        .and_then(Route::next)
        .map(|lesson| lesson.key.module_index());
    let room = (inner.height as usize).saturating_sub(lines.len());
    // Con más módulos que filas, se ven los que rodean al actual.
    let shown = if modules > room {
        room.saturating_sub(1)
    } else {
        modules
    };
    let start = current
        .unwrap_or(0)
        .saturating_sub(shown / 2)
        .min(modules - shown);
    for (index, module) in route.modules.iter().enumerate().skip(start).take(shown) {
        lines.push(module_line(
            module,
            current == Some(index),
            width,
            tint,
            theme,
        ));
    }
    if shown < modules && room > 0 {
        lines.push(Line::from(Span::styled(
            format!("  y {} módulos más", modules - shown),
            theme.faint(),
        )));
    }
    // Lo que sobre enseña qué hay dentro del módulo por el que vas.
    let room = (inner.height as usize).saturating_sub(lines.len());
    if let Some(module) = current.map(|index| &route.modules[index])
        && room >= 5
    {
        let next = route.next().map(|lesson| lesson.key);
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(module.spec.title, theme.fg(tint))));
        for lesson in module.lessons.iter().take(room - 2) {
            let style = if next == Some(lesson.key) {
                theme.strong()
            } else {
                theme.muted()
            };
            lines.push(Line::from(vec![
                state_badge(lesson.state, theme),
                Span::raw(" "),
                Span::styled(fit(lesson.key.spec().title, width.saturating_sub(2)), style),
            ]));
        }
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Estado, nombre y lecciones completadas de un módulo.
fn module_line(
    module: &Module,
    current: bool,
    width: usize,
    tint: Color,
    theme: &Theme,
) -> Line<'static> {
    let (done, total) = module.progress();
    let (symbol, mark, style) = if total > 0 && done == total {
        (glyph::CHECK, theme.success(), theme.muted())
    } else if current {
        (glyph::POINTER, theme.fg(tint), theme.strong())
    } else if module.locked() || total == 0 {
        (glyph::LOCK, theme.faint(), theme.faint())
    } else if done > 0 {
        (glyph::HALF, theme.fg(tint), theme.text())
    } else {
        (glyph::RING, theme.faint(), theme.text())
    };
    let count = if total == 0 {
        "—".to_string()
    } else {
        format!("{done}/{total}")
    };
    justify(
        vec![
            Span::styled(format!("{symbol} "), mark),
            Span::styled(fit(module.spec.title, width.saturating_sub(10)), style),
        ],
        vec![Span::styled(count, theme.faint())],
        width,
    )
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
