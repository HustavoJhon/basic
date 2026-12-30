//! Interfaz de terminal de BASIC.
//!
//! La capa se organiza así:
//!
//! - `palette`: colores oficiales de Gruvbox, los únicos valores RGB.
//! - `theme`: tokens de color, estilos semánticos y glifos.
//! - `components`: piezas reutilizables (secciones, listas, barras…).
//! - `keymap`: atajos, secciones y pistas; una sola fuente de verdad.
//! - `chrome`: barra superior, barra de estado y ventanas superpuestas.
//! - `input`: traducción de teclas a acciones de la aplicación.
//! - `logos`: logotipos de texto de las tecnologías.
//! - `screens`: una vista por pantalla.
//!
//! La lógica y la persistencia viven en `crate::app`; aquí solo hay estado
//! visual (foco, desplazamientos, ventanas abiertas).

mod chrome;
pub mod components;
mod input;
pub mod keymap;
pub mod logos;
mod markdown;
mod mouse;
mod palette;
mod screens;
pub mod snapshot;
pub mod syntax;
pub mod theme;

use std::io;
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::Context;
use ratatui::backend::CrosstermBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::cursor::{Hide, Show};
use ratatui::crossterm::event::{self, DisableMouseCapture, Event, KeyEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::style::Print;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::{Frame, Terminal};

use crate::app::{App, QuickResult};
use crate::code_lab::ui::editor::CodeEditor;
use crate::config::Config;
use crate::infra::sqlite::Database;

pub use theme::Theme;

/// Panel con el foco en la pantalla de ejercicio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExercisePane {
    Problem,
    #[default]
    Editor,
    Output,
}

/// Panel con el foco en la pantalla de lección.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LessonPane {
    Content,
    #[default]
    Quiz,
}

/// Acciones que piden confirmación antes de ejecutarse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmAction {
    Quit,
    ResetPomodoro,
    SkipPomodoro,
    RevealSolution,
}

impl ConfirmAction {
    pub fn title(self) -> &'static str {
        match self {
            Self::Quit => "Salir de BASIC",
            Self::ResetPomodoro => "Reiniciar el pomodoro",
            Self::SkipPomodoro => "Saltar la fase",
            Self::RevealSolution => "Mostrar la solución",
        }
    }

    pub fn message(self, app: &App, ui: &UiState) -> String {
        match self {
            Self::Quit => {
                let mut reasons = Vec::new();
                if app.pomodoro.running {
                    reasons.push("hay un pomodoro en marcha (se recuperará en pausa)");
                }
                if ui.editor.as_ref().is_some_and(CodeEditor::dirty) {
                    reasons.push("el editor tiene cambios sin guardar");
                }
                format!("¿Salir? {}.", reasons.join(" y "))
            }
            Self::ResetPomodoro => {
                "La sesión actual se cancelará y el ciclo vuelve a empezar.".to_string()
            }
            Self::SkipPomodoro => {
                "La fase actual se cancelará sin contar como completada.".to_string()
            }
            Self::RevealSolution => {
                "La solución sustituye el código del editor. Lo que no hayas guardado se perderá. Ver la solución no cuenta como intento."
                    .to_string()
            }
        }
    }
}

/// Estado de la búsqueda global.
#[derive(Debug, Default)]
pub struct PaletteState {
    pub query: String,
    pub results: Vec<QuickResult>,
    pub selected: usize,
}

/// Ventana superpuesta activa.
#[derive(Debug, Default)]
pub enum Overlay {
    #[default]
    None,
    Leader,
    Palette(PaletteState),
    Confirm(ConfirmAction),
}

/// Gravedad de un aviso, deducida del mensaje de la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Success,
    Warning,
    Error,
}

impl Severity {
    pub fn classify(message: &str) -> Self {
        let lower = message.to_lowercase();
        let has = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));
        if has(&[
            "no se pudo",
            "error",
            "no soportado",
            "terminó con",
            "ya no existe",
        ]) {
            Self::Error
        } else if has(&[
            "revisa",
            "fallid",
            "necesita repaso",
            "cerrado",
            "falta practicar",
            "abre antes",
            "no hay",
            "sin indexar",
            "no tiene",
            "no está",
        ]) {
            Self::Warning
        } else if has(&[
            "guardad",
            "creada",
            "superado",
            "completad",
            "comprendida",
            "asociación",
            "añadido",
            "registrad",
            "próximo repaso",
            "recargada",
            "indexad",
        ]) {
            Self::Success
        } else {
            Self::Info
        }
    }
}

/// Aviso visible en la barra de estado.
#[derive(Debug, Clone)]
pub struct Notice {
    pub text: String,
    pub severity: Severity,
    pub since: Instant,
}

impl Notice {
    /// Los avisos se muestran destacados unos segundos y después se apagan.
    pub fn fresh(&self) -> bool {
        self.since.elapsed() < Duration::from_secs(8)
    }
}

/// Vista de la sección Roadmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressView {
    /// Qué aprender para trabajar de algo.
    Map,
    Technologies,
    Activity,
}

impl ProgressView {
    pub const ALL: [Self; 3] = [Self::Map, Self::Technologies, Self::Activity];

