//! Capturas de la TUI para revisión visual.
//!
//! Convierte un `Buffer` de Ratatui en HTML con los colores reales de cada
//! celda. Lo usan el ejemplo `snapshots` y las pruebas; no forma parte del
//! flujo normal de la aplicación.

use std::fmt::Write as _;

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

/// HTML autocontenido con una celda por carácter y fuente monoespaciada.
pub fn buffer_to_html(buffer: &Buffer, title: &str) -> String {
    let area = buffer.area;
    let mut html = String::new();
    let _ = write!(
        html,
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>body{{margin:0;background:#1d2021;padding:16px}}\
         pre{{margin:0;font-family:'JetBrains Mono','DejaVu Sans Mono',monospace;\
         font-size:14px;line-height:18px;display:inline-block;background:#282828}}\
         span{{white-space:pre;display:inline-block;height:18px;vertical-align:top}}</style></head><body><pre>",
        escape(title)
    );
    for y in area.top()..area.bottom() {
        let mut x = area.left();
        while x < area.right() {
            let cell = &buffer[(x, y)];
            let fg = css(cell.fg, "#ebdbb2");
            let bg = css(cell.bg, "#282828");
            let mut style = format!("color:{fg};background:{bg}");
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
                style = format!("color:{bg};background:{fg}");
            }
            let symbol = cell.symbol();
            let width = unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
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

fn css(color: Color, fallback: &str) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Reset => fallback.to_string(),
        Color::Black => "#282828".into(),
        Color::Red | Color::LightRed => "#fb4934".into(),
        Color::Green | Color::LightGreen => "#b8bb26".into(),
        Color::Yellow | Color::LightYellow => "#fabd2f".into(),
        Color::Blue | Color::LightBlue => "#83a598".into(),
        Color::Magenta | Color::LightMagenta => "#d3869b".into(),
        Color::Cyan | Color::LightCyan => "#8ec07c".into(),
        Color::Gray | Color::DarkGray => "#928374".into(),
        Color::White => "#ebdbb2".into(),
        Color::Indexed(_) => fallback.to_string(),
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
