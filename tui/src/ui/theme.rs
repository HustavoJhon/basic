//! Tokens de diseño: temas, estilos semánticos y glifos.
//!
//! Las pantallas no eligen colores: piden un significado (`success`,
//! `selected`, `status_color`…) y el tema decide cómo se ve. Así el color
//! comunica información y la identidad es la misma en toda la aplicación.

use ratatui::style::{Color, Modifier, Style};

use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::domain::LearningStatus;

use super::palette::{GRUVBOX_DARK, GRUVBOX_LIGHT, Palette};

/// Variantes de Gruvbox que conoce BASIC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeName {
    #[default]
    GruvboxDark,
    /// Definido y probado, pero todavía no se ofrece en la configuración.
    /// Para activarlo basta con añadir su nombre a `config::THEMES` y a
    /// `ThemeName::from_config`.
    GruvboxLight,
}

impl ThemeName {
    /// Variante para un valor de `[ui] theme`. Lo desconocido o no disponible
    /// usa la predeterminada; `Config::warnings` se encarga de avisar.
    pub fn from_config(name: &str) -> Self {
        match name {
            "gruvbox-dark" => Self::GruvboxDark,
            _ => Self::default(),
        }
    }

    fn palette(self) -> &'static Palette {
        match self {
            Self::GruvboxDark => &GRUVBOX_DARK,
            Self::GruvboxLight => &GRUVBOX_LIGHT,
        }
    }
}

/// Colores por significado. Las pantallas solo conocen estos nombres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Superficie 1: fondo de la aplicación.
    pub bg: Color,
    /// Superficie 2: barras, métricas y bloques de código.
    pub surface: Color,
    /// Superficie 3: fila seleccionada y modales.
    pub elevated: Color,
    /// Marco de las tarjetas sin foco: presente, pero en segundo plano.
    pub frame: Color,
    /// Separadores, barras vacías y glifos de muy baja prioridad.
    pub border: Color,
    /// Texto principal.
    pub fg: Color,
    /// Texto secundario: metadatos, etiquetas.
    pub muted: Color,
    /// Texto terciario: pistas apagadas, numeración.
    pub faint: Color,
    /// Foco, selección y elemento activo. Nada más.
    pub primary: Color,
    /// Completado, correcto, actividad y descansos.
    pub green: Color,
    /// En curso: lecciones, concentración, ejecución. También enlaces.
    pub blue: Color,
    /// Práctica y código.
    pub aqua: Color,
    /// Error y fallo.
    pub red: Color,
    /// Repaso espaciado.
    pub purple: Color,
    /// Avisos, dificultad media, marca y dato destacado de un gráfico.
    pub warning: Color,
    /// Colores del código, en el lector y en el editor.
    pub syntax: SyntaxColors,
}

/// Colores del resaltado de sintaxis, con la asignación clásica de Gruvbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxColors {
    pub keyword: Color,
    pub string: Color,
    pub number: Color,
    pub function: Color,
    pub kind: Color,
    pub variable: Color,
    pub operator: Color,
    pub punctuation: Color,
    pub comment: Color,
    /// Fondo de la línea del cursor.
    pub current_line: Color,
    /// Fondo del texto seleccionado.
    pub selection: Color,
    /// Fondo de una línea con error de compilación.
    pub error_line: Color,
}

impl Theme {
    pub fn new(name: ThemeName) -> Self {
        Self::from_palette(name.palette())
    }

    /// Tema para el valor de `[ui] theme`.
    pub fn from_config(name: &str) -> Self {
        Self::new(ThemeName::from_config(name))
    }

    /// Asigna un significado a cada color de la paleta.
    fn from_palette(palette: &Palette) -> Self {
        Self {
            bg: palette.bg0,
            surface: palette.bg0_h,
            elevated: palette.bg1,
            frame: palette.bg1,
            border: palette.bg2,
            fg: palette.fg1,
            muted: palette.fg3,
            faint: palette.gray,
            primary: palette.yellow,
            green: palette.green,
            blue: palette.blue,
            aqua: palette.aqua,
            red: palette.red,
            purple: palette.purple,
            warning: palette.orange,
            syntax: SyntaxColors {
                keyword: palette.red,
                string: palette.green,
                number: palette.purple,
                function: palette.aqua,
                kind: palette.yellow,
                variable: palette.blue,
                operator: palette.orange,
                punctuation: palette.fg4,
                comment: palette.gray,
                current_line: palette.bg1,
                selection: palette.bg3,
                error_line: mix(palette.red, palette.bg0, 0.22),
            },
        }
    }

