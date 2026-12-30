//! Editor de código reutilizable para lecciones y ejercicios.
//!
//! `tui-textarea 0.7` gestiona la edición (cursor, deshacer, selección) y
//! este módulo dibuja el resultado: numeración de líneas, línea actual,
//! resaltado de sintaxis, selección y cursor según el modo. No conoce
//! comandos de ejecución ni la persistencia.

use std::cell::Cell;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use tui_textarea::{CursorMove, TextArea};
use unicode_width::UnicodeWidthChar;

use crate::ui::Theme;
use crate::ui::syntax::{self, Lang, LineState};
use crate::ui::theme::glyph;

const TAB: usize = 4;

/// Editor de texto con estado de modificación.
pub struct CodeEditor {
    textarea: TextArea<'static>,
    theme: Theme,
    language: String,
    lang: Lang,
    baseline: String,
    dirty: bool,
    /// Líneas (desde 1) que el compilador marcó en la última ejecución.
    error_lines: Vec<usize>,
    top: Cell<usize>,
    left: Cell<usize>,
}

impl CodeEditor {
    /// Crea un editor con el código inicial. Un texto vacío produce una línea
    /// vacía, nunca cero líneas.
    pub fn new(language: &str, code: &str, theme: Theme) -> Self {
        Self {
            textarea: build_textarea(code),
            theme,
            language: language.to_string(),
            lang: Lang::from_name(language),
            baseline: code.to_string(),
            dirty: false,
            error_lines: Vec::new(),
            top: Cell::new(0),
            left: Cell::new(0),
        }
    }

    /// Sustituye el contenido y reinicia el estado de modificación.
    pub fn set_code(&mut self, code: &str) {
        self.textarea = build_textarea(code);
        self.baseline = code.to_string();
        self.dirty = false;
        self.error_lines.clear();
        self.top.set(0);
        self.left.set(0);
    }

