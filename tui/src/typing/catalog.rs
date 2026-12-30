//! Ejercicios de mecanografía y sus textos.
//!
//! Los de teclas y palabras se generan en cada sesión; los textos y el código
//! se eligen de una lista. Todo lo que aparece se puede escribir con las
//! tres distribuciones de [`Layout`].

use std::time::Duration;

use super::english;
use super::keyboard::Layout;
use super::store::WeakKey;

/// Grupo de ejercicios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Keys,
    /// Pruebas contrarreloj, en inglés.
    Timed,
    English,
    Words,
    Texts,
    Code,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Keys => "Teclas",
            Self::Timed => "Inglés contrarreloj",
            Self::English => "Inglés",
            Self::Words => "Palabras en español",
            Self::Texts => "Textos en español",
            Self::Code => "Código",
        }
    }
}

/// De dónde sale el texto de un ejercicio.
#[derive(Debug)]
enum Source {
    /// Combina las teclas nuevas con palabras que solo usan las aprendidas.
    Keys {
        focus: &'static str,
        learned: &'static str,
    },
    Capitals,
    Numbers,
    Tokens(&'static [&'static str]),
    /// Las teclas con más fallos del historial.
    Weak,
    Words(usize, &'static [&'static str]),
    /// Texto en inglés de sobra para los minutos que dura la prueba.
    Timed {
        minutes: u32,
        words: bool,
    },
    Samples(&'static [&'static str]),
}

/// Ejercicio de mecanografía.
#[derive(Debug)]
pub struct Drill {
    /// Estable: identifica sus sesiones en la base de datos.
    pub slug: &'static str,
    pub category: Category,
    pub title: &'static str,
    pub detail: &'static str,
    source: Source,
}

const fn drill(
    slug: &'static str,
    category: Category,
    title: &'static str,
    detail: &'static str,
    source: Source,
) -> Drill {
    Drill {
        slug,
        category,
        title,
        detail,
        source,
    }
}

