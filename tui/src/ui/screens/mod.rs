//! Una vista por pantalla. Cada vista recibe el área de contenido (sin las
//! barras superior e inferior) y decide su distribución según el ancho.

mod code_lab;
pub mod dashboard;
mod documents;
mod exercise;
mod hub;
mod learn;
mod lesson;
mod pomodoro;
mod reader;
mod review;
mod stats;
mod technology;
mod widgets;

use ratatui::Frame;
use ratatui::layout::Rect;

use crate::app::{App, Screen};

use super::{Theme, UiState};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    match app.screen {
        Screen::Dashboard => dashboard::draw(frame, area, app, ui, theme),
        Screen::Explore => hub::draw(frame, area, app, ui, theme),
        Screen::Technology(id) => technology::draw(frame, area, app, ui, theme, id),
        Screen::Documents => documents::draw(frame, area, app, ui, theme),
        Screen::Reader => reader::draw(frame, area, app, ui, theme),
        Screen::Learn => learn::draw(frame, area, app, ui, theme),
        Screen::Review => review::draw(frame, area, app, ui, theme),
        Screen::Pomodoro => pomodoro::draw(frame, area, app, ui, theme),
        Screen::Stats => stats::draw(frame, area, app, ui, theme),
        Screen::CodeLab => code_lab::draw(frame, area, app, ui, theme),
        Screen::Exercise => exercise::draw(frame, area, app, ui, theme),
        Screen::Lesson => lesson::draw(frame, area, app, ui, theme),
        Screen::ConceptReview => review::draw(frame, area, app, ui, theme),
    }
}
