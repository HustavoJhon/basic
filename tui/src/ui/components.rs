//! Componentes visuales reutilizables.
//!
//! Todas las pantallas se construyen con estas piezas: tarjetas, secciones,
//! filas de lista con selección, barras de progreso, pistas de teclado,
//! estados vacíos y modales. Ningún componente asume un ancho fijo: todos
//! reciben el área disponible y recortan con elipsis cuando no cabe.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::mouse::{self, Click};
use super::theme::{Theme, glyph};

// ── Puntos de corte ─────────────────────────────────────────────────────

/// Experiencia según el ancho disponible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Breakpoint {
    /// Menos de 70 columnas: navegación simplificada.
    Tiny,
    /// 70–89: una columna.
    Minimal,
    /// 90–109: compacta.
    Compact,
    /// 110–149: amplia.
    Wide,
    /// 150 o más: completa.
    Full,
}

impl Breakpoint {
    pub fn of(width: u16) -> Self {
        match width {
            0..=69 => Self::Tiny,
            70..=89 => Self::Minimal,
            90..=109 => Self::Compact,
            110..=149 => Self::Wide,
            _ => Self::Full,
        }
    }

    pub fn at_least(self, other: Self) -> bool {
        self >= other
    }
}

// ── Texto ───────────────────────────────────────────────────────────────

pub fn text_width(value: &str) -> usize {
    UnicodeWidthStr::width(value)
}

