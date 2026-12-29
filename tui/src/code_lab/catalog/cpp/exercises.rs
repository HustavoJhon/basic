//! Ejercicios de C++.

use super::PRACTICE;
use crate::code_lab::catalog::{ExerciseSeed, case, example};
use crate::code_lab::domain::Difficulty;

pub const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-hola",
        title: "Hola, C++",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["main", "std::cout"],
        description_md: "Escribe `Hola, C++` y termina con un salto de línea.",
        examples: &[example("", "Hola, C++")],
        constraints: &[],
        hints: &[r#"`std::cout << "texto\n";`"#],
        starter_code: "#include <iostream>\n\nint main() {\n    // TODO: escribe el saludo\n}\n",
        reference_solution: r#"#include <iostream>

int main() {
    std::cout << "Hola, C++\n";
}
"#,
        test_cases: &[case("ejemplo", "", "Hola, C++\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-dos-lineas",
        title: "Dos líneas",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["std::cout", "salto de línea"],
        description_md: "Escribe dos líneas: `uno` y `dos`. Ahora salen pegadas.",
        examples: &[example("", "uno\ndos")],
        constraints: &[],
        hints: &[r#"`\n` dentro del texto pasa a la línea siguiente."#],
        starter_code: r#"#include <iostream>

int main() {
    std::cout << "uno";
    std::cout << "dos";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    std::cout << "uno\n";
    std::cout << "dos";
}
"#,
        test_cases: &[case("ejemplo", "", "uno\ndos\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-saludo",
        title: "Saludo con nombre",
        difficulty: Difficulty::Easy,
        topic: "entrada y salida",
        level: 1,
        concepts: &["std::cin", "std::string"],
        description_md: "Lee un nombre y escribe `Hola, NOMBRE!`.",
        examples: &[example("Ana", "Hola, Ana!")],
        constraints: &[],
        hints: &["`std::cin >> nombre` lee una palabra."],
        starter_code: r#"#include <iostream>
#include <string>

int main() {
    std::string nombre;
    std::cout << "Hola, !\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

int main() {
    std::string nombre;
    std::cin >> nombre;
    std::cout << "Hola, " << nombre << "!\n";
}
"#,
        test_cases: &[
            case("Ana", "Ana\n", "Hola, Ana!\n", true),
            case("otro", "Leo\n", "Hola, Leo!\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-precio-formato",
        title: "Precio con dos decimales",
        difficulty: Difficulty::Easy,
        topic: "entrada y salida",
        level: 1,
        concepts: &["std::format"],
        description_md: "Lee un precio y escríbelo con dos decimales y el símbolo: `12.50 €`.",
        examples: &[example("12.5", "12.50 €")],
        constraints: &[],
        hints: &[r#"`std::format("{:.2f}", precio)`."#],
        starter_code: r#"#include <format>
#include <iostream>

int main() {
    double precio = 0;
    std::cin >> precio;
    std::cout << precio << "\n";
}
"#,
        reference_solution: r#"#include <format>
#include <iostream>

int main() {
    double precio = 0;
    std::cin >> precio;
    std::cout << std::format("{:.2f} €\n", precio);
}
"#,
        test_cases: &[
            case("medio", "12.5\n", "12.50 €\n", true),
            case("entero", "3\n", "3.00 €\n", false),
            case("redondea", "0.126\n", "0.13 €\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-nombre-completo",
        title: "Una línea después de un número",
        difficulty: Difficulty::Medium,
        topic: "entrada y salida",
        level: 2,
        concepts: &["std::getline", "std::ws"],
        description_md: "Lee una edad y, en la línea siguiente, un nombre que puede tener espacios. Escribe `NOMBRE (EDAD)`.",
        examples: &[example("30\nMaría del Mar", "María del Mar (30)")],
        constraints: &[],
        hints: &[
            "`>>` solo lee una palabra: usa `std::getline`.",
            "`std::cin >> std::ws` descarta el salto de línea pendiente.",
        ],
        starter_code: r#"#include <iostream>
#include <string>

int main() {
    int edad = 0;
    std::string nombre;
    std::cin >> edad >> nombre;
    std::cout << nombre << " (" << edad << ")\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

int main() {
    int edad = 0;
    std::string nombre;
    std::cin >> edad;
    std::getline(std::cin >> std::ws, nombre);
    std::cout << nombre << " (" << edad << ")\n";
}
"#,
        test_cases: &[
            case(
                "varias palabras",
                "30\nMaría del Mar\n",
                "María del Mar (30)\n",
                true,
            ),
            case("una", "41\nLeo\n", "Leo (41)\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-segundos",
        title: "Horas a segundos",
        difficulty: Difficulty::Easy,
        topic: "variables",
        level: 1,
        concepts: &["int", "const"],
        description_md: "Lee un número de horas y escribe cuántos segundos son. Guarda en una constante los segundos de una hora.",
        examples: &[example("2", "7200")],
        constraints: &[],
        hints: &["`const int segundos_por_hora = 60 * 60;`"],
        starter_code: r#"#include <iostream>

int main() {
    int horas = 0;
    std::cin >> horas;
    std::cout << horas << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int horas = 0;
    std::cin >> horas;
    const int segundos_por_hora = 60 * 60;
    std::cout << horas * segundos_por_hora << "\n";
}
"#,
        test_cases: &[
            case("dos", "2\n", "7200\n", true),
            case("cero", "0\n", "0\n", false),
            case("un día", "24\n", "86400\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-desbordamiento",
        title: "Un número demasiado grande",
        difficulty: Difficulty::Medium,
        topic: "variables",
        level: 2,
        concepts: &["long long", "desbordamiento"],
        description_md: "Lee dos enteros de hasta mil millones y escribe su producto. Con `int` no cabe.",
        examples: &[example("1000000000 3", "3000000000")],
        constraints: &[],
        hints: &[
            "Un `long long` llega a unos 9 trillones.",
            "Declara así también las variables que lees.",
        ],
        starter_code: r#"#include <iostream>

int main() {
    int a = 0;
    int b = 0;
    std::cin >> a >> b;
    std::cout << a * b << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    long long a = 0;
    long long b = 0;
    std::cin >> a >> b;
    std::cout << a * b << "\n";
}
"#,
        test_cases: &[
            case("grande", "1000000000 3\n", "3000000000\n", true),
            case(
                "máximo",
                "1000000000 1000000000\n",
                "1000000000000000000\n",
                false,
            ),
            case("pequeño", "6 7\n", "42\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-minutos",
        title: "Horas y minutos",
        difficulty: Difficulty::Easy,
        topic: "operadores",
        level: 1,
        concepts: &["/", "%"],
        description_md: "Lee una cantidad de minutos y escríbela como `HhMm`: 135 es `2h15m`.",
        examples: &[example("135", "2h15m")],
        constraints: &[],
        hints: &["La división entera da las horas y `%`, lo que sobra."],
        starter_code: r#"#include <iostream>

int main() {
    int total = 0;
    std::cin >> total;
    std::cout << total << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int total = 0;
    std::cin >> total;
    std::cout << total / 60 << "h" << total % 60 << "m\n";
}
"#,
        test_cases: &[
            case("dos horas", "135\n", "2h15m\n", true),
            case("menos de una", "45\n", "0h45m\n", false),
            case("justa", "60\n", "1h0m\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-porcentaje",
        title: "El porcentaje perdido",
        difficulty: Difficulty::Easy,
        topic: "operadores",
        level: 1,
        concepts: &["static_cast", "división"],
        description_md: "Lee aciertos y total, los dos enteros, y escribe el porcentaje con un decimal. Ahora casi siempre sale 0.",
        examples: &[example("7 9", "77.8")],
        constraints: &[],
        hints: &[
            "Entre enteros se pierden los decimales antes de multiplicar.",
            "Empieza por `100.0 *`, o usa `static_cast<double>`.",
        ],
        starter_code: r#"#include <format>
#include <iostream>

int main() {
    int aciertos = 0;
    int total = 0;
    std::cin >> aciertos >> total;
    double porcentaje = aciertos / total * 100;
    std::cout << std::format("{:.1f}\n", porcentaje);
}
"#,
        reference_solution: r#"#include <format>
#include <iostream>

int main() {
    int aciertos = 0;
    int total = 0;
    std::cin >> aciertos >> total;
    double porcentaje = 100.0 * aciertos / total;
    std::cout << std::format("{:.1f}\n", porcentaje);
}
"#,
        test_cases: &[
            case("siete de nueve", "7 9\n", "77.8\n", true),
            case("todos", "5 5\n", "100.0\n", false),
            case("un tercio", "1 3\n", "33.3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-bisiesto",
        title: "Año bisiesto",
        difficulty: Difficulty::Medium,
        topic: "operadores",
        level: 2,
        concepts: &["&&", "||"],
        description_md: "Lee un año y escribe `si` o `no`. Es bisiesto si es múltiplo de 4 y no de 100, o si es múltiplo de 400.",
        examples: &[example("1900", "no")],
        constraints: &[],
        hints: &[
            "`a % 4 == 0 && a % 100 != 0`",
            "`&&` se evalúa antes que `||`; los paréntesis lo dejan claro.",
        ],
        starter_code: r#"#include <iostream>

int main() {
    int a = 0;
    std::cin >> a;
    bool bisiesto = a % 4 == 0;
    std::cout << (bisiesto ? "si" : "no") << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int a = 0;
    std::cin >> a;
    bool bisiesto = (a % 4 == 0 && a % 100 != 0) || a % 400 == 0;
    std::cout << (bisiesto ? "si" : "no") << "\n";
}
"#,
        test_cases: &[
            case("siglo", "1900\n", "no\n", true),
            case("normal", "2024\n", "si\n", false),
            case("cuatro siglos", "2000\n", "si\n", false),
            case("impar", "2023\n", "no\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-signo",
        title: "Positivo, negativo o cero",
        difficulty: Difficulty::Easy,
        topic: "condicionales",
        level: 1,
        concepts: &["if", "else if"],
        description_md: "Lee un entero y escribe `positivo`, `negativo` o `cero`.",
        examples: &[example("-2", "negativo")],
        constraints: &[],
        hints: &["Tres casos: `if`, `else if` y `else`."],
        starter_code: r#"#include <iostream>

int main() {
    int n = 0;
    std::cin >> n;
    std::cout << "positivo\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int n = 0;
    std::cin >> n;
    if (n > 0) {
        std::cout << "positivo\n";
    } else if (n < 0) {
        std::cout << "negativo\n";
    } else {
        std::cout << "cero\n";
    }
}
"#,
        test_cases: &[
            case("negativo", "-2\n", "negativo\n", true),
            case("positivo", "4\n", "positivo\n", false),
            case("cero", "0\n", "cero\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-calculadora",
        title: "Calculadora con switch",
        difficulty: Difficulty::Medium,
        topic: "condicionales",
        level: 2,
        concepts: &["switch", "break"],
        description_md: "Lee `a operador b`, por ejemplo `6 * 7`, y escribe el resultado. Admite `+`, `-`, `*` y `/` (división entera). Al dividir entre 0 escribe `error`, y con otro operador, `desconocido`.",
        examples: &[example("6 * 7", "42")],
        constraints: &[],
        hints: &[
            "`switch` funciona con un `char`: `case '+':`.",
            "Cada caso necesita su `break`.",
        ],
        starter_code: r#"#include <iostream>

int main() {
    int a = 0;
    int b = 0;
    char op = ' ';
    std::cin >> a >> op >> b;
    switch (op) {
        case '+':
            std::cout << a + b << "\n";
            break;
        // TODO: los demás operadores
    }
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int a = 0;
    int b = 0;
    char op = ' ';
    std::cin >> a >> op >> b;
    switch (op) {
        case '+':
            std::cout << a + b << "\n";
            break;
        case '-':
            std::cout << a - b << "\n";
            break;
        case '*':
            std::cout << a * b << "\n";
            break;
        case '/':
            if (b == 0) {
                std::cout << "error\n";
            } else {
                std::cout << a / b << "\n";
            }
            break;
        default:
            std::cout << "desconocido\n";
    }
}
"#,
        test_cases: &[
            case("producto", "6 * 7\n", "42\n", true),
            case("suma", "2 + 3\n", "5\n", false),
            case("resta", "2 - 5\n", "-3\n", false),
            case("entre cero", "4 / 0\n", "error\n", false),
            case("división", "9 / 2\n", "4\n", false),
            case("otro", "1 ^ 2\n", "desconocido\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-tabla",
        title: "Tabla de multiplicar",
        difficulty: Difficulty::Easy,
        topic: "bucles",
        level: 1,
        concepts: &["for"],
        description_md: "Lee `n` y escribe su tabla del 1 al 10, una línea por producto: `3 x 1 = 3`.",
        examples: &[example(
            "3",
            r#"3 x 1 = 3
3 x 2 = 6
3 x 3 = 9
3 x 4 = 12
3 x 5 = 15
3 x 6 = 18
3 x 7 = 21
3 x 8 = 24
3 x 9 = 27
3 x 10 = 30"#,
        )],
        constraints: &[],
        hints: &["`for (int i = 1; i <= 10; ++i)`."],
        starter_code: r#"#include <iostream>

int main() {
    int n = 0;
    std::cin >> n;
    std::cout << n << " x 1 = " << n << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int n = 0;
    std::cin >> n;
    for (int i = 1; i <= 10; ++i) {
        std::cout << n << " x " << i << " = " << n * i << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "del 3",
                "3\n",
                r#"3 x 1 = 3
3 x 2 = 6
3 x 3 = 9
3 x 4 = 12
3 x 5 = 15
3 x 6 = 18
3 x 7 = 21
3 x 8 = 24
3 x 9 = 27
3 x 10 = 30
"#,
                true,
            ),
            case(
                "del 7",
                "7\n",
                r#"7 x 1 = 7
7 x 2 = 14
7 x 3 = 21
7 x 4 = 28
7 x 5 = 35
7 x 6 = 42
7 x 7 = 49
7 x 8 = 56
7 x 9 = 63
7 x 10 = 70
"#,
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-sumar-todo",
        title: "Sumar hasta el final",
        difficulty: Difficulty::Easy,
        topic: "bucles",
        level: 1,
        concepts: &["while", "std::cin"],
        description_md: "Suma todos los enteros de la entrada, sean los que sean, y escribe el total.",
        examples: &[example("4 8 15", "27")],
        constraints: &[],
        hints: &["La lectura sirve de condición: `while (std::cin >> n)`."],
        starter_code: r#"#include <iostream>

int main() {
    int n = 0;
    int suma = 0;
    std::cin >> n;
    suma += n;
    std::cout << suma << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int n = 0;
    int suma = 0;
    while (std::cin >> n) {
        suma += n;
    }
    std::cout << suma << "\n";
}
"#,
        test_cases: &[
            case("tres", "4 8 15\n", "27\n", true),
            case("ninguno", "", "0\n", false),
            case("negativos", "5 -7 1 1\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-primo",
        title: "Número primo",
        difficulty: Difficulty::Medium,
        topic: "bucles",
        level: 2,
        concepts: &["break", "optimización"],
        description_md: "Lee un entero mayor o igual que 0 y escribe `si` o `no` según sea primo. Debe ser rápido con números de nueve cifras.",
        examples: &[example("91", "no")],
        constraints: &[],
        hints: &[
            "0 y 1 no son primos.",
            "Basta probar divisores mientras `d * d <= n`.",
        ],
        starter_code: r#"#include <iostream>

int main() {
    long long n = 0;
    std::cin >> n;
    bool primo = true;
    std::cout << (primo ? "si" : "no") << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    long long n = 0;
    std::cin >> n;
    bool primo = n >= 2;
    for (long long d = 2; d * d <= n; ++d) {
        if (n % d == 0) {
            primo = false;
            break;
        }
    }
    std::cout << (primo ? "si" : "no") << "\n";
}
"#,
        test_cases: &[
            case("no lo es", "91\n", "no\n", true),
            case("dos", "2\n", "si\n", false),
            case("uno", "1\n", "no\n", false),
            case("grande", "999999937\n", "si\n", false),
            case("cuadrado", "49\n", "no\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-funcion-area",
        title: "Tu primera función",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["parámetros", "return"],
        description_md: "Completa `area`, que recibe el ancho y el alto de un rectángulo y devuelve su superficie.",
        examples: &[example("3 2.5", "7.5")],
        constraints: &[],
        hints: &["Devuelve el resultado con `return`."],
        starter_code: r#"#include <iostream>

double area(double ancho, double alto) {
    return 0;
}

int main() {
    double ancho = 0;
    double alto = 0;
    std::cin >> ancho >> alto;
    std::cout << area(ancho, alto) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

double area(double ancho, double alto) {
    return ancho * alto;
}

int main() {
    double ancho = 0;
    double alto = 0;
    std::cin >> ancho >> alto;
    std::cout << area(ancho, alto) << "\n";
}
"#,
        test_cases: &[
            case("decimales", "3 2.5\n", "7.5\n", true),
            case("cuadrado", "4 4\n", "16\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-min-max",
        title: "Devolver dos valores",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["struct", "enlace estructurado"],
        description_md: "Escribe `extremos`, que recibe los números y devuelve el menor y el mayor en un `Extremos`. Siempre hay al menos uno.",
        examples: &[example("4 -2 9", "-2 9")],
        constraints: &[],
        hints: &["Empieza con el primer elemento, no con 0: puede que todos sean negativos."],
        starter_code: r#"#include <iostream>
#include <vector>

struct Extremos {
    int menor;
    int mayor;
};

Extremos extremos(const std::vector<int>& datos) {
    Extremos r{datos[0], datos[0]};
    // TODO: recorre los datos
    return r;
}

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto [menor, mayor] = extremos(datos);
    std::cout << menor << " " << mayor << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

struct Extremos {
    int menor;
    int mayor;
};

Extremos extremos(const std::vector<int>& datos) {
    Extremos r{datos[0], datos[0]};
    for (int x : datos) {
        if (x < r.menor) r.menor = x;
        if (x > r.mayor) r.mayor = x;
    }
    return r;
}

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto [menor, mayor] = extremos(datos);
    std::cout << menor << " " << mayor << "\n";
}
"#,
        test_cases: &[
            case("variados", "4 -2 9\n", "-2 9\n", true),
            case("negativos", "-5 -3 -8\n", "-8 -3\n", false),
            case("uno", "7\n", "7 7\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-intercambiar",
        title: "Intercambiar dos variables",
        difficulty: Difficulty::Easy,
        topic: "referencias",
        level: 1,
        concepts: &["paso por referencia"],
        description_md: "`intercambiar` no tiene efecto: trabaja con copias. Haz que cambie las variables originales.",
        examples: &[example("1 2", "2 1")],
        constraints: &[],
        hints: &["Añade `&` a los parámetros."],
        starter_code: r#"#include <iostream>

void intercambiar(int a, int b) {
    int temporal = a;
    a = b;
    b = temporal;
}

int main() {
    int x = 0;
    int y = 0;
    std::cin >> x >> y;
    intercambiar(x, y);
    std::cout << x << " " << y << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

void intercambiar(int& a, int& b) {
    int temporal = a;
    a = b;
    b = temporal;
}

int main() {
    int x = 0;
    int y = 0;
    std::cin >> x >> y;
    intercambiar(x, y);
    std::cout << x << " " << y << "\n";
}
"#,
        test_cases: &[
            case("dos", "1 2\n", "2 1\n", true),
            case("otros", "-3 8\n", "8 -3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-colgante",
        title: "Una referencia a la nada",
        difficulty: Difficulty::Medium,
        topic: "referencias",
        level: 2,
        concepts: &["referencia colgante", "devolver por valor"],
        description_md: "`unir` devuelve una referencia a una variable local, que ya no existe cuando se usa. Corrígela.",
        examples: &[example("ana leo", "ana-leo")],
        constraints: &[],
        hints: &["Devuelve el texto por valor: no hay copia de más."],
        starter_code: r#"#include <iostream>
#include <string>

const std::string& unir(const std::string& a, const std::string& b) {
    std::string resultado = a + "-" + b;
    return resultado;
}

int main() {
    std::string a;
    std::string b;
    std::cin >> a >> b;
    std::cout << unir(a, b) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

std::string unir(const std::string& a, const std::string& b) {
    std::string resultado = a + "-" + b;
    return resultado;
}

int main() {
    std::string a;
    std::string b;
    std::cin >> a >> b;
    std::cout << unir(a, b) << "\n";
}
"#,
        test_cases: &[
            case("dos", "ana leo\n", "ana-leo\n", true),
            case(
                "largas",
                "una-palabra-bastante-larga otra-palabra-larga\n",
                "una-palabra-bastante-larga-otra-palabra-larga\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-iniciales",
        title: "Iniciales",
        difficulty: Difficulty::Easy,
        topic: "texto",
        level: 1,
        concepts: &["std::string", "índice"],
        description_md: "Lee un nombre y un apellido y escribe sus iniciales con puntos: `A.L.`",
        examples: &[example("Ada Lovelace", "A.L.")],
        constraints: &[],
        hints: &["`nombre[0]` es la primera letra."],
        starter_code: r#"#include <iostream>
#include <string>

int main() {
    std::string nombre;
    std::string apellido;
    std::cin >> nombre >> apellido;
    std::cout << nombre << "." << apellido << ".\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

int main() {
    std::string nombre;
    std::string apellido;
    std::cin >> nombre >> apellido;
    std::cout << nombre[0] << "." << apellido[0] << ".\n";
}
"#,
        test_cases: &[
            case("Ada", "Ada Lovelace\n", "A.L.\n", true),
            case("Alan", "Alan Turing\n", "A.T.\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-palindromo",
        title: "Palíndromo",
        difficulty: Difficulty::Medium,
        topic: "texto",
        level: 2,
        concepts: &["isalpha", "tolower"],
        description_md: "Lee una línea y escribe `si` si se lee igual en los dos sentidos, sin contar espacios, signos ni mayúsculas. No habrá tildes.",
        examples: &[example("Anita lava la tina", "si")],
        constraints: &[],
        hints: &[
            "Guarda en otro texto solo las letras, en minúscula.",
            "Compara la letra `i` con la de la posición `size() - 1 - i`.",
        ],
        starter_code: r#"#include <cctype>
#include <iostream>
#include <string>

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::string letras = linea;
    bool igual = true;
    for (std::size_t i = 0; i < letras.size() / 2; ++i) {
        if (letras[i] != letras[letras.size() - 1 - i]) igual = false;
    }
    std::cout << (igual ? "si" : "no") << "\n";
}
"#,
        reference_solution: r#"#include <cctype>
#include <iostream>
#include <string>

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::string letras;
    for (unsigned char c : linea) {
        if (std::isalpha(c)) letras += static_cast<char>(std::tolower(c));
    }
    bool igual = true;
    for (std::size_t i = 0; i < letras.size() / 2; ++i) {
        if (letras[i] != letras[letras.size() - 1 - i]) igual = false;
    }
    std::cout << (igual ? "si" : "no") << "\n";
}
"#,
        test_cases: &[
            case("con espacios", "Anita lava la tina\n", "si\n", true),
            case("no", "hola mundo\n", "no\n", false),
            case("signos", "Yo hago yoga hoy.\n", "si\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-separar",
        title: "Separar por comas",
        difficulty: Difficulty::Medium,
        topic: "texto",
        level: 2,
        concepts: &["std::istringstream", "std::getline"],
        description_md: "Lee una línea como `ana,leo,eva` y escribe cada parte en una línea. Una parte puede tener espacios.",
        examples: &[example("ana,leo,eva", "ana\nleo\neva")],
        constraints: &[],
        hints: &["`std::getline(flujo, parte, ',')` lee hasta la coma."],
        starter_code: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::istringstream flujo(linea);
    std::string parte;
    while (flujo >> parte) {
        std::cout << parte << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::istringstream flujo(linea);
    std::string parte;
    while (std::getline(flujo, parte, ',')) {
        std::cout << parte << "\n";
    }
}
"#,
        test_cases: &[
            case("tres", "ana,leo,eva\n", "ana\nleo\neva\n", true),
            case("con espacios", "Ana Ruiz,Leo\n", "Ana Ruiz\nLeo\n", false),
            case("una", "sola\n", "sola\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-invertir",
        title: "Al revés",
        difficulty: Difficulty::Easy,
        topic: "vector",
        level: 1,
        concepts: &["push_back", "recorrer"],
        description_md: "Lee enteros hasta el final y escríbelos en orden inverso, separados por un espacio.",
        examples: &[example("1 2 3", "3 2 1")],
        constraints: &[],
        hints: &[
            "Guárdalos con `push_back` y recorre desde la última posición.",
            "`for (int i = std::ssize(datos) - 1; i >= 0; --i)`.",
        ],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    for (int i = 0; i < std::ssize(datos); ++i) {
        std::cout << datos[i] << " ";
    }
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    for (int i = std::ssize(datos) - 1; i >= 0; --i) {
        std::cout << datos[i] << " ";
    }
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("tres", "1 2 3\n", "3 2 1\n", true),
            case("uno", "5\n", "5\n", false),
            case("repetidos", "4 4 1\n", "1 4 4\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-fuera-de-limites",
        title: "Un paso de más",
        difficulty: Difficulty::Easy,
        topic: "vector",
        level: 1,
        concepts: &["size", "límites"],
        description_md: "El bucle lee un elemento que no existe. Puede que imprima bien, pero el programa falla al comprobar la memoria. Arréglalo.",
        examples: &[example("1 2 3 4", "10")],
        constraints: &[],
        hints: &["El último elemento está en `size() - 1`."],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    int suma = 0;
    for (std::size_t i = 0; i <= datos.size(); ++i) {
        suma += datos[i];
    }
    std::cout << suma << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    int suma = 0;
    for (std::size_t i = 0; i < datos.size(); ++i) {
        suma += datos[i];
    }
    std::cout << suma << "\n";
}
"#,
        test_cases: &[
            case("cuatro", "1 2 3 4\n", "10\n", true),
            case("dos", "10 20\n", "30\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-traspuesta",
        title: "Trasponer una tabla",
        difficulty: Difficulty::Medium,
        topic: "vector",
        level: 2,
        concepts: &["vector de vectores"],
        description_md: "Lee filas, columnas y los valores de una tabla. Escríbela con las filas convertidas en columnas.",
        examples: &[example("2 3\n1 2 3\n4 5 6", "1 4\n2 5\n3 6")],
        constraints: &[],
        hints: &[
            "El resultado tiene tantas filas como columnas tenía la original.",
            "`t[c][f] = tabla[f][c]`.",
        ],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    int filas = 0;
    int columnas = 0;
    std::cin >> filas >> columnas;
    std::vector<std::vector<int>> tabla(filas, std::vector<int>(columnas));
    for (auto& fila : tabla) {
        for (int& x : fila) std::cin >> x;
    }
    auto t = tabla;
    for (const auto& fila : t) {
        for (int x : fila) std::cout << x << " ";
        std::cout << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    int filas = 0;
    int columnas = 0;
    std::cin >> filas >> columnas;
    std::vector<std::vector<int>> tabla(filas, std::vector<int>(columnas));
    for (auto& fila : tabla) {
        for (int& x : fila) std::cin >> x;
    }
    std::vector<std::vector<int>> t(columnas, std::vector<int>(filas));
    for (int f = 0; f < filas; ++f) {
        for (int c = 0; c < columnas; ++c) t[c][f] = tabla[f][c];
    }
    for (const auto& fila : t) {
        for (int x : fila) std::cout << x << " ";
        std::cout << "\n";
    }
}
"#,
        test_cases: &[
            case("2x3", "2 3\n1 2 3\n4 5 6\n", "1 4\n2 5\n3 6\n", true),
            case("1x4", "1 4\n9 8 7 6\n", "9\n8\n7\n6\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-struct-producto",
        title: "Un producto",
        difficulty: Difficulty::Easy,
        topic: "struct",
        level: 1,
        concepts: &["campos", "const &"],
        description_md: "Completa `valor`, que devuelve el precio por las unidades de un producto.",
        examples: &[example("silla 120.5 2", "silla 241")],
        constraints: &[],
        hints: &["Se accede a los campos con un punto: `p.precio`."],
        starter_code: r#"#include <iostream>
#include <string>

struct Producto {
    std::string nombre;
    double precio = 0;
    int unidades = 0;
};

double valor(const Producto& p) {
    return p.precio;
}

int main() {
    Producto p;
    std::cin >> p.nombre >> p.precio >> p.unidades;
    std::cout << p.nombre << " " << valor(p) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

struct Producto {
    std::string nombre;
    double precio = 0;
    int unidades = 0;
};

double valor(const Producto& p) {
    return p.precio * p.unidades;
}

int main() {
    Producto p;
    std::cin >> p.nombre >> p.precio >> p.unidades;
    std::cout << p.nombre << " " << valor(p) << "\n";
}
"#,
        test_cases: &[
            case("silla", "silla 120.5 2\n", "silla 241\n", true),
            case("sin unidades", "mesa 90 0\n", "mesa 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-semaforo",
        title: "Un semáforo con enum class",
        difficulty: Difficulty::Medium,
        topic: "struct",
        level: 2,
        concepts: &["enum class", "switch"],
        description_md: "Lee un número de pasos y muestra el color tras avanzar desde `rojo`. El orden es rojo, verde, ámbar y otra vez rojo.",
        examples: &[example("1", "verde")],
        constraints: &[],
        hints: &["Completa `siguiente` con un `switch` que devuelva `Color::verde`, etc."],
        starter_code: r#"#include <iostream>

enum class Color { rojo, verde, ambar };

Color siguiente(Color color) {
    return color;
}

const char* nombre(Color color) {
    switch (color) {
        case Color::rojo: return "rojo";
        case Color::verde: return "verde";
        case Color::ambar: return "ámbar";
    }
    return "?";
}

int main() {
    int pasos = 0;
    std::cin >> pasos;
    Color color = Color::rojo;
    for (int i = 0; i < pasos; ++i) color = siguiente(color);
    std::cout << nombre(color) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

enum class Color { rojo, verde, ambar };

Color siguiente(Color color) {
    switch (color) {
        case Color::rojo: return Color::verde;
        case Color::verde: return Color::ambar;
        case Color::ambar: return Color::rojo;
    }
    return Color::rojo;
}

const char* nombre(Color color) {
    switch (color) {
        case Color::rojo: return "rojo";
        case Color::verde: return "verde";
        case Color::ambar: return "ámbar";
    }
    return "?";
}

int main() {
    int pasos = 0;
    std::cin >> pasos;
    Color color = Color::rojo;
    for (int i = 0; i < pasos; ++i) color = siguiente(color);
    std::cout << nombre(color) << "\n";
}
"#,
        test_cases: &[
            case("uno", "1\n", "verde\n", true),
            case("ninguno", "0\n", "rojo\n", false),
            case("dos", "2\n", "ámbar\n", false),
            case("diez", "10\n", "verde\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-tres-fallos",
        title: "Tres fallos escondidos",
        difficulty: Difficulty::Easy,
        topic: "depurar",
        level: 1,
        concepts: &["=", "inicializar", "división"],
        description_md: "Debería escribir la media de los números, con decimales, o `sin datos` si no hay ninguno. Tiene tres errores que el compilador acepta. Encuéntralos.",
        examples: &[example("1 2", "1.5")],
        constraints: &[],
        hints: &[
            "Una variable no tiene valor inicial.",
            "Una comparación es en realidad una asignación.",
            "La división es entera.",
        ],
        starter_code: r#"#include <iostream>

int main() {
    int suma;
    int cantidad = 0;
    for (int x; std::cin >> x;) {
        suma += x;
        ++cantidad;
    }
    if (cantidad = 0) {
        std::cout << "sin datos\n";
        return 0;
    }
    std::cout << suma / cantidad << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int main() {
    int suma = 0;
    int cantidad = 0;
    for (int x; std::cin >> x;) {
        suma += x;
        ++cantidad;
    }
    if (cantidad == 0) {
        std::cout << "sin datos\n";
        return 0;
    }
    std::cout << static_cast<double>(suma) / cantidad << "\n";
}
"#,
        test_cases: &[
            case("dos", "1 2\n", "1.5\n", true),
            case("vacío", "", "sin datos\n", false),
            case("tres", "4 4 5\n", "4.33333\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-busqueda-binaria",
        title: "Una búsqueda que se pasa",
        difficulty: Difficulty::Medium,
        topic: "depurar",
        level: 2,
        concepts: &["límites", "hipótesis"],
        description_md: "Busca un número en una lista ordenada y escribe su posición, o -1. La entrada es el número buscado y después la lista. Falla en algunos casos. Corrígela sin cambiar de método.",
        examples: &[example("99 1 3 5 7", "-1")],
        constraints: &[],
        hints: &[
            "Prueba con un número mayor que todos los de la lista.",
            "Si `hasta` es la última posición válida, debe empezar en `size() - 1`.",
            "Si no se descarta el centro en cada vuelta, el bucle no termina.",
        ],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    int buscado = 0;
    std::cin >> buscado;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);

    int desde = 0;
    int hasta = datos.size();
    int posicion = -1;
    while (desde <= hasta) {
        int centro = desde + (hasta - desde) / 2;
        if (datos[centro] == buscado) {
            posicion = centro;
            break;
        }
        if (datos[centro] < buscado) {
            desde = centro + 1;
        } else {
            hasta = centro - 1;
        }
    }
    std::cout << posicion << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    int buscado = 0;
    std::cin >> buscado;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);

    int desde = 0;
    int hasta = std::ssize(datos) - 1;
    int posicion = -1;
    while (desde <= hasta) {
        int centro = desde + (hasta - desde) / 2;
        if (datos[centro] == buscado) {
            posicion = centro;
            break;
        }
        if (datos[centro] < buscado) {
            desde = centro + 1;
        } else {
            hasta = centro - 1;
        }
    }
    std::cout << posicion << "\n";
}
"#,
        test_cases: &[
            case("mayor que todos", "99 1 3 5 7\n", "-1\n", true),
            case("está", "5 1 3 5 7\n", "2\n", false),
            case("menor que todos", "0 1 3 5 7\n", "-1\n", false),
            case("el último", "7 1 3 5 7\n", "3\n", false),
            case("lista vacía", "4\n", "-1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-contador-estatico",
        title: "Una variable que recuerda",
        difficulty: Difficulty::Easy,
        topic: "memoria",
        level: 1,
        concepts: &["static"],
        description_md: "`siguiente` debe devolver 1, 2, 3… en llamadas sucesivas, pero siempre devuelve 1. Arréglala sin usar variables globales.",
        examples: &[example("3", "1 2 3")],
        constraints: &[],
        hints: &["Una variable local `static` se crea una vez y conserva su valor."],
        starter_code: r#"#include <iostream>

int siguiente() {
    int contador = 0;
    return ++contador;
}

int main() {
    int veces = 0;
    std::cin >> veces;
    for (int i = 0; i < veces; ++i) std::cout << siguiente() << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int siguiente() {
    static int contador = 0;
    return ++contador;
}

int main() {
    int veces = 0;
    std::cin >> veces;
    for (int i = 0; i < veces; ++i) std::cout << siguiente() << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("tres", "3\n", "1 2 3\n", true),
            case("cinco", "5\n", "1 2 3 4 5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-orden-destruccion",
        title: "El orden de la destrucción",
        difficulty: Difficulty::Medium,
        topic: "memoria",
        level: 2,
        concepts: &["destructor", "ámbito"],
        description_md: "Sin tocar `Aviso`, coloca los objetos y las llaves en `main` para que la salida sea `inicio`, `adiós b`, `medio`, `adiós c`, `adiós a`.",
        examples: &[example("", "inicio\nadiós b\nmedio\nadiós c\nadiós a")],
        constraints: &[],
        hints: &[
            "Un objeto se destruye al cerrar su bloque.",
            "En el mismo bloque, el último en crearse es el primero en destruirse.",
        ],
        starter_code: r#"#include <iostream>

struct Aviso {
    const char* nombre;
    ~Aviso() { std::cout << "adiós " << nombre << "\n"; }
};

int main() {
    Aviso a{"a"};
    Aviso b{"b"};
    Aviso c{"c"};
    std::cout << "inicio\n";
    std::cout << "medio\n";
}
"#,
        reference_solution: r#"#include <iostream>

struct Aviso {
    const char* nombre;
    ~Aviso() { std::cout << "adiós " << nombre << "\n"; }
};

int main() {
    Aviso a{"a"};
    {
        Aviso b{"b"};
        std::cout << "inicio\n";
    }
    Aviso c{"c"};
    std::cout << "medio\n";
}
"#,
        test_cases: &[case(
            "ejemplo",
            "",
            "inicio\nadiós b\nmedio\nadiós c\nadiós a\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-puntero-suma",
        title: "Cambiar a través de un puntero",
        difficulty: Difficulty::Easy,
        topic: "punteros",
        level: 1,
        concepts: &["*", "&"],
        description_md: "Completa `sumar`, que añade `cantidad` al entero al que apunta `p`.",
        examples: &[example("10 5", "15")],
        constraints: &[],
        hints: &["`*p` es el valor al que apunta."],
        starter_code: r#"#include <iostream>

void sumar(int* p, int cantidad) {
    p += cantidad;
}

int main() {
    int valor = 0;
    int cantidad = 0;
    std::cin >> valor >> cantidad;
    sumar(&valor, cantidad);
    std::cout << valor << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

void sumar(int* p, int cantidad) {
    *p += cantidad;
}

int main() {
    int valor = 0;
    int cantidad = 0;
    std::cin >> valor >> cantidad;
    sumar(&valor, cantidad);
    std::cout << valor << "\n";
}
"#,
        test_cases: &[
            case("suma", "10 5\n", "15\n", true),
            case("negativa", "3 -4\n", "-1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-buscar-puntero",
        title: "Encontrado o nada",
        difficulty: Difficulty::Medium,
        topic: "punteros",
        level: 2,
        concepts: &["nullptr"],
        description_md: "Completa `buscar`: devuelve la dirección del cliente con ese nombre, o `nullptr`. La entrada son un nombre buscado y pares de nombre y puntos.",
        examples: &[example("leo ana 10 leo 4", "4")],
        constraints: &[],
        hints: &[
            "Recorre con `const auto&`: con una copia, la dirección no serviría.",
            "`return &cliente;`",
        ],
        starter_code: r#"#include <iostream>
#include <string>
#include <vector>

struct Cliente {
    std::string nombre;
    int puntos = 0;
};

const Cliente* buscar(const std::vector<Cliente>& clientes, const std::string& nombre) {
    // TODO: recorre los clientes
    return nullptr;
}

int main() {
    std::string buscado;
    std::cin >> buscado;
    std::vector<Cliente> clientes;
    for (Cliente c; std::cin >> c.nombre >> c.puntos;) clientes.push_back(c);
    if (const Cliente* c = buscar(clientes, buscado)) {
        std::cout << c->puntos << "\n";
    } else {
        std::cout << "no está\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>
#include <vector>

struct Cliente {
    std::string nombre;
    int puntos = 0;
};

const Cliente* buscar(const std::vector<Cliente>& clientes, const std::string& nombre) {
    for (const auto& cliente : clientes) {
        if (cliente.nombre == nombre) return &cliente;
    }
    return nullptr;
}

int main() {
    std::string buscado;
    std::cin >> buscado;
    std::vector<Cliente> clientes;
    for (Cliente c; std::cin >> c.nombre >> c.puntos;) clientes.push_back(c);
    if (const Cliente* c = buscar(clientes, buscado)) {
        std::cout << c->puntos << "\n";
    } else {
        std::cout << "no está\n";
    }
}
"#,
        test_cases: &[
            case("está", "leo ana 10 leo 4\n", "4\n", true),
            case("no está", "eva ana 10 leo 4\n", "no está\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-lista-enlazada",
        title: "Una lista enlazada",
        difficulty: Difficulty::Hard,
        topic: "punteros",
        level: 3,
        concepts: &["new", "delete", "nodo"],
        description_md: "Los números se guardan en una lista de nodos creados con `new`. Se imprimen bien, pero la memoria nunca se devuelve. Completa `liberar`; el programa cuenta los nodos que quedan.",
        examples: &[example("1 2 3", "3 2 1\nsin liberar: 0")],
        constraints: &[],
        hints: &[
            "Al borrar un nodo pierdes su `siguiente`: guárdalo antes.",
            "Un bucle `while (nodo != nullptr)`.",
        ],
        starter_code: r#"#include <iostream>

int vivos = 0;

struct Nodo {
    int valor;
    Nodo* siguiente;
    Nodo(int v, Nodo* s) : valor{v}, siguiente{s} { ++vivos; }
    ~Nodo() { --vivos; }
};

void liberar(Nodo* nodo) {
    // TODO: borra todos los nodos
}

int main() {
    Nodo* primero = nullptr;
    for (int x; std::cin >> x;) primero = new Nodo{x, primero};
    for (const Nodo* n = primero; n != nullptr; n = n->siguiente) std::cout << n->valor << " ";
    std::cout << "\n";
    liberar(primero);
    std::cout << "sin liberar: " << vivos << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

int vivos = 0;

struct Nodo {
    int valor;
    Nodo* siguiente;
    Nodo(int v, Nodo* s) : valor{v}, siguiente{s} { ++vivos; }
    ~Nodo() { --vivos; }
};

void liberar(Nodo* nodo) {
    while (nodo != nullptr) {
        Nodo* siguiente = nodo->siguiente;
        delete nodo;
        nodo = siguiente;
    }
}

int main() {
    Nodo* primero = nullptr;
    for (int x; std::cin >> x;) primero = new Nodo{x, primero};
    for (const Nodo* n = primero; n != nullptr; n = n->siguiente) std::cout << n->valor << " ";
    std::cout << "\n";
    liberar(primero);
    std::cout << "sin liberar: " << vivos << "\n";
}
"#,
        test_cases: &[
            case("tres", "1 2 3\n", "3 2 1\nsin liberar: 0\n", true),
            case("uno", "9\n", "9\nsin liberar: 0\n", false),
            case("ninguno", "", "\nsin liberar: 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-referencia-invalida",
        title: "La referencia que caduca",
        difficulty: Difficulty::Easy,
        topic: "errores de memoria",
        level: 1,
        concepts: &["invalidación", "vector"],
        description_md: "El programa guarda una referencia al primer elemento y después añade más. Al crecer, el vector se traslada y la referencia deja de valer. Arréglalo.",
        examples: &[example("1 2 3 4", "7 5")],
        constraints: &[],
        hints: &["Pide el primer elemento después de añadir, o guarda una copia."],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{7};
    int& primero = datos[0];
    for (int x; std::cin >> x;) datos.push_back(x);
    std::cout << primero << " " << datos.size() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{7};
    for (int x; std::cin >> x;) datos.push_back(x);
    int& primero = datos[0];
    std::cout << primero << " " << datos.size() << "\n";
}
"#,
        test_cases: &[
            case("cuatro", "1 2 3 4\n", "7 5\n", true),
            case("dos", "5 6\n", "7 3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-borrar-recorriendo",
        title: "Borrar mientras se recorre",
        difficulty: Difficulty::Medium,
        topic: "errores de memoria",
        level: 2,
        concepts: &["std::erase_if", "iterador inválido"],
        description_md: "Quita los números negativos y escribe los demás. El bucle usa un iterador que ya no vale tras `erase`.",
        examples: &[example("1 -2 3 -4", "1 3")],
        constraints: &[],
        hints: &[
            "`std::erase_if(datos, condición)` lo resuelve en una línea.",
            "A mano: `it = datos.erase(it)`, y avanza solo si no has borrado.",
        ],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    for (auto it = datos.begin(); it != datos.end(); ++it) {
        if (*it < 0) datos.erase(it);
    }
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    std::erase_if(datos, [](int x) { return x < 0; });
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("el último", "1 -2 3 -4\n", "1 3\n", true),
            case("seguidos", "-1 -2 5\n", "5\n", false),
            case("ninguno", "1 2\n", "1 2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-cuenta",
        title: "Una cuenta que no baja de cero",
        difficulty: Difficulty::Easy,
        topic: "clases",
        level: 1,
        concepts: &["private", "método"],
        description_md: "Completa `retirar`: resta la cantidad si hay saldo suficiente y devuelve `true`; si no, no cambia nada y devuelve `false`.",
        examples: &[example("100 30 80 70", "ok no ok 0")],
        constraints: &[],
        hints: &["Comprueba antes de restar."],
        starter_code: r#"#include <iostream>

class Cuenta {
public:
    explicit Cuenta(int saldo) : saldo_{saldo} {}

    bool retirar(int cantidad) {
        saldo_ -= cantidad;
        return true;
    }

    int saldo() const { return saldo_; }

private:
    int saldo_;
};

int main() {
    int inicial = 0;
    std::cin >> inicial;
    Cuenta cuenta{inicial};
    for (int x; std::cin >> x;) std::cout << (cuenta.retirar(x) ? "ok " : "no ");
    std::cout << cuenta.saldo() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

class Cuenta {
public:
    explicit Cuenta(int saldo) : saldo_{saldo} {}

    bool retirar(int cantidad) {
        if (cantidad > saldo_) return false;
        saldo_ -= cantidad;
        return true;
    }

    int saldo() const { return saldo_; }

private:
    int saldo_;
};

int main() {
    int inicial = 0;
    std::cin >> inicial;
    Cuenta cuenta{inicial};
    for (int x; std::cin >> x;) std::cout << (cuenta.retirar(x) ? "ok " : "no ");
    std::cout << cuenta.saldo() << "\n";
}
"#,
        test_cases: &[
            case("una de más", "100 30 80 70\n", "ok no ok 0\n", true),
            case("justo", "50 50 1\n", "ok no 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-temperatura",
        title: "Una clase completa",
        difficulty: Difficulty::Medium,
        topic: "clases",
        level: 2,
        concepts: &["constructor", "const"],
        description_md: "Escribe la clase `Temperatura`: se crea con grados Celsius y tiene los métodos `celsius()` y `fahrenheit()`. Fahrenheit es C × 9 / 5 + 32.",
        examples: &[example("100", "100 C = 212 F")],
        constraints: &[],
        hints: &[
            "El campo, privado; los métodos, `const`, porque `mostrar` recibe una referencia constante.",
            "Usa `9.0 / 5` para no perder decimales.",
        ],
        starter_code: r#"#include <iostream>

class Temperatura {
public:
    explicit Temperatura(double) {}
    double celsius() const { return 0; }
    double fahrenheit() const { return 0; }
};

void mostrar(const Temperatura& t) {
    std::cout << t.celsius() << " C = " << t.fahrenheit() << " F\n";
}

int main() {
    double grados = 0;
    std::cin >> grados;
    mostrar(Temperatura{grados});
}
"#,
        reference_solution: r#"#include <iostream>

class Temperatura {
public:
    explicit Temperatura(double celsius) : celsius_{celsius} {}
    double celsius() const { return celsius_; }
    double fahrenheit() const { return celsius_ * 9.0 / 5 + 32; }

private:
    double celsius_;
};

void mostrar(const Temperatura& t) {
    std::cout << t.celsius() << " C = " << t.fahrenheit() << " F\n";
}

int main() {
    double grados = 0;
    std::cin >> grados;
    mostrar(Temperatura{grados});
}
"#,
        test_cases: &[
            case("hervir", "100\n", "100 C = 212 F\n", true),
            case("decimales", "36.6\n", "36.6 C = 97.88 F\n", false),
            case("bajo cero", "-40\n", "-40 C = -40 F\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-valores-por-defecto",
        title: "Que nada quede sin valor",
        difficulty: Difficulty::Easy,
        topic: "constructores",
        level: 1,
        concepts: &["valor por defecto"],
        description_md: "Un `Jugador` nuevo debe llamarse `anónimo` y tener 3 vidas y 0 puntos. Da los valores en la declaración de los campos.",
        examples: &[example("", "anónimo 3 0")],
        constraints: &[],
        hints: &["`int vidas = 3;`"],
        starter_code: r#"#include <iostream>
#include <string>

struct Jugador {
    std::string nombre;
    int vidas = 0;
    int puntos = 0;
};

int main() {
    Jugador j;
    std::cout << j.nombre << " " << j.vidas << " " << j.puntos << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

struct Jugador {
    std::string nombre = "anónimo";
    int vidas = 3;
    int puntos = 0;
};

int main() {
    Jugador j;
    std::cout << j.nombre << " " << j.vidas << " " << j.puntos << "\n";
}
"#,
        test_cases: &[case("ejemplo", "", "anónimo 3 0\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-doble-liberacion",
        title: "Dos objetos, una memoria",
        difficulty: Difficulty::Hard,
        topic: "constructores",
        level: 3,
        concepts: &["copia", "regla de cero"],
        description_md: "Al copiar un `Bloque`, los dos comparten la misma memoria y la liberan dos veces. Aplica la regla de cero: cambia el puntero por un contenedor.",
        examples: &[example("7", "7 107")],
        constraints: &[],
        hints: &["Con `std::vector<int>` sobran el destructor y la copia manual."],
        starter_code: r#"#include <iostream>

class Bloque {
public:
    explicit Bloque(int n) : datos_{new int[n]{}}, n_{n} {}
    ~Bloque() { delete[] datos_; }

    void poner(int i, int valor) { datos_[i] = valor; }
    int suma() const {
        int total = 0;
        for (int i = 0; i < n_; ++i) total += datos_[i];
        return total;
    }

private:
    int* datos_;
    int n_;
};

int main() {
    int valor = 0;
    std::cin >> valor;
    Bloque a{3};
    a.poner(0, valor);
    Bloque b = a;
    b.poner(1, 100);
    std::cout << a.suma() << " " << b.suma() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

class Bloque {
public:
    explicit Bloque(int n) : datos_(n) {}

    void poner(int i, int valor) { datos_[i] = valor; }
    int suma() const {
        int total = 0;
        for (int x : datos_) total += x;
        return total;
    }

private:
    std::vector<int> datos_;
};

int main() {
    int valor = 0;
    std::cin >> valor;
    Bloque a{3};
    a.poner(0, valor);
    Bloque b = a;
    b.poner(1, 100);
    std::cout << a.suma() << " " << b.suma() << "\n";
}
"#,
        test_cases: &[
            case("siete", "7\n", "7 107\n", true),
            case("cero", "0\n", "0 100\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-raii-conexion",
        title: "Abrir y cerrar",
        difficulty: Difficulty::Easy,
        topic: "RAII",
        level: 1,
        concepts: &["constructor", "destructor"],
        description_md: "Completa `Conexion` para que escriba `abre` al crearse y `cierra` al destruirse.",
        examples: &[example(
            "2",
            "abre\ntrabaja 0\ncierra\nabre\ntrabaja 1\ncierra",
        )],
        constraints: &[],
        hints: &["El destructor se llama `~Conexion()`."],
        starter_code: r#"#include <iostream>

class Conexion {
public:
    // TODO: constructor y destructor
};

int main() {
    int veces = 0;
    std::cin >> veces;
    for (int i = 0; i < veces; ++i) {
        Conexion c;
        std::cout << "trabaja " << i << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>

class Conexion {
public:
    Conexion() { std::cout << "abre\n"; }
    ~Conexion() { std::cout << "cierra\n"; }
};

int main() {
    int veces = 0;
    std::cin >> veces;
    for (int i = 0; i < veces; ++i) {
        Conexion c;
        std::cout << "trabaja " << i << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "dos",
                "2\n",
                "abre\ntrabaja 0\ncierra\nabre\ntrabaja 1\ncierra\n",
                true,
            ),
            case("una", "1\n", "abre\ntrabaja 0\ncierra\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-raii-restaurar",
        title: "Dejarlo como estaba",
        difficulty: Difficulty::Medium,
        topic: "RAII",
        level: 2,
        concepts: &["referencia", "destructor"],
        description_md: "Completa `Temporal`: cambia un entero al crearse y le devuelve su valor original al destruirse, aunque haya una excepción.",
        examples: &[example("7 0", "0\n7")],
        constraints: &[],
        hints: &[
            "Guarda una referencia al entero y una copia de su valor original.",
            "Los campos se inicializan en el orden en que se declaran.",
        ],
        starter_code: r#"#include <iostream>
#include <stdexcept>

class Temporal {
public:
    Temporal(int& variable, int valor) { variable = valor; }
};

int main() {
    int volumen = 0;
    bool falla = false;
    std::cin >> volumen >> falla;
    try {
        Temporal silencio(volumen, 0);
        std::cout << volumen << "\n";
        if (falla) throw std::runtime_error("fallo");
    } catch (const std::exception& e) {
        std::cout << e.what() << "\n";
    }
    std::cout << volumen << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <stdexcept>

class Temporal {
public:
    Temporal(int& variable, int valor) : variable_{variable}, original_{variable} { variable_ = valor; }
    ~Temporal() { variable_ = original_; }
    Temporal(const Temporal&) = delete;
    Temporal& operator=(const Temporal&) = delete;

private:
    int& variable_;
    int original_;
};

int main() {
    int volumen = 0;
    bool falla = false;
    std::cin >> volumen >> falla;
    try {
        Temporal silencio(volumen, 0);
        std::cout << volumen << "\n";
        if (falla) throw std::runtime_error("fallo");
    } catch (const std::exception& e) {
        std::cout << e.what() << "\n";
    }
    std::cout << volumen << "\n";
}
"#,
        test_cases: &[
            case("sin fallo", "7 0\n", "0\n7\n", true),
            case("con fallo", "5 1\n", "0\nfallo\n5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-make-unique",
        title: "Sin delete",
        difficulty: Difficulty::Easy,
        topic: "punteros inteligentes",
        level: 1,
        concepts: &["std::unique_ptr", "std::make_unique"],
        description_md: "El programa olvida liberar el objeto. Sustituye el puntero por un `std::unique_ptr`.",
        examples: &[example("21", "21\nliberado")],
        constraints: &[],
        hints: &["`auto s = std::make_unique<Sensor>(valor);`"],
        starter_code: r#"#include <iostream>
#include <memory>

struct Sensor {
    int valor;
    explicit Sensor(int v) : valor{v} {}
    ~Sensor() { std::cout << "liberado\n"; }
};

int main() {
    int valor = 0;
    std::cin >> valor;
    Sensor* s = new Sensor(valor);
    std::cout << s->valor << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>

struct Sensor {
    int valor;
    explicit Sensor(int v) : valor{v} {}
    ~Sensor() { std::cout << "liberado\n"; }
};

int main() {
    int valor = 0;
    std::cin >> valor;
    auto s = std::make_unique<Sensor>(valor);
    std::cout << s->valor << "\n";
}
"#,
        test_cases: &[
            case("uno", "21\n", "21\nliberado\n", true),
            case("otro", "-3\n", "-3\nliberado\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-ciclo",
        title: "El ciclo que no se libera",
        difficulty: Difficulty::Medium,
        topic: "punteros inteligentes",
        level: 2,
        concepts: &["std::weak_ptr", "std::shared_ptr"],
        description_md: "`Equipo` y `Persona` se apuntan mutuamente con `shared_ptr`, así que nunca se destruyen. Rompe el ciclo.",
        examples: &[example("rojo ana leo", "rojo\nana fuera\nleo fuera")],
        constraints: &[],
        hints: &[
            "El equipo es el dueño de las personas; la persona solo mira a su equipo.",
            "Un `std::weak_ptr` se usa con `lock()`.",
        ],
        starter_code: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

struct Equipo;

struct Persona {
    std::string nombre;
    std::shared_ptr<Equipo> equipo;
    ~Persona() { std::cout << nombre << " fuera\n"; }
};

struct Equipo {
    std::string nombre;
    std::vector<std::shared_ptr<Persona>> personas;
};

int main() {
    auto equipo = std::make_shared<Equipo>();
    std::cin >> equipo->nombre;
    for (std::string nombre; std::cin >> nombre;) {
        auto p = std::make_shared<Persona>();
        p->nombre = nombre;
        p->equipo = equipo;
        equipo->personas.push_back(p);
    }
    std::cout << equipo->personas[0]->equipo->nombre << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

struct Equipo;

struct Persona {
    std::string nombre;
    std::weak_ptr<Equipo> equipo;
    ~Persona() { std::cout << nombre << " fuera\n"; }
};

struct Equipo {
    std::string nombre;
    std::vector<std::shared_ptr<Persona>> personas;
};

int main() {
    auto equipo = std::make_shared<Equipo>();
    std::cin >> equipo->nombre;
    for (std::string nombre; std::cin >> nombre;) {
        auto p = std::make_shared<Persona>();
        p->nombre = nombre;
        p->equipo = equipo;
        equipo->personas.push_back(p);
    }
    std::cout << equipo->personas[0]->equipo.lock()->nombre << "\n";
}
"#,
        test_cases: &[
            case(
                "dos",
                "rojo ana leo\n",
                "rojo\nana fuera\nleo fuera\n",
                true,
            ),
            case("una", "azul eva\n", "azul\neva fuera\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-arbol",
        title: "Un árbol binario",
        difficulty: Difficulty::Hard,
        topic: "punteros inteligentes",
        level: 3,
        concepts: &["std::unique_ptr", "recursividad"],
        description_md: "Completa `insertar`: los valores menores van a la izquierda y los demás, a la derecha. El recorrido los escribirá ordenados.",
        examples: &[example("5 2 8 1 9", "1 2 5 8 9")],
        constraints: &[],
        hints: &[
            "Recibe el puntero por referencia para poder crear el nodo.",
            "Si está vacío, `nodo = std::make_unique<Nodo>(valor)`; si no, insértalo en el lado que toque.",
        ],
        starter_code: r#"#include <iostream>
#include <memory>

struct Nodo {
    int valor;
    std::unique_ptr<Nodo> izquierda;
    std::unique_ptr<Nodo> derecha;
    explicit Nodo(int v) : valor{v} {}
};

void insertar(std::unique_ptr<Nodo>& nodo, int valor) {
    if (!nodo) nodo = std::make_unique<Nodo>(valor);
}

void recorrer(const std::unique_ptr<Nodo>& nodo) {
    if (!nodo) return;
    recorrer(nodo->izquierda);
    std::cout << nodo->valor << " ";
    recorrer(nodo->derecha);
}

int main() {
    std::unique_ptr<Nodo> raiz;
    for (int x; std::cin >> x;) insertar(raiz, x);
    recorrer(raiz);
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>

struct Nodo {
    int valor;
    std::unique_ptr<Nodo> izquierda;
    std::unique_ptr<Nodo> derecha;
    explicit Nodo(int v) : valor{v} {}
};

void insertar(std::unique_ptr<Nodo>& nodo, int valor) {
    if (!nodo) {
        nodo = std::make_unique<Nodo>(valor);
    } else if (valor < nodo->valor) {
        insertar(nodo->izquierda, valor);
    } else {
        insertar(nodo->derecha, valor);
    }
}

void recorrer(const std::unique_ptr<Nodo>& nodo) {
    if (!nodo) return;
    recorrer(nodo->izquierda);
    std::cout << nodo->valor << " ";
    recorrer(nodo->derecha);
}

int main() {
    std::unique_ptr<Nodo> raiz;
    for (int x; std::cin >> x;) insertar(raiz, x);
    recorrer(raiz);
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("desordenados", "5 2 8 1 9\n", "1 2 5 8 9\n", true),
            case("repetidos", "3 3 1\n", "1 3 3\n", false),
            case("uno", "4\n", "4\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-mover-unico",
        title: "Cambiar de dueño",
        difficulty: Difficulty::Easy,
        topic: "movimiento",
        level: 1,
        concepts: &["std::move", "std::unique_ptr"],
        description_md: "El vector debe quedarse con cada caja, pero un `unique_ptr` no se puede copiar y ahora se guarda un puntero vacío. Mueve `caja` al vector.",
        examples: &[example("4 5 6", "4 5 6")],
        constraints: &[],
        hints: &["`cajas.push_back(std::move(caja));`"],
        starter_code: r#"#include <iostream>
#include <memory>
#include <vector>

int main() {
    std::vector<std::unique_ptr<int>> cajas;
    for (int x; std::cin >> x;) {
        auto caja = std::make_unique<int>(x);
        cajas.push_back(nullptr);
    }
    for (const auto& caja : cajas) std::cout << (caja ? *caja : 0) << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>
#include <vector>

int main() {
    std::vector<std::unique_ptr<int>> cajas;
    for (int x; std::cin >> x;) {
        auto caja = std::make_unique<int>(x);
        cajas.push_back(std::move(caja));
    }
    for (const auto& caja : cajas) std::cout << (caja ? *caja : 0) << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("tres", "4 5 6\n", "4 5 6\n", true),
            case("uno", "1\n", "1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-contar-copias",
        title: "Ni una copia",
        difficulty: Difficulty::Medium,
        topic: "movimiento",
        level: 2,
        concepts: &["copia", "std::move"],
        description_md: "`Texto` cuenta sus copias. Haz que `Nota` guarde lo que recibe sin copiarlo.",
        examples: &[example("hola", "hola copias: 0")],
        constraints: &[],
        hints: &[
            "El constructor ya recibe el valor: solo falta moverlo al campo.",
            "`: texto_{std::move(texto)}`",
        ],
        starter_code: r#"#include <iostream>
#include <string>
#include <utility>

int copias = 0;

struct Texto {
    std::string valor;
    explicit Texto(std::string v) : valor{std::move(v)} {}
    Texto(const Texto& otro) : valor{otro.valor} { ++copias; }
    Texto(Texto&&) noexcept = default;
};

class Nota {
public:
    explicit Nota(Texto texto) : texto_{texto} {}
    const std::string& valor() const { return texto_.valor; }

private:
    Texto texto_;
};

int main() {
    std::string palabra;
    std::cin >> palabra;
    Nota nota{Texto{palabra}};
    std::cout << nota.valor() << " copias: " << copias << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>
#include <utility>

int copias = 0;

struct Texto {
    std::string valor;
    explicit Texto(std::string v) : valor{std::move(v)} {}
    Texto(const Texto& otro) : valor{otro.valor} { ++copias; }
    Texto(Texto&&) noexcept = default;
};

class Nota {
public:
    explicit Nota(Texto texto) : texto_{std::move(texto)} {}
    const std::string& valor() const { return texto_.valor; }

private:
    Texto texto_;
};

int main() {
    std::string palabra;
    std::cin >> palabra;
    Nota nota{Texto{palabra}};
    std::cout << nota.valor() << " copias: " << copias << "\n";
}
"#,
        test_cases: &[
            case("hola", "hola\n", "hola copias: 0\n", true),
            case("otra", "movimiento\n", "movimiento copias: 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-suma-vectores",
        title: "Sumar vectores",
        difficulty: Difficulty::Easy,
        topic: "operadores",
        level: 1,
        concepts: &["operator+"],
        description_md: "Define `operator+` para que `a + b` sume las coordenadas.",
        examples: &[example("1 2 3 4", "4 6")],
        constraints: &[],
        hints: &["Es una función normal que se llama `operator+` y devuelve un `Vector2`."],
        starter_code: r#"#include <iostream>

struct Vector2 {
    int x = 0;
    int y = 0;
};

Vector2 operator+(const Vector2& a, const Vector2& b) {
    return a;
}

int main() {
    Vector2 a;
    Vector2 b;
    std::cin >> a.x >> a.y >> b.x >> b.y;
    Vector2 c = a + b;
    std::cout << c.x << " " << c.y << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

struct Vector2 {
    int x = 0;
    int y = 0;
};

Vector2 operator+(const Vector2& a, const Vector2& b) {
    return {a.x + b.x, a.y + b.y};
}

int main() {
    Vector2 a;
    Vector2 b;
    std::cin >> a.x >> a.y >> b.x >> b.y;
    Vector2 c = a + b;
    std::cout << c.x << " " << c.y << "\n";
}
"#,
        test_cases: &[
            case("positivos", "1 2 3 4\n", "4 6\n", true),
            case("negativos", "-1 5 1 -5\n", "0 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-fraccion",
        title: "Fracciones",
        difficulty: Difficulty::Hard,
        topic: "operadores",
        level: 3,
        concepts: &["operator<<", "operator==", "std::gcd"],
        description_md: "Completa el producto y el operador `<<`. Una fracción se escribe `2/3`, siempre simplificada; si el denominador es 1, solo el numerador. La entrada son dos fracciones como cuatro números positivos.",
        examples: &[example("2 3 3 4", "1/2")],
        constraints: &[],
        hints: &[
            "`std::gcd`, de `<numeric>`, da el máximo común divisor.",
            "Simplifica en el constructor y no tendrás que recordarlo en cada operación.",
            "`operator<<` devuelve el flujo que recibe.",
        ],
        starter_code: r#"#include <iostream>
#include <numeric>

class Fraccion {
public:
    Fraccion(int n, int d) : n_{n}, d_{d} {}

    Fraccion operator*(const Fraccion& otra) const {
        return otra;
    }

    friend std::ostream& operator<<(std::ostream& salida, const Fraccion& f) {
        return salida << f.n_ << "/" << f.d_;
    }

private:
    int n_;
    int d_;
};

int main() {
    int a = 0;
    int b = 0;
    int c = 0;
    int d = 0;
    std::cin >> a >> b >> c >> d;
    std::cout << Fraccion{a, b} * Fraccion{c, d} << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <numeric>

class Fraccion {
public:
    Fraccion(int n, int d) : n_{n / std::gcd(n, d)}, d_{d / std::gcd(n, d)} {}

    Fraccion operator*(const Fraccion& otra) const {
        return {n_ * otra.n_, d_ * otra.d_};
    }

    friend std::ostream& operator<<(std::ostream& salida, const Fraccion& f) {
        salida << f.n_;
        if (f.d_ != 1) salida << "/" << f.d_;
        return salida;
    }

private:
    int n_;
    int d_;
};

int main() {
    int a = 0;
    int b = 0;
    int c = 0;
    int d = 0;
    std::cin >> a >> b >> c >> d;
    std::cout << Fraccion{a, b} * Fraccion{c, d} << "\n";
}
"#,
        test_cases: &[
            case("simplifica", "2 3 3 4\n", "1/2\n", true),
            case("entera", "4 2 3 2\n", "3\n", false),
            case("primos", "1 3 2 5\n", "2/15\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-animales",
        title: "Cada uno con su voz",
        difficulty: Difficulty::Easy,
        topic: "herencia",
        level: 1,
        concepts: &["virtual", "override"],
        description_md: "Todos dicen `...` porque el método de la base no es virtual. Arréglalo y define el sonido de `Gato`, `miau`.",
        examples: &[example("perro gato", "guau\nmiau")],
        constraints: &[],
        hints: &["Pon `virtual` en `Animal::sonido` y `override` en las hijas."],
        starter_code: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

struct Animal {
    virtual ~Animal() = default;
    std::string sonido() const { return "..."; }
};

struct Perro : Animal {
    std::string sonido() const { return "guau"; }
};

struct Gato : Animal {
    // TODO
};

int main() {
    std::vector<std::unique_ptr<Animal>> animales;
    for (std::string tipo; std::cin >> tipo;) {
        if (tipo == "perro") animales.push_back(std::make_unique<Perro>());
        if (tipo == "gato") animales.push_back(std::make_unique<Gato>());
    }
    for (const auto& a : animales) std::cout << a->sonido() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

struct Animal {
    virtual ~Animal() = default;
    virtual std::string sonido() const { return "..."; }
};

struct Perro : Animal {
    std::string sonido() const override { return "guau"; }
};

struct Gato : Animal {
    std::string sonido() const override { return "miau"; }
};

int main() {
    std::vector<std::unique_ptr<Animal>> animales;
    for (std::string tipo; std::cin >> tipo;) {
        if (tipo == "perro") animales.push_back(std::make_unique<Perro>());
        if (tipo == "gato") animales.push_back(std::make_unique<Gato>());
    }
    for (const auto& a : animales) std::cout << a->sonido() << "\n";
}
"#,
        test_cases: &[
            case("los dos", "perro gato\n", "guau\nmiau\n", true),
            case("tres", "gato gato perro\n", "miau\nmiau\nguau\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-figuras",
        title: "Figuras abstractas",
        difficulty: Difficulty::Medium,
        topic: "herencia",
        level: 2,
        concepts: &["método puro", "clase abstracta"],
        description_md: "Define `Rectangulo` y `Triangulo` como hijas de `Figura` y completa la creación. La entrada son líneas `rect ancho alto` o `tri base altura`; se escribe el área total.",
        examples: &[example("rect 2 3\ntri 4 5", "16")],
        constraints: &[],
        hints: &[
            "El área de un triángulo es base × altura / 2.",
            "`figuras.push_back(std::make_unique<Rectangulo>(a, b));`",
        ],
        starter_code: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

class Figura {
public:
    virtual ~Figura() = default;
    virtual double area() const = 0;
};

// TODO: Rectangulo y Triangulo

int main() {
    std::vector<std::unique_ptr<Figura>> figuras;
    std::string tipo;
    double a = 0;
    double b = 0;
    while (std::cin >> tipo >> a >> b) {
        // TODO: crea la figura que toque
    }
    double total = 0;
    for (const auto& f : figuras) total += f->area();
    std::cout << total << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <memory>
#include <string>
#include <vector>

class Figura {
public:
    virtual ~Figura() = default;
    virtual double area() const = 0;
};

class Rectangulo : public Figura {
public:
    Rectangulo(double ancho, double alto) : ancho_{ancho}, alto_{alto} {}
    double area() const override { return ancho_ * alto_; }

private:
    double ancho_;
    double alto_;
};

class Triangulo : public Figura {
public:
    Triangulo(double base, double altura) : base_{base}, altura_{altura} {}
    double area() const override { return base_ * altura_ / 2; }

private:
    double base_;
    double altura_;
};

int main() {
    std::vector<std::unique_ptr<Figura>> figuras;
    std::string tipo;
    double a = 0;
    double b = 0;
    while (std::cin >> tipo >> a >> b) {
        if (tipo == "rect") figuras.push_back(std::make_unique<Rectangulo>(a, b));
        if (tipo == "tri") figuras.push_back(std::make_unique<Triangulo>(a, b));
    }
    double total = 0;
    for (const auto& f : figuras) total += f->area();
    std::cout << total << "\n";
}
"#,
        test_cases: &[
            case("los dos", "rect 2 3\ntri 4 5\n", "16\n", true),
            case("uno", "tri 3 3\n", "4.5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-contar-palabras",
        title: "Contar palabras",
        difficulty: Difficulty::Easy,
        topic: "contenedores",
        level: 1,
        concepts: &["std::map"],
        description_md: "Escribe cada palabra de la entrada y cuántas veces aparece, en orden alfabético: `gato 2`.",
        examples: &[example("gato perro gato", "gato 2\nperro 1")],
        constraints: &[],
        hints: &[
            "`++veces[palabra]` crea la clave con 0 si no existía.",
            "`std::map` ya las guarda ordenadas.",
        ],
        starter_code: r#"#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> veces;
    for (std::string palabra; std::cin >> palabra;) {
        veces[palabra] = 1;
    }
    for (const auto& [palabra, n] : veces) std::cout << palabra << " " << n << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> veces;
    for (std::string palabra; std::cin >> palabra;) {
        ++veces[palabra];
    }
    for (const auto& [palabra, n] : veces) std::cout << palabra << " " << n << "\n";
}
"#,
        test_cases: &[
            case("repetidas", "gato perro gato\n", "gato 2\nperro 1\n", true),
            case("una", "hola\n", "hola 1\n", false),
            case("varias", "b a b a b\n", "a 2\nb 3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-sin-crear",
        title: "Consultar sin crear",
        difficulty: Difficulty::Medium,
        topic: "contenedores",
        level: 2,
        concepts: &["find", "contains"],
        description_md: "Tras consultar varios nombres, el mapa debe seguir teniendo solo los tres del principio. Escribe el stock de cada uno o `no hay`, y al final el tamaño del mapa.",
        examples: &[example("silla sofa cama", "4\nno hay\n0\n3")],
        constraints: &[],
        hints: &[
            "`stock[nombre]` crea la clave si no existe.",
            "Usa `find` o `contains` con `at`.",
        ],
        starter_code: r#"#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> stock{{"mesa", 1}, {"silla", 4}, {"cama", 0}};
    for (std::string nombre; std::cin >> nombre;) {
        std::cout << stock[nombre] << "\n";
    }
    std::cout << stock.size() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> stock{{"mesa", 1}, {"silla", 4}, {"cama", 0}};
    for (std::string nombre; std::cin >> nombre;) {
        if (auto it = stock.find(nombre); it != stock.end()) {
            std::cout << it->second << "\n";
        } else {
            std::cout << "no hay\n";
        }
    }
    std::cout << stock.size() << "\n";
}
"#,
        test_cases: &[
            case("mezcla", "silla sofa cama\n", "4\nno hay\n0\n3\n", true),
            case("ninguno", "lampara\n", "no hay\n3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-parentesis",
        title: "Paréntesis equilibrados",
        difficulty: Difficulty::Medium,
        topic: "contenedores",
        level: 2,
        concepts: &["std::stack"],
        description_md: "Lee una línea y escribe `si` si sus `()`, `[]` y `{}` están bien emparejados, o `no`.",
        examples: &[example("(a[b)c]", "no")],
        constraints: &[],
        hints: &[
            "Al abrir, apila. Al cerrar, el último abierto debe ser su pareja.",
            "Al terminar, la pila debe estar vacía. Comprueba `empty()` antes de `top()`.",
        ],
        starter_code: r#"#include <iostream>
#include <stack>
#include <string>

bool equilibrada(const std::string& linea) {
    return !linea.empty();
}

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::cout << (equilibrada(linea) ? "si" : "no") << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <stack>
#include <string>

bool equilibrada(const std::string& linea) {
    std::stack<char> abiertos;
    for (char c : linea) {
        if (c == '(') abiertos.push(')');
        if (c == '[') abiertos.push(']');
        if (c == '{') abiertos.push('}');
        if (c == ')' || c == ']' || c == '}') {
            if (abiertos.empty() || abiertos.top() != c) return false;
            abiertos.pop();
        }
    }
    return abiertos.empty();
}

int main() {
    std::string linea;
    std::getline(std::cin, linea);
    std::cout << (equilibrada(linea) ? "si" : "no") << "\n";
}
"#,
        test_cases: &[
            case("cruzados", "(a[b)c]\n", "no\n", true),
            case("bien", "f(x[1], {2})\n", "si\n", false),
            case("sin cerrar", "((a)\n", "no\n", false),
            case("sin abrir", "a)\n", "no\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-posicion",
        title: "¿En qué posición está?",
        difficulty: Difficulty::Easy,
        topic: "iteradores",
        level: 1,
        concepts: &["std::find", "end"],
        description_md: "Lee un número buscado y una lista. Escribe su posición, desde 0, o `no está`.",
        examples: &[example("9 1 2 3", "no está")],
        constraints: &[],
        hints: &[
            "`std::find` devuelve `end()` si no lo encuentra.",
            "La posición es `it - datos.begin()`.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    int buscado = 0;
    std::cin >> buscado;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto it = std::find(datos.begin(), datos.end(), buscado);
    std::cout << it - datos.begin() << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    int buscado = 0;
    std::cin >> buscado;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto it = std::find(datos.begin(), datos.end(), buscado);
    if (it == datos.end()) {
        std::cout << "no está\n";
    } else {
        std::cout << it - datos.begin() << "\n";
    }
}
"#,
        test_cases: &[
            case("no está", "9 1 2 3\n", "no está\n", true),
            case("está", "3 1 2 3\n", "2\n", false),
            case("primero", "1 1 1\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-ordenar-parte",
        title: "Ordenar solo una parte",
        difficulty: Difficulty::Medium,
        topic: "iteradores",
        level: 2,
        concepts: &["rango", "std::sort"],
        description_md: "Lee `k` y una lista. Ordena de menor a mayor solo los `k` primeros elementos y deja el resto igual. `k` puede ser mayor que la lista.",
        examples: &[example("3 5 4 3 2 1", "3 4 5 2 1")],
        constraints: &[],
        hints: &[
            "El rango es `[begin, begin + k)`.",
            "Limita `k` con `std::min`: pasar de `end()` es un error.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    long k = 0;
    std::cin >> k;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    std::sort(datos.begin(), datos.end());
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    long k = 0;
    std::cin >> k;
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    k = std::min(k, std::ssize(datos));
    std::sort(datos.begin(), datos.begin() + k);
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("tres", "3 5 4 3 2 1\n", "3 4 5 2 1\n", true),
            case("de más", "10 3 1 2\n", "1 2 3\n", false),
            case("cero", "0 2 1\n", "2 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-por-longitud",
        title: "Ordenar con una lambda",
        difficulty: Difficulty::Easy,
        topic: "lambdas",
        level: 1,
        concepts: &["std::sort", "comparador"],
        description_md: "Ordena las palabras de más corta a más larga. A igual longitud, por orden alfabético.",
        examples: &[example("elefante sol gato ala", "ala sol gato elefante")],
        constraints: &[],
        hints: &[
            "La lambda devuelve `true` si `a` va antes que `b`.",
            "Compara primero los tamaños y, si son iguales, los textos.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> v;
    for (std::string s; std::cin >> s;) v.push_back(s);
    std::sort(v.begin(), v.end(), [](const std::string& a, const std::string& b) {
        return a < b;
    });
    for (const auto& s : v) std::cout << s << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> v;
    for (std::string s; std::cin >> s;) v.push_back(s);
    std::sort(v.begin(), v.end(), [](const std::string& a, const std::string& b) {
        if (a.size() != b.size()) return a.size() < b.size();
        return a < b;
    });
    for (const auto& s : v) std::cout << s << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case(
                "variadas",
                "elefante sol gato ala\n",
                "ala sol gato elefante\n",
                true,
            ),
            case("iguales", "c b a\n", "a b c\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-captura",
        title: "Capturar un límite",
        difficulty: Difficulty::Easy,
        topic: "lambdas",
        level: 1,
        concepts: &["captura", "std::count_if"],
        description_md: "Lee un límite y una lista, y escribe cuántos números lo superan.",
        examples: &[example("5 1 9 5 8", "2")],
        constraints: &[],
        hints: &["La lambda necesita `limite`: ponlo entre los corchetes."],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    int limite = 0;
    std::cin >> limite;
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    auto supera = [](int x) { return x > 0; };
    std::cout << std::count_if(v.begin(), v.end(), supera) << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    int limite = 0;
    std::cin >> limite;
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    auto supera = [limite](int x) { return x > limite; };
    std::cout << std::count_if(v.begin(), v.end(), supera) << "\n";
}
"#,
        test_cases: &[
            case("dos", "5 1 9 5 8\n", "2\n", true),
            case("ninguno", "100 1 2\n", "0\n", false),
            case("negativo", "-3 -5 -2 0\n", "2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-fabrica",
        title: "Funciones que crean funciones",
        difficulty: Difficulty::Medium,
        topic: "lambdas",
        level: 2,
        concepts: &["std::function", "captura por copia"],
        description_md: "`multiplicador(n)` devuelve una función que multiplica por `n`. Ahora captura por referencia un parámetro que deja de existir. Arréglalo.",
        examples: &[example("3 7", "21 70")],
        constraints: &[],
        hints: &["La lambda sobrevive a la función: captura por copia."],
        starter_code: r#"#include <functional>
#include <iostream>

std::function<int(int)> multiplicador(int n) {
    return [&](int x) { return x * n; };
}

int main() {
    int n = 0;
    int x = 0;
    std::cin >> n >> x;
    auto f = multiplicador(n);
    auto g = multiplicador(10);
    std::cout << f(x) << " " << g(x) << "\n";
}
"#,
        reference_solution: r#"#include <functional>
#include <iostream>

std::function<int(int)> multiplicador(int n) {
    return [n](int x) { return x * n; };
}

int main() {
    int n = 0;
    int x = 0;
    std::cin >> n >> x;
    auto f = multiplicador(n);
    auto g = multiplicador(10);
    std::cout << f(x) << " " << g(x) << "\n";
}
"#,
        test_cases: &[
            case("triple", "3 7\n", "21 70\n", true),
            case("cero", "0 5\n", "0 50\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-suma-decimales",
        title: "La suma que pierde decimales",
        difficulty: Difficulty::Easy,
        topic: "algoritmos",
        level: 1,
        concepts: &["std::accumulate"],
        description_md: "La suma de los precios sale sin decimales. Corrígela.",
        examples: &[example("1.5 2.5 0.25", "4.25")],
        constraints: &[],
        hints: &["El tipo del valor inicial decide el del resultado: `0.0`."],
        starter_code: r#"#include <iostream>
#include <numeric>
#include <vector>

int main() {
    std::vector<double> precios;
    for (double x; std::cin >> x;) precios.push_back(x);
    std::cout << std::accumulate(precios.begin(), precios.end(), 0) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <numeric>
#include <vector>

int main() {
    std::vector<double> precios;
    for (double x; std::cin >> x;) precios.push_back(x);
    std::cout << std::accumulate(precios.begin(), precios.end(), 0.0) << "\n";
}
"#,
        test_cases: &[
            case("medios", "1.5 2.5 0.25\n", "4.25\n", true),
            case("enteros con uno", "1 2 3.5\n", "6.5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-unicos",
        title: "Únicos y ordenados",
        difficulty: Difficulty::Medium,
        topic: "algoritmos",
        level: 2,
        concepts: &["std::sort", "std::unique"],
        description_md: "Escribe los números de la entrada ordenados y sin repetir, usando `std::sort` y `std::unique`.",
        examples: &[example("3 1 3 2 1", "1 2 3")],
        constraints: &[],
        hints: &[
            "`unique` solo quita los repetidos que van seguidos.",
            "No borra: devuelve dónde acaban los buenos. Completa con `erase`.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    std::unique(v.begin(), v.end());
    for (int x : v) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    std::sort(v.begin(), v.end());
    v.erase(std::unique(v.begin(), v.end()), v.end());
    for (int x : v) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("repetidos", "3 1 3 2 1\n", "1 2 3\n", true),
            case("todos iguales", "5 5 5\n", "5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-clasificacion",
        title: "Una clasificación",
        difficulty: Difficulty::Medium,
        topic: "algoritmos",
        level: 2,
        concepts: &["std::tie", "varios criterios"],
        description_md: "La entrada son pares de nombre y puntos. Escríbelos de más a menos puntos y, en los empates, por nombre.",
        examples: &[example("leo 7 ana 9 eva 7", "ana 9\neva 7\nleo 7")],
        constraints: &[],
        hints: &[
            "En el criterio descendente, cambia de lado `a` y `b`.",
            "`std::tie(b.puntos, a.nombre) < std::tie(a.puntos, b.nombre)`.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <string>
#include <tuple>
#include <vector>

struct Jugador {
    std::string nombre;
    int puntos = 0;
};

int main() {
    std::vector<Jugador> v;
    for (Jugador j; std::cin >> j.nombre >> j.puntos;) v.push_back(j);
    std::sort(v.begin(), v.end(), [](const Jugador& a, const Jugador& b) {
        return a.puntos < b.puntos;
    });
    for (const auto& j : v) std::cout << j.nombre << " " << j.puntos << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <string>
#include <tuple>
#include <vector>

struct Jugador {
    std::string nombre;
    int puntos = 0;
};

int main() {
    std::vector<Jugador> v;
    for (Jugador j; std::cin >> j.nombre >> j.puntos;) v.push_back(j);
    std::sort(v.begin(), v.end(), [](const Jugador& a, const Jugador& b) {
        return std::tie(b.puntos, a.nombre) < std::tie(a.puntos, b.nombre);
    });
    for (const auto& j : v) std::cout << j.nombre << " " << j.puntos << "\n";
}
"#,
        test_cases: &[
            case(
                "empate",
                "leo 7 ana 9 eva 7\n",
                "ana 9\neva 7\nleo 7\n",
                true,
            ),
            case("todos iguales", "c 1 b 1 a 1\n", "a 1\nb 1\nc 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-vista-pares",
        title: "Filtrar y transformar",
        difficulty: Difficulty::Easy,
        topic: "ranges",
        level: 1,
        concepts: &["views::filter", "views::transform"],
        description_md: "Escribe el cuadrado de los números pares, con vistas encadenadas.",
        examples: &[example("1 2 3 4", "4 16")],
        constraints: &[],
        hints: &["`datos | std::views::filter(…) | std::views::transform(…)`."],
        starter_code: r#"#include <iostream>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto vista = datos | std::views::filter([](int x) { return x % 2 == 0; });
    for (int x : vista) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    auto vista = datos | std::views::filter([](int x) { return x % 2 == 0; })
                       | std::views::transform([](int x) { return x * x; });
    for (int x : vista) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("mezcla", "1 2 3 4\n", "4 16\n", true),
            case("negativos", "-6 5 0\n", "36 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-proyeccion",
        title: "Ordenar por un campo",
        difficulty: Difficulty::Medium,
        topic: "ranges",
        level: 2,
        concepts: &["std::ranges::sort", "proyección"],
        description_md: "Ordena los libros por año, del más reciente al más antiguo, con `std::ranges::sort` y una proyección. La entrada son pares de título y año, sin años repetidos.",
        examples: &[example(
            "Rayuela 1963 Ficciones 1944 Aura 1962",
            "Rayuela 1963\nAura 1962\nFicciones 1944",
        )],
        constraints: &[],
        hints: &["`std::ranges::sort(libros, std::greater{}, &Libro::anio);`"],
        starter_code: r#"#include <algorithm>
#include <functional>
#include <iostream>
#include <string>
#include <vector>

struct Libro {
    std::string titulo;
    int anio = 0;
};

int main() {
    std::vector<Libro> libros;
    for (Libro l; std::cin >> l.titulo >> l.anio;) libros.push_back(l);
    // TODO: ordena
    for (const auto& l : libros) std::cout << l.titulo << " " << l.anio << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <functional>
#include <iostream>
#include <string>
#include <vector>

struct Libro {
    std::string titulo;
    int anio = 0;
};

int main() {
    std::vector<Libro> libros;
    for (Libro l; std::cin >> l.titulo >> l.anio;) libros.push_back(l);
    std::ranges::sort(libros, std::greater{}, &Libro::anio);
    for (const auto& l : libros) std::cout << l.titulo << " " << l.anio << "\n";
}
"#,
        test_cases: &[
            case(
                "tres",
                "Rayuela 1963 Ficciones 1944 Aura 1962\n",
                "Rayuela 1963\nAura 1962\nFicciones 1944\n",
                true,
            ),
            case("dos", "A 2000 B 2010\n", "B 2010\nA 2000\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-optional",
        title: "Un número, o nada",
        difficulty: Difficulty::Easy,
        topic: "tipos de vocabulario",
        level: 1,
        concepts: &["std::optional"],
        description_md: "`primer_negativo` devuelve 0 si no hay ninguno, y eso se confunde con un resultado. Haz que devuelva un `std::optional<int>`, vacío en ese caso.",
        examples: &[example("1 2 3", "ninguno")],
        constraints: &[],
        hints: &["`return std::nullopt;` indica que no hay valor."],
        starter_code: r#"#include <iostream>
#include <optional>
#include <vector>

std::optional<int> primer_negativo(const std::vector<int>& v) {
    for (int x : v) {
        if (x < 0) return x;
    }
    return 0;
}

int main() {
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    if (auto n = primer_negativo(v)) {
        std::cout << *n << "\n";
    } else {
        std::cout << "ninguno\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <optional>
#include <vector>

std::optional<int> primer_negativo(const std::vector<int>& v) {
    for (int x : v) {
        if (x < 0) return x;
    }
    return std::nullopt;
}

int main() {
    std::vector<int> v;
    for (int x; std::cin >> x;) v.push_back(x);
    if (auto n = primer_negativo(v)) {
        std::cout << *n << "\n";
    } else {
        std::cout << "ninguno\n";
    }
}
"#,
        test_cases: &[
            case("no hay", "1 2 3\n", "ninguno\n", true),
            case("hay", "4 -2 -9\n", "-2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-variant",
        title: "Un pago de varios tipos",
        difficulty: Difficulty::Medium,
        topic: "tipos de vocabulario",
        level: 2,
        concepts: &["std::variant", "std::get_if"],
        description_md: "Un `Pago` es `Efectivo`, con el importe entregado, o `Tarjeta`, con su comisión en porcentaje. Completa `total`: en efectivo es el precio; con tarjeta, el precio más la comisión.",
        examples: &[example("100 tarjeta 2\n50 efectivo 60", "102\n50")],
        constraints: &[],
        hints: &["`std::get_if<Tarjeta>(&pago)` da un puntero, o `nullptr` si es de otro tipo."],
        starter_code: r#"#include <iostream>
#include <string>
#include <variant>

struct Efectivo { double entregado = 0; };
struct Tarjeta { double comision = 0; };
using Pago = std::variant<Efectivo, Tarjeta>;

double total(double precio, const Pago& pago) {
    return precio;
}

int main() {
    double precio = 0;
    std::string tipo;
    double dato = 0;
    while (std::cin >> precio >> tipo >> dato) {
        Pago pago = tipo == "tarjeta" ? Pago{Tarjeta{dato}} : Pago{Efectivo{dato}};
        std::cout << total(precio, pago) << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>
#include <variant>

struct Efectivo { double entregado = 0; };
struct Tarjeta { double comision = 0; };
using Pago = std::variant<Efectivo, Tarjeta>;

double total(double precio, const Pago& pago) {
    if (const auto* tarjeta = std::get_if<Tarjeta>(&pago)) {
        return precio * (1 + tarjeta->comision / 100);
    }
    return precio;
}

int main() {
    double precio = 0;
    std::string tipo;
    double dato = 0;
    while (std::cin >> precio >> tipo >> dato) {
        Pago pago = tipo == "tarjeta" ? Pago{Tarjeta{dato}} : Pago{Efectivo{dato}};
        std::cout << total(precio, pago) << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "los dos",
                "100 tarjeta 2\n50 efectivo 60\n",
                "102\n50\n",
                true,
            ),
            case(
                "sin comisión",
                "80 tarjeta 0\n10 tarjeta 5\n",
                "80\n10.5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-plantilla-mayor",
        title: "El mayor de cualquier tipo",
        difficulty: Difficulty::Easy,
        topic: "plantillas",
        level: 1,
        concepts: &["template"],
        description_md: "`mayor` solo funciona con enteros. Conviértela en plantilla para que sirva con números decimales y textos.",
        examples: &[example("1.5 1.75 ana leo", "1.75 leo")],
        constraints: &[],
        hints: &["`template <typename T>` encima, y `T` en lugar de `int`."],
        starter_code: r#"#include <iostream>
#include <string>

int mayor(int a, int b) {
    return a < b ? b : a;
}
std::string mayor(const std::string&, const std::string&) { return "?"; }

int main() {
    double a = 0;
    double b = 0;
    std::string c;
    std::string d;
    std::cin >> a >> b >> c >> d;
    std::cout << mayor(a, b) << " " << mayor(c, d) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>

template <typename T>
T mayor(T a, T b) {
    return a < b ? b : a;
}

int main() {
    double a = 0;
    double b = 0;
    std::string c;
    std::string d;
    std::cin >> a >> b >> c >> d;
    std::cout << mayor(a, b) << " " << mayor(c, d) << "\n";
}
"#,
        test_cases: &[
            case("decimales", "1.5 1.75 ana leo\n", "1.75 leo\n", true),
            case("al revés", "9.5 2 z b\n", "9.5 z\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-cola-circular",
        title: "Los últimos N",
        difficulty: Difficulty::Hard,
        topic: "plantillas",
        level: 3,
        concepts: &["clase plantilla", "parámetro no tipo"],
        description_md: "Completa `Ultimos<T, N>`, que recuerda solo los `N` valores más recientes. `mostrar` los escribe del más antiguo al más nuevo.",
        examples: &[example("a b c d e", "c d e")],
        constraints: &[],
        hints: &[
            "Guarda en un `std::array<T, N>` y avanza la posición con `% N`.",
            "El más antiguo está en `(siguiente_ + N - cantidad_) % N`.",
        ],
        starter_code: r#"#include <array>
#include <iostream>
#include <string>

template <typename T, std::size_t N>
class Ultimos {
public:
    void agregar(const T& valor) {
        datos_[0] = valor;
        cantidad_ = 1;
    }

    void mostrar() const {
        std::cout << datos_[0] << "\n";
    }

private:
    std::array<T, N> datos_{};
    std::size_t siguiente_ = 0;
    std::size_t cantidad_ = 0;
};

int main() {
    Ultimos<std::string, 3> u;
    for (std::string s; std::cin >> s;) u.agregar(s);
    u.mostrar();
}
"#,
        reference_solution: r#"#include <array>
#include <iostream>
#include <string>

template <typename T, std::size_t N>
class Ultimos {
public:
    void agregar(const T& valor) {
        datos_[siguiente_] = valor;
        siguiente_ = (siguiente_ + 1) % N;
        if (cantidad_ < N) ++cantidad_;
    }

    void mostrar() const {
        for (std::size_t i = 0; i < cantidad_; ++i) {
            std::cout << datos_[(siguiente_ + N - cantidad_ + i) % N] << " ";
        }
        std::cout << "\n";
    }

private:
    std::array<T, N> datos_{};
    std::size_t siguiente_ = 0;
    std::size_t cantidad_ = 0;
};

int main() {
    Ultimos<std::string, 3> u;
    for (std::string s; std::cin >> s;) u.agregar(s);
    u.mostrar();
}
"#,
        test_cases: &[
            case("cinco", "a b c d e\n", "c d e\n", true),
            case("dos", "a b\n", "a b\n", false),
            case("tres", "x y z\n", "x y z\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-concepto-numero",
        title: "Entero o decimal",
        difficulty: Difficulty::Easy,
        topic: "conceptos",
        level: 1,
        concepts: &["std::integral", "std::floating_point"],
        description_md: "Escribe dos versiones de `mitad`: para enteros, la división entera seguida de `(entero)`; para decimales, el resultado exacto seguido de `(decimal)`.",
        examples: &[example("7 7", "3 (entero)\n3.5 (decimal)")],
        constraints: &[],
        hints: &["`void mitad(std::integral auto x)`."],
        starter_code: r#"#include <concepts>
#include <iostream>

void mitad(auto x) { std::cout << x / 2 << "\n"; }

int main() {
    int a = 0;
    double b = 0;
    std::cin >> a >> b;
    mitad(a);
    mitad(b);
}
"#,
        reference_solution: r#"#include <concepts>
#include <iostream>

void mitad(std::integral auto x) { std::cout << x / 2 << " (entero)\n"; }
void mitad(std::floating_point auto x) { std::cout << x / 2 << " (decimal)\n"; }

int main() {
    int a = 0;
    double b = 0;
    std::cin >> a >> b;
    mitad(a);
    mitad(b);
}
"#,
        test_cases: &[
            case("siete", "7 7\n", "3 (entero)\n3.5 (decimal)\n", true),
            case("otros", "10 0.5\n", "5 (entero)\n0.25 (decimal)\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-concepto-propio",
        title: "Todo lo que tiene área",
        difficulty: Difficulty::Medium,
        topic: "conceptos",
        level: 2,
        concepts: &["concept", "requires"],
        description_md: "Completa el concepto `ConArea` para que `describir` elija la versión buena: escribe `área N` si el tipo tiene un método `area()` convertible en `double`, y `sin área` si no.",
        examples: &[example("4", "área 16\nsin área")],
        constraints: &[],
        hints: &["`requires(const T& x) { { x.area() } -> std::convertible_to<double>; }`"],
        starter_code: r#"#include <concepts>
#include <iostream>

template <typename T>
concept ConArea = false;

struct Cuadrado {
    int lado = 0;
    int area() const { return lado * lado; }
};
struct Linea { int largo = 0; };

void describir(const auto&) { std::cout << "sin área\n"; }
void describir(const ConArea auto& x) { std::cout << "área " << x.area() << "\n"; }

int main() {
    int n = 0;
    std::cin >> n;
    describir(Cuadrado{n});
    describir(Linea{n});
}
"#,
        reference_solution: r#"#include <concepts>
#include <iostream>

template <typename T>
concept ConArea = requires(const T& x) {
    { x.area() } -> std::convertible_to<double>;
};

struct Cuadrado {
    int lado = 0;
    int area() const { return lado * lado; }
};
struct Linea { int largo = 0; };

void describir(const auto&) { std::cout << "sin área\n"; }
void describir(const ConArea auto& x) { std::cout << "área " << x.area() << "\n"; }

int main() {
    int n = 0;
    std::cin >> n;
    describir(Cuadrado{n});
    describir(Linea{n});
}
"#,
        test_cases: &[
            case("cuatro", "4\n", "área 16\nsin área\n", true),
            case("diez", "10\n", "área 100\nsin área\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-constexpr-potencia",
        title: "Una potencia al compilar",
        difficulty: Difficulty::Easy,
        topic: "constexpr",
        level: 1,
        concepts: &["constexpr", "static_assert"],
        description_md: "Completa `potencia` para que calcule `base` elevado a `exponente` (0 o más). El `static_assert`, que ahora está comentado, comprobará tu función al compilar: quítale las barras.",
        examples: &[example("3 4", "81")],
        constraints: &[],
        hints: &["Un bucle normal vale dentro de una función `constexpr`."],
        starter_code: r#"#include <iostream>

constexpr long long potencia(long long base, int exponente) {
    return base;
}

// static_assert(potencia(2, 10) == 1024);

int main() {
    long long base = 0;
    int exponente = 0;
    std::cin >> base >> exponente;
    std::cout << potencia(base, exponente) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

constexpr long long potencia(long long base, int exponente) {
    long long r = 1;
    for (int i = 0; i < exponente; ++i) r *= base;
    return r;
}

static_assert(potencia(2, 10) == 1024);

int main() {
    long long base = 0;
    int exponente = 0;
    std::cin >> base >> exponente;
    std::cout << potencia(base, exponente) << "\n";
}
"#,
        test_cases: &[
            case("tres al cuarto", "3 4\n", "81\n", true),
            case("exponente cero", "9 0\n", "1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-if-constexpr",
        title: "Una función para textos y números",
        difficulty: Difficulty::Medium,
        topic: "constexpr",
        level: 2,
        concepts: &["if constexpr"],
        description_md: "Completa `longitud`: de un texto devuelve su tamaño y de un entero, su número de cifras (los negativos, sin el signo; el 0 tiene una).",
        examples: &[example("hola 12345", "4 5")],
        constraints: &[],
        hints: &[
            "Con un `if` normal no compila: `x.size()` no existe en un `int`.",
            "`if constexpr (std::integral<T>)`.",
        ],
        starter_code: r#"#include <concepts>
#include <iostream>
#include <string>

template <typename T>
int longitud(const T& x) {
    return 0;
}

int main() {
    std::string texto;
    int numero = 0;
    std::cin >> texto >> numero;
    std::cout << longitud(texto) << " " << longitud(numero) << "\n";
}
"#,
        reference_solution: r#"#include <concepts>
#include <iostream>
#include <string>

template <typename T>
int longitud(const T& x) {
    if constexpr (std::integral<T>) {
        int cifras = 1;
        for (T n = x / 10; n != 0; n /= 10) ++cifras;
        return cifras;
    } else {
        return static_cast<int>(x.size());
    }
}

int main() {
    std::string texto;
    int numero = 0;
    std::cin >> texto >> numero;
    std::cout << longitud(texto) << " " << longitud(numero) << "\n";
}
"#,
        test_cases: &[
            case("normal", "hola 12345\n", "4 5\n", true),
            case("negativo", "a -42\n", "1 2\n", false),
            case("cero", "abc 0\n", "3 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-dividir",
        title: "Lanzar y capturar",
        difficulty: Difficulty::Easy,
        topic: "excepciones",
        level: 1,
        concepts: &["throw", "catch"],
        description_md: r#"Haz que `dividir` lance `std::invalid_argument("división entre cero")` si `b` es 0. `main` ya la captura."#,
        examples: &[example("5 0", "error: división entre cero")],
        constraints: &[],
        hints: &[r#"`throw std::invalid_argument("…");`"#],
        starter_code: r#"#include <iostream>
#include <stdexcept>

int dividir(int a, int b) {
    if (b == 0) return 0;
    return a / b;
}

int main() {
    int a = 0;
    int b = 0;
    std::cin >> a >> b;
    try {
        std::cout << dividir(a, b) << "\n";
    } catch (const std::exception& e) {
        std::cout << "error: " << e.what() << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <stdexcept>

int dividir(int a, int b) {
    if (b == 0) throw std::invalid_argument("división entre cero");
    return a / b;
}

int main() {
    int a = 0;
    int b = 0;
    std::cin >> a >> b;
    try {
        std::cout << dividir(a, b) << "\n";
    } catch (const std::exception& e) {
        std::cout << "error: " << e.what() << "\n";
    }
}
"#,
        test_cases: &[
            case("cero", "5 0\n", "error: división entre cero\n", true),
            case("normal", "9 2\n", "4\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-edad-valida",
        title: "Convertir con cuidado",
        difficulty: Difficulty::Medium,
        topic: "excepciones",
        level: 2,
        concepts: &["std::stoi", "varios catch"],
        description_md: "Lee palabras y, para cada una, escribe la edad si es un número entre 0 y 120, `fuera de rango` si no lo es, o `no es un número`.",
        examples: &[example(
            "30 hola 200",
            "30\nno es un número\nfuera de rango",
        )],
        constraints: &[],
        hints: &[
            "`std::stoi` lanza `std::invalid_argument` si no hay número y `std::out_of_range` si no cabe en un `int`.",
            "Lanza tú también `std::out_of_range` si la edad no es válida: un solo `catch` sirve para los dos.",
        ],
        starter_code: r#"#include <iostream>
#include <stdexcept>
#include <string>

int main() {
    for (std::string texto; std::cin >> texto;) {
        std::cout << texto << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <stdexcept>
#include <string>

int main() {
    for (std::string texto; std::cin >> texto;) {
        try {
            int edad = std::stoi(texto);
            if (edad < 0 || edad > 120) throw std::out_of_range("edad");
            std::cout << edad << "\n";
        } catch (const std::invalid_argument&) {
            std::cout << "no es un número\n";
        } catch (const std::out_of_range&) {
            std::cout << "fuera de rango\n";
        }
    }
}
"#,
        test_cases: &[
            case(
                "los tres",
                "30 hola 200\n",
                "30\nno es un número\nfuera de rango\n",
                true,
            ),
            case("enorme", "99999999999 0\n", "fuera de rango\n0\n", false),
            case("negativa", "-1 120\n", "fuera de rango\n120\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-contar-lineas",
        title: "Líneas y palabras",
        difficulty: Difficulty::Easy,
        topic: "archivos",
        level: 1,
        concepts: &["std::getline", "flujo"],
        description_md: "Escribe cuántas líneas y cuántas palabras tiene la entrada: `2 5`. Completa `contar`, que serviría igual para un archivo.",
        examples: &[example("hola qué tal\nmuy bien", "2 5")],
        constraints: &[],
        hints: &["Lee línea a línea y separa cada una con `std::istringstream`."],
        starter_code: r#"#include <iostream>
#include <sstream>
#include <string>

struct Cuenta {
    int lineas = 0;
    int palabras = 0;
};

Cuenta contar(std::istream& entrada) {
    Cuenta c;
    for (std::string linea; std::getline(entrada, linea);) {
        ++c.lineas;
        ++c.palabras;
    }
    return c;
}

int main() {
    Cuenta c = contar(std::cin);
    std::cout << c.lineas << " " << c.palabras << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <sstream>
#include <string>

struct Cuenta {
    int lineas = 0;
    int palabras = 0;
};

Cuenta contar(std::istream& entrada) {
    Cuenta c;
    for (std::string linea; std::getline(entrada, linea);) {
        ++c.lineas;
        std::istringstream palabras(linea);
        for (std::string p; palabras >> p;) ++c.palabras;
    }
    return c;
}

int main() {
    Cuenta c = contar(std::cin);
    std::cout << c.lineas << " " << c.palabras << "\n";
}
"#,
        test_cases: &[
            case("dos", "hola qué tal\nmuy bien\n", "2 5\n", true),
            case("con vacía", "a\n\nb c d\n", "3 4\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-guardar-leer",
        title: "Escribir y volver a leer",
        difficulty: Difficulty::Medium,
        topic: "archivos",
        level: 2,
        concepts: &["std::ofstream", "std::ifstream"],
        description_md: "Guarda las palabras de la entrada en `datos.txt`, una por línea, y después lee el archivo y escríbelas numeradas: `1: ana`. Ahora no se lee nada, porque el archivo sigue abierto al leerlo y su contenido aún no se ha guardado.",
        examples: &[example("ana leo", "1: ana\n2: leo")],
        constraints: &[],
        hints: &["Encierra la escritura en un bloque `{ }` para que se cierre antes de leer."],
        starter_code: r#"#include <fstream>
#include <iostream>
#include <string>

int main() {
    std::ofstream salida("datos.txt");
    for (std::string s; std::cin >> s;) salida << s << "\n";

    std::ifstream entrada("datos.txt");
    int n = 0;
    for (std::string s; std::getline(entrada, s);) std::cout << ++n << ": " << s << "\n";
}
"#,
        reference_solution: r#"#include <fstream>
#include <iostream>
#include <string>

int main() {
    {
        std::ofstream salida("datos.txt");
        for (std::string s; std::cin >> s;) salida << s << "\n";
    }

    std::ifstream entrada("datos.txt");
    int n = 0;
    for (std::string s; std::getline(entrada, s);) std::cout << ++n << ": " << s << "\n";
}
"#,
        test_cases: &[
            case("dos", "ana leo\n", "1: ana\n2: leo\n", true),
            case("una", "eva\n", "1: eva\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-csv",
        title: "Sumar una columna de un CSV",
        difficulty: Difficulty::Medium,
        topic: "archivos",
        level: 2,
        concepts: &["std::getline", "std::stod"],
        description_md: "La entrada es un CSV con cabecera y las columnas `producto,unidades,precio`. Escribe el importe total. No hay comillas.",
        examples: &[example(
            "producto,unidades,precio\nsilla,2,120.5\nmesa,1,90",
            "331",
        )],
        constraints: &[],
        hints: &[
            "Descarta la primera línea con un `getline`.",
            "Separa cada línea con `std::getline(campos, texto, ',')` y convierte con `std::stod`.",
        ],
        starter_code: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string linea;
    double total = 0;
    while (std::getline(std::cin, linea)) ++total;
    std::cout << total << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string linea;
    double total = 0;
    std::getline(std::cin, linea);
    while (std::getline(std::cin, linea)) {
        std::istringstream campos(linea);
        std::string producto;
        std::string unidades;
        std::string precio;
        std::getline(campos, producto, ',');
        std::getline(campos, unidades, ',');
        std::getline(campos, precio, ',');
        total += std::stod(unidades) * std::stod(precio);
    }
    std::cout << total << "\n";
}
"#,
        test_cases: &[
            case(
                "dos",
                "producto,unidades,precio\nsilla,2,120.5\nmesa,1,90\n",
                "331\n",
                true,
            ),
            case(
                "con espacios",
                "producto,unidades,precio\nsilla de oficina,3,10\n",
                "30\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-namespace",
        title: "Dos funciones con el mismo nombre",
        difficulty: Difficulty::Easy,
        topic: "varios archivos",
        level: 1,
        concepts: &["namespace"],
        description_md: "Dos partes del programa necesitan una función `precio`. Coloca cada una en su espacio de nombres, `tienda` (suma el 21 %) y `almacen` (devuelve el coste), para que `main` pueda usar las dos.",
        examples: &[example("100", "100 121")],
        constraints: &[],
        hints: &["`namespace tienda { … }` y se llama con `tienda::precio`."],
        starter_code: r#"#include <iostream>

namespace tienda {
double precio(double coste) { return coste; }
}
namespace almacen = tienda;

int main() {
    double coste = 0;
    std::cin >> coste;
    std::cout << almacen::precio(coste) << " " << tienda::precio(coste) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

namespace tienda {
double precio(double coste) { return coste * 1.21; }
}

namespace almacen {
double precio(double coste) { return coste; }
}

int main() {
    double coste = 0;
    std::cin >> coste;
    std::cout << almacen::precio(coste) << " " << tienda::precio(coste) << "\n";
}
"#,
        test_cases: &[
            case("cien", "100\n", "100 121\n", true),
            case("doscientos", "200\n", "200 242\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-declaracion-previa",
        title: "Funciones que se llaman entre sí",
        difficulty: Difficulty::Medium,
        topic: "varios archivos",
        level: 2,
        concepts: &["declaración", "recursividad"],
        description_md: "`es_par` y `es_impar` se necesitan mutuamente: `n` es par si `n - 1` es impar. Escríbelas así, declarando antes lo que haga falta, sin usar `%`.",
        examples: &[example("7", "01")],
        constraints: &[],
        hints: &[
            "Una declaración es la cabecera de la función terminada en `;`.",
            "El caso que termina es `n == 0`.",
        ],
        starter_code: r#"#include <iostream>

bool es_par(int n) { return false; }
bool es_impar(int n) { return false; }

int main() {
    int n = 0;
    std::cin >> n;
    std::cout << es_par(n) << es_impar(n) << "\n";
}
"#,
        reference_solution: r#"#include <iostream>

bool es_impar(int n);

bool es_par(int n) { return n == 0 ? true : es_impar(n - 1); }
bool es_impar(int n) { return n == 0 ? false : es_par(n - 1); }

int main() {
    int n = 0;
    std::cin >> n;
    std::cout << es_par(n) << es_impar(n) << "\n";
}
"#,
        test_cases: &[
            case("siete", "7\n", "01\n", true),
            case("cero", "0\n", "10\n", false),
            case("cien", "100\n", "10\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-recompilar",
        title: "Qué hay que recompilar",
        difficulty: Difficulty::Medium,
        topic: "compilación",
        level: 2,
        concepts: &["dependencias", "std::set"],
        description_md: "Es lo que calcula CMake. La primera palabra es la cabecera que ha cambiado; cada línea siguiente es un `.cpp` seguido de las cabeceras que incluye. Escribe, en orden de aparición, los `.cpp` que hay que recompilar, o `nada`.",
        examples: &[example(
            "precio.h\nmain.cpp precio.h menu.h\nmenu.cpp menu.h\nprecio.cpp precio.h",
            "main.cpp\nprecio.cpp",
        )],
        constraints: &[],
        hints: &["Separa cada línea con `std::istringstream`: la primera palabra es el `.cpp`."],
        starter_code: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string cambiada;
    std::getline(std::cin, cambiada);
    bool alguno = false;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string fuente;
        partes >> fuente;
        std::cout << fuente << "\n";
        alguno = true;
    }
    if (!alguno) std::cout << "nada\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::string cambiada;
    std::getline(std::cin, cambiada);
    bool alguno = false;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string fuente;
        partes >> fuente;
        for (std::string cabecera; partes >> cabecera;) {
            if (cabecera == cambiada) {
                std::cout << fuente << "\n";
                alguno = true;
                break;
            }
        }
    }
    if (!alguno) std::cout << "nada\n";
}
"#,
        test_cases: &[
            case(
                "dos de tres",
                "precio.h\nmain.cpp precio.h menu.h\nmenu.cpp menu.h\nprecio.cpp precio.h\n",
                "main.cpp\nprecio.cpp\n",
                true,
            ),
            case("ninguna", "otra.h\nmain.cpp precio.h\n", "nada\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-version",
        title: "Comparar versiones",
        difficulty: Difficulty::Easy,
        topic: "compilación",
        level: 1,
        concepts: &["operator<=>", "versión mínima"],
        description_md: "`cmake_minimum_required` compara versiones por partes: 3.9 es anterior a 3.20. Lee la mínima y la instalada, como `mayor menor`, y escribe `vale` o `antigua`.",
        examples: &[example("3 20 4 1", "vale")],
        constraints: &[],
        hints: &[
            "Compara primero `mayor` y solo después `menor`; con `auto operator<=>(const Version&) const = default;` sale gratis.",
        ],
        starter_code: r#"#include <compare>
#include <iostream>

struct Version {
    int mayor = 0;
    int menor = 0;
    bool operator>=(const Version& otra) const { return menor >= otra.menor; }
};

int main() {
    Version minima;
    Version instalada;
    std::cin >> minima.mayor >> minima.menor >> instalada.mayor >> instalada.menor;
    std::cout << (instalada >= minima ? "vale" : "antigua") << "\n";
}
"#,
        reference_solution: r#"#include <compare>
#include <iostream>

struct Version {
    int mayor = 0;
    int menor = 0;
    auto operator<=>(const Version&) const = default;
};

int main() {
    Version minima;
    Version instalada;
    std::cin >> minima.mayor >> minima.menor >> instalada.mayor >> instalada.menor;
    std::cout << (instalada >= minima ? "vale" : "antigua") << "\n";
}
"#,
        test_cases: &[
            case("mayor nueva", "3 20 4 1\n", "vale\n", true),
            case("menor antigua", "3 20 3 9\n", "antigua\n", false),
            case("igual", "3 20 3 20\n", "vale\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-limites",
        title: "Los límites que fallan",
        difficulty: Difficulty::Easy,
        topic: "pruebas",
        level: 1,
        concepts: &["límites", "corregir"],
        description_md: "Las pruebas de `tarifa` fallan en los límites. Menores de 12 años pagan 5; de 12 a 64, 10; desde 65, 7. Corrige `tarifa`, no las pruebas.",
        examples: &[example("", "11: bien\n12: bien\n64: bien\n65: bien")],
        constraints: &[],
        hints: &["Fíjate en qué ocurre exactamente a los 12 y a los 65."],
        starter_code: r#"#include <iostream>

int tarifa(int edad) {
    if (edad <= 12) return 5;
    if (edad <= 65) return 10;
    return 7;
}

void probar(int edad, int esperado) {
    int obtenido = tarifa(edad);
    std::cout << edad << ": " << (obtenido == esperado ? "bien" : "mal") << "\n";
}

int main() {
    probar(11, 5);
    probar(12, 10);
    probar(64, 10);
    probar(65, 7);
}
"#,
        reference_solution: r#"#include <iostream>

int tarifa(int edad) {
    if (edad < 12) return 5;
    if (edad < 65) return 10;
    return 7;
}

void probar(int edad, int esperado) {
    int obtenido = tarifa(edad);
    std::cout << edad << ": " << (obtenido == esperado ? "bien" : "mal") << "\n";
}

int main() {
    probar(11, 5);
    probar(12, 10);
    probar(64, 10);
    probar(65, 7);
}
"#,
        test_cases: &[case(
            "ejemplo",
            "",
            "11: bien\n12: bien\n64: bien\n65: bien\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-inyectar-reloj",
        title: "Probar sin esperar",
        difficulty: Difficulty::Medium,
        topic: "pruebas",
        level: 2,
        concepts: &["std::function", "dependencia"],
        description_md: "`saludo` depende de la hora real y no se puede probar. Haz que reciba como segundo parámetro una función que devuelva la hora, y úsala: antes de las 12 es `Buenos días`; antes de las 20, `Buenas tardes`; después, `Buenas noches`.",
        examples: &[example(
            "Ana 9 15 22",
            "Buenos días, Ana\nBuenas tardes, Ana\nBuenas noches, Ana",
        )],
        constraints: &[],
        hints: &["El parámetro es `const std::function<int()>& hora`, y se llama con `hora()`."],
        starter_code: r#"#include <functional>
#include <iostream>
#include <string>

std::string saludo(const std::string& nombre, const std::function<int()>& hora) {
    return "Buenos días, " + nombre;
}

int main() {
    std::string nombre;
    std::cin >> nombre;
    for (int h; std::cin >> h;) {
        std::cout << saludo(nombre, [h] { return h; }) << "\n";
    }
}
"#,
        reference_solution: r#"#include <functional>
#include <iostream>
#include <string>

std::string saludo(const std::string& nombre, const std::function<int()>& hora) {
    int h = hora();
    std::string texto = h < 12 ? "Buenos días" : h < 20 ? "Buenas tardes" : "Buenas noches";
    return texto + ", " + nombre;
}

int main() {
    std::string nombre;
    std::cin >> nombre;
    for (int h; std::cin >> h;) {
        std::cout << saludo(nombre, [h] { return h; }) << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "los tres",
                "Ana 9 15 22\n",
                "Buenos días, Ana\nBuenas tardes, Ana\nBuenas noches, Ana\n",
                true,
            ),
            case(
                "límites",
                "Leo 0 12 20\n",
                "Buenos días, Leo\nBuenas tardes, Leo\nBuenas noches, Leo\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-hilos-cuadrados",
        title: "Un hilo por número",
        difficulty: Difficulty::Easy,
        topic: "hilos",
        level: 1,
        concepts: &["std::jthread", "captura"],
        description_md: "Cada hilo debe guardar en `resultado[i]` el cuadrado de `datos[i]`. Complétalo sin que dos hilos escriban en el mismo sitio.",
        examples: &[example("1 2 3 4", "1 4 9 16")],
        constraints: &[],
        hints: &["Captura `i` por copia y los vectores por referencia: `[i, &datos, &resultado]`."],
        starter_code: r#"#include <iostream>
#include <thread>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    std::vector<int> resultado(datos.size());
    {
        std::vector<std::jthread> hilos;
        for (std::size_t i = 0; i < datos.size(); ++i) {
            hilos.emplace_back([] {});
        }
    }
    for (int x : resultado) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <thread>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    std::vector<int> resultado(datos.size());
    {
        std::vector<std::jthread> hilos;
        for (std::size_t i = 0; i < datos.size(); ++i) {
            hilos.emplace_back([i, &datos, &resultado] { resultado[i] = datos[i] * datos[i]; });
        }
    }
    for (int x : resultado) std::cout << x << " ";
    std::cout << "\n";
}
"#,
        test_cases: &[
            case("cuatro", "1 2 3 4\n", "1 4 9 16\n", true),
            case("dos", "-5 10\n", "25 100\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-async",
        title: "Sumar por mitades",
        difficulty: Difficulty::Medium,
        topic: "hilos",
        level: 2,
        concepts: &["std::async", "std::future"],
        description_md: "Completa la suma: calcula la primera mitad en otra tarea con `std::async` y la segunda en el hilo principal. La entrada es `n`, y los datos son los números del 1 al `n`.",
        examples: &[example("100", "5050")],
        constraints: &[],
        hints: &[
            "`std::async(std::launch::async, sumar, std::cref(datos), 0, mitad)`.",
            "`get()` espera y da el resultado.",
        ],
        starter_code: r#"#include <cstddef>
#include <future>
#include <iostream>
#include <numeric>
#include <vector>

long long sumar(const std::vector<int>& v, std::size_t desde, std::size_t hasta) {
    return std::accumulate(v.begin() + desde, v.begin() + hasta, 0LL);
}

int main() {
    int n = 0;
    std::cin >> n;
    std::vector<int> datos(n);
    std::iota(datos.begin(), datos.end(), 1);
    std::size_t mitad = datos.size() / 2;
    long long primera = 0;
    long long segunda = sumar(datos, mitad, datos.size());
    std::cout << primera + segunda << "\n";
}
"#,
        reference_solution: r#"#include <cstddef>
#include <future>
#include <iostream>
#include <numeric>
#include <vector>

long long sumar(const std::vector<int>& v, std::size_t desde, std::size_t hasta) {
    return std::accumulate(v.begin() + desde, v.begin() + hasta, 0LL);
}

int main() {
    int n = 0;
    std::cin >> n;
    std::vector<int> datos(n);
    std::iota(datos.begin(), datos.end(), 1);
    std::size_t mitad = datos.size() / 2;
    auto tarea = std::async(std::launch::async, sumar, std::cref(datos), 0, mitad);
    long long segunda = sumar(datos, mitad, datos.size());
    std::cout << tarea.get() + segunda << "\n";
}
"#,
        test_cases: &[
            case("cien", "100\n", "5050\n", true),
            case("impar", "7\n", "28\n", false),
            case("grande", "1000000\n", "500000500000\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-atomic",
        title: "Un contador compartido",
        difficulty: Difficulty::Easy,
        topic: "sincronización",
        level: 1,
        concepts: &["std::atomic"],
        description_md: "Cuatro hilos suman a la vez y se pierden sumas. Convierte el contador en atómico.",
        examples: &[example("2000000", "8000000")],
        constraints: &[],
        hints: &["`std::atomic<int> total = 0;` y todo lo demás sigue igual."],
        starter_code: r#"#include <atomic>
#include <iostream>
#include <thread>
#include <vector>

int main() {
    int veces = 0;
    std::cin >> veces;
    int total = 0;
    {
        std::vector<std::jthread> hilos;
        for (int h = 0; h < 4; ++h) {
            hilos.emplace_back([&] {
                for (int i = 0; i < veces; ++i) ++total;
            });
        }
    }
    std::cout << total << "\n";
}
"#,
        reference_solution: r#"#include <atomic>
#include <iostream>
#include <thread>
#include <vector>

int main() {
    int veces = 0;
    std::cin >> veces;
    std::atomic<int> total = 0;
    {
        std::vector<std::jthread> hilos;
        for (int h = 0; h < 4; ++h) {
            hilos.emplace_back([&] {
                for (int i = 0; i < veces; ++i) ++total;
            });
        }
    }
    std::cout << total << "\n";
}
"#,
        test_cases: &[case("muchas", "2000000\n", "8000000\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-mutex-banco",
        title: "Transferir con seguridad",
        difficulty: Difficulty::Medium,
        topic: "sincronización",
        level: 2,
        concepts: &["std::mutex", "std::lock_guard"],
        description_md: "Cuatro hilos pasan dinero de la cuenta `a` a la `b`, de uno en uno, y se pierden operaciones: entre leer un saldo y guardarlo entra otro hilo. Protege `transferir` con el `mutex`. La entrada es cuántas transferencias hace cada hilo.",
        examples: &[example("100", "600 400")],
        constraints: &[],
        hints: &[
            "Un `std::lock_guard` al principio de la función protege los dos cambios.",
            "Con dos variables atómicas no bastaría: los dos cambios van juntos.",
        ],
        starter_code: r#"#include <chrono>
#include <iostream>
#include <mutex>
#include <thread>
#include <vector>

class Banco {
public:
    void transferir() {
        // TODO: falta el cerrojo
        cambiar(a_, -1);
        cambiar(b_, 1);
    }
    void mostrar() const { std::cout << a_ << " " << b_ << "\n"; }

private:
    // Leer, trabajar un poco y guardar: así el fallo se ve siempre.
    static void cambiar(int& saldo, int cantidad) {
        int leido = saldo;
        std::this_thread::sleep_for(std::chrono::microseconds(50));
        saldo = leido + cantidad;
    }

    std::mutex mutex_;
    int a_ = 1000;
    int b_ = 0;
};

int main() {
    int veces = 0;
    std::cin >> veces;
    Banco banco;
    {
        std::vector<std::jthread> hilos;
        for (int h = 0; h < 4; ++h) {
            hilos.emplace_back([&] {
                for (int i = 0; i < veces; ++i) banco.transferir();
            });
        }
    }
    banco.mostrar();
}
"#,
        reference_solution: r#"#include <chrono>
#include <iostream>
#include <mutex>
#include <thread>
#include <vector>

class Banco {
public:
    void transferir() {
        std::lock_guard cerrojo(mutex_);
        cambiar(a_, -1);
        cambiar(b_, 1);
    }
    void mostrar() const { std::cout << a_ << " " << b_ << "\n"; }

private:
    // Leer, trabajar un poco y guardar: así el fallo se ve siempre.
    static void cambiar(int& saldo, int cantidad) {
        int leido = saldo;
        std::this_thread::sleep_for(std::chrono::microseconds(50));
        saldo = leido + cantidad;
    }

    std::mutex mutex_;
    int a_ = 1000;
    int b_ = 0;
};

int main() {
    int veces = 0;
    std::cin >> veces;
    Banco banco;
    {
        std::vector<std::jthread> hilos;
        for (int h = 0; h < 4; ++h) {
            hilos.emplace_back([&] {
                for (int i = 0; i < veces; ++i) banco.transferir();
            });
        }
    }
    banco.mostrar();
}
"#,
        test_cases: &[
            case("cien cada uno", "100\n", "600 400\n", true),
            case("cincuenta", "50\n", "800 200\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-repetido-rapido",
        title: "El primer repetido",
        difficulty: Difficulty::Easy,
        topic: "rendimiento",
        level: 1,
        concepts: &["std::unordered_set", "complejidad"],
        description_md: "Escribe el primer número que ya había salido antes, o `ninguno`. La versión actual compara con todos los anteriores y, además, se equivoca. Usa un conjunto.",
        examples: &[example("1 2 2 1", "2")],
        constraints: &[],
        hints: &["`vistos.insert(x).second` es `false` si ya estaba."],
        starter_code: r#"#include <iostream>
#include <unordered_set>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    for (std::size_t i = 0; i < datos.size(); ++i) {
        for (std::size_t j = i + 1; j < datos.size(); ++j) {
            if (datos[i] == datos[j]) {
                std::cout << datos[i] << "\n";
                return 0;
            }
        }
    }
    std::cout << "ninguno\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <unordered_set>
#include <vector>

int main() {
    std::vector<int> datos;
    for (int x; std::cin >> x;) datos.push_back(x);
    std::unordered_set<int> vistos;
    for (int x : datos) {
        if (!vistos.insert(x).second) {
            std::cout << x << "\n";
            return 0;
        }
    }
    std::cout << "ninguno\n";
}
"#,
        test_cases: &[
            case("el que se repite antes", "1 2 2 1\n", "2\n", true),
            case("ninguno", "4 5 6\n", "ninguno\n", false),
            case("seguidos", "9 9\n", "9\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-sumas-acumuladas",
        title: "Muchas consultas",
        difficulty: Difficulty::Hard,
        topic: "rendimiento",
        level: 3,
        concepts: &["suma acumulada"],
        description_md: "La entrada es `n`, `n` números y después pares `a b`. Para cada par, escribe la suma de las posiciones de `a` a `b`, las dos incluidas y desde 0. Con miles de consultas, volver a sumar cada vez es lento: prepara las sumas acumuladas. El valor inicial `acumulado[0]` es 0.",
        examples: &[example("5\n1 2 3 4 5\n0 4\n1 2\n3 3", "15\n5\n4")],
        constraints: &[],
        hints: &[
            "`acumulado[i + 1] = acumulado[i] + datos[i]`.",
            "La suma de `a` a `b` es `acumulado[b + 1] - acumulado[a]`.",
        ],
        starter_code: r#"#include <iostream>
#include <vector>

int main() {
    int n = 0;
    std::cin >> n;
    std::vector<long long> acumulado(n + 1);
    for (int i = 0; i < n; ++i) {
        long long x = 0;
        std::cin >> x;
        // TODO: guarda la suma acumulada
    }
    for (int a = 0, b = 0; std::cin >> a >> b;) {
        std::cout << acumulado[b + 1] - acumulado[a] << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <vector>

int main() {
    int n = 0;
    std::cin >> n;
    std::vector<long long> acumulado(n + 1);
    for (int i = 0; i < n; ++i) {
        long long x = 0;
        std::cin >> x;
        acumulado[i + 1] = acumulado[i] + x;
    }
    for (int a = 0, b = 0; std::cin >> a >> b;) {
        std::cout << acumulado[b + 1] - acumulado[a] << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "tres consultas",
                "5\n1 2 3 4 5\n0 4\n1 2\n3 3\n",
                "15\n5\n4\n",
                true,
            ),
            case("negativos", "3\n5 -5 7\n0 1\n0 2\n", "0\n7\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-inventario-mover",
        title: "Entradas y salidas",
        difficulty: Difficulty::Easy,
        topic: "proyecto",
        level: 1,
        concepts: &["std::map", "validar"],
        description_md: r#"Completa `mover`: suma la cantidad (negativa si sale). Si el producto no existe, lanza `std::invalid_argument("no existe")`; si no hay suficiente, `std::runtime_error("sin stock")`, sin cambiar nada."#,
        examples: &[example(
            "silla -3\nmesa -9\nsofa 1\nmesa 4",
            "mesa: sin stock\nsofa: no existe\nmesa 6\nsilla 2",
        )],
        constraints: &[],
        hints: &["Busca con `find` y comprueba todo antes de modificar."],
        starter_code: r#"#include <iostream>
#include <map>
#include <stdexcept>
#include <string>

class Inventario {
public:
    void mover(const std::string& nombre, int cantidad) {
        unidades_[nombre] += cantidad;
    }
    const std::map<std::string, int>& unidades() const { return unidades_; }

private:
    std::map<std::string, int> unidades_{{"mesa", 2}, {"silla", 5}};
};

int main() {
    Inventario inventario;
    std::string nombre;
    int cantidad = 0;
    while (std::cin >> nombre >> cantidad) {
        try {
            inventario.mover(nombre, cantidad);
        } catch (const std::exception& e) {
            std::cout << nombre << ": " << e.what() << "\n";
        }
    }
    for (const auto& [n, u] : inventario.unidades()) std::cout << n << " " << u << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <map>
#include <stdexcept>
#include <string>

class Inventario {
public:
    void mover(const std::string& nombre, int cantidad) {
        auto it = unidades_.find(nombre);
        if (it == unidades_.end()) throw std::invalid_argument("no existe");
        if (it->second + cantidad < 0) throw std::runtime_error("sin stock");
        it->second += cantidad;
    }
    const std::map<std::string, int>& unidades() const { return unidades_; }

private:
    std::map<std::string, int> unidades_{{"mesa", 2}, {"silla", 5}};
};

int main() {
    Inventario inventario;
    std::string nombre;
    int cantidad = 0;
    while (std::cin >> nombre >> cantidad) {
        try {
            inventario.mover(nombre, cantidad);
        } catch (const std::exception& e) {
            std::cout << nombre << ": " << e.what() << "\n";
        }
    }
    for (const auto& [n, u] : inventario.unidades()) std::cout << n << " " << u << "\n";
}
"#,
        test_cases: &[
            case(
                "todo",
                "silla -3\nmesa -9\nsofa 1\nmesa 4\n",
                "mesa: sin stock\nsofa: no existe\nmesa 6\nsilla 2\n",
                true,
            ),
            case("justo", "mesa -2\n", "mesa 0\nsilla 5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-deshacer",
        title: "Deshacer",
        difficulty: Difficulty::Hard,
        topic: "proyecto",
        level: 3,
        concepts: &["std::vector", "pila de operaciones"],
        description_md: "Añade `deshacer` a un contador. La entrada tiene números, que se suman al total, y la palabra `deshacer`, que anula la última suma que siga en pie. Si no queda ninguna, escribe `nada que deshacer`. Al final se escribe el total.",
        examples: &[example("5 7 deshacer deshacer 3", "3")],
        constraints: &[],
        hints: &["Guarda cada suma en un `std::vector<int>` y usa `back` y `pop_back`."],
        starter_code: r#"#include <iostream>
#include <string>
#include <vector>

class Contador {
public:
    void sumar(int x) { total_ += x; }
    bool deshacer() { return false; }
    int total() const { return total_; }

private:
    int total_ = 0;
};

int main() {
    Contador contador;
    for (std::string orden; std::cin >> orden;) {
        if (orden != "deshacer") {
            contador.sumar(std::stoi(orden));
        } else if (!contador.deshacer()) {
            std::cout << "nada que deshacer\n";
        }
    }
    std::cout << contador.total() << "\n";
}
"#,
        reference_solution: r#"#include <iostream>
#include <string>
#include <vector>

class Contador {
public:
    void sumar(int x) {
        total_ += x;
        historial_.push_back(x);
    }
    bool deshacer() {
        if (historial_.empty()) return false;
        total_ -= historial_.back();
        historial_.pop_back();
        return true;
    }
    int total() const { return total_; }

private:
    int total_ = 0;
    std::vector<int> historial_;
};

int main() {
    Contador contador;
    for (std::string orden; std::cin >> orden;) {
        if (orden != "deshacer") {
            contador.sumar(std::stoi(orden));
        } else if (!contador.deshacer()) {
            std::cout << "nada que deshacer\n";
        }
    }
    std::cout << contador.total() << "\n";
}
"#,
        test_cases: &[
            case("dos veces", "5 7 deshacer deshacer 3\n", "3\n", true),
            case(
                "de más",
                "4 deshacer deshacer\n",
                "nada que deshacer\n0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-listas",
        title: "Las que ya pueden empezar",
        difficulty: Difficulty::Easy,
        topic: "proyecto",
        level: 1,
        concepts: &["std::map", "std::set"],
        description_md: "Cada línea es una tarea seguida de las que necesita. Escribe, en orden alfabético, las que no necesitan ninguna.",
        examples: &[example(
            "compilar descargar\ndescargar\nprobar compilar",
            "descargar",
        )],
        constraints: &[],
        hints: &["Una tarea sin dependencias tiene el conjunto vacío: `necesita.empty()`."],
        starter_code: r#"#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>

int main() {
    std::map<std::string, std::set<std::string>> tareas;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string tarea;
        partes >> tarea;
        auto& necesita = tareas[tarea];
        for (std::string otra; partes >> otra;) necesita.insert(otra);
    }
    for (const auto& [tarea, necesita] : tareas) {
        std::cout << tarea << "\n";
    }
}
"#,
        reference_solution: r#"#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>

int main() {
    std::map<std::string, std::set<std::string>> tareas;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string tarea;
        partes >> tarea;
        auto& necesita = tareas[tarea];
        for (std::string otra; partes >> otra;) necesita.insert(otra);
    }
    for (const auto& [tarea, necesita] : tareas) {
        if (necesita.empty()) std::cout << tarea << "\n";
    }
}
"#,
        test_cases: &[
            case(
                "una",
                "compilar descargar\ndescargar\nprobar compilar\n",
                "descargar\n",
                true,
            ),
            case("dos", "c a b\nb\na\n", "a\nb\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "cpp-orden-tareas",
        title: "Un orden válido",
        difficulty: Difficulty::Hard,
        topic: "proyecto",
        level: 3,
        concepts: &["grafo", "ciclo"],
        description_md: "Con el mismo formato, escribe todas las tareas en un orden válido, una por línea. Si varias pueden ir, primero la menor en orden alfabético. Si hay un ciclo, escribe solo `ciclo`.",
        examples: &[example(
            r#"publicar probar documentar
probar compilar
documentar compilar
compilar descargar
descargar"#,
            "descargar\ncompilar\ndocumentar\nprobar\npublicar",
        )],
        constraints: &[],
        hints: &[
            "Repite: busca la primera sin dependencias, apúntala, bórrala del mapa y quítala de los conjuntos de las demás.",
            "Si no encuentras ninguna y el mapa no está vacío, hay un ciclo.",
        ],
        starter_code: r#"#include <algorithm>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <vector>

using Tareas = std::map<std::string, std::set<std::string>>;

std::vector<std::string> ordenar(Tareas tareas) {
    std::vector<std::string> orden;
    for (const auto& [tarea, _] : tareas) orden.push_back(tarea);
    return orden;
}

int main() {
    Tareas tareas;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string tarea;
        partes >> tarea;
        auto& necesita = tareas[tarea];
        for (std::string otra; partes >> otra;) necesita.insert(otra);
    }
    auto orden = ordenar(tareas);
    if (orden.empty()) std::cout << "ciclo\n";
    for (const auto& tarea : orden) std::cout << tarea << "\n";
}
"#,
        reference_solution: r#"#include <algorithm>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <vector>

using Tareas = std::map<std::string, std::set<std::string>>;

std::vector<std::string> ordenar(Tareas tareas) {
    std::vector<std::string> orden;
    while (!tareas.empty()) {
        auto lista = std::find_if(tareas.begin(), tareas.end(),
                                  [](const auto& par) { return par.second.empty(); });
        if (lista == tareas.end()) return {};
        std::string tarea = lista->first;
        tareas.erase(lista);
        for (auto& [_, necesita] : tareas) necesita.erase(tarea);
        orden.push_back(tarea);
    }
    return orden;
}

int main() {
    Tareas tareas;
    for (std::string linea; std::getline(std::cin, linea);) {
        std::istringstream partes(linea);
        std::string tarea;
        partes >> tarea;
        auto& necesita = tareas[tarea];
        for (std::string otra; partes >> otra;) necesita.insert(otra);
    }
    auto orden = ordenar(tareas);
    if (orden.empty()) std::cout << "ciclo\n";
    for (const auto& tarea : orden) std::cout << tarea << "\n";
}
"#,
        test_cases: &[
            case(
                "proyecto",
                r#"publicar probar documentar
probar compilar
documentar compilar
compilar descargar
descargar
"#,
                "descargar\ncompilar\ndocumentar\nprobar\npublicar\n",
                true,
            ),
            case("ciclo", "a b\nb a\nc\n", "ciclo\n", false),
            case("sueltas", "b\na\n", "a\nb\n", false),
        ],
    },
];
