//! Ejercicios de TypeScript.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.

use crate::code_lab::catalog::{CatalogSeed, ExerciseSeed, LanguageSeed, PathSeed, case, example};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "typescript-practica";

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-saludo",
        title: "Un saludo con tipos",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["anotación", "string"],
        description_md: "Completa `saludar`: recibe un nombre y devuelve `Hola, NOMBRE`. El programa ya lee el nombre e imprime el resultado.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "El parámetro se anota con su tipo: `nombre: string`.",
            "Una plantilla inserta valores: `${nombre}` entre comillas invertidas.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function saludar(nombre: string): string {
  // TODO: devuelve el saludo.
  return "";
}

console.log(saludar(readFileSync(0, "utf8").trim()));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function saludar(nombre: string): string {
  return `Hola, ${nombre}`;
}

console.log(saludar(readFileSync(0, "utf8").trim()));
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("compuesto", "Ana María\n", "Hola, Ana María\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-area",
        title: "Área de un rectángulo",
        difficulty: Difficulty::Medium,
        topic: "primeros pasos",
        level: 2,
        concepts: &["number", "conversión"],
        description_md: "Lee el ancho y el alto en una línea e imprime el área. Si alguno no es un número, imprime `error`.",
        examples: &[example("3 4", "12")],
        constraints: &[],
        hints: &[
            "Lo que se lee es texto: conviértelo con `Number`.",
            r#"`Number("abc")` da `NaN`, y `Number.isNaN` lo detecta."#,
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

const [ancho = "", alto = ""] = readFileSync(0, "utf8").trim().split(" ");

function area(a: string, b: string): number {
  // TODO: convierte los textos y multiplica.
  return 0;
}

// TODO: imprime `error` si el resultado no es un número.
console.log(area(ancho, alto));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const [ancho = "", alto = ""] = readFileSync(0, "utf8").trim().split(" ");

function area(a: string, b: string): number {
  return Number(a) * Number(b);
}

const resultado = area(ancho, alto);
console.log(Number.isNaN(resultado) ? "error" : resultado);
"#,
        test_cases: &[
            case("ejemplo", "3 4\n", "12\n", true),
            case("decimales", "2.5 2\n", "5\n", false),
            case("texto", "tres 4\n", "error\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-apodo",
        title: "Valor por defecto",
        difficulty: Difficulty::Easy,
        topic: "tipos básicos",
        level: 1,
        concepts: &["null", "??"],
        description_md: "`apodo` puede ser `null`. Devuelve el apodo o, si no hay, `sin apodo`. Un apodo vacío es válido y se devuelve tal cual.",
        examples: &[example("\"Lince\"\nnull", "[Lince]\n[sin apodo]")],
        constraints: &[],
        hints: &[
            "`a ?? b` usa `b` solo cuando `a` es `null` o `undefined`.",
            "`||` no sirve aquí: descartaría también el texto vacío.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function mostrar(apodo: string | null): string {
  // TODO: usa un valor por defecto.
  return String(apodo);
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const apodo: string | null = JSON.parse(linea);
  console.log(`[${mostrar(apodo)}]`);
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function mostrar(apodo: string | null): string {
  return apodo ?? "sin apodo";
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const apodo: string | null = JSON.parse(linea);
  console.log(`[${mostrar(apodo)}]`);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "\"Lince\"\nnull\n",
                "[Lince]\n[sin apodo]\n",
                true,
            ),
            case("vacio", "\"\"\n", "[]\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-describir",
        title: "Qué es este valor",
        difficulty: Difficulty::Medium,
        topic: "tipos básicos",
        level: 2,
        concepts: &["unknown", "typeof"],
        description_md: "Cada línea es un valor JSON. Imprime `texto de N` con su longitud, `número doble N` con el doble de su valor o `otro`.",
        examples: &[example(
            "\"hola\"\n21\ntrue",
            "texto de 4\nnúmero doble 42\notro",
        )],
        constraints: &[],
        hints: &[
            "Con `unknown` hay que comprobar el tipo antes de usar el valor.",
            r#"`typeof valor === "string"` da acceso a `valor.length`."#,
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function describir(valor: unknown): string {
  // TODO: distingue textos y números con typeof.
  return "otro";
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  console.log(describir(JSON.parse(linea)));
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function describir(valor: unknown): string {
  if (typeof valor === "string") return `texto de ${valor.length}`;
  if (typeof valor === "number") return `número doble ${valor * 2}`;
  return "otro";
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  console.log(describir(JSON.parse(linea)));
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "\"hola\"\n21\ntrue\n",
                "texto de 4\nnúmero doble 42\notro\n",
                true,
            ),
            case(
                "casos",
                "null\n[1]\n\"\"\n",
                "otro\notro\ntexto de 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-aprobadas",
        title: "Notas aprobadas",
        difficulty: Difficulty::Easy,
        topic: "arreglos",
        level: 1,
        concepts: &["filter", "number[]"],
        description_md: "Lee notas separadas por espacios e imprime las que son 6 o más, en el mismo orden y separadas por espacios. Si no hay ninguna, imprime `ninguna`.",
        examples: &[example("4 7 6 5 9", "7 6 9")],
        constraints: &[],
        hints: &[
            "`filter` devuelve otro arreglo con los elementos que cumplen la condición.",
            r#"`join(" ")` une el arreglo en un texto."#,
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

const notas: number[] = readFileSync(0, "utf8").trim().split(" ").map(Number);

// TODO: quédate con las aprobadas.
const aprobadas: number[] = [];

console.log(aprobadas.join(" "));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const notas: number[] = readFileSync(0, "utf8").trim().split(" ").map(Number);

const aprobadas = notas.filter((nota) => nota >= 6);

console.log(aprobadas.length > 0 ? aprobadas.join(" ") : "ninguna");
"#,
        test_cases: &[
            case("ejemplo", "4 7 6 5 9\n", "7 6 9\n", true),
            case("ninguna", "1 2\n", "ninguna\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-tallas",
        title: "Una lista cerrada",
        difficulty: Difficulty::Medium,
        topic: "literales",
        level: 2,
        concepts: &["as const", "includes"],
        description_md: "Imprime cada talla con su posición en `TALLAS`, o `NOMBRE no existe` si no es válida. Completa `esTalla`, que además informa a TypeScript del tipo.",
        examples: &[example("M XL XXL", "M 2\nXL 4\nXXL no existe")],
        constraints: &[],
        hints: &[
            "`(typeof TALLAS)[number]` es la unión de los valores de la lista.",
            "Para buscar un `string` cualquiera, trata la lista como `readonly string[]`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

const TALLAS = ["S", "M", "L", "XL"] as const;
type Talla = (typeof TALLAS)[number];

function esTalla(texto: string): texto is Talla {
  // TODO: comprueba si está en la lista.
  return false;
}

function posicion(talla: Talla): number {
  return TALLAS.indexOf(talla) + 1;
}

for (const texto of readFileSync(0, "utf8").trim().split(" ")) {
  console.log(esTalla(texto) ? `${texto} ${posicion(texto)}` : `${texto} no existe`);
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const TALLAS = ["S", "M", "L", "XL"] as const;
type Talla = (typeof TALLAS)[number];

function esTalla(texto: string): texto is Talla {
  return (TALLAS as readonly string[]).includes(texto);
}

function posicion(talla: Talla): number {
  return TALLAS.indexOf(talla) + 1;
}

for (const texto of readFileSync(0, "utf8").trim().split(" ")) {
  console.log(esTalla(texto) ? `${texto} ${posicion(texto)}` : `${texto} no existe`);
}
"#,
        test_cases: &[
            case("ejemplo", "M XL XXL\n", "M 2\nXL 4\nXXL no existe\n", true),
            case("minuscula", "s S\n", "s no existe\nS 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-ficha",
        title: "Ficha de producto",
        difficulty: Difficulty::Easy,
        topic: "interfaces",
        level: 1,
        concepts: &["interface", "opcional"],
        description_md: "`descripcion` es opcional. Imprime `NOMBRE: PRECIO € (DESCRIPCIÓN)` y, si no hay descripción, solo `NOMBRE: PRECIO €`.",
        examples: &[example(
            "{\"nombre\":\"Pan\",\"precio\":2,\"descripcion\":\"integral\"}\n{\"nombre\":\"Sal\",\"precio\":1}",
            "Pan: 2 € (integral)\nSal: 1 €",
        )],
        constraints: &[],
        hints: &[
            "Una propiedad con `?` puede ser `undefined`.",
            "Comprueba `producto.descripcion` antes de añadirla.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Producto {
  nombre: string;
  precio: number;
  descripcion?: string;
}

function ficha(producto: Producto): string {
  const base = `${producto.nombre}: ${producto.precio} €`;
  // TODO: añade la descripción si existe.
  return base;
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const producto: Producto = JSON.parse(linea);
  console.log(ficha(producto));
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Producto {
  nombre: string;
  precio: number;
  descripcion?: string;
}

function ficha(producto: Producto): string {
  const base = `${producto.nombre}: ${producto.precio} €`;
  return producto.descripcion ? `${base} (${producto.descripcion})` : base;
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const producto: Producto = JSON.parse(linea);
  console.log(ficha(producto));
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "{\"nombre\":\"Pan\",\"precio\":2,\"descripcion\":\"integral\"}\n{\"nombre\":\"Sal\",\"precio\":1}\n",
                "Pan: 2 € (integral)\nSal: 1 €\n",
                true,
            ),
            case(
                "una",
                "{\"nombre\":\"Té\",\"precio\":3}\n",
                "Té: 3 €\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-carrito",
        title: "Total del carrito",
        difficulty: Difficulty::Medium,
        topic: "interfaces",
        level: 2,
        concepts: &["objetos anidados", "reduce"],
        description_md: "Declara la interfaz `Linea` con un `producto` (que tiene `nombre` y `precio`) y una `cantidad`, y calcula el total del carrito.",
        examples: &[example(
            r#"[{"producto":{"nombre":"Pan","precio":2},"cantidad":3},{"producto":{"nombre":"Té","precio":4},"cantidad":1}]"#,
            "10",
        )],
        constraints: &[],
        hints: &[
            "Una propiedad puede ser de otra interfaz: `producto: Producto`.",
            "`reduce((suma, linea) => …, 0)` acumula empezando en 0.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Producto {
  nombre: string;
  precio: number;
}

// TODO: completa la interfaz.
interface Linea {
  cantidad: number;
}

function total(lineas: Linea[]): number {
  // TODO: suma precio por cantidad.
  return 0;
}

const lineas: Linea[] = JSON.parse(readFileSync(0, "utf8"));
console.log(total(lineas));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Producto {
  nombre: string;
  precio: number;
}

interface Linea {
  producto: Producto;
  cantidad: number;
}

function total(lineas: Linea[]): number {
  return lineas.reduce((suma, linea) => suma + linea.producto.precio * linea.cantidad, 0);
}

const lineas: Linea[] = JSON.parse(readFileSync(0, "utf8"));
console.log(total(lineas));
"#,
        test_cases: &[
            case(
                "ejemplo",
                "[{\"producto\":{\"nombre\":\"Pan\",\"precio\":2},\"cantidad\":3},{\"producto\":{\"nombre\":\"Té\",\"precio\":4},\"cantidad\":1}]\n",
                "10\n",
                true,
            ),
            case("vacio", "[]\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-identificador",
        title: "Número o texto",
        difficulty: Difficulty::Easy,
        topic: "uniones",
        level: 1,
        concepts: &["unión", "typeof"],
        description_md: "Un identificador puede ser un número o un texto. Los números se muestran con cuatro cifras, como `#0007`; los textos, en mayúsculas.",
        examples: &[example("7\n\"ab-1\"", "#0007\nAB-1")],
        constraints: &[],
        hints: &[
            r#"Dentro de `if (typeof id === "number")` ya es un número."#,
            r#"`String(id).padStart(4, "0")` rellena con ceros."#,
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function formatear(id: number | string): string {
  // TODO: distingue los dos casos.
  return String(id);
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const id: number | string = JSON.parse(linea);
  console.log(formatear(id));
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function formatear(id: number | string): string {
  if (typeof id === "number") return `#${String(id).padStart(4, "0")}`;
  return id.toUpperCase();
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const id: number | string = JSON.parse(linea);
  console.log(formatear(id));
}
"#,
        test_cases: &[
            case("ejemplo", "7\n\"ab-1\"\n", "#0007\nAB-1\n", true),
            case("largo", "12345\n\"7\"\n", "#12345\n7\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-figuras",
        title: "Área de cada figura",
        difficulty: Difficulty::Medium,
        topic: "uniones",
        level: 2,
        concepts: &["unión discriminada", "switch"],
        description_md: "Añade el triángulo (`base` y `altura`) a la unión `Figura` y calcula el área de cada una con un `switch`. Imprime dos decimales.",
        examples: &[example(
            "{\"tipo\":\"circulo\",\"radio\":1}\n{\"tipo\":\"rectangulo\",\"ancho\":2,\"alto\":3}\n{\"tipo\":\"triangulo\",\"base\":4,\"altura\":5}",
            "3.14\n6.00\n10.00",
        )],
        constraints: &[],
        hints: &[
            "Cada forma se distingue por su propiedad `tipo`.",
            "Dentro de cada `case` solo existen las propiedades de esa forma.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

type Figura =
  | { tipo: "circulo"; radio: number }
  | { tipo: "rectangulo"; ancho: number; alto: number };
// TODO: añade el triángulo.

function area(figura: Figura): number {
  switch (figura.tipo) {
    case "circulo":
      return Math.PI * figura.radio ** 2;
    // TODO: añade los casos que faltan.
    default:
      return 0;
  }
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const figura: Figura = JSON.parse(linea);
  console.log(area(figura).toFixed(2));
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

type Figura =
  | { tipo: "circulo"; radio: number }
  | { tipo: "rectangulo"; ancho: number; alto: number }
  | { tipo: "triangulo"; base: number; altura: number };

function area(figura: Figura): number {
  switch (figura.tipo) {
    case "circulo":
      return Math.PI * figura.radio ** 2;
    case "rectangulo":
      return figura.ancho * figura.alto;
    case "triangulo":
      return (figura.base * figura.altura) / 2;
  }
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const figura: Figura = JSON.parse(linea);
  console.log(area(figura).toFixed(2));
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "{\"tipo\":\"circulo\",\"radio\":1}\n{\"tipo\":\"rectangulo\",\"ancho\":2,\"alto\":3}\n{\"tipo\":\"triangulo\",\"base\":4,\"altura\":5}\n",
                "3.14\n6.00\n10.00\n",
                true,
            ),
            case(
                "triangulo",
                "{\"tipo\":\"triangulo\",\"base\":3,\"altura\":1}\n",
                "1.50\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-precio-final",
        title: "Precio con opciones",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["opciones", "valores por defecto"],
        description_md: "`precioFinal` recibe un precio y un objeto de opciones. Aplica primero el `descuento` y después el `impuesto`, los dos en tanto por ciento y 0 si no se indican. Imprime dos decimales.",
        examples: &[example(
            "[100, {\"descuento\": 10, \"impuesto\": 20}]\n[50]",
            "108.00\n50.00",
        )],
        constraints: &[],
        hints: &[
            "Se puede desestructurar con valores por defecto: `{ impuesto = 0 }: Opciones = {}`.",
            "Un 10 % de descuento es multiplicar por `1 - 10 / 100`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Opciones {
  impuesto?: number;
  descuento?: number;
}

function precioFinal(precio: number, opciones: Opciones = {}): number {
  // TODO: aplica el descuento y el impuesto.
  return precio;
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [precio, opciones]: [number, Opciones?] = JSON.parse(linea);
  console.log(precioFinal(precio, opciones).toFixed(2));
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Opciones {
  impuesto?: number;
  descuento?: number;
}

function precioFinal(precio: number, { impuesto = 0, descuento = 0 }: Opciones = {}): number {
  return precio * (1 - descuento / 100) * (1 + impuesto / 100);
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [precio, opciones]: [number, Opciones?] = JSON.parse(linea);
  console.log(precioFinal(precio, opciones).toFixed(2));
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "[100, {\"descuento\": 10, \"impuesto\": 20}]\n[50]\n",
                "108.00\n50.00\n",
                true,
            ),
            case(
                "uno",
                "[200, {\"impuesto\": 5}]\n[80, {\"descuento\": 25}]\n",
                "210.00\n60.00\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-operaciones",
        title: "Tabla de operaciones",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["tipo de función", "Record"],
        description_md: "Completa la tabla con `suma`, `resta`, `producto` y `division`. Cada línea trae un nombre y dos números: imprime el resultado o `desconocida`.",
        examples: &[example(
            "suma 2 3\nproducto 4 5\nraiz 9 2",
            "5\n20\ndesconocida",
        )],
        constraints: &[],
        hints: &[
            "`type Operacion = (a: number, b: number) => number` describe la función.",
            "En un `Map`, `get` puede devolver `undefined`: compruébalo.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

type Operacion = (a: number, b: number) => number;

const operaciones = new Map<string, Operacion>([
  ["suma", (a, b) => a + b],
  // TODO: añade resta, producto y division.
]);

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [nombre = "", a, b] = linea.split(" ");
  // TODO: busca la operación y aplícala.
  console.log("desconocida");
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

type Operacion = (a: number, b: number) => number;

const operaciones = new Map<string, Operacion>([
  ["suma", (a, b) => a + b],
  ["resta", (a, b) => a - b],
  ["producto", (a, b) => a * b],
  ["division", (a, b) => a / b],
]);

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [nombre = "", a, b] = linea.split(" ");
  const operacion = operaciones.get(nombre);
  console.log(operacion ? operacion(Number(a), Number(b)) : "desconocida");
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "suma 2 3\nproducto 4 5\nraiz 9 2\n",
                "5\n20\ndesconocida\n",
                true,
            ),
            case("resto", "resta 1 4\ndivision 9 2\n", "-3\n4.5\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-contador",
        title: "Un contador protegido",
        difficulty: Difficulty::Easy,
        topic: "clases",
        level: 1,
        concepts: &["#campo", "getter"],
        description_md: "Completa la clase: `sumar` aumenta el valor en 1, `reiniciar` lo pone a 0 y `valor` solo se puede leer. El dato es privado, con `#`.",
        examples: &[example("+ + 0 + + +", "3")],
        constraints: &[],
        hints: &[
            "Un campo privado se declara con `#actual = 0;`.",
            "`get valor(): number { … }` se usa sin paréntesis.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

class Contador {
  #actual = 0;

  sumar(): void {
    // TODO
  }

  reiniciar(): void {
    // TODO
  }

  get valor(): number {
    // TODO
    return -1;
  }
}

const contador = new Contador();
for (const orden of readFileSync(0, "utf8").trim().split(" ")) {
  if (orden === "+") contador.sumar();
  if (orden === "0") contador.reiniciar();
}
console.log(contador.valor);
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

class Contador {
  #actual = 0;

  sumar(): void {
    this.#actual += 1;
  }

  reiniciar(): void {
    this.#actual = 0;
  }

  get valor(): number {
    return this.#actual;
  }
}

const contador = new Contador();
for (const orden of readFileSync(0, "utf8").trim().split(" ")) {
  if (orden === "+") contador.sumar();
  if (orden === "0") contador.reiniciar();
}
console.log(contador.valor);
"#,
        test_cases: &[
            case("ejemplo", "+ + 0 + + +\n", "3\n", true),
            case("cero", "+ 0\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-almacen",
        title: "Cumplir un contrato",
        difficulty: Difficulty::Medium,
        topic: "clases",
        level: 2,
        concepts: &["implements", "interface", "Map"],
        description_md: "Escribe `Memoria`, que implementa `Almacen` con un `Map`. Leer una clave que no existe imprime `-`.",
        examples: &[example(
            "guardar tema oscuro\nleer tema\nleer idioma",
            "oscuro\n-",
        )],
        constraints: &[],
        hints: &[
            "`class Memoria implements Almacen` obliga a tener sus dos métodos.",
            "Guarda los datos en `#datos = new Map<string, string>()`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Almacen {
  guardar(clave: string, valor: string): void;
  leer(clave: string): string | undefined;
}

class Memoria implements Almacen {
  // TODO: guarda los datos en un Map privado.
  guardar(clave: string, valor: string): void {}

  leer(clave: string): string | undefined {
    return undefined;
  }
}

const almacen: Almacen = new Memoria();
for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [orden, clave = "", valor = ""] = linea.split(" ");
  if (orden === "guardar") almacen.guardar(clave, valor);
  else console.log(almacen.leer(clave) ?? "-");
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Almacen {
  guardar(clave: string, valor: string): void;
  leer(clave: string): string | undefined;
}

class Memoria implements Almacen {
  #datos = new Map<string, string>();

  guardar(clave: string, valor: string): void {
    this.#datos.set(clave, valor);
  }

  leer(clave: string): string | undefined {
    return this.#datos.get(clave);
  }
}

const almacen: Almacen = new Memoria();
for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const [orden, clave = "", valor = ""] = linea.split(" ");
  if (orden === "guardar") almacen.guardar(clave, valor);
  else console.log(almacen.leer(clave) ?? "-");
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "guardar tema oscuro\nleer tema\nleer idioma\n",
                "oscuro\n-\n",
                true,
            ),
            case("cambia", "guardar a 1\nguardar a 2\nleer a\n", "2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-ultimo",
        title: "El último elemento",
        difficulty: Difficulty::Easy,
        topic: "genéricos",
        level: 1,
        concepts: &["<T>", "undefined"],
        description_md: "Escribe `ultimo`, que devuelve el último elemento de una lista de cualquier tipo, o `undefined` si está vacía.",
        examples: &[example("sol luna mar", "MAR\n3.0\nundefined")],
        constraints: &[],
        hints: &[
            "`function ultimo<T>(lista: T[]): T | undefined` conserva el tipo.",
            "`lista.at(-1)` devuelve el último.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function ultimo<T>(lista: T[]): T | undefined {
  // TODO
  return undefined;
}

const palabras = readFileSync(0, "utf8").trim().split(" ");
const longitudes = palabras.map((palabra) => palabra.length);
console.log(ultimo(palabras)?.toUpperCase());
console.log(ultimo(longitudes)?.toFixed(1));
console.log(ultimo([]));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function ultimo<T>(lista: T[]): T | undefined {
  return lista.at(-1);
}

const palabras = readFileSync(0, "utf8").trim().split(" ");
const longitudes = palabras.map((palabra) => palabra.length);
console.log(ultimo(palabras)?.toUpperCase());
console.log(ultimo(longitudes)?.toFixed(1));
console.log(ultimo([]));
"#,
        test_cases: &[
            case("ejemplo", "sol luna mar\n", "MAR\n3.0\nundefined\n", true),
            case("una", "estrella\n", "ESTRELLA\n8.0\nundefined\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-agrupar",
        title: "Agrupar por una propiedad",
        difficulty: Difficulty::Hard,
        topic: "genéricos",
        level: 3,
        concepts: &["keyof", "Map"],
        description_md: "Escribe `agruparPor(lista, clave)`, que devuelve un `Map` con la lista de elementos de cada valor de esa propiedad. `clave` solo admite nombres de propiedades de los elementos.",
        examples: &[example(
            "Ada Lima\nAlan Quito\nGrace Lima",
            "Lima: Ada, Grace\nQuito: Alan",
        )],
        constraints: &[],
        hints: &[
            "La firma necesita dos parámetros de tipo: `<T, K extends keyof T>`.",
            "El resultado es un `Map<T[K], T[]>`.",
            "Si el grupo no existe todavía, créalo antes de añadir.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function agruparPor<T, K extends keyof T>(lista: T[], clave: K): Map<T[K], T[]> {
  const grupos = new Map<T[K], T[]>();
  // TODO: reparte los elementos.
  return grupos;
}

const personas = readFileSync(0, "utf8")
  .trim()
  .split("\n")
  .map((linea) => {
    const [nombre = "", ciudad = ""] = linea.split(" ");
    return { nombre, ciudad };
  });

for (const [ciudad, grupo] of agruparPor(personas, "ciudad")) {
  console.log(`${ciudad}: ${grupo.map((persona) => persona.nombre).join(", ")}`);
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function agruparPor<T, K extends keyof T>(lista: T[], clave: K): Map<T[K], T[]> {
  const grupos = new Map<T[K], T[]>();
  for (const elemento of lista) {
    const valor = elemento[clave];
    const grupo = grupos.get(valor) ?? [];
    grupo.push(elemento);
    grupos.set(valor, grupo);
  }
  return grupos;
}

const personas = readFileSync(0, "utf8")
  .trim()
  .split("\n")
  .map((linea) => {
    const [nombre = "", ciudad = ""] = linea.split(" ");
    return { nombre, ciudad };
  });

for (const [ciudad, grupo] of agruparPor(personas, "ciudad")) {
  console.log(`${ciudad}: ${grupo.map((persona) => persona.nombre).join(", ")}`);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "Ada Lima\nAlan Quito\nGrace Lima\n",
                "Lima: Ada, Grace\nQuito: Alan\n",
                true,
            ),
            case("uno", "Ada Lima\n", "Lima: Ada\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-import-type",
        title: "Importar una función",
        difficulty: Difficulty::Easy,
        topic: "módulos",
        level: 1,
        concepts: &["import", "node:fs"],
        description_md: r#"Importa `readFileSync` de `node:fs` y úsala para leer toda la entrada (`0`, con `"utf8"`). Imprime cuántas líneas con texto hay."#,
        examples: &[example("uno\n\ndos", "2")],
        constraints: &[],
        hints: &[
            r#"Las funciones con nombre se importan entre llaves: `import { x } from "…"`."#,
            "Descarta las líneas vacías con `filter`.",
        ],
        starter_code: r#"// TODO: importa readFileSync y lee la entrada.
const texto = "";

const lineas = texto.split("\n").filter((linea) => linea.trim() !== "");
console.log(lineas.length);
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const texto = readFileSync(0, "utf8");

const lineas = texto.split("\n").filter((linea) => linea.trim() !== "");
console.log(lineas.length);
"#,
        test_cases: &[
            case("ejemplo", "uno\n\ndos\n", "2\n", true),
            case("vacio", "\n", "0\n", false),
            case("tres", "a\nb\nc\n", "3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-configuracion",
        title: "Unir configuraciones",
        difficulty: Difficulty::Medium,
        topic: "módulos",
        level: 2,
        concepts: &["satisfies", "spread"],
        description_md: "Combina la configuración por defecto con la que llega en JSON: lo que llega manda, pero las propiedades desconocidas se ignoran. Imprime `puerto`, `idioma` y `depurar`, uno por línea.",
        examples: &[example(r#"{"puerto": 8080}"#, "8080\nes\nfalse")],
        constraints: &[],
        hints: &[
            "`Object.keys(POR_DEFECTO)` da las propiedades conocidas.",
            "También puedes tomarlas una a una: `cambios.puerto ?? POR_DEFECTO.puerto`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Configuracion {
  puerto: number;
  idioma: string;
  depurar: boolean;
}

const POR_DEFECTO = {
  puerto: 3000,
  idioma: "es",
  depurar: false,
} satisfies Configuracion;

function combinar(cambios: Partial<Configuracion>): Configuracion {
  // TODO: aplica los cambios.
  return POR_DEFECTO;
}

const final = combinar(JSON.parse(readFileSync(0, "utf8")));
for (const valor of Object.values(final)) console.log(valor);
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Configuracion {
  puerto: number;
  idioma: string;
  depurar: boolean;
}

const POR_DEFECTO = {
  puerto: 3000,
  idioma: "es",
  depurar: false,
} satisfies Configuracion;

function combinar(cambios: Partial<Configuracion>): Configuracion {
  return {
    puerto: cambios.puerto ?? POR_DEFECTO.puerto,
    idioma: cambios.idioma ?? POR_DEFECTO.idioma,
    depurar: cambios.depurar ?? POR_DEFECTO.depurar,
  };
}

const final = combinar(JSON.parse(readFileSync(0, "utf8")));
for (const valor of Object.values(final)) console.log(valor);
"#,
        test_cases: &[
            case("ejemplo", "{\"puerto\": 8080}\n", "8080\nes\nfalse\n", true),
            case(
                "extra",
                "{\"depurar\": true, \"color\": \"rojo\"}\n",
                "3000\nes\ntrue\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-json-seguro",
        title: "JSON que puede fallar",
        difficulty: Difficulty::Easy,
        topic: "errores",
        level: 1,
        concepts: &["try", "catch", "instanceof"],
        description_md: "Cada línea debería ser JSON. Imprime `válido` o `no válido`, sin que el programa se detenga.",
        examples: &[example("{\"a\": 1}\n{a: 1}", "válido\nno válido")],
        constraints: &[],
        hints: &[
            "`JSON.parse` lanza un `SyntaxError` si el texto no es válido.",
            "Envuelve la llamada en `try` y devuelve `false` en el `catch`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

function esJson(texto: string): boolean {
  // TODO: captura el error.
  JSON.parse(texto);
  return true;
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  console.log(esJson(linea) ? "válido" : "no válido");
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

function esJson(texto: string): boolean {
  try {
    JSON.parse(texto);
    return true;
  } catch (error) {
    if (error instanceof SyntaxError) return false;
    throw error;
  }
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  console.log(esJson(linea) ? "válido" : "no válido");
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "{\"a\": 1}\n{a: 1}\n",
                "válido\nno válido\n",
                true,
            ),
            case(
                "otros",
                "3\nhola\nnull\n",
                "válido\nno válido\nválido\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-validar-usuario",
        title: "Validar lo que llega",
        difficulty: Difficulty::Medium,
        topic: "errores",
        level: 2,
        concepts: &["unknown", "x is Tipo"],
        description_md: "Escribe `esUsuario`: el dato debe ser un objeto con un `nombre` de texto no vacío y una `edad` numérica. Imprime `NOMBRE (EDAD)` o `rechazado`.",
        examples: &[example(
            "{\"nombre\":\"Ada\",\"edad\":36}\n{\"nombre\":\"Alan\"}",
            "Ada (36)\nrechazado",
        )],
        constraints: &[],
        hints: &[
            r#"`typeof null` es `"object"`: descarta `null` aparte."#,
            r#"`"nombre" in dato` permite después leer `dato.nombre`."#,
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Usuario {
  nombre: string;
  edad: number;
}

function esUsuario(dato: unknown): dato is Usuario {
  // TODO: comprueba la forma del dato.
  return true;
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const dato: unknown = JSON.parse(linea);
  console.log(esUsuario(dato) ? `${dato.nombre} (${dato.edad})` : "rechazado");
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Usuario {
  nombre: string;
  edad: number;
}

function esUsuario(dato: unknown): dato is Usuario {
  return (
    typeof dato === "object" &&
    dato !== null &&
    "nombre" in dato &&
    typeof dato.nombre === "string" &&
    dato.nombre !== "" &&
    "edad" in dato &&
    typeof dato.edad === "number"
  );
}

for (const linea of readFileSync(0, "utf8").trim().split("\n")) {
  const dato: unknown = JSON.parse(linea);
  console.log(esUsuario(dato) ? `${dato.nombre} (${dato.edad})` : "rechazado");
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "{\"nombre\":\"Ada\",\"edad\":36}\n{\"nombre\":\"Alan\"}\n",
                "Ada (36)\nrechazado\n",
                true,
            ),
            case(
                "raros",
                "null\n\"Ada\"\n{\"nombre\":\"\",\"edad\":1}\n{\"nombre\":\"Ada\",\"edad\":\"36\"}\n",
                "rechazado\nrechazado\nrechazado\nrechazado\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-result",
        title: "El error como valor",
        difficulty: Difficulty::Hard,
        topic: "errores",
        level: 3,
        concepts: &["Result", "unión discriminada"],
        description_md: "`leerEdad` devuelve un `Result`: `{ ok: true, valor }` o `{ ok: false, error }`. Los errores son `no es un entero` y `fuera de rango` (de 0 a 130). Imprime el valor o el error.",
        examples: &[example("36,abc,200", "36\nno es un entero\nfuera de rango")],
        constraints: &[],
        hints: &[
            r#"`Number("")` da 0: trata el texto vacío aparte."#,
            "Hasta comprobar `resultado.ok`, no se puede leer `valor`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

type Result<T> = { ok: true; valor: T } | { ok: false; error: string };

function leerEdad(texto: string): Result<number> {
  // TODO: valida el texto.
  return { ok: true, valor: Number(texto) };
}

for (const texto of readFileSync(0, "utf8").trim().split(",")) {
  const resultado = leerEdad(texto);
  console.log(resultado.ok ? resultado.valor : resultado.error);
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

type Result<T> = { ok: true; valor: T } | { ok: false; error: string };

function leerEdad(texto: string): Result<number> {
  const edad = Number(texto);
  if (texto.trim() === "" || !Number.isInteger(edad)) {
    return { ok: false, error: "no es un entero" };
  }
  if (edad < 0 || edad > 130) return { ok: false, error: "fuera de rango" };
  return { ok: true, valor: edad };
}

for (const texto of readFileSync(0, "utf8").trim().split(",")) {
  const resultado = leerEdad(texto);
  console.log(resultado.ok ? resultado.valor : resultado.error);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "36,abc,200\n",
                "36\nno es un entero\nfuera de rango\n",
                true,
            ),
            case(
                "limites",
                "0,130,-1,3.5,,7\n",
                "0\n130\nfuera de rango\nno es un entero\nno es un entero\n7\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-esperar",
        title: "Tu primera promesa",
        difficulty: Difficulty::Easy,
        topic: "asincronía",
        level: 1,
        concepts: &["async", "await", "Promise<T>"],
        description_md: "Completa `saludar`: espera 10 ms con `esperar` y devuelve `Hola, NOMBRE`. Después imprime su resultado.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "Una función `async` devuelve `Promise<string>`.",
            "Sin `await` se imprimiría la promesa y no el texto.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

const esperar = (ms: number) => new Promise<void>((resolver) => setTimeout(resolver, ms));

async function saludar(nombre: string): Promise<string> {
  // TODO: espera 10 ms y devuelve el saludo.
  return "";
}

const nombre = readFileSync(0, "utf8").trim();
// TODO: imprime el texto, no la promesa.
console.log(saludar(nombre));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const esperar = (ms: number) => new Promise<void>((resolver) => setTimeout(resolver, ms));

async function saludar(nombre: string): Promise<string> {
  await esperar(10);
  return `Hola, ${nombre}`;
}

const nombre = readFileSync(0, "utf8").trim();
console.log(await saludar(nombre));
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("otro", "Alan\n", "Hola, Alan\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-a-la-vez",
        title: "Todas a la vez",
        difficulty: Difficulty::Medium,
        topic: "asincronía",
        level: 2,
        concepts: &["Promise.all"],
        description_md: "Cada consulta tarda 200 ms. Pídelas a la vez e imprime las respuestas en orden y, al final, `a la vez` si el total baja de 500 ms.",
        examples: &[example("a b c", "A B C\na la vez")],
        constraints: &[],
        hints: &[
            "Un `await` dentro del bucle hace que las esperas se sumen.",
            "`Promise.all(nombres.map(consultar))` las inicia todas y conserva el orden.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

async function consultar(nombre: string): Promise<string> {
  await new Promise<void>((resolver) => setTimeout(resolver, 200));
  return nombre.toUpperCase();
}

const nombres = readFileSync(0, "utf8").trim().split(" ");
const inicio = performance.now();

// TODO: haz que las esperas coincidan.
const respuestas: string[] = [];
for (const nombre of nombres) {
  respuestas.push(await consultar(nombre));
}

console.log(respuestas.join(" "));
console.log(performance.now() - inicio < 500 ? "a la vez" : "una tras otra");
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

async function consultar(nombre: string): Promise<string> {
  await new Promise<void>((resolver) => setTimeout(resolver, 200));
  return nombre.toUpperCase();
}

const nombres = readFileSync(0, "utf8").trim().split(" ");
const inicio = performance.now();

const respuestas = await Promise.all(nombres.map(consultar));

console.log(respuestas.join(" "));
console.log(performance.now() - inicio < 500 ? "a la vez" : "una tras otra");
"#,
        test_cases: &[
            case("ejemplo", "a b c\n", "A B C\na la vez\n", true),
            case("cinco", "v w x y z\n", "V W X Y Z\na la vez\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-algunas-fallan",
        title: "Algunas fallan",
        difficulty: Difficulty::Hard,
        topic: "asincronía",
        level: 3,
        concepts: &["Promise.allSettled"],
        description_md: "Los servicios que empiezan por `x` fallan. Imprime una línea por servicio, en orden: `NOMBRE: ok` o `NOMBRE: MENSAJE`, sin que un fallo afecte a los demás.",
        examples: &[example(
            "api xpagos correo",
            "api: ok\nxpagos: sin respuesta\ncorreo: ok",
        )],
        constraints: &[],
        hints: &[
            "`Promise.allSettled` espera a todas y nunca falla.",
            r#"Cada resultado tiene `status`: `"fulfilled"` con `value` o `"rejected"` con `reason`."#,
            "`reason` puede ser cualquier cosa: comprueba si es un `Error`.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

async function consultar(nombre: string): Promise<string> {
  if (nombre.startsWith("x")) throw new Error("sin respuesta");
  return "ok";
}

const nombres = readFileSync(0, "utf8").trim().split(" ");
// TODO: no dejes que un fallo detenga el programa.
const respuestas = await Promise.all(nombres.map(consultar));
respuestas.forEach((respuesta, i) => console.log(`${nombres[i]}: ${respuesta}`));
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

async function consultar(nombre: string): Promise<string> {
  if (nombre.startsWith("x")) throw new Error("sin respuesta");
  return "ok";
}

const nombres = readFileSync(0, "utf8").trim().split(" ");
const resultados = await Promise.allSettled(nombres.map(consultar));
resultados.forEach((resultado, i) => {
  if (resultado.status === "fulfilled") {
    console.log(`${nombres[i]}: ${resultado.value}`);
  } else {
    const { reason } = resultado;
    console.log(`${nombres[i]}: ${reason instanceof Error ? reason.message : reason}`);
  }
});
"#,
        test_cases: &[
            case(
                "ejemplo",
                "api xpagos correo\n",
                "api: ok\nxpagos: sin respuesta\ncorreo: ok\n",
                true,
            ),
            case(
                "todas",
                "xa xb\n",
                "xa: sin respuesta\nxb: sin respuesta\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-traducir",
        title: "Claves de un objeto",
        difficulty: Difficulty::Easy,
        topic: "tipos avanzados",
        level: 1,
        concepts: &["keyof", "typeof"],
        description_md: "Completa `esClave`, que comprueba si un texto es una clave de `TEXTOS`, y traduce cada palabra. Las desconocidas se imprimen entre `?`.",
        examples: &[example("hola pan gracias", "hello\n?pan?\nthanks")],
        constraints: &[],
        hints: &[
            "`keyof typeof TEXTOS` es la unión de sus claves.",
            "`Object.hasOwn(TEXTOS, texto)` comprueba si existe la clave.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

const TEXTOS = { hola: "hello", adios: "bye", gracias: "thanks" };
type Clave = keyof typeof TEXTOS;

function esClave(texto: string): texto is Clave {
  // TODO
  return false;
}

for (const palabra of readFileSync(0, "utf8").trim().split(" ")) {
  console.log(esClave(palabra) ? TEXTOS[palabra] : `?${palabra}?`);
}
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

const TEXTOS = { hola: "hello", adios: "bye", gracias: "thanks" };
type Clave = keyof typeof TEXTOS;

function esClave(texto: string): texto is Clave {
  return Object.hasOwn(TEXTOS, texto);
}

for (const palabra of readFileSync(0, "utf8").trim().split(" ")) {
  console.log(esClave(palabra) ? TEXTOS[palabra] : `?${palabra}?`);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "hola pan gracias\n",
                "hello\n?pan?\nthanks\n",
                true,
            ),
            case("herencia", "toString adios\n", "?toString?\nbye\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "ts-errores-formulario",
        title: "Un error por campo",
        difficulty: Difficulty::Medium,
        topic: "tipos avanzados",
        level: 2,
        concepts: &["tipo mapeado", "keyof"],
        description_md: "Define `Errores<T>`: las mismas propiedades que `T`, opcionales y con un texto. Después valida: `correo` debe tener `@` (`correo no válido`) y `edad`, ser 18 o más (`menor de edad`). Imprime `CAMPO: MENSAJE` o `ok`.",
        examples: &[example(
            r#"{"correo":"ada","edad":12}"#,
            "correo: correo no válido\nedad: menor de edad",
        )],
        constraints: &[],
        hints: &[
            "Un tipo mapeado recorre las claves: `{ [K in keyof T]?: string }`.",
            "`Object.entries(errores)` da las parejas para imprimirlas.",
        ],
        starter_code: r#"import { readFileSync } from "node:fs";

interface Registro {
  correo: string;
  edad: number;
}

// TODO: hazlo depender de T.
type Errores<T> = { [clave: string]: string };

function validar(datos: Registro): Errores<Registro> {
  const errores: Errores<Registro> = {};
  // TODO: rellena los errores.
  return errores;
}

const lista = Object.entries(validar(JSON.parse(readFileSync(0, "utf8"))));
for (const [campo, mensaje] of lista) console.log(`${campo}: ${mensaje}`);
if (lista.length === 0) console.log("ok");
"#,
        reference_solution: r#"import { readFileSync } from "node:fs";

interface Registro {
  correo: string;
  edad: number;
}

type Errores<T> = { [K in keyof T]?: string };

function validar(datos: Registro): Errores<Registro> {
  const errores: Errores<Registro> = {};
  if (!datos.correo.includes("@")) errores.correo = "correo no válido";
  if (datos.edad < 18) errores.edad = "menor de edad";
  return errores;
}

const lista = Object.entries(validar(JSON.parse(readFileSync(0, "utf8"))));
for (const [campo, mensaje] of lista) console.log(`${campo}: ${mensaje}`);
if (lista.length === 0) console.log("ok");
"#,
        test_cases: &[
            case(
                "ejemplo",
                "{\"correo\":\"ada\",\"edad\":12}\n",
                "correo: correo no válido\nedad: menor de edad\n",
                true,
            ),
            case(
                "bien",
                "{\"correo\":\"ada@ejemplo.com\",\"edad\":18}\n",
                "ok\n",
                false,
            ),
            case(
                "uno",
                "{\"correo\":\"a@b\",\"edad\":3}\n",
                "edad: menor de edad\n",
                false,
            ),
        ],
    },
];

const PATHS: &[PathSeed] = &[PathSeed {
    slug: PATH,
    title: "Práctica de TypeScript",
    description: "Ejercicios de cada lección de la ruta de TypeScript.",
    level: 1,
}];

/// Catálogo de TypeScript: solo ejercicios.
pub fn typescript_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "typescript",
            name: "TypeScript",
            sdk_command: "node",
        },
        paths: PATHS,
        lessons: &[],
        exercises: EXERCISES,
    }
}