    // ── Estilos base ────────────────────────────────────────────────────

    pub fn base(&self) -> Style {
        Style::default().fg(self.fg).bg(self.bg)
    }

    pub fn text(&self) -> Style {
        Style::default().fg(self.fg)
    }

    pub fn muted(&self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn faint(&self) -> Style {
        Style::default().fg(self.faint)
    }

    pub fn rule(&self) -> Style {
        Style::default().fg(self.border)
    }

    pub fn fg(&self, color: Color) -> Style {
        Style::default().fg(color)
    }

    pub fn strong(&self) -> Style {
        Style::default().fg(self.fg).add_modifier(Modifier::BOLD)
    }

    /// Título de pantalla o de documento.
    pub fn title(&self) -> Style {
        Style::default().fg(self.fg).add_modifier(Modifier::BOLD)
    }

    /// Encabezado de sección: discreto, en mayúsculas.
    pub fn section(&self) -> Style {
        Style::default().fg(self.muted).add_modifier(Modifier::BOLD)
    }

    /// Encabezado de la sección con foco.
    pub fn section_focused(&self) -> Style {
        Style::default()
            .fg(self.primary)
            .add_modifier(Modifier::BOLD)
    }

    pub fn accent(&self) -> Style {
        Style::default().fg(self.primary)
    }

    pub fn accent_bold(&self) -> Style {
        self.accent().add_modifier(Modifier::BOLD)
    }

    /// Fila seleccionada en una lista.
    pub fn selected(&self) -> Style {
        Style::default().bg(self.elevated)
    }

    /// Barras superior e inferior.
    pub fn bar(&self) -> Style {
        Style::default().fg(self.muted).bg(self.surface)
    }

    pub fn surface(&self) -> Style {
        Style::default().fg(self.fg).bg(self.surface)
    }

    pub fn elevated(&self) -> Style {
        Style::default().fg(self.fg).bg(self.elevated)
    }

    /// Tecla en una pista de atajos.
    pub fn key(&self) -> Style {
        Style::default().fg(self.fg).add_modifier(Modifier::BOLD)
    }

    pub fn link(&self) -> Style {
        Style::default()
            .fg(self.blue)
            .add_modifier(Modifier::UNDERLINED)
    }

    pub fn success(&self) -> Style {
        Style::default().fg(self.green)
    }

    pub fn error(&self) -> Style {
        Style::default().fg(self.red)
    }

    pub fn info(&self) -> Style {
        Style::default().fg(self.blue)
    }

    // ── Significados ─────────────────────────────────────────────────────

    pub fn learning_status(&self, status: LearningStatus) -> Color {
        match status {
            LearningStatus::Pending => self.faint,
            LearningStatus::InProgress => self.blue,
            LearningStatus::Learned => self.green,
            LearningStatus::NeedsReview => self.purple,
        }
    }

    pub fn exercise_status(&self, status: ExerciseStatus) -> Color {
        match status {
            ExerciseStatus::NotStarted => self.faint,
            ExerciseStatus::Attempted => self.blue,
            ExerciseStatus::Solved => self.green,
            ExerciseStatus::NeedsReview => self.purple,
        }
    }

    pub fn lesson_status(&self, status: LessonStatus) -> Color {
        match status {
            LessonStatus::NotStarted => self.faint,
            LessonStatus::InProgress => self.blue,
            LessonStatus::Completed => self.green,
            LessonStatus::NeedsReview => self.purple,
        }
    }

    pub fn difficulty(&self, difficulty: Difficulty) -> Color {
        match difficulty {
            Difficulty::Easy => self.green,
            Difficulty::Medium => self.warning,
            Difficulty::Hard => self.red,
        }
    }

    /// Intensidad del heatmap, de 0 (sin actividad) a 4.
    pub fn heat(&self, level: u8) -> Color {
        match level {
            0 => self.elevated,
            1 => mix(self.green, self.bg, 0.30),
            2 => mix(self.green, self.bg, 0.52),
            3 => mix(self.green, self.bg, 0.76),
            _ => self.green,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(ThemeName::default())
    }
}

/// Mezcla lineal de dos colores RGB; `amount` es el peso de `a`.
pub fn mix(a: Color, b: Color, amount: f32) -> Color {
    match (a, b) {
        (Color::Rgb(ar, ag, ab), Color::Rgb(br, bg, bb)) => {
            let blend = |x: u8, y: u8| {
                (x as f32 * amount + y as f32 * (1.0 - amount))
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            Color::Rgb(blend(ar, br), blend(ag, bg), blend(ab, bb))
        }
        _ => a,
    }
}

/// Glifos Unicode compatibles con fuentes sin Nerd Font.
pub mod glyph {
    pub const BRAND: &str = "◆";
    pub const DOT: &str = "●";
    pub const RING: &str = "○";
    pub const HALF: &str = "◐";
    pub const REVIEW: &str = "↻";
    pub const CHECK: &str = "✓";
    pub const CROSS: &str = "✗";
    pub const STAR: &str = "★";
    pub const ARROW: &str = "›";
    pub const POINTER: &str = "▸";
    pub const BAR: &str = "▌";
    pub const SECTION: &str = "▍";
    pub const SEP: &str = "·";
    pub const VRULE: &str = "│";
    pub const HRULE: &str = "─";
    pub const FILL: &str = "━";
    pub const PLAY: &str = "▶";
    pub const PAUSE: &str = "‖";
    pub const LOCK: &str = "◇";
    pub const SPARK: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    pub const SPINNER: [&str; 8] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::THEMES;

    #[test]
    fn mix_blends_rgb_channels() {
        let mixed = mix(Color::Rgb(200, 100, 0), Color::Rgb(0, 0, 0), 0.5);
        assert_eq!(mixed, Color::Rgb(100, 50, 0));
    }

    const ALL: [ThemeName; 2] = [ThemeName::GruvboxDark, ThemeName::GruvboxLight];

    #[test]
    fn heat_levels_are_distinct() {
        for theme in ALL.map(Theme::new) {
            let levels: Vec<_> = (0..5).map(|level| theme.heat(level)).collect();
            for (index, color) in levels.iter().enumerate() {
                assert!(!levels[index + 1..].contains(color));
            }
        }
    }

    #[test]
    fn dark_theme_uses_the_official_palette() {
        let theme = Theme::from_config("gruvbox-dark");
        assert_eq!(theme.bg, Color::Rgb(0x28, 0x28, 0x28));
        assert_eq!(theme.fg, Color::Rgb(0xeb, 0xdb, 0xb2));
        assert_eq!(theme.primary, Color::Rgb(0xfa, 0xbd, 0x2f));
    }

    #[test]
    fn unavailable_names_fall_back_to_the_default() {
        for name in ["", "sentry", "gruvbox-light", "otro"] {
            assert_eq!(Theme::from_config(name), Theme::default(), "{name}");
        }
        assert_eq!(Theme::from_config(THEMES[0]), Theme::default());
    }

    #[test]
    fn meanings_do_not_share_a_color() {
        for theme in ALL.map(Theme::new) {
            let meanings = [
                theme.primary,
                theme.green,
                theme.red,
                theme.blue,
                theme.aqua,
                theme.purple,
                theme.warning,
            ];
            for (index, color) in meanings.iter().enumerate() {
                assert!(!meanings[index + 1..].contains(color));
            }
        }
    }

    #[test]
    fn code_tokens_are_told_apart() {
        for syntax in ALL.map(|name| Theme::new(name).syntax) {
            let tokens = [
                syntax.keyword,
                syntax.string,
                syntax.number,
                syntax.function,
                syntax.kind,
                syntax.variable,
                syntax.operator,
                syntax.punctuation,
                syntax.comment,
            ];
            for (index, color) in tokens.iter().enumerate() {
                assert!(!tokens[index + 1..].contains(color));
            }
        }
    }

    /// Contraste WCAG entre dos colores RGB.
    fn contrast(a: Color, b: Color) -> f64 {
        let luminance = |color: Color| {
            let Color::Rgb(r, g, b) = color else {
                panic!("se esperaba un color RGB")
            };
            let [r, g, b] = [r, g, b].map(|channel| {
                let value = channel as f64 / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_is_readable_on_every_surface() {
        for name in ALL {
            let theme = Theme::new(name);
            for background in [theme.bg, theme.surface, theme.elevated] {
                assert!(contrast(theme.fg, background) >= 7.0, "{name:?}");
                assert!(contrast(theme.muted, background) >= 4.5, "{name:?}");
            }
            // La selección de código debe dejar leer el texto que cubre.
            assert!(
                contrast(theme.fg, theme.syntax.selection) >= 4.5,
                "{name:?}"
            );
        }
        // En oscuro también las pistas apagadas llegan a 3:1.
        let dark = Theme::default();
        for background in [dark.bg, dark.surface, dark.elevated] {
            assert!(contrast(dark.faint, background) >= 3.0);
        }
    }
}