/// Recorta a `max` columnas con elipsis, respetando caracteres anchos.
pub fn fit(value: &str, max: usize) -> String {
    if text_width(value) <= max {
        return value.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut result = String::new();
    let mut used = 0;
    for character in value.chars() {
        let width = character.width().unwrap_or(0);
        if used + width > max.saturating_sub(1) {
            break;
        }
        used += width;
        result.push(character);
    }
    result.push('…');
    result
}

/// Rellena con espacios hasta `width` columnas (recortando si sobra).
pub fn pad(value: &str, width: usize) -> String {
    let value = fit(value, width);
    let used = text_width(&value);
    format!("{value}{}", " ".repeat(width.saturating_sub(used)))
}

/// Alinea a la derecha dentro de `width` columnas.
pub fn pad_left(value: &str, width: usize) -> String {
    let value = fit(value, width);
    let used = text_width(&value);
    format!("{}{value}", " ".repeat(width.saturating_sub(used)))
}

/// Ajuste de línea por palabras. Las palabras más largas que el ancho se
/// parten. Siempre devuelve al menos una línea.
pub fn wrap(value: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for paragraph in value.split('\n') {
        let mut current = String::new();
        let mut used = 0;
        for word in paragraph.split_whitespace() {
            let word_width = text_width(word);
            if used > 0 && used + 1 + word_width > width {
                lines.push(std::mem::take(&mut current));
                used = 0;
            }
            if word_width > width {
                for character in word.chars() {
                    let char_width = character.width().unwrap_or(0);
                    if used + char_width > width {
                        lines.push(std::mem::take(&mut current));
                        used = 0;
                    }
                    current.push(character);
                    used += char_width;
                }
                continue;
            }
            if used > 0 {
                current.push(' ');
                used += 1;
            }
            current.push_str(word);
            used += word_width;
        }
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Ancho total de una secuencia de spans.
pub fn spans_width(spans: &[Span<'_>]) -> usize {
    spans.iter().map(|span| text_width(&span.content)).sum()
}

/// Recorta una secuencia de spans a `max` columnas con elipsis.
pub fn fit_spans(spans: Vec<Span<'static>>, max: usize) -> Vec<Span<'static>> {
    if spans_width(&spans) <= max {
        return spans;
    }
    let mut result = Vec::new();
    let mut used = 0;
    for span in spans {
        let width = text_width(&span.content);
        if used + width < max {
            used += width;
            result.push(span);
            continue;
        }
        let remaining = max.saturating_sub(used);
        if remaining > 0 {
            result.push(Span::styled(fit(&span.content, remaining), span.style));
        }
        break;
    }
    result
}

/// Una celda de tabla: contenido recortado y alineado a un ancho fijo.
pub fn cell(text: &str, width: usize, style: Style, right: bool) -> Span<'static> {
    let content = if right {
        pad_left(text, width)
    } else {
        pad(text, width)
    };
    Span::styled(content, style)
}

/// Une spans a la izquierda y a la derecha llenando el ancho con espacios.
pub fn justify(left: Vec<Span<'static>>, right: Vec<Span<'static>>, width: usize) -> Line<'static> {
    let right_width = spans_width(&right);
    let left = fit_spans(left, width.saturating_sub(right_width + 1).max(1));
    let left_width = spans_width(&left);
    let mut spans = left;
    if left_width + right_width < width {
        spans.push(Span::raw(" ".repeat(width - left_width - right_width)));
        spans.extend(right);
    }
    Line::from(spans)
}

// ── Geometría ───────────────────────────────────────────────────────────

/// Reduce un área por márgenes horizontales y verticales.
pub fn inset(area: Rect, horizontal: u16, vertical: u16) -> Rect {
    Rect {
        x: area.x + horizontal.min(area.width / 2),
        y: area.y + vertical.min(area.height / 2),
        width: area.width.saturating_sub(horizontal * 2),
        height: area.height.saturating_sub(vertical * 2),
    }
}

pub fn columns<const N: usize>(area: Rect, constraints: [Constraint; N]) -> [Rect; N] {
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .areas(area)
}

pub fn rows<const N: usize>(area: Rect, constraints: [Constraint; N]) -> [Rect; N] {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .areas(area)
}

/// Separa un área en dos columnas con un canal central de `gap` columnas.
pub fn split_columns(area: Rect, left_percent: u16, gap: u16) -> (Rect, Rect) {
    let left_width = (area.width.saturating_sub(gap) as u32 * left_percent as u32 / 100) as u16;
    let left = Rect {
        width: left_width,
        ..area
    };
    let right = Rect {
        x: area.x + left_width + gap,
        width: area.width.saturating_sub(left_width + gap),
        ..area
    };
    (left, right)
}

/// Toma `width` columnas de la izquierda y devuelve (izquierda, resto).
pub fn take_left(area: Rect, width: u16) -> (Rect, Rect) {
    let width = width.min(area.width);
    (
        Rect { width, ..area },
        Rect {
            x: area.x + width,
            width: area.width - width,
            ..area
        },
    )
}

/// Toma `height` filas de la parte superior y devuelve (arriba, resto).
pub fn take_top(area: Rect, height: u16) -> (Rect, Rect) {
    let height = height.min(area.height);
    (
        Rect { height, ..area },
        Rect {
            y: area.y + height,
            height: area.height - height,
            ..area
        },
    )
}

/// Toma `height` filas de la parte inferior y devuelve (resto, abajo).
pub fn take_bottom(area: Rect, height: u16) -> (Rect, Rect) {
    let height = height.min(area.height);
    (
        Rect {
            height: area.height - height,
            ..area
        },
        Rect {
            y: area.y + area.height - height,
            height,
            ..area
        },
    )
}

pub fn centered(width: u16, height: u16, area: Rect) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

// ── Separadores ─────────────────────────────────────────────────────────

/// Línea vertical fina en la columna `x` del área.
pub fn vrule(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.width == 0 {
        return;
    }
    let buffer = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        if let Some(cell) = buffer.cell_mut((area.x, y)) {
            cell.set_symbol(glyph::VRULE).set_style(theme.rule());
        }
    }
}

/// Línea horizontal fina en la fila superior del área.
pub fn hrule(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let buffer = frame.buffer_mut();
    for x in area.left()..area.right() {
        if let Some(cell) = buffer.cell_mut((x, area.y)) {
            cell.set_symbol(glyph::HRULE).set_style(theme.rule());
        }
    }
}

/// Rellena el área con un estilo de fondo.
pub fn fill(frame: &mut Frame, area: Rect, style: Style) {
    frame.render_widget(Block::default().style(style), area);
}

// ── Secciones ───────────────────────────────────────────────────────────

/// Encabezado de sección sin caja: `TÍTULO  meta`. Devuelve el área de
/// contenido bajo el encabezado.
pub fn section(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: &str,
    meta: &str,
    focused: bool,
) -> Rect {
    if area.height == 0 {
        return area;
    }
    let (header, body) = take_top(area, 1);
    let style = if focused {
        theme.section_focused()
    } else {
        theme.section()
    };
    let mut spans = vec![Span::styled(title.to_uppercase(), style)];
    if !meta.is_empty() {
        spans.push(Span::styled(format!("  {meta}"), theme.faint()));
    }
    frame.render_widget(
        Paragraph::new(Line::from(fit_spans(spans, header.width as usize))),
        header,
    );
    body
}

/// Alto de una tarjeta con `rows` filas de contenido: título y aire debajo.
pub const fn card_height(rows: u16) -> u16 {
    rows + 2
}

/// Bloque sin caja: título a la izquierda, metadatos a la derecha y una regla
/// fina entre ambos, que toma el color de acento con el foco. Si el área es
/// demasiado pequeña, se reduce a `section`. Devuelve el área interior.
pub fn card(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: &str,
    meta: &str,
    focused: bool,
) -> Rect {
    if area.height < 3 || area.width < 20 {
        return section(frame, area, theme, title, meta, focused);
    }
    let title_style = if focused {
        theme.section_focused()
    } else {
        theme.section()
    };
    let title = fit(&title.to_uppercase(), area.width as usize - 2);
    // El título manda: los metadatos se recortan o desaparecen.
    let free = (area.width as usize).saturating_sub(text_width(&title) + 5);
    let right = if !meta.is_empty() && free >= 6 {
        vec![Span::styled(fit(meta, free), theme.muted())]
    } else {
        Vec::new()
    };
    panel(
        frame,
        area,
        theme,
        vec![Span::styled(title, title_style)],
        right,
        focused,
    )
}

/// Bloque con títulos ya compuestos. El izquierdo se recorta para no pisar al
/// derecho. Deja libre la última fila como separación. Devuelve el área
/// interior.
pub fn panel(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    left: Vec<Span<'static>>,
    right: Vec<Span<'static>>,
    focused: bool,
) -> Rect {
    let width = area.width as usize;
    let reserved = if right.is_empty() {
        0
    } else {
        spans_width(&right) + 2
    };
    let mut line = fit_spans(left, width.saturating_sub(reserved));
    line.push(Span::raw(" "));
    let rule = width.saturating_sub(spans_width(&line) + reserved.saturating_sub(1));
    let style = if focused {
        theme.accent()
    } else {
        theme.rule()
    };
    line.push(Span::styled(glyph::HRULE.repeat(rule), style));
    if !right.is_empty() {
        line.push(Span::raw(" "));
        line.extend(right);
    }
    let (header, body) = take_top(area, 1);
    frame.render_widget(Paragraph::new(Line::from(line)), header);
    take_bottom(body, 1).0
}

/// Métrica destacada: etiqueta, cifra y una línea de contexto.
pub struct Stat {
    pub label: &'static str,
    pub value: String,
    pub detail: Vec<Span<'static>>,
    pub color: Color,
}

/// Alto de una fila de métricas.
pub const STAT_HEIGHT: u16 = card_height(2);

/// Fila de métricas del mismo ancho sobre la superficie hundida. Devuelve el
/// área de cada una.
pub fn stat_row(frame: &mut Frame, area: Rect, theme: &Theme, stats: &[Stat]) -> Vec<Rect> {
    let mut tiles = Vec::new();
    if stats.is_empty() || area.height == 0 {
        return tiles;
    }
    let count = stats.len() as u16;
    let usable = area.width.saturating_sub(count - 1);
    let (width, extra) = (usable / count, usable % count);
    let mut x = area.x;
    for (index, stat) in stats.iter().enumerate() {
        let tile = Rect {
            x,
            width: width + u16::from((index as u16) < extra),
            ..area
        };
        x = tile.right() + 1;
        let (tile, _) = take_top(tile, STAT_HEIGHT - 1);
        tiles.push(tile);
        fill(frame, tile, theme.surface());
        for y in tile.top()..tile.bottom() {
            if let Some(cell) = frame.buffer_mut().cell_mut((tile.x, y)) {
                cell.set_symbol(glyph::BAR).set_fg(stat.color);
            }
        }
        // La banda de color ocupa la primera columna.
        let inner = Rect {
            x: tile.x + 2.min(tile.width),
            width: tile.width.saturating_sub(3),
            ..tile
        };
        let width = inner.width as usize;
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(fit(stat.label, width), theme.muted())),
                Line::from(Span::styled(
                    fit(&stat.value, width),
                    theme.fg(stat.color).add_modifier(Modifier::BOLD),
                )),
                Line::from(fit_spans(stat.detail.clone(), width)),
            ]),
            inner,
        );
    }
    tiles
}

