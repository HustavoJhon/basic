//! Explorar: búsqueda destacada, categorías, lista de documentos y vista
//! previa. Se reduce de tres columnas a una según el ancho.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, ExploreFilter};
use crate::domain::Document;

use super::widgets::{learning_badge, page_header, relative_day};
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, Row, empty_state, fit, list, pad, section, split_columns, take_top, wrap,
};
use crate::ui::input::explore_filters;
use crate::ui::theme::{Theme, glyph};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let breakpoint = Breakpoint::of(area.width);
    let subtitle = vec![
        Span::styled(format!("{} documentos", app.stats.total), theme.muted()),
        Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
        Span::styled(
            format!("{} en curso", app.stats.in_progress),
            Style::default().fg(theme.blue),
        ),
        Span::styled(format!(" {} ", glyph::SEP), theme.faint()),
        Span::styled(format!("{} pendientes", app.stats.pending), theme.muted()),
    ];
    let body = page_header(frame, area, theme, "Explorar", subtitle, Vec::new());
    let (search, body) = take_top(body, 2);
    search_bar(
        frame,
        Rect {
            height: 1,
            ..search
        },
        app,
        theme,
    );

    let show_sidebar = breakpoint.at_least(Breakpoint::Compact);
    let show_preview = area.width >= 120;
    let (sidebar, rest) = if show_sidebar {
        let width = if breakpoint == Breakpoint::Full {
            26
        } else {
            22
        };
        let sidebar = Rect { width, ..body };
        let rest = Rect {
            x: body.x + width + 3,
            width: body.width.saturating_sub(width + 3),
            ..body
        };
        (Some(sidebar), rest)
    } else {
        (None, body)
    };
    if let Some(sidebar) = sidebar {
        categories(frame, sidebar, app, ui, theme);
        components::vrule(
            frame,
            Rect {
                x: sidebar.right() + 1,
                width: 1,
                ..sidebar
            },
            theme,
        );
    } else if ui.explore_sidebar {
        categories(frame, rest, app, ui, theme);
        return;
    }

    let (list_area, preview_area) = if show_preview {
        let (left, right) = split_columns(rest, 56, 4);
        (left, Some(right))
    } else {
        (rest, None)
    };
    let meta = format!("{} · {}", app.documents.len(), app.explore_filter.label());
    let list_body = section(
        frame,
        list_area,
        theme,
        "Documentos",
        &meta,
        !ui.explore_sidebar && !app.search_mode,
    );
    document_list(frame, list_body, app, theme, !ui.explore_sidebar);
    if let Some(preview_area) = preview_area {
        preview(frame, preview_area, app.selected_document(), theme);
    }
}

fn search_bar(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let active = app.search_mode;
    let background = if active {
        theme.elevated
    } else {
        theme.surface
    };
    components::fill(frame, area, Style::default().bg(background));
    let mut spans = vec![Span::styled(
        " / ",
        Style::default()
            .fg(if active { theme.primary } else { theme.muted })
            .add_modifier(Modifier::BOLD),
    )];
    if app.query.is_empty() && !active {
        spans.push(Span::styled(
            "Buscar por título, contenido, ruta o código…",
            theme.faint(),
        ));
    } else {
        spans.push(Span::styled(app.query.clone(), theme.strong()));
        if active {
            spans.push(Span::styled("▏", theme.accent()));
        }
    }
    let right = if app.query.is_empty() {
        vec![Span::styled("pulsa / ", theme.faint())]
    } else {
        vec![Span::styled(
            format!("{} resultados ", app.documents.len()),
            theme.muted(),
        )]
    };
    frame.render_widget(
        Paragraph::new(components::justify(spans, right, area.width as usize))
            .style(Style::default().bg(background)),
        area,
    );
}

