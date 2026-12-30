//! Traducción de teclas y clics a acciones. El orden de prioridad es:
//! confirmaciones → búsqueda global → menú de acciones → ayuda → ventana de
//! nota → selector de lección → filtro → texto de mecanografía → pantalla
//! actual → atajos globales.

use std::time::Instant;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::app::explorer::TechnologyView;
use crate::app::{App, ExploreFilter, Screen};
use crate::code_lab::domain::NoteItemType;
use crate::code_lab::ui::editor::CodeEditor;
use crate::domain::ReviewRating;
use crate::infra::index;
use crate::route::LessonKey;
use crate::technology::TechnologyId;

use super::keymap::{self, LeaderAction, SECTIONS};
use super::mouse::{self, Click};
use super::{
    ConfirmAction, ExercisePane, LessonPane, Overlay, PaletteState, ProgressView, UiState,
};

pub fn handle_key(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<()> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    app.track_lab_time();

    match &mut ui.overlay {
        Overlay::Confirm(action) => {
            let action = *action;
            match key.code {
                KeyCode::Enter | KeyCode::Char('y' | 's' | 'S' | 'Y') => {
                    ui.overlay = Overlay::None;
                    run_confirmed(app, ui, action)?;
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N' | 'q') => ui.overlay = Overlay::None,
                _ => {}
            }
            return Ok(());
        }
        Overlay::Palette(palette) => {
            match key.code {
                KeyCode::Esc => ui.overlay = Overlay::None,
                KeyCode::Enter => {
                    let target = palette
                        .results
                        .get(palette.selected)
                        .map(|result| result.target.clone());
                    ui.overlay = Overlay::None;
                    if let Some(target) = target {
                        app.open_quick(&target)?;
                    }
                }
                KeyCode::Up => palette.selected = palette.selected.saturating_sub(1),
                KeyCode::Char('p' | 'k') if ctrl => {
                    palette.selected = palette.selected.saturating_sub(1)
                }
                KeyCode::Down => {
                    palette.selected =
                        (palette.selected + 1).min(palette.results.len().saturating_sub(1))
                }
                KeyCode::Char('n' | 'j') if ctrl => {
                    palette.selected =
                        (palette.selected + 1).min(palette.results.len().saturating_sub(1))
                }
                KeyCode::Backspace => {
                    palette.query.pop();
                    palette.results = app.quick_search(&palette.query)?;
                    palette.selected = 0;
                }
                KeyCode::Char(character) if !ctrl => {
                    palette.query.push(character);
                    palette.results = app.quick_search(&palette.query)?;
                    palette.selected = 0;
                }
                _ => {}
            }
            return Ok(());
        }
        Overlay::Leader => {
            ui.overlay = Overlay::None;
            if let KeyCode::Char(character) = key.code
                && let Some(action) = keymap::leader_action(character)
            {
                run_leader(app, ui, action)?;
            }
            return Ok(());
        }
        Overlay::None => {}
    }

    if app.help_visible {
        if matches!(key.code, KeyCode::Esc | KeyCode::Char('?' | 'q')) {
            app.help_visible = false;
        }
        return Ok(());
    }

    if app.prompt.is_some() {
        match key.code {
            KeyCode::Esc => app.prompt_cancel(),
            KeyCode::Enter => {
                if let Err(error) = app.prompt_submit() {
                    app.status = format!("No se pudo crear la nota: {error}");
                }
            }
            KeyCode::Backspace => app.prompt_pop(),
            KeyCode::Char(character) => app.prompt_push(character),
            _ => {}
        }
        return Ok(());
    }

    if let Some(picker) = &mut app.link_picker {
        match key.code {
            KeyCode::Esc => app.link_picker = None,
            KeyCode::Enter => app.confirm_link()?,
            KeyCode::Up => picker.step(-1),
            KeyCode::Down => picker.step(1),
            KeyCode::Backspace => picker.pop(),
            KeyCode::Char(character) if !ctrl => picker.push(character),
            _ => {}
        }
        return Ok(());
    }

    if app.search_mode {
        match key.code {
            KeyCode::Esc => app.search_clear(),
            KeyCode::Enter => {
                app.search_mode = false;
                match app.screen {
                    Screen::Learn => open_hub_selection(app)?,
                    Screen::Technology(_) => app.open_technology_selection()?,
                    _ => app.open_selected()?,
                }
            }
            KeyCode::Backspace => app.search_pop(),
            KeyCode::Up | KeyCode::Down => {
                let delta = if key.code == KeyCode::Down { 1 } else { -1 };
                match app.screen {
                    Screen::Learn => app.move_hub(0, delta, ui.hub_columns.get()),
                    Screen::Technology(_) if app.technology.view == TechnologyView::Route => {
                        app.move_route(delta)
                    }
                    Screen::Technology(_) => app.move_technology_item(delta),
                    _ => app.move_selection(delta),
                }
            }
            KeyCode::Left if app.screen == Screen::Learn => app.move_hub(-1, 0, 1),
            KeyCode::Right if app.screen == Screen::Learn => app.move_hub(1, 0, 1),
            KeyCode::Tab => app.search_mode = false,
            KeyCode::Char(character) => app.search_push(character),
            _ => {}
        }
        return Ok(());
    }

    // Mientras se escribe, ninguna tecla es un atajo.
    if app.typing_active() {
        return typing_session(app, key);
    }

    if ctrl && key.code == KeyCode::Char('k') {
        open_palette(app, ui)?;
        return Ok(());
    }

    let handled = match app.screen {
        Screen::Dashboard => dashboard(app, ui, key)?,
        Screen::Learn => hub(app, ui, key)?,
        Screen::Technology(id) => technology(app, key, id)?,
        Screen::Documents => documents(app, ui, key)?,
        Screen::Reader => reader(app, ui, key)?,
        Screen::Study(lesson) => study(app, key, lesson)?,
        Screen::Review => review(app, key)?,
        Screen::ConceptReview => concepts(app, key)?,
        Screen::CodeLab => code_lab(app, key)?,
        Screen::Exercise => exercise(app, ui, key)?,
        Screen::Lesson => lesson(app, ui, key)?,
        Screen::Pomodoro => pomodoro(app, ui, key)?,
        Screen::Progress => progress(app, ui, key)?,
        Screen::Typing => typing(app, key)?,
    };
    if handled {
        return Ok(());
    }
    global(app, ui, key)
}

/// Clic izquierdo: lo que haya en la celda. Derecho: volver. Rueda: la lista
/// o el texto bajo el puntero.
pub fn handle_mouse(app: &mut App, ui: &mut UiState, event: MouseEvent) -> anyhow::Result<()> {
    let (column, row) = (event.column, event.row);
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => match mouse::at(column, row) {
            Some((area, target)) => {
                app.track_lab_time();
                if matches!(target, Click::Row { delta, .. } if delta != 0) {
                    mouse::pin(column, row);
                } else {
                    mouse::unpin();
                }
                click(app, ui, target, (column - area.x, row - area.y))
            }
            None => Ok(()),
        },
        // Lo escrito en una ventana solo se descarta a propósito.
        MouseEventKind::Down(MouseButton::Right) if app.prompt.is_none() => {
            press(app, ui, KeyCode::Esc, 1)
        }
        MouseEventKind::ScrollDown => wheel(app, ui, (column, row), true),
        MouseEventKind::ScrollUp => wheel(app, ui, (column, row), false),
        _ => Ok(()),
    }
}