    /// Código actual, preservando saltos de línea finales.
    pub fn code(&self) -> String {
        self.textarea.lines().join("\n")
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// Línea y columna, ambas empezando en 1 para mostrarlas al usuario.
    pub fn cursor_position(&self) -> (usize, usize) {
        let (row, column) = self.textarea.cursor();
        (row + 1, column + 1)
    }

    pub fn line_count(&self) -> usize {
        self.textarea.lines().len()
    }

    pub fn is_empty(&self) -> bool {
        self.textarea
            .lines()
            .iter()
            .all(|line| line.trim().is_empty())
    }

    /// Guarda o descarta el estado de modificación después de persistir.
    pub fn mark_saved(&mut self) {
        self.baseline = self.code();
        self.dirty = false;
    }

    /// Marca líneas con error. Se olvidan al editar, porque dejan de
    /// corresponder al código que se compiló.
    pub fn set_error_lines(&mut self, lines: Vec<usize>) {
        self.error_lines = lines;
    }

    pub fn baseline(&self) -> &str {
        &self.baseline
    }

    /// Atajos reservados para la capa de aplicación. El editor no los consume.
    pub fn is_reserved_shortcut(key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let save = key.code == KeyCode::Char('s') && ctrl;
        let run = key.code == KeyCode::Enter && ctrl;
        let note = key.code == KeyCode::Char('n') && ctrl;
        let function = matches!(key.code, KeyCode::F(5 | 6));
        save || run || note || function || key.code == KeyCode::Esc
    }

    /// Procesa una tecla. Devuelve `true` cuando pertenece al editor; los
    /// atajos reservados devuelven `false` para que la aplicación decida.
    /// Solo se marca como modificado el contenido, no el movimiento del cursor.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if Self::is_reserved_shortcut(key) {
            return false;
        }
        let before = self.code();
        self.textarea.input(key);
        if self.code() != before {
            self.dirty = self.code() != self.baseline;
            self.error_lines.clear();
        }
        true
    }

    /// Lleva el cursor a una celda del área dibujada, contada desde su
    /// esquina. Más allá del texto, a su final.
    pub fn click(&mut self, x: u16, y: u16) {
        let lines = self.textarea.lines();
        let row = (self.top.get() + y as usize).min(lines.len() - 1);
        let wanted = self.left.get() + (x as usize).saturating_sub(self.gutter());
        let line = &lines[row];
        let column = (0..line.chars().count())
            .find(|index| display_column(line, index + 1) > wanted)
            .unwrap_or(line.chars().count());
        self.textarea.cancel_selection();
        self.textarea
            .move_cursor(CursorMove::Jump(row as u16, column as u16));
    }

    /// Ancho de la numeración.
    fn gutter(&self) -> usize {
        self.line_count().to_string().len().max(2) + 2
    }

    /// Dibuja numeración y código resaltado. Con `editing`, el cursor es un
    /// bloque de acento; en modo normal, un contorno discreto. Sin `focused`,
    /// la línea actual no se resalta.
    pub fn render(&self, frame: &mut Frame<'_>, area: Rect, focused: bool, editing: bool) {
        if area.width < 4 || area.height == 0 {
            return;
        }
        let theme = &self.theme;
        let lines = self.textarea.lines();
        let (cursor_row, cursor_col) = self.textarea.cursor();
        let height = area.height as usize;
        let gutter = self.gutter();
        let width = (area.width as usize).saturating_sub(gutter + 1);

        // Ventana vertical que sigue al cursor.
        let mut top = self.top.get();
        if cursor_row < top {
            top = cursor_row;
        } else if cursor_row >= top + height {
            top = cursor_row + 1 - height;
        }
        self.top.set(top);
        // Ventana horizontal: igual, en columnas de pantalla.
        let cursor_x = display_column(&lines[cursor_row.min(lines.len() - 1)], cursor_col);
        let mut left = self.left.get();
        if cursor_x < left {
            left = cursor_x;
        } else if width > 0 && cursor_x >= left + width {
            left = cursor_x + 1 - width;
        }
        self.left.set(left);

        let selection = self.textarea.selection_range();
        let base = Style::default().fg(theme.fg).bg(theme.bg);
        let mut state = LineState::default();
        for line in lines.iter().take(top) {
            syntax::highlight(line, self.lang, &mut state, theme, base);
        }
        let buffer = frame.buffer_mut();
        for row in 0..height {
            let index = top + row;
            let y = area.y + row as u16;
            let current = index == cursor_row && focused;
            let failed = self.error_lines.contains(&(index + 1));
            let line_bg = match (failed, current) {
                (true, _) => theme.syntax.error_line,
                (false, true) => theme.syntax.current_line,
                (false, false) => theme.bg,
            };
            // Fondo de la fila.
            for x in area.left()..area.right() {
                if let Some(cell) = buffer.cell_mut((x, y)) {
                    cell.set_symbol(" ").set_style(Style::default().bg(line_bg));
                }
            }
            let Some(line) = lines.get(index) else {
                if index == lines.len() && lines.len() < height {
                    buffer.set_string(
                        area.x,
                        y,
                        format!("{:>width$} ", "~", width = gutter - 1),
                        Style::default().fg(theme.border).bg(line_bg),
                    );
                }
                continue;
            };
            let number_style = if failed {
                Style::default()
                    .fg(theme.red)
                    .bg(line_bg)
                    .add_modifier(Modifier::BOLD)
            } else if index == cursor_row {
                Style::default()
                    .fg(theme.primary)
                    .bg(line_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.faint).bg(line_bg)
            };
            buffer.set_string(
                area.x,
                y,
                format!(
                    "{:>width$} {}",
                    index + 1,
                    if failed { glyph::VRULE } else { " " },
                    width = gutter - 2
                ),
                number_style,
            );

            // Celdas visibles con su estilo, tabulaciones expandidas.
            let line_base = base.bg(line_bg);
            let spans = syntax::highlight(line, self.lang, &mut state, theme, line_base);
            let mut cells: Vec<(char, Style, usize)> = Vec::new();
            let mut char_index = 0;
            for span in spans {
                for character in span.content.chars() {
                    if character == '\t' {
                        let pad = TAB - cells.len() % TAB;
                        for _ in 0..pad {
                            cells.push((' ', span.style, char_index));
                        }
                    } else {
                        cells.push((character, span.style, char_index));
                    }
                    char_index += 1;
                }
            }
            let mut x = area.x + gutter as u16;
            let mut column = 0;
            for (character, mut style, source) in cells {
                let char_width = character.width().unwrap_or(1).max(1);
                if column < left {
                    column += char_width;
                    continue;
                }
                if column + char_width > left + width {
                    break;
                }
                if is_selected(selection, index, source) {
                    style = style.bg(theme.syntax.selection);
                }
                if index == cursor_row && source == cursor_col {
                    style = cursor_style(theme, editing, style);
                }
                buffer.set_string(x, y, character.to_string(), style);
                x += char_width as u16;
                column += char_width;
            }
            // Cursor al final de la línea.
            if index == cursor_row && cursor_col >= line.chars().count() {
                let end = display_column(line, cursor_col);
                if end >= left && end < left + width {
                    let x = area.x + (gutter + end - left) as u16;
                    if let Some(cell) = buffer.cell_mut((x, y)) {
                        let style = cursor_style(theme, editing, Style::default().bg(line_bg));
                        cell.set_symbol(" ").set_style(style);
                    }
                }
            }
        }
    }
}