// ── Indicadores ─────────────────────────────────────────────────────────

/// Barra de progreso fina: `━━━━━━────`.
pub fn progress(ratio: f64, width: usize, color: Color, theme: &Theme) -> Vec<Span<'static>> {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let filled = (ratio * width as f64).round() as usize;
    vec![
        Span::styled(glyph::FILL.repeat(filled), Style::default().fg(color)),
        Span::styled(
            glyph::HRULE.repeat(width.saturating_sub(filled)),
            theme.rule(),
        ),
    ]
}

/// Barra de progreso sobre un carril del mismo grosor. Lo empezado se ve
/// siempre y lo que no está terminado nunca parece lleno.
pub fn gauge(ratio: f64, width: usize, color: Color, theme: &Theme) -> Vec<Span<'static>> {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut filled = (ratio * width as f64).round() as usize;
    if ratio > 0.0 {
        filled = filled.max(1);
    }
    if ratio < 1.0 {
        filled = filled.min(width.saturating_sub(1));
    }
    let filled = filled.min(width);
    vec![
        Span::styled(glyph::FILL.repeat(filled), theme.fg(color)),
        Span::styled(glyph::FILL.repeat(width - filled), theme.rule()),
    ]
}

/// Barra de bloques gruesa para métricas destacadas: `█████░░░`.
pub fn meter(ratio: f64, width: usize, color: Color, theme: &Theme) -> Vec<Span<'static>> {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let eighths = (ratio * width as f64 * 8.0).round() as usize;
    let full = eighths / 8;
    let partial = eighths % 8;
    let mut filled = "█".repeat(full);
    if partial > 0 && full < width {
        filled.push_str(["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"][partial]);
    }
    let used = full + usize::from(partial > 0 && full < width);
    vec![
        Span::styled(filled, Style::default().fg(color)),
        Span::styled("·".repeat(width.saturating_sub(used)), theme.rule()),
    ]
}

