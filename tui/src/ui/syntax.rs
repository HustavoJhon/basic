//! Resaltado de sintaxis ligero, sin dependencias.
//!
//! No es un analizador completo: reconoce comentarios, cadenas, números,
//! palabras clave, tipos y llamadas a funciones, que es lo que ayuda a leer
//! código en una terminal. Lo comparten el lector Markdown y el editor.

use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use super::theme::Theme;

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
            "sh" | "bash" | "zsh" | "shell" | "console" | "fish" => Self::Shell,
            "sql" | "sqlite" | "mysql" => Self::Sql,
            "json" | "jsonc" | "toml" | "yaml" | "yml" => Self::Json,
            "c" | "cpp" | "c++" | "h" | "java" | "go" | "kotlin" | "swift" | "dart" => Self::CLike,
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
                "void",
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
                "int",
                "long",
                "double",
                "float",
                "decimal",
                "string",
                "bool",
                "char",
                "object",
                "byte",
                "uint",
                "ulong",
                "short",
                "where",
                "select",
                "from",
                "orderby",
                "let",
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
            ],
            Self::Json | Self::Plain => &[],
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
            Self::Json | Self::Plain => &[],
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

/// Estado que cruza líneas (comentarios de bloque).
#[derive(Debug, Default, Clone, Copy)]
pub struct LineState {
    in_block_comment: bool,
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
    let comment = base.fg(theme.muted).add_modifier(Modifier::ITALIC);
    let string = base.fg(theme.green);
    let number = base.fg(theme.purple);
    let keyword = base.fg(theme.red);
    let kind = base.fg(theme.primary);
    let function = base.fg(theme.aqua);
    let variable = base.fg(theme.blue);
    let punctuation = base.fg(theme.muted);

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
        if character == '"' || character == '\'' || (character == '`' && lang == Lang::JavaScript) {
            let start = index;
            index += 1;
            while index < chars.len() && chars[index] != character {
                if chars[index] == '\\' {
                    index += 1;
                }
                index += 1;
            }
            index = (index + 1).min(chars.len());
            let style = if lang == Lang::Json && next_non_space(&chars, index) == Some(':') {
                variable
            } else {
                string
            };
            push(chars[start..index].iter().collect(), style);
            continue;
        }
        if character.is_ascii_digit() {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric()
                    || chars[index] == '.'
                    || chars[index] == '_')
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
            } else if next_non_space(&chars, index) == Some('(') {
                function
            } else if word.chars().next().is_some_and(char::is_uppercase)
                && !matches!(lang, Lang::Shell | Lang::Sql | Lang::Json)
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
        if "{}[]();,.:<>=+-*/%!&|?".contains(character) {
            push(character.to_string(), punctuation);
        } else {
            push(character.to_string(), base);
        }
        index += 1;
    }
    spans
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
        let theme = Theme::gruvbox_dark();
        let mut state = LineState::default();
        highlight(line, lang, &mut state, &theme, Style::default())
            .into_iter()
            .map(|span| (span.content.to_string(), span.style.fg))
            .collect()
    }

    #[test]
    fn csharp_keywords_strings_and_comments() {
        let theme = Theme::gruvbox_dark();
        let spans = kinds("var x = \"hola\"; // fin", Lang::CSharp);
        assert_eq!(spans[0], ("var".to_string(), Some(theme.red)));
        assert!(spans.contains(&("\"hola\"".to_string(), Some(theme.green))));
        assert_eq!(spans.last().unwrap().0, "// fin");
    }

    #[test]
    fn calls_and_types_are_distinguished() {
        let theme = Theme::gruvbox_dark();
        let spans = kinds("Console.WriteLine(1)", Lang::CSharp);
        assert_eq!(spans[0], ("Console".to_string(), Some(theme.primary)));
        assert!(spans.contains(&("WriteLine".to_string(), Some(theme.aqua))));
        assert!(spans.contains(&("1".to_string(), Some(theme.purple))));
    }

    #[test]
    fn block_comments_span_lines() {
        let theme = Theme::gruvbox_dark();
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
        assert_eq!(spans.last().unwrap().style.fg, Some(theme.red));
    }

    #[test]
    fn languages_resolve_from_fence_names() {
        assert_eq!(Lang::from_name("csharp"), Lang::CSharp);
        assert_eq!(Lang::from_name("TypeScript"), Lang::JavaScript);
        assert_eq!(Lang::from_name("bash"), Lang::Shell);
        assert_eq!(Lang::from_name("desconocido"), Lang::Plain);
    }
}
