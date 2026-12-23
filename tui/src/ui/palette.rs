//! Paletas oficiales de Gruvbox.
//!
//! Este es el único lugar de la interfaz con valores RGB. Aquí los colores
//! llevan su nombre original (`bg0`, `fg1`, `yellow`…); su significado dentro
//! de BASIC lo decide `theme`.

use ratatui::style::Color;

const fn hex(value: u32) -> Color {
    Color::Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// Colores de una variante de Gruvbox. Los fondos van del más alejado del
/// texto (`bg0_h`) al más cercano (`bg4`) y los textos, del más intenso
/// (`fg0`) al más apagado (`fg4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub bg0_h: Color,
    pub bg0: Color,
    pub bg1: Color,
    pub bg2: Color,
    pub bg3: Color,
    pub bg4: Color,
    pub gray: Color,
    pub fg4: Color,
    pub fg3: Color,
    pub fg2: Color,
    pub fg1: Color,
    pub fg0: Color,
    pub red: Color,
    pub green: Color,
    pub yellow: Color,
    pub blue: Color,
    pub purple: Color,
    pub aqua: Color,
    pub orange: Color,
}

/// Gruvbox Dark con los acentos brillantes.
pub const GRUVBOX_DARK: Palette = Palette {
    bg0_h: hex(0x1d2021),
    bg0: hex(0x282828),
    bg1: hex(0x3c3836),
    bg2: hex(0x504945),
    bg3: hex(0x665c54),
    bg4: hex(0x7c6f64),
    gray: hex(0x928374),
    fg4: hex(0xa89984),
    fg3: hex(0xbdae93),
    fg2: hex(0xd5c4a1),
    fg1: hex(0xebdbb2),
    fg0: hex(0xfbf1c7),
    red: hex(0xfb4934),
    green: hex(0xb8bb26),
    yellow: hex(0xfabd2f),
    blue: hex(0x83a598),
    purple: hex(0xd3869b),
    aqua: hex(0x8ec07c),
    orange: hex(0xfe8019),
};

/// Gruvbox Light con los acentos oscuros, que son los legibles sobre claro.
pub const GRUVBOX_LIGHT: Palette = Palette {
    bg0_h: hex(0xf9f5d7),
    bg0: hex(0xfbf1c7),
    bg1: hex(0xebdbb2),
    bg2: hex(0xd5c4a1),
    bg3: hex(0xbdae93),
    bg4: hex(0xa89984),
    gray: hex(0x928374),
    fg4: hex(0x7c6f64),
    fg3: hex(0x665c54),
    fg2: hex(0x504945),
    fg1: hex(0x3c3836),
    fg0: hex(0x282828),
    red: hex(0x9d0006),
    green: hex(0x79740e),
    yellow: hex(0xb57614),
    blue: hex(0x076678),
    purple: hex(0x8f3f71),
    aqua: hex(0x427b58),
    orange: hex(0xaf3a03),
};