    pub fn label(self) -> &'static str {
        match self {
            Self::Map => "Mapas",
            Self::Technologies => "Tecnologías",
            Self::Activity => "Actividad",
        }
    }

    pub fn step(self, delta: isize) -> Self {
        let len = Self::ALL.len() as isize;
        Self::ALL[(self as isize + delta).rem_euclid(len) as usize]
    }
}

/// Estado visual que no pertenece a la lógica de la aplicación.
pub struct UiState {
    pub editor: Option<CodeEditor>,
    editor_exercise_id: Option<i64>,
    pub overlay: Overlay,
    /// En los documentos, el foco está en la lista de categorías.
    pub explore_sidebar: bool,
    pub category_index: usize,
    /// Columnas de la cuadrícula de tecnologías, calculadas al dibujar.
    pub hub_columns: std::cell::Cell<usize>,
    pub dashboard_index: usize,
    pub exercise_pane: ExercisePane,
    /// El editor recibe las teclas (modo inserción).
    pub editing: bool,
    pub output_expanded: bool,
    pub problem_scroll: u16,
    pub output_scroll: u16,
    pub hints_revealed: usize,
    pub lesson_pane: LessonPane,
    pub notice: Option<Notice>,
    /// Desplazamiento máximo del lector, calculado al dibujar.
    pub reader_max: std::cell::Cell<u16>,
    /// Línea del encabezado al que se ha saltado, calculada al dibujar.
    pub reader_anchor: std::cell::Cell<u16>,
    pub progress_view: ProgressView,
    pub progress_index: usize,
    /// Desplazamiento máximo del contenido de la lección.
    pub lesson_max: std::cell::Cell<usize>,
    /// Desplazamiento máximo del enunciado y de la salida del ejercicio.
    pub problem_max: std::cell::Cell<u16>,
    pub output_max: std::cell::Cell<u16>,
    last_status: String,
    last_attempts: Option<(i64, i32)>,
    pub tick: u64,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            editor: None,
            editor_exercise_id: None,
            overlay: Overlay::None,
            explore_sidebar: false,
            category_index: 0,
            hub_columns: std::cell::Cell::new(1),
            dashboard_index: 0,
            exercise_pane: ExercisePane::Editor,
            editing: true,
            output_expanded: false,
            problem_scroll: 0,
            output_scroll: 0,
            hints_revealed: 0,
            lesson_pane: LessonPane::Quiz,
            notice: None,
            reader_max: std::cell::Cell::new(u16::MAX),
            reader_anchor: std::cell::Cell::new(0),
            progress_view: ProgressView::Map,
            progress_index: 0,
            lesson_max: std::cell::Cell::new(usize::MAX),
            problem_max: std::cell::Cell::new(u16::MAX),
            output_max: std::cell::Cell::new(u16::MAX),
            last_status: String::new(),
            last_attempts: None,
            tick: 0,
        }
    }
}

impl UiState {
    /// Sincroniza el estado visual con la aplicación antes de dibujar.
    pub fn observe(&mut self, app: &App) {
        let theme = Theme::from_config(&app.config.ui.theme);
        match &app.code_lab.workspace {
            Some(workspace) if self.editor_exercise_id != Some(workspace.exercise.id) => {
                self.editor = Some(CodeEditor::new(
                    &workspace.exercise.language,
                    &workspace.code,
                    theme,
                ));
                self.editor_exercise_id = Some(workspace.exercise.id);
                self.exercise_pane = ExercisePane::Editor;
                self.editing = true;
                self.output_expanded = workspace.result.is_some();
                self.problem_scroll = 0;
                self.output_scroll = 0;
                self.hints_revealed = 0;
                self.last_attempts = Some((workspace.exercise.id, workspace.progress.attempts));
            }
            Some(workspace) => {
                // Tras una ejecución, el panel de resultados se abre solo.
                let attempts = Some((workspace.exercise.id, workspace.progress.attempts));
                if self.last_attempts != attempts {
                    self.last_attempts = attempts;
                    if let (Some(editor), Some(result)) = (&mut self.editor, &workspace.result)
                        && editor.code() == workspace.code
                    {
                        editor.set_error_lines(result.compile_error_lines());
                    }
                    self.output_expanded = true;
                    self.output_scroll = 0;
                }
            }
            None => {
                self.editor = None;
                self.editor_exercise_id = None;
            }
        }
        if app.status != self.last_status {
            self.last_status = app.status.clone();
            self.notice = Some(Notice {
                text: app.status.clone(),
                severity: Severity::classify(&app.status),
                since: Instant::now(),
            });
        }
        self.tick = self.tick.wrapping_add(1);
    }
}

/// Dibuja la aplicación en un buffer fuera de pantalla para capturas.
pub fn render_buffer(app: &App, width: u16, height: u16) -> Buffer {
    let mut ui = UiState::default();
    render_with(app, &mut ui, width, height)
}

