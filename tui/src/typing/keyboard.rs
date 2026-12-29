//! Distribuciones de teclado: dónde está cada carácter y qué dedo lo pulsa.

/// Distribución elegida por el usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// Inglés de EE. UU. Sin `ñ` ni tildes: se acepta la letra sencilla, así
    /// que los mismos textos se pueden escribir con cualquier teclado.
    #[default]
    Us,
    Spain,
    LatinAmerica,
}

/// Pulsación de una tecla, por su posición física.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stroke {
    pub row: usize,
    pub column: usize,
    pub shift: bool,
    pub altgr: bool,
}

/// Cuatro filas de teclas: sin modificador, con Mayús y con AltGr.
struct Map {
    base: [&'static str; 4],
    shift: [&'static str; 4],
    altgr: [&'static str; 4],
}

const US: Map = Map {
    base: [
        "`1234567890-=",
        "qwertyuiop[]\\",
        "asdfghjkl;'",
        "zxcvbnm,./",
    ],
    shift: [
        "~!@#$%^&*()_+",
        "QWERTYUIOP{}|",
        "ASDFGHJKL:\"",
        "ZXCVBNM<>?",
    ],
    altgr: ["", "", "", ""],
};

const SPAIN: Map = Map {
    base: [
        "º1234567890'¡",
        "qwertyuiop`+",
        "asdfghjklñ´ç",
        "<zxcvbnm,.-",
    ],
    shift: [
        "ª!\"·$%&/()=?¿",
        "QWERTYUIOP^*",
        "ASDFGHJKLÑ¨Ç",
        ">ZXCVBNM;:_",
    ],
    altgr: ["\\|@#~€¬", "          []", "          {}", ""],
};

const LATIN_AMERICA: Map = Map {
    base: [
        "|1234567890'¿",
        "qwertyuiop´+",
        "asdfghjklñ{}",
        "<zxcvbnm,.-",
    ],
    shift: [
        "°!\"#$%&/()=?¡",
        "QWERTYUIOP¨*",
        "ASDFGHJKLÑ[]",
        ">ZXCVBNM;:_",
    ],
    altgr: ["¬          \\", "@          ~", "          ^`", ""],
};

impl Layout {
    const ALL: [Self; 3] = [Self::Us, Self::Spain, Self::LatinAmerica];

    pub fn code(self) -> &'static str {
        match self {
            Self::Us => "us",
            Self::Spain => "es",
            Self::LatinAmerica => "latam",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layout| layout.code() == code)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Us => "Inglés (EE. UU.)",
            Self::Spain => "Español (España)",
            Self::LatinAmerica => "Español (Latinoamérica)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Us => Self::Spain,
            Self::Spain => Self::LatinAmerica,
            Self::LatinAmerica => Self::Us,
        }
    }

    /// ¿Tiene `ñ` y tildes?
    pub fn spanish(self) -> bool {
        self != Self::Us
    }

    /// Tecla que corresponde a un carácter del texto.
    pub fn key_for(self, character: char) -> char {
        if self.spanish() {
            character
        } else {
            plain(character)
        }
    }

    /// ¿Vale `typed` para escribir `expected`? La letra con tilde siempre
    /// vale: puede llegar de una tecla Compose.
    pub fn accepts(self, expected: char, typed: char) -> bool {
        typed == expected || typed == self.key_for(expected)
    }

    fn map(self) -> &'static Map {
        match self {
            Self::Us => &US,
            Self::Spain => &SPAIN,
            Self::LatinAmerica => &LATIN_AMERICA,
        }
    }

