//! Resaltado de sintaxis ligero, sin dependencias.
//!
//! No es un analizador completo: reconoce comentarios, cadenas, números,
//! palabras clave, tipos y llamadas a funciones, que es lo que ayuda a leer
//! código en una terminal. Lo comparten el lector Markdown y el editor.

use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use super::theme::Theme;

mod markup;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    CSharp,
    Rust,
    JavaScript,
    Php,
    Python,
    Shell,
    Sql,
    Json,
    CLike,
    Html,
    Css,
    Plain,
}

impl Lang {
    pub fn from_name(name: &str) -> Self {
        let name = name.trim().to_lowercase();
        let name = name.split([' ', ',', '{']).next().unwrap_or("");
        match name {
            "csharp" | "cs" | "c#" => Self::CSharp,
            "rust" | "rs" => Self::Rust,
            "js" | "javascript" | "jsx" | "ts" | "typescript" | "tsx" | "mjs" => Self::JavaScript,
            "php" => Self::Php,
            "py" | "python" => Self::Python,
            "sh" | "bash" | "zsh" | "shell" | "console" | "fish" | "linux" => Self::Shell,
            "sql" | "sqlite" | "mysql" | "postgresql" | "postgres" => Self::Sql,
            "json" | "jsonc" | "toml" | "yaml" | "yml" => Self::Json,
            "c" | "cpp" | "c++" | "h" | "java" | "go" | "kotlin" | "swift" | "dart" => Self::CLike,
            "html" | "html-css" | "xml" | "svg" => Self::Html,
            "css" => Self::Css,
            _ => Self::Plain,
        }
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::CSharp => &[
                "using",
                "namespace",
                "class",
                "struct",
                "interface",
                "enum",
                "record",
                "public",
                "private",
                "protected",
                "internal",
                "static",
                "readonly",
                "const",
                "var",
                "new",
                "return",
                "if",
                "else",
                "for",
                "foreach",
                "in",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "try",
                "catch",
                "finally",
                "throw",
                "async",
                "await",
                "override",
                "virtual",
                "abstract",
                "sealed",
                "this",
                "base",
                "out",
                "ref",
                "params",
                "is",
                "as",
                "get",
                "set",
                "init",
                "yield",
                "lock",
                "where",
                "select",
                "from",
                "orderby",
                "let",
                "and",
                "or",
                "not",
                "when",
                "with",
                "typeof",
                "nameof",
                "sizeof",
                "required",
                "partial",
                "operator",
                "delegate",
                "event",
                "implicit",
                "explicit",
                "checked",
                "unchecked",
                "fixed",
                "unsafe",
                "extern",
                "goto",
                "join",
                "on",
                "equals",
                "into",
                "group",
                "by",
                "ascending",
                "descending",
                "file",
                "scoped",
                "stackalloc",
                "volatile",
            ],
            Self::Rust => &[
                "fn", "let", "mut", "pub", "use", "mod", "struct", "enum", "impl", "trait", "for",
                "in", "while", "loop", "if", "else", "match", "return", "self", "Self", "crate",
                "super", "where", "as", "ref", "move", "async", "await", "const", "static", "type",
                "dyn", "unsafe", "break", "continue", "extern",
            ],
            Self::JavaScript => &[
                "function",
                "const",
                "let",
                "var",
                "return",
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "new",
                "class",
                "extends",
                "import",
                "export",
                "from",
                "async",
                "await",
                "try",
                "catch",
                "finally",
                "throw",
                "typeof",
                "instanceof",
                "of",
                "in",
                "this",
                "super",
                "yield",
                "interface",
                "type",
                "enum",
                "implements",
                "public",
                "private",
                "readonly",
                "static",
                "delete",
            ],
            Self::Php => &[
                "function",
                "class",
                "public",
                "private",
                "protected",
                "static",
                "return",
                "if",
                "else",
                "elseif",
                "foreach",
                "as",
                "for",
                "while",
                "new",
                "echo",
                "require",
                "require_once",
                "include",
                "include_once",
                "namespace",
                "use",
                "try",
                "catch",
                "throw",
                "extends",
                "implements",
                "interface",
                "const",
                "array",
                "isset",
                "empty",
                "switch",
                "case",
                "break",
                "default",
                "fn",
                "match",
            ],
            Self::Python => &[
                "def", "class", "return", "if", "elif", "else", "for", "while", "in", "not", "and",
                "or", "import", "from", "as", "with", "try", "except", "finally", "raise",
                "lambda", "yield", "pass", "break", "continue", "global", "is", "async", "await",
                "self",
            ],
            Self::Shell => &[
                "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case",
                "esac", "function", "return", "export", "local", "sudo", "echo", "cd",
            ],
            Self::Sql => &[
                "select",
                "from",
                "where",
                "insert",
                "into",
                "values",
                "update",
                "set",
                "delete",
                "create",
                "table",
                "index",
                "join",
                "left",
                "right",
                "inner",
                "outer",
                "on",
                "group",
                "by",
                "order",
                "having",
                "limit",
                "and",
                "or",
                "not",
                "as",
                "primary",
                "key",
                "references",
                "distinct",
                "union",
                "all",
                "drop",
                "alter",
                "with",
                "case",
                "when",
                "then",
                "else",
                "end",
                "add",
                "after",
                "analyze",
                "asc",
                "before",
                "begin",
                "between",
                "cascade",
                "cast",
                "check",
                "column",
                "commit",
                "conflict",
                "constraint",
                "cross",
                "default",
                "desc",
                "do",
                "each",
                "escape",
                "except",
                "exists",
                "explain",
                "filter",
                "for",
                "foreign",
                "full",
                "if",
                "in",
                "intersect",
                "is",
                "like",
                "natural",
                "null",
                "offset",
                "over",
                "partition",
                "plan",
                "query",
                "recursive",
                "replace",
                "returning",
                "rollback",
                "row",
                "savepoint",
                "strict",
                "to",
                "transaction",
                "trigger",
                "unique",
                "using",
                "view",
                "window",
            ],
            Self::CLike => &[
                "int",
                "char",
                "void",
                "return",
                "if",
                "else",
                "for",
                "while",
                "do",
                "switch",
                "case",
                "break",
                "continue",
                "struct",
                "typedef",
                "const",
                "static",
                "class",
                "public",
                "private",
                "protected",
                "new",
                "package",
                "import",
                "func",
                "var",
                "go",
                "defer",
                "interface",
                "type",
                "extends",
                "final",
                "boolean",
                "double",
                "float",
                "long",
                "auto",
                "bool",
                "enum",
                "namespace",
                "using",
                "template",
                "typename",
                "constexpr",
                "concept",
                "requires",
                "virtual",
                "override",
                "this",
                "true",
                "false",
                "null",
                "nullptr",
                "try",
                "catch",
                "throw",
                "throws",
                "noexcept",
                "operator",
                "friend",
                "explicit",
                "mutable",
                "default",
                "delete",
                "unsigned",
                "sizeof",
                "static_assert",
                "co_await",
                "union",
                "record",
                "sealed",
                "implements",
            ],
            Self::Json | Self::Html | Self::Css | Self::Plain => &[],
        }
    }

    /// Tipos integrados que se escriben en minúscula.
    fn builtin_types(self) -> &'static [&'static str] {
        match self {
            Self::CSharp => &[
                "void", "int", "long", "double", "float", "decimal", "string", "bool", "char",
                "object", "byte", "sbyte", "uint", "ulong", "short", "ushort", "nint", "nuint",
                "dynamic",
            ],
            Self::Rust => &[
                "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128",
                "isize", "f32", "f64", "bool", "char", "str",
            ],
            _ => &[],
        }
    }

    fn constants(self) -> &'static [&'static str] {
        &[
            "true",
            "false",
            "null",
            "None",
            "True",
            "False",
            "nil",
            "undefined",
            "NULL",
        ]
    }

    fn line_comment(self) -> &'static [&'static str] {
        match self {
            Self::Python | Self::Shell => &["#"],
            Self::Php => &["//", "#"],
            Self::Sql => &["--"],
            Self::Json | Self::Html | Self::Css | Self::Plain => &[],
            _ => &["//"],
        }
    }

    fn block_comments(self) -> bool {
        matches!(
            self,
            Self::CSharp | Self::Rust | Self::JavaScript | Self::Php | Self::CLike | Self::Sql
        )
    }

    fn case_insensitive(self) -> bool {
        self == Self::Sql
    }
}