fn categories(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let body = section(frame, area, theme, "Categorías", "", ui.explore_sidebar);
    let filters = explore_filters(app);
    let active = filters
        .iter()
        .position(|filter| *filter == app.explore_filter)
        .unwrap_or(0);
    let rows = filters
        .iter()
        .map(|filter| {
            let (label, count, color) = match filter {
                ExploreFilter::All => ("Todo".to_string(), Some(app.stats.total), theme.fg),
                ExploreFilter::Favorites => {
                    (format!("{} Favoritos", glyph::STAR), None, theme.primary)
                }
                ExploreFilter::Category(category) => {
                    let count = app
                        .stats
                        .categories
                        .iter()
                        .find(|(name, _)| name == category)
                        .map(|(_, count)| *count);
                    (category.clone(), count, theme.fg)
                }
            };
            let style = if *filter == app.explore_filter {
                Style::default().fg(color).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(if color == theme.fg {
                    theme.muted
                } else {
                    color
                })
            };
            Row::new(vec![Span::styled(label, style)]).right(
                count
                    .map(|count| vec![Span::styled(format!("{count} "), theme.faint())])
                    .unwrap_or_default(),
            )
        })
        .collect();
    list(frame, body, theme, rows, Some(active), ui.explore_sidebar);
}

/// Fila de documento: estado, favorito, título y ubicación.
pub fn document_row(document: &Document, theme: &Theme, wide: bool) -> Row {
    let mut left = vec![
        learning_badge(document.status, theme),
        Span::raw(" "),
        Span::styled(
            document.title.clone(),
            if document.is_stub {
                theme.faint()
            } else {
                theme.text()
            },
        ),
    ];
    if document.favorite {
        left.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.primary),
        ));
    }
    let mut right = vec![Span::styled(document.location(), theme.faint())];
    if wide {
        right.push(Span::styled(
            format!("  {:>3} min", document.reading_minutes.max(1)),
            theme.faint(),
        ));
    }
    right.push(Span::raw(" "));
    Row::new(left).right(right)
}

pub fn document_list(frame: &mut Frame, area: Rect, app: &App, theme: &Theme, focused: bool) {
    if app.documents.is_empty() {
        let hint = if app.query.is_empty() {
            "Prueba otra categoría o reindexa el vault con Espacio i."
        } else {
            "Ningún documento coincide. Esc limpia la búsqueda."
        };
        empty_state(frame, area, theme, "Sin documentos", hint);
        return;
    }
    let wide = area.width >= 70;
    let rows = app
        .documents
        .iter()
        .map(|document| document_row(document, theme, wide))
        .collect();
    list(frame, area, theme, rows, Some(app.selected), focused);
}

/// Vista previa del documento seleccionado.
pub fn preview(frame: &mut Frame, area: Rect, document: Option<&Document>, theme: &Theme) {
    let body = section(frame, area, theme, "Vista previa", "", false);
    let Some(document) = document else {
        empty_state(frame, body, theme, "Selecciona un documento", "");
        return;
    };
    let width = body.width as usize;
    let mut lines = Vec::new();
    for line in wrap(&document.title, width) {
        lines.push(Line::from(Span::styled(line, theme.title())));
    }
    lines.push(Line::from(Span::styled(
        fit(&document.path, width),
        theme.faint(),
    )));
    lines.push(Line::from(""));
    let label = 11;
    let status_color = theme.learning_status(document.status);
    lines.push(Line::from(vec![
        Span::styled(pad("estado", label), theme.muted()),
        learning_badge(document.status, theme),
        Span::styled(
            format!(" {}", document.status.label()),
            Style::default().fg(status_color),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(pad("lectura", label), theme.muted()),
        Span::styled(
            format!(
                "{} min {} {} palabras",
                document.reading_minutes.max(1),
                glyph::SEP,
                document.word_count
            ),
            theme.text(),
        ),
    ]));
    if let Some(opened) = document.last_opened_at {
        lines.push(Line::from(vec![
            Span::styled(pad("abierto", label), theme.muted()),
            Span::styled(relative_day(opened), theme.text()),
        ]));
    }
    if let Some(due) = document.review_due_at {
        lines.push(Line::from(vec![
            Span::styled(pad("repaso", label), theme.muted()),
            Span::styled(relative_day(due), Style::default().fg(theme.purple)),
        ]));
    }
    lines.push(Line::from(""));
    if document.is_stub || document.excerpt.trim().is_empty() {
        lines.push(Line::from(Span::styled(
            "Documento vacío: ábrelo y pulsa e para escribirlo.",
            theme.faint(),
        )));
    } else {
        for line in wrap(document.excerpt.trim(), width) {
            lines.push(Line::from(Span::styled(line, theme.muted())));
        }
    }
    frame.render_widget(Paragraph::new(lines), body);
}