/// Como `render_buffer`, con un estado visual preparado por el llamador.
pub fn render_with(app: &App, ui: &mut UiState, width: u16, height: u16) -> Buffer {
    ui.observe(app);
    let mut terminal =
        Terminal::new(ratatui::backend::TestBackend::new(width, height)).expect("backend");
    terminal.draw(|frame| draw(frame, app, ui)).expect("render");
    terminal.backend().buffer().clone()
}

/// Arranca la TUI hasta que el usuario sale.
pub fn run(config: Config, database: Database) -> anyhow::Result<()> {
    let warning = config.warnings().into_iter().next();
    let mut app = App::new(config, database).context("no se pudo inicializar la aplicación")?;
    if let Some(warning) = warning {
        app.status = warning;
    }
    setup_terminal(app.config.ui.mouse)?;
    let result = (|| -> anyhow::Result<()> {
        let backend = CrosstermBackend::new(io::stdout());
        let mut terminal = Terminal::new(backend)?;
        terminal.clear()?;
        let mut ui = UiState::default();
        run_loop(&mut terminal, &mut app, &mut ui)
    })();
    let restore = restore_terminal();
    restore?;
    result
}

/// Pide solo pulsaciones y rueda. `EnableMouseCapture` añade cada movimiento
/// del puntero, y cada evento redibuja la pantalla.
const MOUSE_ON: Print<&str> = Print("\x1b[?1000h\x1b[?1006h");

fn setup_terminal(mouse: bool) -> anyhow::Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, Hide)?;
    if mouse {
        execute!(io::stdout(), MOUSE_ON)?;
    }
    Ok(())
}

fn restore_terminal() -> anyhow::Result<()> {
    disable_raw_mode()?;
    execute!(
        io::stdout(),
        DisableMouseCapture,
        LeaveAlternateScreen,
        Show
    )?;
    Ok(())
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    ui: &mut UiState,
) -> anyhow::Result<()> {
    loop {
        if let Err(error) = app.tick() {
            app.status = format!("No se pudo actualizar el pomodoro: {error}");
        }

        if let Err(error) = app.tick_typing(std::time::Instant::now()) {
            app.status = format!("No se pudo guardar la sesión: {error}");
        }

        if app.editor_request.is_some() {
            open_editor(terminal, app)?;
        }

        ui.observe(app);
        terminal.draw(|frame| draw(frame, app, ui))?;

        // El runner es síncrono: dibujamos primero el estado «ejecutando» y
        // solo después bloqueamos la terminal con el SDK del lenguaje.
        if app.code_lab.pending_run
            && let Err(error) = app.run_pending()
        {
            app.status = format!("No se pudo ejecutar: {error}");
        }

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    mouse::unpin();
                    input::handle_key(app, ui, key)?;
                }
                Event::Mouse(event) => input::handle_mouse(app, ui, event)?,
                Event::Resize(_, _) => {}
                _ => {}
            }
        }

        if app.should_quit {
            app.flush_lab_time()?;
            break;
        }
    }
    Ok(())
}

fn open_editor(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> anyhow::Result<()> {
    let Some(path) = app.editor_request.take() else {
        return Ok(());
    };
    restore_terminal()?;
    let editor = app.config.editor.trim();
    let mut parts = editor.split_whitespace();
    let program = parts.next().unwrap_or("vi");
    let status = Command::new(program).args(parts).arg(&path).status();
    setup_terminal(app.config.ui.mouse)?;
    terminal.clear()?;
    match status {
        Ok(status) if status.success() => app.reload_reader()?,
        Ok(status) => app.status = format!("El editor terminó con {status}."),
        Err(error) => app.status = format!("No se pudo abrir {program}: {error}"),
    }
    Ok(())
}

fn draw(frame: &mut Frame, app: &App, ui: &UiState) {
    let theme = Theme::from_config(&app.config.ui.theme);
    let area = frame.area();
    mouse::clear();
    components::fill(frame, area, theme.base());

    if area.width < 40 || area.height < 12 {
        chrome::too_small(frame, area, &theme);
        return;
    }

    let (top, rest) = components::take_top(area, 1);
    let (body, status) = components::take_bottom(rest, 1);
    chrome::top_bar(frame, top, app, &theme);
    chrome::status_bar(frame, status, app, ui, &theme);

    let margin = if area.width >= 110 { 2 } else { 1 };
    let content = ratatui::layout::Rect {
        x: body.x + margin,
        y: body.y + 1,
        width: body.width.saturating_sub(margin * 2),
        height: body.height.saturating_sub(1),
    };
    screens::draw(frame, content, app, ui, &theme);

    if let Some(prompt) = &app.prompt {
        chrome::prompt(frame, area, prompt, &theme);
    }
    if let Some(picker) = &app.link_picker {
        chrome::link_picker(frame, area, picker, &theme);
    }
    match &ui.overlay {
        Overlay::None => {}
        Overlay::Leader => chrome::leader(frame, body, &theme),
        Overlay::Palette(palette) => chrome::palette(frame, area, palette, &theme),
        Overlay::Confirm(action) => chrome::confirm(frame, area, *action, app, ui, &theme),
    }
    if app.help_visible {
        chrome::help(frame, area, app, ui, &theme);
    }
}

#[cfg(test)]
mod tests;
