//! Una vista por pantalla. Cada vista recibe el área de contenido (sin las
//! barras superior e inferior) y decide su distribución según el ancho.

mod career;
mod code_lab;
pub mod dashboard;
mod documents;
mod exercise;
mod hub;
mod lesson;
mod pomodoro;
mod progress;
mod reader;
mod review;
mod study;
mod technology;
mod typing;
mod widgets;

use ratatui::Frame;
use ratatui::layout::Rect;

use crate::app::{App, Screen};

use super::{Theme, UiState};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    match app.screen {
        Screen::Dashboard => dashboard::draw(frame, area, app, ui, theme),
        Screen::Learn => hub::draw(frame, area, app, ui, theme),
        Screen::Technology(id) => technology::draw(frame, area, app, ui, theme, id),
        Screen::Documents => documents::draw(frame, area, app, ui, theme),
        Screen::Reader => reader::draw(frame, area, app, ui, theme),
        Screen::Study(key) => study::draw(frame, area, app, ui, theme, key),
        Screen::Review => review::draw(frame, area, app, ui, theme),
        Screen::Pomodoro => pomodoro::draw(frame, area, app, ui, theme),
        Screen::Progress => progress::draw(frame, area, app, ui, theme),
        Screen::CodeLab => code_lab::draw(frame, area, app, ui, theme),
        Screen::Exercise => exercise::draw(frame, area, app, ui, theme),
        Screen::Lesson => lesson::draw(frame, area, app, ui, theme),
        Screen::ConceptReview => review::draw(frame, area, app, ui, theme),
        Screen::Typing => typing::draw(frame, area, app, ui, theme),
    }
}