fn press(app: &mut App, ui: &mut UiState, code: KeyCode, times: usize) -> anyhow::Result<()> {
    for _ in 0..times {
        handle_key(app, ui, KeyEvent::new(code, KeyModifiers::NONE))?;
    }
    Ok(())
}

fn click(app: &mut App, ui: &mut UiState, target: Click, cell: (u16, u16)) -> anyhow::Result<()> {
    match target {
        Click::Nothing => {}
        Click::Press(key, times) => {
            // Fuera de su lista, la búsqueda no debe tragarse la acción.
            let overlay = !matches!(ui.overlay, Overlay::None);
            if !overlay
                && !matches!(
                    key.code,
                    KeyCode::Enter | KeyCode::Esc | KeyCode::Up | KeyCode::Down
                )
            {
                app.search_mode = false;
            }
            for _ in 0..times {
                handle_key(app, ui, key)?;
            }
        }
        Click::Go(screen) => {
            app.search_mode = false;
            if app.typing_active() {
                app.leave_typing()?;
            }
            go(app, screen)?;
        }
        Click::Roadmap(view) => {
            ui.progress_view = view;
            click(app, ui, Click::Go(Screen::Progress), cell)?;
        }
        Click::Technology(id) if app.hub_selected() == Some(id) => {
            app.search_mode = false;
            app.open_technology(id)?;
        }
        Click::Technology(id) => app.hub.selected = Some(id),
        Click::Exercises(language, difficulty) => app.filter_exercises(language, difficulty)?,
        Click::Row { delta, focused } => {
            let moved = focus_list(app, ui, focused);
            match delta {
                0 if moved => {}
                0 => press(app, ui, KeyCode::Enter, 1)?,
                _ => step(app, ui, delta)?,
            }
        }
        Click::Pane(pane) => focus_pane(ui, pane),
        Click::Code => {
            focus_pane(ui, ExercisePane::Editor);
            if let Some(editor) = ui.editor.as_mut() {
                editor.click(cell.0, cell.1);
            }
        }
        Click::LessonPane(pane) => ui.lesson_pane = pane,
        Click::Question(index) => {
            ui.lesson_pane = LessonPane::Quiz;
            if let Some(lesson) = &mut app.code_lab.lesson {
                lesson.question = index;
            }
        }
    }
    Ok(())
}

fn step(app: &mut App, ui: &mut UiState, delta: isize) -> anyhow::Result<()> {
    let code = if delta < 0 {
        KeyCode::Up
    } else {
        KeyCode::Down
    };
    press(app, ui, code, delta.unsigned_abs())
}

/// En los documentos hay dos listas y las teclas van a la que tiene el foco.
/// Devuelve si ha cambiado.
fn focus_list(app: &App, ui: &mut UiState, focused: bool) -> bool {
    let documents = app.screen == Screen::Documents
        && matches!(ui.overlay, Overlay::None)
        && app.link_picker.is_none();
    if documents && !focused {
        ui.explore_sidebar = !ui.explore_sidebar;
    }
    if documents && ui.explore_sidebar {
        ui.category_index = explore_filters(app)
            .iter()
            .position(|filter| *filter == app.explore_filter)
            .unwrap_or(0);
    }
    documents && !focused
}

