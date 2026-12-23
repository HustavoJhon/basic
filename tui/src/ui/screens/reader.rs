//! Lector: columna de lectura centrada, metadatos discretos, índice de
//! encabezados y navegación entre documentos.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::code_lab::domain::NoteItemType;

use super::widgets::learning_badge;
use crate::ui::UiState;
use crate::ui::components::{
    self, Breakpoint, card, card_height, empty_state, fit, take_bottom, take_top,
};
use crate::ui::logos;
use crate::ui::markdown;
use crate::ui::theme::{Theme, glyph};

/// Ancho cómodo de lectura.
const MEASURE: u16 = 92;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    let Some(reader) = &app.reader else {
        empty_state(
            frame,
            area,
            theme,
            "No hay ninguna nota abierta",
            "Esc para volver.",
        );
        return;
    };
    let breakpoint = Breakpoint::of(area.width);
    let sidebar_width = if breakpoint == Breakpoint::Full {
        32
    } else if area.width >= 130 {
        28
    } else {
        0
    };
    let (column, sidebar) = if sidebar_width > 0 {
        let column_width = area.width.saturating_sub(sidebar_width + 2);
        (
            Rect {
                width: column_width,
                ..area
            },
            Some(Rect {
                x: area.right() - sidebar_width,
                width: sidebar_width,
                ..area
            }),
        )
    } else {
        (area, None)
    };
    // La columna de lectura no supera la medida cómoda; se centra.
    let measure = column.width.min(MEASURE);
    let column = Rect {
        x: column.x + (column.width - measure) / 2,
        width: measure,
        ..column
    };

    // Cabecera: ruta, título y metadatos.
    let document = &reader.document;
    let width = column.width as usize;
    let mut crumbs = Vec::new();
    if let Some(id) = app.library.technology_of(document.id) {
        crumbs.push(Span::styled(
            format!("{id}  "),
            Style::default().fg(logos::tint(id, theme)),
        ));
    }
    crumbs.push(Span::styled(
        document
            .location()
            .replace('/', &format!(" {} ", glyph::ARROW)),
        theme.faint(),
    ));
    let mut title = vec![Span::styled(
        fit(&document.title, width.saturating_sub(3)),
        theme.title(),
    )];
    if document.favorite {
        title.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.warning),
        ));
    }
    let mut meta = vec![
        learning_badge(document.status, theme),
        Span::styled(
            format!(" {}", document.status.label()),
            Style::default().fg(theme.learning_status(document.status)),
        ),
        Span::styled(format!("  {}  ", glyph::SEP), theme.faint()),
        Span::styled(
            format!(
                "{} min {} {} palabras",
                document.reading_minutes.max(1),
                glyph::SEP,
                document.word_count
            ),
            theme.muted(),
        ),
    ];
    if let Some(source) = &reader.source {
        let kind = match source.item_type {
            NoteItemType::Lesson => "lección",
            NoteItemType::Exercise => "ejercicio",
            NoteItemType::Concept => "concepto",
        };
        meta.push(Span::styled(format!("  {}  ", glyph::SEP), theme.faint()));
        meta.push(Span::styled(
            format!("Code Lab · {kind} · c: origen"),
            Style::default().fg(theme.aqua),
        ));
    }
    if let Some(key) = reader.lesson {
        meta.push(Span::styled(format!("  {}  ", glyph::SEP), theme.faint()));
        meta.push(Span::styled(
            format!("lección {} {}", key.number(), key.spec().title),
            Style::default().fg(theme.blue),
        ));
    }
    let header = vec![
        Line::from(components::fit_spans(crumbs, width)),
        Line::from(title),
        Line::from(components::fit_spans(meta, width)),
    ];
    let (header_area, rest) = take_top(column, 4);
    frame.render_widget(Paragraph::new(header), header_area);

    // Cuerpo: Markdown ya ajustado, con barra de desplazamiento.
    let (body, footer) = take_bottom(rest, 1);
    let text_width = body.width.saturating_sub(2);
    let visible: String = reader
        .body
        .lines()
        .filter(|line| !line.contains("basic-code-lab"))
        .collect::<Vec<_>>()
        .join("\n");
    // El título ya está en la cabecera: no se repite el H1 inicial.
    let heading = format!("# {}", document.title);
    let visible = match visible.trim_start().strip_prefix(&heading) {
        Some(rest) if rest.starts_with('\n') || rest.is_empty() => rest.to_string(),
        _ => visible,
    };
    let rendered = markdown::render(&visible, theme, text_width);
    let total = rendered.lines.len();
    let height = body.height as usize;
    let max_scroll = total.saturating_sub(height);
    ui.reader_max.set(max_scroll as u16);
    let anchor = reader.anchor.as_ref().and_then(|anchor| {
        let heading = rendered
            .headings
            .iter()
            .find(|heading| heading.text.trim() == anchor)?;
        Some(heading.line)
    });
    let scroll = anchor.unwrap_or(reader.scroll as usize).min(max_scroll);
    ui.reader_anchor.set(scroll as u16);
    let lines: Vec<Line> = rendered
        .lines
        .iter()
        .skip(scroll)
        .take(height)
        .cloned()
        .collect();
    frame.render_widget(
        Paragraph::new(lines),
        Rect {
            width: text_width,
            ..body
        },
    );
    scrollbar(frame, body, scroll, height, total, theme);

    // Pie: progreso de lectura.
    let percent = (scroll * 100).checked_div(max_scroll).unwrap_or(100);
    let bar = (footer.width as usize).saturating_sub(8).min(40);
    let mut spans = components::progress(percent as f64 / 100.0, bar, theme.faint, theme);
    spans.push(Span::styled(format!("  {percent}%"), theme.faint()));
    frame.render_widget(Paragraph::new(Line::from(spans)), footer);

    if let Some(sidebar) = sidebar {
        outline(frame, sidebar, app, &rendered.headings, scroll, theme);
    }
}

