//! Markdown → líneas de Ratatui ya ajustadas al ancho.
//!
//! El renderer hace su propio ajuste de línea para conservar sangrías
//! francesas en listas y citas, dar fondo completo a los bloques de código y
//! alinear tablas. Devuelve también la posición de cada encabezado para el
//! índice del lector.

use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::components::{fit, pad, pad_left, text_width};
use super::syntax::{self, Lang, LineState};
use super::theme::{Theme, glyph};

/// Encabezado y la línea en la que empieza.
#[derive(Debug, Clone)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    pub line: usize,
}

/// Resultado del renderizado.
pub struct Rendered {
    pub lines: Vec<Line<'static>>,
    pub headings: Vec<Heading>,
}

/// Convierte Markdown en líneas ajustadas a `width` columnas.
pub fn render(raw: &str, theme: &Theme, width: u16) -> Rendered {
    let mut renderer = Renderer::new(theme, (width as usize).max(20));
    for event in Parser::new_ext(raw, Options::all()) {
        renderer.event(event);
    }
    renderer.finish()
}

type Segment = (String, Style);

struct ListContext {
    next: Option<u64>,
}

struct TableState {
    alignments: Vec<Alignment>,
    rows: Vec<Vec<Vec<Segment>>>,
    header_rows: usize,
    in_head: bool,
}

struct Renderer<'a> {
    theme: &'a Theme,
    width: usize,
    lines: Vec<Line<'static>>,
    headings: Vec<Heading>,
    segments: Vec<Segment>,
    heading: Option<u8>,
    bold: bool,
    italic: bool,
    strike: bool,
    link: bool,
    image: bool,
    quote: usize,
    lists: Vec<ListContext>,
    /// Viñeta pendiente para el primer bloque del elemento de lista.
    bullet: Option<String>,
    code: Option<(Lang, String)>,
    table: Option<TableState>,
}

impl<'a> Renderer<'a> {
    fn new(theme: &'a Theme, width: usize) -> Self {
        Self {
            theme,
            width,
            lines: Vec::new(),
            headings: Vec::new(),
            segments: Vec::new(),
            heading: None,
            bold: false,
            italic: false,
            strike: false,
            link: false,
            image: false,
            quote: 0,
            lists: Vec::new(),
            bullet: None,
            code: None,
            table: None,
        }
    }

    fn inline_style(&self) -> Style {
        let theme = self.theme;
        let mut style = match self.heading {
            Some(1) => Style::default().fg(theme.warning),
            Some(2) => Style::default().fg(theme.fg),
            Some(3) => Style::default().fg(theme.muted),
            Some(_) => Style::default().fg(theme.fg),
            None if self.quote > 0 => Style::default().fg(theme.muted),
            None => Style::default().fg(theme.fg),
        };
        if self.heading.is_some() || self.bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        if self.italic || (self.quote > 0 && self.heading.is_none()) {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.strike {
            style = style.add_modifier(Modifier::CROSSED_OUT);
        }
        if self.link {
            style = style.fg(theme.blue).add_modifier(Modifier::UNDERLINED);
        }
        style
    }

    /// Sangría de las líneas de continuación (citas y listas).
    fn indent(&self) -> Vec<Span<'static>> {
        let mut spans = Vec::new();
        for _ in 0..self.quote {
            spans.push(Span::styled("▎ ", Style::default().fg(self.theme.faint)));
        }
        if !self.lists.is_empty() {
            spans.push(Span::raw("   ".repeat(self.lists.len())));
        }
        spans
    }

