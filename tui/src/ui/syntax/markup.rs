//! Resaltado de HTML y CSS, también con `<style>` y `<script>` en la página.

use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use super::{Lang, LineState, Theme};

/// Dónde se está: cambia dentro de una línea y se conserva entre líneas.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Text,
    Comment,
    Tag,
    Css,
    Script,
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct State {
    mode: Mode,
    /// Modo al cerrar la etiqueta actual: `<style>` lleva a CSS.
    content: Mode,
    /// Comilla de un atributo que sigue en la línea siguiente.
    quote: Option<char>,
    /// Llaves abiertas en CSS.
    depth: usize,
    /// Entre los dos puntos y el punto y coma de una propiedad.
    value: bool,
}

struct Painter<'a> {
    theme: &'a Theme,
    base: Style,
    spans: Vec<Span<'static>>,
}

impl Painter<'_> {
    fn push(&mut self, text: &str, style: Style) {
        if text.is_empty() {
            return;
        }
        match self.spans.last_mut() {
            Some(last) if last.style == style => last.content.to_mut().push_str(text),
            _ => self.spans.push(Span::styled(text.to_string(), style)),
        }
    }

    fn comment(&mut self, text: &str) {
        let style = self.base.fg(self.theme.syntax.comment);
        self.push(text, style.add_modifier(Modifier::ITALIC));
    }

    fn punctuation(&mut self, text: &str) {
        self.push(text, self.base.fg(self.theme.syntax.punctuation));
    }
}

pub(super) fn highlight(
    line: &str,
    lang: Lang,
    state: &mut LineState,
    theme: &Theme,
    base: Style,
) -> Vec<Span<'static>> {
    let mut painter = Painter {
        theme,
        base,
        spans: Vec::new(),
    };
    if lang == Lang::Css {
        state.markup.mode = Mode::Css;
    }
    let mut rest = line;
    while !rest.is_empty() {
        let used = match state.markup.mode {
            Mode::Text => text(rest, &mut state.markup, &mut painter),
            Mode::Comment => {
                let end = rest.find("-->").map(|at| at + 3);
                if end.is_some() {
                    state.markup.mode = Mode::Text;
                }
                let end = end.unwrap_or(rest.len());
                painter.comment(&rest[..end]);
                end
            }
            Mode::Tag => tag(rest, &mut state.markup, &mut painter),
            Mode::Css if lang == Lang::Html && rest.starts_with("</style") => {
                *state = LineState::default();
                0
            }
            Mode::Css => css(rest, state, &mut painter),
            Mode::Script => {
                let end = rest.find("</script").unwrap_or(rest.len());
                for span in super::highlight(&rest[..end], Lang::JavaScript, state, theme, base) {
                    painter.push(&span.content, span.style);
                }
                if end < rest.len() {
                    *state = LineState::default();
                }
                end
            }
        };
        rest = &rest[used..];
    }
    painter.spans
}

/// Longitud del principio de `text` que cumple la condición.
fn span_of(text: &str, valid: impl Fn(char) -> bool) -> usize {
    text.find(|character| !valid(character))
        .unwrap_or(text.len())
}

fn first_len(text: &str) -> usize {
    text.chars().next().map_or(0, char::len_utf8)
}

/// Texto hasta la siguiente etiqueta, incluido el nombre de esta.
fn text(rest: &str, state: &mut State, painter: &mut Painter) -> usize {
    let start = rest.find('<').unwrap_or(rest.len());
    painter.push(&rest[..start], painter.base);
    let tag = &rest[start..];
    if tag.starts_with("<!--") {
        state.mode = Mode::Comment;
        return start;
    }
    let open = if tag.starts_with("</") || tag.starts_with("<!") {
        2
    } else {
        tag.len().min(1)
    };
    let name = span_of(&tag[open..], |c| c.is_ascii_alphanumeric() || c == '-');
    if name == 0 {
        painter.push(&tag[..open], painter.base);
        return start + open;
    }
    let name = &tag[open..open + name];
    painter.punctuation(&tag[..open]);
    painter.push(name, painter.base.fg(painter.theme.syntax.keyword));
    state.mode = Mode::Tag;
    state.content = match name {
        "style" if open == 1 => Mode::Css,
        "script" if open == 1 => Mode::Script,
        _ => Mode::Text,
    };
    start + open + name.len()
}

/// Una pieza del interior de una etiqueta.
fn tag(rest: &str, state: &mut State, painter: &mut Painter) -> usize {
    let first = rest.chars().next().unwrap_or_default();
    let string = painter.base.fg(painter.theme.syntax.string);
    let opening = usize::from(state.quote.is_none());
    if let Some(quote) = state
        .quote
        .or(Some(first).filter(|first| matches!(first, '"' | '\'')))
    {
        let end = rest[opening..].find(quote).map(|at| opening + at + 1);
        state.quote = end.is_none().then_some(quote);
        let end = end.unwrap_or(rest.len());
        painter.push(&rest[..end], string);
        return end;
    }
    match first {
        '>' => {
            state.mode = state.content;
            painter.punctuation(">");
        }
        '/' => painter.punctuation("/"),
        '=' => painter.push("=", painter.base.fg(painter.theme.syntax.operator)),
        _ => {
            let space = first.is_whitespace();
            let end = span_of(rest, |c| {
                c.is_whitespace() == space && !matches!(c, '>' | '/' | '=' | '"' | '\'')
            });
            let style = if space {
                painter.base
            } else {
                painter.base.fg(painter.theme.syntax.variable)
            };
            painter.push(&rest[..end], style);
            return end;
        }
    }
    1
}

