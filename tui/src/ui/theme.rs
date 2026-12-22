//! Tokens de diseño: paletas, estilos semánticos y glifos.
//!
//! Las pantallas no eligen colores: piden un significado (`success`,
//! `selected`, `status_color`…) y el tema decide cómo se ve. Así el color
//! comunica información y la identidad es la misma en toda la aplicación.

use ratatui::style::{Color, Modifier, Style};

use crate::code_lab::domain::{Difficulty, ExerciseStatus, LessonStatus};
use crate::domain::LearningStatus;

/// Paleta y estilos semánticos de BASIC.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// Fondo de la aplicación.
    pub bg: Color,
    /// Barras, bloques de código y paneles secundarios.
    pub surface: Color,
    /// Selección, modales y elementos elevados.
    pub elevated: Color,
    /// Separadores y glifos de muy baja prioridad.
    pub border: Color,
    /// Texto principal.
    pub fg: Color,
    /// Texto secundario: metadatos, etiquetas.
    pub muted: Color,
    /// Texto terciario: pistas apagadas, numeración.
    pub faint: Color,
    /// Foco, selección y elemento activo.
    pub primary: Color,
    /// Completado, correcto, actividad.
    pub green: Color,
    /// En curso, información, enlaces.
    pub blue: Color,
    /// Práctica y código.
    pub aqua: Color,
    /// Error, fallo, concentración.
    pub red: Color,
    /// Repaso espaciado.
    pub purple: Color,
    /// Tipos y constantes en el resaltado de sintaxis.
    pub orange: Color,
    /// Avisos, dificultad media y calificación difícil.
    pub warning: Color,
    /// Marca y dato destacado en los gráficos.
    pub highlight: Color,
    /// Series de los gráficos y heatmap.
    pub chart: Color,
}

impl Theme {
    /// Tema por nombre; un nombre desconocido usa el predeterminado.
    pub fn named(name: &str) -> Self {
        match name {
            "gruvbox-dark" => Self::gruvbox_dark(),
            _ => Self::sentry(),
        }
    }

    /// Violeta profundo con acentos lavanda y rosa, inspirado en Sentry.
    pub fn sentry() -> Self {
        Self {
            bg: Color::Rgb(0x18, 0x12, 0x25),
            surface: Color::Rgb(0x22, 0x1a, 0x35),
            elevated: Color::Rgb(0x36, 0x29, 0x54),
            border: Color::Rgb(0x4a, 0x3c, 0x69),
            fg: Color::Rgb(0xf3, 0xef, 0xfa),
            muted: Color::Rgb(0xb3, 0xa8, 0xc9),
            faint: Color::Rgb(0x85, 0x79, 0xa1),
            primary: Color::Rgb(0xa7, 0x8b, 0xfa),
            green: Color::Rgb(0x4a, 0xde, 0xa0),
            blue: Color::Rgb(0x6c, 0xb6, 0xff),
            aqua: Color::Rgb(0x5e, 0xdc, 0xe0),
            red: Color::Rgb(0xff, 0x5c, 0x6c),
            purple: Color::Rgb(0xff, 0x7a, 0xc6),
            orange: Color::Rgb(0xff, 0x9a, 0x5a),
            warning: Color::Rgb(0xfd, 0xc0, 0x3f),
            highlight: Color::Rgb(0xff, 0x55, 0xb0),
            chart: Color::Rgb(0x8b, 0x6c, 0xff),
        }
    }

    pub fn gruvbox_dark() -> Self {
        Self {
            bg: Color::Rgb(0x28, 0x28, 0x28),
            surface: Color::Rgb(0x32, 0x30, 0x2f),
            elevated: Color::Rgb(0x3c, 0x38, 0x36),
            border: Color::Rgb(0x50, 0x49, 0x45),
            fg: Color::Rgb(0xeb, 0xdb, 0xb2),
            muted: Color::Rgb(0x92, 0x83, 0x74),
            faint: Color::Rgb(0x66, 0x5c, 0x54),
            primary: Color::Rgb(0xfa, 0xbd, 0x2f),
            green: Color::Rgb(0xb8, 0xbb, 0x26),
            blue: Color::Rgb(0x83, 0xa5, 0x98),
            aqua: Color::Rgb(0x8e, 0xc0, 0x7c),
            red: Color::Rgb(0xfb, 0x49, 0x34),
            purple: Color::Rgb(0xd3, 0x86, 0x9b),
            orange: Color::Rgb(0xfe, 0x80, 0x19),
            warning: Color::Rgb(0xfa, 0xbd, 0x2f),
            highlight: Color::Rgb(0xfa, 0xbd, 0x2f),
            chart: Color::Rgb(0xb8, 0xbb, 0x26),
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
            0 => self.surface,
            1 => mix(self.chart, self.bg, 0.30),
            2 => mix(self.chart, self.bg, 0.52),
            3 => mix(self.chart, self.bg, 0.76),
            _ => self.chart,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::sentry()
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

    #[test]
    fn heat_levels_are_distinct() {
        for theme in THEMES.map(Theme::named) {
            let levels: Vec<_> = (0..5).map(|level| theme.heat(level)).collect();
            for (index, color) in levels.iter().enumerate() {
                assert!(!levels[index + 1..].contains(color));
            }
        }
    }

    #[test]
    fn themes_resolve_by_name_with_a_default() {
        assert_eq!(
            Theme::named("gruvbox-dark").bg,
            Color::Rgb(0x28, 0x28, 0x28)
        );
        assert_eq!(Theme::named("sentry").bg, Theme::default().bg);
        assert_eq!(Theme::named("desconocido").bg, Theme::default().bg);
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
    fn sentry_text_is_readable_on_its_backgrounds() {
        let theme = Theme::sentry();
        for background in [theme.bg, theme.surface, theme.elevated] {
            assert!(contrast(theme.fg, background) >= 7.0);
            assert!(contrast(theme.muted, background) >= 4.5);
            assert!(contrast(theme.faint, background) >= 3.0);
        }
    }
}
