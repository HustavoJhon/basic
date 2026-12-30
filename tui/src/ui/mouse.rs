//! Ratón: qué hay en cada celda de la pantalla.
//!
//! Al dibujar, cada pieza apunta aquí las zonas que se pueden pulsar y qué
//! hace cada una; el evento busca la última que cubre la celda, que es la
//! que está encima. Casi todo se traduce a la tecla equivalente, así que
//! ratón y teclado recorren el mismo código y no pueden contradecirse.
//!
//! El registro es del hilo que dibuja: así los componentes no necesitan
//! recibir el estado de la interfaz solo para esto.

use std::cell::RefCell;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::app::Screen;
use crate::code_lab::domain::Difficulty;
use crate::technology::TechnologyId;

use super::components::{Hint, text_width};
use super::{ExercisePane, LessonPane, ProgressView};

/// Qué ocurre al pulsar una zona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Tapa lo que haya debajo.
    Nothing,
    /// Equivale a pulsar una tecla varias veces.
    Press(KeyEvent, usize),
    Go(Screen),
    /// Roadmap en una de sus vistas.
    Roadmap(ProgressView),
    Technology(TechnologyId),
    /// Filtros de Code Lab: lenguaje y dificultad.
    Exercises(Option<TechnologyId>, Option<Difficulty>),
    /// Fila de una lista, a tantos elementos de la elegida. La propia fila
    /// elegida se abre.
    Row {
        delta: isize,
        focused: bool,
    },
    /// Panel del ejercicio.
    Pane(ExercisePane),
    /// Texto del editor: lleva el cursor a la celda.
    Code,
    LessonPane(LessonPane),
    Question(usize),
}

/// Lista visible, para la rueda: elementos antes y después del elegido y
/// cuántos avanza cada paso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scroll {
    pub area: Rect,
    pub before: usize,
    pub after: usize,
    pub step: usize,
    /// Primera fila visible.
    pub offset: usize,
    pub focused: bool,
}

#[derive(Default)]
struct Registry {
    clicks: Vec<(Rect, Click)>,
    lists: Vec<Scroll>,
    /// Lista que no debe moverse y su primera fila visible.
    pinned: Option<(Rect, usize)>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::default();
}

/// Olvida las zonas del dibujo anterior.
pub fn clear() {
    REGISTRY.with_borrow_mut(|registry| {
        registry.clicks.clear();
        registry.lists.clear();
    });
}

pub fn on(area: Rect, click: Click) {
    REGISTRY.with_borrow_mut(|registry| registry.clicks.push((area, click)));
}

pub fn press(area: Rect, code: KeyCode) {
    on(area, Click::Press(key(code), 1));
}

/// Zona a la que se llega dando `delta` pasos con dos teclas opuestas.
pub fn steps(area: Rect, back: KeyCode, forward: KeyCode, delta: isize) {
    let code = if delta < 0 { back } else { forward };
    on(area, Click::Press(key(code), delta.unsigned_abs()));
}

pub fn scroll(list: Scroll) {
    REGISTRY.with_borrow_mut(|registry| registry.lists.push(list));
}

/// Deja quieta la lista de una celda: si se recentrara al elegir una fila, el
/// segundo clic caería en otra.
pub fn pin(column: u16, row: u16) {
    REGISTRY.with_borrow_mut(|registry| {
        registry.pinned = registry
            .lists
            .iter()
            .rev()
            .find(|list| list.area.contains((column, row).into()))
            .map(|list| (list.area, list.offset));
    });
}

/// Con el teclado, las listas vuelven a seguir a la fila elegida.
pub fn unpin() {
    REGISTRY.with_borrow_mut(|registry| registry.pinned = None);
}

pub fn pinned(area: Rect) -> Option<usize> {
    REGISTRY.with_borrow(|registry| {
        registry
            .pinned
            .filter(|(pinned, _)| *pinned == area)
            .map(|(_, offset)| offset)
    })
}

/// Una ventana superpuesta tapa todo; pulsar fuera de ella la cierra.
pub fn cover(screen: Rect, window: Rect) {
    REGISTRY.with_borrow_mut(|registry| {
        registry.lists.clear();
        registry
            .clicks
            .push((screen, Click::Press(key(KeyCode::Esc), 1)));
        registry.clicks.push((window, Click::Nothing));
    });
}

