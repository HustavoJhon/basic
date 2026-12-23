//! Todos los documentos: búsqueda destacada, categorías, lista de documentos y vista
//! previa. Se reduce de tres columnas a una según el ancho.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, ExploreFilter};
use crate::domain::Document;

use super::widgets::{learning_badge, page_header, relative_day, search_bar};
use crate::technology::library::{Library, Profile};
use crate::ui::UiState;
use crate::ui::components::{
    Breakpoint, Row, card, empty_state, fit, list, pad, split_columns, take_top, wrap,
};
use crate::ui::input::explore_filters;
use crate::ui::logos;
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
    let body = page_header(
        frame,
        area,
        theme,
        "Todos los documentos",
        subtitle,
        Vec::new(),
    );
    let (search, body) = take_top(body, 2);
    search_bar(
        frame,
        search,
        theme,
        &app.query,
        app.search_mode,
        "Buscar por título, contenido, ruta o código…",
        app.documents.len(),
    );

    let show_sidebar = breakpoint.at_least(Breakpoint::Compact);
    let show_preview = area.width >= 120;
    let (sidebar, rest) = if show_sidebar {
        let width = if breakpoint == Breakpoint::Full {
            28
        } else {
            25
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
    } else if ui.explore_sidebar {
        categories(frame, rest, app, ui, theme);
        return;
    }

    let (list_area, preview_area) = if show_preview {
        let (left, right) = split_columns(rest, 56, 3);
        (left, Some(right))
    } else {
        (rest, None)
    };
    let meta = format!("{} · {}", app.documents.len(), app.explore_filter.label());
    let list_body = card(
        frame,
        list_area,
        theme,
        "Documentos",
        &meta,
        !ui.explore_sidebar && !app.search_mode,
    );
    document_list(frame, list_body, app, theme, !ui.explore_sidebar);
    if let Some(preview_area) = preview_area {
        preview(frame, preview_area, app, theme);
    }
}

fn categories(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let body = card(frame, area, theme, "Categorías", "", ui.explore_sidebar);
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
                    (format!("{} Favoritos", glyph::STAR), None, theme.warning)
                }
                ExploreFilter::Unassigned => {
                    let count = app
                        .catalog
                        .iter()
                        .filter(|document| app.library.technology_of(document.id).is_none())
                        .count();
                    ("Sin tecnología".to_string(), Some(count as i64), theme.fg)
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
fn document_row(document: &Document, library: &Library, theme: &Theme, wide: bool) -> Row {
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
            Style::default().fg(theme.warning),
        ));
    }
    let mut right = vec![Span::styled(document.location(), theme.faint())];
    if wide {
        right.push(Span::styled(
            format!("  {:>3} min", document.reading_minutes.max(1)),
            theme.faint(),
        ));
    }
    if let Some(id) = library.technology_of(document.id) {
        right.push(Span::styled(
            format!("  {:<3}", id.get().mark),
            Style::default().fg(logos::tint(id, theme)),
        ));
    } else {
        right.push(Span::raw("     "));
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
        .map(|document| document_row(document, &app.library, theme, wide))
        .collect();
    list(frame, area, theme, rows, Some(app.selected), focused);
}

/// Vista previa del documento seleccionado.
pub fn preview(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let body = card(frame, area, theme, "Vista previa", "", false);
    let Some(document) = app.selected_document() else {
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
    if let Some(profile) = app.library.profile(document.id) {
        lines.extend(classification(profile, label, width, theme));
    }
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

/// Tecnología y tipo de material, para no confundir un documento con una
/// lección o un ejercicio de Code Lab.
fn classification(
    profile: &Profile,
    label: usize,
    width: usize,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if let Some(id) = profile.technology() {
        let names: Vec<&str> = profile
            .technologies
            .iter()
            .map(|(id, _)| id.name())
            .collect();
        lines.push(Line::from(vec![
            Span::styled(pad("tecnología", label), theme.muted()),
            Span::styled(
                fit(&names.join(", "), width.saturating_sub(label)),
                Style::default().fg(logos::tint(id, theme)),
            ),
        ]));
    }
    let mut kind = profile.kind.label().to_string();
    if let Some(level) = profile.level {
        kind = format!("{kind} · {}", level.label());
    }
    lines.push(Line::from(vec![
        Span::styled(pad("tipo", label), theme.muted()),
        Span::styled(fit(&kind, width.saturating_sub(label)), theme.text()),
    ]));
    lines
}
