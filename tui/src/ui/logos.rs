//! Logotipos de las tecnologías.
//!
//! Son dibujos propios hechos con píxeles de texto: cada carácter de `rows`
//! es un píxel y la letra elige un color del tema. Se pintan con medios
//! bloques (`▀▄█`), así que un píxel es cuadrado y cualquier terminal con
//! Unicode los muestra, sin imágenes ni Nerd Fonts.
//!
//! Hay tres tamaños a partir de una sola definición: el dibujo normal, el
//! ampliado (el doble, suavizando los bordes) y una marca tipográfica
//! compacta. Nunca se recortan: si un tamaño no cabe, se usa el siguiente.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

use crate::technology::TechnologyId;

use super::theme::{Theme, mix};

struct Art {
    /// Color de la marca compacta y de las listas.
    tint: u8,
    /// Píxeles: `.` y `k` dejan ver el fondo.
    rows: &'static [&'static str],
}

/// Tamaño de un logotipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// Dos píxeles por cada uno del dibujo; para la cabecera.
    Large,
    Full,
    /// Marca tipográfica sobre una placa de color.
    Compact,
}

/// Ancho y alto máximos, en celdas, de cualquier logotipo normal.
pub const FULL: (u16, u16) = (24, 7);
/// Ancho y alto máximos de cualquier marca compacta.
pub const COMPACT: (u16, u16) = (16, 4);