/// Zona que está encima en una celda.
pub fn at(column: u16, row: u16) -> Option<(Rect, Click)> {
    REGISTRY.with_borrow(|registry| {
        registry
            .clicks
            .iter()
            .rev()
            .find(|(area, _)| area.contains((column, row).into()))
            .copied()
    })
}

/// Lista bajo el puntero o, si no hay ninguna, la principal de la pantalla:
/// la que tiene el foco o la primera.
pub fn list_at(column: u16, row: u16) -> Option<Scroll> {
    REGISTRY.with_borrow(|registry| {
        let lists = &registry.lists;
        lists
            .iter()
            .rev()
            .find(|list| list.area.contains((column, row).into()))
            .or_else(|| lists.iter().find(|list| list.focused))
            .or_else(|| lists.first())
            .copied()
    })
}

/// Dónde está escrito un texto dentro de un área ya dibujada. Con varios
/// iguales, el último: las acciones van a la derecha de los avisos.
pub fn find(frame: &mut Frame, area: Rect, text: &str) -> Option<Rect> {
    let buffer = frame.buffer_mut();
    let area = area.intersection(buffer.area);
    (area.top()..area.bottom()).rev().find_map(|y| {
        let mut line = String::new();
        // Byte en el que empieza cada columna.
        let mut starts = Vec::new();
        let mut x = area.left();
        while x < area.right() {
            let symbol = buffer[(x, y)].symbol();
            starts.push((line.len(), x));
            line.push_str(symbol);
            x += symbol.width().max(1) as u16;
        }
        let byte = line.rfind(text)?;
        let (_, x) = starts.iter().find(|(start, _)| *start == byte)?;
        Some(Rect::new(*x, y, text_width(text) as u16, 1))
    })
}

/// Hace pulsable un texto ya dibujado.
pub fn text(frame: &mut Frame, area: Rect, text: &str, click: Click) {
    if let Some(found) = find(frame, area, text) {
        on(found, click);
    }
}

/// Hace pulsables las pistas de teclado ya dibujadas en un área.
pub fn hints(frame: &mut Frame, area: Rect, hints: &[Hint]) {
    for hint in hints {
        let Some(found) = find(frame, area, &format!("{} {}", hint.key, hint.label)) else {
            continue;
        };
        if let Some(key) = named_key(hint.key) {
            on(found, Click::Press(key, 1));
            continue;
        }
        // Parejas como `j/k` o `[ ]`: cada símbolo es una tecla.
        let keys: Vec<(u16, KeyCode)> = hint
            .key
            .chars()
            .enumerate()
            .filter(|(_, symbol)| !matches!(symbol, ' ' | '/'))
            .filter_map(|(index, symbol)| Some((index as u16, symbol_key(symbol)?)))
            .collect();
        if hint
            .key
            .chars()
            .any(|symbol| !matches!(symbol, ' ' | '/') && symbol_key(symbol).is_none())
        {
            continue;
        }
        if let [_, (_, forward)] = keys[..] {
            press(found, forward);
        }
        for (offset, code) in keys {
            let symbol = Rect {
                x: found.x + offset,
                width: 1,
                ..found
            };
            press(symbol, code);
        }
    }
}

fn symbol_key(symbol: char) -> Option<KeyCode> {
    Some(match symbol {
        '←' => KeyCode::Left,
        '→' => KeyCode::Right,
        '↑' => KeyCode::Up,
        '↓' => KeyCode::Down,
        'j' | 'k' | '[' | ']' => KeyCode::Char(symbol),
        _ => return None,
    })
}

/// Tecla que nombra una pista, si es una sola.
fn named_key(name: &str) -> Option<KeyEvent> {
    let code = match name {
        "Enter" => KeyCode::Enter,
        "Esc" => KeyCode::Esc,
        "Tab" => KeyCode::Tab,
        "Espacio" => KeyCode::Char(' '),
        "F5" => KeyCode::F(5),
        "F6" => KeyCode::F(6),
        "Ctrl+S" => return Some(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
        _ => {
            let mut symbols = name.chars();
            match (symbols.next(), symbols.next()) {
                (Some(symbol), None) => KeyCode::Char(symbol),
                _ => return None,
            }
        }
    };
    Some(key(code))
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