/// Estado que cruza líneas: comentarios de bloque y cadenas abiertas.
#[derive(Debug, Default, Clone, Copy)]
pub struct LineState {
    in_block_comment: bool,
    open_string: Option<StringKind>,
    markup: markup::State,
}

/// Formas de cadena que se distinguen al resaltar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StringKind {
    quote: char,
    /// Delimitador de tres comillas, como `"""` en C# y Python.
    triple: bool,
    /// Cadena textual de C# (`@"…"`): sin escapes; `""` es una comilla.
    verbatim: bool,
    /// Contiene expresiones: `{x}` en C#, `${x}` en JavaScript.
    interpolated: bool,
}

impl StringKind {
    /// Cadena que empieza en `index`, con la posición de su contenido.
    fn open(chars: &[char], index: usize, lang: Lang) -> Option<(Self, usize)> {
        let mut at = index;
        let mut verbatim = false;
        let mut interpolated = false;
        if lang == Lang::CSharp {
            while let Some(prefix @ ('$' | '@')) = chars.get(at) {
                verbatim |= *prefix == '@';
                interpolated |= *prefix == '$';
                at += 1;
            }
        }
        let quote = *chars.get(at)?;
        let valid = match quote {
            '"' => true,
            '\'' => at == index && !(lang == Lang::Rust && !is_char_literal(chars, at)),
            '`' => lang == Lang::JavaScript,
            _ => false,
        };
        if !valid {
            return None;
        }
        let triple = matches!(lang, Lang::CSharp | Lang::Python)
            && chars.get(at + 1) == Some(&quote)
            && chars.get(at + 2) == Some(&quote);
        let kind = Self {
            quote,
            triple,
            verbatim,
            interpolated: interpolated || quote == '`',
        };
        Some((kind, at + if triple { 3 } else { 1 }))
    }