/// Sparkline de una fila con bloques `▁▂▃▄▅▆▇█`.
pub fn sparkline(values: &[i64], color: Color, theme: &Theme) -> Vec<Span<'static>> {
    let max = values.iter().copied().max().unwrap_or(0).max(1);
    values
        .iter()
        .map(|value| {
            if *value <= 0 {
                Span::styled("▁", theme.rule())
            } else {
                let index = ((*value as f64 / max as f64) * 7.0).round() as usize;
                Span::styled(glyph::SPARK[index.min(7)], Style::default().fg(color))
            }
        })
        .collect()
}

/// Gráfico de barras verticales con bloques de octavos. Dibuja una barra
/// por valor, con su etiqueta debajo; la barra resaltada usa `highlight`.
#[allow(clippy::too_many_arguments)]
pub fn bar_chart(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    values: &[i64],
    labels: &[String],
    color: Color,
    highlight: Option<usize>,
    bar_width: u16,
) {
    if area.height < 2 || values.is_empty() {
        return;
    }
    let chart_height = area.height - 1;
    let max = values.iter().copied().max().unwrap_or(0).max(1) as f64;
    let slot = (area.width / values.len() as u16).max(bar_width + 1);
    let buffer = frame.buffer_mut();
    for (index, value) in values.iter().enumerate() {
        let x = area.x + slot * index as u16;
        if x + bar_width > area.right() {
            break;
        }
        let eighths = ((*value as f64 / max) * chart_height as f64 * 8.0).round() as u16;
        let bar_color = if highlight == Some(index) {
            theme.warning
        } else {
            color
        };
        for row in 0..chart_height {
            let y = area.y + chart_height - 1 - row;
            let level = eighths.saturating_sub(row * 8).min(8);
            let (symbol, style) = if level == 0 {
                if row == 0 {
                    ("▁", Style::default().fg(theme.border))
                } else {
                    (" ", Style::default())
                }
            } else {
                (
                    glyph::SPARK[(level - 1) as usize],
                    Style::default().fg(bar_color),
                )
            };
            for dx in 0..bar_width {
                if let Some(cell) = buffer.cell_mut((x + dx, y)) {
                    cell.set_symbol(symbol).set_style(style);
                }
            }
        }
        if let Some(label) = labels.get(index) {
            let label = fit(label, slot as usize);
            let style = if highlight == Some(index) {
                theme.fg(theme.warning)
            } else {
                theme.faint()
            };
            buffer.set_string(x, area.bottom() - 1, label, style);
        }
    }
}

