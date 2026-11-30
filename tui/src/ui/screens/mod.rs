//! Una vista por pantalla. Cada vista recibe el área de contenido (sin las
//! barras superior e inferior) y decide su distribución según el ancho.

mod code_lab;
pub mod dashboard;
mod exercise;
mod explore;
mod learn;
mod legacy;
mod lesson;
mod pomodoro;
mod reader;
mod review;
mod widgets;

use ratatui::Frame;
use ratatui::layout::Rect;

use crate::app::{App, Screen};

use super::{Theme, UiState};

pub fn draw(frame: &mut Frame, area: Rect, app: &App, ui: &UiState, theme: &Theme) {
    match app.screen {
        Screen::Dashboard => dashboard::draw(frame, area, app, ui, theme),
        Screen::Explore => explore::draw(frame, area, app, ui, theme),
        Screen::Reader => reader::draw(frame, area, app, ui, theme),
        Screen::Learn => learn::draw(frame, area, app, ui, theme),
        Screen::Review => review::draw(frame, area, app, ui, theme),
        Screen::Pomodoro => pomodoro::draw(frame, area, app, ui, theme),
        Screen::Stats => legacy::draw_stats(frame, area, app, theme),
        Screen::CodeLab => code_lab::draw(frame, area, app, ui, theme),
        Screen::Exercise => exercise::draw(frame, area, app, ui, theme),
        Screen::Lesson => lesson::draw(frame, area, app, ui, theme),
        Screen::ConceptReview => review::draw(frame, area, app, ui, theme),
    }
}