    fn multiline(self) -> bool {
        self.triple || self.verbatim || self.quote == '`'
    }

    /// Fin de la cadena si se cierra en `index`.
    fn close(self, chars: &[char], index: usize) -> Option<usize> {
        if chars.get(index) != Some(&self.quote) {
            return None;
        }
        if !self.triple {
            return Some(index + 1);
        }
        let end = index + 3;
        (chars.len() >= end && chars[index..end].iter().all(|c| *c == self.quote)).then_some(end)
    }

    /// Si en `index` empieza una expresión, su contenido y dónde continúa.
    fn hole(self, chars: &[char], index: usize) -> Option<(usize, usize)> {
        if !self.interpolated {
            return None;
        }
        let start = if self.quote == '`' {
            (chars[index] == '$' && chars.get(index + 1) == Some(&'{')).then_some(index + 2)?
        } else {
            (chars[index] == '{').then_some(index + 1)?
        };
        let mut depth = 1;
        for (offset, character) in chars[start..].iter().enumerate() {
            match character {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some((start, start + offset));
            }
        }
        None
    }
}

/// Distingue `'a'` de una lifetime de Rust como `'a`.
fn is_char_literal(chars: &[char], index: usize) -> bool {
    chars.get(index + 1) == Some(&'\\') || chars.get(index + 2) == Some(&'\'')
}