/// Todos los ejercicios, agrupados por categoría y de fácil a difícil.
pub const DRILLS: &[Drill] = &[
    drill(
        "teclas-guia",
        Category::Keys,
        "Teclas guía",
        "Los índices descansan en F y J, que tienen un relieve. Los dedos corazón, en D y K.",
        Source::Keys {
            focus: "fjdk",
            learned: "fjdk",
        },
    ),
    drill(
        "fila-central",
        Category::Keys,
        "Fila central",
        "Un dedo por tecla. Después de cada pulsación, vuelve a la posición de reposo.",
        Source::Keys {
            focus: "asdfghjklñ",
            learned: "asdfghjklñ",
        },
    ),
    drill(
        "fila-superior",
        Category::Keys,
        "Fila superior",
        "Estira el dedo hacia arriba sin mover el resto de la mano.",
        Source::Keys {
            focus: "qwertyuiop",
            learned: "asdfghjklñqwertyuiop",
        },
    ),
    drill(
        "fila-inferior",
        Category::Keys,
        "Fila inferior",
        "Es la más incómoda: ve despacio y no mires el teclado.",
        Source::Keys {
            focus: "zxcvbnm",
            learned: "asdfghjklñqwertyuiopzxcvbnm",
        },
    ),
    drill(
        "tildes",
        Category::Keys,
        "Tildes y diéresis",
        "Primero la tilde y después la vocal, como dos pulsaciones seguidas.",
        Source::Keys {
            focus: "áéíóúü",
            learned: "asdfghjklñqwertyuiopzxcvbnmáéíóúü",
        },
    ),
    drill(
        "mayusculas",
        Category::Keys,
        "Mayúsculas",
        "Pulsa Mayús con la mano contraria a la de la letra.",
        Source::Capitals,
    ),
    drill(
        "numeros",
        Category::Keys,
        "Números",
        "La fila de los números, sin el teclado numérico.",
        Source::Numbers,
    ),
    drill(
        "simbolos",
        Category::Keys,
        "Símbolos de programación",
        "Paréntesis, llaves, comparaciones y operadores: lo que más frena al escribir código.",
        Source::Tokens(SYMBOLS),
    ),
    drill(
        "teclas-debiles",
        Category::Keys,
        "Tus teclas débiles",
        "Se prepara con las teclas en las que más fallas.",
        Source::Weak,
    ),
    drill(
        "en-1-min-palabras",
        Category::Timed,
        "1 minuto · palabras",
        "¿Cuántas palabras escribes en un minuto? El reloj empieza con la primera tecla.",
        Source::Timed {
            minutes: 1,
            words: true,
        },
    ),
    drill(
        "en-2-min-palabras",
        Category::Timed,
        "2 minutos · palabras",
        "120 segundos de palabras frecuentes. Mantén el mismo ritmo de principio a fin.",
        Source::Timed {
            minutes: 2,
            words: true,
        },
    ),
    drill(
        "en-3-min-palabras",
        Category::Timed,
        "3 minutos · palabras",
        "Tres minutos de palabras frecuentes: mide tu velocidad real, no un arranque rápido.",
        Source::Timed {
            minutes: 3,
            words: true,
        },
    ),
    drill(
        "en-1-min-texto",
        Category::Timed,
        "1 minuto · párrafos",
        "Un minuto de párrafos con mayúsculas y puntuación, como al escribir de verdad.",
        Source::Timed {
            minutes: 1,
            words: false,
        },
    ),
    drill(
        "en-2-min-texto",
        Category::Timed,
        "2 minutos · párrafos",
        "120 segundos de párrafos. Lee un poco por delante de lo que escribes.",
        Source::Timed {
            minutes: 2,
            words: false,
        },
    ),
    drill(
        "en-3-min-texto",
        Category::Timed,
        "3 minutos · párrafos",
        "Tres minutos de párrafos seguidos: la medida más parecida a escribir un texto.",
        Source::Timed {
            minutes: 3,
            words: false,
        },
    ),
    drill(
        "en-palabras-25",
        Category::English,
        "25 palabras",
        "Palabras frecuentes en inglés. Una sesión corta para calentar.",
        Source::Words(25, english::WORDS),
    ),
    drill(
        "en-palabras-60",
        Category::English,
        "60 palabras",
        "Palabras frecuentes en inglés, a un ritmo constante.",
        Source::Words(60, english::WORDS),
    ),
    drill(
        "en-palabras-120",
        Category::English,
        "120 palabras",
        "Palabras frecuentes en inglés. Una sesión larga, sin límite de tiempo.",
        Source::Words(120, english::WORDS),
    ),
    drill(
        "en-palabras-largas",
        Category::English,
        "Palabras largas",
        "Palabras difíciles de escribir, con letras dobles: accommodate, rhythm, questionnaire.",
        Source::Words(30, english::LONG_WORDS),
    ),
    drill(
        "en-programacion",
        Category::English,
        "Palabras de programación",
        "El vocabulario que aparece en el código y en la documentación.",
        Source::Words(40, english::TECH_WORDS),
    ),
    drill(
        "en-frases",
        Category::English,
        "Frases",
        "Frases cotidianas con contracciones, comillas y puntuación.",
        Source::Samples(english::SENTENCES),
    ),
    drill(
        "en-parrafos",
        Category::English,
        "Párrafos",
        "Historias y textos cortos en inglés, para ganar resistencia.",
        Source::Samples(english::PARAGRAPHS),
    ),
    drill(
        "palabras-25",
        Category::Words,
        "25 palabras",
        "Palabras frecuentes al azar. Una sesión corta para calentar.",
        Source::Words(25, WORDS),
    ),
    drill(
        "palabras-60",
        Category::Words,
        "60 palabras",
        "Mide mejor tu velocidad: mantén el ritmo en lugar de correr.",
        Source::Words(60, WORDS),
    ),
    drill(
        "frases",
        Category::Texts,
        "Frases",
        "Frases sueltas con mayúsculas, tildes y puntuación.",
        Source::Samples(SENTENCES),
    ),
    drill(
        "parrafos",
        Category::Texts,
        "Párrafos",
        "Textos más largos sobre programación, para ganar resistencia.",
        Source::Samples(PARAGRAPHS),
    ),
    drill(
        "codigo-python",
        Category::Code,
        "Python",
        "Fragmentos de Python. La sangría se escribe sola tras Intro.",
        Source::Samples(PYTHON),
    ),
    drill(
        "codigo-javascript",
        Category::Code,
        "JavaScript",
        "Fragmentos de JavaScript. La sangría se escribe sola tras Intro.",
        Source::Samples(JAVASCRIPT),
    ),
    drill(
        "codigo-csharp",
        Category::Code,
        "C#",
        "Fragmentos de C#. La sangría se escribe sola tras Intro.",
        Source::Samples(CSHARP),
    ),
    drill(
        "terminal",
        Category::Code,
        "Terminal",
        "Órdenes de Linux, Git y Docker, una por línea.",
        Source::Samples(TERMINAL),
    ),
];