fn focus_pane(ui: &mut UiState, pane: ExercisePane) {
    ui.exercise_pane = pane;
    ui.editing = pane == ExercisePane::Editor;
    if pane == ExercisePane::Output {
        ui.output_expanded = true;
    }
}

/// Líneas de texto que avanza cada paso de la rueda.
const WHEEL: usize = 3;

fn wheel(app: &mut App, ui: &mut UiState, cell: (u16, u16), down: bool) -> anyhow::Result<()> {
    mouse::unpin();
    if app.typing_active() {
        return Ok(());
    }
    // La lista de una ventana superpuesta va antes que la pantalla. Se
    // detiene en los extremos: dar la vuelta con la rueda desorienta.
    if let Some(list) = mouse::list_at(cell.0, cell.1) {
        let left = if down { list.after } else { list.before };
        let count = list.step.min(left) as isize;
        if count > 0 {
            focus_list(app, ui, list.focused);
            step(app, ui, if down { count } else { -count })?;
        }
        return Ok(());
    }
    if !matches!(ui.overlay, Overlay::None) || app.help_visible || app.prompt.is_some() {
        return Ok(());
    }
    let code = if down { KeyCode::Down } else { KeyCode::Up };
    let target = mouse::at(cell.0, cell.1).map(|(_, click)| click);
    match app.screen {
        Screen::Reader => press(app, ui, code, WHEEL)?,
        // En la cuadrícula cada paso es una fila entera.
        Screen::Learn => press(app, ui, code, 1)?,
        Screen::Exercise => {
            let pane = match target {
                Some(Click::Pane(pane)) => pane,
                Some(Click::Code) => ExercisePane::Editor,
                _ => return Ok(()),
            };
            // Desplaza el panel señalado sin quitarle el foco al actual.
            let focus = std::mem::replace(&mut ui.exercise_pane, pane);
            let delta = if down { WHEEL as i32 } else { -(WHEEL as i32) };
            if pane == ExercisePane::Editor {
                for _ in 0..WHEEL {
                    scroll_exercise(ui, delta, KeyEvent::new(code, KeyModifiers::NONE));
                }
            } else {
                scroll_exercise(ui, delta, KeyEvent::new(code, KeyModifiers::NONE));
            }
            ui.exercise_pane = focus;
        }
        Screen::Lesson => {
            let lines = WHEEL as isize;
            let delta = if down { lines } else { -lines };
            app.scroll_lesson_content(delta);
            if let Some(lesson) = &mut app.code_lab.lesson {
                lesson.content_scroll = lesson.content_scroll.min(ui.lesson_max.get());
            }
        }
        _ => {}
    }
    Ok(())
}

/// Atajos disponibles en todas las pantallas.
fn global(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<()> {
    match key.code {
        KeyCode::Char(character @ '1'..='5') if !keymap::digits_are_local(app.screen) => {
            go(app, SECTIONS[character as usize - '1' as usize].0)?;
        }
        KeyCode::Char('H') => step_section(app, -1)?,
        KeyCode::Char('L') => step_section(app, 1)?,
        KeyCode::Tab => step_section(app, 1)?,
        KeyCode::BackTab => step_section(app, -1)?,
        KeyCode::Char(' ') => ui.overlay = Overlay::Leader,
        KeyCode::Char('/') => open_palette(app, ui)?,
        KeyCode::Char('?') => app.help_visible = true,
        KeyCode::Char('q') => request_quit(app, ui),
        KeyCode::Esc => app.back()?,
        KeyCode::Char('p') => app.toggle_pomodoro()?,
        KeyCode::Char('n') => app.start_new_note_prompt(),
        KeyCode::Char('i') => reindex(app)?,
        _ => {}
    }
    Ok(())
}

fn go(app: &mut App, screen: Screen) -> anyhow::Result<()> {
    if screen == Screen::CodeLab {
        app.open_code_lab_screen()?;
    } else {
        app.set_screen(screen)?;
    }
    Ok(())
}

fn step_section(app: &mut App, delta: isize) -> anyhow::Result<()> {
    let current = keymap::section_index(app.screen) as isize;
    let next = (current + delta).rem_euclid(SECTIONS.len() as isize) as usize;
    go(app, SECTIONS[next].0)
}

fn open_palette(app: &mut App, ui: &mut UiState) -> anyhow::Result<()> {
    ui.overlay = Overlay::Palette(PaletteState {
        query: String::new(),
        results: app.quick_search("")?,
        selected: 0,
    });
    Ok(())
}

fn request_quit(app: &mut App, ui: &mut UiState) {
    let dirty = ui.editor.as_ref().is_some_and(CodeEditor::dirty);
    if app.pomodoro.running || dirty {
        ui.overlay = Overlay::Confirm(ConfirmAction::Quit);
    } else {
        app.should_quit = true;
    }
}

fn reindex(app: &mut App) -> anyhow::Result<()> {
    match index::index_vault(&mut app.database, &app.config) {
        Ok(report) => {
            app.status = format!("Vault indexado: {}", report.summary());
            app.refresh()?;
        }
        Err(error) => app.status = format!("No se pudo indexar: {error}"),
    }
    Ok(())
}

fn run_leader(app: &mut App, ui: &mut UiState, action: LeaderAction) -> anyhow::Result<()> {
    match action {
        LeaderAction::Go(screen) => go(app, screen)?,
        LeaderAction::Search => open_palette(app, ui)?,
        LeaderAction::NewNote => app.start_new_note_prompt(),
        LeaderAction::Reindex => reindex(app)?,
        LeaderAction::RandomLesson => app.open_random_lesson()?,
        LeaderAction::Pomodoro => app.toggle_pomodoro()?,
        LeaderAction::Help => app.help_visible = true,
        LeaderAction::Quit => request_quit(app, ui),
    }
    Ok(())
}

fn run_confirmed(app: &mut App, ui: &mut UiState, action: ConfirmAction) -> anyhow::Result<()> {
    match action {
        ConfirmAction::Quit => app.should_quit = true,
        ConfirmAction::ResetPomodoro => app.reset_pomodoro()?,
        ConfirmAction::SkipPomodoro => app.skip_pomodoro()?,
        ConfirmAction::RevealSolution => toggle_solution(app, ui)?,
    }
    Ok(())
}

fn toggle_solution(app: &mut App, ui: &mut UiState) -> anyhow::Result<()> {
    app.toggle_solution()?;
    let solution = app
        .code_lab
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.solution.clone());
    if let (Some(editor), Some(solution)) = (ui.editor.as_mut(), solution) {
        editor.set_code(&solution);
        app.status = "Solución cargada en el editor; no cuenta como intento.".to_string();
    }
    Ok(())
}