/// Un dibujo por tecnología, en el orden del registro.
const ARTS: &[Art] = &[
    // ingles
    Art {
        tint: b'b',
        rows: &[
            "..bbbbbbbbbbbbbb..",
            ".bbbbbbbbbbbbbbbb.",
            "bbbbbbbbbbbbbbbbbb",
            "bbbkkkkbbkbbbkbbbb",
            "bbbkbbbbbkkbbkbbbb",
            "bbbkkkbbbkbkbkbbbb",
            "bbbkbbbbbkbbkkbbbb",
            "bbbkkkkbbkbbbkbbbb",
            "bbbbbbbbbbbbbbbbbb",
            ".bbbbbbbbbbbbbbbb.",
            "...bbbb...........",
            "...bb.............",
        ],
    },
    // javascript
    Art {
        tint: b'y',
        rows: &[
            "yyyyyyyyyyyyyy",
            "yyyyyyyyyyyyyy",
            "yyyyyyyyyyyyyy",
            "yyyyyyyyyyyyyy",
            "yyyyyyyyyyyyyy",
            "yyyyykkyykkkky",
            "yyyyykkykkyyyy",
            "yyyyykkykkyyyy",
            "yyyyykkyykkkyy",
            "yyyyykkyyyykky",
            "ykkyykkyyyykky",
            "yykkkkyykkkkyy",
            "yyyyyyyyyyyyyy",
            "yyyyyyyyyyyyyy",
        ],
    },
    // typescript
    Art {
        tint: b'b',
        rows: &[
            "bbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbb",
            "bkkkkkkbbkkkkb",
            "bbbkkbbbkkbbbb",
            "bbbkkbbbkkbbbb",
            "bbbkkbbbbkkkbb",
            "bbbkkbbbbbbkkb",
            "bbbkkbbbbbbkkb",
            "bbbkkbbbkkkkbb",
            "bbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbb",
        ],
    },
    // csharp
    Art {
        tint: b'p',
        rows: &[
            "......pppp......",
            "....pppppppp....",
            "..pppppppppppp..",
            "pppppppppppppppp",
            "ppkkkkpppppppppp",
            "pkkppkkppkpkpppp",
            "pkkpppppkkkkkppp",
            "pkkppppppkpkpppp",
            "pkkppkkpkkkkkppp",
            "ppkkkkpppkpkpppp",
            "pppppppppppppppp",
            "..pppppppppppp..",
            "....pppppppp....",
            "......pppp......",
        ],
    },
    // cpp
    Art {
        tint: b'b',
        rows: &[
            "......bbbb......",
            "....bbbbbbbb....",
            "..bbbbbbbbbbbb..",
            "bbbbbbbbbbbbbbbb",
            "bbkkkkbbbbbbbbbb",
            "bkkbbkkbbkbbbkbb",
            "bkkbbbbbkkkbkkkb",
            "bkkbbbbbbkbbbkbb",
            "bkkbbkkbbbbbbbbb",
            "bbkkkkbbbbbbbbbb",
            "bbbbbbbbbbbbbbbb",
            "..bbbbbbbbbbbb..",
            "....bbbbbbbb....",
            "......bbbb......",
        ],
    },
    // rust
    Art {
        tint: b'o',
        rows: &[
            "......o..o......",
            "...o.oooooo.o...",
            "...oooooooooo...",
            ".oooo......oooo.",
            "..oo.oooooo.oo..",
            "oooo.oo..oo.oooo",
            ".ooo.oo..oo.ooo.",
            ".ooo.ooooo..ooo.",
            "oooo.oo.oo..oooo",
            "..oo.oo..oo.oo..",
            ".oooo......oooo.",
            "...oooooooooo...",
            "...o.oooooo.o...",
            "......o..o......",
        ],
    },
    // python
    Art {
        tint: b'b',
        rows: &[
            "....bbbbbb....",
            "...bkbbbbbb...",
            "...bbbbbbbb...",
            ".......bbbb...",
            ".bbbbbbbbbb.yy",
            "bbbbbbbbbbb.yy",
            "bbbbbbbbbb.yyy",
            "bbb.yyyyyyyyyy",
            "bb.yyyyyyyyyyy",
            "bb.yyyyyyyyyy.",
            "...yyyy.......",
            "...yyyyyyyy...",
            "...yyyyyyky...",
            "....yyyyyy....",
        ],
    },
    // php
    Art {
        tint: b'p',
        rows: &[
            ".......pppppppppp.......",
            "....pppppppppppppppp....",
            "..ppppppppkkpppppppppp..",
            ".pppppppppkkppppppppppp.",
            "ppppkkkkppkkkkppkkkkpppp",
            "ppppkkpkkpkkpkkpkkpkkppp",
            "ppppkkpkkpkkpkkpkkpkkppp",
            "ppppkkkkppkkpkkpkkkkpppp",
            ".pppkkppppppppppkkppppp.",
            "..ppkkppppppppppkkpppp..",
            "....pppppppppppppppp....",
            ".......pppppppppp.......",
        ],
    },
    // java
    Art {
        tint: b'o',
        rows: &[
            ".......o........",
            "......oo........",
            ".....oo..o......",
            "....oo..oo......",
            "....oo.oo.......",
            ".....oo.oo......",
            "......oo.o......",
            "................",
            "..bbbbbbbbbb....",
            "..bbbbbbbbbbbb..",
            "..bbbbbbbbbb..b.",
            "...bbbbbbbbbbb..",
            "....bbbbbbbb....",
            ".bbbbbbbbbbbbbb.",
        ],
    },
    // html-css
    Art {
        tint: b'o',
        rows: &[
            "oooooooooo..bbbbbbbbbb",
            "oooooooooo..bbbbbbbbbb",
            "ookkkkkkoo..bbkkkkkkbb",
            "ookkoooooo..bbbbbbkkbb",
            "ookkkkkooo..bbbkkkkbbb",
            "ooooookkoo..bbbbbbkkbb",
            "ookkookkoo..bbkkbbkkbb",
            "oookkkkooo..bbbkkkkbbb",
            "oooooooooo..bbbbbbbbbb",
            ".oooooooo....bbbbbbbb.",
            "..oooooo......bbbbbb..",
            "....oo..........bb....",
        ],
    },
    // sql
    Art {
        tint: b'a',
        rows: &[
            "...aaaaaaaaaa...",
            ".aaaaaaaaaaaaaa.",
            "aaaaaaaaaaaaaaaa",
            ".aaaaaaaaaaaaaa.",
            "a..aaaaaaaaaa..a",
            "aaa..........aaa",
            "aaaaaaaaaaaaaaaa",
            "aaakkkakkkakaaaa",
            "aaakaaakakakaaaa",
            "aaakkkakakakaaaa",
            "aaaaakakkkakaaaa",
            "aaakkkaaakakkkaa",
            ".aaaaaaaaaaaaaa.",
            "...aaaaaaaaaa...",
        ],
    },
    // linux
    Art {
        tint: b'w',
        rows: &[
            "......ssss......",
            ".....ssssss.....",
            ".....swwwws.....",
            ".....skwwks.....",
            ".....swoows.....",
            "....sswwwwss....",
            "...sswwwwwwss...",
            "..ssswwwwwwsss..",
            "..sswwwwwwwwss..",
            ".ssswwwwwwwwsss.",
            ".s.swwwwwwwws.s.",
            "..oosswwwwssoo..",
            ".ooooossssooooo.",
            "..oooo....oooo..",
        ],
    },
    // docker
    Art {
        tint: b'b',
        rows: &[
            "..........aaa...........",
            "..........aaa.....bb....",
            "..................bbb...",
            "..aaa.aaa.aaa.aaa.bbbbb.",
            "..aaa.aaa.aaa.aaa.bbbbbb",
            "..................bbbb..",
            "bbbbbbbbbbbbbbbbbbbbbb..",
            "bbbbbbbbbbbbbbbbbbbbb...",
            ".bbbbkbbbbbbbbbbbbbb....",
            ".bbbbbbbbbbbbbbbbbb.....",
            "..bbbbbbbbbbbbbbbb......",
            "....bbbbbbbbbbbb........",
        ],
    },
    // git
    Art {
        tint: b'r',
        rows: &[
            "......rr......",
            ".....rrrr.....",
            "....rkkrrr....",
            "...rrkkrrrr...",
            "..rrrkkkrrrr..",
            ".rrrrkkkkrrrr.",
            "rrrrrkkrkkkrrr",
            "rrrrrkkrrkkrrr",
            ".rrrrkkrrrrrr.",
            "..rrrkkrrrrr..",
            "...rkkkkrrr...",
            "....rkkrrr....",
            ".....rrrr.....",
            "......rr......",
        ],
    },
    // api
    Art {
        tint: b'a',
        rows: &[
            "..aa..............aa..",
            ".aa................aa.",
            ".aa................aa.",
            ".aa...w..www.www...aa.",
            "aa...w.w.w.w..w.....aa",
            "aa...www.www..w.....aa",
            ".aa..w.w.w....w....aa.",
            ".aa..w.w.w...www...aa.",
            ".aa................aa.",
            "..aa..............aa..",
        ],
    },
    // arquitectura
    Art {
        tint: b'o',
        rows: &[
            "........oooo........",
            "....oooooooooooo....",
            "oooooooooooooooooooo",
            "....oooooooooooo....",
            "bb......oooo......bb",
            "bbbbbb........bbbbbb",
            "....bbbbbbbbbbbb....",
            "aa......bbbb......aa",
            "aaaaaa........aaaaaa",
            "....aaaaaaaaaaaa....",
            "........aaaa........",
            "....................",
        ],
    },
    // blockchain
    Art {
        tint: b'g',
        rows: &[
            "....gg..................",
            "..gggggg................",
            "gggggggggg..............",
            "aaggggggss..............",
            "aaaaggssss........gg....",
            "aaaaasssss......gggggg..",
            "aaaaassssswwwwgggggggggg",
            "aaaaassssswwwwaaggggggss",
            "..aaasss......aaaaggssss",
            "....as........aaaaasssss",
            "..............aaaaasssss",
            "..............aaaaasssss",
            "................aaasss..",
            "..................as....",
        ],
    },
    // latex
    Art {
        tint: b'a',
        rows: &[
            "........................",
            "ww..aa.wwwwww....ww..ww.",
            "ww.a..awwwwww....ww..ww.",
            "ww.aaaa..ww.......wwww..",
            "ww.a..a..ww.aaaaa..ww...",
            "ww.a..a..ww.aa.....ww...",
            "ww.......ww.aa.....ww...",
            "ww.......ww.aaaa..wwww..",
            "wwwww....ww.aa...ww..ww.",
            "wwwww....ww.aa...ww..ww.",
            "............aa..........",
            "............aaaaa.......",
        ],
    },
];