/// Resalta una línea de código. `base` es el estilo del texto normal, para
/// conservar el fondo del bloque que lo contiene.
pub fn highlight(
    line: &str,
    lang: Lang,
    state: &mut LineState,
    theme: &Theme,
    base: Style,
) -> Vec<Span<'static>> {
    if lang == Lang::Plain {
        return vec![Span::styled(line.to_string(), base)];
    }
    if matches!(lang, Lang::Html | Lang::Css) {
        return markup::highlight(line, lang, state, theme, base);
    }
    let colors = &theme.syntax;
    let comment = base.fg(colors.comment).add_modifier(Modifier::ITALIC);
    let string = base.fg(colors.string);
    let number = base.fg(colors.number);
    let keyword = base.fg(colors.keyword);
    let kind = base.fg(colors.kind);
    let function = base.fg(colors.function);
    let variable = base.fg(colors.variable);
    let operator = base.fg(colors.operator);
    let punctuation = base.fg(colors.punctuation);

    let chars: Vec<char> = line.chars().collect();
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut push = |text: String, style: Style| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = spans.last_mut()
            && last.style == style
        {
            last.content.to_mut().push_str(&text);
            return;
        }
        spans.push(Span::styled(text, style));
    };
    let starts_with = |index: usize, pattern: &str| -> bool {
        pattern
            .chars()
            .enumerate()
            .all(|(offset, character)| chars.get(index + offset) == Some(&character))
    };

    let mut index = 0;
    while index < chars.len() {
        if state.in_block_comment {
            let start = index;
            while index < chars.len() && !starts_with(index, "*/") {
                index += 1;
            }
            if index < chars.len() {
                index += 2;
                state.in_block_comment = false;
            }
            push(chars[start..index].iter().collect(), comment);
            continue;
        }
        let character = chars[index];

        if lang.block_comments() && starts_with(index, "/*") {
            state.in_block_comment = true;
            push("/*".to_string(), comment);
            index += 2;
            continue;
        }
        if lang
            .line_comment()
            .iter()
            .any(|marker| starts_with(index, marker))
            && !(lang == Lang::Shell && index > 0 && chars[index - 1] == '$')
        {
            push(chars[index..].iter().collect(), comment);
            break;
        }
        let opened = match state.open_string.take() {
            Some(kind) => Some((kind, index)),
            None => StringKind::open(&chars, index, lang),
        };
        if let Some((kind, content)) = opened {
            let mut start = index;
            index = content;
            let mut closed = false;
            while index < chars.len() {
                if let Some(end) = kind.close(&chars, index) {
                    // En una cadena textual, `""` es una comilla escrita.
                    if kind.verbatim && !kind.triple && chars.get(end) == Some(&kind.quote) {
                        index = end + 1;
                        continue;
                    }
                    index = end;
                    closed = true;
                    break;
                }
                if kind.interpolated
                    && chars[index] == '{'
                    && chars.get(index + 1) == Some(&'{')
                    && kind.quote != '`'
                {
                    index += 2;
                    continue;
                }
                if let Some((from, to)) = kind.hole(&chars, index) {
                    push(chars[start..index].iter().collect(), string);
                    push(chars[index..from].iter().collect(), punctuation);
                    let inner: String = chars[from..to].iter().collect();
                    let mut nested = LineState::default();
                    for span in highlight(&inner, lang, &mut nested, theme, base) {
                        push(span.content.into_owned(), span.style);
                    }
                    push("}".to_string(), punctuation);
                    index = to + 1;
                    start = index;
                    continue;
                }
                index += if chars[index] == '\\' && !kind.verbatim && !kind.triple {
                    2
                } else {
                    1
                };
            }
            index = index.min(chars.len());
            if !closed && kind.multiline() {
                state.open_string = Some(kind);
            }
            let style = if lang == Lang::Json && next_non_space(&chars, index) == Some(':') {
                variable
            } else {
                string
            };
            push(chars[start..index].iter().collect(), style);
            continue;
        }
        // Directivas del preprocesador y atributos, al principio de la línea.
        if lang == Lang::CSharp
            && character == '#'
            && chars[..index].iter().all(|c| c.is_whitespace())
        {
            push(chars[index..].iter().collect(), operator);
            break;
        }
        if character.is_ascii_digit() {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric()
                    || chars[index] == '_'
                    // `1.5` es un número; `1..5` y `1.ToString()`, no.
                    || (chars[index] == '.'
                        && chars.get(index + 1).is_some_and(char::is_ascii_digit)))
            {
                index += 1;
            }
            push(chars[start..index].iter().collect(), number);
            continue;
        }
        if (character == '$' && matches!(lang, Lang::Php | Lang::Shell))
            || (character == '@' && lang == Lang::CSharp)
        {
            let start = index;
            index += 1;
            while index < chars.len() && (chars[index].is_alphanumeric() || chars[index] == '_') {
                index += 1;
            }
            if index == start + 1 {
                push(character.to_string(), punctuation);
            } else {
                push(chars[start..index].iter().collect(), variable);
            }
            continue;
        }
        if character.is_alphabetic() || character == '_' {
            let start = index;
            while index < chars.len() && (chars[index].is_alphanumeric() || chars[index] == '_') {
                index += 1;
            }
            let word: String = chars[start..index].iter().collect();
            let lookup = if lang.case_insensitive() {
                word.to_lowercase()
            } else {
                word.clone()
            };
            let style = if lang.keywords().contains(&lookup.as_str()) {
                keyword
            } else if lang.constants().contains(&word.as_str()) {
                number
            } else if lang.builtin_types().contains(&word.as_str()) {
                kind
            } else if next_non_space(&chars, index) == Some('(') && !names_a_type(&chars, start) {
                function
            } else if word.chars().next().is_some_and(char::is_uppercase)
                && !matches!(lang, Lang::Shell | Lang::Sql | Lang::Json)
                && !(lang == Lang::CSharp && is_member_or_short_name(&chars, start, index))
            {
                kind
            } else if lang == Lang::Rust && chars.get(index) == Some(&'!') {
                function
            } else {
                base
            };
            push(word, style);
            continue;
        }
        if "=+-*/%!&|?<>~^".contains(character) {
            push(character.to_string(), operator);
        } else if "{}[]();,.:".contains(character) {
            push(character.to_string(), punctuation);
        } else {
            push(character.to_string(), base);
        }
        index += 1;
    }
    spans
}