/// Punto de estado coloreado.
pub fn dot(color: Color) -> Span<'static> {
    Span::styled(glyph::DOT, Style::default().fg(color))
}

/// Etiqueta con fondo, para modos y marcas.
pub fn pill(text: &str, fg: Color, bg: Color) -> Span<'static> {
    Span::styled(
        format!(" {text} "),
        Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
    )
}

/// Línea `etiqueta  valor` con la etiqueta apagada y alineada.
pub fn field(
    label: &str,
    value: Vec<Span<'static>>,
    label_width: usize,
    theme: &Theme,
) -> Line<'static> {
    let mut spans = vec![Span::styled(pad(label, label_width), theme.muted())];
    spans.extend(value);
    Line::from(spans)
}

// ── Atajos ──────────────────────────────────────────────────────────────

/// Pista de teclado: tecla destacada y descripción apagada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hint {
    pub key: &'static str,
    pub label: &'static str,
}

impl Hint {
    pub const fn new(key: &'static str, label: &'static str) -> Self {
        Self { key, label }
    }

    pub fn width(&self) -> usize {
        text_width(self.key) + 1 + text_width(self.label)
    }

    pub fn spans(&self, theme: &Theme) -> Vec<Span<'static>> {
        vec![
            Span::styled(self.key, theme.key()),
            Span::styled(format!(" {}", self.label), theme.muted()),
        ]
    }
}

/// Tantas pistas como quepan en `width`, separadas por dos espacios.
pub fn hints_line(hints: &[Hint], width: usize, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut used = 0;
    for hint in hints {
        let extra = if spans.is_empty() { 0 } else { 3 };
        if used + extra + hint.width() > width {
            break;
        }
        if extra > 0 {
            spans.push(Span::styled("   ", theme.muted()));
        }
        spans.extend(hint.spans(theme));
        used += extra + hint.width();
    }
    spans
}

// ── Listas ──────────────────────────────────────────────────────────────

/// Fila de lista con contenido a la izquierda y metadatos a la derecha.
pub struct Row {
    pub left: Vec<Span<'static>>,
    pub right: Vec<Span<'static>>,
    /// Título o separador: no se puede elegir.
    fixed: bool,
}

impl Row {
    pub fn new(left: Vec<Span<'static>>) -> Self {
        Self {
            left,
            right: Vec::new(),
            fixed: false,
        }
    }

    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    pub fn right(mut self, right: Vec<Span<'static>>) -> Self {
        self.right = right;
        self
    }
}

/// Desplazamiento que mantiene visible el elemento seleccionado.
pub fn scroll_offset(selected: usize, len: usize, height: usize) -> usize {
    if height == 0 || len <= height {
        return 0;
    }
    let half = height / 2;
    selected.saturating_sub(half).min(len - height)
}