    /// Filas de teclas sin modificador, para dibujar el teclado.
    pub fn rows(self) -> &'static [&'static str; 4] {
        &self.map().base
    }

    /// Pulsaciones que producen un carácter: ninguna si no está en el
    /// teclado y dos si necesita una tilde antes.
    pub fn strokes(self, character: char) -> Vec<Stroke> {
        let character = self.key_for(character);
        if let Some(stroke) = self.find(character) {
            return vec![stroke];
        }
        let base = plain(character);
        if base == character {
            return Vec::new();
        }
        let accent = if "üÜ".contains(character) {
            '¨'
        } else {
            '´'
        };
        [accent, base]
            .into_iter()
            .filter_map(|part| self.find(part))
            .collect()
    }

    fn find(self, character: char) -> Option<Stroke> {
        if character == ' ' {
            return None;
        }
        let map = self.map();
        [
            (&map.base, false, false),
            (&map.shift, true, false),
            (&map.altgr, false, true),
        ]
        .into_iter()
        .find_map(|(rows, shift, altgr)| {
            rows.iter().enumerate().find_map(|(row, keys)| {
                keys.chars()
                    .position(|key| key == character)
                    .map(|column| Stroke {
                        row,
                        column,
                        shift,
                        altgr,
                    })
            })
        })
    }

    /// Dedo que pulsa una tecla.
    pub fn finger(self, row: usize, column: usize) -> &'static str {
        // La fila de números y la inferior de los teclados ISO tienen una
        // tecla más a la izquierda.
        let shifted = row == 0 || (row == 3 && self.spanish());
        match column.saturating_sub(usize::from(shifted)) {
            0 => "meñique izquierdo",
            1 => "anular izquierdo",
            2 => "corazón izquierdo",
            3 | 4 => "índice izquierdo",
            5 | 6 => "índice derecho",
            7 => "corazón derecho",
            8 => "anular derecho",
            _ => "meñique derecho",
        }
    }
}

/// Letra sin tilde y signo de apertura convertido en el de cierre.
fn plain(character: char) -> char {
    match character {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        'ñ' => 'n',
        'Á' => 'A',
        'É' => 'E',
        'Í' => 'I',
        'Ó' => 'O',
        'Ú' | 'Ü' => 'U',
        'Ñ' => 'N',
        '¿' => '?',
        '¡' => '!',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingers(layout: Layout, character: char) -> Vec<&'static str> {
        layout
            .strokes(character)
            .iter()
            .map(|stroke| layout.finger(stroke.row, stroke.column))
            .collect()
    }

    #[test]
    fn letters_have_the_same_finger_on_every_layout() {
        for layout in Layout::ALL {
            for (letters, finger) in [
                ("qaz1", "meñique izquierdo"),
                ("wsx2", "anular izquierdo"),
                ("edc3", "corazón izquierdo"),
                ("rfvtgb45", "índice izquierdo"),
                ("yhnujm67", "índice derecho"),
                ("ik,8", "corazón derecho"),
                ("ol.9", "anular derecho"),
                ("p0", "meñique derecho"),
            ] {
                for letter in letters.chars() {
                    assert_eq!(fingers(layout, letter), [finger], "{layout:?} {letter}");
                }
            }
        }
    }

    #[test]
    fn accents_need_two_strokes_only_on_spanish_keyboards() {
        for layout in [Layout::Spain, Layout::LatinAmerica] {
            assert_eq!(layout.strokes('é').len(), 2);
            let capital = layout.strokes('Ü');
            assert!(capital[0].shift && capital[1].shift);
            assert_eq!(layout.strokes('ñ').len(), 1);
            assert!(!layout.accepts('é', 'e'));
        }
        assert_eq!(Layout::Us.strokes('é'), Layout::Us.strokes('e'));
        for (expected, typed) in [('é', 'e'), ('é', 'é'), ('ñ', 'n'), ('¿', '?')] {
            assert!(Layout::Us.accepts(expected, typed));
        }
        assert!(!Layout::Us.accepts('e', 'é'));
    }

    #[test]
    fn symbols_know_their_modifier() {
        let spain = Layout::Spain.strokes('{')[0];
        assert!(spain.altgr && !spain.shift);
        assert!(Layout::Us.strokes('{')[0].shift);
        assert!(!Layout::LatinAmerica.strokes('{')[0].shift);
        assert!(Layout::LatinAmerica.strokes('@')[0].altgr);
        assert!(Layout::Us.strokes(' ').is_empty());
    }

    #[test]
    fn codes_round_trip_and_next_visits_every_layout() {
        for layout in Layout::ALL {
            assert_eq!(Layout::from_code(layout.code()), Some(layout));
            assert_eq!(layout.next().next().next(), layout);
        }
        assert_eq!(Layout::from_code("dvorak"), None);
    }
}
