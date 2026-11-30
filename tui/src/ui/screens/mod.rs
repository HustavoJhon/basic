//! Una vista por pantalla. Cada vista recibe el área de contenido (sin las
//! barras superior e inferior) y decide su distribución según el ancho.

pub mod dashboard;
mod explore;
mod legacy;
mod reader;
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
        Screen::Learn => legacy::draw_learn(frame, area, app, theme),
        Screen::Review => legacy::draw_review(frame, area, app, theme),
        Screen::Pomodoro => legacy::draw_pomodoro(frame, area, app, theme),
        Screen::Stats => legacy::draw_stats(frame, area, app, theme),
        Screen::CodeLab => legacy::draw_code_lab(frame, area, app, theme),
        Screen::Exercise => legacy::draw_exercise(frame, area, app, ui, theme),
        Screen::Lesson => legacy::draw_lesson(frame, area, app, theme),
        Screen::ConceptReview => legacy::draw_concept_review(frame, area, app, theme),
    }
}