    /// Prefijo de la primera línea: como la sangría, pero con la viñeta.
    fn first_prefix(&mut self) -> Vec<Span<'static>> {
        let mut spans = Vec::new();
        for _ in 0..self.quote {
            spans.push(Span::styled("▎ ", Style::default().fg(self.theme.faint)));
        }
        if let Some(bullet) = self.bullet.take() {
            let depth = self.lists.len();
            spans.push(Span::raw("   ".repeat(depth.saturating_sub(1))));
            spans.push(Span::styled(
                pad(&bullet, (text_width(&bullet) + 1).max(3)),
                Style::default().fg(self.theme.muted),
            ));
        } else if !self.lists.is_empty() {
            spans.push(Span::raw("   ".repeat(self.lists.len())));
        }
        spans
    }

    fn blank(&mut self) {
        if self
            .lines
            .last()
            .is_some_and(|line| line.spans.iter().all(|span| span.content.trim().is_empty()))
        {
            return;
        }
        if !self.lines.is_empty() {
            self.lines.push(Line::from(""));
        }
    }

    fn push_text(&mut self, text: &str, style: Style) {
        if let Some(table) = &mut self.table {
            if let Some(row) = table.rows.last_mut()
                && let Some(cell) = row.last_mut()
            {
                cell.push((text.to_string(), style));
            }
            return;
        }
        self.segments.push((text.to_string(), style));
    }

    /// Ajusta los segmentos pendientes al ancho y los emite como líneas.
    fn flush(&mut self) {
        if self.segments.is_empty() {
            if self.bullet.is_some() {
                let prefix = self.first_prefix();
                self.lines.push(Line::from(prefix));
            }
            return;
        }
        let segments = std::mem::take(&mut self.segments);
        let first = self.first_prefix();
        let rest = self.indent();
        let lines = wrap_segments(&segments, first, rest, self.width);
        self.lines.extend(lines);
    }

    fn event(&mut self, event: Event<'_>) {
        if let Some((_, buffer)) = &mut self.code {
            match event {
                Event::Text(text) => buffer.push_str(&text),
                Event::End(TagEnd::CodeBlock) => self.end_code(),
                _ => {}
            }
            return;
        }
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                self.flush();
                self.blank();
                self.heading = Some(heading_level(level));
            }
            Event::End(TagEnd::Heading(_)) => self.end_heading(),
            Event::Start(Tag::Paragraph) => {
                if self.lists.is_empty() {
                    self.flush();
                }
            }
            Event::End(TagEnd::Paragraph) => {
                self.flush();
                if self.lists.is_empty() {
                    self.lines.push(Line::from(""));
                }
            }
            Event::Start(Tag::BlockQuote(_)) => {
                self.flush();
                self.quote += 1;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
                if self.quote == 0 {
                    self.blank();
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                self.flush();
                let lang = match kind {
                    CodeBlockKind::Fenced(name) => name.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((Lang::from_name(&lang), lang));
                // El nombre del lenguaje se guarda delante del código.
                if let Some((_, buffer)) = &mut self.code {
                    buffer.push('\u{0}');
                }
            }
            Event::Start(Tag::List(start)) => {
                self.flush();
                if self.lists.is_empty() {
                    self.blank();
                }
                self.lists.push(ListContext { next: start });
            }
            Event::End(TagEnd::List(_)) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.lines.push(Line::from(""));
                }
            }
            Event::Start(Tag::Item) => {
                self.flush();
                let depth = self.lists.len();
                let bullet = match self.lists.last_mut().and_then(|list| list.next.as_mut()) {
                    Some(number) => {
                        let label = format!("{number}.");
                        *number += 1;
                        label
                    }
                    None => match depth {
                        1 => "•",
                        2 => "◦",
                        _ => "▪",
                    }
                    .to_string(),
                };
                self.bullet = Some(bullet);
            }
            Event::End(TagEnd::Item) => self.flush(),
            Event::TaskListMarker(done) => {
                self.bullet = Some(if done { glyph::CHECK } else { glyph::RING }.to_string());
            }
            Event::Start(Tag::Emphasis) => self.italic = true,
            Event::End(TagEnd::Emphasis) => self.italic = false,
            Event::Start(Tag::Strong) => self.bold = true,
            Event::End(TagEnd::Strong) => self.bold = false,
            Event::Start(Tag::Strikethrough) => self.strike = true,
            Event::End(TagEnd::Strikethrough) => self.strike = false,
            Event::Start(Tag::Link { .. }) => self.link = true,
            Event::End(TagEnd::Link) => self.link = false,
            Event::Start(Tag::Image { .. }) => {
                self.image = true;
                self.push_text("▣ ", Style::default().fg(self.theme.faint));
            }
            Event::End(TagEnd::Image) => self.image = false,
            Event::Start(Tag::Table(alignments)) => {
                self.flush();
                self.blank();
                self.table = Some(TableState {
                    alignments,
                    rows: Vec::new(),
                    header_rows: 0,
                    in_head: false,
                });
            }
            Event::End(TagEnd::Table) => self.end_table(),
            Event::Start(Tag::TableHead) => {
                if let Some(table) = &mut self.table {
                    table.in_head = true;
                    table.rows.push(Vec::new());
                }
            }
            Event::End(TagEnd::TableHead) => {
                if let Some(table) = &mut self.table {
                    table.in_head = false;
                    table.header_rows = table.rows.len();
                }
            }
            Event::Start(Tag::TableRow) => {
                if let Some(table) = &mut self.table {
                    table.rows.push(Vec::new());
                }
            }
            Event::Start(Tag::TableCell) => {
                if let Some(table) = &mut self.table
                    && let Some(row) = table.rows.last_mut()
                {
                    row.push(Vec::new());
                }
            }
            Event::Text(text) => {
                let style = if self.image {
                    Style::default().fg(self.theme.faint)
                } else {
                    let mut style = self.inline_style();
                    if self.table.as_ref().is_some_and(|table| table.in_head) {
                        style = style.add_modifier(Modifier::BOLD);
                    }
                    style
                };
                self.push_text(&text, style);
            }
            Event::Code(code) => {
                let style = Style::default().fg(self.theme.aqua).bg(self.theme.surface);
                self.push_text(&code, style);
            }
            Event::SoftBreak => self.push_text(" ", self.inline_style()),
            Event::HardBreak => self.flush(),
            Event::Rule => {
                self.flush();
                self.blank();
                self.lines.push(Line::from(Span::styled(
                    glyph::HRULE.repeat(self.width.min(72)),
                    Style::default().fg(self.theme.border),
                )));
                self.lines.push(Line::from(""));
            }
            _ => {}
        }
    }

    fn end_heading(&mut self) {
        let level = self.heading.take().unwrap_or(1);
        let text: String = self
            .segments
            .iter()
            .map(|(text, _)| text.as_str())
            .collect();
        self.headings.push(Heading {
            level,
            text: text.trim().to_string(),
            line: self.lines.len(),
        });
        let theme = self.theme;
        match level {
            1 => {
                self.flush();
                self.lines.push(Line::from(Span::styled(
                    glyph::FILL.repeat(text_width(text.trim()).clamp(3, self.width)),
                    Style::default().fg(theme.warning),
                )));
            }
            2 => {
                let mut segments = vec![(
                    format!("{} ", glyph::SECTION),
                    Style::default().fg(theme.warning),
                )];
                segments.append(&mut self.segments);
                self.segments = segments;
                self.flush();
            }
            _ => self.flush(),
        }
        self.lines.push(Line::from(""));
    }

    fn end_code(&mut self) {
        let Some((lang, buffer)) = self.code.take() else {
            return;
        };
        let (name, code) = buffer.split_once('\u{0}').unwrap_or(("", &buffer));
        let theme = self.theme;
        let indent = self.indent();
        let indent_width: usize = indent.iter().map(|span| text_width(&span.content)).sum();
        let inner = self.width.saturating_sub(indent_width).max(10);
        let surface = Style::default().fg(theme.fg).bg(theme.surface);

        // Cabecera con el lenguaje, alineado a la derecha.
        let label = if name.trim().is_empty() {
            String::new()
        } else {
            format!("{} ", name.trim())
        };
        let mut header = indent.clone();
        header.push(Span::styled(
            pad_left(&label, inner),
            Style::default().fg(theme.faint).bg(theme.surface),
        ));
        self.lines.push(Line::from(header));

        let mut state = LineState::default();
        let code = code.trim_end_matches('\n');
        for raw in code.split('\n') {
            let raw = raw.replace('\t', "    ");
            let available = inner.saturating_sub(4);
            // Se resalta la línea entera y después se parte, para que un corte
            // no cambie el color de lo que sigue.
            let highlighted = syntax::highlight(&raw, lang, &mut state, theme, surface);
            for (index, highlighted) in split_spans(highlighted, available.max(1))
                .into_iter()
                .enumerate()
            {
                let mut spans = indent.clone();
                spans.push(Span::styled(
                    if index == 0 { "  " } else { "↪ " },
                    surface.fg(theme.faint),
                ));
                let used: usize = highlighted
                    .iter()
                    .map(|span| text_width(&span.content))
                    .sum();
                spans.extend(highlighted);
                spans.push(Span::styled(
                    " ".repeat(inner.saturating_sub(used + 2)),
                    surface,
                ));
                self.lines.push(Line::from(spans));
            }
        }
        let mut footer = indent;
        footer.push(Span::styled(" ".repeat(inner), surface));
        self.lines.push(Line::from(footer));
        self.lines.push(Line::from(""));
    }

    fn end_table(&mut self) {
        let Some(table) = self.table.take() else {
            return;
        };
        let theme = self.theme;
        let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);
        if columns == 0 {
            return;
        }
        let plain = |cell: &Vec<Segment>| -> String {
            cell.iter()
                .map(|(text, _)| text.as_str())
                .collect::<String>()
        };
        let mut widths = vec![1usize; columns];
        for row in &table.rows {
            for (index, cell) in row.iter().enumerate() {
                widths[index] = widths[index].max(text_width(plain(cell).trim()));
            }
        }
        let gap = 3;
        let indent = self.indent();
        let available = self
            .width
            .saturating_sub(indent.iter().map(|span| text_width(&span.content)).sum())
            .saturating_sub(gap * (columns - 1));
        // Encoge las columnas más anchas hasta que la tabla quepa.
        while widths.iter().sum::<usize>() > available {
            let widest = widths
                .iter()
                .enumerate()
                .max_by_key(|(_, width)| **width)
                .map(|(index, _)| index)
                .unwrap_or(0);
            if widths[widest] <= 4 {
                break;
            }
            widths[widest] -= 1;
        }
        for (row_index, row) in table.rows.iter().enumerate() {
            let header = row_index < table.header_rows;
            let mut spans = indent.clone();
            for (index, width) in widths.iter().enumerate() {
                let text = row.get(index).map(plain).unwrap_or_default();
                let text = text.trim();
                let style = row
                    .get(index)
                    .and_then(|cell| cell.iter().find(|(text, _)| !text.trim().is_empty()))
                    .map(|(_, style)| *style)
                    .unwrap_or_else(|| theme.text());
                let style = if header {
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
                } else {
                    style
                };
                let right = matches!(table.alignments.get(index), Some(Alignment::Right));
                let content = if right {
                    pad_left(text, *width)
                } else {
                    pad(text, *width)
                };
                // El relleno va aparte: un enlace no subraya toda la columna.
                let text = content.trim();
                let lead = content.len() - content.trim_start().len();
                let trail = content.len() - lead - text.len();
                spans.push(Span::raw(" ".repeat(lead)));
                spans.push(Span::styled(text.to_string(), style));
                spans.push(Span::raw(" ".repeat(trail)));
                if index + 1 < columns {
                    spans.push(Span::raw(" ".repeat(gap)));
                }
            }
            self.lines.push(Line::from(spans));
            if header && row_index + 1 == table.header_rows {
                let total = widths.iter().sum::<usize>() + gap * (columns - 1);
                let mut rule = indent.clone();
                rule.push(Span::styled(
                    glyph::HRULE.repeat(total),
                    Style::default().fg(theme.border),
                ));
                self.lines.push(Line::from(rule));
            }
        }
        self.lines.push(Line::from(""));
    }

    fn finish(mut self) -> Rendered {
        if self.code.is_some() {
            self.end_code();
        }
        self.flush();
        while self
            .lines
            .last()
            .is_some_and(|line| line.spans.iter().all(|span| span.content.trim().is_empty()))
        {
            self.lines.pop();
        }
        if self.lines.is_empty() {
            self.lines.push(Line::from(Span::styled(
                "(nota vacía)",
                Style::default().fg(self.theme.muted),
            )));
        }
        Rendered {
            lines: self.lines,
            headings: self.headings,
        }
    }
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Parte una línea con estilos en trozos de como mucho `width` columnas.
fn split_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Vec<Span<'static>>> {
    let mut chunks = vec![Vec::new()];
    let mut used = 0;
    for span in spans {
        let mut text = String::new();
        for character in span.content.chars() {
            let char_width = unicode_width::UnicodeWidthChar::width(character).unwrap_or(0);
            if used + char_width > width {
                let chunk = chunks.last_mut().expect("chunk");
                chunk.push(Span::styled(std::mem::take(&mut text), span.style));
                chunks.push(Vec::new());
                used = 0;
            }
            text.push(character);
            used += char_width;
        }
        let chunk = chunks.last_mut().expect("chunk");
        chunk.push(Span::styled(text, span.style));
    }
    chunks
}

