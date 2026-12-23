//! Ejercicios de JavaScript.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.

use crate::code_lab::catalog::{
    CatalogSeed, ExampleSeed, ExerciseSeed, LanguageSeed, PathSeed, TestCaseSeed,
};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "javascript-practica";

const fn case(
    name: &'static str,
    input: &'static str,
    expected_output: &'static str,
    visible: bool,
) -> TestCaseSeed {
    TestCaseSeed {
        name,
        input,
        expected_output,
        visible,
    }
}

const fn example(input: &'static str, output: &'static str) -> ExampleSeed {
    ExampleSeed {
        input,
        output,
        explanation: "",
    }
}

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-intercambiar-valores",
        title: "Intercambiar dos valores",
        difficulty: Difficulty::Easy,
        topic: "variables",
        level: 1,
        concepts: &["let", "asignación"],
        description_md: "Lee dos palabras `a` y `b`. Intercambia el contenido de las dos variables e imprime `a b` después del cambio.",
        examples: &[example("sol luna", "luna sol")],
        constraints: &[],
        hints: &[
            "Si escribes `a = b`, el valor original de `a` se pierde.",
            "Guarda uno de los valores en una tercera variable antes de reasignar.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
let [a, b] = entrada.split(/\s+/);

// TODO: intercambia los valores de a y b; después imprime `${a} ${b}`.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
let [a, b] = entrada.split(/\s+/);

const temporal = a;
a = b;
b = temporal;
console.log(`${a} ${b}`);
"#,
        test_cases: &[
            case("ejemplo", "sol luna\n", "luna sol\n", true),
            case("numeros", "1 2\n", "2 1\n", false),
            case("iguales", "x x\n", "x x\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-tipo-de-dato",
        title: "Tipo de un dato",
        difficulty: Difficulty::Easy,
        topic: "tipos primitivos",
        level: 1,
        concepts: &["typeof", "primitivos"],
        description_md: r#"Recibes un valor escrito como JSON (`42`, `"hola"`, `true`, `null`…). Imprime su tipo según `typeof`, pero responde `null` cuando el valor sea `null`."#,
        examples: &[example("42", "number")],
        constraints: &[],
        hints: &[
            "`typeof valor` devuelve el tipo como texto.",
            r#"`typeof null` es `"object"`: es un error histórico del lenguaje. Compruébalo antes."#,
        ],
        starter_code: r#"const valor = JSON.parse(require("fs").readFileSync(0, "utf8"));

// TODO: imprime el tipo de `valor`.
"#,
        reference_solution: r#"const valor = JSON.parse(require("fs").readFileSync(0, "utf8"));

console.log(valor === null ? "null" : typeof valor);
"#,
        test_cases: &[
            case("numero", "42\n", "number\n", true),
            case(
                "texto",
                r#""hola"
"#,
                "string\n",
                false,
            ),
            case("nulo", "null\n", "null\n", false),
            case("booleano", "false\n", "boolean\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-cociente-y-resto",
        title: "Cociente y resto",
        difficulty: Difficulty::Easy,
        topic: "operadores aritméticos",
        level: 1,
        concepts: &["división", "resto"],
        description_md: "Lee dos enteros positivos `a` y `b`. Imprime el cociente entero y el resto de `a / b`, separados por un espacio.",
        examples: &[example("17 5", "3 2")],
        constraints: &["`b` nunca es 0."],
        hints: &[
            "`%` calcula el resto.",
            "`Math.trunc` quita los decimales de una división.",
        ],
        starter_code: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: imprime el cociente entero y el resto.
"#,
        reference_solution: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

console.log(`${Math.trunc(a / b)} ${a % b}`);
"#,
        test_cases: &[
            case("ejemplo", "17 5\n", "3 2\n", true),
            case("exacta", "20 4\n", "5 0\n", false),
            case("menor", "3 7\n", "0 3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-acceso-permitido",
        title: "Acceso permitido",
        difficulty: Difficulty::Easy,
        topic: "operadores lógicos",
        level: 1,
        concepts: &["&&", "||"],
        description_md: "Lee la edad y dos respuestas `si`/`no`: si tiene entrada y si va acompañado. Puede pasar quien tenga entrada **y** además sea mayor de edad **o** vaya acompañado. Imprime `pasa` o `no pasa`.",
        examples: &[example("20 si no", "pasa")],
        constraints: &[],
        hints: &[
            r#"Convierte primero cada respuesta en un booleano: `entrada === "si"`."#,
            "`&&` se evalúa antes que `||`: usa paréntesis para dejar clara la intención.",
        ],
        starter_code: r#"const [edad, conEntrada, acompanado] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/);

// TODO: decide si puede pasar.
"#,
        reference_solution: r#"const [edad, conEntrada, acompanado] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/);

const puede =
  conEntrada === "si" && (Number(edad) >= 18 || acompanado === "si");
console.log(puede ? "pasa" : "no pasa");
"#,
        test_cases: &[
            case("adulto", "20 si no\n", "pasa\n", true),
            case("menor-solo", "15 si no\n", "no pasa\n", false),
            case("menor-acompanado", "15 si si\n", "pasa\n", false),
            case("sin-entrada", "40 no si\n", "no pasa\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-clasificar-nota",
        title: "Clasificar una nota",
        difficulty: Difficulty::Easy,
        topic: "condicionales",
        level: 1,
        concepts: &["if", "else if"],
        description_md: "Lee una nota de 0 a 10 e imprime `suspenso` (menos de 5), `aprobado` (menos de 7), `notable` (menos de 9) o `sobresaliente`.",
        examples: &[example("6.5", "aprobado")],
        constraints: &[],
        hints: &[
            "Ordena las condiciones de menor a mayor: así cada `else if` solo comprueba el límite superior.",
            "Prueba siempre los límites: 5, 7 y 9.",
        ],
        starter_code: r#"const [nota] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: imprime la calificación.
"#,
        reference_solution: r#"const [nota] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

if (nota < 5) {
  console.log("suspenso");
} else if (nota < 7) {
  console.log("aprobado");
} else if (nota < 9) {
  console.log("notable");
} else {
  console.log("sobresaliente");
}
"#,
        test_cases: &[
            case("ejemplo", "6.5\n", "aprobado\n", true),
            case("limite", "5\n", "aprobado\n", false),
            case("notable", "7\n", "notable\n", false),
            case("maximo", "10\n", "sobresaliente\n", false),
            case("minimo", "4.9\n", "suspenso\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-anio-bisiesto",
        title: "Año bisiesto",
        difficulty: Difficulty::Medium,
        topic: "condicionales",
        level: 2,
        concepts: &["%", "condiciones compuestas"],
        description_md: "Un año es bisiesto si es divisible por 4, salvo los divisibles por 100, que solo lo son si también lo son por 400. Imprime `bisiesto` o `normal`.",
        examples: &[example("2024", "bisiesto")],
        constraints: &[],
        hints: &[
            "Escribe primero cada regla como una condición con `%`.",
            "`(divisible por 4 y no por 100) o divisible por 400`.",
        ],
        starter_code: r#"const [anio] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: imprime `bisiesto` o `normal`.
"#,
        reference_solution: r#"const [anio] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const bisiesto = (anio % 4 === 0 && anio % 100 !== 0) || anio % 400 === 0;
console.log(bisiesto ? "bisiesto" : "normal");
"#,
        test_cases: &[
            case("ejemplo", "2024\n", "bisiesto\n", true),
            case("siglo", "1900\n", "normal\n", false),
            case("cuatrocientos", "2000\n", "bisiesto\n", false),
            case("normal", "2023\n", "normal\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-tabla-de-multiplicar",
        title: "Tabla de multiplicar",
        difficulty: Difficulty::Easy,
        topic: "bucles",
        level: 1,
        concepts: &["for", "contador"],
        description_md: "Lee un número `n` e imprime su tabla del 1 al 5, una línea por resultado con el formato `n x i = r`.",
        examples: &[example(
            "3",
            "3 x 1 = 3\n3 x 2 = 6\n3 x 3 = 9\n3 x 4 = 12\n3 x 5 = 15",
        )],
        constraints: &[],
        hints: &[
            "El contador va de 1 a 5, ambos incluidos.",
            "Una plantilla de texto evita concatenar: `${n} x ${i}`.",
        ],
        starter_code: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: imprime cinco líneas.
"#,
        reference_solution: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

for (let i = 1; i <= 5; i++) {
  console.log(`${n} x ${i} = ${n * i}`);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "3\n",
                "3 x 1 = 3\n3 x 2 = 6\n3 x 3 = 9\n3 x 4 = 12\n3 x 5 = 15\n",
                true,
            ),
            case(
                "cero",
                "0\n",
                "0 x 1 = 0\n0 x 2 = 0\n0 x 3 = 0\n0 x 4 = 0\n0 x 5 = 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-fizzbuzz",
        title: "FizzBuzz",
        difficulty: Difficulty::Medium,
        topic: "bucles",
        level: 2,
        concepts: &["for", "condiciones"],
        description_md: "Imprime los números del 1 al `n`, uno por línea. Cambia los múltiplos de 3 por `Fizz`, los de 5 por `Buzz` y los de ambos por `FizzBuzz`.",
        examples: &[example("5", "1\n2\nFizz\n4\nBuzz")],
        constraints: &[],
        hints: &[
            "Comprueba primero el caso más específico: múltiplo de 3 y de 5.",
            "También puedes construir el texto por partes y usar el número si queda vacío.",
        ],
        starter_code: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: recorre del 1 al n.
"#,
        reference_solution: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

for (let i = 1; i <= n; i++) {
  const texto = (i % 3 === 0 ? "Fizz" : "") + (i % 5 === 0 ? "Buzz" : "");
  console.log(texto || i);
}
"#,
        test_cases: &[
            case("cinco", "5\n", "1\n2\nFizz\n4\nBuzz\n", true),
            case(
                "quince",
                "15\n",
                "1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz\n",
                false,
            ),
            case("uno", "1\n", "1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-primer-multiplo",
        title: "El primer múltiplo",
        difficulty: Difficulty::Easy,
        topic: "break",
        level: 1,
        concepts: &["break", "búsqueda"],
        description_md: "La primera línea es un número `d`; la segunda, una lista de enteros. Imprime el primer elemento divisible por `d` o `ninguno`. Deja de buscar en cuanto lo encuentres.",
        examples: &[example("3\n4 7 9 12", "9")],
        constraints: &[],
        hints: &[
            r#"Guarda el resultado en una variable que empiece con `"ninguno"`."#,
            "`break` termina el bucle en cuanto ya no hace falta seguir.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const [primera, segunda] = entrada.split("\n");
const d = Number(primera);
const numeros = segunda.split(/\s+/).map(Number);

// TODO: encuentra el primero y para.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const [primera, segunda] = entrada.split("\n");
const d = Number(primera);
const numeros = segunda.split(/\s+/).map(Number);

let resultado = "ninguno";
for (const numero of numeros) {
  if (numero % d === 0) {
    resultado = numero;
    break;
  }
}
console.log(resultado);
"#,
        test_cases: &[
            case("ejemplo", "3\n4 7 9 12\n", "9\n", true),
            case("ninguno", "5\n1 2 3\n", "ninguno\n", false),
            case("primero", "2\n8 4 6\n", "8\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-area-rectangulo",
        title: "Área de un rectángulo",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["parámetros", "return"],
        description_md: "Completa la función `area(base, altura)` para que **devuelva** el área. El programa ya la llama e imprime el resultado.",
        examples: &[example("4 5", "20")],
        constraints: &[],
        hints: &["`return` entrega el valor a quien llamó; `console.log` solo lo muestra."],
        starter_code: r#"const [base, altura] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: completa la función.
function area(base, altura) {}

console.log(area(base, altura));
"#,
        reference_solution: r#"const [base, altura] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

function area(base, altura) {
  return base * altura;
}

console.log(area(base, altura));
"#,
        test_cases: &[
            case("ejemplo", "4 5\n", "20\n", true),
            case("decimales", "2.5 2\n", "5\n", false),
            case("cero", "0 9\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-es-primo",
        title: "¿Es primo?",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["función", "return temprano"],
        description_md: "Escribe una función `esPrimo(n)` que devuelva `true` o `false` e imprime `primo` o `compuesto`. El 0 y el 1 no son primos: imprime `compuesto`.",
        examples: &[example("7", "primo")],
        constraints: &[],
        hints: &[
            "Prueba divisores desde 2; si alguno divide a `n`, devuelve `false` al momento.",
            "Basta con llegar a la raíz cuadrada: `i * i <= n`.",
        ],
        starter_code: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: escribe esPrimo y úsala.
"#,
        reference_solution: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

function esPrimo(numero) {
  if (numero < 2) return false;
  for (let i = 2; i * i <= numero; i++) {
    if (numero % i === 0) return false;
  }
  return true;
}

console.log(esPrimo(n) ? "primo" : "compuesto");
"#,
        test_cases: &[
            case("ejemplo", "7\n", "primo\n", true),
            case("cuadrado", "49\n", "compuesto\n", false),
            case("uno", "1\n", "compuesto\n", false),
            case("dos", "2\n", "primo\n", false),
            case("grande", "1000003\n", "primo\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-doble-de-cada-uno",
        title: "El doble de cada uno",
        difficulty: Difficulty::Easy,
        topic: "arrow functions",
        level: 1,
        concepts: &["=>", "map"],
        description_md: "Define una arrow function `doble` y aplícala a cada número de la lista. Imprime los resultados separados por espacios.",
        examples: &[example("1 2 3", "2 4 6")],
        constraints: &[],
        hints: &[
            "Con una sola expresión no hacen falta llaves ni `return`: `(n) => n * 2`.",
            "`map` aplica una función a cada elemento y devuelve un array nuevo.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: define `doble` y aplícala a cada número.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const doble = (numero) => numero * 2;
console.log(numeros.map(doble).join(" "));
"#,
        test_cases: &[
            case("ejemplo", "1 2 3\n", "2 4 6\n", true),
            case("negativos", "-1 0 5\n", "-2 0 10\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-contador",
        title: "Un contador con memoria",
        difficulty: Difficulty::Medium,
        topic: "closures",
        level: 2,
        concepts: &["closure", "estado privado"],
        description_md: "Escribe `crearContador()`. Devuelve una función que, cada vez que se llama, retorna 1, 2, 3… Crea **dos** contadores independientes, llama `a` veces al primero y `b` veces al segundo e imprime el último valor de cada uno.",
        examples: &[example("3 5", "3 5")],
        constraints: &["Los dos números son mayores que 0."],
        hints: &[
            "La variable `cuenta` va dentro de `crearContador`, fuera de la función que devuelves.",
            "Cada llamada a `crearContador` crea su propia variable: por eso no se mezclan.",
        ],
        starter_code: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: escribe crearContador y usa dos contadores.
"#,
        reference_solution: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

function crearContador() {
  let cuenta = 0;
  return () => {
    cuenta += 1;
    return cuenta;
  };
}

function llamar(contador, veces) {
  let ultimo = 0;
  for (let i = 0; i < veces; i++) ultimo = contador();
  return ultimo;
}

console.log(`${llamar(crearContador(), a)} ${llamar(crearContador(), b)}`);
"#,
        test_cases: &[
            case("ejemplo", "3 5\n", "3 5\n", true),
            case("uno", "1 1\n", "1 1\n", false),
            case("distintos", "10 2\n", "10 2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-factorial",
        title: "Factorial recursivo",
        difficulty: Difficulty::Easy,
        topic: "recursividad",
        level: 2,
        concepts: &["caso base", "recursión"],
        description_md: "Calcula el factorial de `n` con una función que se llame a sí misma. El factorial de 0 es 1.",
        examples: &[example("5", "120")],
        constraints: &[],
        hints: &[
            "El caso base detiene la recursión: `n <= 1` devuelve 1.",
            "El caso general se apoya en uno más pequeño: `n * factorial(n - 1)`.",
        ],
        starter_code: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: escribe la función recursiva.
"#,
        reference_solution: r#"const [n] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

function factorial(numero) {
  return numero <= 1 ? 1 : numero * factorial(numero - 1);
}

console.log(factorial(n));
"#,
        test_cases: &[
            case("ejemplo", "5\n", "120\n", true),
            case("cero", "0\n", "1\n", false),
            case("diez", "10\n", "3628800\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-suma-de-arreglo",
        title: "Sumar una lista",
        difficulty: Difficulty::Easy,
        topic: "arrays",
        level: 1,
        concepts: &["recorrer", "acumulador"],
        description_md: "Imprime la suma de todos los números de la lista.",
        examples: &[example("1 2 3 4", "10")],
        constraints: &[],
        hints: &[
            "Empieza con un acumulador en 0 y recorre con `for…of`.",
            "`reduce` hace lo mismo en una línea.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: suma los números.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

let suma = 0;
for (const numero of numeros) suma += numero;
console.log(suma);
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "10\n", true),
            case("uno", "7\n", "7\n", false),
            case("negativos", "-5 5 -1\n", "-1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-filtrar-pares",
        title: "Filtrar los pares",
        difficulty: Difficulty::Easy,
        topic: "métodos de array",
        level: 1,
        concepts: &["filter", "condición"],
        description_md: "Imprime solo los números pares, separados por espacios y en el mismo orden. Si no hay ninguno, imprime `ninguno`.",
        examples: &[example("1 2 3 4", "2 4")],
        constraints: &[],
        hints: &[
            "`filter` conserva los elementos para los que la función devuelve `true`.",
            "Comprueba `length` antes de imprimir.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: quédate con los pares.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const pares = numeros.filter((numero) => numero % 2 === 0);
console.log(pares.length > 0 ? pares.join(" ") : "ninguno");
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "2 4\n", true),
            case("ninguno", "1 3 5\n", "ninguno\n", false),
            case("negativos", "-2 -1 0\n", "-2 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-agrupar-por-letra",
        title: "Agrupar por inicial",
        difficulty: Difficulty::Hard,
        topic: "métodos de array",
        level: 3,
        concepts: &["reduce", "objeto como índice", "sort"],
        description_md: "Agrupa las palabras por su primera letra. Imprime una línea por letra, en orden alfabético, con el formato `letra: palabra, palabra`. Dentro de cada grupo se conserva el orden de llegada.",
        examples: &[example("pera manzana piña", "m: manzana\np: pera, piña")],
        constraints: &[],
        hints: &[
            "Usa un objeto o un `Map` cuya clave sea la inicial y cuyo valor sea un array.",
            "Crea el array la primera vez que aparece una letra: `grupos[letra] ??= []`.",
            "`Object.keys(grupos).sort()` da las letras ordenadas.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const palabras = entrada.split(/\s+/);

// TODO: agrupa y muestra.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const palabras = entrada.split(/\s+/);

const grupos = {};
for (const palabra of palabras) {
  (grupos[palabra[0]] ??= []).push(palabra);
}
for (const letra of Object.keys(grupos).sort()) {
  console.log(`${letra}: ${grupos[letra].join(", ")}`);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "pera manzana piña\n",
                "m: manzana\np: pera, piña\n",
                true,
            ),
            case("una", "sol\n", "s: sol\n", false),
            case("mezcla", "b2 a1 b1 a2\n", "a: a1, a2\nb: b2, b1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-contar-propiedades",
        title: "Contar propiedades",
        difficulty: Difficulty::Easy,
        topic: "objetos",
        level: 1,
        concepts: &["Object.keys", "JSON"],
        description_md: "Recibes un objeto en JSON. Imprime cuántas propiedades tiene y, en la línea siguiente, sus nombres separados por comas. Si está vacío, imprime solo `0`.",
        examples: &[example(r#"{"nombre":"Ana","edad":30}"#, "2\nnombre,edad")],
        constraints: &[],
        hints: &["`Object.keys(objeto)` devuelve un array con los nombres."],
        starter_code: r#"const datos = JSON.parse(require("fs").readFileSync(0, "utf8"));

// TODO: imprime el número de propiedades y sus nombres.
"#,
        reference_solution: r#"const datos = JSON.parse(require("fs").readFileSync(0, "utf8"));

const claves = Object.keys(datos);
console.log(claves.length);
if (claves.length > 0) console.log(claves.join(","));
"#,
        test_cases: &[
            case(
                "ejemplo",
                r#"{"nombre":"Ana","edad":30}
"#,
                "2\nnombre,edad\n",
                true,
            ),
            case("vacio", "{}\n", "0\n", false),
            case(
                "una",
                r#"{"a":1}
"#,
                "1\na\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-inventario",
        title: "Valor del inventario",
        difficulty: Difficulty::Medium,
        topic: "objetos",
        level: 2,
        concepts: &["array de objetos", "reduce"],
        description_md: "Recibes un array JSON de productos con `nombre`, `precio` y `cantidad`. Imprime el valor total con dos decimales y, debajo, el nombre del producto que más valor aporta.",
        examples: &[example(
            r#"[{"nombre":"lápiz","precio":0.5,"cantidad":10},{"nombre":"libro","precio":12,"cantidad":2}]"#,
            "29.00\nlibro",
        )],
        constraints: &["Hay al menos un producto y no hay empates."],
        hints: &[
            "El valor de un producto es `precio * cantidad`.",
            "`toFixed(2)` da formato con dos decimales.",
            "Guarda el mejor producto visto hasta ahora mientras recorres.",
        ],
        starter_code: r#"const productos = JSON.parse(require("fs").readFileSync(0, "utf8"));

// TODO: calcula el total y el producto principal.
"#,
        reference_solution: r#"const productos = JSON.parse(require("fs").readFileSync(0, "utf8"));

const valor = (producto) => producto.precio * producto.cantidad;
let total = 0;
let mejor = productos[0];
for (const producto of productos) {
  total += valor(producto);
  if (valor(producto) > valor(mejor)) mejor = producto;
}
console.log(total.toFixed(2));
console.log(mejor.nombre);
"#,
        test_cases: &[
            case(
                "ejemplo",
                r#"[{"nombre":"lápiz","precio":0.5,"cantidad":10},{"nombre":"libro","precio":12,"cantidad":2}]
"#,
                "29.00\nlibro\n",
                true,
            ),
            case(
                "uno",
                r#"[{"nombre":"mesa","precio":99.9,"cantidad":1}]
"#,
                "99.90\nmesa\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-combinar-configuracion",
        title: "Combinar configuraciones",
        difficulty: Difficulty::Easy,
        topic: "spread",
        level: 2,
        concepts: &["spread", "copia"],
        description_md: "La primera línea es un objeto JSON con valores por defecto; la segunda, lo que ha elegido el usuario. Imprime en JSON la combinación: gana lo que eligió el usuario.",
        examples: &[example(
            r#"{"tema":"claro","zoom":1}
{"tema":"oscuro"}"#,
            r#"{"tema":"oscuro","zoom":1}"#,
        )],
        constraints: &[],
        hints: &[
            "`{ ...a, ...b }` crea un objeto nuevo; las claves repetidas toman el valor de `b`.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const [porDefecto, usuario] = entrada.split("\n").map((linea) => JSON.parse(linea));

// TODO: combina los dos objetos e imprime el JSON.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const [porDefecto, usuario] = entrada.split("\n").map((linea) => JSON.parse(linea));

console.log(JSON.stringify({ ...porDefecto, ...usuario }));
"#,
        test_cases: &[
            case(
                "ejemplo",
                r#"{"tema":"claro","zoom":1}
{"tema":"oscuro"}
"#,
                r#"{"tema":"oscuro","zoom":1}
"#,
                true,
            ),
            case(
                "vacio",
                r#"{"a":1}
{}
"#,
                r#"{"a":1}
"#,
                false,
            ),
            case(
                "nueva",
                r#"{"a":1}
{"b":2}
"#,
                r#"{"a":1,"b":2}
"#,
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-dividir-seguro",
        title: "División segura",
        difficulty: Difficulty::Easy,
        topic: "errores",
        level: 2,
        concepts: &["throw", "try/catch"],
        description_md: "Escribe `dividir(a, b)`: si `b` es 0 debe **lanzar** un `Error` con el mensaje `no se puede dividir por cero`. Llámala dentro de `try` e imprime el resultado o `Error: ` seguido del mensaje.",
        examples: &[example("10 4", "2.5")],
        constraints: &[],
        hints: &[
            r#"`throw new Error("…")` interrumpe la función."#,
            "En `catch (error)`, el texto está en `error.message`.",
        ],
        starter_code: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: escribe dividir y trata el error.
"#,
        reference_solution: r#"const [a, b] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

function dividir(x, y) {
  if (y === 0) throw new Error("no se puede dividir por cero");
  return x / y;
}

try {
  console.log(dividir(a, b));
} catch (error) {
  console.log(`Error: ${error.message}`);
}
"#,
        test_cases: &[
            case("ejemplo", "10 4\n", "2.5\n", true),
            case(
                "cero",
                "3 0\n",
                "Error: no se puede dividir por cero\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-validar-json",
        title: "Validar datos",
        difficulty: Difficulty::Medium,
        topic: "errores",
        level: 3,
        concepts: &["JSON.parse", "instanceof"],
        description_md: "Recibes un texto. Si no es JSON válido imprime `JSON inválido`. Si es válido pero no tiene un `email` con `@`, imprime `email inválido`. En otro caso imprime el email.",
        examples: &[example(r#"{"email":"ana@ejemplo.org"}"#, "ana@ejemplo.org")],
        constraints: &[],
        hints: &[
            "`JSON.parse` lanza un `SyntaxError` cuando el texto no es válido.",
            "Distingue los dos fallos: valida el email después de leer el JSON.",
            "`datos?.email` evita un error si el JSON es `null`.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();

// TODO: lee, valida e imprime.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();

function validar(texto) {
  let datos;
  try {
    datos = JSON.parse(texto);
  } catch {
    return "JSON inválido";
  }
  const email = datos?.email;
  if (typeof email !== "string" || !email.includes("@")) return "email inválido";
  return email;
}

console.log(validar(entrada));
"#,
        test_cases: &[
            case(
                "ejemplo",
                r#"{"email":"ana@ejemplo.org"}
"#,
                "ana@ejemplo.org\n",
                true,
            ),
            case("roto", "{email:\n", "JSON inválido\n", false),
            case(
                "sin-email",
                r#"{"nombre":"Ana"}
"#,
                "email inválido\n",
                false,
            ),
            case("nulo", "null\n", "email inválido\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-cuenta-bancaria",
        title: "Cuenta bancaria",
        difficulty: Difficulty::Easy,
        topic: "clases",
        level: 2,
        concepts: &["class", "constructor", "método"],
        description_md: "Cada línea es una operación: `ingresar X` o `retirar X`. Crea una clase `Cuenta` que empiece en 0. Retirar más de lo que hay no cambia el saldo. Imprime el saldo final.",
        examples: &[example("ingresar 100\nretirar 30", "70")],
        constraints: &[],
        hints: &[
            "El constructor fija el estado inicial: `this.saldo = 0`.",
            "La regla de no quedar en negativo pertenece al método `retirar`.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const operaciones = entrada.split("\n").map((linea) => linea.split(" "));

// TODO: crea la clase Cuenta y aplica las operaciones.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const operaciones = entrada.split("\n").map((linea) => linea.split(" "));

class Cuenta {
  constructor() {
    this.saldo = 0;
  }

  ingresar(cantidad) {
    this.saldo += cantidad;
  }

  retirar(cantidad) {
    if (cantidad <= this.saldo) this.saldo -= cantidad;
  }
}

const cuenta = new Cuenta();
for (const [operacion, cantidad] of operaciones) {
  cuenta[operacion](Number(cantidad));
}
console.log(cuenta.saldo);
"#,
        test_cases: &[
            case("ejemplo", "ingresar 100\nretirar 30\n", "70\n", true),
            case("sin-fondos", "ingresar 10\nretirar 50\n", "10\n", false),
            case(
                "varias",
                "ingresar 5\ningresar 5\nretirar 10\n",
                "0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-figuras",
        title: "Figuras y polimorfismo",
        difficulty: Difficulty::Medium,
        topic: "herencia",
        level: 3,
        concepts: &["extends", "polimorfismo"],
        description_md: "Cada línea es `cuadrado L` o `rectangulo A B`. Crea una clase base `Figura` y una subclase por figura, cada una con su propio `area()`. Imprime la suma de todas las áreas.",
        examples: &[example("cuadrado 2\nrectangulo 3 4", "16")],
        constraints: &[],
        hints: &[
            "`class Cuadrado extends Figura` debe llamar a `super()` si define constructor.",
            "El bucle que suma no debería preguntar de qué figura se trata: basta con `figura.area()`.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const lineas = entrada.split("\n").map((linea) => linea.split(" "));

// TODO: crea las clases y suma las áreas.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const lineas = entrada.split("\n").map((linea) => linea.split(" "));

class Figura {
  area() {
    throw new Error("sin implementar");
  }
}

class Rectangulo extends Figura {
  constructor(ancho, alto) {
    super();
    this.ancho = ancho;
    this.alto = alto;
  }

  area() {
    return this.ancho * this.alto;
  }
}

class Cuadrado extends Rectangulo {
  constructor(lado) {
    super(lado, lado);
  }
}

const tipos = { cuadrado: Cuadrado, rectangulo: Rectangulo };
const figuras = lineas.map(([tipo, ...medidas]) => new tipos[tipo](...medidas.map(Number)));
console.log(figuras.reduce((suma, figura) => suma + figura.area(), 0));
"#,
        test_cases: &[
            case("ejemplo", "cuadrado 2\nrectangulo 3 4\n", "16\n", true),
            case("una", "rectangulo 5 1\n", "5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-suma-con-promesas",
        title: "Sumar con promesas",
        difficulty: Difficulty::Easy,
        topic: "promesas",
        level: 3,
        concepts: &["then", "Promise.all"],
        description_md: "La función `pedir(n)` devuelve una promesa que se resuelve con `n`. Pide todos los números **a la vez** con `Promise.all` e imprime su suma.",
        examples: &[example("1 2 3", "6")],
        constraints: &[],
        hints: &[
            "`numeros.map(pedir)` crea un array de promesas.",
            "`Promise.all(promesas).then((valores) => …)` recibe todos los resultados juntos.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const pedir = (n) => new Promise((resolver) => setTimeout(() => resolver(n), 5));

// TODO: pide todos los números y suma los resultados.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const pedir = (n) => new Promise((resolver) => setTimeout(() => resolver(n), 5));

Promise.all(numeros.map(pedir)).then((valores) => {
  console.log(valores.reduce((suma, valor) => suma + valor, 0));
});
"#,
        test_cases: &[
            case("ejemplo", "1 2 3\n", "6\n", true),
            case("uno", "9\n", "9\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-tareas-en-orden",
        title: "Tareas en orden",
        difficulty: Difficulty::Easy,
        topic: "async/await",
        level: 3,
        concepts: &["await", "for…of"],
        description_md: "`tarea(nombre)` tarda un tiempo distinto cada vez. Ejecuta las tareas **una detrás de otra**, en el orden recibido, e imprime el resultado de cada una en su línea.",
        examples: &[example(
            "a compilar ok",
            "hecha: a\nhecha: compilar\nhecha: ok",
        )],
        constraints: &[],
        hints: &[
            "`forEach` no espera a las funciones `async`: usa `for…of`.",
            "`const resultado = await tarea(nombre)` detiene la función hasta que termine.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const nombres = entrada.split(/\s+/);

const tarea = (nombre) =>
  new Promise((resolver) =>
    setTimeout(() => resolver(`hecha: ${nombre}`), 20 / nombre.length),
  );

// TODO: ejecuta las tareas en orden con async/await.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();
const nombres = entrada.split(/\s+/);

const tarea = (nombre) =>
  new Promise((resolver) =>
    setTimeout(() => resolver(`hecha: ${nombre}`), 20 / nombre.length),
  );

async function principal() {
  for (const nombre of nombres) {
    console.log(await tarea(nombre));
  }
}

principal();
"#,
        test_cases: &[
            case(
                "ejemplo",
                "a compilar ok\n",
                "hecha: a\nhecha: compilar\nhecha: ok\n",
                true,
            ),
            case("una", "probar\n", "hecha: probar\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-reintentos",
        title: "Reintentar hasta lograrlo",
        difficulty: Difficulty::Hard,
        topic: "async/await",
        level: 4,
        concepts: &["await", "try/catch", "reintentos"],
        description_md: "Lee `fallos` e `intentos`. `conectar()` falla las primeras `fallos` veces y después devuelve `conectado`. Escribe `reintentar(funcion, intentos)`: llama a la función hasta que funcione o se agoten los intentos. Imprime el resultado y el número de llamadas, o `sin conexión`.",
        examples: &[example("2 5", "conectado 3")],
        constraints: &[],
        hints: &[
            "Dentro del bucle, `try { return await funcion() } catch {}` pasa al siguiente intento.",
            "Sin `await`, el `catch` no captura el fallo de la promesa.",
            "Si el bucle termina sin éxito, vuelve a lanzar el último error.",
        ],
        starter_code: r#"const [fallos, intentos] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

let llamadas = 0;
const conectar = async () => {
  llamadas += 1;
  if (llamadas <= fallos) throw new Error("tiempo agotado");
  return "conectado";
};

// TODO: escribe reintentar y úsala.
"#,
        reference_solution: r#"const [fallos, intentos] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

let llamadas = 0;
const conectar = async () => {
  llamadas += 1;
  if (llamadas <= fallos) throw new Error("tiempo agotado");
  return "conectado";
};

async function reintentar(funcion, maximo) {
  let ultimo;
  for (let intento = 0; intento < maximo; intento++) {
    try {
      return await funcion();
    } catch (error) {
      ultimo = error;
    }
  }
  throw ultimo;
}

reintentar(conectar, intentos)
  .then((resultado) => console.log(`${resultado} ${llamadas}`))
  .catch(() => console.log("sin conexión"));
"#,
        test_cases: &[
            case("ejemplo", "2 5\n", "conectado 3\n", true),
            case("primera", "0 1\n", "conectado 1\n", false),
            case("agotado", "4 3\n", "sin conexión\n", false),
            case("justo", "2 3\n", "conectado 3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-palabras-unicas",
        title: "Palabras únicas",
        difficulty: Difficulty::Medium,
        topic: "clases core",
        level: 3,
        concepts: &["Set", "sort", "toLowerCase"],
        description_md: "Imprime las palabras distintas del texto, en minúsculas, ordenadas alfabéticamente y separadas por espacios.",
        examples: &[example("Sol luna sol", "luna sol")],
        constraints: &[],
        hints: &[
            "`new Set(array)` elimina los repetidos.",
            "`[...conjunto]` lo convierte otra vez en array para ordenarlo.",
        ],
        starter_code: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();

// TODO: normaliza, elimina repetidos y ordena.
"#,
        reference_solution: r#"const entrada = require("fs").readFileSync(0, "utf8").trim();

const palabras = entrada.toLowerCase().split(/\s+/);
console.log([...new Set(palabras)].sort().join(" "));
"#,
        test_cases: &[
            case("ejemplo", "Sol luna sol\n", "luna sol\n", true),
            case("todas", "b a\n", "a b\n", false),
            case("repetida", "Uno UNO uno\n", "uno\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-precio-con-descuento",
        title: "Precio con descuento",
        difficulty: Difficulty::Easy,
        topic: "proyectos",
        level: 2,
        concepts: &["porcentaje", "redondeo"],
        description_md: "Lee un precio y un porcentaje de descuento. Imprime el precio final con dos decimales. Si el descuento no está entre 0 y 100, imprime `descuento inválido`.",
        examples: &[example("200 15", "170.00")],
        constraints: &[],
        hints: &[
            "Con un 15 % de descuento se paga el 85 %: `precio * (100 - descuento) / 100`.",
            "Valida antes de calcular.",
        ],
        starter_code: r#"const [precio, descuento] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: calcula el precio final.
"#,
        reference_solution: r#"const [precio, descuento] = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

if (descuento < 0 || descuento > 100) {
  console.log("descuento inválido");
} else {
  console.log(((precio * (100 - descuento)) / 100).toFixed(2));
}
"#,
        test_cases: &[
            case("ejemplo", "200 15\n", "170.00\n", true),
            case("gratis", "50 100\n", "0.00\n", false),
            case("invalido", "50 120\n", "descuento inválido\n", false),
            case("decimales", "19.99 10\n", "17.99\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-promedio",
        title: "Promedio",
        difficulty: Difficulty::Easy,
        topic: "proyectos",
        level: 2,
        concepts: &["reduce", "media"],
        description_md: "Imprime el promedio de la lista con dos decimales.",
        examples: &[example("1 2 3 4", "2.50")],
        constraints: &[],
        hints: &["Suma todos los elementos y divide entre `length`."],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: calcula el promedio.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const suma = numeros.reduce((total, numero) => total + numero, 0);
console.log((suma / numeros.length).toFixed(2));
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "2.50\n", true),
            case("uno", "8\n", "8.00\n", false),
            case("negativos", "-2 2\n", "0.00\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-mediana",
        title: "Mediana",
        difficulty: Difficulty::Medium,
        topic: "proyectos",
        level: 3,
        concepts: &["sort", "índice central"],
        description_md: "Ordena la lista e imprime su mediana: el valor central o, si hay una cantidad par, el promedio de los dos centrales.",
        examples: &[example("3 1 2", "2")],
        constraints: &[],
        hints: &[
            "`sort()` sin función ordena como texto: `[10, 9]` quedaría `[10, 9]`. Usa `(a, b) => a - b`.",
            "El centro está en `Math.floor(length / 2)`.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: calcula la mediana.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const ordenados = [...numeros].sort((a, b) => a - b);
const mitad = Math.floor(ordenados.length / 2);
console.log(
  ordenados.length % 2 === 1
    ? ordenados[mitad]
    : (ordenados[mitad - 1] + ordenados[mitad]) / 2,
);
"#,
        test_cases: &[
            case("impar", "3 1 2\n", "2\n", true),
            case("par", "4 1 3 2\n", "2.5\n", false),
            case("texto", "10 9 100\n", "10\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "js-moda",
        title: "Moda",
        difficulty: Difficulty::Hard,
        topic: "proyectos",
        level: 4,
        concepts: &["Map", "conteo", "desempate"],
        description_md: "Imprime el número que más se repite. Si hay empate, imprime el que apareció primero.",
        examples: &[example("1 2 2 3", "2")],
        constraints: &[],
        hints: &[
            "Cuenta con un `Map`: `cuentas.set(n, (cuentas.get(n) ?? 0) + 1)`.",
            "Un `Map` recuerda el orden de inserción; un objeto ordena las claves numéricas.",
            "Compara con `>` y no con `>=` para conservar el primero.",
        ],
        starter_code: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

// TODO: encuentra la moda.
"#,
        reference_solution: r#"const numeros = require("fs")
  .readFileSync(0, "utf8")
  .trim()
  .split(/\s+/)
  .map(Number);

const cuentas = new Map();
for (const numero of numeros) {
  cuentas.set(numero, (cuentas.get(numero) ?? 0) + 1);
}
let moda;
let maximo = 0;
for (const [numero, cuenta] of cuentas) {
  if (cuenta > maximo) {
    moda = numero;
    maximo = cuenta;
  }
}
console.log(moda);
"#,
        test_cases: &[
            case("ejemplo", "1 2 2 3\n", "2\n", true),
            case("empate", "5 1 1 5 9\n", "5\n", false),
            case("uno", "7\n", "7\n", false),
        ],
    },
];

pub fn javascript_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "javascript",
            name: "JavaScript",
            sdk_command: "node",
        },
        paths: &[PathSeed {
            slug: PATH,
            title: "Práctica de JavaScript",
            description: "Ejercicios que acompañan a la ruta, del primer valor a los reintentos.",
            level: 1,
        }],
        lessons: &[],
        exercises: EXERCISES,
    }
}
