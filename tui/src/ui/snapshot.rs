//! Capturas de la TUI para revisión visual.
//!
//! Convierte un `Buffer` de Ratatui en HTML con los colores reales de cada
//! celda. Lo usan el ejemplo `snapshots` y las pruebas; no forma parte del
//! flujo normal de la aplicación.

use std::fmt::Write as _;

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

use super::Theme;

/// HTML autocontenido con una celda por carácter y fuente monoespaciada.
pub fn buffer_to_html(buffer: &Buffer, title: &str) -> String {
    let area = buffer.area;
    let theme = Theme::default();
    let page = css(theme.surface, theme.surface);
    let background = css(theme.bg, theme.bg);
    let mut html = String::new();
    let _ = write!(
        html,
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>body{{margin:0;background:{page};padding:16px}}\
         pre{{margin:0;font-family:'JetBrains Mono','DejaVu Sans Mono',monospace;\
         font-size:14px;line-height:18px;display:inline-block;background:{background}}}\
         span{{white-space:pre;display:inline-block;height:18px;overflow:hidden;vertical-align:top}}</style></head><body><pre>",
        escape(title)
    );
    for y in area.top()..area.bottom() {
        let mut x = area.left();
        while x < area.right() {
            let cell = &buffer[(x, y)];
            let fg = css(cell.fg, theme.fg);
            let bg = css(cell.bg, theme.bg);
            let symbol = cell.symbol();
            let width = unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
            let mut style = format!("width:{width}ch;color:{fg};background:{bg}");
            if cell.modifier.contains(Modifier::BOLD) {
                style.push_str(";font-weight:bold");
            }
            if cell.modifier.contains(Modifier::ITALIC) {
                style.push_str(";font-style:italic");
            }
            if cell.modifier.contains(Modifier::UNDERLINED) {
                style.push_str(";text-decoration:underline");
            }
            if cell.modifier.contains(Modifier::DIM) {
                style.push_str(";opacity:.6");
            }
            if cell.modifier.contains(Modifier::REVERSED) {
                style = format!("width:{width}ch;color:{bg};background:{fg}");
            }
            let _ = write!(html, "<span style=\"{style}\">{}</span>", escape(symbol));
            x += width;
        }
        html.push('\n');
    }
    html.push_str("</pre></body></html>");
    html
}

/// Texto plano del buffer, una línea por fila, útil en las pruebas.
pub fn buffer_to_text(buffer: &Buffer) -> String {
    let area = buffer.area;
    let mut text = String::new();
    for y in area.top()..area.bottom() {
        let mut x = area.left();
        while x < area.right() {
            let symbol = buffer[(x, y)].symbol();
            text.push_str(symbol);
            x += unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
        }
        text.push('\n');
    }
    text
}

/// Color CSS de una celda. La interfaz solo usa RGB; cualquier otro valor
/// (sobre todo `Reset`) se muestra con el color del tema.
fn css(color: Color, fallback: Color) -> String {
    match (color, fallback) {
        (Color::Rgb(r, g, b), _) | (_, Color::Rgb(r, g, b)) => format!("#{r:02x}{g:02x}{b:02x}"),
        _ => "inherit".to_string(),
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