fn cursor_style(theme: &Theme, editing: bool, style: Style) -> Style {
    if editing {
        style
            .fg(theme.bg)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        style.bg(theme.border)
    }
}

fn is_selected(
    selection: Option<((usize, usize), (usize, usize))>,
    row: usize,
    column: usize,
) -> bool {
    let Some(((start_row, start_col), (end_row, end_col))) = selection else {
        return false;
    };
    let after_start = row > start_row || (row == start_row && column >= start_col);
    let before_end = row < end_row || (row == end_row && column < end_col);
    after_start && before_end
}

/// Columna de pantalla de un índice de carácter, con tabulaciones.
fn display_column(line: &str, char_index: usize) -> usize {
    let mut column = 0;
    for character in line.chars().take(char_index) {
        if character == '\t' {
            column += TAB - column % TAB;
        } else {
            column += character.width().unwrap_or(1).max(1);
        }
    }
    column
}

fn build_textarea(code: &str) -> TextArea<'static> {
    let lines: Vec<String> = code.split('\n').map(str::to_string).collect();
    let mut textarea = TextArea::new(lines);
    textarea.set_tab_length(TAB as u8);
    textarea.set_hard_tab_indent(false);
    textarea
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    fn theme() -> Theme {
        Theme::default()
    }

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: ratatui::crossterm::event::KeyEventKind::Press,
            state: ratatui::crossterm::event::KeyEventState::empty(),
        }
    }

    fn rendered(editor: &CodeEditor, width: u16, height: u16, editing: bool) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| editor.render(frame, frame.area(), true, editing))
            .unwrap();
        crate::ui::snapshot::buffer_to_text(terminal.backend().buffer())
    }

    #[test]
    fn error_lines_are_marked_until_the_code_changes() {
        let mut editor = CodeEditor::new("csharp", "int a;\nint b", theme());
        editor.set_error_lines(vec![2]);
        let background = |editor: &CodeEditor| {
            let mut terminal = Terminal::new(TestBackend::new(20, 3)).unwrap();
            terminal
                .draw(|frame| editor.render(frame, frame.area(), true, false))
                .unwrap();
            let buffer = terminal.backend().buffer();
            (buffer[(19, 0)].bg, buffer[(19, 1)].bg)
        };
        let syntax = theme().syntax;
        assert_eq!(
            background(&editor),
            (syntax.current_line, syntax.error_line)
        );

        // Mover el cursor conserva la marca; escribir la quita.
        editor.handle_key(key(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(background(&editor).1, syntax.error_line);
        editor.handle_key(key(KeyCode::Char('x'), KeyModifiers::NONE));
        assert_eq!(background(&editor).1, theme().bg);
    }

    #[test]
    fn preserves_starter_code_and_starts_clean() {
        let editor = CodeEditor::new("csharp", "class A {}\n", theme());
        assert_eq!(editor.code(), "class A {}\n");
        assert!(!editor.dirty());
        assert_eq!(editor.cursor_position(), (1, 1));
    }

    #[test]
    fn typing_marks_content_as_modified() {
        let mut editor = CodeEditor::new("csharp", "class A {}", theme());
        assert!(editor.handle_key(key(KeyCode::Char('x'), KeyModifiers::empty())));
        assert_eq!(editor.code(), "xclass A {}");
        assert!(editor.dirty());
        editor.mark_saved();
        assert!(!editor.dirty());
        assert_eq!(editor.baseline(), "xclass A {}");
    }

    #[test]
    fn undoing_back_to_the_baseline_is_clean() {
        let mut editor = CodeEditor::new("csharp", "a", theme());
        editor.handle_key(key(KeyCode::Char('x'), KeyModifiers::empty()));
        assert!(editor.dirty());
        editor.handle_key(key(KeyCode::Backspace, KeyModifiers::empty()));
        assert!(!editor.dirty());
    }

    #[test]
    fn cursor_movement_does_not_mark_content_as_modified() {
        let mut editor = CodeEditor::new("csharp", "class A {}", theme());
        assert!(editor.handle_key(key(KeyCode::Right, KeyModifiers::empty())));
        assert_eq!(editor.cursor_position(), (1, 2));
        assert!(!editor.dirty());
    }

    #[test]
    fn application_shortcuts_are_not_consumed() {
        let mut editor = CodeEditor::new("csharp", "class A {}", theme());
        for key in [
            key(KeyCode::Char('s'), KeyModifiers::CONTROL),
            key(KeyCode::Enter, KeyModifiers::CONTROL),
            key(KeyCode::F(5), KeyModifiers::empty()),
            key(KeyCode::Esc, KeyModifiers::empty()),
        ] {
            assert!(!editor.handle_key(key));
        }
        assert_eq!(editor.code(), "class A {}");
        assert!(!editor.dirty());
    }

    #[test]
    fn set_code_replaces_content_and_resets_dirty_state() {
        let mut editor = CodeEditor::new("csharp", "uno", theme());
        editor.handle_key(key(KeyCode::Char('x'), KeyModifiers::empty()));
        assert!(editor.dirty());
        editor.set_code("dos\n");
        assert_eq!(editor.code(), "dos\n");
        assert!(!editor.dirty());
        assert_eq!(editor.baseline(), "dos\n");
    }

    #[test]
    fn renders_line_numbers_and_code() {
        let editor = CodeEditor::new("csharp", "class A {}\nvar b = 1;", theme());
        let text = rendered(&editor, 30, 4, true);
        assert!(text.contains(" 1  class A {}"));
        assert!(text.contains(" 2  var b = 1;"));
        assert!(text.contains('~'));
    }

    #[test]
    fn a_click_moves_the_cursor_to_its_cell() {
        let code = "\tuno\nañb\n\nfin";
        let mut editor = CodeEditor::new("csharp", code, theme());
        // La numeración ocupa cuatro columnas y la tabulación, otras cuatro.
        for (x, y, expected) in [
            (8, 0, (1, 2)),
            (5, 0, (1, 1)),
            (0, 1, (2, 1)),
            (5, 1, (2, 2)),
            (40, 1, (2, 4)),
            (9, 2, (3, 1)),
            (40, 30, (4, 4)),
        ] {
            editor.click(x, y);
            assert_eq!(editor.cursor_position(), expected, "{x},{y}");
        }
        assert!(!editor.dirty());
    }

    #[test]
    fn viewport_follows_the_cursor() {
        let code = (1..=40)
            .map(|n| format!("linea{n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut editor = CodeEditor::new("csharp", &code, theme());
        for _ in 0..30 {
            editor.handle_key(key(KeyCode::Down, KeyModifiers::empty()));
        }
        let text = rendered(&editor, 30, 5, true);
        assert!(text.contains("linea31"));
        assert!(!text.contains("linea1 "));
    }

    #[test]
    fn renders_in_a_tiny_area_without_panicking() {
        let editor = CodeEditor::new("csharp", "class A {}", theme());
        rendered(&editor, 4, 2, false);
        rendered(&editor, 2, 1, false);
    }
}