/// Apunta las filas visibles para el ratón, contando solo las que se pueden
/// elegir.
fn pointable(area: Rect, rows: &[Row], selected: Option<usize>, offset: usize, focused: bool) {
    let height = area.height as usize;
    let place = |index: usize| rows[..index].iter().filter(|row| !row.fixed).count();
    let current = selected.map_or(0, |index| place(index.min(rows.len())));
    let mut next = place(offset);
    for (y, row) in rows.iter().skip(offset).take(height).enumerate() {
        let line = Rect::new(area.x, area.y + y as u16, area.width, 1);
        if row.fixed {
            continue;
        }
        let delta = next as isize - current as isize;
        mouse::on(line, Click::Row { delta, focused });
        next += 1;
    }
    mouse::scroll(mouse::Scroll {
        area,
        before: current,
        after: place(rows.len()).saturating_sub(current + 1),
        // Lo que cabe entero se recorre de uno en uno.
        step: if rows.len() > height { 3 } else { 1 },
        offset,
        focused,
    });
}

/// Lista sin bordes. La fila seleccionada se eleva y lleva una barra
/// lateral: de acento si la lista tiene el foco, gris si no.
pub fn list(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    rows: Vec<Row>,
    selected: Option<usize>,
    focused: bool,
) {
    if area.height == 0 || area.width < 4 {
        return;
    }
    let height = area.height as usize;
    let total = rows.len();
    let current = selected.unwrap_or(0);
    // Con el último elemento se enseña también lo que cierra la lista.
    let closing = rows.iter().skip(current + 1).all(|row| row.fixed);
    let (offset, end) = if closing {
        let offset = total.saturating_sub(height).min(current);
        (offset, (offset + height).min(total).saturating_sub(1))
    } else {
        (scroll_offset(current, total, height), current)
    };
    let offset = mouse::pinned(area)
        .filter(|pinned| {
            let visible = *pinned..pinned + height;
            visible.end <= total && visible.contains(&current) && visible.contains(&end)
        })
        .unwrap_or(offset);
    pointable(area, &rows, selected, offset, focused);
    // Se reserva la última columna para el indicador de desplazamiento.
    let width = area.width as usize - if total > height { 3 } else { 2 };
    for (index, row) in rows.into_iter().enumerate().skip(offset).take(height) {
        let y = area.y + (index - offset) as u16;
        let line_area = Rect::new(area.x, y, area.width, 1);
        let is_selected = selected == Some(index);
        let marker = if is_selected {
            Span::styled(
                glyph::BAR,
                Style::default().fg(if focused { theme.primary } else { theme.muted }),
            )
        } else {
            Span::raw(" ")
        };
        let mut spans = vec![marker, Span::raw(" ")];
        spans.extend(justify(row.left, row.right, width).spans);
        let mut paragraph = Paragraph::new(Line::from(spans));
        if is_selected {
            paragraph = paragraph.style(theme.selected());
        }
        frame.render_widget(paragraph, line_area);
    }
    // Indicador de desplazamiento discreto en el borde derecho.
    if total > height {
        let track = area.height as usize;
        let thumb = ((height * track) / total).max(1);
        let start = (offset * track) / total;
        let buffer = frame.buffer_mut();
        for row in 0..track {
            let symbol = if row >= start && row < start + thumb {
                "┃"
            } else {
                " "
            };
            if symbol != " "
                && let Some(cell) = buffer.cell_mut((area.right() - 1, area.y + row as u16))
            {
                cell.set_symbol(symbol).set_fg(theme.border);
            }
        }
    }
}

// ── Estados vacíos y modales ────────────────────────────────────────────

/// Mensaje centrado para listas vacías o pantallas sin datos.
pub fn empty_state(frame: &mut Frame, area: Rect, theme: &Theme, title: &str, hint: &str) {
    if area.height == 0 {
        return;
    }
    let width = area.width.saturating_sub(4) as usize;
    let mut lines = vec![
        Line::from(Span::styled(glyph::RING, theme.faint())),
        Line::from(""),
    ];
    for line in wrap(title, width) {
        lines.push(Line::from(Span::styled(line, theme.text())));
    }
    if !hint.is_empty() {
        for line in wrap(hint, width) {
            lines.push(Line::from(Span::styled(line, theme.muted())));
        }
    }
    let height = (lines.len() as u16).min(area.height);
    let top = area.y + area.height.saturating_sub(height) / 3;
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center),
        Rect::new(area.x, top, area.width, height),
    );
}

