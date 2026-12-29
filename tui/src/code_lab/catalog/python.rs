//! Ejercicios de Python.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.

use crate::code_lab::catalog::{CatalogSeed, ExerciseSeed, LanguageSeed, PathSeed, case, example};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "python-practica";

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-saludo",
        title: "Saludo con nombre",
        difficulty: Difficulty::Easy,
        topic: "entrada y salida",
        level: 1,
        concepts: &["input", "print", "f-string"],
        description_md: "Lee un nombre e imprime `Hola, NOMBRE`.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "`input()` lee una línea y la devuelve como texto.",
            r#"En una f-string, las llaves insertan un valor: `f"Hola, {nombre}"`."#,
        ],
        starter_code: r#"nombre = input()

# TODO: imprime el saludo.
"#,
        reference_solution: r#"nombre = input()

print(f"Hola, {nombre}")
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("compuesto", "Ana María\n", "Hola, Ana María\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-media-con-decimales",
        title: "Media con dos decimales",
        difficulty: Difficulty::Easy,
        topic: "números",
        level: 1,
        concepts: &["float", "formato"],
        description_md: "Lee tres números en una línea e imprime su media con dos decimales.",
        examples: &[example("4 5 7", "5.33")],
        constraints: &[],
        hints: &[
            "Convierte cada texto con `float`.",
            r#"`f"{valor:.2f}"` muestra dos decimales."#,
        ],
        starter_code: r#"a, b, c = input().split()

# TODO: calcula la media e imprímela con dos decimales.
"#,
        reference_solution: r#"a, b, c = input().split()

media = (float(a) + float(b) + float(c)) / 3
print(f"{media:.2f}")
"#,
        test_cases: &[
            case("ejemplo", "4 5 7\n", "5.33\n", true),
            case("decimales", "1.5 2.5 3.5\n", "2.50\n", false),
            case("negativos", "-3 0 3\n", "0.00\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-iniciales",
        title: "Iniciales de un nombre",
        difficulty: Difficulty::Easy,
        topic: "texto",
        level: 1,
        concepts: &["split", "upper", "índices"],
        description_md: "Lee un nombre completo e imprime sus iniciales en mayúsculas, cada una seguida de un punto y sin espacios.",
        examples: &[example("ada king lovelace", "A.K.L.")],
        constraints: &[],
        hints: &[
            "`split()` separa el texto en palabras.",
            "La primera letra de una palabra es `palabra[0]`.",
        ],
        starter_code: r#"nombre = input()

# TODO: imprime las iniciales.
"#,
        reference_solution: r#"nombre = input()

iniciales = ""
for palabra in nombre.split():
    iniciales += palabra[0].upper() + "."
print(iniciales)
"#,
        test_cases: &[
            case("ejemplo", "ada king lovelace\n", "A.K.L.\n", true),
            case("una", "Guido\n", "G.\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-palindromo",
        title: "Palíndromo",
        difficulty: Difficulty::Medium,
        topic: "rebanadas",
        level: 2,
        concepts: &["rebanadas", "lower", "replace"],
        description_md: "Lee una frase e imprime `si` si se lee igual al derecho y al revés, sin contar espacios ni mayúsculas. Si no, imprime `no`.",
        examples: &[example("Anita lava la tina", "si")],
        constraints: &[],
        hints: &[
            r#"Prepara primero el texto: `lower()` y `replace(" ", "")`."#,
            "`texto[::-1]` devuelve el texto al revés.",
        ],
        starter_code: r#"frase = input()

# TODO: imprime `si` o `no`.
"#,
        reference_solution: r#"frase = input()

limpia = frase.lower().replace(" ", "")
print("si" if limpia == limpia[::-1] else "no")
"#,
        test_cases: &[
            case("ejemplo", "Anita lava la tina\n", "si\n", true),
            case("no", "hola\n", "no\n", false),
            case("letra", "a\n", "si\n", false),
            case("casi", "reconocerlo\n", "no\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-calificacion",
        title: "Calificación",
        difficulty: Difficulty::Easy,
        topic: "condicionales",
        level: 1,
        concepts: &["if", "elif", "else"],
        description_md: "Lee una nota entera de 0 a 20 e imprime `excelente` (18 o más), `aprobado` (11 o más) o `desaprobado`.",
        examples: &[example("15", "aprobado")],
        constraints: &[],
        hints: &[
            "Empieza por la condición más alta: así cada `elif` solo mira su límite inferior.",
            "Comprueba los límites: 11 y 18.",
        ],
        starter_code: r#"nota = int(input())

# TODO: imprime la calificación.
"#,
        reference_solution: r#"nota = int(input())

if nota >= 18:
    print("excelente")
elif nota >= 11:
    print("aprobado")
else:
    print("desaprobado")
"#,
        test_cases: &[
            case("ejemplo", "15\n", "aprobado\n", true),
            case("excelente", "18\n", "excelente\n", false),
            case("limite", "11\n", "aprobado\n", false),
            case("suspenso", "10\n", "desaprobado\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-tabla-de-multiplicar",
        title: "Tabla de multiplicar",
        difficulty: Difficulty::Easy,
        topic: "bucles",
        level: 1,
        concepts: &["for", "range"],
        description_md: "Lee un número `n` e imprime su tabla del 1 al 5, con el formato `n x i = r`.",
        examples: &[example(
            "3",
            "3 x 1 = 3\n3 x 2 = 6\n3 x 3 = 9\n3 x 4 = 12\n3 x 5 = 15",
        )],
        constraints: &[],
        hints: &["`range(1, 6)` va de 1 a 5: el final no se incluye."],
        starter_code: r#"n = int(input())

# TODO: imprime cinco líneas.
"#,
        reference_solution: r#"n = int(input())

for i in range(1, 6):
    print(f"{n} x {i} = {n * i}")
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
        slug: "py-piedra-papel-tijera",
        title: "Piedra, papel o tijera",
        difficulty: Difficulty::Medium,
        topic: "condicionales",
        level: 2,
        concepts: &["diccionario", "condiciones"],
        description_md: "Lee dos jugadas en una línea: la tuya y la del rival. Imprime `ganas`, `pierdes` o `empate`.",
        examples: &[example("papel piedra", "ganas")],
        constraints: &[],
        hints: &[
            "Comprueba primero el empate.",
            "Un diccionario con lo que vence cada jugada evita escribir todas las combinaciones.",
        ],
        starter_code: r#"yo, rival = input().split()

# TODO: imprime el resultado.
"#,
        reference_solution: r#"yo, rival = input().split()

gana_a = {"piedra": "tijera", "papel": "piedra", "tijera": "papel"}
if yo == rival:
    print("empate")
elif gana_a[yo] == rival:
    print("ganas")
else:
    print("pierdes")
"#,
        test_cases: &[
            case("ejemplo", "papel piedra\n", "ganas\n", true),
            case("pierdes", "papel tijera\n", "pierdes\n", false),
            case("empate", "piedra piedra\n", "empate\n", false),
            case("tijera", "tijera papel\n", "ganas\n", false),
            case("piedra", "piedra papel\n", "pierdes\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-busqueda-binaria",
        title: "Búsqueda binaria",
        difficulty: Difficulty::Hard,
        topic: "bucles",
        level: 3,
        concepts: &["while", "búsqueda"],
        description_md: "La primera línea trae números enteros distintos y ordenados de menor a mayor; la segunda, el número buscado. Imprime su posición, desde 0, o `-1` si no está.",
        examples: &[example("1 3 5 8 13 21\n13", "4")],
        constraints: &[
            "`list.index` también lo resolvería, pero recorre la lista entera: practica el algoritmo.",
        ],
        hints: &[
            "Guarda los dos extremos de la zona donde aún puede estar.",
            "Compara con el elemento central y descarta la mitad que no sirve.",
            "El bucle sigue mientras `bajo <= alto`.",
        ],
        starter_code: r#"numeros = [int(texto) for texto in input().split()]
objetivo = int(input())

# TODO: busca partiendo la lista por la mitad en cada vuelta.
"#,
        reference_solution: r#"numeros = [int(texto) for texto in input().split()]
objetivo = int(input())

bajo, alto = 0, len(numeros) - 1
posicion = -1
while bajo <= alto:
    medio = (bajo + alto) // 2
    if numeros[medio] == objetivo:
        posicion = medio
        break
    if numeros[medio] < objetivo:
        bajo = medio + 1
    else:
        alto = medio - 1
print(posicion)
"#,
        test_cases: &[
            case("ejemplo", "1 3 5 8 13 21\n13\n", "4\n", true),
            case("ausente", "1 3 5 8 13 21\n7\n", "-1\n", false),
            case("primero", "2 4\n2\n", "0\n", false),
            case("ultimo", "2 4 6\n6\n", "2\n", false),
            case("uno", "5\n9\n", "-1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-valor-por-defecto",
        title: "Valor por defecto",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["def", "valor por defecto"],
        description_md: "Completa `linea(ancho, simbolo)` para que devuelva el símbolo repetido `ancho` veces. Si no se indica símbolo, usa `-`.",
        examples: &[example("5 *", "*****")],
        constraints: &[],
        hints: &[
            r#"El valor por defecto se escribe en la cabecera: `simbolo="-"`."#,
            "Un texto se puede multiplicar por un número.",
        ],
        starter_code: r#"def linea(ancho, simbolo):
    # TODO: da un valor por defecto a `simbolo` y devuelve la línea.
    return ""


datos = input().split()
if len(datos) == 2:
    print(linea(int(datos[0]), datos[1]))
else:
    print(linea(int(datos[0])))
"#,
        reference_solution: r#"def linea(ancho, simbolo="-"):
    return simbolo * ancho


datos = input().split()
if len(datos) == 2:
    print(linea(int(datos[0]), datos[1]))
else:
    print(linea(int(datos[0])))
"#,
        test_cases: &[
            case("ejemplo", "5 *\n", "*****\n", true),
            case("defecto", "3\n", "---\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-extremos",
        title: "Menor y mayor",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["return", "tupla"],
        description_md: "Escribe `extremos(numeros)`, que devuelva a la vez el menor y el mayor. El programa los imprime separados por un espacio.",
        examples: &[example("4 9 1", "1 9")],
        constraints: &[],
        hints: &[
            "`return a, b` devuelve una tupla.",
            "`min` y `max` aceptan una lista.",
        ],
        starter_code: r#"def extremos(numeros):
    # TODO: devuelve el menor y el mayor.
    return None, None


numeros = [int(texto) for texto in input().split()]
menor, mayor = extremos(numeros)
print(menor, mayor)
"#,
        reference_solution: r#"def extremos(numeros):
    return min(numeros), max(numeros)


numeros = [int(texto) for texto in input().split()]
menor, mayor = extremos(numeros)
print(menor, mayor)
"#,
        test_cases: &[
            case("ejemplo", "4 9 1\n", "1 9\n", true),
            case("uno", "7\n", "7 7\n", false),
            case("negativos", "-5 -2 -9\n", "-9 -2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-suma-de-cifras",
        title: "Suma de cifras recursiva",
        difficulty: Difficulty::Medium,
        topic: "recursividad",
        level: 2,
        concepts: &["recursividad", "caso base"],
        description_md: "Escribe `suma_cifras(n)` con recursividad: la suma de las cifras de un entero no negativo.",
        examples: &[example("1234", "10")],
        constraints: &[],
        hints: &[
            "Caso base: un número de una sola cifra es su propia suma.",
            "`n % 10` es la última cifra y `n // 10`, el resto del número.",
        ],
        starter_code: r#"def suma_cifras(n):
    # TODO: caso base y llamada recursiva.
    return 0


print(suma_cifras(int(input())))
"#,
        reference_solution: r#"def suma_cifras(n):
    if n < 10:
        return n
    return n % 10 + suma_cifras(n // 10)


print(suma_cifras(int(input())))
"#,
        test_cases: &[
            case("ejemplo", "1234\n", "10\n", true),
            case("una", "7\n", "7\n", false),
            case("ceros", "9009\n", "18\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-ordenar-productos",
        title: "Ordenar productos",
        difficulty: Difficulty::Medium,
        topic: "lambda",
        level: 2,
        concepts: &["lambda", "sorted", "key"],
        description_md: "Cada línea trae un producto y su precio entero. Imprime los nombres del más barato al más caro, uno por línea. Con el mismo precio, por orden alfabético.",
        examples: &[example(
            "camisa 100\ngorra 40\npantalon 300",
            "gorra\ncamisa\npantalon",
        )],
        constraints: &[],
        hints: &[
            "`sorted` acepta `key`, una función que devuelve por qué ordenar.",
            "Si `key` devuelve una tupla, el segundo valor desempata.",
        ],
        starter_code: r#"import sys

productos = []
for linea in sys.stdin:
    nombre, precio = linea.split()
    productos.append((nombre, int(precio)))

# TODO: ordena los productos e imprime sus nombres.
"#,
        reference_solution: r#"import sys

productos = []
for linea in sys.stdin:
    nombre, precio = linea.split()
    productos.append((nombre, int(precio)))

for nombre, _ in sorted(productos, key=lambda producto: (producto[1], producto[0])):
    print(nombre)
"#,
        test_cases: &[
            case(
                "ejemplo",
                "camisa 100\ngorra 40\npantalon 300\n",
                "gorra\ncamisa\npantalon\n",
                true,
            ),
            case(
                "empate",
                "uva 5\npera 5\nkiwi 2\n",
                "kiwi\npera\nuva\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-sin-repetidos",
        title: "Quitar repetidos",
        difficulty: Difficulty::Easy,
        topic: "listas",
        level: 1,
        concepts: &["list", "append", "in"],
        description_md: "Lee varias palabras e imprímelas sin repetir, en el orden en que aparecieron por primera vez.",
        examples: &[example("sol mar sol luz mar", "sol mar luz")],
        constraints: &[],
        hints: &[
            "Recorre las palabras y añade cada una solo si aún no está.",
            "Un `set` quita repetidos, pero no conserva el orden.",
        ],
        starter_code: r#"palabras = input().split()

# TODO: imprime las palabras sin repetir.
"#,
        reference_solution: r#"palabras = input().split()

unicas = []
for palabra in palabras:
    if palabra not in unicas:
        unicas.append(palabra)
print(" ".join(unicas))
"#,
        test_cases: &[
            case("ejemplo", "sol mar sol luz mar\n", "sol mar luz\n", true),
            case("todas", "a a a\n", "a\n", false),
            case("ninguna", "c b a\n", "c b a\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-en-comun",
        title: "Elementos en común",
        difficulty: Difficulty::Easy,
        topic: "conjuntos",
        level: 1,
        concepts: &["set", "intersección"],
        description_md: "Lee dos líneas de palabras. Imprime las que están en ambas, en orden alfabético, o `ninguna`.",
        examples: &[example("col mex bol\nper bol col", "bol col")],
        constraints: &[],
        hints: &[
            "`set(lista)` crea un conjunto y `&` calcula la intersección.",
            "`sorted` devuelve una lista ordenada.",
        ],
        starter_code: r#"a = input().split()
b = input().split()

# TODO: imprime las palabras comunes.
"#,
        reference_solution: r#"a = input().split()
b = input().split()

comunes = sorted(set(a) & set(b))
print(" ".join(comunes) if comunes else "ninguna")
"#,
        test_cases: &[
            case("ejemplo", "col mex bol\nper bol col\n", "bol col\n", true),
            case("ninguna", "a b\nc d\n", "ninguna\n", false),
            case("repetidas", "x x y\nx z\n", "x\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-pares-al-cuadrado",
        title: "Pares al cuadrado",
        difficulty: Difficulty::Medium,
        topic: "comprensiones",
        level: 2,
        concepts: &["comprehension", "filtro"],
        description_md: "Lee varios enteros e imprime el cuadrado de los pares, en el mismo orden y separados por espacios. Si no hay ninguno, imprime `ninguno`.",
        examples: &[example("1 2 3 4", "4 16")],
        constraints: &[],
        hints: &[
            "`[expresión for n in lista if condición]`.",
            "`join` necesita textos: convierte cada número con `str`.",
        ],
        starter_code: r#"numeros = [int(texto) for texto in input().split()]

# TODO: crea la lista con una comprensión e imprímela.
"#,
        reference_solution: r#"numeros = [int(texto) for texto in input().split()]

cuadrados = [n ** 2 for n in numeros if n % 2 == 0]
print(" ".join(str(n) for n in cuadrados) or "ninguno")
"#,
        test_cases: &[
            case("ejemplo", "1 2 3 4\n", "4 16\n", true),
            case("ninguno", "1 3\n", "ninguno\n", false),
            case("cero", "0 5 -2\n", "0 4\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-contar-palabras",
        title: "Contar palabras",
        difficulty: Difficulty::Medium,
        topic: "diccionarios",
        level: 2,
        concepts: &["dict", "get", "sorted"],
        description_md: "Lee una frase e imprime cada palabra en minúsculas con las veces que aparece, `palabra: n`, en orden alfabético.",
        examples: &[example("sol mar Sol", "mar: 1\nsol: 2")],
        constraints: &[],
        hints: &[
            "`conteo[palabra] = conteo.get(palabra, 0) + 1` funciona también la primera vez.",
            "`sorted(diccionario)` ordena las claves.",
        ],
        starter_code: r#"palabras = input().lower().split()

# TODO: cuenta y muestra las palabras.
"#,
        reference_solution: r#"palabras = input().lower().split()

conteo = {}
for palabra in palabras:
    conteo[palabra] = conteo.get(palabra, 0) + 1
for palabra in sorted(conteo):
    print(f"{palabra}: {conteo[palabra]}")
"#,
        test_cases: &[
            case("ejemplo", "sol mar Sol\n", "mar: 1\nsol: 2\n", true),
            case("una", "hola\n", "hola: 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-agrupar-por-inicial",
        title: "Agrupar por inicial",
        difficulty: Difficulty::Hard,
        topic: "diccionarios",
        level: 3,
        concepts: &["setdefault", "listas anidadas"],
        description_md: "Lee varias palabras en minúsculas y agrúpalas por su primera letra. Imprime cada grupo como `a: ana, ave`, con las letras y las palabras en orden alfabético.",
        examples: &[example("sol ave mar ana", "a: ana, ave\nm: mar\ns: sol")],
        constraints: &[],
        hints: &[
            "Usa un diccionario cuya clave sea la letra y cuyo valor sea una lista.",
            "`grupos.setdefault(letra, []).append(palabra)` crea la lista la primera vez.",
        ],
        starter_code: r#"palabras = input().split()

# TODO: agrupa e imprime.
"#,
        reference_solution: r#"palabras = input().split()

grupos = {}
for palabra in palabras:
    grupos.setdefault(palabra[0], []).append(palabra)
for letra in sorted(grupos):
    print(f"{letra}: {', '.join(sorted(grupos[letra]))}")
"#,
        test_cases: &[
            case(
                "ejemplo",
                "sol ave mar ana\n",
                "a: ana, ave\nm: mar\ns: sol\n",
                true,
            ),
            case("uno", "luz luna\n", "l: luna, luz\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-hipotenusa",
        title: "Hipotenusa",
        difficulty: Difficulty::Easy,
        topic: "módulos",
        level: 1,
        concepts: &["import", "math"],
        description_md: "Lee los dos catetos de un triángulo rectángulo e imprime la hipotenusa con dos decimales. Usa el módulo `math`.",
        examples: &[example("3 4", "5.00")],
        constraints: &[],
        hints: &[
            "Importa el módulo al principio del archivo.",
            "`math.hypot(a, b)` o `math.sqrt(a ** 2 + b ** 2)`.",
        ],
        starter_code: r#"a, b = [float(texto) for texto in input().split()]

# TODO: importa math e imprime la hipotenusa.
"#,
        reference_solution: r#"import math

a, b = [float(texto) for texto in input().split()]

print(f"{math.hypot(a, b):.2f}")
"#,
        test_cases: &[
            case("ejemplo", "3 4\n", "5.00\n", true),
            case("decimales", "1 1\n", "1.41\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-sumar-numeros-del-texto",
        title: "Números dentro de un texto",
        difficulty: Difficulty::Medium,
        topic: "expresiones regulares",
        level: 2,
        concepts: &["re", "findall"],
        description_md: "Lee una frase e imprime la suma de los números enteros positivos que contiene. Si no hay ninguno, imprime `0`.",
        examples: &[example("tengo 3 gatos y 12 peces", "15")],
        constraints: &[],
        hints: &[
            r#"`re.findall(r"[0-9]+", texto)` devuelve los números como textos."#,
            "`sum` acepta un generador: `sum(int(n) for n in lista)`.",
        ],
        starter_code: r#"import re

texto = input()

# TODO: suma los números del texto.
"#,
        reference_solution: r#"import re

texto = input()

print(sum(int(numero) for numero in re.findall(r"[0-9]+", texto)))
"#,
        test_cases: &[
            case("ejemplo", "tengo 3 gatos y 12 peces\n", "15\n", true),
            case("ninguno", "sin cifras\n", "0\n", false),
            case("pegados", "a10b20\n", "30\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-dias-entre-fechas",
        title: "Días entre dos fechas",
        difficulty: Difficulty::Medium,
        topic: "fechas",
        level: 2,
        concepts: &["datetime", "date"],
        description_md: "Lee dos fechas con formato `AAAA-MM-DD` e imprime cuántos días hay entre ellas, siempre en positivo.",
        examples: &[example("2024-01-01 2024-02-01", "31")],
        constraints: &[],
        hints: &[
            "`date.fromisoformat(texto)` crea la fecha.",
            "Restar dos fechas da un objeto con el atributo `days`.",
            "`abs` quita el signo.",
        ],
        starter_code: r#"from datetime import date

a, b = input().split()

# TODO: imprime los días que las separan.
"#,
        reference_solution: r#"from datetime import date

a, b = input().split()

print(abs((date.fromisoformat(b) - date.fromisoformat(a)).days))
"#,
        test_cases: &[
            case("ejemplo", "2024-01-01 2024-02-01\n", "31\n", true),
            case("bisiesto", "2024-02-28 2024-03-01\n", "2\n", false),
            case("inverso", "2024-01-10 2024-01-01\n", "9\n", false),
            case("misma", "2024-05-05 2024-05-05\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-division-segura",
        title: "División segura",
        difficulty: Difficulty::Easy,
        topic: "excepciones",
        level: 1,
        concepts: &["try", "except", "ZeroDivisionError"],
        description_md: "Lee dos valores e imprime el resultado de dividir el primero entre el segundo con dos decimales. Si alguno no es un número imprime `dato no válido`; si el divisor es cero, `no se puede dividir entre cero`.",
        examples: &[example("7 2", "3.50")],
        constraints: &[],
        hints: &[
            r#"`float("hola")` lanza `ValueError`."#,
            "Un `try` puede tener varios `except`.",
        ],
        starter_code: r#"a, b = input().split()

# TODO: divide y trata los dos errores posibles.
"#,
        reference_solution: r#"a, b = input().split()

try:
    print(f"{float(a) / float(b):.2f}")
except ValueError:
    print("dato no válido")
except ZeroDivisionError:
    print("no se puede dividir entre cero")
"#,
        test_cases: &[
            case("ejemplo", "7 2\n", "3.50\n", true),
            case("cero", "5 0\n", "no se puede dividir entre cero\n", false),
            case("texto", "5 hola\n", "dato no válido\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-sumar-validos",
        title: "Sumar solo lo válido",
        difficulty: Difficulty::Easy,
        topic: "excepciones",
        level: 1,
        concepts: &["try", "ValueError", "bucle"],
        description_md: "Lee varios datos en una línea. Imprime la suma de los que sean enteros y cuántos se descartaron, separados por un espacio.",
        examples: &[example("3 x 4 2.5", "7 2")],
        constraints: &[],
        hints: &["Pon el `try` dentro del bucle: así un dato malo no detiene a los demás."],
        starter_code: r#"datos = input().split()

# TODO: suma los enteros y cuenta los descartados.
"#,
        reference_solution: r#"datos = input().split()

suma = 0
descartados = 0
for dato in datos:
    try:
        suma += int(dato)
    except ValueError:
        descartados += 1
print(suma, descartados)
"#,
        test_cases: &[
            case("ejemplo", "3 x 4 2.5\n", "7 2\n", true),
            case("todos", "1 2 3\n", "6 0\n", false),
            case("ninguno", "a b\n", "0 2\n", false),
            case("negativo", "-5 5\n", "0 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-excepcion-propia",
        title: "Excepción propia",
        difficulty: Difficulty::Medium,
        topic: "excepciones",
        level: 2,
        concepts: &["raise", "class", "Exception"],
        description_md: "Define `SaldoInsuficiente` y haz que `retirar(saldo, cantidad)` la lance si no hay bastante dinero. Si todo va bien, el programa imprime el saldo restante; si no, `faltan N`.",
        examples: &[example("100 130", "faltan 30")],
        constraints: &[],
        hints: &[
            "`class SaldoInsuficiente(Exception): pass` basta para crearla.",
            "El texto que pasas al lanzarla se obtiene con `print(error)`.",
        ],
        starter_code: r#"# TODO: define SaldoInsuficiente.


def retirar(saldo, cantidad):
    # TODO: lanza la excepción si falta dinero.
    return saldo - cantidad


saldo, cantidad = [int(texto) for texto in input().split()]
# TODO: captura la excepción e imprime cuánto falta.
print(retirar(saldo, cantidad))
"#,
        reference_solution: r#"class SaldoInsuficiente(Exception):
    pass


def retirar(saldo, cantidad):
    if cantidad > saldo:
        raise SaldoInsuficiente(f"faltan {cantidad - saldo}")
    return saldo - cantidad


saldo, cantidad = [int(texto) for texto in input().split()]
try:
    print(retirar(saldo, cantidad))
except SaldoInsuficiente as error:
    print(error)
"#,
        test_cases: &[
            case("ejemplo", "100 130\n", "faltan 30\n", true),
            case("suficiente", "100 40\n", "60\n", false),
            case("exacto", "50 50\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-leer-csv",
        title: "Población por continente",
        difficulty: Difficulty::Hard,
        topic: "archivos",
        level: 3,
        concepts: &["csv", "DictReader", "dict"],
        description_md: "La entrada es un CSV con las columnas `pais,continente,poblacion`. Imprime la población total de cada continente, `Continente: total`, en orden alfabético. Ignora las filas cuya población no sea un número entero.",
        examples: &[example(
            "pais,continente,poblacion\nPerú,América,34\nChile,América,19\nItalia,Europa,59",
            "América: 53\nEuropa: 59",
        )],
        constraints: &[],
        hints: &[
            "`csv.DictReader(sys.stdin)` usa la primera línea como claves.",
            "Todos los valores llegan como texto.",
            "Combina el `try` con un diccionario de totales.",
        ],
        starter_code: r#"import csv
import sys

filas = csv.DictReader(sys.stdin)

# TODO: suma la población por continente.
"#,
        reference_solution: r#"import csv
import sys

filas = csv.DictReader(sys.stdin)

totales = {}
for fila in filas:
    try:
        poblacion = int(fila["poblacion"])
    except ValueError:
        continue
    continente = fila["continente"]
    totales[continente] = totales.get(continente, 0) + poblacion
for continente in sorted(totales):
    print(f"{continente}: {totales[continente]}")
"#,
        test_cases: &[
            case(
                "ejemplo",
                "pais,continente,poblacion\nPerú,América,34\nChile,América,19\nItalia,Europa,59\n",
                "América: 53\nEuropa: 59\n",
                true,
            ),
            case(
                "incompleta",
                "pais,continente,poblacion\nA,Asia,10\nB,Asia,\nC,Asia,x\n",
                "Asia: 10\n",
                false,
            ),
            case(
                "comillas",
                "pais,continente,poblacion\n\"Congo, R. D.\",África,102\n",
                "África: 102\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-rectangulo",
        title: "Clase Rectángulo",
        difficulty: Difficulty::Easy,
        topic: "clases",
        level: 1,
        concepts: &["class", "__init__", "self"],
        description_md: "Completa la clase `Rectangulo`: guarda `ancho` y `alto`, y los métodos `area` y `perimetro` devuelven su valor.",
        examples: &[example("3 4", "12 14")],
        constraints: &[],
        hints: &[
            "Guarda los datos en el objeto: `self.ancho = ancho`.",
            "Dentro de los métodos se leen con `self.ancho`.",
        ],
        starter_code: r#"class Rectangulo:
    def __init__(self, ancho, alto):
        # TODO: guarda los datos.
        pass

    def area(self):
        # TODO
        return 0

    def perimetro(self):
        # TODO
        return 0


ancho, alto = [int(texto) for texto in input().split()]
figura = Rectangulo(ancho, alto)
print(figura.area(), figura.perimetro())
"#,
        reference_solution: r#"class Rectangulo:
    def __init__(self, ancho, alto):
        self.ancho = ancho
        self.alto = alto

    def area(self):
        return self.ancho * self.alto

    def perimetro(self):
        return 2 * (self.ancho + self.alto)


ancho, alto = [int(texto) for texto in input().split()]
figura = Rectangulo(ancho, alto)
print(figura.area(), figura.perimetro())
"#,
        test_cases: &[
            case("ejemplo", "3 4\n", "12 14\n", true),
            case("cuadrado", "5 5\n", "25 20\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-cuenta-bancaria",
        title: "Cuenta bancaria",
        difficulty: Difficulty::Medium,
        topic: "clases",
        level: 2,
        concepts: &["estado", "métodos", "ValueError"],
        description_md: "Cada línea es una operación: `ingresar N` o `retirar N`. Escribe una clase `Cuenta` que empiece en 0 y rechace con `ValueError` las cantidades que no sean positivas y los retiros sin saldo. Imprime `rechazada` por cada operación no válida y, al final, `saldo: N`.",
        examples: &[example(
            "ingresar 100\nretirar 30\nretirar 500",
            "rechazada\nsaldo: 70",
        )],
        constraints: &[],
        hints: &[
            "La clase valida y lanza el error; el programa lo captura y avisa.",
            "`getattr(cuenta, operacion)(cantidad)` llama al método por su nombre, aunque un `if` también sirve.",
        ],
        starter_code: r#"import sys


class Cuenta:
    def __init__(self):
        self.saldo = 0

    # TODO: métodos ingresar y retirar.


cuenta = Cuenta()
for linea in sys.stdin:
    operacion, cantidad = linea.split()
    # TODO: aplica la operación y trata los errores.
print(f"saldo: {cuenta.saldo}")
"#,
        reference_solution: r#"import sys


class Cuenta:
    def __init__(self):
        self.saldo = 0

    def ingresar(self, cantidad):
        if cantidad <= 0:
            raise ValueError("cantidad no válida")
        self.saldo += cantidad

    def retirar(self, cantidad):
        if cantidad <= 0 or cantidad > self.saldo:
            raise ValueError("cantidad no válida")
        self.saldo -= cantidad


cuenta = Cuenta()
for linea in sys.stdin:
    operacion, cantidad = linea.split()
    try:
        if operacion == "ingresar":
            cuenta.ingresar(int(cantidad))
        else:
            cuenta.retirar(int(cantidad))
    except ValueError:
        print("rechazada")
print(f"saldo: {cuenta.saldo}")
"#,
        test_cases: &[
            case(
                "ejemplo",
                "ingresar 100\nretirar 30\nretirar 500\n",
                "rechazada\nsaldo: 70\n",
                true,
            ),
            case(
                "negativa",
                "ingresar -5\ningresar 10\n",
                "rechazada\nsaldo: 10\n",
                false,
            ),
            case("todo", "ingresar 8\nretirar 8\n", "saldo: 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-figuras",
        title: "Figuras con herencia",
        difficulty: Difficulty::Medium,
        topic: "herencia",
        level: 2,
        concepts: &["herencia", "polimorfismo"],
        description_md: "Cada línea describe una figura: `cuadrado LADO` o `rectangulo ANCHO ALTO`. Crea una clase para cada una con el método `area` e imprime el área de cada figura y, al final, `total: N`.",
        examples: &[example("cuadrado 3\nrectangulo 2 5", "9\n10\ntotal: 19")],
        constraints: &[],
        hints: &[
            "Un cuadrado es un rectángulo con los dos lados iguales: `super().__init__(lado, lado)`.",
            "El programa no necesita saber de qué clase es cada figura para llamar a `area()`.",
        ],
        starter_code: r#"import sys


class Rectangulo:
    def __init__(self, ancho, alto):
        self.ancho = ancho
        self.alto = alto

    # TODO: método area.


# TODO: clase Cuadrado, que hereda de Rectangulo.

figuras = []
for linea in sys.stdin:
    tipo, *medidas = linea.split()
    # TODO: crea la figura adecuada.

# TODO: imprime las áreas y el total.
"#,
        reference_solution: r#"import sys


class Rectangulo:
    def __init__(self, ancho, alto):
        self.ancho = ancho
        self.alto = alto

    def area(self):
        return self.ancho * self.alto


class Cuadrado(Rectangulo):
    def __init__(self, lado):
        super().__init__(lado, lado)


clases = {"rectangulo": Rectangulo, "cuadrado": Cuadrado}
figuras = []
for linea in sys.stdin:
    tipo, *medidas = linea.split()
    figuras.append(clases[tipo](*[int(medida) for medida in medidas]))

for figura in figuras:
    print(figura.area())
print(f"total: {sum(figura.area() for figura in figuras)}")
"#,
        test_cases: &[
            case(
                "ejemplo",
                "cuadrado 3\nrectangulo 2 5\n",
                "9\n10\ntotal: 19\n",
                true,
            ),
            case("uno", "cuadrado 1\n", "1\ntotal: 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-biblioteca",
        title: "Biblioteca con dataclass",
        difficulty: Difficulty::Hard,
        topic: "dataclass",
        level: 3,
        concepts: &["dataclass", "sorted", "orden"],
        description_md: "Cada línea trae `título;autor;año`. Guarda los libros en una `dataclass` e imprímelos del más antiguo al más reciente con el formato `año título (autor)`. Con el mismo año, por título.",
        examples: &[example(
            "Dune;Herbert;1965\nFundación;Asimov;1951",
            "1951 Fundación (Asimov)\n1965 Dune (Herbert)",
        )],
        constraints: &[],
        hints: &[
            "`@dataclass` se importa de `dataclasses` y solo necesita los campos con su tipo.",
            "Quita el salto de línea con `strip()` antes de separar.",
            "Convierte el año en `int` al crear el libro.",
        ],
        starter_code: r#"import sys
from dataclasses import dataclass

# TODO: define la dataclass Libro.

libros = []
for linea in sys.stdin:
    titulo, autor, anio = linea.strip().split(";")
    # TODO: crea el libro.

# TODO: imprime los libros ordenados.
"#,
        reference_solution: r#"import sys
from dataclasses import dataclass


@dataclass
class Libro:
    titulo: str
    autor: str
    anio: int


libros = []
for linea in sys.stdin:
    titulo, autor, anio = linea.strip().split(";")
    libros.append(Libro(titulo, autor, int(anio)))

for libro in sorted(libros, key=lambda libro: (libro.anio, libro.titulo)):
    print(f"{libro.anio} {libro.titulo} ({libro.autor})")
"#,
        test_cases: &[
            case(
                "ejemplo",
                "Dune;Herbert;1965\nFundación;Asimov;1951\n",
                "1951 Fundación (Asimov)\n1965 Dune (Herbert)\n",
                true,
            ),
            case(
                "empate",
                "B;x;2000\nA;y;2000\n",
                "2000 A (y)\n2000 B (x)\n",
                false,
            ),
            case(
                "antiguo",
                "Ilíada;Homero;-750\nQuijote;Cervantes;1605\n",
                "-750 Ilíada (Homero)\n1605 Quijote (Cervantes)\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-cuenta-atras",
        title: "Cuenta atrás con yield",
        difficulty: Difficulty::Easy,
        topic: "generadores",
        level: 1,
        concepts: &["yield", "generador"],
        description_md: "Escribe el generador `cuenta_atras(n)`, que entrega los números desde `n` hasta 1. El programa los imprime en una línea y termina con `ya`.",
        examples: &[example("3", "3 2 1 ya")],
        constraints: &[],
        hints: &[
            "Una función con `yield` entrega un valor y continúa cuando se le pide el siguiente.",
            "Usa un `while` que reste 1 en cada vuelta.",
        ],
        starter_code: r#"def cuenta_atras(n):
    # TODO: entrega n, n - 1, …, 1.
    yield 0


n = int(input())
print(*cuenta_atras(n), "ya")
"#,
        reference_solution: r#"def cuenta_atras(n):
    while n > 0:
        yield n
        n -= 1


n = int(input())
print(*cuenta_atras(n), "ya")
"#,
        test_cases: &[
            case("ejemplo", "3\n", "3 2 1 ya\n", true),
            case("uno", "1\n", "1 ya\n", false),
            case("cero", "0\n", "ya\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-lotes",
        title: "Repartir en lotes",
        difficulty: Difficulty::Medium,
        topic: "generadores",
        level: 2,
        concepts: &["yield", "rebanadas"],
        description_md: "La primera línea trae el tamaño del lote; la segunda, varias palabras. Escribe el generador `lotes(lista, tamano)` e imprime un lote por línea. El último puede quedar incompleto.",
        examples: &[example("2\na b c d e", "a b\nc d\ne")],
        constraints: &[],
        hints: &[
            "`range(0, len(lista), tamano)` da el inicio de cada lote.",
            "Una rebanada que pasa del final no falla: se queda corta.",
        ],
        starter_code: r#"def lotes(lista, tamano):
    # TODO: entrega cada lote.
    yield []


tamano = int(input())
palabras = input().split()
for lote in lotes(palabras, tamano):
    print(" ".join(lote))
"#,
        reference_solution: r#"def lotes(lista, tamano):
    for inicio in range(0, len(lista), tamano):
        yield lista[inicio:inicio + tamano]


tamano = int(input())
palabras = input().split()
for lote in lotes(palabras, tamano):
    print(" ".join(lote))
"#,
        test_cases: &[
            case("ejemplo", "2\na b c d e\n", "a b\nc d\ne\n", true),
            case("exacto", "3\na b c\n", "a b c\n", false),
            case("grande", "9\na b\n", "a b\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-decorador-contador",
        title: "Decorador que cuenta",
        difficulty: Difficulty::Hard,
        topic: "decoradores",
        level: 3,
        concepts: &["decorador", "wraps", "closure"],
        description_md: "Escribe el decorador `contar`, que guarda en `funcion.llamadas` cuántas veces se ha llamado a la función, sin cambiar su resultado ni su nombre.",
        examples: &[example("1 2 3", "2 4 6\ndoble 3")],
        constraints: &[],
        hints: &[
            "El decorador recibe una función y devuelve otra que la llama.",
            "La envoltura es un objeto: puedes crear en ella el atributo `llamadas = 0`.",
            "`@wraps(funcion)` conserva el nombre original.",
        ],
        starter_code: r#"from functools import wraps


def contar(funcion):
    # TODO: devuelve una envoltura que cuente las llamadas.
    funcion.llamadas = 0
    return funcion


@contar
def doble(n):
    return n * 2


numeros = [int(texto) for texto in input().split()]
print(*[doble(n) for n in numeros])
print(doble.__name__, doble.llamadas)
"#,
        reference_solution: r#"from functools import wraps


def contar(funcion):
    @wraps(funcion)
    def envoltura(*args, **kwargs):
        envoltura.llamadas += 1
        return funcion(*args, **kwargs)

    envoltura.llamadas = 0
    return envoltura


@contar
def doble(n):
    return n * 2


numeros = [int(texto) for texto in input().split()]
print(*[doble(n) for n in numeros])
print(doble.__name__, doble.llamadas)
"#,
        test_cases: &[
            case("ejemplo", "1 2 3\n", "2 4 6\ndoble 3\n", true),
            case("uno", "5\n", "10\ndoble 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-primera-corrutina",
        title: "Primera corrutina",
        difficulty: Difficulty::Easy,
        topic: "asyncio",
        level: 1,
        concepts: &["async", "await", "asyncio.run"],
        description_md: "Completa la corrutina `saludar(nombre)`: espera 0.01 segundos con `asyncio.sleep` y devuelve `Hola, NOMBRE`. Después arranca el programa con `asyncio.run`.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "Dentro de una corrutina, las esperas llevan `await`.",
            "`asyncio.run(main())` se llama una sola vez, fuera de las corrutinas.",
        ],
        starter_code: r#"import asyncio


async def saludar(nombre):
    # TODO: espera y devuelve el saludo.
    return ""


async def main():
    print(await saludar(input()))


# TODO: ejecuta main.
"#,
        reference_solution: r#"import asyncio


async def saludar(nombre):
    await asyncio.sleep(0.01)
    return f"Hola, {nombre}"


async def main():
    print(await saludar(input()))


asyncio.run(main())
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("otro", "Luis\n", "Hola, Luis\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-todas-a-la-vez",
        title: "Todas a la vez",
        difficulty: Difficulty::Medium,
        topic: "asyncio",
        level: 2,
        concepts: &["gather", "concurrencia"],
        description_md: "Se consultan varios servicios y cada uno tarda 0.3 segundos. Haz que se esperen todos a la vez: imprime las respuestas en el orden de entrada y `a la vez`. Si se esperan de uno en uno, el programa imprimirá `seguidas`.",
        examples: &[example("api correo pagos", "API CORREO PAGOS\na la vez")],
        constraints: &[],
        hints: &[
            "Un `await` dentro del bucle espera a que termine cada consulta antes de empezar la siguiente.",
            "`await asyncio.gather(*(consultar(n) for n in nombres))` las inicia todas.",
        ],
        starter_code: r#"import asyncio
import time


async def consultar(nombre):
    await asyncio.sleep(0.3)
    return nombre.upper()


async def main():
    nombres = input().split()
    inicio = time.perf_counter()
    # TODO: espera todas las consultas a la vez.
    respuestas = [await consultar(nombre) for nombre in nombres]
    total = time.perf_counter() - inicio
    print(*respuestas)
    print("a la vez" if total < 0.3 * len(nombres) - 0.1 else "seguidas")


asyncio.run(main())
"#,
        reference_solution: r#"import asyncio
import time


async def consultar(nombre):
    await asyncio.sleep(0.3)
    return nombre.upper()


async def main():
    nombres = input().split()
    inicio = time.perf_counter()
    respuestas = await asyncio.gather(*(consultar(nombre) for nombre in nombres))
    total = time.perf_counter() - inicio
    print(*respuestas)
    print("a la vez" if total < 0.3 * len(nombres) - 0.1 else "seguidas")


asyncio.run(main())
"#,
        test_cases: &[
            case(
                "ejemplo",
                "api correo pagos\n",
                "API CORREO PAGOS\na la vez\n",
                true,
            ),
            case("cuatro", "a b c d\n", "A B C D\na la vez\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "py-limite-de-tiempo",
        title: "Límite de tiempo",
        difficulty: Difficulty::Hard,
        topic: "asyncio",
        level: 3,
        concepts: &["timeout", "TimeoutError"],
        description_md: "Cada línea trae un servicio y los milisegundos que tarda. Espera como mucho 150 ms a cada uno: imprime `NOMBRE: ok` si responde a tiempo o `NOMBRE: agotado` si no.",
        examples: &[example("api 10\npagos 2000", "api: ok\npagos: agotado")],
        constraints: &["Necesita Python 3.11 o posterior."],
        hints: &[
            "`async with asyncio.timeout(0.15):` limita lo que hay dentro.",
            "Al agotarse lanza `TimeoutError`, que se captura fuera del `async with`.",
        ],
        starter_code: r#"import asyncio
import sys


async def servicio(milisegundos):
    await asyncio.sleep(milisegundos / 1000)


async def main():
    for linea in sys.stdin:
        nombre, milisegundos = linea.split()
        # TODO: limita la espera a 0.15 segundos.
        await servicio(int(milisegundos))
        print(f"{nombre}: ok")


asyncio.run(main())
"#,
        reference_solution: r#"import asyncio
import sys


async def servicio(milisegundos):
    await asyncio.sleep(milisegundos / 1000)


async def main():
    for linea in sys.stdin:
        nombre, milisegundos = linea.split()
        try:
            async with asyncio.timeout(0.15):
                await servicio(int(milisegundos))
            print(f"{nombre}: ok")
        except TimeoutError:
            print(f"{nombre}: agotado")


asyncio.run(main())
"#,
        test_cases: &[
            case(
                "ejemplo",
                "api 10\npagos 2000\n",
                "api: ok\npagos: agotado\n",
                true,
            ),
            case("rapidos", "a 0\nb 5\n", "a: ok\nb: ok\n", false),
        ],
    },
];

const PATHS: &[PathSeed] = &[PathSeed {
    slug: PATH,
    title: "Práctica de Python",
    description: "Ejercicios de cada lección de la ruta de Python.",
    level: 1,
}];

/// Catálogo de Python: solo ejercicios.
pub fn python_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "python",
            name: "Python",
            sdk_command: "python3",
        },
        paths: PATHS,
        lessons: &[],
        exercises: EXERCISES,
    }
}