/// Miembros (`Console.In`) y nombres de una letra (`int X`), que en C# van en
/// mayúscula sin ser tipos. `T`, `K` y `V` suelen ser parámetros genéricos.
fn is_member_or_short_name(chars: &[char], start: usize, end: usize) -> bool {
    let member = start > 0 && chars[start - 1] == '.';
    member || (end - start == 1 && !matches!(chars[start], 'T' | 'K' | 'V'))
}

/// `true` si la palabra que empieza en `start` sigue a `new`, `class`,
/// `record` o `struct`: `new Persona()` nombra un tipo, no una función.
fn names_a_type(chars: &[char], start: usize) -> bool {
    let before: String = chars[..start].iter().collect();
    let before = before.trim_end();
    let word = before
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next();
    matches!(word, Some("new" | "class" | "record" | "struct"))
}

fn next_non_space(chars: &[char], from: usize) -> Option<char> {
    chars[from.min(chars.len())..]
        .iter()
        .copied()
        .find(|character| !character.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str, lang: Lang) -> Vec<(String, Option<ratatui::style::Color>)> {
        let theme = Theme::default();
        let mut state = LineState::default();
        highlight(line, lang, &mut state, &theme, Style::default())
            .into_iter()
            .map(|span| (span.content.to_string(), span.style.fg))
            .collect()
    }

    #[test]
    fn csharp_keywords_strings_and_comments() {
        let theme = Theme::default();
        let spans = kinds("var x = \"hola\"; // fin", Lang::CSharp);
        assert_eq!(spans[0], ("var".to_string(), Some(theme.syntax.keyword)));
        assert!(spans.contains(&("\"hola\"".to_string(), Some(theme.syntax.string))));
        assert_eq!(spans.last().unwrap().0, "// fin");
    }

    #[test]
    fn calls_and_types_are_distinguished() {
        let theme = Theme::default();
        let spans = kinds("Console.WriteLine(1)", Lang::CSharp);
        assert_eq!(spans[0], ("Console".to_string(), Some(theme.syntax.kind)));
        assert!(spans.contains(&("WriteLine".to_string(), Some(theme.syntax.function))));
        assert!(spans.contains(&("1".to_string(), Some(theme.syntax.number))));
    }

    #[test]
    fn block_comments_span_lines() {
        let theme = Theme::default();
        let mut state = LineState::default();
        highlight("/* uno", Lang::Rust, &mut state, &theme, Style::default());
        let spans = highlight(
            "dos */ let",
            Lang::Rust,
            &mut state,
            &theme,
            Style::default(),
        );
        assert_eq!(spans[0].content, "dos */");
        assert_eq!(spans.last().unwrap().style.fg, Some(theme.syntax.keyword));
    }

    fn color_of(spans: &[(String, Option<ratatui::style::Color>)], text: &str) -> String {
        let syntax = Theme::default().syntax;
        let color = spans
            .iter()
            .find(|(content, _)| content == text)
            .unwrap_or_else(|| panic!("falta {text:?} en {spans:?}"))
            .1;
        [
            ("keyword", syntax.keyword),
            ("string", syntax.string),
            ("number", syntax.number),
            ("function", syntax.function),
            ("kind", syntax.kind),
            ("operator", syntax.operator),
            ("punctuation", syntax.punctuation),
        ]
        .into_iter()
        .find(|(_, value)| Some(*value) == color)
        .map_or("texto", |(name, _)| name)
        .to_string()
    }

    #[test]
    fn csharp_tokens_have_their_own_role() {
        let spans = kinds("int total = new Caja(3).Sumar(1.5m);", Lang::CSharp);
        for (text, role) in [
            ("int", "kind"),
            ("=", "operator"),
            ("new", "keyword"),
            ("Caja", "kind"),
            ("3", "number"),
            ("Sumar", "function"),
            ("1.5m", "number"),
        ] {
            assert_eq!(color_of(&spans, text), role, "{text}");
        }

        let spans = kinds(
            "record Punto(int X, List<T> Y) { Console.In; }",
            Lang::CSharp,
        );
        for (text, role) in [
            ("Punto", "kind"),
            ("T", "kind"),
            (" X", "texto"),
            ("Console", "kind"),
            ("In", "texto"),
        ] {
            assert_eq!(color_of(&spans, text), role, "{text}");
        }
    }

    #[test]
    fn interpolated_strings_highlight_their_expressions() {
        let spans = kinds("$\"Total: {suma + 1} {{x}}\"", Lang::CSharp);
        assert_eq!(color_of(&spans, "$\"Total: "), "string");
        assert_eq!(color_of(&spans, "+"), "operator");
        assert_eq!(color_of(&spans, "1"), "number");
        assert_eq!(color_of(&spans, " {{x}}\""), "string");
    }

    #[test]
    fn verbatim_and_raw_strings_span_lines() {
        let theme = Theme::default();
        for (first, last) in [
            ("var a = @\"uno", "dos \"\" tres\";"),
            ("var a = \"\"\"", "dos\"\"\";"),
        ] {
            let mut state = LineState::default();
            highlight(first, Lang::CSharp, &mut state, &theme, Style::default());
            let spans = highlight(last, Lang::CSharp, &mut state, &theme, Style::default());
            assert_eq!(spans.len(), 2, "{spans:?}");
            assert_eq!(spans[0].style.fg, Some(theme.syntax.string));
            assert_eq!(spans[1].content, ";");
        }
    }

    #[test]
    fn an_unclosed_simple_string_ends_with_its_line() {
        let theme = Theme::default();
        let mut state = LineState::default();
        highlight(
            "var a = \"uno",
            Lang::CSharp,
            &mut state,
            &theme,
            Style::default(),
        );
        let spans = highlight("return", Lang::CSharp, &mut state, &theme, Style::default());
        assert_eq!(spans[0].style.fg, Some(theme.syntax.keyword));
    }

    #[test]
    fn rust_lifetimes_are_not_strings() {
        let spans = kinds("fn f<'a>(x: &'a str) -> char { 'x' }", Lang::Rust);
        assert_eq!(color_of(&spans, "str"), "kind");
        assert_eq!(color_of(&spans, "'x'"), "string");
    }

    #[test]
    fn highlighting_never_changes_the_text() {
        for line in [
            "$@\"a {b(\"c\")} \\\" d",
            "$\"{",
            "$",
            "@",
            "'",
            "\"\\",
            "`${a}${",
            "0..5 1. #if ñ\t'é'",
            "\"\"\"",
        ] {
            for lang in [
                Lang::CSharp,
                Lang::Rust,
                Lang::JavaScript,
                Lang::Python,
                Lang::Php,
            ] {
                let text: String = kinds(line, lang)
                    .into_iter()
                    .map(|(text, _)| text)
                    .collect();
                assert_eq!(text, line, "{lang:?}");
            }
        }
    }

    #[test]
    fn cpp_keywords_are_highlighted() {
        let words = kinds(
            "template typename constexpr auto return nombre",
            Lang::CLike,
        );
        let color = |word: &str| {
            words
                .iter()
                .find(|(text, _)| text.trim() == word)
                .unwrap()
                .1
        };
        for keyword in ["template", "typename", "constexpr", "auto"] {
            assert_eq!(color(keyword), color("return"), "{keyword}");
        }
        assert_ne!(color("nombre"), color("return"));
    }

    #[test]
    fn languages_resolve_from_fence_names() {
        assert_eq!(Lang::from_name("csharp"), Lang::CSharp);
        assert_eq!(Lang::from_name("TypeScript"), Lang::JavaScript);
        assert_eq!(Lang::from_name("bash"), Lang::Shell);
        assert_eq!(Lang::from_name("linux"), Lang::Shell);
        assert_eq!(Lang::from_name("html-css"), Lang::Html);
        assert_eq!(Lang::from_name("postgresql"), Lang::Sql);
        assert_eq!(Lang::from_name("desconocido"), Lang::Plain);
    }
}