/// Una pieza de CSS.
fn css(rest: &str, state: &mut LineState, painter: &mut Painter) -> usize {
    if state.in_block_comment || rest.starts_with("/*") {
        let from = if state.in_block_comment { 0 } else { 2 };
        let end = rest[from..].find("*/").map(|at| from + at + 2);
        state.in_block_comment = end.is_none();
        let end = end.unwrap_or(rest.len());
        painter.comment(&rest[..end]);
        return end;
    }
    let colors = &painter.theme.syntax;
    let base = painter.base;
    let state = &mut state.markup;
    let first = rest.chars().next().unwrap_or_default();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    let digit = rest
        .trim_start_matches(['-', '+'])
        .trim_start_matches('.')
        .starts_with(|c: char| c.is_ascii_digit());

    let (end, style) = match first {
        '"' | '\'' => {
            let end = rest[1..].find(first).map_or(rest.len(), |at| at + 2);
            (end, base.fg(colors.string))
        }
        '{' | '}' | ';' => {
            match first {
                '{' => state.depth += 1,
                '}' => state.depth = state.depth.saturating_sub(1),
                _ => {}
            }
            state.value = false;
            (1, base.fg(colors.punctuation))
        }
        '@' => (1 + span_of(&rest[1..], is_word), base.fg(colors.keyword)),
        '#' if state.value => (1 + span_of(&rest[1..], is_word), base.fg(colors.number)),
        '0'..='9' | '-' | '+' | '.' if digit => {
            let end = 1 + span_of(&rest[1..], |c| is_word(c) || matches!(c, '.' | '%'));
            (end, base.fg(colors.number))
        }
        _ if is_word(first) => {
            let end = span_of(rest, is_word);
            let after = &rest[end..];
            let style = if after.starts_with('(') {
                base.fg(colors.function)
            } else if state.value {
                if rest.starts_with("--") {
                    base.fg(colors.variable)
                } else {
                    base
                }
            } else if state.depth > 0 && is_declaration(after) {
                painter.push(&rest[..end], base.fg(colors.variable));
                painter.punctuation(":");
                state.value = true;
                return end + 1;
            } else {
                base.fg(colors.kind)
            };
            (end, style)
        }
        '>' | '+' | '~' | '*' | '/' | '=' => (1, base.fg(colors.operator)),
        _ if first.is_whitespace() => (first_len(rest), base),
        _ => (first_len(rest), base.fg(colors.punctuation)),
    };
    painter.push(&rest[..end], style);
    end
}

/// `true` si lo que sigue a un nombre lo convierte en propiedad:
/// `color: red` o `color:red;`, pero no `a:hover {`.
fn is_declaration(after: &str) -> bool {
    after.strip_prefix(':').is_some_and(|value| {
        value.is_empty() || value.starts_with(' ') || value.trim_end().ends_with([';', '}'])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Color;

    fn paint(lines: &[&str], lang: Lang) -> Vec<(String, Option<Color>)> {
        let theme = Theme::default();
        let mut state = LineState::default();
        let mut result = Vec::new();
        for line in lines {
            let spans = super::super::highlight(line, lang, &mut state, &theme, Style::default());
            let text: String = spans.iter().map(|span| span.content.as_ref()).collect();
            assert_eq!(text, *line, "el resaltado no cambia el texto");
            result.extend(
                spans
                    .into_iter()
                    .map(|span| (span.content.trim().to_string(), span.style.fg)),
            );
        }
        result
    }

    #[test]
    fn a_page_mixes_html_css_and_javascript() {
        let colors = Theme::default().syntax;
        let spans = paint(
            &[
                "<!doctype html>",
                "<!-- un",
                "comentario --><p class=\"a",
                "b\" hidden>Hola 1 < 2</p>",
                "<style>",
                "  a:hover, .b { color: #fff; margin: -1.5em; } /* fin",
                "  */ @media (min-width: 700px) {",
                "    li:hover {",
                "      width: calc(100% - var(--x));",
                "    }",
                "  }",
                "</style><b>Texto</b>",
                "<script>const x = `a",
                "b`; return</script><i>",
            ],
            Lang::Html,
        );
        for (text, color) in [
            ("doctype", colors.keyword),
            ("<!-- un", colors.comment),
            ("comentario -->", colors.comment),
            ("class", colors.variable),
            ("\"a", colors.string),
            ("b\"", colors.string),
            ("hidden", colors.variable),
            ("hover", colors.kind),
            ("color", colors.variable),
            ("#fff", colors.number),
            ("-1.5em", colors.number),
            ("/* fin", colors.comment),
            ("@media", colors.keyword),
            ("li", colors.kind),
            ("width", colors.variable),
            ("calc", colors.function),
            ("--x", colors.variable),
            ("const", colors.keyword),
            ("return", colors.keyword),
            ("i", colors.keyword),
        ] {
            assert!(
                spans.contains(&(text.to_string(), Some(color))),
                "{text}: {spans:?}"
            );
        }
        assert!(spans.contains(&("Texto".to_string(), None)));
    }

    #[test]
    fn unfinished_markup_keeps_its_text() {
        for lang in [Lang::Html, Lang::Css] {
            paint(
                &[
                    "<", "</", "<!", "< a", "<a b='ñ", "é' =/>", "<style", ">", "ñ: 'é", "#", "@",
                    "--", "/*", "*/ }}", "a:", ".", "-", "</style",
                ],
                lang,
            );
        }
    }
}