/// Letras de 5 píxeles de alto para las marcas compactas.
fn letter(character: char) -> [&'static str; 5] {
    match character.to_ascii_uppercase() {
        'A' => [".k.", "k.k", "kkk", "k.k", "k.k"],
        'B' => ["kk.", "k.k", "kk.", "k.k", "kk."],
        'C' => ["kkk", "k..", "k..", "k..", "kkk"],
        'D' => ["kk.", "k.k", "k.k", "k.k", "kk."],
        'E' => ["kkk", "k..", "kk.", "k..", "kkk"],
        'G' => ["kkk", "k..", "k.k", "k.k", "kkk"],
        'H' => ["k.k", "k.k", "kkk", "k.k", "k.k"],
        'I' => ["k", "k", "k", "k", "k"],
        'J' => ["..k", "..k", "..k", "k.k", "kkk"],
        'K' => ["k.k", "k.k", "kk.", "k.k", "k.k"],
        'L' => ["k..", "k..", "k..", "k..", "kkk"],
        'N' => ["k..k", "kk.k", "k.kk", "k..k", "k..k"],
        'P' => ["kkk", "k.k", "kkk", "k..", "k.."],
        'Q' => ["kkk", "k.k", "k.k", "kkk", "..k"],
        'R' => ["kkk", "k.k", "kk.", "k.k", "k.k"],
        'S' => ["kkk", "k..", "kkk", "..k", "kkk"],
        'T' => ["kkk", ".k.", ".k.", ".k.", ".k."],
        'V' => ["k.k", "k.k", "k.k", "k.k", ".k."],
        'X' => ["k.k", "k.k", ".k.", "k.k", "k.k"],
        'Y' => ["k.k", "k.k", ".k.", ".k.", ".k."],
        '#' => [".k.k.", "kkkkk", ".k.k.", "kkkkk", ".k.k."],
        '+' => ["...", ".k.", "kkk", ".k.", "..."],
        '<' => ["..k", ".k.", "k..", ".k.", "..k"],
        '>' => ["k..", ".k.", "..k", ".k.", "k.."],
        '/' => ["..k", "..k", ".k.", "k..", "k.."],
        _ => ["", "", "", "", ""],
    }
}