/// Ajuste por palabras conservando el estilo de cada segmento.
fn wrap_segments(
    segments: &[Segment],
    first: Vec<Span<'static>>,
    rest: Vec<Span<'static>>,
    width: usize,
) -> Vec<Line<'static>> {
    // Fragmentos indivisibles: palabras con su estilo, y espacios.
    let mut tokens: Vec<(String, Style, bool)> = Vec::new();
    for (text, style) in segments {
        let mut word = String::new();
        for character in text.chars() {
            if character == ' ' || character == '\n' {
                if !word.is_empty() {
                    tokens.push((std::mem::take(&mut word), *style, false));
                }
                tokens.push((" ".to_string(), *style, true));
            } else {
                word.push(character);
            }
        }
        if !word.is_empty() {
            tokens.push((word, *style, false));
        }
    }

    let prefix_width = |spans: &[Span<'static>]| -> usize {
        spans.iter().map(|span| text_width(&span.content)).sum()
    };
    let mut lines = Vec::new();
    let mut current = first.clone();
    let mut available = width.saturating_sub(prefix_width(&first)).max(8);
    let mut used = 0;
    let mut pending_space: Option<Style> = None;
    // Lo que queda por escribir de la palabra en curso: puede ir en varios
    // fragmentos (`o`, `’`, `clock`) y solo se corta donde hay un espacio.
    let mut glued = 0;
    for index in 0..tokens.len() {
        let (text, style, space) = tokens[index].clone();
        if space {
            glued = 0;
            if used > 0 {
                pending_space = Some(style);
            }
            continue;
        }
        let word_width = text_width(&text);
        let space_width = usize::from(pending_space.is_some());
        if glued == 0 {
            let whole: usize = tokens[index..]
                .iter()
                .take_while(|(_, _, space)| !space)
                .map(|(text, _, _)| text_width(text))
                .sum();
            // Si ni sola cabe en una línea, se reparte por fragmentos.
            glued = if whole <= available {
                whole
            } else {
                word_width
            };
        }
        let needed = glued.max(word_width);
        glued -= word_width.min(glued);
        if used > 0 && used + space_width + needed > available {
            lines.push(Line::from(std::mem::replace(&mut current, rest.clone())));
            available = width.saturating_sub(prefix_width(&rest)).max(8);
            used = 0;
            pending_space = None;
        }
        if let Some(space_style) = pending_space.take() {
            current.push(Span::styled(" ", space_style));
            used += 1;
        }
        if word_width > available {
            // Palabra más larga que la línea: se corta con elipsis.
            current.push(Span::styled(fit(&text, available), style));
            used = available;
            continue;
        }
        current.push(Span::styled(text, style));
        used += word_width;
    }
    if used > 0 || lines.is_empty() {
        lines.push(Line::from(current));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(rendered: &Rendered) -> Vec<String> {
        rendered
            .lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn long_code_lines_keep_their_colors_when_split() {
        let theme = Theme::default();
        let rendered = render(
            "```cs\nvar x = \"una cadena bastante larga\";\n```",
            &theme,
            24,
        );
        let continuation = rendered
            .lines
            .iter()
            .find(|line| line.spans[0].content == "↪ ")
            .expect("línea partida");
        assert_eq!(continuation.spans[1].style.fg, Some(theme.syntax.string));
        for line in &rendered.lines {
            let width: usize = line
                .spans
                .iter()
                .map(|span| text_width(&span.content))
                .sum();
            assert!(width <= 24);
        }
    }

    #[test]
    fn headings_are_indexed_and_styled() {
        let rendered = render(
            "# Título\n\nTexto.\n\n## Sección\n\nMás.",
            &Theme::default(),
            60,
        );
        assert_eq!(rendered.headings.len(), 2);
        assert_eq!(rendered.headings[1].text, "Sección");
        let lines = text(&rendered);
        assert_eq!(lines[0], "Título");
        assert!(lines[1].starts_with("━━━"));
        assert!(lines.iter().any(|line| line.starts_with("▍ Sección")));
    }

    #[test]
    fn words_with_an_apostrophe_are_not_split() {
        for width in 20..40 {
            let raw = "She gets up at six o'clock, and she doesn't sing.";
            let text = text(&render(raw, &Theme::default(), width));
            assert!(
                text.iter().any(|line| line.contains("o’clock,")),
                "{width}: {text:?}"
            );
            assert!(text.iter().any(|line| line.contains("doesn’t")));
            assert!(
                text.iter()
                    .all(|line| line.chars().count() <= usize::from(width))
            );
        }
    }

    #[test]
    fn paragraphs_wrap_to_the_width() {
        let rendered = render(&"palabra ".repeat(30), &Theme::default(), 30);
        for line in text(&rendered) {
            assert!(text_width(&line) <= 30, "{line}");
        }
    }

    #[test]
    fn list_items_keep_a_hanging_indent() {
        let rendered = render(
            "- uno dos tres cuatro cinco seis siete ocho nueve\n- diez",
            &Theme::default(),
            24,
        );
        let lines = text(&rendered);
        assert!(lines[0].starts_with("•  uno"));
        assert!(lines[1].starts_with("   "));
        assert!(lines.iter().any(|line| line.starts_with("•  diez")));

        let rendered = render("9. nueve\n10. diez", &Theme::default(), 24);
        assert_eq!(text(&rendered)[..2], ["9. nueve", "10. diez"]);
    }

    #[test]
    fn code_blocks_fill_the_width_and_show_the_language() {
        let rendered = render("```rust\nlet x = 1;\n```", &Theme::default(), 40);
        let lines = text(&rendered);
        assert!(lines[0].trim_end().ends_with("rust"));
        assert_eq!(text_width(&lines[1]), 40);
        assert!(lines[1].contains("let x = 1;"));
    }

    #[test]
    fn tables_align_columns() {
        let rendered = render(
            "| a | bb |\n|---|---:|\n| ccc | 1 |\n| d | 22 |",
            &Theme::default(),
            40,
        );
        let lines = text(&rendered);
        assert!(lines[0].starts_with("a  "));
        assert!(lines[1].starts_with("───"));
        assert!(lines[3].ends_with("22"));
        assert_eq!(text_width(&lines[2]), text_width(&lines[3]));
    }

    #[test]
    fn empty_documents_say_so() {
        let rendered = render("", &Theme::default(), 40);
        assert_eq!(text(&rendered), vec!["(nota vacía)"]);
    }
}