/// Ejercicios que se pueden practicar con un teclado.
pub fn drills(layout: Layout) -> Vec<&'static Drill> {
    DRILLS
        .iter()
        .filter(|drill| drill.available(layout))
        .collect()
}

const GROUPS: usize = 24;
/// Caracteres por minuto que se preparan contrarreloj: nadie llega a 250 ppm.
const TIMED_CHARACTERS: usize = 250 * 5;

/// Generador xorshift: basta para variar los textos y es reproducible.
#[derive(Debug, Clone)]
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }

    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % limit.max(1) as u64) as usize
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    /// Elige evitando repetir el anterior.
    fn pick_other<T: Copy + PartialEq>(&mut self, items: &[T], previous: Option<T>) -> T {
        let chosen = self.pick(items);
        if Some(chosen) == previous && items.len() > 1 {
            let index = items.iter().position(|item| *item == chosen).unwrap_or(0);
            return items[(index + 1) % items.len()];
        }
        chosen
    }
}

impl Drill {
    fn index(&self) -> usize {
        DRILLS
            .iter()
            .position(|other| other.slug == self.slug)
            .unwrap_or(0)
    }

    /// Duración, si es una prueba contrarreloj.
    pub fn limit(&self) -> Option<Duration> {
        match self.source {
            Source::Timed { minutes, .. } => Some(Duration::from_secs(u64::from(minutes) * 60)),
            _ => None,
        }
    }

    pub fn needs_history(&self) -> bool {
        matches!(self.source, Source::Weak)
    }

    /// Las tildes no se practican en un teclado que no las tiene.
    fn available(&self, layout: Layout) -> bool {
        layout.spanish() || self.slug != "tildes"
    }

    /// Ejercicio de teclas que conviene hacer después de superar este.
    pub fn next(&self, layout: Layout) -> Option<&'static Drill> {
        if self.category != Category::Keys {
            return None;
        }
        DRILLS[self.index() + 1..]
            .iter()
            .find(|next| next.available(layout))
            .filter(|next| next.category == Category::Keys && !next.needs_history())
    }

    /// Principio de un texto cualquiera, para enseñarlo antes de empezar.
    pub fn sample(&self, layout: Layout, weak: &[WeakKey], length: usize) -> Option<String> {
        let text = self.compose(layout, weak, None, &mut Random::new(1))?;
        Some(text.chars().take(length).collect())
    }

    /// Texto nuevo, distinto de `previous` si hay donde elegir. Devuelve
    /// `None` si depende de un historial que aún no existe.
    pub fn compose(
        &self,
        layout: Layout,
        weak: &[WeakKey],
        previous: Option<&str>,
        random: &mut Random,
    ) -> Option<String> {
        let text = match &self.source {
            Source::Keys { focus, learned } => keys(layout, focus, learned, random),
            Source::Capitals => many(GROUPS, WORDS, random)
                .into_iter()
                .map(capitalize)
                .collect::<Vec<_>>()
                .join(" "),
            Source::Numbers => (0..GROUPS)
                .map(|_| {
                    (0..2 + random.below(3))
                        .map(|_| random.pick(&['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']))
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" "),
            Source::Tokens(tokens) => many(GROUPS, tokens, random).join(" "),
            Source::Weak if weak.is_empty() => return None,
            Source::Weak => weak_keys(weak, random),
            Source::Words(count, words) => many(*count, words, random).join(" "),
            Source::Timed { minutes, words } => {
                let pool = if *words {
                    english::WORDS
                } else {
                    english::PARAGRAPHS
                };
                fill(*minutes as usize * TIMED_CHARACTERS, pool, random)
            }
            Source::Samples(samples) => {
                let previous = previous
                    .and_then(|text| samples.iter().copied().find(|sample| *sample == text));
                random.pick_other(samples, previous).to_string()
            }
        };
        Some(text)
    }
}