// ── Pantallas ───────────────────────────────────────────────────────────

fn dashboard(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    let targets = super::screens::dashboard::continue_targets(app);
    match key.code {
        KeyCode::Char('j') | KeyCode::Down if !targets.is_empty() => {
            ui.dashboard_index = (ui.dashboard_index + 1) % targets.len();
        }
        KeyCode::Char('k') | KeyCode::Up if !targets.is_empty() => {
            ui.dashboard_index = (ui.dashboard_index + targets.len() - 1) % targets.len();
        }
        KeyCode::Enter => {
            if let Some((target, _)) =
                targets.get(ui.dashboard_index.min(targets.len().saturating_sub(1)))
            {
                let target = target.clone();
                app.open_quick(&target)?;
            } else {
                app.status = "No hay nada que continuar todavía.".to_string();
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Filtros de la barra lateral de los documentos, en orden.
pub fn explore_filters(app: &App) -> Vec<ExploreFilter> {
    let mut filters = vec![
        ExploreFilter::All,
        ExploreFilter::Favorites,
        ExploreFilter::Unassigned,
    ];
    filters.extend(
        app.stats
            .categories
            .iter()
            .map(|(category, _)| ExploreFilter::Category(category.clone())),
    );
    filters
}

fn documents(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    if ui.explore_sidebar {
        let filters = explore_filters(app);
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                ui.category_index = (ui.category_index + 1) % filters.len();
                app.set_explore_filter(filters[ui.category_index].clone())?;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                ui.category_index = (ui.category_index + filters.len() - 1) % filters.len();
                app.set_explore_filter(filters[ui.category_index].clone())?;
            }
            KeyCode::Enter | KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                ui.explore_sidebar = false;
            }
            KeyCode::Char('/') => {
                ui.explore_sidebar = false;
                app.search_mode = true;
            }
            _ => return Ok(false),
        }
        return Ok(true);
    }
    match key.code {
        KeyCode::Char('/') => {
            app.search_mode = true;
            app.status = "Escribe para filtrar; Esc limpia.".to_string();
        }
        KeyCode::Tab | KeyCode::Left | KeyCode::Char('h') => ui.explore_sidebar = true,
        _ => return list_keys(app, key),
    }
    Ok(true)
}

fn open_hub_selection(app: &mut App) -> anyhow::Result<()> {
    if let Some(id) = app.hub_selected() {
        app.open_technology(id)?;
    }
    Ok(())
}

fn hub(app: &mut App, ui: &UiState, key: KeyEvent) -> anyhow::Result<bool> {
    let columns = ui.hub_columns.get();
    let selected = app.hub_selected();
    match (key.code, selected) {
        (KeyCode::Char('/'), _) => app.search_mode = true,
        (KeyCode::Esc, _) if !app.hub.query.is_empty() => app.search_clear(),
        (KeyCode::Char('h') | KeyCode::Left, _) => app.move_hub(-1, 0, columns),
        (KeyCode::Char('l') | KeyCode::Right, _) => app.move_hub(1, 0, columns),
        (KeyCode::Char('j') | KeyCode::Down, _) => app.move_hub(0, 1, columns),
        (KeyCode::Char('k') | KeyCode::Up, _) => app.move_hub(0, -1, columns),
        (KeyCode::Char('g') | KeyCode::Home, _) => app.select_hub_edge(false),
        (KeyCode::Char('G') | KeyCode::End, _) => app.select_hub_edge(true),
        (KeyCode::Char('o'), _) => app.cycle_hub_order(),
        (KeyCode::Char('a'), _) => app.set_screen(Screen::Documents)?,
        (KeyCode::Char('z'), _) => app.open_random_lesson()?,
        (KeyCode::Enter, _) => open_hub_selection(app)?,
        (KeyCode::Char('c'), Some(id)) => app.continue_technology(id)?,
        (KeyCode::Char('x'), Some(id)) => app.practice(id)?,
        (KeyCode::Char('f'), Some(id)) => app.toggle_technology_favorite(id)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn technology(app: &mut App, key: KeyEvent, id: TechnologyId) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Char('/') => app.search_mode = true,
        // Esc deshace primero los filtros; sin filtros, vuelve atrás.
        KeyCode::Esc => return Ok(app.clear_technology_filters()?),
        KeyCode::Left | KeyCode::Right | KeyCode::Char('h' | 'l') => app.toggle_technology_view(),
        KeyCode::Char('F') => app.toggle_technology_favorite(id)?,
        KeyCode::Char('c') => app.continue_technology(id)?,
        KeyCode::Char('x') => app.practice(id)?,
        KeyCode::Enter => app.open_technology_selection()?,
        _ if app.technology.view == TechnologyView::Route => match key.code {
            KeyCode::Char('j') | KeyCode::Down => app.move_route(1),
            KeyCode::Char('k') | KeyCode::Up => app.move_route(-1),
            KeyCode::Char('g') => app.select_route_edge(false),
            KeyCode::Char('G') => app.select_route_edge(true),
            KeyCode::Tab | KeyCode::PageDown | KeyCode::Char(']') => app.move_route_module(1),
            KeyCode::BackTab | KeyCode::PageUp | KeyCode::Char('[') => app.move_route_module(-1),
            _ => return Ok(false),
        },
        KeyCode::Char('a') => {
            if let Some(document) = app.selected_document().map(|document| document.id) {
                app.pick_lesson_for(document);
            }
        }
        KeyCode::Char('j') | KeyCode::Down => app.move_technology_item(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_technology_item(-1),
        KeyCode::Char('g') => app.select_technology_edge(false),
        KeyCode::Char('G') => app.select_technology_edge(true),
        KeyCode::Tab | KeyCode::PageDown | KeyCode::Char(']') => app.move_technology_section(1),
        KeyCode::BackTab | KeyCode::PageUp | KeyCode::Char('[') => app.move_technology_section(-1),
        KeyCode::Char('s') => app.cycle_technology_status()?,
        KeyCode::Char('d') => app.cycle_technology_level()?,
        KeyCode::Char('o') => app.cycle_technology_order()?,
        KeyCode::Char('f') => app.toggle_item_favorite()?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// Movimiento y apertura comunes en listas de documentos.
fn list_keys(app: &mut App, key: KeyEvent) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.move_selection(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_selection(-1),
        KeyCode::PageDown => app.move_selection(10),
        KeyCode::PageUp => app.move_selection(-10),
        KeyCode::Char('g') => app.selected = 0,
        KeyCode::Char('G') => app.selected = app.documents.len().saturating_sub(1),
        KeyCode::Enter => app.open_selected()?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn reader(app: &mut App, ui: &UiState, key: KeyEvent) -> anyhow::Result<bool> {
    // El lector conoce su desplazamiento máximo tras dibujar; así `k`
    // responde al momento después de `G`.
    let clamp = |app: &mut App| {
        if let Some(reader) = &mut app.reader {
            // Un salto a una sección se resuelve al dibujar.
            if reader.anchor.take().is_some() {
                reader.scroll = ui.reader_anchor.get();
            }
            reader.scroll = reader.scroll.min(ui.reader_max.get());
        }
    };
    clamp(app);
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.reader_scroll(1),
        KeyCode::Char('k') | KeyCode::Up => app.reader_scroll(-1),
        KeyCode::PageDown | KeyCode::Char('d') => app.reader_scroll(15),
        KeyCode::PageUp | KeyCode::Char('u') => app.reader_scroll(-15),
        KeyCode::Char('g') => app.reader_scroll(-1_000_000),
        KeyCode::Char('G') => app.reader_scroll(1_000_000),
        KeyCode::Char(']') => app.open_adjacent(1)?,
        KeyCode::Char('[') => app.open_adjacent(-1)?,
        KeyCode::Char('s') => app.cycle_reader_status()?,
        KeyCode::Char('f') => app.toggle_favorite()?,
        KeyCode::Char('e') => app.request_editor(),
        KeyCode::Char('c') => app.continue_reading()?,
        KeyCode::Char('t') => app.open_reader_technology()?,
        KeyCode::Char('a') => {
            if let Some(document) = app.reader.as_ref().map(|reader| reader.document.id) {
                app.pick_lesson_for(document);
            }
        }
        KeyCode::Char('m' | 'l' | 'x') => match app.current_lesson() {
            Some(lesson) if key.code == KeyCode::Char('m') => app.toggle_understood(lesson)?,
            Some(lesson) if key.code == KeyCode::Char('l') => app.open_study(lesson)?,
            Some(lesson) => app.practice_lesson(lesson)?,
            None => app.status = "Este documento no está en ninguna lección.".to_string(),
        },
        _ => return Ok(false),
    }
    clamp(app);
    Ok(true)
}

fn study(app: &mut App, key: KeyEvent, lesson: LessonKey) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.move_study(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_study(-1),
        KeyCode::Char('g') => app.study.selected = 0,
        KeyCode::Char('G') => app.study.selected = app.study.steps.len().saturating_sub(1),
        KeyCode::Enter => app.open_study_step()?,
        KeyCode::Char('c') => app.continue_lesson(lesson)?,
        KeyCode::Char('m') => app.toggle_understood(lesson)?,
        KeyCode::Char('x') => app.practice_lesson(lesson)?,
        KeyCode::Char('r') => app.review_lesson(lesson)?,
        KeyCode::Char('a') => app.pick_document_for(lesson),
        KeyCode::Char(']') | KeyCode::Right => app.open_adjacent_lesson(lesson, 1)?,
        KeyCode::Char('[') | KeyCode::Left => app.open_adjacent_lesson(lesson, -1)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn typing(app: &mut App, key: KeyEvent) -> anyhow::Result<bool> {
    if let Some(result) = &app.typing.result {
        let settled = result.settled(Instant::now());
        match key.code {
            KeyCode::Esc => app.leave_typing()?,
            _ if !settled => {}
            KeyCode::Enter => app.continue_typing()?,
            KeyCode::Char('r') => app.restart_typing(),
            KeyCode::Char('s') if app.next_drill().is_some() => app.start_next_drill(),
            _ => return Ok(false),
        }
        return Ok(true);
    }
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.move_typing(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_typing(-1),
        KeyCode::Char('g') | KeyCode::Home => app.move_typing(isize::MIN),
        KeyCode::Char('G') | KeyCode::End => app.move_typing(isize::MAX),
        KeyCode::Enter => app.start_typing(),
        KeyCode::Char('c') => app.start_suggested_drill(),
        KeyCode::Char('t') => app.cycle_typing_layout()?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// Teclas durante una sesión: casi todas son texto.
fn typing_session(app: &mut App, key: KeyEvent) -> anyhow::Result<()> {
    let now = Instant::now();
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let result = match key.code {
        KeyCode::Esc => app.leave_typing(),
        KeyCode::Tab => {
            app.restart_typing();
            Ok(())
        }
        // Muchas terminales envían Ctrl+Retroceso como Ctrl+H.
        KeyCode::Char('w' | 'h') if ctrl && !alt => {
            app.typing_delete(true, now);
            Ok(())
        }
        KeyCode::Backspace => {
            app.typing_delete(ctrl || alt, now);
            Ok(())
        }
        // Intro solo cuenta donde hay un salto de línea.
        KeyCode::Enter if expects_line_break(app) => app.typing_press('\n', now),
        // Ctrl y Alt juntos son AltGr en algunas terminales.
        KeyCode::Char(character) if ctrl == alt => app.typing_press(character, now),
        _ => Ok(()),
    };
    if let Err(error) = result {
        app.status = format!("No se pudo guardar la sesión: {error}");
    }
    Ok(())
}

fn expects_line_break(app: &App) -> bool {
    app.typing
        .session
        .as_ref()
        .is_some_and(|session| session.expected() == Some('\n'))
}

fn progress(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    let len = app.technology_progress().len();
    match key.code {
        KeyCode::Left | KeyCode::Char('h') => ui.progress_view = ui.progress_view.step(-1),
        KeyCode::Right | KeyCode::Char('l') => ui.progress_view = ui.progress_view.step(1),
        KeyCode::Char('t') => app.set_screen(Screen::Pomodoro)?,
        _ if ui.progress_view == ProgressView::Map => match key.code {
            KeyCode::Char('j') | KeyCode::Down => app.move_career_step(1),
            KeyCode::Char('k') | KeyCode::Up => app.move_career_step(-1),
            KeyCode::Char('g') | KeyCode::Home => app.select_career_edge(false),
            KeyCode::Char('G') | KeyCode::End => app.select_career_edge(true),
            KeyCode::Tab | KeyCode::Char(']') => app.move_career(1)?,
            KeyCode::BackTab | KeyCode::Char('[') => app.move_career(-1)?,
            KeyCode::Enter => app.open_career_step(false)?,
            KeyCode::Char('c') => app.open_career_step(true)?,
            _ => return Ok(false),
        },
        _ if ui.progress_view == ProgressView::Activity || len == 0 => return Ok(false),
        KeyCode::Char('j') | KeyCode::Down => ui.progress_index = (ui.progress_index + 1) % len,
        KeyCode::Char('k') | KeyCode::Up => {
            ui.progress_index = (ui.progress_index + len - 1) % len;
        }
        KeyCode::Enter => {
            let id = app.technology_progress()[ui.progress_index.min(len - 1)].id;
            app.open_technology(id)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn review(app: &mut App, key: KeyEvent) -> anyhow::Result<bool> {
    if let KeyCode::Char(character) = key.code
        && let Some(rating) = ReviewRating::from_key(character)
    {
        app.rate_review(rating)?;
        return Ok(true);
    }
    let len = app.review_queue.len();
    match key.code {
        KeyCode::Right | KeyCode::Char('l') => app.open_concept_review_screen()?,
        KeyCode::Char('j') | KeyCode::Down if len > 0 => {
            app.review_index = (app.review_index + 1) % len
        }
        KeyCode::Char('k') | KeyCode::Up if len > 0 => {
            app.review_index = (app.review_index + len - 1) % len
        }
        KeyCode::Enter => {
            if let Some(document) = app.review_queue.get(app.review_index) {
                let id = document.id;
                app.open_document(id)?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn concepts(app: &mut App, key: KeyEvent) -> anyhow::Result<bool> {
    if let KeyCode::Char(character) = key.code
        && let Some(rating) = ReviewRating::from_key(character)
    {
        app.rate_current_concept(rating)?;
        return Ok(true);
    }
    match key.code {
        KeyCode::Left | KeyCode::Char('h') => app.set_screen(Screen::Review)?,
        KeyCode::Char('j') | KeyCode::Down => app.move_concept_selection(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_concept_selection(-1),
        KeyCode::Char('n') => {
            if let Some(concept) = app.code_lab.concepts.get(app.code_lab.concept_index) {
                let id = concept.id;
                app.start_code_lab_note_prompt(NoteItemType::Concept, id)?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn code_lab(app: &mut App, key: KeyEvent) -> anyhow::Result<bool> {
    // Practicando una lección, la primera pulsación vuelve al catálogo tal
    // como se dejó filtrado.
    if app.code_lab.focus.is_some()
        && matches!(
            key.code,
            KeyCode::Right
                | KeyCode::Left
                | KeyCode::Tab
                | KeyCode::BackTab
                | KeyCode::Char('h' | 'l')
        )
    {
        app.filter_exercises(app.code_lab.language, app.code_lab.difficulty)?;
        return Ok(true);
    }
    match key.code {
        KeyCode::Right | KeyCode::Char('l') => app.cycle_difficulty(1)?,
        KeyCode::Left | KeyCode::Char('h') => app.cycle_difficulty(-1)?,
        KeyCode::Tab => app.cycle_lab_language(1)?,
        KeyCode::BackTab => app.cycle_lab_language(-1)?,
        KeyCode::Char('x') => app.filter_exercises(None, None)?,
        KeyCode::Char('j') | KeyCode::Down => app.move_exercise_selection(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_exercise_selection(-1),
        KeyCode::Char('g') => app.code_lab.selected = 0,
        KeyCode::Char('G') => {
            app.code_lab.selected = app.code_lab.exercises.len().saturating_sub(1)
        }
        KeyCode::Enter => app.open_selected_exercise()?,
        KeyCode::Char('e') => {
            let lesson = app
                .code_lab
                .exercises
                .get(app.code_lab.selected)
                .and_then(|exercise| app.lesson_of_exercise(exercise.id));
            if let Some(lesson) = lesson {
                app.open_study(lesson)?;
            }
        }
        KeyCode::Char('t') => {
            let id = app
                .code_lab
                .exercises
                .get(app.code_lab.selected)
                .and_then(|exercise| TechnologyId::parse(&exercise.language));
            if let Some(id) = id {
                app.open_technology(id)?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn exercise(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    if app.code_lab.workspace.is_none() {
        app.back()?;
        return Ok(true);
    }
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

    // Atajos que funcionan tanto editando como en modo normal.
    match key.code {
        KeyCode::Char('s') if ctrl => {
            save(app, ui)?;
            return Ok(true);
        }
        KeyCode::Enter if ctrl => {
            run(app, ui);
            return Ok(true);
        }
        KeyCode::F(5) => {
            run(app, ui);
            return Ok(true);
        }
        KeyCode::F(6) => {
            ui.output_expanded = !ui.output_expanded;
            return Ok(true);
        }
        KeyCode::Char('v') if ctrl => {
            reveal_solution(app, ui)?;
            return Ok(true);
        }
        KeyCode::Char('n') if ctrl => {
            note_for_exercise(app)?;
            return Ok(true);
        }
        _ => {}
    }

    if ui.editing {
        if key.code == KeyCode::Esc {
            ui.editing = false;
            return Ok(true);
        }
        if let Some(editor) = ui.editor.as_mut() {
            editor.handle_key(key);
        }
        return Ok(true);
    }

    match key.code {
        KeyCode::Char('i') | KeyCode::Char('a') => {
            ui.exercise_pane = ExercisePane::Editor;
            ui.editing = true;
        }
        KeyCode::Enter if ui.exercise_pane == ExercisePane::Editor => ui.editing = true,
        KeyCode::Tab => {
            ui.exercise_pane = match ui.exercise_pane {
                ExercisePane::Problem => ExercisePane::Editor,
                ExercisePane::Editor => ExercisePane::Output,
                ExercisePane::Output => ExercisePane::Problem,
            };
            if ui.exercise_pane == ExercisePane::Output {
                ui.output_expanded = true;
            }
        }
        KeyCode::BackTab => {
            ui.exercise_pane = match ui.exercise_pane {
                ExercisePane::Problem => ExercisePane::Output,
                ExercisePane::Editor => ExercisePane::Problem,
                ExercisePane::Output => ExercisePane::Editor,
            };
            if ui.exercise_pane == ExercisePane::Output {
                ui.output_expanded = true;
            }
        }
        KeyCode::Char('r') => run(app, ui),
        KeyCode::Char('c') => {
            if ui.editor.as_ref().is_some_and(CodeEditor::dirty) {
                save(app, ui)?;
            }
            app.continue_exercise()?;
        }
        KeyCode::Char('s') => save(app, ui)?,
        KeyCode::Char('o') => ui.output_expanded = !ui.output_expanded,
        KeyCode::Char('h') => {
            let total = app
                .code_lab
                .workspace
                .as_ref()
                .map(|workspace| workspace.exercise.hints.len())
                .unwrap_or(0);
            if ui.hints_revealed < total {
                ui.hints_revealed += 1;
                app.status = format!("Pista {} de {total}.", ui.hints_revealed);
            } else {
                app.status = "No hay más pistas.".to_string();
            }
        }
        KeyCode::Char('v') => reveal_solution(app, ui)?,
        KeyCode::Char('n') => note_for_exercise(app)?,
        KeyCode::Char('j') | KeyCode::Down => scroll_exercise(ui, 1, key),
        KeyCode::Char('k') | KeyCode::Up => scroll_exercise(ui, -1, key),
        KeyCode::PageDown => scroll_exercise(ui, 10, key),
        KeyCode::PageUp => scroll_exercise(ui, -10, key),
        KeyCode::Char('q') => request_quit(app, ui),
        KeyCode::Esc => app.back()?,
        // El resto de teclas globales siguen disponibles en modo normal.
        _ => return Ok(false),
    }
    Ok(true)
}

fn scroll_exercise(ui: &mut UiState, delta: i32, key: KeyEvent) {
    let apply = |value: &mut u16, max: u16| {
        *value = ((*value).min(max) as i32 + delta).clamp(0, max as i32) as u16
    };
    match ui.exercise_pane {
        ExercisePane::Problem => apply(&mut ui.problem_scroll, ui.problem_max.get()),
        ExercisePane::Output => apply(&mut ui.output_scroll, ui.output_max.get()),
        ExercisePane::Editor => {
            // En modo normal, j/k mueven el cursor sin escribir.
            let code = match key.code {
                KeyCode::Char('j') => KeyCode::Down,
                KeyCode::Char('k') => KeyCode::Up,
                other => other,
            };
            if let Some(editor) = ui.editor.as_mut() {
                editor.handle_key(KeyEvent::new(code, KeyModifiers::empty()));
            }
        }
    }
}

fn save(app: &mut App, ui: &mut UiState) -> anyhow::Result<()> {
    let code = ui.editor.as_ref().map(CodeEditor::code).unwrap_or_default();
    app.save_exercise_code(&code)?;
    if let Some(editor) = ui.editor.as_mut() {
        editor.mark_saved();
    }
    Ok(())
}

fn run(app: &mut App, ui: &mut UiState) {
    let code = ui.editor.as_ref().map(CodeEditor::code).unwrap_or_default();
    app.request_exercise_run(&code);
    if let Some(editor) = ui.editor.as_mut() {
        editor.mark_saved();
    }
    ui.output_expanded = true;
}

fn reveal_solution(app: &mut App, ui: &mut UiState) -> anyhow::Result<()> {
    let visible = app
        .code_lab
        .workspace
        .as_ref()
        .is_some_and(|workspace| workspace.solution.is_some());
    if visible {
        app.toggle_solution()?;
        app.status = "Solución oculta; el editor conserva el código actual.".to_string();
    } else {
        ui.overlay = Overlay::Confirm(ConfirmAction::RevealSolution);
    }
    Ok(())
}

fn note_for_exercise(app: &mut App) -> anyhow::Result<()> {
    if let Some(workspace) = &app.code_lab.workspace {
        let id = workspace.exercise.id;
        app.start_code_lab_note_prompt(NoteItemType::Exercise, id)?;
    }
    Ok(())
}

fn lesson(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Char(character @ '1'..='4') => {
            app.select_lesson_answer(character as usize - '1' as usize);
        }
        KeyCode::Tab | KeyCode::BackTab => {
            ui.lesson_pane = match ui.lesson_pane {
                LessonPane::Content => LessonPane::Quiz,
                LessonPane::Quiz => LessonPane::Content,
            };
        }
        KeyCode::Char('j') | KeyCode::Down => match ui.lesson_pane {
            LessonPane::Quiz => app.move_lesson_question(1),
            LessonPane::Content => app.scroll_lesson_content(1),
        },
        KeyCode::Char('k') | KeyCode::Up => match ui.lesson_pane {
            LessonPane::Quiz => app.move_lesson_question(-1),
            LessonPane::Content => app.scroll_lesson_content(-1),
        },
        KeyCode::PageDown => app.scroll_lesson_content(10),
        KeyCode::PageUp => app.scroll_lesson_content(-10),
        KeyCode::Enter => app.submit_lesson_quiz()?,
        KeyCode::Char('c') => {
            if let Some(lesson) = app.current_lesson() {
                app.open_study(lesson)?;
            }
        }
        KeyCode::Char('n') => {
            if let Some(lesson) = &app.code_lab.lesson {
                let id = lesson.view.detail.lesson.id;
                app.start_code_lab_note_prompt(NoteItemType::Lesson, id)?;
            }
        }
        _ => return Ok(false),
    }
    if let Some(lesson) = &mut app.code_lab.lesson {
        lesson.content_scroll = lesson.content_scroll.min(ui.lesson_max.get());
    }
    Ok(true)
}

fn pomodoro(app: &mut App, ui: &mut UiState, key: KeyEvent) -> anyhow::Result<bool> {
    let active = app.pomodoro.session_id.is_some();
    match key.code {
        KeyCode::Char(' ') | KeyCode::Enter => app.toggle_pomodoro()?,
        KeyCode::Char('x') => {
            if active || app.pomodoro.cycle > 0 {
                ui.overlay = Overlay::Confirm(ConfirmAction::ResetPomodoro);
            } else {
                app.reset_pomodoro()?;
            }
        }
        KeyCode::Char('s') | KeyCode::Char('>') => {
            if active {
                ui.overlay = Overlay::Confirm(ConfirmAction::SkipPomodoro);
            } else {
                app.skip_pomodoro()?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