fn scrollbar(
    frame: &mut Frame,
    area: Rect,
    offset: usize,
    height: usize,
    total: usize,
    theme: &Theme,
) {
    if total <= height || area.width == 0 {
        return;
    }
    let track = area.height as usize;
    let thumb = (height * track / total).max(1);
    let start = offset * track / total;
    let x = area.right() - 1;
    let buffer = frame.buffer_mut();
    for row in 0..track {
        let (symbol, color) = if row >= start && row < start + thumb {
            ("┃", theme.muted)
        } else {
            ("│", theme.surface)
        };
        if let Some(cell) = buffer.cell_mut((x, area.y + row as u16)) {
            cell.set_symbol(symbol).set_fg(color);
        }
    }
}

fn outline(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    headings: &[markdown::Heading],
    scroll: usize,
    theme: &Theme,
) {
    let (top, bottom) = take_bottom(area, card_height(3));
    let body = card(frame, top, theme, "Contenido", "", false);
    let current = headings
        .iter()
        .rposition(|heading| heading.line <= scroll + 1)
        .unwrap_or(0);
    let width = body.width as usize;
    let mut lines = Vec::new();
    let visible: Vec<_> = headings
        .iter()
        .enumerate()
        .filter(|(_, heading)| heading.level <= 3)
        .collect();
    if visible.is_empty() {
        lines.push(Line::from(Span::styled("Sin encabezados", theme.faint())));
    }
    let skip = visible
        .iter()
        .position(|(index, _)| *index == current)
        .unwrap_or(0)
        .saturating_sub(body.height as usize / 2);
    for (index, heading) in visible.into_iter().skip(skip) {
        let indent = "  ".repeat(heading.level.saturating_sub(1) as usize);
        let active = index == current;
        let marker = if active { glyph::POINTER } else { " " };
        let style = if active {
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else if heading.level == 1 {
            theme.text()
        } else {
            theme.muted()
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{marker} "), theme.accent()),
            Span::styled(
                fit(
                    &format!("{indent}{}", heading.text),
                    width.saturating_sub(2),
                ),
                style,
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), body);

    // Documentos vecinos en la lista de la que se vino.
    let neighbours = card(frame, bottom, theme, "En esta lista", "", false);
    let mut lines = Vec::new();
    let len = app.documents.len();
    if len > 1 {
        let previous = &app.documents[(app.selected + len - 1) % len];
        let next = &app.documents[(app.selected + 1) % len];
        for (key, document) in [("[", previous), ("]", next)] {
            lines.push(Line::from(vec![
                Span::styled(format!("{key} "), theme.key()),
                Span::styled(fit(&document.title, width.saturating_sub(2)), theme.muted()),
            ]));
        }
        lines.push(Line::from(Span::styled(
            format!("{} de {len}", app.selected + 1),
            theme.faint(),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "Sin documentos vecinos",
            theme.faint(),
        )));
    }
    frame.render_widget(Paragraph::new(lines), neighbours);
}