/// Frases por sesión: el vocabulario de una lección no cabe en una.
pub const PHRASES: usize = 12;

/// Elige frases de una lección, una por línea y en otro orden cada vez.
pub fn phrases<'a>(phrases: impl Iterator<Item = &'a str>, random: &mut Random) -> String {
    let mut left: Vec<&str> = phrases.collect();
    let mut lines = Vec::with_capacity(PHRASES);
    while !left.is_empty() && lines.len() < PHRASES {
        lines.push(left.swap_remove(random.below(left.len())));
    }
    lines.join("\n")
}

fn many(count: usize, items: &[&'static str], random: &mut Random) -> Vec<&'static str> {
    let mut chosen: Vec<&'static str> = Vec::with_capacity(count);
    for _ in 0..count {
        let next = random.pick_other(items, chosen.last().copied());
        chosen.push(next);
    }
    chosen
}

/// Une elementos al azar hasta reunir `length` caracteres. No repite ninguno
/// mientras queden otros sin usar.
fn fill(length: usize, items: &[&'static str], random: &mut Random) -> String {
    let mut text = String::new();
    let mut left: Vec<&str> = Vec::new();
    while text.len() < length {
        if left.is_empty() {
            left = items.to_vec();
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(left.swap_remove(random.below(left.len())));
    }
    text
}

fn capitalize(word: &str) -> String {
    let mut characters = word.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}

fn keys(layout: Layout, focus: &str, learned: &str, random: &mut Random) -> String {
    // Donde un teclado español tiene la ñ, el inglés tiene el punto y coma.
    let (focus, learned) = if layout.spanish() {
        (focus.to_string(), learned.to_string())
    } else {
        (focus.replace('ñ', ";"), learned.replace('ñ', ";"))
    };
    let words: Vec<&str> = WORDS
        .iter()
        .copied()
        .filter(|word| {
            word.chars().all(|letter| learned.contains(letter))
                && word.chars().any(|letter| focus.contains(letter))
        })
        .collect();
    let letters: Vec<char> = focus.chars().collect();
    let mut last_word = None;
    (0..GROUPS)
        .map(|index| {
            // Primero la tecla aislada; después, dentro de palabras.
            if index % 2 == 1 && !words.is_empty() {
                let word = random.pick_other(&words, last_word);
                last_word = Some(word);
                return word.to_string();
            }
            let mut previous = None;
            (0..3 + random.below(2))
                .map(|_| {
                    let letter = random.pick_other(&letters, previous);
                    previous = Some(letter);
                    letter
                })
                .collect()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn weak_keys(weak: &[WeakKey], random: &mut Random) -> String {
    const REST: [char; 7] = ['a', 's', 'd', 'f', 'j', 'k', 'l'];
    (0..GROUPS)
        .map(|index| {
            let key = weak[index % weak.len()].key;
            let lower = key.to_lowercase().next().unwrap_or(key);
            let words: Vec<&str> = WORDS
                .iter()
                .copied()
                .filter(|word| {
                    if key.is_uppercase() {
                        word.starts_with(lower)
                    } else {
                        word.contains(key)
                    }
                })
                .collect();
            if words.is_empty() {
                // Un símbolo o una cifra: alterna con la posición de reposo.
                return format!("{key}{}{key}", random.pick(&REST));
            }
            let word = random.pick(&words);
            if key.is_uppercase() {
                capitalize(word)
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Palabras frecuentes. Las primeras solo usan las filas central y superior.
#[rustfmt::skip]
const WORDS: &[&str] = &[
    "sala", "falda", "hada", "alas", "gafas", "salsa", "gala", "saga", "haga", "salga", "asada",
    "salada", "halla", "hallada", "faja", "alga", "añada", "hadas", "que", "pero", "todo", "para",
    "hoy", "ayer", "papel", "puerta", "tarea", "teclado", "tarde", "fuerte", "grupo", "lista",
    "ruta", "regla", "error", "dedo", "letra", "largo", "fila", "salida", "red", "espera", "idea",
    "luego", "seguro", "queso", "quiero", "wifi", "kilo", "playa", "jugar", "tejado", "pequeña",
    "gato", "perro", "trapo", "querer", "esperar", "porque", "agua", "fuego", "tierra", "aire",
    "sueño", "dueño", "quedar", "seguir", "casa", "mesa", "libro", "tiempo", "trabajo", "mundo",
    "nombre", "número", "siempre", "también", "después", "vida", "mano", "noche", "camino",
    "ciudad", "pueblo", "bosque", "montaña", "lluvia", "viento", "verano", "invierno", "mañana",
    "semana", "minuto", "hombre", "mujer", "amigo", "familia", "comida", "cocina", "ventana",
    "escuela", "examen", "ejemplo", "problema", "función", "variable", "valor", "clase", "objeto",
    "método", "archivo", "carpeta", "memoria", "proceso", "servidor", "cliente", "mensaje",
    "código", "prueba", "versión", "módulo", "paquete", "búsqueda", "conexión", "pantalla",
    "botón", "lección", "práctica", "página", "índice", "línea", "símbolo", "última", "rápido",
    "fácil", "difícil", "máquina", "música", "película", "público", "médico", "teléfono", "árbol",
    "café", "jamás", "además", "aquí", "allí", "así", "según", "quizá", "sólido", "país", "raíz",
    "oír", "reír", "baúl", "búho", "único", "útil", "lingüística", "pingüino", "cigüeña",
    "vergüenza", "bilingüe", "zapato", "zorro", "taza", "cabeza", "corazón", "razón", "fuerza",
    "plaza", "lápiz", "buscar", "cambiar", "mover", "volver", "vivir", "escribir", "borrar",
    "crear", "leer", "abrir", "cerrar", "guardar", "ejecutar", "aprender", "comprender",
    "recordar", "olvidar", "mejorar", "terminar", "comenzar", "nuevo", "viejo", "grande", "mejor",
    "breve", "claro", "limpio", "simple", "común", "exacto", "próximo", "varios", "mientras",
    "cuando", "donde", "sobre", "entre", "hacia", "desde", "hasta", "contra", "bajo", "nunca",
    "nada", "nadie", "alguien", "mucho", "poco", "bastante", "demasiado",
];

/// Combinaciones habituales en el código.
const SYMBOLS: &[&str] = &[
    "()", "[]", "{}", "<>", r#""""#, "''", "==", "!=", "<=", ">=", "=>", "->", "+=", "-=", "*=",
    "&&", "||", "//", "/*", "*/", "();", "[0]", "{};", r#""a""#, "'b'", "x_y", "a-b", "a.b", "a:",
    "b;", "$x", "#1", "@c", "50%", "a|b", "a&b", "!a", "¿?", "¡!", "(a)", "i++", "n--", "::",
];

/// Frases con tildes, mayúsculas y puntuación.
const SENTENCES: &[&str] = &[
    "El pingüino Wenceslao hizo kilómetros bajo exhaustiva lluvia y frío, añoraba a su querido cachorro.",
    "Quien escribe sin mirar el teclado piensa en la idea, no en las teclas.",
    "¿Cuántas veces has buscado la misma tecla hoy? La próxima vez, confía en tus dedos.",
    "Primero la precisión; después, la velocidad. Al revés solo se aprenden errores.",
    "Mañana saldremos temprano: el autobús pasa a las 7:45 y no espera a nadie.",
    "¡Qué alegría! El programa compiló a la primera y todas las pruebas pasaron.",
    "La cigüeña volvió al campanario en febrero, como cada año, con el mismo ruido.",
    "Mi vecina toca el violín por la noche; por suerte, lo toca muy bien.",
    "No hay camino corto: diez minutos al día valen más que dos horas el domingo.",
    "El café estaba frío, el pan estaba duro y, aun así, fue un desayuno excelente.",
    "Si algo funciona y no sabes por qué, todavía no has terminado.",
    "Guardó el archivo, cerró la ventana y apagó la luz. Entonces recordó la contraseña.",
    r#"José preguntó: "¿Dónde está el índice?", y nadie supo contestar."#,
    "En la mochila llevaba un lápiz, dos mapas, tres manzanas y muchísima paciencia.",
];

/// Textos largos, en una sola línea: la pantalla los ajusta.
const PARAGRAPHS: &[&str] = &[
    "Un buen nombre ahorra un comentario. Cuando una variable se llama datos o temp, quien lee tiene que buscar qué guarda; cuando se llama precio_con_descuento, la respuesta ya está escrita. Cambiar un nombre cuesta unos segundos, y esos segundos se recuperan cada vez que alguien vuelve a leer el código.",
    "Depurar es investigar. Antes de cambiar nada, reproduce el fallo y anota qué esperabas y qué ocurrió. Después reduce el problema: quita partes hasta que quede el ejemplo más pequeño que todavía falla. Muchas veces el error aparece solo en ese momento, porque ya no tiene dónde esconderse.",
    "Una prueba automática describe lo que el programa debe hacer. Si más adelante un cambio rompe ese comportamiento, la prueba falla y te avisa antes que tus usuarios. No hace falta probarlo todo: empieza por las reglas importantes, los casos límite y cada error que ya hayas corregido una vez.",
    "Git guarda la historia de un proyecto como una serie de instantáneas. Cada commit debería contar un solo cambio, con un mensaje que explique para qué se hizo. Así, cuando algo deje de funcionar dentro de seis meses, podrás encontrar el momento exacto y entender la intención de quien lo escribió, que quizá seas tú.",
    "Para escribir más rápido hay que escribir más despacio. Suena raro, pero cada error obliga a parar, borrar y repetir, y además enseña a los dedos un movimiento equivocado. Busca un ritmo cómodo y constante, relaja los hombros, mira la pantalla y deja que la velocidad llegue sola con los días.",
];

/// Python: sangría de cuatro espacios.
const PYTHON: &[&str] = &[
    r#"def saludar(nombre):
    return f"Hola, {nombre}"

print(saludar("Ada"))"#,
    "conteo = {}
for palabra in texto.split():
    conteo[palabra] = conteo.get(palabra, 0) + 1",
    r#"try:
    edad = int(input("Edad: "))
except ValueError:
    print("Escribe un número")
else:
    print(edad >= 18)"#,
    "pares = [n ** 2 for n in range(10) if n % 2 == 0]
print(sum(pares), max(pares))",
    "class Cuenta:
    def __init__(self, saldo=0):
        self.saldo = saldo

    def ingresar(self, cantidad):
        self.saldo += cantidad",
    r#"with open("notas.txt", encoding="utf-8") as archivo:
    for linea in archivo:
        print(linea.strip())"#,
];

/// JavaScript: sangría de dos espacios.
const JAVASCRIPT: &[&str] = &[
    "const sumar = (a, b) => a + b;

console.log(sumar(2, 3));",
    "const pares = numeros
  .filter((n) => n % 2 === 0)
  .map((n) => n * 2);",
    r#"async function cargar(url) {
  const respuesta = await fetch(url);
  if (!respuesta.ok) {
    throw new Error("Falló la petición");
  }
  return respuesta.json();
}"#,
    "const { nombre, edad = 0, ...resto } = usuario;
const copia = { ...resto, nombre, activo: true };",
    "class Contador {
  #valor = 0;

  sumar() {
    this.#valor += 1;
    return this;
  }
}",
    r#"boton.addEventListener("click", (evento) => {
  evento.preventDefault();
  lista.classList.toggle("abierta");
});"#,
];

/// C#: sangría de cuatro espacios.
const CSHARP: &[&str] = &[
    "var pares = numeros
    .Where(n => n % 2 == 0)
    .OrderBy(n => n)
    .ToList();",
    r#"public record Producto(string Nombre, decimal Precio);

var libro = new Producto("Quijote", 19.90m);
Console.WriteLine(libro.Nombre);"#,
    r#"foreach (var linea in File.ReadLines("notas.txt"))
{
    if (string.IsNullOrWhiteSpace(linea)) continue;
    Console.WriteLine(linea.Trim());
}"#,
    "public class Cuenta
{
    public decimal Saldo { get; private set; }

    public void Ingresar(decimal cantidad) => Saldo += cantidad;
}",
    r#"try
{
    var edad = int.Parse(texto);
}
catch (FormatException)
{
    Console.WriteLine("No es un número");
}"#,
    "public async Task<string> LeerAsync(string url)
{
    using var cliente = new HttpClient();
    return await cliente.GetStringAsync(url);
}",
];

/// Órdenes habituales.
const TERMINAL: &[&str] = &[
    r#"git switch -c nueva-idea
git add src/main.rs
git commit -m "Corrige el saludo"
git push -u origin nueva-idea"#,
    r#"ls -la | grep ".md"
mkdir -p notas/2025
mv borrador.md notas/2025/
cat notas/2025/borrador.md | wc -l"#,
    r#"docker build -t mi-app:1.0 .
docker run --rm -p 8080:80 mi-app:1.0
docker ps -a --format "{{.Names}}""#,
    r#"find . -name "*.py" -type f
grep -rn "TODO" src/
chmod +x scripts/build.sh && ./scripts/build.sh"#,
    "python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
pytest -q",
    r#"git log --oneline -n 10
git diff --staged
git stash push -m "a medias"
git switch main && git pull"#,
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const LAYOUTS: [Layout; 3] = [Layout::Us, Layout::Spain, Layout::LatinAmerica];
    const WEAK: WeakKey = WeakKey {
        key: 'ñ',
        hits: 5,
        misses: 5,
    };

    #[test]
    fn slugs_are_unique_and_categories_stay_together() {
        let slugs: HashSet<_> = DRILLS.iter().map(|drill| drill.slug).collect();
        assert_eq!(slugs.len(), DRILLS.len());
        let mut categories: Vec<_> = DRILLS.iter().map(|drill| drill.category).collect();
        categories.dedup();
        assert_eq!(
            categories,
            [
                Category::Keys,
                Category::Timed,
                Category::English,
                Category::Words,
                Category::Texts,
                Category::Code
            ]
        );
    }

    #[test]
    fn every_text_can_be_typed_on_every_keyboard() {
        for layout in LAYOUTS {
            for drill in drills(layout) {
                for seed in 0..60 {
                    let text = drill
                        .compose(layout, &[WEAK], None, &mut Random::new(seed))
                        .unwrap();
                    assert_eq!(text, text.trim(), "{}", drill.slug);
                    assert!(text.chars().count() >= 30, "{}: {text}", drill.slug);
                    for character in text.chars().filter(|it| !" \n".contains(*it)) {
                        // `^`, `~` y el acento grave son teclas muertas.
                        assert!(
                            !layout.strokes(character).is_empty() && !"`^~".contains(character),
                            "{layout:?} {}: {character:?}",
                            drill.slug
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn key_drills_only_use_learned_keys_and_cover_the_new_ones() {
        for layout in LAYOUTS {
            for drill in drills(layout) {
                let Source::Keys { focus, learned } = &drill.source else {
                    continue;
                };
                let swap = |keys: &str| match layout {
                    Layout::Us => keys.replace('ñ', ";"),
                    _ => keys.to_string(),
                };
                let (focus, learned) = (swap(focus), swap(learned));
                let mut seen = HashSet::new();
                for seed in 0..20 {
                    let text = drill
                        .compose(layout, &[], None, &mut Random::new(seed))
                        .unwrap();
                    for letter in text.chars().filter(|letter| *letter != ' ') {
                        assert!(learned.contains(letter), "{}: {letter}", drill.slug);
                        seen.insert(letter);
                    }
                }
                assert!(focus.chars().all(|letter| seen.contains(&letter)));
            }
        }
    }

    #[test]
    fn weak_keys_need_history_and_appear_in_every_group() {
        let drill = DRILLS.iter().find(|drill| drill.needs_history()).unwrap();
        let mut random = Random::new(7);
        assert_eq!(drill.compose(Layout::Spain, &[], None, &mut random), None);
        for key in ['ñ', 'Q', '{', '7'] {
            let weak = [WeakKey { key, ..WEAK }];
            let text = drill
                .compose(Layout::Spain, &weak, None, &mut random)
                .unwrap();
            assert!(text.split(' ').all(|group| group.contains(key)), "{text}");
        }
    }

    #[test]
    fn timed_tests_have_text_to_spare_and_do_not_repeat_paragraphs() {
        let timed: Vec<_> = DRILLS.iter().filter(|it| it.limit().is_some()).collect();
        assert_eq!(timed.len(), 6);
        for drill in timed {
            let minutes = drill.limit().unwrap().as_secs() as usize / 60;
            let text = drill
                .compose(Layout::Us, &[], None, &mut Random::new(5))
                .unwrap();
            assert!(text.len() >= minutes * 1250, "{}", drill.slug);
            for paragraph in english::PARAGRAPHS {
                assert!(text.matches(paragraph).count() <= 1, "{}", drill.slug);
            }
        }
    }

    #[test]
    fn lesson_phrases_can_be_typed_on_every_keyboard() {
        use crate::route::LessonKey;
        use crate::technology::TechnologyId;
        for key in TechnologyId::all().flat_map(LessonKey::all) {
            let list = key.spec().phrases;
            let english = || list.iter().map(|(english, _)| *english);
            let chosen = phrases(english(), &mut Random::new(9));
            assert_eq!(chosen.lines().count(), list.len().min(PHRASES), "{key}");
            assert!(chosen.lines().all(|line| english().any(|it| it == line)));
            let text = english().collect::<Vec<_>>().join("\n");
            for layout in LAYOUTS {
                for character in text.chars().filter(|it| !" \n".contains(*it)) {
                    assert!(
                        !layout.strokes(character).is_empty(),
                        "{key}: {character:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn english_texts_are_plain_ascii_without_repeated_entries() {
        for list in [
            english::WORDS,
            english::LONG_WORDS,
            english::TECH_WORDS,
            english::SENTENCES,
            english::PARAGRAPHS,
        ] {
            assert!(list.iter().all(|text| text.is_ascii()));
            assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len());
        }
    }

    #[test]
    fn samples_do_not_repeat_twice_in_a_row() {
        let drill = DRILLS.iter().find(|drill| drill.slug == "frases").unwrap();
        let mut random = Random::new(3);
        let mut previous = drill
            .compose(Layout::Spain, &[], None, &mut random)
            .unwrap();
        for _ in 0..100 {
            let next = drill
                .compose(Layout::Spain, &[], Some(&previous), &mut random)
                .unwrap();
            assert_ne!(next, previous);
            previous = next;
        }
    }

    #[test]
    fn key_drills_lead_to_the_next_one() {
        assert_eq!(DRILLS[0].next(Layout::Us).unwrap().slug, "fila-central");
        let symbols = DRILLS
            .iter()
            .find(|drill| drill.slug == "simbolos")
            .unwrap();
        assert!(symbols.next(Layout::Us).is_none());
        // Sin tildes en el teclado, de la fila inferior se pasa a mayúsculas.
        let bottom = &DRILLS[3];
        assert_eq!(bottom.next(Layout::Us).unwrap().slug, "mayusculas");
        assert_eq!(bottom.next(Layout::Spain).unwrap().slug, "tildes");
        assert!(DRILLS.last().unwrap().next(Layout::Us).is_none());
    }
}