/// Ventana modal elevada con borde redondeado. Devuelve el área interior.
pub fn modal(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: &str,
    width: u16,
    height: u16,
) -> Rect {
    let popup = centered(width, height, area);
    mouse::cover(frame.area(), popup);
    frame.render_widget(Clear, popup);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.accent())
        .title(Line::from(vec![
            Span::raw(" "),
            Span::styled(title.to_string(), theme.accent_bold()),
            Span::raw(" "),
        ]))
        .style(theme.elevated());
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    inset(inner, 1, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_respects_width_and_adds_ellipsis() {
        assert_eq!(fit("hola", 10), "hola");
        assert_eq!(fit("programación", 6), "progr…");
        assert_eq!(text_width(&fit("añadir elementos", 7)), 7);
        assert_eq!(fit("abc", 0), "");
    }

    #[test]
    fn pad_fills_to_width() {
        assert_eq!(pad("ab", 4), "ab  ");
        assert_eq!(pad_left("ab", 4), "  ab");
        assert_eq!(text_width(&pad("abcdef", 4)), 4);
    }

    #[test]
    fn wrap_breaks_on_words_and_long_tokens() {
        assert_eq!(wrap("uno dos tres", 7), vec!["uno dos", "tres"]);
        assert_eq!(wrap("abcdefgh", 3), vec!["abc", "def", "gh"]);
        assert_eq!(wrap("", 5), vec![""]);
    }

    #[test]
    fn scroll_keeps_selection_visible() {
        assert_eq!(scroll_offset(0, 50, 10), 0);
        assert_eq!(scroll_offset(30, 50, 10), 25);
        assert_eq!(scroll_offset(49, 50, 10), 40);
        assert_eq!(scroll_offset(3, 5, 10), 0);
    }

    #[test]
    fn breakpoints_follow_the_spec() {
        assert_eq!(Breakpoint::of(160), Breakpoint::Full);
        assert_eq!(Breakpoint::of(120), Breakpoint::Wide);
        assert_eq!(Breakpoint::of(100), Breakpoint::Compact);
        assert_eq!(Breakpoint::of(80), Breakpoint::Minimal);
        assert_eq!(Breakpoint::of(60), Breakpoint::Tiny);
    }

    /// Dibuja una tarjeta y devuelve su texto y el área interior.
    fn drawn_card(width: u16, height: u16, title: &str, meta: &str) -> (String, Rect) {
        let backend = ratatui::backend::TestBackend::new(width, height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        let mut inner = Rect::default();
        terminal
            .draw(|frame| {
                inner = card(frame, frame.area(), &Theme::default(), title, meta, true);
            })
            .unwrap();
        let text = crate::ui::snapshot::buffer_to_text(terminal.backend().buffer());
        (text, inner)
    }

    #[test]
    fn card_has_a_rule_and_no_box() {
        let (text, inner) = drawn_card(30, 6, "Hoy", "3 notas");
        let header = text.lines().next().unwrap();
        assert!(header.starts_with("HOY ─"));
        assert!(header.ends_with("─ 3 notas"));
        assert_eq!(text_width(header), 30);
        assert_eq!(inner, Rect::new(0, 1, 30, 4));

        let (text, _) = drawn_card(22, 6, "Evolución semanal", "media 3h");
        assert!(text.contains("EVOLUCIÓN SEMANAL"));
        assert!(!text.contains("media"));
    }

    #[test]
    fn card_without_room_falls_back_to_a_section() {
        let (text, inner) = drawn_card(30, 2, "Hoy", "");
        assert!(text.starts_with("HOY"));
        assert_eq!(inner, Rect::new(0, 1, 30, 1));
    }

    #[test]
    fn justify_places_meta_on_the_right() {
        let line = justify(vec![Span::raw("a")], vec![Span::raw("b")], 5);
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        assert_eq!(text, "a   b");
    }
}