type Pixels = Vec<Vec<u8>>;

fn pixels(id: TechnologyId, size: Size) -> Pixels {
    let art = &ARTS[id.index()];
    match size {
        Size::Full => art.rows.iter().map(|row| row.bytes().collect()).collect(),
        Size::Large => double(&pixels(id, Size::Full)),
        Size::Compact => plate(id.get().mark, art.tint),
    }
}

/// Texto calado sobre una placa de color, con un píxel de margen.
fn plate(mark: &str, tint: u8) -> Pixels {
    let mut rows = vec![vec![tint; 2]; 7];
    for (index, character) in mark.chars().enumerate() {
        let glyph = letter(character);
        for (row, pixels) in rows.iter_mut().enumerate() {
            if index > 0 {
                pixels.push(tint);
            }
            let line = row.checked_sub(1).and_then(|row| glyph.get(row));
            let line = line.copied().unwrap_or("");
            pixels.extend((0..glyph[0].len()).map(|x| match line.as_bytes().get(x) {
                Some(b'k') => b'k',
                _ => tint,
            }));
        }
    }
    for pixels in &mut rows {
        pixels.extend([tint; 2]);
    }
    rows.push(vec![b'.'; rows[0].len()]);
    rows
}

/// Amplía al doble redondeando las esquinas (algoritmo Scale2x).
fn double(source: &Pixels) -> Pixels {
    let (height, width) = (source.len(), source[0].len());
    let at = |x: Option<usize>, y: Option<usize>| -> u8 {
        match (x, y) {
            (Some(x), Some(y)) if x < width && y < height => source[y][x],
            _ => b'.',
        }
    };
    let mut result = vec![vec![b'.'; width * 2]; height * 2];
    for y in 0..height {
        for x in 0..width {
            let center = source[y][x];
            let up = at(Some(x), y.checked_sub(1));
            let down = at(Some(x), Some(y + 1));
            let left = at(x.checked_sub(1), Some(y));
            let right = at(Some(x + 1), Some(y));
            let corner = |a: u8, b: u8| {
                if up != down && left != right && a == b {
                    a
                } else {
                    center
                }
            };
            result[y * 2][x * 2] = corner(left, up);
            result[y * 2][x * 2 + 1] = corner(right, up);
            result[y * 2 + 1][x * 2] = corner(left, down);
            result[y * 2 + 1][x * 2 + 1] = corner(right, down);
        }
    }
    result
}

fn color(pixel: u8, theme: &Theme) -> Option<Color> {
    Some(match pixel {
        b'y' => theme.primary,
        b'b' => theme.blue,
        b'r' => theme.red,
        b'g' => theme.green,
        b'a' => theme.aqua,
        b'p' => theme.purple,
        b'o' => theme.warning,
        b'w' => theme.fg,
        b's' => mix(theme.muted, theme.bg, 0.45),
        _ => return None,
    })
}

/// Color de identidad de una tecnología.
pub fn tint(id: TechnologyId, theme: &Theme) -> Color {
    color(ARTS[id.index()].tint, theme).unwrap_or(theme.fg)
}

/// Marca de una sola línea para listas: ` JS `, siempre de cinco columnas.
pub fn mark(id: TechnologyId, theme: &Theme, dim: bool) -> Span<'static> {
    let color = tint(id, theme);
    let style = if dim {
        Style::default().fg(theme.muted).bg(theme.elevated)
    } else {
        Style::default()
            .fg(theme.bg)
            .bg(color)
            .add_modifier(Modifier::BOLD)
    };
    Span::styled(format!("{:^5}", id.get().mark), style)
}

/// Marca para lo que está sin empezar: conserva su color sin competir con lo
/// que ya está en marcha.
pub fn mark_soft(id: TechnologyId, theme: &Theme) -> Span<'static> {
    Span::styled(
        format!("{:^5}", id.get().mark),
        Style::default()
            .fg(tint(id, theme))
            .bg(theme.elevated)
            .add_modifier(Modifier::BOLD),
    )
}

