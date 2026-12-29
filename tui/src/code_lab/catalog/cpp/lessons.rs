//! Fichas de conceptos de C++, con su cuestionario.

use super::CONCEPTS;
use crate::code_lab::catalog::{LessonSeed, QuestionSeed};

pub const LESSONS: &[LessonSeed] = &[
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-introduccion",
        title: "Qué es C++ y sus herramientas",
        summary: "Características, compilador y estructura de un programa.",
        content_md: r#"# Qué es C++ y sus herramientas

Características, compilador y estructura de un programa.

## Conceptos

- **compilador**: programa que traduce el código a instrucciones del procesador.
- **main**: función por la que empieza el programa.
- **`#include`**: trae las declaraciones de una biblioteca.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["compilador", "main", "#include"],
        order_index: 1,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Para qué sirven `-Wall -Wextra`?",
                options: &[
                    "Para activar los avisos del compilador",
                    "Para optimizar el programa",
                    "Para elegir la versión de C++",
                ],
                correct_index: 0,
                explanation: "Señalan código que compila pero casi seguro está mal.",
            },
            QuestionSeed {
                prompt: "El compilador muestra diez errores. ¿Por dónde se empieza?",
                options: &["Por el primero", "Por el último", "Por el más corto"],
                correct_index: 0,
                explanation: "Los siguientes suelen ser consecuencia del primero.",
            },
            QuestionSeed {
                prompt: "¿Qué significa que `main` devuelva 0?",
                options: &[
                    "Que no hizo nada",
                    "Que el programa terminó bien",
                    "Que hubo un error",
                ],
                correct_index: 1,
                explanation: "Cualquier otro valor indica un fallo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-entrada-salida",
        title: "Entrada y salida",
        summary: "Leer palabras, líneas y números, y dar formato.",
        content_md: r#"# Entrada y salida

Leer palabras, líneas y números, y dar formato.

## Conceptos

- **`std::cin >> x`**: lee un valor y salta los espacios.
- **`std::getline`**: lee una línea entera.
- **`std::ws`**: descarta los espacios y saltos de línea pendientes.
- **`std::format`**: coloca valores en los huecos de un texto.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["std::cin >> x", "std::getline", "std::ws", "std::format"],
        order_index: 2,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Tras `std::cin >> edad`, un `getline` lee una línea vacía. ¿Por qué?",
                options: &[
                    "`getline` no funciona con `std::cin`",
                    "Falta `#include <string>`",
                    "Quedó pendiente el salto de línea",
                ],
                correct_index: 2,
                explanation: "Se arregla con `std::getline(std::cin >> std::ws, texto)`.",
            },
            QuestionSeed {
                prompt: "¿Cuándo es falsa la condición `while (std::cin >> n)`?",
                options: &[
                    "Cuando `n` vale 0",
                    "Nunca",
                    "Al acabarse los datos o si no son un número",
                ],
                correct_index: 2,
                explanation: "El propio flujo indica si la última lectura salió bien.",
            },
            QuestionSeed {
                prompt: r#"¿Qué produce `std::format("{:.1f}", 2.25)`?"#,
                options: &[
                    "Un texto con una cifra en total",
                    "El número redondeado",
                    "Un texto con un decimal",
                ],
                correct_index: 2,
                explanation: "Devuelve un `std::string`; no cambia el número.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-variables",
        title: "Variables y tipos",
        summary: "Tipos básicos, inicialización y constantes.",
        content_md: r#"# Variables y tipos

Tipos básicos, inicialización y constantes.

## Conceptos

- **tipo**: qué valores admite una variable y cuánto ocupa.
- **inicializar**: dar valor a una variable al crearla.
- **const**: impide cambiar el valor después.
- **auto**: deduce el tipo a partir del valor.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["tipo", "inicializar", "const", "auto"],
        order_index: 3,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué contiene una variable local `int x;` sin valor inicial?",
                options: &["0", "`nullptr`", "Un valor indeterminado"],
                correct_index: 2,
                explanation: "Leerla es un error. Escribe siempre `int x = 0;`.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `int x{3.7};`?",
                options: &["No compila", "Guarda 3", "Guarda 4"],
                correct_index: 0,
                explanation: "Las llaves impiden conversiones que pierden datos.",
            },
            QuestionSeed {
                prompt: "¿Qué ocurre si un `int` se pasa de su máximo?",
                options: &[
                    "Es comportamiento indefinido",
                    "Pasa a `long long`",
                    "Lanza una excepción",
                ],
                correct_index: 0,
                explanation: "Si puede ocurrir, usa un tipo mayor desde el principio.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-operadores",
        title: "Operadores y conversiones",
        summary: "División entera, conversiones y decimales.",
        content_md: r#"# Operadores y conversiones

División entera, conversiones y decimales.

## Conceptos

- **división entera**: entre dos enteros se descartan los decimales.
- **`static_cast`**: conversión explícita de un tipo a otro.
- **cortocircuito**: `&&` y `||` dejan de evaluar en cuanto conocen el resultado.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["división entera", "static_cast", "cortocircuito"],
        order_index: 4,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuánto vale `7 / 2 * 2.0`?",
                options: &["7", "8", "6"],
                correct_index: 2,
                explanation: "Primero se calcula `7 / 2`, que es 3, y después se multiplica.",
            },
            QuestionSeed {
                prompt: "¿Por qué `-1 < 10u` es falso?",
                options: &[
                    "`-1` se convierte en un número sin signo enorme",
                    "Porque compara textos",
                    "Es un fallo del compilador",
                ],
                correct_index: 0,
                explanation: "Al mezclar, el valor con signo pasa a ser sin signo.",
            },
            QuestionSeed {
                prompt: "¿Cómo se comparan dos `double`?",
                options: &[
                    "Viendo si su diferencia es muy pequeña",
                    "Con `==`",
                    "Convirtiéndolos en `int`",
                ],
                correct_index: 0,
                explanation: "Los decimales son aproximados: `0.1 + 0.2` no es exactamente `0.3`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-control",
        title: "Condicionales",
        summary: "Decidir con if, switch y el operador condicional.",
        content_md: r#"# Condicionales

Decidir con if, switch y el operador condicional.

## Conceptos

- **if**: ejecuta un bloque si se cumple una condición.
- **operador condicional**: elige entre dos valores: `c ? a : b`.
- **switch**: compara un entero, carácter o enum con valores fijos.
- **break**: sale del switch o del bucle.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["if", "operador condicional", "switch", "break"],
        order_index: 5,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `if (x = 5)`?",
                options: &["Asigna 5 y siempre entra", "Compara con 5", "No compila"],
                correct_index: 0,
                explanation: "Para comparar se usa `==`. `-Wall` avisa.",
            },
            QuestionSeed {
                prompt: "¿Qué pasa si un `case` no tiene `break`?",
                options: &[
                    "Continúa en el caso siguiente",
                    "Sale del `switch`",
                    "No compila",
                ],
                correct_index: 0,
                explanation: "Si es a propósito, se indica con `[[fallthrough]];`.",
            },
            QuestionSeed {
                prompt: "¿Sobre qué no funciona `switch`?",
                options: &["`char`", "`enum class`", "`std::string`"],
                correct_index: 2,
                explanation: "Para textos se usan varios `if` o un mapa.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-bucles",
        title: "Bucles",
        summary: "Repetir y recorrer colecciones.",
        content_md: r#"# Bucles

Repetir y recorrer colecciones.

## Conceptos

- **for de rango**: recorre todos los elementos: `for (auto x : datos)`.
- **`const auto&`**: lee cada elemento sin copiarlo.
- **continue**: pasa a la vuelta siguiente.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["for de rango", "const auto&", "continue"],
        order_index: 6,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué bucle modifica los elementos del vector?",
                options: &[
                    "`for (auto x : v)`",
                    "`for (auto& x : v)`",
                    "`for (const auto& x : v)`",
                ],
                correct_index: 1,
                explanation: "El primero trabaja con el original; el segundo, con copias.",
            },
            QuestionSeed {
                prompt: "¿Cuál es la última posición válida de `v`?",
                options: &["`v.size() - 1`", "`v.size()`", "`v.size() + 1`"],
                correct_index: 0,
                explanation: "Las posiciones empiezan en 0.",
            },
            QuestionSeed {
                prompt: "¿Cuándo se prefiere `do … while`?",
                options: &[
                    "Para recorrer un vector",
                    "Si se conoce el número de vueltas",
                    "Si hay que ejecutarlo al menos una vez",
                ],
                correct_index: 2,
                explanation: "La condición se comprueba al final.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-funciones",
        title: "Funciones",
        summary: "Parámetros, resultados, sobrecarga y recursividad.",
        content_md: r#"# Funciones

Parámetros, resultados, sobrecarga y recursividad.

## Conceptos

- **declaración**: anuncia el nombre, los parámetros y lo que devuelve.
- **definición**: el código de la función.
- **sobrecarga**: varias funciones con el mismo nombre y distintos parámetros.
- **caso base**: el que termina una recursión.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["declaración", "definición", "sobrecarga", "caso base"],
        order_index: 7,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué distingue a dos funciones sobrecargadas?",
                options: &[
                    "Lo que devuelven",
                    "Su orden en el archivo",
                    "Sus parámetros",
                ],
                correct_index: 2,
                explanation: "El tipo devuelto no basta para elegir una.",
            },
            QuestionSeed {
                prompt: "¿Cómo conviene devolver dos resultados?",
                options: &[
                    "Con variables globales",
                    "Con dos `return`",
                    "En un `struct`",
                ],
                correct_index: 2,
                explanation: "Los campos tienen nombre, y se pueden desempaquetar con `auto [a, b]`.",
            },
            QuestionSeed {
                prompt: "¿Para qué se declara una función antes de definirla?",
                options: &[
                    "Para poder usarla antes de su definición",
                    "Para que sea más rápida",
                    "Para que admita más parámetros",
                ],
                correct_index: 0,
                explanation: "El compilador lee de arriba abajo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-referencias",
        title: "Referencias y paso de parámetros",
        summary: "Copiar, compartir o solo leer.",
        content_md: r#"# Referencias y paso de parámetros

Copiar, compartir o solo leer.

## Conceptos

- **paso por valor**: la función recibe una copia.
- **paso por referencia**: la función trabaja con el original.
- **`const &`**: lee el original sin copiarlo ni modificarlo.
- **referencia colgante**: apunta a un objeto que ya no existe.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "paso por valor",
            "paso por referencia",
            "const &",
            "referencia colgante",
        ],
        order_index: 8,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se pasa un `std::string` que solo se va a leer?",
                options: &["`const std::string&`", "`std::string`", "`std::string&`"],
                correct_index: 0,
                explanation: "Evita la copia y promete no modificarlo.",
            },
            QuestionSeed {
                prompt: "¿Y un `int` que solo se lee?",
                options: &["`const int&`", "`int*`", "`int`"],
                correct_index: 2,
                explanation: "Copiarlo cuesta lo mismo que pasar una dirección.",
            },
            QuestionSeed {
                prompt: "¿Qué problema tiene devolver `const std::string&` a una variable local?",
                options: &[
                    "Es más lento",
                    "La variable ya no existe al volver",
                    "No compila",
                ],
                correct_index: 1,
                explanation: "Devuelve por valor: el compilador evita la copia.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-texto",
        title: "Texto con std::string",
        summary: "Buscar, cortar, convertir y separar.",
        content_md: r#"# Texto con std::string

Buscar, cortar, convertir y separar.

## Conceptos

- **`std::string`**: texto que puede crecer.
- **substr**: trozo a partir de una posición y una longitud.
- **npos**: lo que devuelve `find` si no encuentra nada.
- **`std::stoi`**: convierte un texto en entero.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["std::string", "substr", "npos", "std::stoi"],
        order_index: 9,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: r#"¿Qué da `std::string("camino").substr(1, 3)`?"#,
                options: &["`ami`", "`cam`", "`am`"],
                correct_index: 0,
                explanation: "Desde la posición 1, tres caracteres.",
            },
            QuestionSeed {
                prompt: r#"¿Por qué `std::string("ñ").size()` es 2?"#,
                options: &[
                    "Incluye el final del texto",
                    "Es un error",
                    "Cuenta bytes, y en UTF-8 la ñ ocupa dos",
                ],
                correct_index: 2,
                explanation: "`std::string` guarda bytes, no letras.",
            },
            QuestionSeed {
                prompt: r#"¿Qué hace `std::stoi("hola")`?"#,
                options: &["Lanza `std::invalid_argument`", "Devuelve 0", "Devuelve -1"],
                correct_index: 0,
                explanation: "Captura la excepción si el texto viene del usuario.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-vectores",
        title: "vector y array",
        summary: "La lista que usarás casi siempre.",
        content_md: r#"# vector y array

La lista que usarás casi siempre.

## Conceptos

- **`std::vector`**: lista contigua que crece.
- **`push_back`**: añade al final.
- **at**: acceso que comprueba los límites.
- **`std::array`**: tamaño fijo, conocido al compilar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["std::vector", "push_back", "at", "std::array"],
        order_index: 10,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `v[10]` si `v` tiene 3 elementos?",
                options: &[
                    "Es comportamiento indefinido",
                    "Lanza `std::out_of_range`",
                    "Devuelve 0",
                ],
                correct_index: 0,
                explanation: "Quien comprueba y lanza la excepción es `v.at(10)`.",
            },
            QuestionSeed {
                prompt: "¿Qué crea `std::vector<int> v{3, 9};`?",
                options: &[
                    "Tres elementos con valor 9",
                    "Nueve elementos con valor 3",
                    "Dos elementos: 3 y 9",
                ],
                correct_index: 2,
                explanation: "Con paréntesis, `v(3, 9)`, serían tres nueves.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirve `reserve`?",
                options: &[
                    "Para reservar memoria antes de añadir muchos",
                    "Para cambiar el tamaño",
                    "Para vaciarlo",
                ],
                correct_index: 0,
                explanation: "Evita trasladar los datos varias veces. El tamaño no cambia.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-structs",
        title: "struct y enum class",
        summary: "Tus propios tipos de datos.",
        content_md: r#"# struct y enum class

Tus propios tipos de datos.

## Conceptos

- **struct**: reúne datos que van juntos.
- **enum class**: un valor entre varias opciones con nombre.
- **enlace estructurado**: `auto [x, y] = punto;`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["struct", "enum class", "enlace estructurado"],
        order_index: 11,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué ocurre con `b = a` si son del mismo `struct`?",
                options: &[
                    "Se copian todos los campos",
                    "`b` pasa a ser otro nombre de `a`",
                    "No compila",
                ],
                correct_index: 0,
                explanation: "Después son independientes.",
            },
            QuestionSeed {
                prompt: "¿Por qué `enum class` es mejor que usar números?",
                options: &[
                    "Una opción que no existe no compila",
                    "Ocupa menos",
                    "Se imprime con su nombre",
                ],
                correct_index: 0,
                explanation: "Para imprimirlo hay que convertirlo.",
            },
            QuestionSeed {
                prompt: "¿Qué diferencia hay entre `struct` y `class`?",
                options: &[
                    "`struct` no puede tener métodos",
                    "En `struct` todo es público por defecto",
                    "`class` es más lenta",
                ],
                correct_index: 1,
                explanation: "El resto es costumbre: `struct` para datos simples.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-depurar",
        title: "Depurar y activar avisos",
        summary: "Avisos, analizadores y depurador.",
        content_md: r#"# Depurar y activar avisos

Avisos, analizadores y depurador.

## Conceptos

- **sanitizer**: comprobaciones que detectan errores al ejecutar.
- **depurador**: permite parar el programa y mirar sus variables.
- **assert**: detiene el programa si no se cumple una condición.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sanitizer", "depurador", "assert"],
        order_index: 12,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué detecta `-fsanitize=address`?",
                options: &[
                    "Errores de sintaxis",
                    "Variables sin usar",
                    "Accesos incorrectos a la memoria",
                ],
                correct_index: 2,
                explanation: "Fueras de límite, usos tras liberar y fugas.",
            },
            QuestionSeed {
                prompt: "El programa se cierra sin mensaje. ¿Qué orden de `gdb` dice dónde?",
                options: &["`backtrace`", "`next`", "`quit`"],
                correct_index: 0,
                explanation: "Muestra las funciones que han llevado hasta el fallo.",
            },
            QuestionSeed {
                prompt: "¿Por qué no usar `assert` para validar lo que escribe el usuario?",
                options: &[
                    "Es muy lento",
                    "Puede desactivarse al compilar",
                    "Solo admite números",
                ],
                correct_index: 1,
                explanation: "Con `-DNDEBUG` desaparece. Es para errores de programación.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-memoria",
        title: "Pila, montón y tiempo de vida",
        summary: "Dónde vive cada dato y cuándo se destruye.",
        content_md: r#"# Pila, montón y tiempo de vida

Dónde vive cada dato y cuándo se destruye.

## Conceptos

- **pila**: donde viven las variables locales.
- **montón**: memoria que se pide durante la ejecución.
- **destructor**: se ejecuta solo cuando el objeto deja de existir.
- **static**: una variable local que se conserva entre llamadas.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["pila", "montón", "destructor", "static"],
        order_index: 13,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo se destruye una variable local?",
                options: &[
                    "Al terminar el programa",
                    "Cuando el recolector la encuentra",
                    "Al cerrar su bloque",
                ],
                correct_index: 2,
                explanation: "C++ no tiene recolector: el momento está garantizado.",
            },
            QuestionSeed {
                prompt: "Se crean `a`, `b` y `c` en ese orden. ¿Cuál se destruye primero?",
                options: &["`a`", "Depende del compilador", "`c`"],
                correct_index: 2,
                explanation: "El orden es el inverso al de creación.",
            },
            QuestionSeed {
                prompt: "¿Dónde están los elementos de un `std::vector` local?",
                options: &["En el montón", "En la pila", "En el ejecutable"],
                correct_index: 0,
                explanation: "En la pila solo está el objeto que los gestiona.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-punteros",
        title: "Punteros",
        summary: "Direcciones, nullptr, new y delete.",
        content_md: r#"# Punteros

Direcciones, nullptr, new y delete.

## Conceptos

- **puntero**: guarda la dirección de otro objeto.
- **`&`**: obtiene la dirección de un objeto.
- **`*`**: accede al objeto al que apunta.
- **nullptr**: puntero que no apunta a nada.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["puntero", "&", "*", "nullptr"],
        order_index: 14,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo conviene un puntero en lugar de una referencia?",
                options: &[
                    "Siempre",
                    "Cuando puede no haber objeto",
                    "Cuando el objeto es grande",
                ],
                correct_index: 1,
                explanation: "Una referencia siempre debe apuntar a algo.",
            },
            QuestionSeed {
                prompt: "¿Con qué se libera `new int[10]`?",
                options: &["`delete`", "`delete[]`", "`free`"],
                correct_index: 1,
                explanation: "Cada `new` con su pareja. Mejor aún, un `std::vector`.",
            },
            QuestionSeed {
                prompt: "¿Qué impide `const int* p`?",
                options: &[
                    "Cambiar el valor a través de `p`",
                    "Que `p` apunte a otro sitio",
                    "Las dos cosas",
                ],
                correct_index: 0,
                explanation: "Para lo segundo sería `int* const p`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-errores-memoria",
        title: "Errores de memoria",
        summary: "Reconocerlos y evitarlos.",
        content_md: r#"# Errores de memoria

Reconocerlos y evitarlos.

## Conceptos

- **comportamiento indefinido**: el estándar no garantiza nada de lo que ocurra.
- **fuga**: memoria que nadie libera.
- **uso tras liberar**: usar memoria ya devuelta.
- **invalidación**: un cambio en el contenedor inutiliza sus referencias.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "comportamiento indefinido",
            "fuga",
            "uso tras liberar",
            "invalidación",
        ],
        order_index: 15,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Un programa con un acceso fuera de límites funciona en tu equipo. ¿Está bien?",
                options: &[
                    "Sí, si pasa las pruebas",
                    "No: es casualidad",
                    "Sí, si no usa `new`",
                ],
                correct_index: 1,
                explanation: "Puede fallar con otro compilador, otros datos u otro día.",
            },
            QuestionSeed {
                prompt: "¿Qué puede invalidar una referencia a `v[0]`?",
                options: &["`v.size()`", "`v.push_back(x)`", "Leer `v[1]`"],
                correct_index: 1,
                explanation: "Al crecer, el vector puede trasladar todos sus elementos.",
            },
            QuestionSeed {
                prompt: "¿Cuál es la forma segura de quitar elementos según una condición?",
                options: &[
                    "`std::erase_if`",
                    "`erase` dentro de un `for` con índices",
                    "Asignarles 0",
                ],
                correct_index: 0,
                explanation: "Evita iteradores inválidos y elementos saltados.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-clases",
        title: "Clases",
        summary: "Datos con reglas que siempre se cumplen.",
        content_md: r#"# Clases

Datos con reglas que siempre se cumplen.

## Conceptos

- **clase**: datos y las operaciones que los mantienen válidos.
- **invariante**: regla que siempre se cumple en un objeto.
- **constructor**: crea el objeto y le da valores iniciales.
- **método const**: no modifica el objeto.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["clase", "invariante", "constructor", "método const"],
        order_index: 16,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Para qué se hace privado un campo?",
                options: &[
                    "Para que nadie rompa las reglas de la clase",
                    "Para que ocupe menos",
                    "Para que no se pueda copiar",
                ],
                correct_index: 0,
                explanation: "Solo los métodos pueden cambiarlo, y ellos comprueban.",
            },
            QuestionSeed {
                prompt: "¿Qué pasa al llamar a un método sin `const` desde `const Cuenta&`?",
                options: &["Hace una copia", "Funciona igual", "No compila"],
                correct_index: 2,
                explanation: "Marca como `const` todos los que no modifican.",
            },
            QuestionSeed {
                prompt: "¿Qué evita `explicit`?",
                options: &[
                    "La herencia",
                    "Conversiones automáticas no deseadas",
                    "Que se llame dos veces",
                ],
                correct_index: 1,
                explanation: "Sin él, `retirar(5)` podría crear una `Cuenta` a partir del 5.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-constructores",
        title: "Construir y copiar objetos",
        summary: "Constructores, copia y regla de cero.",
        content_md: r#"# Construir y copiar objetos

Constructores, copia y regla de cero.

## Conceptos

- **lista de inicialización**: da valor a los campos antes del cuerpo.
- **`= default`**: pide la versión automática.
- **`= delete`**: prohíbe una operación.
- **regla de cero**: usar campos que ya se gestionan solos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "lista de inicialización",
            "= default",
            "= delete",
            "regla de cero",
        ],
        order_index: 17,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿En qué orden se inicializan los campos?",
                options: &[
                    "En el de la lista",
                    "En el que están declarados",
                    "Alfabético",
                ],
                correct_index: 1,
                explanation: "Por eso conviene escribir la lista en el mismo orden.",
            },
            QuestionSeed {
                prompt: "Una clase tiene un `int*` que libera en su destructor. ¿Qué pasa al copiarla?",
                options: &["Nada", "No compila", "La memoria se libera dos veces"],
                correct_index: 2,
                explanation: "Las dos copias apuntan a lo mismo. Con un `std::vector` no ocurre.",
            },
            QuestionSeed {
                prompt: "¿Qué dice la regla de cinco?",
                options: &[
                    "Que una clase tenga como mucho cinco métodos",
                    "Si defines una operación de copia, movimiento o destrucción, revisa las cinco",
                    "Que haya cinco constructores",
                ],
                correct_index: 1,
                explanation: "La alternativa mejor es la regla de cero.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-raii",
        title: "RAII",
        summary: "Recursos ligados a la vida de un objeto.",
        content_md: r#"# RAII

Recursos ligados a la vida de un objeto.

## Conceptos

- **RAII**: el recurso se consigue al construir y se devuelve al destruir.
- **recurso**: algo que hay que devolver: memoria, un archivo, un cerrojo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["RAII", "recurso"],
        order_index: 18,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Se ejecuta el destructor si salta una excepción?",
                options: &["No", "Sí, al salir del bloque", "Solo con `finally`"],
                correct_index: 1,
                explanation: "Por eso RAII evita fugas también cuando algo falla.",
            },
            QuestionSeed {
                prompt: "¿Cuál de estos tipos usa RAII?",
                options: &["`int*`", "`enum class`", "`std::ofstream`"],
                correct_index: 2,
                explanation: "Cierra el archivo al destruirse.",
            },
            QuestionSeed {
                prompt: "¿Qué no debe hacer un destructor?",
                options: &["Liberar memoria", "Cerrar archivos", "Lanzar excepciones"],
                correct_index: 2,
                explanation: "Si ya hay otra excepción en marcha, el programa termina.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-smart-pointers",
        title: "Punteros inteligentes",
        summary: "Propiedad explícita sin delete.",
        content_md: r#"# Punteros inteligentes

Propiedad explícita sin delete.

## Conceptos

- **`unique_ptr`**: un solo dueño; no se copia, se mueve.
- **`shared_ptr`**: varios dueños; libera el último.
- **`weak_ptr`**: observa un `shared_ptr` sin ser dueño.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["unique_ptr", "shared_ptr", "weak_ptr"],
        order_index: 19,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál se usa por defecto?",
                options: &[
                    "`std::unique_ptr`",
                    "`std::shared_ptr`",
                    "Un puntero normal con `delete`",
                ],
                correct_index: 0,
                explanation: "No tiene coste añadido y deja claro quién es el dueño.",
            },
            QuestionSeed {
                prompt: "Dos objetos se apuntan con `shared_ptr`. ¿Qué ocurre?",
                options: &["Nunca se liberan", "Se liberan dos veces", "No compila"],
                correct_index: 0,
                explanation: "La cuenta no llega a cero. Uno debe ser `weak_ptr`.",
            },
            QuestionSeed {
                prompt: "Una función solo consulta un objeto. ¿Qué parámetro usa?",
                options: &["`std::unique_ptr<T>`", "`const T&`", "`std::shared_ptr<T>`"],
                correct_index: 1,
                explanation: "El puntero inteligente solo se pasa si interviene en la propiedad.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-movimiento",
        title: "Semántica de movimiento",
        summary: "Entregar en lugar de copiar.",
        content_md: r#"# Semántica de movimiento

Entregar en lugar de copiar.

## Conceptos

- **copiar**: duplicar el contenido.
- **mover**: entregar el contenido a otro objeto.
- **`std::move`**: marca un objeto como «ya no lo necesito».
- **noexcept**: promete no lanzar excepciones.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["copiar", "mover", "std::move", "noexcept"],
        order_index: 20,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se puede hacer con un objeto después de moverlo?",
                options: &[
                    "Seguir leyendo su contenido",
                    "Nada: usarlo cierra el programa",
                    "Destruirlo o darle un valor nuevo",
                ],
                correct_index: 2,
                explanation: "Es válido, pero su contenido no está garantizado.",
            },
            QuestionSeed {
                prompt: "¿Hay que escribir `return std::move(local);`?",
                options: &[
                    "Sí, para evitar la copia",
                    "No: estorba al compilador",
                    "Solo con textos",
                ],
                correct_index: 1,
                explanation: "Al devolver una variable local ya se evita la copia.",
            },
            QuestionSeed {
                prompt: "¿Por qué marcar como `noexcept` el movimiento?",
                options: &[
                    "Para que compile",
                    "Para poder usar `std::move`",
                    "Para que `std::vector` mueva en vez de copiar al crecer",
                ],
                correct_index: 2,
                explanation: "Si pudiera fallar a medias, el vector prefiere copiar.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-operadores-propios",
        title: "Sobrecarga de operadores",
        summary: "Sumar, comparar e imprimir tus tipos.",
        content_md: r#"# Sobrecarga de operadores

Sumar, comparar e imprimir tus tipos.

## Conceptos

- **sobrecargar un operador**: definir qué hace con tus tipos.
- **`<=>`**: genera las comparaciones de orden.
- **operador ()**: permite llamar a un objeto como a una función.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sobrecargar un operador", "<=>", "operador ()"],
        order_index: 21,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué devuelve `operator+=`?",
                options: &["Una copia nueva", "`*this` por referencia", "Nada"],
                correct_index: 1,
                explanation: "Quien devuelve un objeto nuevo es `operator+`.",
            },
            QuestionSeed {
                prompt: "¿Por qué `operator<<` se define fuera de la clase?",
                options: &[
                    "Su primer operando es el flujo",
                    "Porque es privado",
                    "Para que sea más rápido",
                ],
                correct_index: 0,
                explanation: "En `cout << x`, a la izquierda está `cout`, no tu objeto.",
            },
            QuestionSeed {
                prompt: "¿En qué orden compara `auto operator<=>(…) = default`?",
                options: &[
                    "Por tamaño",
                    "Campo a campo, según se declaran",
                    "Por dirección de memoria",
                ],
                correct_index: 1,
                explanation: "Declara primero el campo más importante.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-herencia",
        title: "Herencia y polimorfismo",
        summary: "Tratar igual a objetos distintos.",
        content_md: r#"# Herencia y polimorfismo

Tratar igual a objetos distintos.

## Conceptos

- **virtual**: la versión se decide según el objeto real.
- **método puro**: sin código en la base; las hijas deben definirlo.
- **override**: comprueba que se redefine un método de la base.
- **composición**: tener un objeto como campo en lugar de heredar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["virtual", "método puro", "override", "composición"],
        order_index: 22,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué necesita el destructor de una clase base?",
                options: &["Ser `virtual`", "Ser privado", "Estar vacío"],
                correct_index: 0,
                explanation: "Si no, borrar una hija a través de la base es comportamiento indefinido.",
            },
            QuestionSeed {
                prompt: "¿Qué ocurre con `Animal a = perro;`?",
                options: &[
                    "`a` sigue siendo un perro",
                    "No compila",
                    "Se pierde la parte de `Perro`",
                ],
                correct_index: 2,
                explanation: "Es el recorte. Usa referencias o punteros.",
            },
            QuestionSeed {
                prompt: "Un `Coche` necesita un `Motor`. ¿Qué usas?",
                options: &[
                    "Que `Coche` herede de `Motor`",
                    "Un campo `Motor`",
                    "Que `Motor` herede de `Coche`",
                ],
                correct_index: 1,
                explanation: "Un coche tiene un motor, no es un motor.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-contenedores",
        title: "Contenedores",
        summary: "Mapas, conjuntos, pilas y colas.",
        content_md: r#"# Contenedores

Mapas, conjuntos, pilas y colas.

## Conceptos

- **`std::map`**: claves ordenadas.
- **`std::unordered_map`**: acceso por clave más rápido, sin orden.
- **`std::set`**: valores sin repetir.
- **`std::stack`**: el último en entrar es el primero en salir.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["std::map", "std::unordered_map", "std::set", "std::stack"],
        order_index: 23,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: r#"¿Qué hace `m["x"]` si la clave no existe?"#,
                options: &[
                    "Lanza una excepción",
                    "Devuelve `nullptr`",
                    "La crea con un valor por defecto",
                ],
                correct_index: 2,
                explanation: "Para consultar sin crear, usa `find` o `contains`.",
            },
            QuestionSeed {
                prompt: "¿Qué contenedor usas si no tienes un motivo para otro?",
                options: &["`std::list`", "`std::vector`", "`std::map`"],
                correct_index: 1,
                explanation: "Sus datos contiguos son muy rápidos de recorrer.",
            },
            QuestionSeed {
                prompt: "¿En qué orden se recorre un `std::unordered_map`?",
                options: &["En ninguno garantizado", "Por clave", "El de inserción"],
                correct_index: 0,
                explanation: "Si importa el orden, `std::map`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-iteradores",
        title: "Iteradores",
        summary: "Posiciones, rangos y cuándo dejan de valer.",
        content_md: r#"# Iteradores

Posiciones, rangos y cuándo dejan de valer.

## Conceptos

- **iterador**: señala una posición de un contenedor.
- **end()**: la posición siguiente al último elemento.
- **rango**: del principio, incluido, al final, excluido.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["iterador", "end()", "rango"],
        order_index: 24,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué indica `std::find` si no encuentra nada?",
                options: &["Devuelve -1", "Lanza una excepción", "Devuelve `end()`"],
                correct_index: 2,
                explanation: "Compruébalo antes de usar `*it`.",
            },
            QuestionSeed {
                prompt: "¿Se puede leer `*v.end()`?",
                options: &[
                    "Sí, es el último",
                    "Sí, vale 0",
                    "No, no señala ningún elemento",
                ],
                correct_index: 2,
                explanation: "El último es `*(v.end() - 1)`, o `v.back()`.",
            },
            QuestionSeed {
                prompt: "¿Por qué `std::sort` no admite `std::list`?",
                options: &[
                    "Una lista ya está ordenada",
                    "Necesita saltar a cualquier posición",
                    "Una lista no tiene iteradores",
                ],
                correct_index: 1,
                explanation: "Se usa su método `lista.sort()`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-lambdas",
        title: "Lambdas",
        summary: "Funciones escritas donde se usan.",
        content_md: r#"# Lambdas

Funciones escritas donde se usan.

## Conceptos

- **lambda**: función sin nombre escrita donde se usa.
- **captura**: variables de fuera que puede usar.
- **`std::function`**: guarda cualquier función compatible.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["lambda", "captura", "std::function"],
        order_index: 25,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué captura `[&x]`?",
                options: &[
                    "Una referencia a `x`",
                    "Una copia de `x`",
                    "La dirección, como puntero",
                ],
                correct_index: 0,
                explanation: "`[x]` guarda una copia.",
            },
            QuestionSeed {
                prompt: "Una lambda se guarda para llamarla más tarde. ¿Cómo captura las variables locales?",
                options: &["Por referencia", "Por copia", "Da igual"],
                correct_index: 1,
                explanation: "Al ejecutarse, las variables originales ya no existirán.",
            },
            QuestionSeed {
                prompt: "¿Qué se pone en `[]` si la lambda no usa nada de fuera?",
                options: &["`&`", "`=`", "Nada"],
                correct_index: 2,
                explanation: "Unos corchetes vacíos dejan claro que es independiente.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-algoritmos",
        title: "Algoritmos",
        summary: "Ordenar, buscar, contar y transformar sin bucles.",
        content_md: r#"# Algoritmos

Ordenar, buscar, contar y transformar sin bucles.

## Conceptos

- **`std::accumulate`**: combina todos los elementos.
- **`std::count_if`**: cuenta los que cumplen una condición.
- **`std::transform`**: aplica una función a cada uno.
- **`std::back_inserter`**: escribe añadiendo al final.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "std::accumulate",
            "std::count_if",
            "std::transform",
            "std::back_inserter",
        ],
        order_index: 26,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué devuelve `std::accumulate(v.begin(), v.end(), 0)` con `{1.5, 1.5}`?",
                options: &["2", "3", "3.0"],
                correct_index: 0,
                explanation: "El 0 es un `int`: en cada suma se pierden los decimales. Usa `0.0`.",
            },
            QuestionSeed {
                prompt: "¿Por qué se ordena antes de usar `std::unique`?",
                options: &[
                    "Solo quita repetidos contiguos",
                    "Porque lo exige el compilador",
                    "Para que sea más rápido",
                ],
                correct_index: 0,
                explanation: "Después hay que borrar el sobrante con `erase`.",
            },
            QuestionSeed {
                prompt: "¿Qué comparación no vale para `std::sort`?",
                options: &["`a < b`", "`a <= b`", "`a > b`"],
                correct_index: 1,
                explanation: "Debe ser estricta: un elemento no va antes que sí mismo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-ranges",
        title: "Ranges y vistas",
        summary: "Encadenar pasos y ordenar por un campo.",
        content_md: r#"# Ranges y vistas

Encadenar pasos y ordenar por un campo.

## Conceptos

- **vista**: recorre datos transformados sin copiarlos.
- **proyección**: campo por el que se compara u ordena.
- **evaluación perezosa**: no se calcula hasta que se recorre.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["vista", "proyección", "evaluación perezosa"],
        order_index: 27,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo calcula una vista sus elementos?",
                options: &["Al crearla", "Al compilar", "Al recorrerla"],
                correct_index: 2,
                explanation: "Si solo pides tres, solo calcula los necesarios.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `std::ranges::sort(v, {}, &Alumno::nota)`?",
                options: &[
                    "Ordena solo las notas",
                    "Filtra por nota",
                    "Ordena por la nota",
                ],
                correct_index: 2,
                explanation: "El último argumento es la proyección.",
            },
            QuestionSeed {
                prompt: "¿Qué peligro tiene devolver una vista de un vector local?",
                options: &["Se copian dos veces", "Ninguno", "Los datos ya no existen"],
                correct_index: 2,
                explanation: "La vista solo apunta a los datos: no debe vivir más que ellos.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-vocabulario",
        title: "optional, variant y vistas",
        summary: "Decir con el tipo qué puede ocurrir.",
        content_md: r#"# optional, variant y vistas

Decir con el tipo qué puede ocurrir.

## Conceptos

- **`std::optional`**: un valor, o ninguno.
- **`std::variant`**: un valor de uno entre varios tipos.
- **`std::string_view`**: mira un texto sin copiarlo.
- **`std::span`**: mira una secuencia contigua sin copiarla.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "std::optional",
            "std::variant",
            "std::string_view",
            "std::span",
        ],
        order_index: 28,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué devuelve mejor una búsqueda de un `int` que puede fallar?",
                options: &["-1", "Una variable global de error", "`std::optional<int>`"],
                correct_index: 2,
                explanation: "Obliga a pensar en el caso vacío y no se confunde con un resultado.",
            },
            QuestionSeed {
                prompt: "¿Dónde se usa bien `std::string_view`?",
                options: &[
                    "Como campo que guarda un texto",
                    "Para devolver un texto local",
                    "Como parámetro de una función que solo lee",
                ],
                correct_index: 2,
                explanation: "No es dueño del texto: si el original desaparece, queda colgando.",
            },
            QuestionSeed {
                prompt: "¿Qué ventaja tiene `std::visit`?",
                options: &[
                    "Es más corto que `if`",
                    "Convierte los tipos solo",
                    "No compila si falta un tipo",
                ],
                correct_index: 2,
                explanation: "Al añadir un tipo, el compilador señala dónde tratarlo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-plantillas",
        title: "Plantillas",
        summary: "Código para cualquier tipo.",
        content_md: r#"# Plantillas

Código para cualquier tipo.

## Conceptos

- **plantilla**: código que sirve para muchos tipos.
- **instanciar**: crear la versión para un tipo concreto.
- **parámetro no tipo**: un valor como parámetro, como el 7 de `array<int, 7>`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["plantilla", "instanciar", "parámetro no tipo"],
        order_index: 29,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo se genera el código de una plantilla?",
                options: &[
                    "Al compilar, para cada tipo usado",
                    "Al ejecutar",
                    "Una sola vez, para todos los tipos",
                ],
                correct_index: 0,
                explanation: "Por eso no tiene coste al ejecutar, pero compila más lento.",
            },
            QuestionSeed {
                prompt: "¿Por qué `mayor(3, 2.5)` no compila con un solo parámetro `T`?",
                options: &[
                    "No se pueden comparar",
                    "Falta `#include`",
                    "`T` no puede ser `int` y `double` a la vez",
                ],
                correct_index: 2,
                explanation: "Se resuelve con `mayor<double>(3, 2.5)`.",
            },
            QuestionSeed {
                prompt: "¿Dónde se define una plantilla?",
                options: &["En un `.cpp`", "En `main.cpp`", "En la cabecera"],
                correct_index: 2,
                explanation: "El compilador necesita verla entera donde se usa.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-conceptos",
        title: "Conceptos",
        summary: "Qué debe cumplir un tipo.",
        content_md: r#"# Conceptos

Qué debe cumplir un tipo.

## Conceptos

- **concepto**: requisito que debe cumplir un tipo.
- **requires**: describe qué expresiones deben compilar.
- **`std::integral`**: lo cumplen los enteros.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["concepto", "requires", "std::integral"],
        order_index: 30,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se gana al añadir un concepto?",
                options: &[
                    "Errores claros y elegir versión según el tipo",
                    "Velocidad al ejecutar",
                    "Poder usar la plantilla en un `.cpp`",
                ],
                correct_index: 0,
                explanation: "Se comprueba al compilar y no cuesta nada después.",
            },
            QuestionSeed {
                prompt: "¿Un tipo debe heredar de algo para cumplir un concepto?",
                options: &[
                    "No, basta con que tenga lo que pide",
                    "Sí, del concepto",
                    "Sí, de una clase abstracta",
                ],
                correct_index: 0,
                explanation: "Se comprueba lo que sabe hacer, no de quién viene.",
            },
            QuestionSeed {
                prompt: "Quieres una lista con objetos de tipos distintos que se decidan al ejecutar. ¿Qué usas?",
                options: &[
                    "Conceptos",
                    "`if constexpr`",
                    "Herencia con métodos virtuales",
                ],
                correct_index: 2,
                explanation: "Los conceptos se resuelven al compilar.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-constexpr",
        title: "Calcular al compilar",
        summary: "constexpr, static_assert e if constexpr.",
        content_md: r#"# Calcular al compilar

constexpr, static_assert e if constexpr.

## Conceptos

- **constexpr**: se puede calcular al compilar.
- **`static_assert`**: comprueba una condición al compilar.
- **if constexpr**: compila solo la rama elegida.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["constexpr", "static_assert", "if constexpr"],
        order_index: 31,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué pasa si falla un `static_assert`?",
                options: &[
                    "El programa no compila",
                    "Se cierra al ejecutarlo",
                    "Muestra un aviso",
                ],
                correct_index: 0,
                explanation: "Es la forma más temprana de detectar un error.",
            },
            QuestionSeed {
                prompt: "¿Una función `constexpr` se ejecuta siempre al compilar?",
                options: &[
                    "No, solo si se necesita el valor entonces",
                    "Sí",
                    "Solo con `-O2`",
                ],
                correct_index: 0,
                explanation: "La que siempre lo hace es `consteval`.",
            },
            QuestionSeed {
                prompt: "¿Qué se usa en lugar de `#define IVA 0.21`?",
                options: &[
                    "`static iva = 0.21;`",
                    "`constexpr double iva = 0.21;`",
                    "`auto IVA(0.21)`",
                ],
                correct_index: 1,
                explanation: "Tiene tipo, ámbito y nombre en el depurador.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-excepciones",
        title: "Errores y excepciones",
        summary: "Lanzar, capturar y cuándo no hacerlo.",
        content_md: r#"# Errores y excepciones

Lanzar, capturar y cuándo no hacerlo.

## Conceptos

- **throw**: lanza una excepción.
- **catch**: captura las de un tipo.
- **noexcept**: la función promete no lanzar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["throw", "catch", "noexcept"],
        order_index: 32,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se captura una excepción?",
                options: &[
                    "`catch (std::exception e)`",
                    "`catch (e)`",
                    "`catch (const std::exception& e)`",
                ],
                correct_index: 2,
                explanation: "Por valor se copiaría y se perdería el tipo concreto.",
            },
            QuestionSeed {
                prompt: "Buscas un usuario que puede no existir. ¿Qué es mejor?",
                options: &[
                    "Lanzar una excepción",
                    "Devolver `std::optional`",
                    "Cerrar el programa",
                ],
                correct_index: 1,
                explanation: "Que no esté es un resultado normal, no un fallo.",
            },
            QuestionSeed {
                prompt: "¿Qué `catch` va primero?",
                options: &["`std::exception`", "Da igual", "El más concreto"],
                correct_index: 2,
                explanation: "Se usa el primero que encaja: uno general taparía a los demás.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-archivos",
        title: "Archivos",
        summary: "Leer, escribir y recorrer carpetas.",
        content_md: r#"# Archivos

Leer, escribir y recorrer carpetas.

## Conceptos

- **`std::ifstream`**: lee de un archivo.
- **`std::ofstream`**: escribe en un archivo.
- **`std::filesystem`**: rutas, carpetas y tamaños.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["std::ifstream", "std::ofstream", "std::filesystem"],
        order_index: 33,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: r#"¿Qué hace `std::ofstream f("a.txt")` si el archivo ya existe?"#,
                options: &["Añade al final", "Borra su contenido", "Falla"],
                correct_index: 1,
                explanation: "Para añadir, `std::ios::app`.",
            },
            QuestionSeed {
                prompt: "¿Hay que llamar a `close()`?",
                options: &["Sí, siempre", "No: se cierra al destruirse", "Solo al leer"],
                correct_index: 1,
                explanation: "Es RAII. Cerrarlo antes solo hace falta si vas a leerlo a continuación.",
            },
            QuestionSeed {
                prompt: "¿Por qué conviene que una función reciba `std::istream&`?",
                options: &[
                    "Es más rápida",
                    "Permite escribir",
                    "Sirve para archivos, teclado y pruebas",
                ],
                correct_index: 2,
                explanation: "En una prueba se le pasa un `std::istringstream`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-varios-archivos",
        title: "Varios archivos",
        summary: "Cabeceras, enlazado y espacios de nombres.",
        content_md: r#"# Varios archivos

Cabeceras, enlazado y espacios de nombres.

## Conceptos

- **cabecera**: archivo con declaraciones que otros incluyen.
- **enlazador**: une los archivos compilados en un ejecutable.
- **namespace**: evita choques entre nombres.
- **`#pragma once`**: impide incluir dos veces la misma cabecera.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["cabecera", "enlazador", "namespace", "#pragma once"],
        order_index: 34,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué significa `undefined reference to 'f()'`?",
                options: &[
                    "Falta la definición de `f` o su `.cpp`",
                    "Falta declarar `f`",
                    "`f` está repetida",
                ],
                correct_index: 0,
                explanation: "Está declarada, porque compila, pero el enlazador no la encuentra.",
            },
            QuestionSeed {
                prompt: "Una función definida en una cabecera da `multiple definition`. ¿Qué se hace?",
                options: &[
                    "Cambiarle el nombre",
                    "Dejar solo la declaración y definirla en un `.cpp`",
                    "Quitar `#pragma once`",
                ],
                correct_index: 1,
                explanation: "También vale marcarla como `inline`.",
            },
            QuestionSeed {
                prompt: "¿Dónde no se escribe nunca `using namespace std;`?",
                options: &["En `main.cpp`", "Dentro de una función", "En una cabecera"],
                correct_index: 2,
                explanation: "Se lo impone a todos los archivos que la incluyan.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-cmake",
        title: "CMake y dependencias",
        summary: "Describir y construir un proyecto.",
        content_md: r#"# CMake y dependencias

Describir y construir un proyecto.

## Conceptos

- **objetivo**: programa o biblioteca que se construye.
- **`target_link_libraries`**: indica qué usa un objetivo.
- **Release**: compilación optimizada para publicar.
- **ctest**: ejecuta las pruebas del proyecto.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["objetivo", "target_link_libraries", "Release", "ctest"],
        order_index: 35,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se guarda en Git?",
                options: &["La carpeta `build`", "Las dos cosas", "`CMakeLists.txt`"],
                correct_index: 2,
                explanation: "`build` se vuelve a generar en cualquier momento.",
            },
            QuestionSeed {
                prompt: "¿Por qué poner el código en una biblioteca y no en `main.cpp`?",
                options: &[
                    "Para poder probarlo sin el programa",
                    "Porque lo exige CMake",
                    "Para que ocupe menos",
                ],
                correct_index: 0,
                explanation: "El ejecutable y las pruebas usan la misma biblioteca.",
            },
            QuestionSeed {
                prompt: "¿Qué opción se usa para medir velocidad?",
                options: &["`Debug`", "Cualquiera", "`Release` o `RelWithDebInfo`"],
                correct_index: 2,
                explanation: "`Debug` no optimiza: sus tiempos no sirven.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-pruebas",
        title: "Pruebas",
        summary: "Comprobar los límites de forma automática.",
        content_md: r#"# Pruebas

Comprobar los límites de forma automática.

## Conceptos

- **prueba unitaria**: comprueba una parte pequeña con datos conocidos.
- **caso límite**: valor justo donde cambia el comportamiento.
- **inyectar una dependencia**: recibir como parámetro lo que se usa de fuera.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["prueba unitaria", "caso límite", "inyectar una dependencia"],
        order_index: 36,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué valores merece la pena probar si algo cambia en 18?",
                options: &["5, 30 y 80", "Solo 18", "17, 18 y 19"],
                correct_index: 2,
                explanation: "Los fallos se esconden en los límites.",
            },
            QuestionSeed {
                prompt: "¿Qué debe devolver un programa de pruebas si algo falla?",
                options: &["Un valor distinto de 0", "0", "Da igual"],
                correct_index: 0,
                explanation: "Así lo detectan `ctest` y la integración continua.",
            },
            QuestionSeed {
                prompt: "Corriges un fallo. ¿Qué añades?",
                options: &[
                    "Un comentario",
                    "Una prueba que lo habría detectado",
                    "Un `try` alrededor",
                ],
                correct_index: 1,
                explanation: "Así no vuelve sin que te enteres.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-hilos",
        title: "Hilos y tareas",
        summary: "Hacer varias cosas a la vez.",
        content_md: r#"# Hilos y tareas

Hacer varias cosas a la vez.

## Conceptos

- **hilo**: línea de ejecución que avanza a la vez que otras.
- **`std::jthread`**: hilo que espera a terminar al destruirse.
- **`std::async`**: ejecuta una tarea y devuelve su resultado.
- **`std::future`**: resultado que estará listo más tarde.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["hilo", "std::jthread", "std::async", "std::future"],
        order_index: 37,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `get()` en un `std::future`?",
                options: &[
                    "Espera y devuelve el resultado",
                    "Lo devuelve solo si está listo",
                    "Cancela la tarea",
                ],
                correct_index: 0,
                explanation: "Si la tarea falló, relanza su excepción.",
            },
            QuestionSeed {
                prompt: "¿Cuántos hilos convienen para un cálculo?",
                options: &["Tantos como núcleos", "Uno por dato", "Siempre dos"],
                correct_index: 0,
                explanation: "De más, se turnan y no aceleran nada.",
            },
            QuestionSeed {
                prompt: "¿Cómo se detiene un hilo?",
                options: &[
                    "Pidiéndoselo y que él lo compruebe",
                    "Con `delete`",
                    "Con `kill`",
                ],
                correct_index: 0,
                explanation: "`std::jthread` pasa un `std::stop_token` para eso.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-sincronizacion",
        title: "Compartir datos entre hilos",
        summary: "mutex, atomic y condiciones de carrera.",
        content_md: r#"# Compartir datos entre hilos

mutex, atomic y condiciones de carrera.

## Conceptos

- **condición de carrera**: dos hilos usan un dato a la vez y alguno lo modifica.
- **mutex**: cerrojo que solo tiene un hilo a la vez.
- **atomic**: valor que se modifica en un solo paso.
- **interbloqueo**: cada hilo espera lo que tiene el otro.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["condición de carrera", "mutex", "atomic", "interbloqueo"],
        order_index: 38,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué usar `std::lock_guard` y no `lock()` y `unlock()`?",
                options: &[
                    "Desbloquea aunque haya una excepción",
                    "Es más rápido",
                    "Permite más hilos",
                ],
                correct_index: 0,
                explanation: "Es RAII aplicado a un cerrojo.",
            },
            QuestionSeed {
                prompt: "Hay que mover dinero entre dos saldos. ¿Bastan dos `std::atomic`?",
                options: &[
                    "Sí",
                    "No: otro hilo vería el cambio a medias",
                    "Solo si son enteros",
                ],
                correct_index: 1,
                explanation: "Las dos operaciones deben ir bajo el mismo cerrojo.",
            },
            QuestionSeed {
                prompt: "¿Cómo se bloquean dos `mutex` sin riesgo?",
                options: &[
                    "Uno tras otro, en cualquier orden",
                    "Con un solo `std::scoped_lock(a, b)`",
                    "Con dos hilos",
                ],
                correct_index: 1,
                explanation: "Los toma en un orden que evita el interbloqueo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-rendimiento",
        title: "Rendimiento",
        summary: "Medir, elegir el algoritmo y cuidar la memoria.",
        content_md: r#"# Rendimiento

Medir, elegir el algoritmo y cuidar la memoria.

## Conceptos

- **perfilar**: medir en qué se va el tiempo.
- **caché**: memoria pequeña y muy rápida junto al procesador.
- **-O2**: nivel de optimización habitual.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["perfilar", "caché", "-O2"],
        order_index: 39,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se hace antes de optimizar?",
                options: &["Medir", "Reescribir los bucles", "Usar hilos"],
                correct_index: 0,
                explanation: "El tiempo casi nunca se va donde se cree.",
            },
            QuestionSeed {
                prompt: "¿Por qué `vector` suele ganar a `list`?",
                options: &[
                    "Tiene menos métodos",
                    "Sus datos están juntos en memoria",
                    "Está ordenado",
                ],
                correct_index: 1,
                explanation: "El procesador los trae por bloques a la caché.",
            },
            QuestionSeed {
                prompt: "Hay que ver si 100 000 elementos están en una lista grande. ¿Qué mejora más?",
                options: &[
                    "Cambiar `i++` por `++i`",
                    "Compilar con `-O3`",
                    "Usar un `std::unordered_set`",
                ],
                correct_index: 2,
                explanation: "Cambiar el algoritmo pesa más que cualquier detalle.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-proyecto-inventario",
        title: "Inventario",
        summary: "Clases, contenedores y errores en un programa completo.",
        content_md: r#"# Inventario

Clases, contenedores y errores en un programa completo.

## Conceptos

- **separar responsabilidades**: que cada parte tenga un solo motivo para cambiar.
- **validar antes de cambiar**: comprobar todo antes de modificar el estado.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["separar responsabilidades", "validar antes de cambiar"],
        order_index: 40,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué `Inventario` no imprime nada?",
                options: &[
                    "Para poder usarlo y probarlo sin pantalla",
                    "Porque una clase no puede imprimir",
                    "Para que sea más rápido",
                ],
                correct_index: 0,
                explanation: "Las reglas y la interfaz cambian por motivos distintos.",
            },
            QuestionSeed {
                prompt: "¿Qué se consigue comprobando antes de modificar?",
                options: &[
                    "Menos líneas",
                    "Que un error no deje datos a medias",
                    "No necesitar excepciones",
                ],
                correct_index: 1,
                explanation: "Si falla, el inventario queda como estaba.",
            },
            QuestionSeed {
                prompt: "¿Por qué `productos()` devuelve una referencia `const`?",
                options: &[
                    "Se puede leer sin copiar ni saltarse las reglas",
                    "Para poder modificarlo desde fuera",
                    "Porque un mapa no se copia",
                ],
                correct_index: 0,
                explanation: "Los cambios siguen pasando por `alta` y `mover`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "cpp-proyecto-planificador",
        title: "Planificador de tareas",
        summary: "Un grafo de dependencias, en orden y en paralelo.",
        content_md: r#"# Planificador de tareas

Un grafo de dependencias, en orden y en paralelo.

## Conceptos

- **grafo**: elementos unidos por relaciones.
- **ciclo**: dependencias que vuelven al punto de partida.
- **orden topológico**: cada tarea va después de las que necesita.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["grafo", "ciclo", "orden topológico"],
        order_index: 41,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Quedan tareas y ninguna está libre. ¿Qué significa?",
                options: &["Hay un ciclo", "Han terminado", "Faltan hilos"],
                correct_index: 0,
                explanation: "Todas esperan a otra: no existe un orden válido.",
            },
            QuestionSeed {
                prompt: "¿Qué tareas se pueden ejecutar a la vez?",
                options: &[
                    "Las que no dependen entre sí",
                    "Todas",
                    "Solo las que no tienen dependencias al principio",
                ],
                correct_index: 0,
                explanation: "Por eso se agrupan por niveles.",
            },
            QuestionSeed {
                prompt: "¿Por qué no hace falta un `mutex` en el ejemplo?",
                options: &[
                    "Cada tarea devuelve su resultado y nadie comparte datos",
                    "Porque son pocas",
                    "`std::async` bloquea la memoria",
                ],
                correct_index: 0,
                explanation: "No compartir es la forma más segura de usar hilos.",
            },
        ],
    },
];
