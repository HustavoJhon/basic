//! Ejercicios de Rust.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.

use crate::code_lab::catalog::{CatalogSeed, ExerciseSeed, LanguageSeed, PathSeed, case, example};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "rust-practica";

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-saludo",
        title: "Saludo con nombre",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["println!", "macro"],
        description_md: "El programa ya lee un nombre. Imprime `Hola, NOMBRE`.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "`println!` escribe una línea; el nombre de la variable va entre llaves: `{nombre}`.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let nombre = entrada.trim();

    // TODO: imprime el saludo.
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let nombre = entrada.trim();

    println!("Hola, {nombre}");
}
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("compuesto", "Ana María\n", "Hola, Ana María\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-formato",
        title: "Precio con formato",
        difficulty: Difficulty::Medium,
        topic: "primeros pasos",
        level: 2,
        concepts: &["formato", "{:.2}", "{:>8}"],
        description_md: "Imprime el precio con dos decimales, alineado a la derecha en 8 caracteres y seguido de ` EUR`.",
        examples: &[example("3.5\n1200", "    3.50 EUR\n 1200.00 EUR")],
        constraints: &[],
        hints: &[
            "`{precio:.2}` muestra dos decimales.",
            "`{precio:>8.2}` alinea a la derecha en 8 caracteres.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let precio: f64 = linea.trim().parse().unwrap();
        // TODO: da formato al precio.
        println!("{precio} EUR");
    }
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let precio: f64 = linea.trim().parse().unwrap();
        println!("{precio:>8.2} EUR");
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "3.5\n1200\n",
                "    3.50 EUR\n 1200.00 EUR\n",
                true,
            ),
            case("redondeo", "2.456\n", "    2.46 EUR\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-fahrenheit",
        title: "De Celsius a Fahrenheit",
        difficulty: Difficulty::Easy,
        topic: "variables y tipos",
        level: 1,
        concepts: &["f64", "parse"],
        description_md: "Lee una temperatura en grados Celsius e imprímela en Fahrenheit con un decimal. La fórmula es `C × 9 / 5 + 32`.",
        examples: &[example("25", "77.0")],
        constraints: &[],
        hints: &[
            "Con `f64` todos los números de la operación llevan decimales: `9.0`.",
            "`{valor:.1}` muestra un decimal.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let celsius: f64 = entrada.trim().parse().unwrap();

    // TODO: calcula los grados Fahrenheit.
    let fahrenheit = celsius;
    println!("{fahrenheit:.1}");
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let celsius: f64 = entrada.trim().parse().unwrap();

    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{fahrenheit:.1}");
}
"#,
        test_cases: &[
            case("ejemplo", "25\n", "77.0\n", true),
            case("cero", "0\n", "32.0\n", false),
            case("negativo", "-40\n", "-40.0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-suma-segura",
        title: "Suma sin desbordar",
        difficulty: Difficulty::Medium,
        topic: "variables y tipos",
        level: 2,
        concepts: &["u8", "checked_add"],
        description_md: "Suma dos números `u8`. Si el resultado no cabe, imprime `no cabe`.",
        examples: &[example("100 50\n200 100", "150\nno cabe")],
        constraints: &[],
        hints: &[
            "`a + b` detendría el programa al pasarse de 255.",
            "`a.checked_add(b)` devuelve `Some(suma)` o `None`.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let (a, b) = linea.split_once(' ').unwrap();
        let a: u8 = a.parse().unwrap();
        let b: u8 = b.parse().unwrap();
        // TODO: suma sin desbordar.
        println!("{}", a.wrapping_add(b));
    }
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let (a, b) = linea.split_once(' ').unwrap();
        let a: u8 = a.parse().unwrap();
        let b: u8 = b.parse().unwrap();
        match a.checked_add(b) {
            Some(suma) => println!("{suma}"),
            None => println!("no cabe"),
        }
    }
}
"#,
        test_cases: &[
            case("ejemplo", "100 50\n200 100\n", "150\nno cabe\n", true),
            case("limite", "255 0\n255 1\n", "255\nno cabe\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-fizzbuzz",
        title: "FizzBuzz",
        difficulty: Difficulty::Easy,
        topic: "control de flujo",
        level: 1,
        concepts: &["for", "if", "rango"],
        description_md: "Imprime los números del 1 a `n`, uno por línea. Los múltiplos de 3 son `Fizz`; los de 5, `Buzz`; y los de ambos, `FizzBuzz`.",
        examples: &[example("5", "1\n2\nFizz\n4\nBuzz")],
        constraints: &[],
        hints: &[
            "`for i in 1..=n` incluye el último.",
            "Comprueba primero el múltiplo de 15.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let n: u32 = entrada.trim().parse().unwrap();

    // TODO: recorre del 1 a n.
    println!("{n}");
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let n: u32 = entrada.trim().parse().unwrap();

    for i in 1..=n {
        if i % 15 == 0 {
            println!("FizzBuzz");
        } else if i % 3 == 0 {
            println!("Fizz");
        } else if i % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{i}");
        }
    }
}
"#,
        test_cases: &[
            case("ejemplo", "5\n", "1\n2\nFizz\n4\nBuzz\n", true),
            case(
                "quince",
                "15\n",
                "1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-primos",
        title: "Números primos",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["fn", "bool", "return"],
        description_md: "Escribe `es_primo` e imprime los primos de la lista separados por espacios. El 0 y el 1 no lo son.",
        examples: &[example("1 2 9 11 15 17", "2 11 17")],
        constraints: &[],
        hints: &[
            "Basta con probar divisores mientras `d * d <= n`.",
            "`return false` sale de la función en cuanto encuentras un divisor.",
        ],
        starter_code: r#"fn es_primo(n: u32) -> bool {
    // TODO
    n > 0
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let primos: Vec<&str> = entrada
        .split_whitespace()
        .filter(|texto| es_primo(texto.parse().unwrap()))
        .collect();
    println!("{}", primos.join(" "));
}
"#,
        reference_solution: r#"fn es_primo(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let primos: Vec<&str> = entrada
        .split_whitespace()
        .filter(|texto| es_primo(texto.parse().unwrap()))
        .collect();
    println!("{}", primos.join(" "));
}
"#,
        test_cases: &[
            case("ejemplo", "1 2 9 11 15 17\n", "2 11 17\n", true),
            case("limites", "0 4 25 49 97 7919\n", "97 7919\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-valor-movido",
        title: "Un valor que se mueve",
        difficulty: Difficulty::Easy,
        topic: "ownership",
        level: 1,
        concepts: &["move", "clone", "&"],
        description_md: "`mayusculas` se queda con el texto, así que después no se puede usar. Haz que `main` imprima el texto en mayúsculas y luego el original.",
        examples: &[example("hola", "HOLA\nhola")],
        constraints: &[],
        hints: &[
            "Con `texto: String`, la función pasa a ser la dueña.",
            "Lo más limpio es que solo lo tome prestado: `texto: &str`.",
        ],
        starter_code: r#"fn mayusculas(texto: String) -> String {
    texto.to_uppercase()
}

fn main() {
    let texto = std::io::read_to_string(std::io::stdin()).unwrap();

    println!("{}", mayusculas(texto).trim());
    // TODO: quita las barras y arregla el error sin cambiar esta línea.
    // println!("{}", texto.trim());
}
"#,
        reference_solution: r#"fn mayusculas(texto: &str) -> String {
    texto.to_uppercase()
}

fn main() {
    let texto = std::io::read_to_string(std::io::stdin()).unwrap();

    println!("{}", mayusculas(&texto).trim());
    println!("{}", texto.trim());
}
"#,
        test_cases: &[
            case("ejemplo", "hola\n", "HOLA\nhola\n", true),
            case("tilde", "Año nuevo\n", "AÑO NUEVO\nAño nuevo\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-orden-de-cierre",
        title: "Cerrar antes de tiempo",
        difficulty: Difficulty::Medium,
        topic: "ownership",
        level: 2,
        concepts: &["Drop", "drop"],
        description_md: "Cada recurso escribe `cierra NOMBRE` al liberarse. Haz que `primero` se cierre antes de imprimir `trabajando`; `segundo` se cerrará solo al final.",
        examples: &[example(
            "archivo red",
            "abierto archivo\ncierra archivo\ntrabajando\ncierra red",
        )],
        constraints: &[],
        hints: &[
            "Un valor se libera cuando su dueño sale del bloque.",
            "`drop(valor)` se lo queda y lo libera en ese momento.",
        ],
        starter_code: r#"struct Recurso(String);

impl Drop for Recurso {
    fn drop(&mut self) {
        println!("cierra {}", self.0);
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (a, b) = entrada.trim().split_once(' ').unwrap();
    let primero = Recurso(a.to_string());
    let _segundo = Recurso(b.to_string());

    // TODO: libera `primero` aquí.
    println!("abierto {}", primero.0);
    println!("trabajando");
}
"#,
        reference_solution: r#"struct Recurso(String);

impl Drop for Recurso {
    fn drop(&mut self) {
        println!("cierra {}", self.0);
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (a, b) = entrada.trim().split_once(' ').unwrap();
    let primero = Recurso(a.to_string());
    let _segundo = Recurso(b.to_string());

    println!("abierto {}", primero.0);
    drop(primero);
    println!("trabajando");
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "archivo red\n",
                "abierto archivo\ncierra archivo\ntrabajando\ncierra red\n",
                true,
            ),
            case(
                "otro",
                "a b\n",
                "abierto a\ncierra a\ntrabajando\ncierra b\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-duplicar",
        title: "Modificar lo prestado",
        difficulty: Difficulty::Easy,
        topic: "préstamos",
        level: 1,
        concepts: &["&mut", "*"],
        description_md: "Completa `duplicar`, que multiplica por dos cada número de la lista sin crear otra.",
        examples: &[example("1 2 3", "[2, 4, 6]")],
        constraints: &[],
        hints: &[
            "`for numero in numeros.iter_mut()` da una referencia mutable a cada uno.",
            "`*numero *= 2` cambia el valor al que apunta.",
        ],
        starter_code: r#"fn duplicar(numeros: &mut [i32]) {
    // TODO: cambia cada número.
    let _ = numeros;
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    duplicar(&mut numeros);
    println!("{numeros:?}");
}
"#,
        reference_solution: r#"fn duplicar(numeros: &mut [i32]) {
    for numero in numeros.iter_mut() {
        *numero *= 2;
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    duplicar(&mut numeros);
    println!("{numeros:?}");
}
"#,
        test_cases: &[
            case("ejemplo", "1 2 3\n", "[2, 4, 6]\n", true),
            case("negativo", "-5 0\n", "[-10, 0]\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-palabra-larga",
        title: "La palabra más larga",
        difficulty: Difficulty::Medium,
        topic: "slices",
        level: 2,
        concepts: &["&str", "préstamo"],
        description_md: "Devuelve la palabra más larga de una frase como una parte del texto original, sin copiarla. En caso de empate, la primera.",
        examples: &[example("el sol brilla hoy", "brilla")],
        constraints: &[],
        hints: &[
            "`split_whitespace()` da partes prestadas del texto.",
            "`max_by_key` se queda con la última en caso de empate: compara a mano con `>`.",
            "Cuenta letras con `chars().count()`; `len()` cuenta bytes.",
        ],
        starter_code: r#"fn mas_larga(frase: &str) -> &str {
    // TODO: recorre las palabras.
    frase
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", mas_larga(&entrada));
}
"#,
        reference_solution: r#"fn mas_larga(frase: &str) -> &str {
    let mut mejor = "";
    for palabra in frase.split_whitespace() {
        if palabra.chars().count() > mejor.chars().count() {
            mejor = palabra;
        }
    }
    mejor
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", mas_larga(&entrada));
}
"#,
        test_cases: &[
            case("ejemplo", "el sol brilla hoy\n", "brilla\n", true),
            case("empate", "luna mesa pan\n", "luna\n", false),
            case("tildes", "ñañañ abcdef\n", "abcdef\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-rectangulo",
        title: "Métodos de un rectángulo",
        difficulty: Difficulty::Easy,
        topic: "structs",
        level: 1,
        concepts: &["struct", "impl", "&self"],
        description_md: "Completa los métodos `area` y `es_cuadrado`. El programa imprime los dos resultados.",
        examples: &[example("3 4", "12 false")],
        constraints: &[],
        hints: &[
            "Dentro del método, los campos son `self.ancho` y `self.alto`.",
            "La última expresión, sin `;`, es lo que se devuelve.",
        ],
        starter_code: r#"struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    fn area(&self) -> u32 {
        // TODO
        0
    }

    fn es_cuadrado(&self) -> bool {
        // TODO
        self.ancho > self.alto
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (ancho, alto) = entrada.trim().split_once(' ').unwrap();
    let figura = Rectangulo {
        ancho: ancho.parse().unwrap(),
        alto: alto.parse().unwrap(),
    };
    println!("{} {}", figura.area(), figura.es_cuadrado());
}
"#,
        reference_solution: r#"struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }

    fn es_cuadrado(&self) -> bool {
        self.ancho == self.alto
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (ancho, alto) = entrada.trim().split_once(' ').unwrap();
    let figura = Rectangulo {
        ancho: ancho.parse().unwrap(),
        alto: alto.parse().unwrap(),
    };
    println!("{} {}", figura.area(), figura.es_cuadrado());
}
"#,
        test_cases: &[
            case("ejemplo", "3 4\n", "12 false\n", true),
            case("cuadrado", "5 5\n", "25 true\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-cuenta",
        title: "Una cuenta que no baja de cero",
        difficulty: Difficulty::Medium,
        topic: "structs",
        level: 2,
        concepts: &["&mut self", "encapsulación"],
        description_md: "Completa `ingresar` y `retirar`. `retirar` devuelve `false` y no cambia nada si no hay saldo suficiente; entonces se imprime `sin saldo`.",
        examples: &[example("+50\n-20\n-100", "sin saldo\n30")],
        constraints: &[],
        hints: &[
            "Para cambiar un campo, el método recibe `&mut self`.",
            "Comprueba el saldo antes de restar: en `u32` no hay negativos.",
        ],
        starter_code: r#"struct Cuenta {
    saldo: u32,
}

impl Cuenta {
    fn ingresar(&mut self, cantidad: u32) {
        // TODO
        let _ = cantidad;
    }

    fn retirar(&mut self, cantidad: u32) -> bool {
        // TODO
        let _ = cantidad;
        false
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut cuenta = Cuenta { saldo: 0 };
    for linea in entrada.lines() {
        let (signo, cantidad) = linea.split_at(1);
        let cantidad = cantidad.parse().unwrap();
        if signo == "+" {
            cuenta.ingresar(cantidad);
        } else if !cuenta.retirar(cantidad) {
            println!("sin saldo");
        }
    }
    println!("{}", cuenta.saldo);
}
"#,
        reference_solution: r#"struct Cuenta {
    saldo: u32,
}

impl Cuenta {
    fn ingresar(&mut self, cantidad: u32) {
        self.saldo += cantidad;
    }

    fn retirar(&mut self, cantidad: u32) -> bool {
        if cantidad > self.saldo {
            return false;
        }
        self.saldo -= cantidad;
        true
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut cuenta = Cuenta { saldo: 0 };
    for linea in entrada.lines() {
        let (signo, cantidad) = linea.split_at(1);
        let cantidad = cantidad.parse().unwrap();
        if signo == "+" {
            cuenta.ingresar(cantidad);
        } else if !cuenta.retirar(cantidad) {
            println!("sin saldo");
        }
    }
    println!("{}", cuenta.saldo);
}
"#,
        test_cases: &[
            case("ejemplo", "+50\n-20\n-100\n", "sin saldo\n30\n", true),
            case("justo", "+10\n-10\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-semaforo",
        title: "Semáforo",
        difficulty: Difficulty::Easy,
        topic: "enums",
        level: 1,
        concepts: &["enum", "match"],
        description_md: "Completa `siguiente`: de verde pasa a ámbar, de ámbar a rojo y de rojo a verde. El programa avanza tantas veces como indique la entrada, empezando en rojo.",
        examples: &[example("1", "Verde")],
        constraints: &[],
        hints: &[
            "`match self` necesita un caso por cada opción.",
            "Dentro de `impl`, `Self::Verde` equivale a `Semaforo::Verde`.",
        ],
        starter_code: r#"#[derive(Debug, Clone, Copy)]
enum Semaforo {
    Verde,
    Ambar,
    Rojo,
}

impl Semaforo {
    fn siguiente(self) -> Self {
        // TODO: usa match.
        self
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let veces: u32 = entrada.trim().parse().unwrap();
    let mut luz = Semaforo::Rojo;
    for _ in 0..veces {
        luz = luz.siguiente();
    }
    println!("{luz:?}");
}
"#,
        reference_solution: r#"#[derive(Debug, Clone, Copy)]
enum Semaforo {
    Verde,
    Ambar,
    Rojo,
}

impl Semaforo {
    fn siguiente(self) -> Self {
        match self {
            Self::Verde => Self::Ambar,
            Self::Ambar => Self::Rojo,
            Self::Rojo => Self::Verde,
        }
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let veces: u32 = entrada.trim().parse().unwrap();
    let mut luz = Semaforo::Rojo;
    for _ in 0..veces {
        luz = luz.siguiente();
    }
    println!("{luz:?}");
}
"#,
        test_cases: &[
            case("ejemplo", "1\n", "Verde\n", true),
            case("dos", "2\n", "Ambar\n", false),
            case("vuelta", "6\n", "Rojo\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-dominio",
        title: "El dominio de un correo",
        difficulty: Difficulty::Easy,
        topic: "Option",
        level: 1,
        concepts: &["Option", "split_once"],
        description_md: "Devuelve la parte que va detrás de la `@`, o `None` si no hay arroba o no queda nada detrás. El programa imprime el dominio o `sin dominio`.",
        examples: &[example("ada@ejemplo.com\nada", "ejemplo.com\nsin dominio")],
        constraints: &[],
        hints: &[
            "`split_once('@')` devuelve `Option<(&str, &str)>`.",
            "`filter` convierte en `None` un `Some` que no cumple una condición.",
        ],
        starter_code: r#"fn dominio(correo: &str) -> Option<&str> {
    // TODO
    Some(correo)
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for correo in entrada.lines() {
        println!("{}", dominio(correo).unwrap_or("sin dominio"));
    }
}
"#,
        reference_solution: r#"fn dominio(correo: &str) -> Option<&str> {
    let (_, dominio) = correo.split_once('@')?;
    Some(dominio).filter(|dominio| !dominio.is_empty())
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for correo in entrada.lines() {
        println!("{}", dominio(correo).unwrap_or("sin dominio"));
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "ada@ejemplo.com\nada\n",
                "ejemplo.com\nsin dominio\n",
                true,
            ),
            case("vacio", "ada@\n", "sin dominio\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-ordenes",
        title: "Calculadora de órdenes",
        difficulty: Difficulty::Hard,
        topic: "pattern matching",
        level: 3,
        concepts: &["enum con datos", "match"],
        description_md: "Interpreta cada línea como una `Orden` y aplícala a un total que empieza en 0. `suma N` y `resta N` cambian el total, `cero` lo reinicia y cualquier otra cosa se ignora. Imprime el total final.",
        examples: &[example("suma 10\nresta 3\nhola", "7")],
        constraints: &[],
        hints: &[
            "Un enum puede llevar datos: `Sumar(i64)`.",
            r#"Separa la línea en partes y compáralas: `match partes[..] { ["suma", n] => … }`."#,
            "`n.parse().ok()?` devuelve `None` si no es un número.",
        ],
        starter_code: r#"enum Orden {
    Sumar(i64),
    Restar(i64),
    Cero,
}

fn leer(linea: &str) -> Option<Orden> {
    let partes: Vec<&str> = linea.split_whitespace().collect();
    match partes[..] {
        ["suma", n] => Some(Orden::Sumar(n.parse().ok()?)),
        // TODO: reconoce las demás órdenes.
        _ => None,
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut total = 0;
    for orden in entrada.lines().filter_map(leer) {
        // TODO: aplica cada orden.
        match orden {
            _ => total += 1,
        }
    }
    println!("{total}");
}
"#,
        reference_solution: r#"enum Orden {
    Sumar(i64),
    Restar(i64),
    Cero,
}

fn leer(linea: &str) -> Option<Orden> {
    let partes: Vec<&str> = linea.split_whitespace().collect();
    match partes[..] {
        ["suma", n] => Some(Orden::Sumar(n.parse().ok()?)),
        ["resta", n] => Some(Orden::Restar(n.parse().ok()?)),
        ["cero"] => Some(Orden::Cero),
        _ => None,
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut total = 0;
    for orden in entrada.lines().filter_map(leer) {
        match orden {
            Orden::Sumar(n) => total += n,
            Orden::Restar(n) => total -= n,
            Orden::Cero => total = 0,
        }
    }
    println!("{total}");
}
"#,
        test_cases: &[
            case("ejemplo", "suma 10\nresta 3\nhola\n", "7\n", true),
            case(
                "reinicia",
                "suma 5\ncero\nsuma 2\nsuma x\nresta\n",
                "2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-sumar-textos",
        title: "Sumar con el operador ?",
        difficulty: Difficulty::Easy,
        topic: "errores",
        level: 1,
        concepts: &["Result", "?"],
        description_md: "Completa `sumar`: convierte los dos textos y devuelve la suma, o el error si alguno no es un número. El programa imprime la suma o `no es un número`.",
        examples: &[example("2 3\n2 x", "5\nno es un número")],
        constraints: &[],
        hints: &[
            "`a.parse::<i32>()?` saca el número o sale de la función con el error.",
            "El resultado correcto va dentro de `Ok(…)`.",
        ],
        starter_code: r#"use std::num::ParseIntError;

fn sumar(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // TODO: convierte los dos textos con `?`.
    let _ = b;
    a.parse()
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let (a, b) = linea.split_once(' ').unwrap();
        match sumar(a, b) {
            Ok(suma) => println!("{suma}"),
            Err(_) => println!("no es un número"),
        }
    }
}
"#,
        reference_solution: r#"use std::num::ParseIntError;

fn sumar(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        let (a, b) = linea.split_once(' ').unwrap();
        match sumar(a, b) {
            Ok(suma) => println!("{suma}"),
            Err(_) => println!("no es un número"),
        }
    }
}
"#,
        test_cases: &[
            case("ejemplo", "2 3\n2 x\n", "5\nno es un número\n", true),
            case("negativos", "-4 1\nx 1\n", "-3\nno es un número\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-error-propio",
        title: "Un error propio",
        difficulty: Difficulty::Medium,
        topic: "errores",
        level: 2,
        concepts: &["enum de error", "From", "Display"],
        description_md: "`leer_edad` puede fallar porque el texto no es un número o porque está fuera de 0 a 130. Implementa `From` y `Display` para que `?` funcione y los mensajes sean `no es un número` y `N está fuera de rango`.",
        examples: &[example(
            "36 abc 200",
            "36\nno es un número\n200 está fuera de rango",
        )],
        constraints: &[],
        hints: &[
            "`From<ParseIntError>` permite que `?` convierta el error.",
            r#"En `Display`, usa `match self` y `write!(f, "…")`."#,
        ],
        starter_code: r#"use std::fmt;
use std::num::ParseIntError;

enum ErrorEdad {
    NoEsNumero,
    FueraDeRango(i32),
}

impl From<ParseIntError> for ErrorEdad {
    fn from(_: ParseIntError) -> Self {
        Self::NoEsNumero
    }
}

impl fmt::Display for ErrorEdad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: un mensaje para cada caso.
        write!(f, "error")
    }
}

fn leer_edad(texto: &str) -> Result<i32, ErrorEdad> {
    let edad: i32 = texto.parse()?;
    // TODO: comprueba el rango.
    Ok(edad)
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for texto in entrada.split_whitespace() {
        match leer_edad(texto) {
            Ok(edad) => println!("{edad}"),
            Err(error) => println!("{error}"),
        }
    }
}
"#,
        reference_solution: r#"use std::fmt;
use std::num::ParseIntError;

enum ErrorEdad {
    NoEsNumero,
    FueraDeRango(i32),
}

impl From<ParseIntError> for ErrorEdad {
    fn from(_: ParseIntError) -> Self {
        Self::NoEsNumero
    }
}

impl fmt::Display for ErrorEdad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEsNumero => write!(f, "no es un número"),
            Self::FueraDeRango(edad) => write!(f, "{edad} está fuera de rango"),
        }
    }
}

fn leer_edad(texto: &str) -> Result<i32, ErrorEdad> {
    let edad: i32 = texto.parse()?;
    if !(0..=130).contains(&edad) {
        return Err(ErrorEdad::FueraDeRango(edad));
    }
    Ok(edad)
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for texto in entrada.split_whitespace() {
        match leer_edad(texto) {
            Ok(edad) => println!("{edad}"),
            Err(error) => println!("{error}"),
        }
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "36 abc 200\n",
                "36\nno es un número\n200 está fuera de rango\n",
                true,
            ),
            case(
                "limites",
                "0 130 -1 131\n",
                "0\n130\n-1 está fuera de rango\n131 está fuera de rango\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-pares-al-cuadrado",
        title: "Pares al cuadrado",
        difficulty: Difficulty::Easy,
        topic: "iteradores",
        level: 1,
        concepts: &["filter", "map", "collect"],
        description_md: "Con los números de la entrada, crea un `Vec` con los cuadrados de los pares.",
        examples: &[example("1 2 3 4", "[4, 16]")],
        constraints: &[],
        hints: &[
            "`iter().filter(…).map(…).collect()` encadena los pasos.",
            "En `filter` recibes una referencia doble: `|n| *n % 2 == 0`.",
        ],
        starter_code: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();

    // TODO: filtra y transforma.
    let cuadrados = numeros;
    println!("{cuadrados:?}");
}
"#,
        reference_solution: r#"fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();

    let cuadrados: Vec<i32> = numeros
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{cuadrados:?}");
}
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "[4, 16]\n", true),
            case("ninguno", "1 3\n", "[]\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-contar-palabras",
        title: "Contar palabras",
        difficulty: Difficulty::Medium,
        topic: "HashMap",
        level: 2,
        concepts: &["HashMap", "entry", "sort"],
        description_md: "Cuenta cada palabra e imprime `PALABRA N`, de más a menos frecuente. En caso de empate, por orden alfabético.",
        examples: &[example("pan sal pan ajo", "pan 2\najo 1\nsal 1")],
        constraints: &[],
        hints: &[
            "`*veces.entry(palabra).or_insert(0) += 1` crea el contador si falta.",
            "Un `HashMap` no tiene orden: pásalo a un `Vec` y ordénalo.",
            "`b.1.cmp(&a.1).then(a.0.cmp(b.0))` ordena por dos criterios.",
        ],
        starter_code: r#"use std::collections::HashMap;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut veces: HashMap<&str, u32> = HashMap::new();
    for palabra in entrada.split_whitespace() {
        // TODO: cuenta la palabra.
        veces.insert(palabra, 0);
    }

    let mut lista: Vec<(&str, u32)> = veces.into_iter().collect();
    // TODO: ordena por veces y después por palabra.
    lista.sort();
    for (palabra, n) in lista {
        println!("{palabra} {n}");
    }
}
"#,
        reference_solution: r#"use std::collections::HashMap;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut veces: HashMap<&str, u32> = HashMap::new();
    for palabra in entrada.split_whitespace() {
        *veces.entry(palabra).or_insert(0) += 1;
    }

    let mut lista: Vec<(&str, u32)> = veces.into_iter().collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (palabra, n) in lista {
        println!("{palabra} {n}");
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "pan sal pan ajo\n",
                "pan 2\najo 1\nsal 1\n",
                true,
            ),
            case("empate", "b a b a c\n", "a 2\nb 2\nc 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-display",
        title: "Mostrar un tipo propio",
        difficulty: Difficulty::Easy,
        topic: "traits",
        level: 1,
        concepts: &["Display", "impl"],
        description_md: "Implementa `Display` para `Punto`, con el formato `(X, Y)`.",
        examples: &[example("3 -4", "(3, -4)")],
        constraints: &[],
        hints: &[
            r#"Dentro de `fmt`: `write!(f, "({}, {})", self.x, self.y)`."#,
            r#"Al tener `Display`, `println!("{punto}")` funciona."#,
        ],
        starter_code: r#"use std::fmt;

struct Punto {
    x: i32,
    y: i32,
}

impl fmt::Display for Punto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO
        write!(f, "{} {}", self.x, self.y)
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (x, y) = entrada.trim().split_once(' ').unwrap();
    let punto = Punto {
        x: x.parse().unwrap(),
        y: y.parse().unwrap(),
    };
    println!("{punto}");
}
"#,
        reference_solution: r#"use std::fmt;

struct Punto {
    x: i32,
    y: i32,
}

impl fmt::Display for Punto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (x, y) = entrada.trim().split_once(' ').unwrap();
    let punto = Punto {
        x: x.parse().unwrap(),
        y: y.parse().unwrap(),
    };
    println!("{punto}");
}
"#,
        test_cases: &[
            case("ejemplo", "3 -4\n", "(3, -4)\n", true),
            case("cero", "0 0\n", "(0, 0)\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-figuras",
        title: "Figuras distintas en una lista",
        difficulty: Difficulty::Medium,
        topic: "traits",
        level: 2,
        concepts: &["trait", "Box<dyn Trait>"],
        description_md: "Implementa `Figura` para `Cuadrado` y `Rectangulo`. Una línea con un número es un cuadrado y con dos, un rectángulo. Imprime el área total.",
        examples: &[example("2\n3 4", "16")],
        constraints: &[],
        hints: &[
            "`impl Figura for Cuadrado` escribe su propio `area`.",
            "`Vec<Box<dyn Figura>>` guarda tipos distintos que comparten el trait.",
        ],
        starter_code: r#"trait Figura {
    fn area(&self) -> u32;
}

struct Cuadrado(u32);
struct Rectangulo(u32, u32);

impl Figura for Cuadrado {
    fn area(&self) -> u32 {
        // TODO
        self.0
    }
}

// TODO: implementa Figura para Rectangulo.

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut figuras: Vec<Box<dyn Figura>> = Vec::new();
    for linea in entrada.lines() {
        let lados: Vec<u32> = linea.split(' ').map(|n| n.parse().unwrap()).collect();
        match lados[..] {
            [lado] => figuras.push(Box::new(Cuadrado(lado))),
            // TODO: añade el rectángulo.
            _ => {}
        }
    }
    let total: u32 = figuras.iter().map(|figura| figura.area()).sum();
    println!("{total}");
}
"#,
        reference_solution: r#"trait Figura {
    fn area(&self) -> u32;
}

struct Cuadrado(u32);
struct Rectangulo(u32, u32);

impl Figura for Cuadrado {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

impl Figura for Rectangulo {
    fn area(&self) -> u32 {
        self.0 * self.1
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut figuras: Vec<Box<dyn Figura>> = Vec::new();
    for linea in entrada.lines() {
        let lados: Vec<u32> = linea.split(' ').map(|n| n.parse().unwrap()).collect();
        match lados[..] {
            [lado] => figuras.push(Box::new(Cuadrado(lado))),
            [ancho, alto] => figuras.push(Box::new(Rectangulo(ancho, alto))),
            _ => {}
        }
    }
    let total: u32 = figuras.iter().map(|figura| figura.area()).sum();
    println!("{total}");
}
"#,
        test_cases: &[
            case("ejemplo", "2\n3 4\n", "16\n", true),
            case("cuadrados", "1\n5\n", "26\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-mayor-generico",
        title: "El mayor de cualquier tipo",
        difficulty: Difficulty::Hard,
        topic: "genéricos",
        level: 3,
        concepts: &["<T>", "PartialOrd", "Option"],
        description_md: "Escribe `mayor`, que devuelve una referencia al mayor elemento de una lista de cualquier tipo que se pueda comparar, o `None` si está vacía. Se usa con números y con textos.",
        examples: &[example(
            "3 9.5 4\npera uva kiwi",
            "Some(9.5)\nSome(\"uva\")",
        )],
        constraints: &[],
        hints: &[
            "El límite va detrás de los dos puntos: `<T: PartialOrd>`.",
            "`lista.first()?` sale con `None` si no hay elementos.",
            "Al devolver `Option<&T>` no hace falta copiar nada.",
        ],
        starter_code: r#"// TODO: hazla genérica y busca el mayor.
fn mayor<T>(lista: &[T]) -> Option<&T> {
    lista.first()
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut lineas = entrada.lines();
    let numeros: Vec<f64> = lineas
        .next()
        .unwrap_or("")
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    let palabras: Vec<&str> = lineas.next().unwrap_or("").split_whitespace().collect();
    println!("{:?}", mayor(&numeros));
    println!("{:?}", mayor(&palabras));
}
"#,
        reference_solution: r#"fn mayor<T: PartialOrd>(lista: &[T]) -> Option<&T> {
    let mut mayor = lista.first()?;
    for elemento in lista {
        if elemento > mayor {
            mayor = elemento;
        }
    }
    Some(mayor)
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut lineas = entrada.lines();
    let numeros: Vec<f64> = lineas
        .next()
        .unwrap_or("")
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    let palabras: Vec<&str> = lineas.next().unwrap_or("").split_whitespace().collect();
    println!("{:?}", mayor(&numeros));
    println!("{:?}", mayor(&palabras));
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "3 9.5 4\npera uva kiwi\n",
                "Some(9.5)\nSome(\"uva\")\n",
                true,
            ),
            case("vacias", "\n\n", "None\nNone\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-mas-largo",
        title: "El texto más largo",
        difficulty: Difficulty::Easy,
        topic: "lifetimes",
        level: 1,
        concepts: &["'a", "referencias"],
        description_md: "Añade los lifetimes que faltan para que `mas_largo` pueda devolver uno de los dos textos prestados. En caso de empate, el primero.",
        examples: &[example("pan manzana", "manzana")],
        constraints: &[],
        hints: &[
            "El resultado puede venir de `a` o de `b`: los tres llevan el mismo `'a`.",
            "Se declara junto al nombre: `fn mas_largo<'a>(…)`.",
        ],
        starter_code: r#"// TODO: devuelve `&str` en lugar de copiar, con los lifetimes necesarios.
fn mas_largo(a: &str, _b: &str) -> String {
    a.to_string()
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (a, b) = entrada.trim().split_once(' ').unwrap();
    println!("{}", mas_largo(a, b));
}
"#,
        reference_solution: r#"fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.chars().count() > a.chars().count() {
        b
    } else {
        a
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (a, b) = entrada.trim().split_once(' ').unwrap();
    println!("{}", mas_largo(a, b));
}
"#,
        test_cases: &[
            case("ejemplo", "pan manzana\n", "manzana\n", true),
            case("primero", "cereza kiwi\n", "cereza\n", false),
            case("empate", "sol mar\n", "sol\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-analizador",
        title: "Un struct que toma prestado",
        difficulty: Difficulty::Medium,
        topic: "lifetimes",
        level: 2,
        concepts: &["struct<'a>", "impl<'a>"],
        description_md: "`Analizador` guarda una referencia al texto. Completa `mas_corta`, que devuelve la palabra más corta prestada del texto original; en caso de empate, la primera.",
        examples: &[example("uno dos y tres", "y")],
        constraints: &[],
        hints: &[
            "`impl<'a> Analizador<'a>` declara el lifetime antes de usarlo.",
            "`min_by_key` devuelve la primera si hay empate.",
        ],
        starter_code: r#"struct Analizador<'a> {
    texto: &'a str,
}

impl<'a> Analizador<'a> {
    fn mas_corta(&self) -> Option<&'a str> {
        // TODO
        self.texto.split_whitespace().next()
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        // El analizador desaparece; la palabra sigue siendo válida.
        let corta = Analizador { texto: linea }.mas_corta();
        println!("{}", corta.unwrap_or("nada"));
    }
}
"#,
        reference_solution: r#"struct Analizador<'a> {
    texto: &'a str,
}

impl<'a> Analizador<'a> {
    fn mas_corta(&self) -> Option<&'a str> {
        self.texto
            .split_whitespace()
            .min_by_key(|palabra| palabra.chars().count())
    }
}

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    for linea in entrada.lines() {
        // El analizador desaparece; la palabra sigue siendo válida.
        let corta = Analizador { texto: linea }.mas_corta();
        println!("{}", corta.unwrap_or("nada"));
    }
}
"#,
        test_cases: &[
            case("ejemplo", "uno dos y tres\n", "y\n", true),
            case(
                "varias",
                "casa sol mar\n\nñu oso\n",
                "sol\nnada\nñu\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-dos-hilos",
        title: "Repartir una suma",
        difficulty: Difficulty::Easy,
        topic: "concurrencia",
        level: 1,
        concepts: &["thread::scope", "join"],
        description_md: "Suma cada mitad de la lista en su propio hilo. Imprime la suma de la primera mitad, la de la segunda y el total.",
        examples: &[example("1 2 3 4", "3 7 10")],
        constraints: &[],
        hints: &[
            "Dentro de `thread::scope`, los hilos pueden usar datos prestados.",
            "`hilo.join().unwrap()` espera y devuelve su resultado.",
        ],
        starter_code: r#"use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    let (izquierda, derecha) = numeros.split_at(numeros.len() / 2);

    let (a, b) = thread::scope(|ambito| {
        let primero = ambito.spawn(|| izquierda.iter().sum::<i32>());
        // TODO: suma la otra mitad en un segundo hilo.
        let _ = derecha;
        (primero.join().unwrap(), 0)
    });
    println!("{a} {b} {}", a + b);
}
"#,
        reference_solution: r#"use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let numeros: Vec<i32> = entrada
        .split_whitespace()
        .map(|texto| texto.parse().unwrap())
        .collect();
    let (izquierda, derecha) = numeros.split_at(numeros.len() / 2);

    let (a, b) = thread::scope(|ambito| {
        let primero = ambito.spawn(|| izquierda.iter().sum::<i32>());
        let segundo = ambito.spawn(|| derecha.iter().sum::<i32>());
        (primero.join().unwrap(), segundo.join().unwrap())
    });
    println!("{a} {b} {}", a + b);
}
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "3 7 10\n", true),
            case("impar", "5 1 1\n", "5 2 7\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-canal",
        title: "Mensajes entre hilos",
        difficulty: Difficulty::Medium,
        topic: "concurrencia",
        level: 2,
        concepts: &["mpsc", "clone", "drop"],
        description_md: "Cada palabra se procesa en su propio hilo, que envía su longitud por el canal. Suma lo recibido e imprime el total.",
        examples: &[example("sol luna", "7")],
        constraints: &[],
        hints: &[
            "Cada hilo necesita su copia del emisor: `emisor.clone()`.",
            "El receptor termina cuando se han soltado todos los emisores, incluido el original.",
        ],
        starter_code: r#"use std::sync::mpsc;
use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (emisor, receptor) = mpsc::channel::<usize>();

    for palabra in entrada.split_whitespace() {
        let palabra = palabra.to_string();
        // TODO: envía la longitud desde el hilo.
        thread::spawn(move || palabra.chars().count());
    }
    drop(emisor);

    let total: usize = receptor.iter().sum();
    println!("{total}");
}
"#,
        reference_solution: r#"use std::sync::mpsc;
use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let (emisor, receptor) = mpsc::channel::<usize>();

    for palabra in entrada.split_whitespace() {
        let palabra = palabra.to_string();
        let emisor = emisor.clone();
        thread::spawn(move || emisor.send(palabra.chars().count()).unwrap());
    }
    drop(emisor);

    let total: usize = receptor.iter().sum();
    println!("{total}");
}
"#,
        test_cases: &[
            case("ejemplo", "sol luna\n", "7\n", true),
            case("tildes", "año ñandú mar\n", "11\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "rs-contador-compartido",
        title: "Un contador compartido",
        difficulty: Difficulty::Hard,
        topic: "concurrencia",
        level: 3,
        concepts: &["Arc", "Mutex"],
        description_md: "Lanza un hilo por número; cada uno suma 1 al contador tantas veces como indique su número. Imprime el total.",
        examples: &[example("100 200 300", "600")],
        constraints: &[],
        hints: &[
            "`Arc` da varios dueños entre hilos y `Mutex` deja entrar a uno cada vez.",
            "`Arc::clone(&contador)` crea la copia que se lleva cada hilo.",
            "Espera a todos con `join` antes de leer el total.",
        ],
        starter_code: r#"use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let contador = Arc::new(Mutex::new(0_u32));
    let mut hilos = Vec::new();

    for texto in entrada.split_whitespace() {
        let veces: u32 = texto.parse().unwrap();
        // TODO: comparte el contador y súmale 1 en cada vuelta.
        hilos.push(thread::spawn(move || veces));
    }
    for hilo in hilos {
        hilo.join().unwrap();
    }
    println!("{}", contador.lock().unwrap());
}
"#,
        reference_solution: r#"use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let entrada = std::io::read_to_string(std::io::stdin()).unwrap();
    let contador = Arc::new(Mutex::new(0_u32));
    let mut hilos = Vec::new();

    for texto in entrada.split_whitespace() {
        let veces: u32 = texto.parse().unwrap();
        let contador = Arc::clone(&contador);
        hilos.push(thread::spawn(move || {
            for _ in 0..veces {
                *contador.lock().unwrap() += 1;
            }
        }));
    }
    for hilo in hilos {
        hilo.join().unwrap();
    }
    println!("{}", contador.lock().unwrap());
}
"#,
        test_cases: &[
            case("ejemplo", "100 200 300\n", "600\n", true),
            case("uno", "7\n", "7\n", false),
        ],
    },
];

const PATHS: &[PathSeed] = &[PathSeed {
    slug: PATH,
    title: "Práctica de Rust",
    description: "Ejercicios de cada lección de la ruta de Rust.",
    level: 1,
}];

/// Catálogo de Rust: solo ejercicios.
pub fn rust_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "rust",
            name: "Rust",
            sdk_command: "rustc",
        },
        paths: PATHS,
        lessons: &[],
        exercises: EXERCISES,
    }
}