/// Marca de un lenguaje de Code Lab, que comparte identificador con su
/// tecnología.
pub fn mark_of(language: &str, theme: &Theme) -> Span<'static> {
    match TechnologyId::parse(language) {
        Some(id) => mark(id, theme, false),
        None => Span::styled(format!("{language:^5}"), theme.muted()),
    }
}

/// Ancho y alto de un logotipo en celdas.
pub fn measure(id: TechnologyId, size: Size) -> (u16, u16) {
    let pixels = pixels(id, size);
    (pixels[0].len() as u16, pixels.len().div_ceil(2) as u16)
}

/// El mayor tamaño que cabe entero en un área, sin pasar de `size`.
pub fn fitting(id: TechnologyId, size: Size, width: u16, height: u16) -> Option<Size> {
    let options: &[Size] = match size {
        Size::Large => &[Size::Large, Size::Full, Size::Compact],
        Size::Full => &[Size::Full, Size::Compact],
        Size::Compact => &[Size::Compact],
    };
    options.iter().copied().find(|size| {
        let (needed_width, needed_height) = measure(id, *size);
        needed_width <= width && needed_height <= height
    })
}

/// Pinta el logotipo en la esquina superior izquierda de `area`. `dim` lo
/// apaga hacia `background` para lo que todavía no tiene contenido.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    id: TechnologyId,
    size: Size,
    background: Color,
    dim: bool,
) {
    let Some(size) = fitting(id, size, area.width, area.height) else {
        return;
    };
    let resolve = |pixel: Option<&u8>| {
        let color = pixel.and_then(|pixel| color(*pixel, theme))?;
        Some(if dim {
            mix(color, background, 0.35)
        } else {
            color
        })
    };
    let pixels = pixels(id, size);
    let buffer = frame.buffer_mut();
    for (row, pair) in pixels.chunks(2).enumerate() {
        for x in 0..pair[0].len() {
            let top = resolve(pair[0].get(x));
            let bottom = resolve(pair.get(1).and_then(|row| row.get(x)));
            let (symbol, style) = match (top, bottom) {
                (None, None) => continue,
                (Some(top), None) => ("▀", Style::default().fg(top)),
                (None, Some(bottom)) => ("▄", Style::default().fg(bottom)),
                (Some(top), Some(bottom)) if top == bottom => ("█", Style::default().fg(top)),
                (Some(top), Some(bottom)) => ("▀", Style::default().fg(top).bg(bottom)),
            };
            if let Some(cell) = buffer.cell_mut((area.x + x as u16, area.y + row as u16)) {
                cell.set_symbol(symbol).set_style(style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::technology::TECHNOLOGIES;

    #[test]
    fn every_technology_has_a_well_formed_logo() {
        assert_eq!(ARTS.len(), TECHNOLOGIES.len());
        let theme = Theme::default();
        let mut seen = HashSet::new();
        for id in TechnologyId::all() {
            let art = &ARTS[id.index()];
            assert!(seen.insert(art.rows), "{id}: logotipo repetido");
            assert_eq!(art.rows.len() % 2, 0, "{id}: alto impar");
            for row in art.rows {
                assert_eq!(row.len(), art.rows[0].len(), "{id}: filas desiguales");
                for pixel in row.bytes() {
                    assert!(
                        matches!(pixel, b'.' | b'k') || color(pixel, &theme).is_some(),
                        "{id}: píxel desconocido"
                    );
                }
            }
            let (width, height) = measure(id, Size::Full);
            assert!(width <= FULL.0 && height <= FULL.1, "{id}");
            assert_eq!(measure(id, Size::Large), (width * 2, height * 2), "{id}");
            let (width, height) = measure(id, Size::Compact);
            assert!(width <= COMPACT.0 && height <= COMPACT.1, "{id}: {width}");
            assert_eq!(mark(id, &theme, false).width(), 5, "{id}");
        }
    }

    #[test]
    fn marks_only_use_letters_that_exist() {
        for technology in TECHNOLOGIES {
            for character in technology.mark.chars() {
                assert!(!letter(character)[0].is_empty(), "{character}");
            }
        }
    }

    #[test]
    fn a_logo_that_does_not_fit_steps_down_instead_of_being_cut() {
        let id = TechnologyId::parse("docker").unwrap();
        assert_eq!(fitting(id, Size::Large, 60, 20), Some(Size::Large));
        assert_eq!(fitting(id, Size::Large, 30, 20), Some(Size::Full));
        assert_eq!(fitting(id, Size::Large, 20, 20), Some(Size::Compact));
        assert_eq!(fitting(id, Size::Large, 5, 20), None);
    }
}
