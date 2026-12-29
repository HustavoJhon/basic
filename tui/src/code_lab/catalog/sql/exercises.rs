//! Ejercicios de SQL.

use super::PRACTICE;
use crate::code_lab::catalog::{ExerciseSeed, case, example};
use crate::code_lab::domain::Difficulty;

pub const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-ver-tabla",
        title: "Mirar una tabla",
        difficulty: Difficulty::Easy,
        topic: "modelo relacional",
        level: 1,
        concepts: &["tabla", "SELECT"],
        description_md: r#"Muestra todas las columnas de `categorias`, ordenadas por `id`.

Tablas:

- `categorias`: `id`, `nombre`"#,
        examples: &[example(
            "",
            "1 | Informática\n2 | Oficina\n3 | Hogar\n4 | Jardín",
        )],
        constraints: &[],
        hints: &["`SELECT *` trae todas las columnas."],
        starter_code: "-- TODO: escribe la consulta\n",
        reference_solution: "SELECT * FROM categorias ORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | Informática\n2 | Oficina\n3 | Hogar\n4 | Jardín\n",
                true,
            ),
            case(
                "una más",
                "INSERT INTO categorias VALUES (9, 'Libros');\n",
                "1 | Informática\n2 | Oficina\n3 | Hogar\n4 | Jardín\n9 | Libros\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-seguir-clave",
        title: "Seguir una clave foránea",
        difficulty: Difficulty::Easy,
        topic: "modelo relacional",
        level: 1,
        concepts: &["clave foránea", "clave primaria"],
        description_md: r#"El pedido 5 guarda el `id` de su cliente. Con dos consultas, muestra primero el `cliente_id` de ese pedido y después el `nombre` de ese cliente, que es el 4.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example("", "4\nDiego")],
        constraints: &[],
        hints: &[
            "La primera consulta es sobre `pedidos` y la segunda, sobre `clientes`.",
            "Cada consulta termina en `;`.",
        ],
        starter_code: r#"SELECT cliente_id FROM pedidos WHERE id = 1;
-- TODO: corrige la primera consulta y añade la segunda
"#,
        reference_solution: "SELECT cliente_id FROM pedidos WHERE id = 5;\nSELECT nombre FROM clientes WHERE id = 4;\n",
        test_cases: &[
            case("ejemplo", "", "4\nDiego\n", true),
            case(
                "otro nombre",
                "UPDATE clientes SET nombre = 'Dora' WHERE id = 4;\n",
                "4\nDora\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-primera-consulta",
        title: "Tu primera consulta",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["SELECT", "FROM", "WHERE"],
        description_md: r#"Muestra el `nombre` y el `sueldo` de los empleados con `puesto` igual a `ventas`, ordenados por nombre.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example("", "Iván | 2100\nNora | 2100\nTomás | 3200")],
        constraints: &[],
        hints: &[
            "Los textos van entre comillas simples.",
            "El orden es `SELECT`, `FROM`, `WHERE` y `ORDER BY`.",
        ],
        starter_code: r#"SELECT nombre, sueldo
FROM empleados
-- TODO: elige solo a los de ventas
ORDER BY nombre;
"#,
        reference_solution: "SELECT nombre, sueldo\nFROM empleados\nWHERE puesto = 'ventas'\nORDER BY nombre;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Iván | 2100\nNora | 2100\nTomás | 3200\n",
                true,
            ),
            case(
                "otra persona",
                "INSERT INTO empleados VALUES (20, 'Alba', 'ventas', 1800, 2);\n",
                "Alba | 1800\nIván | 2100\nNora | 2100\nTomás | 3200\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-comillas",
        title: "Una comilla dentro del texto",
        difficulty: Difficulty::Medium,
        topic: "primeros pasos",
        level: 2,
        concepts: &["comillas", "INSERT"],
        description_md: r#"Añade a `clientes` a `D'Angelo`, con `id` 20, de la ciudad `Lima` y `alta` el `2026-05-01`. No tiene correo.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example(
            "-- después\nSELECT * FROM clientes WHERE id = 20;",
            "20 | D'Angelo | Lima | NULL | 2026-05-01",
        )],
        constraints: &[],
        hints: &[
            "La comilla de un texto se escribe dos veces.",
            "Las columnas que no se nombran quedan en `NULL`.",
        ],
        starter_code: "-- TODO: escribe el INSERT\n",
        reference_solution: r#"INSERT INTO clientes (id, nombre, ciudad, alta)
VALUES (20, 'D''Angelo', 'Lima', '2026-05-01');
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT * FROM clientes WHERE id = 20;\n",
            "20 | D'Angelo | Lima | NULL | 2026-05-01\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-division",
        title: "Una división con decimales",
        difficulty: Difficulty::Easy,
        topic: "tipos",
        level: 1,
        concepts: &["división entera", "REAL"],
        description_md: r#"Muestra el `nombre` y un tercio del `precio` de los productos de la categoría 1, con dos decimales y por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "Portátil | 300.0\nRatón | 6.67\nTeclado | 15.0\nMonitor | 60.0",
        )],
        constraints: &[],
        hints: &[
            "Dos enteros dan un entero: usa `3.0`.",
            "`round(valor, 2)` deja dos decimales.",
        ],
        starter_code: "SELECT nombre, precio / 3\nFROM productos\nWHERE categoria_id = 1\nORDER BY id;\n",
        reference_solution: "SELECT nombre, round(precio / 3.0, 2)\nFROM productos\nWHERE categoria_id = 1\nORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Portátil | 300.0\nRatón | 6.67\nTeclado | 15.0\nMonitor | 60.0\n",
                true,
            ),
            case(
                "otro precio",
                "UPDATE productos SET precio = 100 WHERE id = 2;\n",
                "Portátil | 300.0\nRatón | 33.33\nTeclado | 15.0\nMonitor | 60.0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-convertir-texto",
        title: "Números guardados como texto",
        difficulty: Difficulty::Medium,
        topic: "tipos",
        level: 2,
        concepts: &["CAST", "ordenar"],
        description_md: r#"La tabla `codigos` guarda números en la columna de texto `valor`. Muéstralos ordenados como **números**, de menor a mayor.

Tablas:

- `codigos`: `valor`"#,
        examples: &[example(
            "CREATE TABLE codigos (valor TEXT);\nINSERT INTO codigos VALUES ('10'), ('9'), ('100'), ('25');",
            "9\n10\n25\n100",
        )],
        constraints: &[],
        hints: &[
            "Como texto, `'10'` va antes que `'9'`.",
            "`CAST(valor AS INTEGER)` se puede usar en el `ORDER BY`.",
        ],
        starter_code: "SELECT valor FROM codigos ORDER BY valor;\n",
        reference_solution: "SELECT valor FROM codigos ORDER BY CAST(valor AS INTEGER);\n",
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE codigos (valor TEXT);\nINSERT INTO codigos VALUES ('10'), ('9'), ('100'), ('25');\n",
                "9\n10\n25\n100\n",
                true,
            ),
            case(
                "más valores",
                "CREATE TABLE codigos (valor TEXT);\nINSERT INTO codigos VALUES ('10'), ('9'), ('100'), ('25');\nINSERT INTO codigos VALUES ('3'), ('1000');\n",
                "3\n9\n10\n25\n100\n1000\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-columna-calculada",
        title: "Una columna calculada",
        difficulty: Difficulty::Easy,
        topic: "SELECT",
        level: 1,
        concepts: &["expresión", "alias"],
        description_md: r#"Muestra el `nombre` de cada producto y el valor de su almacén (`precio` por `stock`), por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "Portátil | 4500\nRatón | 800\nTeclado | 1125\nMonitor | 0\nCuaderno | 800\nBolígrafo | 1000\nSilla | 960\nLámpara | 525\nCafetera | 0\nTarjeta regalo | 5000",
        )],
        constraints: &[],
        hints: &[
            "Una columna puede ser una operación: `precio * stock`.",
            "Dale nombre con `AS`.",
        ],
        starter_code: "SELECT nombre, stock\nFROM productos\nORDER BY id;\n",
        reference_solution: "SELECT nombre, precio * stock AS valor\nFROM productos\nORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Portátil | 4500\nRatón | 800\nTeclado | 1125\nMonitor | 0\nCuaderno | 800\nBolígrafo | 1000\nSilla | 960\nLámpara | 525\nCafetera | 0\nTarjeta regalo | 5000\n",
                true,
            ),
            case(
                "sin stock",
                "UPDATE productos SET stock = 0 WHERE id < 4;\n",
                "Portátil | 0\nRatón | 0\nTeclado | 0\nMonitor | 0\nCuaderno | 800\nBolígrafo | 1000\nSilla | 960\nLámpara | 525\nCafetera | 0\nTarjeta regalo | 5000\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-ciudades",
        title: "Ciudades sin repetir",
        difficulty: Difficulty::Easy,
        topic: "SELECT",
        level: 1,
        concepts: &["DISTINCT"],
        description_md: r#"Muestra las ciudades de los clientes, sin repetir y por orden alfabético.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example("", "Bogotá\nCusco\nLima\nQuito")],
        constraints: &[],
        hints: &["`DISTINCT` va justo detrás de `SELECT`."],
        starter_code: "SELECT ciudad FROM clientes;\n",
        reference_solution: "SELECT DISTINCT ciudad FROM clientes ORDER BY ciudad;\n",
        test_cases: &[
            case("ejemplo", "", "Bogotá\nCusco\nLima\nQuito\n", true),
            case(
                "ciudad nueva",
                "INSERT INTO clientes VALUES (20, 'Zoe', 'Arequipa', NULL, '2026-05-01');\n",
                "Arequipa\nBogotá\nCusco\nLima\nQuito\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-etiqueta",
        title: "Una etiqueta por producto",
        difficulty: Difficulty::Medium,
        topic: "SELECT",
        level: 2,
        concepts: &["concatenar"],
        description_md: r#"Devuelve una sola columna con el texto `NOMBRE: PRECIO €` de los productos de la categoría 3, por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example("", "Lámpara: 35 €\nCafetera: 60 €")],
        constraints: &[],
        hints: &[
            "`||` une textos y números.",
            "Los espacios y los dos puntos van entre comillas simples.",
        ],
        starter_code: "SELECT nombre, precio\nFROM productos\nWHERE categoria_id = 3\nORDER BY id;\n",
        reference_solution: r#"SELECT nombre || ': ' || precio || ' €' AS etiqueta
FROM productos
WHERE categoria_id = 3
ORDER BY id;
"#,
        test_cases: &[
            case("ejemplo", "", "Lámpara: 35 €\nCafetera: 60 €\n", true),
            case(
                "otro precio",
                "UPDATE productos SET precio = 7 WHERE id = 8;\n",
                "Lámpara: 7 €\nCafetera: 60 €\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-disponibles",
        title: "Barato y disponible",
        difficulty: Difficulty::Easy,
        topic: "WHERE",
        level: 1,
        concepts: &["AND", "comparaciones"],
        description_md: r#"Muestra el `nombre` y el `precio` de los productos que cuestan 60 o menos y tienen stock, por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "Ratón | 20\nTeclado | 45\nCuaderno | 4\nBolígrafo | 2\nLámpara | 35\nTarjeta regalo | 50",
        )],
        constraints: &[],
        hints: &[
            "Dos condiciones obligatorias se unen con `AND`.",
            "«Tienen stock» es `stock > 0`.",
        ],
        starter_code: "SELECT nombre, precio\nFROM productos\nWHERE precio <= 60\nORDER BY id;\n",
        reference_solution: "SELECT nombre, precio\nFROM productos\nWHERE precio <= 60 AND stock > 0\nORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ratón | 20\nTeclado | 45\nCuaderno | 4\nBolígrafo | 2\nLámpara | 35\nTarjeta regalo | 50\n",
                true,
            ),
            case(
                "justo en 60",
                "UPDATE productos SET stock = 1 WHERE id = 9;\n",
                "Ratón | 20\nTeclado | 45\nCuaderno | 4\nBolígrafo | 2\nLámpara | 35\nCafetera | 60\nTarjeta regalo | 50\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-parentesis",
        title: "Los paréntesis importan",
        difficulty: Difficulty::Medium,
        topic: "WHERE",
        level: 2,
        concepts: &["AND", "OR", "IN"],
        description_md: r#"Muestra `id`, `cliente_id` y `estado` de los pedidos de los clientes 1 y 5 que están `pendiente` o `enviado`, por orden de `id`.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "7 | 1 | enviado\n11 | 1 | pendiente\n12 | 5 | pendiente",
        )],
        constraints: &[],
        hints: &[
            "`AND` se evalúa antes que `OR`.",
            "Con `IN` te ahorras los paréntesis: `estado IN ('pendiente', 'enviado')`.",
        ],
        starter_code: r#"SELECT id, cliente_id, estado
FROM pedidos
WHERE cliente_id = 1 OR cliente_id = 5 AND estado = 'pendiente' OR estado = 'enviado'
ORDER BY id;
"#,
        reference_solution: r#"SELECT id, cliente_id, estado
FROM pedidos
WHERE cliente_id IN (1, 5) AND estado IN ('pendiente', 'enviado')
ORDER BY id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "7 | 1 | enviado\n11 | 1 | pendiente\n12 | 5 | pendiente\n",
                true,
            ),
            case(
                "otro enviado",
                "INSERT INTO pedidos VALUES (20, 5, '2026-05-01', 'enviado'), (21, 7, '2026-05-01', 'enviado');\n",
                "7 | 1 | enviado\n11 | 1 | pendiente\n12 | 5 | pendiente\n20 | 5 | enviado\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-patron",
        title: "Buscar por patrón",
        difficulty: Difficulty::Medium,
        topic: "WHERE",
        level: 2,
        concepts: &["LIKE"],
        description_md: r#"Muestra el `nombre` de los productos que empiezan por `C` y terminan en `a`, por orden alfabético.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example("", "Cafetera")],
        constraints: &[],
        hints: &[
            "`%` representa cualquier texto.",
            "Los dos extremos caben en un patrón: `'C%a'`.",
        ],
        starter_code: "SELECT nombre FROM productos WHERE nombre LIKE 'C%' ORDER BY nombre;\n",
        reference_solution: "SELECT nombre FROM productos WHERE nombre LIKE 'C%a' ORDER BY nombre;\n",
        test_cases: &[
            case("ejemplo", "", "Cafetera\n", true),
            case(
                "más nombres",
                "INSERT INTO productos VALUES (20, 'Cama', 3, 300, 1), (21, 'Cable', 1, 5, 1), (22, 'Alfombra', 3, 40, 1);\n",
                "Cafetera\nCama\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-sin-correo",
        title: "Clientes sin correo",
        difficulty: Difficulty::Easy,
        topic: "NULL",
        level: 1,
        concepts: &["IS NULL"],
        description_md: r#"Muestra el `nombre` de los clientes sin correo, por orden alfabético.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example("", "Carla\nFabio")],
        constraints: &[],
        hints: &["`= NULL` nunca encuentra nada."],
        starter_code: "SELECT nombre FROM clientes WHERE correo = NULL ORDER BY nombre;\n",
        reference_solution: "SELECT nombre FROM clientes WHERE correo IS NULL ORDER BY nombre;\n",
        test_cases: &[
            case("ejemplo", "", "Carla\nFabio\n", true),
            case(
                "otro sin correo",
                "UPDATE clientes SET correo = NULL WHERE id = 1;\n",
                "Ana\nCarla\nFabio\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-contacto",
        title: "Un valor por defecto",
        difficulty: Difficulty::Easy,
        topic: "NULL",
        level: 1,
        concepts: &["COALESCE"],
        description_md: r#"Muestra el `nombre` y el `correo` de cada cliente, por orden de `id`. Si no hay correo, muestra `sin correo`.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example(
            "",
            "Ana | ana@ejemplo.com\nBruno | bruno@ejemplo.com\nCarla | sin correo\nDiego | diego@ejemplo.com\nElena | elena@ejemplo.com\nFabio | sin correo\nGabi | gabi@ejemplo.com\nHugo | hugo@ejemplo.com",
        )],
        constraints: &[],
        hints: &["`coalesce(a, b)` devuelve el primero que no es nulo."],
        starter_code: "SELECT nombre, correo FROM clientes ORDER BY id;\n",
        reference_solution: "SELECT nombre, coalesce(correo, 'sin correo') FROM clientes ORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ana | ana@ejemplo.com\nBruno | bruno@ejemplo.com\nCarla | sin correo\nDiego | diego@ejemplo.com\nElena | elena@ejemplo.com\nFabio | sin correo\nGabi | gabi@ejemplo.com\nHugo | hugo@ejemplo.com\n",
                true,
            ),
            case(
                "correo vacío",
                "UPDATE clientes SET correo = '' WHERE id = 2;\n",
                "Ana | ana@ejemplo.com\nBruno | \nCarla | sin correo\nDiego | diego@ejemplo.com\nElena | elena@ejemplo.com\nFabio | sin correo\nGabi | gabi@ejemplo.com\nHugo | hugo@ejemplo.com\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-distinto-con-nulos",
        title: "Distinto, también si falta",
        difficulty: Difficulty::Medium,
        topic: "NULL",
        level: 2,
        concepts: &["lógica de tres valores", "IS DISTINCT FROM"],
        description_md: r#"Muestra el `nombre` de los productos que no son de la categoría 1, incluidos los que no tienen categoría, por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "Cuaderno\nBolígrafo\nSilla\nLámpara\nCafetera\nTarjeta regalo",
        )],
        constraints: &[],
        hints: &[
            "`categoria_id <> 1` es desconocido si falta la categoría.",
            "Añade `OR categoria_id IS NULL` o usa `IS DISTINCT FROM`.",
        ],
        starter_code: "SELECT nombre FROM productos WHERE categoria_id <> 1 ORDER BY id;\n",
        reference_solution: "SELECT nombre FROM productos WHERE categoria_id IS DISTINCT FROM 1 ORDER BY id;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Cuaderno\nBolígrafo\nSilla\nLámpara\nCafetera\nTarjeta regalo\n",
                true,
            ),
            case(
                "otro sin categoría",
                "UPDATE productos SET categoria_id = NULL WHERE id = 2;\n",
                "Ratón\nCuaderno\nBolígrafo\nSilla\nLámpara\nCafetera\nTarjeta regalo\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-mas-caros",
        title: "Los tres más caros",
        difficulty: Difficulty::Easy,
        topic: "ORDER BY",
        level: 1,
        concepts: &["DESC", "LIMIT"],
        description_md: r#"Muestra el `nombre` y el `precio` de los tres productos más caros, del más caro al más barato.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example("", "Portátil | 900\nMonitor | 180\nSilla | 120")],
        constraints: &[],
        hints: &["Ordena por precio con `DESC` y quédate con tres con `LIMIT`."],
        starter_code: "SELECT nombre, precio FROM productos LIMIT 3;\n",
        reference_solution: "SELECT nombre, precio FROM productos ORDER BY precio DESC LIMIT 3;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Portátil | 900\nMonitor | 180\nSilla | 120\n",
                true,
            ),
            case(
                "otro caro",
                "INSERT INTO productos VALUES (20, 'Servidor', 1, 3000, 1);\n",
                "Servidor | 3000\nPortátil | 900\nMonitor | 180\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-dos-criterios",
        title: "Dos criterios de orden",
        difficulty: Difficulty::Easy,
        topic: "ORDER BY",
        level: 1,
        concepts: &["desempate"],
        description_md: r#"Muestra `puesto`, `nombre` y `sueldo` de los empleados: por puesto en orden alfabético y, dentro de cada uno, del sueldo más alto al más bajo. Los empates, por nombre.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "dirección | Rosa | 5000\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nsistemas | Óscar | 2700\nsistemas | Saúl | 1900\nventas | Tomás | 3200\nventas | Iván | 2100\nventas | Nora | 2100",
        )],
        constraints: &[],
        hints: &["Los criterios se separan con comas y cada uno lleva su dirección."],
        starter_code: "SELECT puesto, nombre, sueldo FROM empleados ORDER BY sueldo DESC;\n",
        reference_solution: "SELECT puesto, nombre, sueldo FROM empleados ORDER BY puesto, sueldo DESC, nombre;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "dirección | Rosa | 5000\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nsistemas | Óscar | 2700\nsistemas | Saúl | 1900\nventas | Tomás | 3200\nventas | Iván | 2100\nventas | Nora | 2100\n",
                true,
            ),
            case(
                "otro empate",
                "INSERT INTO empleados VALUES (20, 'Alba', 'ventas', 2100, 2);\n",
                "dirección | Rosa | 5000\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nsistemas | Óscar | 2700\nsistemas | Saúl | 1900\nventas | Tomás | 3200\nventas | Alba | 2100\nventas | Iván | 2100\nventas | Nora | 2100\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-pagina",
        title: "La segunda página",
        difficulty: Difficulty::Medium,
        topic: "ORDER BY",
        level: 2,
        concepts: &["LIMIT", "OFFSET"],
        description_md: r#"Muestra el `id` y la `fecha` de la segunda página de pedidos, con cuatro por página, del más reciente al más antiguo. A igual fecha, primero el `id` mayor.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "8 | 2026-03-10\n7 | 2026-03-03\n6 | 2026-02-14\n5 | 2026-02-14",
        )],
        constraints: &[],
        hints: &[
            "La segunda página salta las cuatro primeras filas.",
            "Los dos criterios llevan `DESC`.",
        ],
        starter_code: "SELECT id, fecha FROM pedidos ORDER BY fecha DESC LIMIT 4;\n",
        reference_solution: "SELECT id, fecha FROM pedidos ORDER BY fecha DESC, id DESC LIMIT 4 OFFSET 4;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "8 | 2026-03-10\n7 | 2026-03-03\n6 | 2026-02-14\n5 | 2026-02-14\n",
                true,
            ),
            case(
                "pedido nuevo",
                "INSERT INTO pedidos VALUES (20, 1, '2026-02-14', 'pendiente');\n",
                "8 | 2026-03-10\n7 | 2026-03-03\n20 | 2026-02-14\n6 | 2026-02-14\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-iniciales",
        title: "Código de tres letras",
        difficulty: Difficulty::Easy,
        topic: "funciones",
        level: 1,
        concepts: &["upper", "substr"],
        description_md: r#"Muestra las tres primeras letras del nombre de cada categoría, en mayúsculas, por orden de `id`.

Tablas:

- `categorias`: `id`, `nombre`"#,
        examples: &[example("", "INF\nOFI\nHOG\nJAR")],
        constraints: &[],
        hints: &[
            "`substr(texto, 1, 3)` empieza en la posición 1.",
            "Las funciones se combinan: `upper(substr(…))`.",
        ],
        starter_code: "SELECT nombre FROM categorias ORDER BY id;\n",
        reference_solution: "SELECT upper(substr(nombre, 1, 3)) FROM categorias ORDER BY id;\n",
        test_cases: &[
            case("ejemplo", "", "INF\nOFI\nHOG\nJAR\n", true),
            case(
                "otra categoría",
                "INSERT INTO categorias VALUES (20, 'Libros');\n",
                "INF\nOFI\nHOG\nJAR\nLIB\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-usuario-de-correo",
        title: "El usuario de un correo",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["instr", "substr"],
        description_md: r#"Muestra la parte del correo que va antes de la `@`, de los clientes que tienen correo, por orden de `id`.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example("", "ana\nbruno\ndiego\nelena\ngabi\nhugo")],
        constraints: &[],
        hints: &[
            "`instr(correo, '@')` da la posición de la arroba.",
            "El trozo mide una posición menos.",
        ],
        starter_code: "SELECT correo FROM clientes WHERE correo IS NOT NULL ORDER BY id;\n",
        reference_solution: r#"SELECT substr(correo, 1, instr(correo, '@') - 1)
FROM clientes
WHERE correo IS NOT NULL
ORDER BY id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "ana\nbruno\ndiego\nelena\ngabi\nhugo\n",
                true,
            ),
            case(
                "otro correo",
                "UPDATE clientes SET correo = 'c.ruiz@otro.org' WHERE id = 3;\n",
                "ana\nbruno\nc.ruiz\ndiego\nelena\ngabi\nhugo\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-pedidos-de-marzo",
        title: "Los pedidos de marzo",
        difficulty: Difficulty::Easy,
        topic: "fechas",
        level: 1,
        concepts: &["rango", "ISO"],
        description_md: r#"Muestra el `id` y la `fecha` de los pedidos de marzo de 2026, por fecha.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "7 | 2026-03-03\n8 | 2026-03-10\n9 | 2026-03-21",
        )],
        constraints: &[],
        hints: &["El rango va del 1 de marzo, incluido, al 1 de abril, excluido."],
        starter_code: "SELECT id, fecha FROM pedidos WHERE fecha > '2026-03-10' ORDER BY fecha;\n",
        reference_solution: r#"SELECT id, fecha
FROM pedidos
WHERE fecha >= '2026-03-01' AND fecha < '2026-04-01'
ORDER BY fecha;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "7 | 2026-03-03\n8 | 2026-03-10\n9 | 2026-03-21\n",
                true,
            ),
            case(
                "en los extremos",
                "INSERT INTO pedidos VALUES (20, 1, '2026-03-01', 'pendiente'), (21, 1, '2026-03-31', 'pendiente'), (22, 1, '2025-03-15', 'pendiente');\n",
                "20 | 2026-03-01\n7 | 2026-03-03\n8 | 2026-03-10\n9 | 2026-03-21\n21 | 2026-03-31\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-antiguedad",
        title: "Días como cliente",
        difficulty: Difficulty::Medium,
        topic: "fechas",
        level: 2,
        concepts: &["julianday", "CAST"],
        description_md: r#"Muestra el `nombre` de cada cliente y los días enteros desde su `alta` hasta el `2026-04-15`, del más antiguo al más reciente.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example(
            "",
            "Ana | 455\nBruno | 436\nCarla | 419\nDiego | 400\nElena | 322\nFabio | 280\nGabi | 197\nHugo | 103",
        )],
        constraints: &[],
        hints: &[
            "`julianday(a) - julianday(b)` da los días, con decimales.",
            "`CAST(… AS INTEGER)` los quita.",
        ],
        starter_code: "SELECT nombre, alta FROM clientes ORDER BY alta;\n",
        reference_solution: r#"SELECT nombre, CAST(julianday('2026-04-15') - julianday(alta) AS INTEGER) AS dias
FROM clientes
ORDER BY alta;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ana | 455\nBruno | 436\nCarla | 419\nDiego | 400\nElena | 322\nFabio | 280\nGabi | 197\nHugo | 103\n",
                true,
            ),
            case(
                "otra alta",
                "UPDATE clientes SET alta = '2024-02-28' WHERE id = 5;\n",
                "Elena | 777\nAna | 455\nBruno | 436\nCarla | 419\nDiego | 400\nFabio | 280\nGabi | 197\nHugo | 103\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-situacion",
        title: "Situación del almacén",
        difficulty: Difficulty::Easy,
        topic: "CASE",
        level: 1,
        concepts: &["CASE", "ELSE"],
        description_md: r#"Muestra el `nombre` y la situación de cada producto, por orden de `id`: `agotado` si no hay, `bajo` si quedan menos de 20 y `bien` en otro caso.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "Portátil | bajo\nRatón | bien\nTeclado | bien\nMonitor | agotado\nCuaderno | bien\nBolígrafo | bien\nSilla | bajo\nLámpara | bajo\nCafetera | agotado\nTarjeta regalo | bien",
        )],
        constraints: &[],
        hints: &[
            "La primera condición verdadera gana: empieza por `stock = 0`.",
            "No olvides `END`.",
        ],
        starter_code: "SELECT nombre, 'bien' AS situacion\nFROM productos\nORDER BY id;\n",
        reference_solution: r#"SELECT nombre,
    CASE
        WHEN stock = 0 THEN 'agotado'
        WHEN stock < 20 THEN 'bajo'
        ELSE 'bien'
    END AS situacion
FROM productos
ORDER BY id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Portátil | bajo\nRatón | bien\nTeclado | bien\nMonitor | agotado\nCuaderno | bien\nBolígrafo | bien\nSilla | bajo\nLámpara | bajo\nCafetera | agotado\nTarjeta regalo | bien\n",
                true,
            ),
            case(
                "justo en 20",
                "UPDATE productos SET stock = 20 WHERE id = 1;\nUPDATE productos SET stock = 19 WHERE id = 2;\n",
                "Portátil | bien\nRatón | bajo\nTeclado | bien\nMonitor | agotado\nCuaderno | bien\nBolígrafo | bien\nSilla | bajo\nLámpara | bajo\nCafetera | agotado\nTarjeta regalo | bien\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-filas-a-columnas",
        title: "De filas a columnas",
        difficulty: Difficulty::Medium,
        topic: "CASE",
        level: 2,
        concepts: &["sum con CASE", "tabla dinámica"],
        description_md: r#"En una sola fila, muestra cuántos pedidos hay `pendiente`, cuántos `enviado` y cuántos `entregado`.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example("", "3 | 2 | 6")],
        constraints: &[],
        hints: &[
            "Suma 1 si se cumple la condición y 0 si no.",
            "También vale `count(*) FILTER (WHERE …)`.",
        ],
        starter_code: "SELECT estado, count(*) FROM pedidos GROUP BY estado;\n",
        reference_solution: r#"SELECT
    sum(CASE WHEN estado = 'pendiente' THEN 1 ELSE 0 END) AS pendientes,
    sum(CASE WHEN estado = 'enviado' THEN 1 ELSE 0 END) AS enviados,
    sum(CASE WHEN estado = 'entregado' THEN 1 ELSE 0 END) AS entregados
FROM pedidos;
"#,
        test_cases: &[
            case("ejemplo", "", "3 | 2 | 6\n", true),
            case(
                "ninguno enviado",
                "UPDATE pedidos SET estado = 'entregado' WHERE estado = 'enviado';\n",
                "3 | 0 | 8\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-resumen-sueldos",
        title: "Resumen de sueldos",
        difficulty: Difficulty::Easy,
        topic: "agregación",
        level: 1,
        concepts: &["count", "sum", "avg"],
        description_md: r#"En una fila, muestra cuántos empleados hay, la suma de sus sueldos y la media con dos decimales.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example("", "8 | 23700 | 2962.5")],
        constraints: &[],
        hints: &[
            "Las tres funciones van en el mismo `SELECT`.",
            "`round(avg(sueldo), 2)`.",
        ],
        starter_code: "SELECT count(*) FROM empleados;\n",
        reference_solution: "SELECT count(*), sum(sueldo), round(avg(sueldo), 2) FROM empleados;\n",
        test_cases: &[
            case("ejemplo", "", "8 | 23700 | 2962.5\n", true),
            case(
                "otra persona",
                "INSERT INTO empleados VALUES (20, 'Alba', 'ventas', 1801, 2);\n",
                "9 | 25501 | 2833.44\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-contar-bien",
        title: "Contar lo que hay",
        difficulty: Difficulty::Medium,
        topic: "agregación",
        level: 2,
        concepts: &["count(columna)", "DISTINCT"],
        description_md: r#"En una fila: cuántos clientes hay, cuántos tienen correo y de cuántas ciudades distintas son.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example("", "8 | 6 | 4")],
        constraints: &[],
        hints: &[
            "`count(correo)` no cuenta los nulos.",
            "`count(DISTINCT ciudad)` cuenta cada ciudad una vez.",
        ],
        starter_code: "SELECT count(*), count(*), count(ciudad) FROM clientes;\n",
        reference_solution: "SELECT count(*), count(correo), count(DISTINCT ciudad) FROM clientes;\n",
        test_cases: &[
            case("ejemplo", "", "8 | 6 | 4\n", true),
            case(
                "más clientes",
                "INSERT INTO clientes VALUES (20, 'Zoe', 'Lima', NULL, '2026-05-01'), (21, 'Ivo', 'Loja', 'ivo@ejemplo.com', '2026-05-01');\n",
                "10 | 7 | 5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-suma-segura",
        title: "Una suma sin filas",
        difficulty: Difficulty::Medium,
        topic: "agregación",
        level: 2,
        concepts: &["sum", "COALESCE"],
        description_md: r#"Muestra cuántas unidades se han vendido del producto 10. Si no se ha vendido nunca, debe salir `0`.

Tablas:

- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "0")],
        constraints: &[],
        hints: &["`sum` da `NULL` si no hay filas."],
        starter_code: "SELECT sum(cantidad) FROM lineas WHERE producto_id = 10;\n",
        reference_solution: "SELECT coalesce(sum(cantidad), 0) FROM lineas WHERE producto_id = 10;\n",
        test_cases: &[
            case("ejemplo", "", "0\n", true),
            case(
                "con ventas",
                "INSERT INTO lineas VALUES (1, 10, 3, 50), (2, 10, 2, 50);\n",
                "5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-clientes-por-ciudad",
        title: "Clientes por ciudad",
        difficulty: Difficulty::Easy,
        topic: "GROUP BY",
        level: 1,
        concepts: &["GROUP BY", "count"],
        description_md: r#"Muestra cada ciudad y su número de clientes, de más a menos. A igualdad, por orden alfabético.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example("", "Lima | 3\nBogotá | 2\nQuito | 2\nCusco | 1")],
        constraints: &[],
        hints: &[
            "Agrupa por `ciudad` y cuenta con `count(*)`.",
            "El orden tiene dos criterios.",
        ],
        starter_code: "SELECT ciudad, 1 FROM clientes ORDER BY ciudad;\n",
        reference_solution: r#"SELECT ciudad, count(*) AS clientes
FROM clientes
GROUP BY ciudad
ORDER BY clientes DESC, ciudad;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Lima | 3\nBogotá | 2\nQuito | 2\nCusco | 1\n",
                true,
            ),
            case(
                "más clientes",
                "INSERT INTO clientes VALUES (20, 'Zoe', 'Cusco', NULL, '2026-05-01'), (21, 'Ivo', 'Cusco', NULL, '2026-05-01');\n",
                "Cusco | 3\nLima | 3\nBogotá | 2\nQuito | 2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-ventas-por-producto",
        title: "Unidades vendidas",
        difficulty: Difficulty::Easy,
        topic: "GROUP BY",
        level: 1,
        concepts: &["GROUP BY", "sum"],
        description_md: r#"Con la tabla `lineas`, muestra el `producto_id`, las unidades vendidas y el importe total (`cantidad` por `precio`), por orden de `producto_id`.

Tablas:

- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "1 | 2 | 1750\n2 | 4 | 80\n3 | 2 | 90\n4 | 3 | 540\n5 | 18 | 72\n6 | 30 | 60\n7 | 3 | 340\n8 | 3 | 105\n9 | 1 | 60",
        )],
        constraints: &[],
        hints: &["La operación va dentro de la suma: `sum(cantidad * precio)`."],
        starter_code: "SELECT producto_id, cantidad, precio FROM lineas ORDER BY producto_id;\n",
        reference_solution: r#"SELECT producto_id, sum(cantidad), sum(cantidad * precio)
FROM lineas
GROUP BY producto_id
ORDER BY producto_id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | 2 | 1750\n2 | 4 | 80\n3 | 2 | 90\n4 | 3 | 540\n5 | 18 | 72\n6 | 30 | 60\n7 | 3 | 340\n8 | 3 | 105\n9 | 1 | 60\n",
                true,
            ),
            case(
                "más ventas",
                "INSERT INTO lineas VALUES (1, 10, 3, 50), (2, 1, 2, 1000);\n",
                "1 | 4 | 3750\n2 | 4 | 80\n3 | 2 | 90\n4 | 3 | 540\n5 | 18 | 72\n6 | 30 | 60\n7 | 3 | 340\n8 | 3 | 105\n9 | 1 | 60\n10 | 3 | 150\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-filtrar-grupos",
        title: "WHERE y HAVING",
        difficulty: Difficulty::Medium,
        topic: "GROUP BY",
        level: 2,
        concepts: &["HAVING", "WHERE"],
        description_md: r#"Muestra el `cliente_id` y el número de pedidos **no cancelados** de quienes tienen dos o más, por orden de `cliente_id`.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example("", "1 | 4\n2 | 2\n4 | 2\n5 | 2")],
        constraints: &[],
        hints: &[
            "El estado se filtra antes de agrupar, en `WHERE`.",
            "La cantidad se filtra después, en `HAVING`.",
        ],
        starter_code: "SELECT cliente_id, count(*)\nFROM pedidos\nGROUP BY cliente_id\nORDER BY cliente_id;\n",
        reference_solution: r#"SELECT cliente_id, count(*)
FROM pedidos
WHERE estado <> 'cancelado'
GROUP BY cliente_id
HAVING count(*) >= 2
ORDER BY cliente_id;
"#,
        test_cases: &[
            case("ejemplo", "", "1 | 4\n2 | 2\n4 | 2\n5 | 2\n", true),
            case(
                "cancelados",
                "INSERT INTO pedidos VALUES (20, 3, '2026-05-01', 'pendiente'), (21, 6, '2026-05-01', 'pendiente');\nUPDATE pedidos SET estado = 'cancelado' WHERE id = 8;\n",
                "1 | 4\n4 | 2\n5 | 2\n6 | 2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-pedidos-por-mes",
        title: "Pedidos por mes",
        difficulty: Difficulty::Medium,
        topic: "GROUP BY",
        level: 2,
        concepts: &["strftime", "agrupar por expresión"],
        description_md: r#"Muestra cada mes, como `2026-01`, con su número de pedidos y cuántos clientes distintos los hicieron, por orden de mes.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "2026-01 | 3 | 2\n2026-02 | 3 | 3\n2026-03 | 3 | 3\n2026-04 | 3 | 3",
        )],
        constraints: &[],
        hints: &[
            "`strftime('%Y-%m', fecha)` da el año y el mes.",
            "Un cliente con dos pedidos en el mes cuenta una vez.",
        ],
        starter_code: "SELECT fecha, count(*) FROM pedidos GROUP BY fecha ORDER BY fecha;\n",
        reference_solution: r#"SELECT strftime('%Y-%m', fecha) AS mes, count(*), count(DISTINCT cliente_id)
FROM pedidos
GROUP BY mes
ORDER BY mes;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2026-01 | 3 | 2\n2026-02 | 3 | 3\n2026-03 | 3 | 3\n2026-04 | 3 | 3\n",
                true,
            ),
            case(
                "otro año",
                "INSERT INTO pedidos VALUES (20, 1, '2025-01-09', 'entregado'), (21, 1, '2025-01-10', 'entregado');\n",
                "2025-01 | 2 | 1\n2026-01 | 3 | 2\n2026-02 | 3 | 3\n2026-03 | 3 | 3\n2026-04 | 3 | 3\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-pedidos-con-nombre",
        title: "Pedidos con su cliente",
        difficulty: Difficulty::Easy,
        topic: "JOIN",
        level: 1,
        concepts: &["INNER JOIN", "ON"],
        description_md: r#"Muestra el `id` de cada pedido, el nombre del cliente y el estado, por orden de `id` del pedido.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "1 | Ana | entregado\n2 | Bruno | entregado\n3 | Ana | entregado\n4 | Carla | cancelado\n5 | Diego | entregado\n6 | Elena | entregado\n7 | Ana | enviado\n8 | Bruno | entregado\n9 | Diego | enviado\n10 | Fabio | pendiente\n11 | Ana | pendiente\n12 | Elena | pendiente",
        )],
        constraints: &[],
        hints: &[
            "La condición une `clientes.id` con `pedidos.cliente_id`.",
            "`id` y `nombre` pueden existir en las dos tablas: indica de cuál son.",
        ],
        starter_code: r#"SELECT pedidos.id, pedidos.cliente_id, pedidos.estado
FROM pedidos
-- TODO: une la tabla clientes y muestra el nombre
ORDER BY pedidos.id;
"#,
        reference_solution: r#"SELECT pedidos.id, clientes.nombre, pedidos.estado
FROM pedidos
JOIN clientes ON clientes.id = pedidos.cliente_id
ORDER BY pedidos.id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | Ana | entregado\n2 | Bruno | entregado\n3 | Ana | entregado\n4 | Carla | cancelado\n5 | Diego | entregado\n6 | Elena | entregado\n7 | Ana | enviado\n8 | Bruno | entregado\n9 | Diego | enviado\n10 | Fabio | pendiente\n11 | Ana | pendiente\n12 | Elena | pendiente\n",
                true,
            ),
            case(
                "pedido nuevo",
                "INSERT INTO pedidos VALUES (20, 8, '2026-05-01', 'pendiente');\n",
                "1 | Ana | entregado\n2 | Bruno | entregado\n3 | Ana | entregado\n4 | Carla | cancelado\n5 | Diego | entregado\n6 | Elena | entregado\n7 | Ana | enviado\n8 | Bruno | entregado\n9 | Diego | enviado\n10 | Fabio | pendiente\n11 | Ana | pendiente\n12 | Elena | pendiente\n20 | Hugo | pendiente\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-productos-de-oficina",
        title: "Productos de una categoría",
        difficulty: Difficulty::Easy,
        topic: "JOIN",
        level: 1,
        concepts: &["alias", "WHERE"],
        description_md: r#"Muestra el nombre y el precio de los productos de la categoría llamada `Oficina`, por precio. No uses su número.

Tablas:

- `categorias`: `id`, `nombre`
- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example("", "Bolígrafo | 2\nCuaderno | 4\nSilla | 120")],
        constraints: &[],
        hints: &["Une `productos` con `categorias` y filtra por `c.nombre`."],
        starter_code: "SELECT p.nombre, p.precio\nFROM productos AS p\nORDER BY p.precio;\n",
        reference_solution: r#"SELECT p.nombre, p.precio
FROM productos AS p
JOIN categorias AS c ON c.id = p.categoria_id
WHERE c.nombre = 'Oficina'
ORDER BY p.precio;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Bolígrafo | 2\nCuaderno | 4\nSilla | 120\n",
                true,
            ),
            case(
                "otro número",
                "INSERT INTO categorias VALUES (9, 'Papel');\nUPDATE productos SET categoria_id = 9 WHERE categoria_id = 2;\nDELETE FROM categorias WHERE id = 2;\nUPDATE categorias SET nombre = 'Oficina' WHERE id = 9;\n",
                "Bolígrafo | 2\nCuaderno | 4\nSilla | 120\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-gasto-por-pedido",
        title: "Importe de cada pedido",
        difficulty: Difficulty::Medium,
        topic: "JOIN",
        level: 2,
        concepts: &["JOIN", "GROUP BY"],
        description_md: r#"Muestra el `id`, la `fecha` y el importe total de cada pedido no cancelado, del mayor al menor. A igual importe, por `id`.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "9 | 2026-03-21 | 965\n1 | 2026-01-05 | 870\n5 | 2026-02-14 | 255\n7 | 2026-03-03 | 180\n12 | 2026-04-06 | 132\n2 | 2026-01-12 | 80\n8 | 2026-03-10 | 80\n10 | 2026-04-01 | 70\n3 | 2026-01-28 | 45\n6 | 2026-02-14 | 40\n11 | 2026-04-06 | 20",
        )],
        constraints: &[],
        hints: &[
            "El importe sale de `lineas`: `sum(cantidad * precio)`.",
            "Agrupa por el `id` del pedido.",
        ],
        starter_code: "SELECT p.id, p.fecha\nFROM pedidos AS p\nORDER BY p.id;\n",
        reference_solution: r#"SELECT p.id, p.fecha, sum(l.cantidad * l.precio) AS importe
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
WHERE p.estado <> 'cancelado'
GROUP BY p.id, p.fecha
ORDER BY importe DESC, p.id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "9 | 2026-03-21 | 965\n1 | 2026-01-05 | 870\n5 | 2026-02-14 | 255\n7 | 2026-03-03 | 180\n12 | 2026-04-06 | 132\n2 | 2026-01-12 | 80\n8 | 2026-03-10 | 80\n10 | 2026-04-01 | 70\n3 | 2026-01-28 | 45\n6 | 2026-02-14 | 40\n11 | 2026-04-06 | 20\n",
                true,
            ),
            case(
                "pedido grande",
                "INSERT INTO lineas VALUES (10, 1, 9, 900);\nUPDATE pedidos SET estado = 'cancelado' WHERE id = 9;\n",
                "10 | 2026-04-01 | 8170\n1 | 2026-01-05 | 870\n5 | 2026-02-14 | 255\n7 | 2026-03-03 | 180\n12 | 2026-04-06 | 132\n2 | 2026-01-12 | 80\n8 | 2026-03-10 | 80\n3 | 2026-01-28 | 45\n6 | 2026-02-14 | 40\n11 | 2026-04-06 | 20\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-todos-los-clientes",
        title: "Todos, tengan pedidos o no",
        difficulty: Difficulty::Easy,
        topic: "LEFT JOIN",
        level: 1,
        concepts: &["LEFT JOIN", "count(columna)"],
        description_md: r#"Muestra el nombre de cada cliente y su número de pedidos, por orden de `id`. Quien no tiene debe salir con `0`.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "Ana | 4\nBruno | 2\nCarla | 1\nDiego | 2\nElena | 2\nFabio | 1\nGabi | 0\nHugo | 0",
        )],
        constraints: &[],
        hints: &[
            "`LEFT JOIN` conserva a todos los clientes.",
            "`count(*)` contaría la fila de relleno: cuenta `p.id`.",
        ],
        starter_code: r#"SELECT c.nombre, count(*)
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
GROUP BY c.id
ORDER BY c.id;
"#,
        reference_solution: r#"SELECT c.nombre, count(p.id)
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
GROUP BY c.id, c.nombre
ORDER BY c.id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ana | 4\nBruno | 2\nCarla | 1\nDiego | 2\nElena | 2\nFabio | 1\nGabi | 0\nHugo | 0\n",
                true,
            ),
            case(
                "otro sin pedidos",
                "INSERT INTO clientes VALUES (20, 'Zoe', 'Lima', NULL, '2026-05-01');\n",
                "Ana | 4\nBruno | 2\nCarla | 1\nDiego | 2\nElena | 2\nFabio | 1\nGabi | 0\nHugo | 0\nZoe | 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-nunca-vendidos",
        title: "Productos sin vender",
        difficulty: Difficulty::Medium,
        topic: "LEFT JOIN",
        level: 2,
        concepts: &["anti-join", "IS NULL"],
        description_md: r#"Muestra el nombre de los productos que no aparecen en ninguna línea, por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "Tarjeta regalo")],
        constraints: &[],
        hints: &[
            "Une con `LEFT JOIN` y quédate con los que no tienen pareja.",
            "Comprueba una columna de `lineas` con `IS NULL`.",
        ],
        starter_code: r#"SELECT p.nombre
FROM productos AS p
JOIN lineas AS l ON l.producto_id = p.id
ORDER BY p.id;
"#,
        reference_solution: r#"SELECT p.nombre
FROM productos AS p
LEFT JOIN lineas AS l ON l.producto_id = p.id
WHERE l.producto_id IS NULL
ORDER BY p.id;
"#,
        test_cases: &[
            case("ejemplo", "", "Tarjeta regalo\n", true),
            case(
                "menos ventas",
                "DELETE FROM lineas WHERE producto_id IN (7, 8);\n",
                "Silla\nLámpara\nTarjeta regalo\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-condicion-en-on",
        title: "La condición en su sitio",
        difficulty: Difficulty::Hard,
        topic: "LEFT JOIN",
        level: 3,
        concepts: &["ON", "WHERE"],
        description_md: r#"Muestra **todos** los clientes con el número de pedidos entregados de cada uno, `0` incluido, por orden de `id`.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "Ana | 2\nBruno | 2\nCarla | 0\nDiego | 1\nElena | 1\nFabio | 0\nGabi | 0\nHugo | 0",
        )],
        constraints: &[],
        hints: &[
            "En el `WHERE`, la condición elimina a quien no tiene pedidos entregados.",
            "En el `ON`, solo decide qué pedidos se emparejan.",
        ],
        starter_code: r#"SELECT c.nombre, count(p.id)
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
WHERE p.estado = 'entregado'
GROUP BY c.id
ORDER BY c.id;
"#,
        reference_solution: r#"SELECT c.nombre, count(p.id)
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id AND p.estado = 'entregado'
GROUP BY c.id, c.nombre
ORDER BY c.id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ana | 2\nBruno | 2\nCarla | 0\nDiego | 1\nElena | 1\nFabio | 0\nGabi | 0\nHugo | 0\n",
                true,
            ),
            case(
                "más entregados",
                "UPDATE pedidos SET estado = 'entregado' WHERE id IN (4, 10);\n",
                "Ana | 2\nBruno | 2\nCarla | 1\nDiego | 1\nElena | 1\nFabio | 1\nGabi | 0\nHugo | 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-detalle-pedido",
        title: "El detalle de un pedido",
        difficulty: Difficulty::Easy,
        topic: "varios JOIN",
        level: 1,
        concepts: &["unir varias tablas"],
        description_md: r#"Para cada línea de los pedidos de `Ana`, muestra la fecha, el nombre del producto y la cantidad, por fecha y nombre del producto.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "2026-01-05 | Portátil | 1\n2026-01-05 | Ratón | 1\n2026-01-28 | Teclado | 1\n2026-03-03 | Monitor | 1\n2026-04-06 | Bolígrafo | 10",
        )],
        constraints: &[],
        hints: &[
            "El camino es `clientes`, `pedidos`, `lineas` y `productos`.",
            "Cada `JOIN` añade una tabla con su condición.",
        ],
        starter_code: r#"SELECT p.fecha, l.producto_id, l.cantidad
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
JOIN lineas AS l ON l.pedido_id = p.id
WHERE c.nombre = 'Ana'
ORDER BY p.fecha;
"#,
        reference_solution: r#"SELECT p.fecha, pr.nombre, l.cantidad
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
JOIN lineas AS l ON l.pedido_id = p.id
JOIN productos AS pr ON pr.id = l.producto_id
WHERE c.nombre = 'Ana'
ORDER BY p.fecha, pr.nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2026-01-05 | Portátil | 1\n2026-01-05 | Ratón | 1\n2026-01-28 | Teclado | 1\n2026-03-03 | Monitor | 1\n2026-04-06 | Bolígrafo | 10\n",
                true,
            ),
            case(
                "otra línea",
                "INSERT INTO lineas VALUES (3, 5, 2, 4);\n",
                "2026-01-05 | Portátil | 1\n2026-01-05 | Ratón | 1\n2026-01-28 | Cuaderno | 2\n2026-01-28 | Teclado | 1\n2026-03-03 | Monitor | 1\n2026-04-06 | Bolígrafo | 10\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-jefes",
        title: "Quién manda sobre quién",
        difficulty: Difficulty::Medium,
        topic: "varios JOIN",
        level: 2,
        concepts: &["self join", "LEFT JOIN"],
        description_md: r#"Muestra el nombre de cada empleado y el de su jefe, por orden de `id`. Quien no tiene jefe debe salir con `-`.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "Rosa | -\nTomás | Rosa\nLucía | Rosa\nIván | Tomás\nNora | Tomás\nÓscar | Lucía\nPaula | Lucía\nSaúl | Óscar",
        )],
        constraints: &[],
        hints: &[
            "Usa `empleados` dos veces, con alias distintos.",
            "`LEFT JOIN` y `coalesce(j.nombre, '-')`.",
        ],
        starter_code: "SELECT e.nombre, e.jefe_id FROM empleados AS e ORDER BY e.id;\n",
        reference_solution: r#"SELECT e.nombre, coalesce(j.nombre, '-')
FROM empleados AS e
LEFT JOIN empleados AS j ON j.id = e.jefe_id
ORDER BY e.id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Rosa | -\nTomás | Rosa\nLucía | Rosa\nIván | Tomás\nNora | Tomás\nÓscar | Lucía\nPaula | Lucía\nSaúl | Óscar\n",
                true,
            ),
            case(
                "otro sin jefe",
                "UPDATE empleados SET jefe_id = NULL WHERE id = 3;\n",
                "Rosa | -\nTomás | Rosa\nLucía | -\nIván | Tomás\nNora | Tomás\nÓscar | Lucía\nPaula | Lucía\nSaúl | Óscar\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-sin-multiplicar",
        title: "Contar sin multiplicar",
        difficulty: Difficulty::Hard,
        topic: "varios JOIN",
        level: 3,
        concepts: &["count DISTINCT", "resumir antes de unir"],
        description_md: r#"Muestra, por cliente con pedidos, su nombre, cuántos pedidos tiene y el importe total de sus líneas, por nombre. Incluye los cancelados.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "Ana | 4 | 1115\nBruno | 2 | 160\nCarla | 1 | 360\nDiego | 2 | 1220\nElena | 2 | 172\nFabio | 1 | 70",
        )],
        constraints: &[],
        hints: &[
            "Al unir con `lineas`, cada pedido se repite por línea.",
            "`count(DISTINCT p.id)` cuenta cada pedido una vez.",
        ],
        starter_code: r#"SELECT c.nombre, count(p.id), sum(l.cantidad * l.precio)
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
JOIN lineas AS l ON l.pedido_id = p.id
GROUP BY c.id, c.nombre
ORDER BY c.nombre;
"#,
        reference_solution: r#"SELECT c.nombre, count(DISTINCT p.id), sum(l.cantidad * l.precio)
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
JOIN lineas AS l ON l.pedido_id = p.id
GROUP BY c.id, c.nombre
ORDER BY c.nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Ana | 4 | 1115\nBruno | 2 | 160\nCarla | 1 | 360\nDiego | 2 | 1220\nElena | 2 | 172\nFabio | 1 | 70\n",
                true,
            ),
            case(
                "más líneas",
                "INSERT INTO lineas VALUES (10, 1, 1, 900), (10, 2, 1, 20), (10, 3, 1, 45);\n",
                "Ana | 4 | 1115\nBruno | 2 | 160\nCarla | 1 | 360\nDiego | 2 | 1220\nElena | 2 | 172\nFabio | 1 | 1035\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-agenda",
        title: "Una sola lista",
        difficulty: Difficulty::Easy,
        topic: "conjuntos",
        level: 1,
        concepts: &["UNION ALL"],
        description_md: r#"Une los nombres de los clientes de `Quito` y de los empleados de `ventas` en una lista, con una segunda columna `cliente` o `empleado`. Ordénala por nombre.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "Bruno | cliente\nElena | cliente\nIván | empleado\nNora | empleado\nTomás | empleado",
        )],
        constraints: &[],
        hints: &[
            "Las dos consultas deben tener dos columnas.",
            "`ORDER BY` va una sola vez, al final.",
        ],
        starter_code: "SELECT nombre, 'cliente' FROM clientes WHERE ciudad = 'Quito'\nORDER BY nombre;\n",
        reference_solution: r#"SELECT nombre, 'cliente' AS tipo FROM clientes WHERE ciudad = 'Quito'
UNION ALL
SELECT nombre, 'empleado' FROM empleados WHERE puesto = 'ventas'
ORDER BY nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Bruno | cliente\nElena | cliente\nIván | empleado\nNora | empleado\nTomás | empleado\n",
                true,
            ),
            case(
                "más gente",
                "INSERT INTO clientes VALUES (20, 'Zoe', 'Quito', NULL, '2026-05-01');\nINSERT INTO empleados VALUES (20, 'Alba', 'ventas', 1800, 2);\n",
                "Alba | empleado\nBruno | cliente\nElena | cliente\nIván | empleado\nNora | empleado\nTomás | empleado\nZoe | cliente\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-los-dos-productos",
        title: "Han comprado los dos",
        difficulty: Difficulty::Medium,
        topic: "conjuntos",
        level: 2,
        concepts: &["INTERSECT"],
        description_md: r#"Muestra el `cliente_id` de quienes han comprado el producto 5 **y** el 6, por orden.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "2")],
        constraints: &[],
        hints: &[
            "Ninguna línea tiene dos productos a la vez: hacen falta dos consultas.",
            "`INTERSECT` deja lo común.",
        ],
        starter_code: r#"SELECT p.cliente_id
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
WHERE l.producto_id IN (5, 6)
ORDER BY p.cliente_id;
"#,
        reference_solution: r#"SELECT p.cliente_id FROM pedidos AS p JOIN lineas AS l ON l.pedido_id = p.id
WHERE l.producto_id = 5
INTERSECT
SELECT p.cliente_id FROM pedidos AS p JOIN lineas AS l ON l.pedido_id = p.id
WHERE l.producto_id = 6
ORDER BY cliente_id;
"#,
        test_cases: &[
            case("ejemplo", "", "2\n", true),
            case(
                "otro más",
                "INSERT INTO lineas VALUES (11, 5, 1, 4);\n",
                "1\n2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-insertar",
        title: "Añadir filas",
        difficulty: Difficulty::Easy,
        topic: "modificar datos",
        level: 1,
        concepts: &["INSERT"],
        description_md: r#"Añade a `productos` una `Mesa` con `id` 20, de la categoría 3, a 150 euros y con 4 unidades, y una `Planta` con `id` 21, de la categoría 4 y a 12 euros, sin indicar el stock.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT * FROM productos WHERE id >= 20 ORDER BY id;",
            "20 | Mesa | 3 | 150 | 4\n21 | Planta | 4 | 12 | 0",
        )],
        constraints: &[],
        hints: &[
            "Son dos `INSERT`, porque las columnas no son las mismas.",
            "Si no se nombra `stock`, toma su valor por defecto.",
        ],
        starter_code: "-- TODO: añade los dos productos\n",
        reference_solution: r#"INSERT INTO productos (id, nombre, categoria_id, precio, stock) VALUES (20, 'Mesa', 3, 150, 4);
INSERT INTO productos (id, nombre, categoria_id, precio) VALUES (21, 'Planta', 4, 12);
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT * FROM productos WHERE id >= 20 ORDER BY id;\n",
            "20 | Mesa | 3 | 150 | 4\n21 | Planta | 4 | 12 | 0\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-actualizar",
        title: "Subir precios",
        difficulty: Difficulty::Easy,
        topic: "modificar datos",
        level: 1,
        concepts: &["UPDATE", "WHERE"],
        description_md: r#"Sube 5 euros el precio de los productos de la categoría 1 que cuestan menos de 100. Los demás no cambian.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT nombre, precio FROM productos ORDER BY id;",
            "Portátil | 900\nRatón | 25\nTeclado | 50\nMonitor | 180\nCuaderno | 4\nBolígrafo | 2\nSilla | 120\nLámpara | 35\nCafetera | 60\nTarjeta regalo | 50",
        )],
        constraints: &[],
        hints: &[
            "El precio nuevo parte del actual: `precio = precio + 5`.",
            "Sin `WHERE` cambiarían todos.",
        ],
        starter_code: "UPDATE productos SET precio = 5;\n",
        reference_solution: "UPDATE productos SET precio = precio + 5 WHERE categoria_id = 1 AND precio < 100;\n",
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT nombre, precio FROM productos ORDER BY id;\n",
                "Portátil | 900\nRatón | 25\nTeclado | 50\nMonitor | 180\nCuaderno | 4\nBolígrafo | 2\nSilla | 120\nLámpara | 35\nCafetera | 60\nTarjeta regalo | 50\n",
                true,
            ),
            case(
                "justo en 100",
                "UPDATE productos SET precio = 100 WHERE id = 2;\n-- después\nSELECT nombre, precio FROM productos ORDER BY id;\n",
                "Portátil | 900\nRatón | 100\nTeclado | 50\nMonitor | 180\nCuaderno | 4\nBolígrafo | 2\nSilla | 120\nLámpara | 35\nCafetera | 60\nTarjeta regalo | 50\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-borrar-cancelados",
        title: "Borrar lo cancelado",
        difficulty: Difficulty::Medium,
        topic: "modificar datos",
        level: 2,
        concepts: &["DELETE", "subconsulta"],
        description_md: r#"Borra los pedidos cancelados y los clientes que **no tienen ningún pedido** después de ese borrado.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "-- después\nSELECT id FROM pedidos ORDER BY id;\nSELECT nombre FROM clientes ORDER BY id;",
            "1\n2\n3\n5\n6\n7\n8\n9\n10\n11\n12\nAna\nBruno\nDiego\nElena\nFabio",
        )],
        constraints: &[],
        hints: &[
            "Las líneas de un pedido se borran con él, por `ON DELETE CASCADE`.",
            "El orden importa: primero los pedidos.",
            "`id NOT IN (SELECT cliente_id FROM pedidos)`.",
        ],
        starter_code: "-- TODO: dos sentencias DELETE\n",
        reference_solution: r#"DELETE FROM pedidos WHERE estado = 'cancelado';
DELETE FROM clientes WHERE id NOT IN (SELECT cliente_id FROM pedidos);
"#,
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT id FROM pedidos ORDER BY id;\nSELECT nombre FROM clientes ORDER BY id;\n",
                "1\n2\n3\n5\n6\n7\n8\n9\n10\n11\n12\nAna\nBruno\nDiego\nElena\nFabio\n",
                true,
            ),
            case(
                "otro cancelado",
                "UPDATE pedidos SET estado = 'cancelado' WHERE id IN (10, 11);\n-- después\nSELECT id FROM pedidos ORDER BY id;\nSELECT nombre FROM clientes ORDER BY id;\n",
                "1\n2\n3\n5\n6\n7\n8\n9\n12\nAna\nBruno\nDiego\nElena\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-recibir-stock",
        title: "Recibir mercancía",
        difficulty: Difficulty::Medium,
        topic: "upsert",
        level: 2,
        concepts: &["ON CONFLICT", "excluded"],
        description_md: r#"Han llegado 10 `Ratón` (`id` 2, precio 22) y 3 `Tableta` (`id` 20, precio 250), los dos de la categoría 1. En **una** sentencia, crea los que falten; si ya existe, suma el stock y pon el precio nuevo.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT id, nombre, precio, stock FROM productos WHERE id IN (2, 20) ORDER BY id;",
            "2 | Ratón | 22 | 50\n20 | Tableta | 250 | 3",
        )],
        constraints: &[],
        hints: &[
            "`ON CONFLICT (id) DO UPDATE SET …`.",
            "`excluded.stock` es lo que llega y `productos.stock`, lo que había.",
        ],
        starter_code: r#"INSERT INTO productos (id, nombre, categoria_id, precio, stock)
VALUES (20, 'Tableta', 1, 250, 3);
"#,
        reference_solution: r#"INSERT INTO productos (id, nombre, categoria_id, precio, stock)
VALUES (2, 'Ratón', 1, 22, 10), (20, 'Tableta', 1, 250, 3)
ON CONFLICT (id) DO UPDATE
SET precio = excluded.precio, stock = productos.stock + excluded.stock;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT id, nombre, precio, stock FROM productos WHERE id IN (2, 20) ORDER BY id;\n",
                "2 | Ratón | 22 | 50\n20 | Tableta | 250 | 3\n",
                true,
            ),
            case(
                "ya existían",
                "INSERT INTO productos VALUES (20, 'Tableta', 1, 300, 7);\n-- después\nSELECT id, nombre, precio, stock FROM productos WHERE id IN (2, 20) ORDER BY id;\n",
                "2 | Ratón | 22 | 50\n20 | Tableta | 250 | 10\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-returning",
        title: "Saber qué ha cambiado",
        difficulty: Difficulty::Easy,
        topic: "upsert",
        level: 1,
        concepts: &["RETURNING", "UPDATE"],
        description_md: r#"Pasa a `enviado` el pedido 10 y devuelve su `id` y su `estado` en la misma sentencia.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "-- después\nSELECT count(*) FROM pedidos WHERE estado = 'enviado';",
            "10 | enviado\n3",
        )],
        constraints: &[],
        hints: &["`RETURNING` va al final del `UPDATE`."],
        starter_code: "UPDATE pedidos SET estado = 'enviado' WHERE id = 10;\n",
        reference_solution: "UPDATE pedidos SET estado = 'enviado' WHERE id = 10 RETURNING id, estado;\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT count(*) FROM pedidos WHERE estado = 'enviado';\n",
            "10 | enviado\n3\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-copiar-filas",
        title: "Insertar desde una consulta",
        difficulty: Difficulty::Medium,
        topic: "upsert",
        level: 2,
        concepts: &["INSERT SELECT"],
        description_md: r#"La tabla `agotados (id, nombre)` ya existe, vacía. Llénala con los productos sin stock, con una sola sentencia.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `agotados`: `id`, `nombre`"#,
        examples: &[example(
            "CREATE TABLE agotados (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\n-- después\nSELECT * FROM agotados ORDER BY id;",
            "4 | Monitor\n9 | Cafetera",
        )],
        constraints: &[],
        hints: &["En lugar de `VALUES` se escribe un `SELECT`."],
        starter_code: "INSERT INTO agotados (id, nombre) VALUES (4, 'Monitor');\n",
        reference_solution: "INSERT INTO agotados (id, nombre)\nSELECT id, nombre FROM productos WHERE stock = 0;\n",
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE agotados (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\n-- después\nSELECT * FROM agotados ORDER BY id;\n",
                "4 | Monitor\n9 | Cafetera\n",
                true,
            ),
            case(
                "más agotados",
                "CREATE TABLE agotados (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\nUPDATE productos SET stock = 0 WHERE id IN (1, 7);\n-- después\nSELECT * FROM agotados ORDER BY id;\n",
                "1 | Portátil\n4 | Monitor\n7 | Silla\n9 | Cafetera\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-sobre-la-media",
        title: "Por encima de la media",
        difficulty: Difficulty::Easy,
        topic: "subconsultas",
        level: 1,
        concepts: &["subconsulta escalar", "avg"],
        description_md: r#"Muestra el nombre y el sueldo de quienes cobran más que la media, del mayor al menor.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example("", "Rosa | 5000\nLucía | 3800\nTomás | 3200")],
        constraints: &[],
        hints: &["La media es otra consulta, entre paréntesis."],
        starter_code: "SELECT nombre, sueldo FROM empleados WHERE sueldo > 3500 ORDER BY sueldo DESC;\n",
        reference_solution: r#"SELECT nombre, sueldo
FROM empleados
WHERE sueldo > (SELECT avg(sueldo) FROM empleados)
ORDER BY sueldo DESC;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Rosa | 5000\nLucía | 3800\nTomás | 3200\n",
                true,
            ),
            case(
                "sube la media",
                "UPDATE empleados SET sueldo = 9000 WHERE id = 1;\n",
                "Rosa | 9000\nLucía | 3800\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-compradores",
        title: "Quién ha comprado un producto",
        difficulty: Difficulty::Medium,
        topic: "subconsultas",
        level: 2,
        concepts: &["IN", "JOIN"],
        description_md: r#"Muestra el nombre de los clientes que han pedido algún producto de más de 100 euros (precio actual), sin repetir y por nombre.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "Ana\nCarla\nDiego\nElena")],
        constraints: &[],
        hints: &[
            "La subconsulta devuelve los `cliente_id`; dentro necesita unir `pedidos`, `lineas` y `productos`.",
            "Con `IN` nadie se repite.",
        ],
        starter_code: r#"SELECT c.nombre
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
ORDER BY c.nombre;
"#,
        reference_solution: r#"SELECT nombre
FROM clientes
WHERE id IN (
    SELECT p.cliente_id
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    JOIN productos AS pr ON pr.id = l.producto_id
    WHERE pr.precio > 100
)
ORDER BY nombre;
"#,
        test_cases: &[
            case("ejemplo", "", "Ana\nCarla\nDiego\nElena\n", true),
            case(
                "otro caro",
                "UPDATE productos SET precio = 130 WHERE id = 9;\n",
                "Ana\nBruno\nCarla\nDiego\nElena\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-media-de-totales",
        title: "La media de los totales",
        difficulty: Difficulty::Hard,
        topic: "subconsultas",
        level: 3,
        concepts: &["tabla derivada"],
        description_md: r#"Muestra el importe medio por pedido, con dos decimales, sin contar los cancelados.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "248.82")],
        constraints: &[],
        hints: &[
            "Primero, una consulta con el importe de cada pedido.",
            "Esa consulta va en el `FROM` de otra, con un alias.",
        ],
        starter_code: "SELECT round(avg(cantidad * precio), 2) FROM lineas;\n",
        reference_solution: r#"SELECT round(avg(importe), 2)
FROM (
    SELECT sum(l.cantidad * l.precio) AS importe
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    WHERE p.estado <> 'cancelado'
    GROUP BY p.id
) AS totales;
"#,
        test_cases: &[
            case("ejemplo", "", "248.82\n", true),
            case(
                "más líneas",
                "INSERT INTO lineas VALUES (3, 1, 1, 901);\nUPDATE pedidos SET estado = 'cancelado' WHERE id = 9;\n",
                "267.3\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-con-entregas",
        title: "Clientes con entregas",
        difficulty: Difficulty::Easy,
        topic: "EXISTS",
        level: 1,
        concepts: &["EXISTS", "correlacionada"],
        description_md: r#"Muestra el nombre de los clientes con algún pedido `entregado`, por nombre y sin repetir.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example("", "Ana\nBruno\nDiego\nElena")],
        constraints: &[],
        hints: &["Dentro de `EXISTS`, compara `p.cliente_id = c.id`."],
        starter_code: "SELECT c.nombre FROM clientes AS c ORDER BY c.nombre;\n",
        reference_solution: r#"SELECT c.nombre
FROM clientes AS c
WHERE EXISTS (
    SELECT 1 FROM pedidos AS p
    WHERE p.cliente_id = c.id AND p.estado = 'entregado'
)
ORDER BY c.nombre;
"#,
        test_cases: &[
            case("ejemplo", "", "Ana\nBruno\nDiego\nElena\n", true),
            case(
                "otra entrega",
                "UPDATE pedidos SET estado = 'entregado' WHERE id IN (4, 11);\n",
                "Ana\nBruno\nCarla\nDiego\nElena\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-categorias-vacias",
        title: "Lo que falta, con nulos",
        difficulty: Difficulty::Medium,
        topic: "EXISTS",
        level: 2,
        concepts: &["NOT EXISTS", "NOT IN"],
        description_md: r#"Esta consulta debería mostrar las categorías sin productos, pero no devuelve nada, porque hay un producto sin categoría. Arréglala. Ordena por nombre.

Tablas:

- `categorias`: `id`, `nombre`
- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example("", "Jardín")],
        constraints: &[],
        hints: &[
            "`NOT IN` con un `NULL` en la lista nunca es verdadero.",
            "`NOT EXISTS` no tiene ese problema.",
        ],
        starter_code: r#"SELECT c.nombre
FROM categorias AS c
WHERE c.id NOT IN (SELECT categoria_id FROM productos)
ORDER BY c.nombre;
"#,
        reference_solution: r#"SELECT c.nombre
FROM categorias AS c
WHERE NOT EXISTS (SELECT 1 FROM productos AS p WHERE p.categoria_id = c.id)
ORDER BY c.nombre;
"#,
        test_cases: &[
            case("ejemplo", "", "Jardín\n", true),
            case(
                "otra vacía",
                "INSERT INTO categorias VALUES (9, 'Arte');\n",
                "Arte\nJardín\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-todo-entregado",
        title: "Todos sus pedidos",
        difficulty: Difficulty::Hard,
        topic: "EXISTS",
        level: 3,
        concepts: &["doble negación"],
        description_md: r#"Muestra el nombre de los clientes que tienen pedidos y **todos** están entregados, por nombre.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example("", "Bruno")],
        constraints: &[],
        hints: &[
            "«Todos entregados» es «no existe uno que no lo esté».",
            "Quien no tiene pedidos también cumple eso: hace falta otra condición.",
        ],
        starter_code: r#"SELECT DISTINCT c.nombre
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
WHERE p.estado = 'entregado'
ORDER BY c.nombre;
"#,
        reference_solution: r#"SELECT c.nombre
FROM clientes AS c
WHERE EXISTS (SELECT 1 FROM pedidos AS p WHERE p.cliente_id = c.id)
  AND NOT EXISTS (
      SELECT 1 FROM pedidos AS p
      WHERE p.cliente_id = c.id AND p.estado <> 'entregado'
  )
ORDER BY c.nombre;
"#,
        test_cases: &[
            case("ejemplo", "", "Bruno\n", true),
            case(
                "más entregas",
                "UPDATE pedidos SET estado = 'entregado' WHERE cliente_id IN (4, 5);\n",
                "Bruno\nDiego\nElena\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-with",
        title: "Un paso con nombre",
        difficulty: Difficulty::Easy,
        topic: "CTE",
        level: 1,
        concepts: &["WITH"],
        description_md: r#"Completa la consulta: `totales` tiene el importe de cada pedido. Muestra el `pedido_id` y el importe de los que pasan de 200, del mayor al menor.

Tablas:

- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "9 | 965\n1 | 870\n4 | 360\n5 | 255")],
        constraints: &[],
        hints: &["La consulta final usa `totales` como si fuera una tabla."],
        starter_code: r#"WITH totales AS (
    SELECT pedido_id, sum(cantidad * precio) AS importe
    FROM lineas
    GROUP BY pedido_id
)
SELECT count(*) FROM totales;
"#,
        reference_solution: r#"WITH totales AS (
    SELECT pedido_id, sum(cantidad * precio) AS importe
    FROM lineas
    GROUP BY pedido_id
)
SELECT pedido_id, importe FROM totales WHERE importe > 200 ORDER BY importe DESC;
"#,
        test_cases: &[
            case("ejemplo", "", "9 | 965\n1 | 870\n4 | 360\n5 | 255\n", true),
            case(
                "más líneas",
                "INSERT INTO lineas VALUES (3, 1, 1, 900);\n",
                "9 | 965\n3 | 945\n1 | 870\n4 | 360\n5 | 255\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-dos-pasos",
        title: "Dos pasos encadenados",
        difficulty: Difficulty::Medium,
        topic: "CTE",
        level: 2,
        concepts: &["WITH", "encadenar"],
        description_md: r#"Muestra el nombre y las unidades vendidas de los productos que venden más unidades que la media de los productos vendidos, de más a menos.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "Bolígrafo | 30\nCuaderno | 18")],
        constraints: &[],
        hints: &[
            "Primer paso: unidades por producto. Segundo: su media.",
            "Los pasos se separan con una coma y `WITH` se escribe una vez.",
        ],
        starter_code: r#"WITH ventas AS (
    SELECT producto_id, cantidad AS unidades FROM lineas
)
SELECT producto_id, unidades FROM ventas;
"#,
        reference_solution: r#"WITH ventas AS (
    SELECT producto_id, sum(cantidad) AS unidades
    FROM lineas
    GROUP BY producto_id
),
media AS (
    SELECT avg(unidades) AS valor FROM ventas
)
SELECT p.nombre, v.unidades
FROM ventas AS v
JOIN productos AS p ON p.id = v.producto_id
WHERE v.unidades > (SELECT valor FROM media)
ORDER BY v.unidades DESC;
"#,
        test_cases: &[
            case("ejemplo", "", "Bolígrafo | 30\nCuaderno | 18\n", true),
            case(
                "otras ventas",
                "UPDATE lineas SET cantidad = 40 WHERE producto_id = 7 AND pedido_id = 5;\n",
                "Silla | 41\nBolígrafo | 30\nCuaderno | 18\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-serie",
        title: "Contar hasta diez",
        difficulty: Difficulty::Easy,
        topic: "recursividad",
        level: 1,
        concepts: &["WITH RECURSIVE", "condición de parada"],
        description_md: "Genera los números del 1 al 10, uno por fila, con una consulta recursiva.",
        examples: &[example("", "1\n2\n3\n4\n5\n6\n7\n8\n9\n10")],
        constraints: &[],
        hints: &[
            "Empieza en 1 y suma 1 en cada vuelta.",
            "La condición de parada es `WHERE n < 10`.",
        ],
        starter_code: r#"WITH RECURSIVE numeros (n) AS (
    SELECT 1
    -- TODO: añade el paso recursivo
)
SELECT n FROM numeros;
"#,
        reference_solution: r#"WITH RECURSIVE numeros (n) AS (
    SELECT 1
    UNION ALL
    SELECT n + 1 FROM numeros WHERE n < 10
)
SELECT n FROM numeros;
"#,
        test_cases: &[case("ejemplo", "", "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-equipo",
        title: "Todo el equipo",
        difficulty: Difficulty::Medium,
        topic: "recursividad",
        level: 2,
        concepts: &["jerarquía", "nivel"],
        description_md: r#"Muestra el nombre y el nivel de todas las personas a cargo de `Rosa`, directa o indirectamente, sin incluirla. Sus subordinados directos son el nivel 1. Ordena por nivel y nombre.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "Lucía | 1\nTomás | 1\nIván | 2\nNora | 2\nPaula | 2\nÓscar | 2\nSaúl | 3",
        )],
        constraints: &[],
        hints: &[
            "El punto de partida es Rosa, con nivel 0.",
            "El paso une `empleados` con la propia CTE por `jefe_id`.",
        ],
        starter_code: "SELECT nombre, 1 AS nivel\nFROM empleados\nWHERE jefe_id = 1\nORDER BY nombre;\n",
        reference_solution: r#"WITH RECURSIVE equipo AS (
    SELECT id, nombre, 0 AS nivel FROM empleados WHERE nombre = 'Rosa'
    UNION ALL
    SELECT e.id, e.nombre, equipo.nivel + 1
    FROM empleados AS e
    JOIN equipo ON e.jefe_id = equipo.id
)
SELECT nombre, nivel FROM equipo WHERE nivel > 0 ORDER BY nivel, nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Lucía | 1\nTomás | 1\nIván | 2\nNora | 2\nPaula | 2\nÓscar | 2\nSaúl | 3\n",
                true,
            ),
            case(
                "un nivel más",
                "INSERT INTO empleados VALUES (20, 'Alba', 'sistemas', 1500, 8);\n",
                "Lucía | 1\nTomás | 1\nIván | 2\nNora | 2\nPaula | 2\nÓscar | 2\nSaúl | 3\nAlba | 4\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-dias-sin-pedidos",
        title: "Rellenar los días vacíos",
        difficulty: Difficulty::Hard,
        topic: "recursividad",
        level: 3,
        concepts: &["calendario", "LEFT JOIN"],
        description_md: r#"Muestra cada día del `2026-03-30` al `2026-04-06` con su número de pedidos, también los días sin ninguno.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "2026-03-30 | 0\n2026-03-31 | 0\n2026-04-01 | 1\n2026-04-02 | 0\n2026-04-03 | 0\n2026-04-04 | 0\n2026-04-05 | 0\n2026-04-06 | 2",
        )],
        constraints: &[],
        hints: &[
            "Genera los días con `date(dia, '+1 day')`.",
            "Une los pedidos con `LEFT JOIN` y cuenta `p.id`.",
        ],
        starter_code: r#"SELECT fecha, count(*)
FROM pedidos
WHERE fecha BETWEEN '2026-03-30' AND '2026-04-06'
GROUP BY fecha;
"#,
        reference_solution: r#"WITH RECURSIVE dias (dia) AS (
    SELECT '2026-03-30'
    UNION ALL
    SELECT date(dia, '+1 day') FROM dias WHERE dia < '2026-04-06'
)
SELECT d.dia, count(p.id)
FROM dias AS d
LEFT JOIN pedidos AS p ON p.fecha = d.dia
GROUP BY d.dia
ORDER BY d.dia;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2026-03-30 | 0\n2026-03-31 | 0\n2026-04-01 | 1\n2026-04-02 | 0\n2026-04-03 | 0\n2026-04-04 | 0\n2026-04-05 | 0\n2026-04-06 | 2\n",
                true,
            ),
            case(
                "más pedidos",
                "INSERT INTO pedidos VALUES (20, 1, '2026-03-31', 'pendiente'), (21, 2, '2026-04-07', 'pendiente');\n",
                "2026-03-30 | 0\n2026-03-31 | 1\n2026-04-01 | 1\n2026-04-02 | 0\n2026-04-03 | 0\n2026-04-04 | 0\n2026-04-05 | 0\n2026-04-06 | 2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-comparar-con-grupo",
        title: "Comparar con el grupo",
        difficulty: Difficulty::Easy,
        topic: "ventanas",
        level: 1,
        concepts: &["OVER", "PARTITION BY"],
        description_md: r#"Muestra el nombre, el puesto, el sueldo y el sueldo más alto de su puesto, por orden de `id`.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "Rosa | dirección | 5000 | 5000\nTomás | ventas | 3200 | 3200\nLucía | sistemas | 3800 | 3800\nIván | ventas | 2100 | 3200\nNora | ventas | 2100 | 3200\nÓscar | sistemas | 2700 | 3800\nPaula | sistemas | 2900 | 3800\nSaúl | sistemas | 1900 | 3800",
        )],
        constraints: &[],
        hints: &["`max(sueldo) OVER (PARTITION BY puesto)` no reduce las filas."],
        starter_code: "SELECT nombre, puesto, sueldo, sueldo\nFROM empleados\nORDER BY id;\n",
        reference_solution: r#"SELECT nombre, puesto, sueldo, max(sueldo) OVER (PARTITION BY puesto)
FROM empleados
ORDER BY id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Rosa | dirección | 5000 | 5000\nTomás | ventas | 3200 | 3200\nLucía | sistemas | 3800 | 3800\nIván | ventas | 2100 | 3200\nNora | ventas | 2100 | 3200\nÓscar | sistemas | 2700 | 3800\nPaula | sistemas | 2900 | 3800\nSaúl | sistemas | 1900 | 3800\n",
                true,
            ),
            case(
                "otro máximo",
                "UPDATE empleados SET sueldo = 4100 WHERE id = 5;\n",
                "Rosa | dirección | 5000 | 5000\nTomás | ventas | 3200 | 4100\nLucía | sistemas | 3800 | 3800\nIván | ventas | 2100 | 4100\nNora | ventas | 4100 | 4100\nÓscar | sistemas | 2700 | 3800\nPaula | sistemas | 2900 | 3800\nSaúl | sistemas | 1900 | 3800\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-clasificacion",
        title: "Una clasificación con empates",
        difficulty: Difficulty::Medium,
        topic: "ventanas",
        level: 2,
        concepts: &["rank"],
        description_md: r#"Clasifica a los empleados por sueldo, del mayor al menor: posición, nombre y sueldo. Los empatados comparten posición y la siguiente se salta. Ordena por posición y nombre.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "1 | Rosa | 5000\n2 | Lucía | 3800\n3 | Tomás | 3200\n4 | Paula | 2900\n5 | Óscar | 2700\n6 | Iván | 2100\n6 | Nora | 2100\n8 | Saúl | 1900",
        )],
        constraints: &[],
        hints: &["`rank()` deja huecos; `dense_rank()`, no."],
        starter_code: r#"SELECT row_number() OVER (ORDER BY sueldo DESC) AS posicion, nombre, sueldo
FROM empleados
ORDER BY posicion, nombre;
"#,
        reference_solution: r#"SELECT rank() OVER (ORDER BY sueldo DESC) AS posicion, nombre, sueldo
FROM empleados
ORDER BY posicion, nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | Rosa | 5000\n2 | Lucía | 3800\n3 | Tomás | 3200\n4 | Paula | 2900\n5 | Óscar | 2700\n6 | Iván | 2100\n6 | Nora | 2100\n8 | Saúl | 1900\n",
                true,
            ),
            case(
                "otro empate",
                "UPDATE empleados SET sueldo = 3800 WHERE id = 2;\n",
                "1 | Rosa | 5000\n2 | Lucía | 3800\n2 | Tomás | 3800\n4 | Paula | 2900\n5 | Óscar | 2700\n6 | Iván | 2100\n6 | Nora | 2100\n8 | Saúl | 1900\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-mejores-por-grupo",
        title: "Los dos primeros de cada grupo",
        difficulty: Difficulty::Hard,
        topic: "ventanas",
        level: 3,
        concepts: &["row_number", "CTE"],
        description_md: r#"Muestra el puesto, el nombre y el sueldo de los dos mejor pagados de cada puesto. A igual sueldo, primero el `id` menor. Ordena por puesto y sueldo de mayor a menor.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "dirección | Rosa | 5000\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nventas | Tomás | 3200\nventas | Iván | 2100",
        )],
        constraints: &[],
        hints: &[
            "Numera con `row_number()` dentro de cada puesto.",
            "No se puede filtrar por la ventana en el mismo `WHERE`: usa una CTE.",
        ],
        starter_code: "SELECT puesto, nombre, sueldo\nFROM empleados\nORDER BY puesto, sueldo DESC\nLIMIT 2;\n",
        reference_solution: r#"WITH clasificados AS (
    SELECT puesto, nombre, sueldo,
        row_number() OVER (PARTITION BY puesto ORDER BY sueldo DESC, id) AS orden
    FROM empleados
)
SELECT puesto, nombre, sueldo
FROM clasificados
WHERE orden <= 2
ORDER BY puesto, orden;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "dirección | Rosa | 5000\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nventas | Tomás | 3200\nventas | Iván | 2100\n",
                true,
            ),
            case(
                "otro puesto",
                "INSERT INTO empleados VALUES (20, 'Alba', 'dirección', 4900, 1), (21, 'Ciro', 'dirección', 4800, 1);\n",
                "dirección | Rosa | 5000\ndirección | Alba | 4900\nsistemas | Lucía | 3800\nsistemas | Paula | 2900\nventas | Tomás | 3200\nventas | Iván | 2100\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-acumulado",
        title: "Un total acumulado",
        difficulty: Difficulty::Easy,
        topic: "ventanas",
        level: 1,
        concepts: &["sum OVER", "ORDER BY"],
        description_md: r#"Para el producto 5, muestra el `pedido_id`, la `cantidad` y el total acumulado hasta ese pedido, por orden de `pedido_id`.

Tablas:

- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example("", "2 | 10 | 10\n8 | 5 | 15\n12 | 3 | 18")],
        constraints: &[],
        hints: &["`ORDER BY` dentro de `OVER` hace que la suma avance."],
        starter_code: r#"SELECT pedido_id, cantidad, sum(cantidad) OVER ()
FROM lineas
WHERE producto_id = 5
ORDER BY pedido_id;
"#,
        reference_solution: r#"SELECT pedido_id, cantidad, sum(cantidad) OVER (ORDER BY pedido_id)
FROM lineas
WHERE producto_id = 5
ORDER BY pedido_id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2 | 10 | 10\n8 | 5 | 15\n12 | 3 | 18\n",
                true,
            ),
            case(
                "más ventas",
                "INSERT INTO lineas VALUES (1, 5, 7, 4), (9, 5, 1, 4);\n",
                "1 | 7 | 7\n2 | 10 | 17\n8 | 5 | 22\n9 | 1 | 23\n12 | 3 | 26\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-dias-entre-pedidos",
        title: "Días entre pedidos",
        difficulty: Difficulty::Medium,
        topic: "ventanas",
        level: 2,
        concepts: &["lag", "julianday"],
        description_md: r#"Para los pedidos del cliente 1, muestra el `id`, la fecha y los días enteros desde su pedido anterior (`NULL` en el primero), por fecha.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "",
            "1 | 2026-01-05 | NULL\n3 | 2026-01-28 | 23\n7 | 2026-03-03 | 34\n11 | 2026-04-06 | 34",
        )],
        constraints: &[],
        hints: &[
            "`lag(fecha) OVER (ORDER BY fecha)` da la fecha anterior.",
            "Resta los `julianday` y convierte a entero.",
        ],
        starter_code: "SELECT id, fecha, 0 AS dias\nFROM pedidos\nWHERE cliente_id = 1\nORDER BY fecha;\n",
        reference_solution: r#"SELECT id, fecha,
    CAST(julianday(fecha) - julianday(lag(fecha) OVER (ORDER BY fecha)) AS INTEGER) AS dias
FROM pedidos
WHERE cliente_id = 1
ORDER BY fecha;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | 2026-01-05 | NULL\n3 | 2026-01-28 | 23\n7 | 2026-03-03 | 34\n11 | 2026-04-06 | 34\n",
                true,
            ),
            case(
                "otro pedido",
                "INSERT INTO pedidos VALUES (20, 1, '2026-02-10', 'entregado');\n",
                "1 | 2026-01-05 | NULL\n3 | 2026-01-28 | 23\n20 | 2026-02-10 | 13\n7 | 2026-03-03 | 21\n11 | 2026-04-06 | 34\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-media-movil",
        title: "Una media móvil",
        difficulty: Difficulty::Hard,
        topic: "ventanas",
        level: 3,
        concepts: &["marco", "ROWS"],
        description_md: r#"Muestra el `id`, el `precio` y la media del precio de esa fila, la anterior y la siguiente, con un decimal, por orden de `id`.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "",
            "1 | 900 | 460.0\n2 | 20 | 321.7\n3 | 45 | 81.7\n4 | 180 | 76.3\n5 | 4 | 62.0\n6 | 2 | 42.0\n7 | 120 | 52.3\n8 | 35 | 71.7\n9 | 60 | 48.3\n10 | 50 | 55.0",
        )],
        constraints: &[],
        hints: &[
            "`ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING`.",
            "En los extremos hay solo dos filas, y la media lo tiene en cuenta.",
        ],
        starter_code: "SELECT id, precio, round(avg(precio) OVER (ORDER BY id), 1)\nFROM productos\nORDER BY id;\n",
        reference_solution: r#"SELECT id, precio,
    round(avg(precio) OVER (ORDER BY id ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING), 1)
FROM productos
ORDER BY id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "1 | 900 | 460.0\n2 | 20 | 321.7\n3 | 45 | 81.7\n4 | 180 | 76.3\n5 | 4 | 62.0\n6 | 2 | 42.0\n7 | 120 | 52.3\n8 | 35 | 71.7\n9 | 60 | 48.3\n10 | 50 | 55.0\n",
                true,
            ),
            case(
                "otro precio",
                "UPDATE productos SET precio = 1 WHERE id = 5;\n",
                "1 | 900 | 460.0\n2 | 20 | 321.7\n3 | 45 | 81.7\n4 | 180 | 75.3\n5 | 1 | 61.0\n6 | 2 | 41.0\n7 | 120 | 52.3\n8 | 35 | 71.7\n9 | 60 | 48.3\n10 | 50 | 55.0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-crear-tabla",
        title: "Una tabla con reglas",
        difficulty: Difficulty::Easy,
        topic: "crear tablas",
        level: 1,
        concepts: &["CREATE TABLE", "NOT NULL", "CHECK"],
        description_md: "Crea la tabla `libros` con `id` como clave primaria entera, `titulo` de texto obligatorio, `paginas` entero mayor que 0 y `estado` de texto obligatorio, que por defecto es `disponible`.",
        examples: &[example(
            "-- después\nINSERT INTO libros (id, titulo, paginas) VALUES (1, 'Rayuela', 600);\nINSERT INTO libros (id, titulo, paginas) VALUES (1, 'Repetido', 10);\nINSERT INTO libros (id, titulo, paginas) VALUES (2, NULL, 10);\nINSERT INTO libros (id, titulo, paginas) VALUES (3, 'Vacío', 0);\nSELECT * FROM libros;",
            "rechazado: PRIMARY KEY\nrechazado: NOT NULL\nrechazado: CHECK\n1 | Rayuela | 600 | disponible",
        )],
        constraints: &[],
        hints: &[
            "`CHECK (paginas > 0)` va detrás del tipo.",
            "`NOT NULL DEFAULT 'disponible'`.",
        ],
        starter_code: "CREATE TABLE libros (id INTEGER, titulo TEXT, paginas INTEGER, estado TEXT);\n",
        reference_solution: r#"CREATE TABLE libros (
    id INTEGER PRIMARY KEY,
    titulo TEXT NOT NULL,
    paginas INTEGER CHECK (paginas > 0),
    estado TEXT NOT NULL DEFAULT 'disponible'
);
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nINSERT INTO libros (id, titulo, paginas) VALUES (1, 'Rayuela', 600);\nINSERT INTO libros (id, titulo, paginas) VALUES (1, 'Repetido', 10);\nINSERT INTO libros (id, titulo, paginas) VALUES (2, NULL, 10);\nINSERT INTO libros (id, titulo, paginas) VALUES (3, 'Vacío', 0);\nSELECT * FROM libros;\n",
            "rechazado: PRIMARY KEY\nrechazado: NOT NULL\nrechazado: CHECK\n1 | Rayuela | 600 | disponible\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-clave-compuesta",
        title: "Reservas sin choques",
        difficulty: Difficulty::Medium,
        topic: "crear tablas",
        level: 2,
        concepts: &["clave compuesta", "CHECK"],
        description_md: "Crea `reservas` con `sala`, `dia` (textos), `inicio` y `fin` (enteros), todas obligatorias. No puede haber dos reservas de la misma sala, el mismo día y a la misma hora de inicio, y `fin` debe ser mayor que `inicio`.",
        examples: &[example(
            "-- después\nINSERT INTO reservas VALUES ('A', '2026-05-01', 10, 11), ('A', '2026-05-01', 11, 12), ('B', '2026-05-01', 10, 11);\nINSERT INTO reservas VALUES ('A', '2026-05-01', 9, 9);\nINSERT INTO reservas VALUES ('A', NULL, 9, 10);\nSELECT count(*) FROM reservas;\nINSERT OR IGNORE INTO reservas VALUES ('A', '2026-05-01', 10, 15);\nSELECT count(*), max(fin) FROM reservas;",
            "rechazado: CHECK\nrechazado: NOT NULL\n3\n3 | 12",
        )],
        constraints: &[],
        hints: &[
            "Una clave de varias columnas va al final: `PRIMARY KEY (sala, dia, inicio)`.",
            "El `CHECK` que compara dos columnas también.",
        ],
        starter_code: r#"CREATE TABLE reservas (
    sala TEXT PRIMARY KEY,
    dia TEXT,
    inicio INTEGER,
    fin INTEGER
);
"#,
        reference_solution: r#"CREATE TABLE reservas (
    sala TEXT NOT NULL,
    dia TEXT NOT NULL,
    inicio INTEGER NOT NULL,
    fin INTEGER NOT NULL,
    PRIMARY KEY (sala, dia, inicio),
    CHECK (fin > inicio)
);
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nINSERT INTO reservas VALUES ('A', '2026-05-01', 10, 11), ('A', '2026-05-01', 11, 12), ('B', '2026-05-01', 10, 11);\nINSERT INTO reservas VALUES ('A', '2026-05-01', 9, 9);\nINSERT INTO reservas VALUES ('A', NULL, 9, 10);\nSELECT count(*) FROM reservas;\nINSERT OR IGNORE INTO reservas VALUES ('A', '2026-05-01', 10, 15);\nSELECT count(*), max(fin) FROM reservas;\n",
            "rechazado: CHECK\nrechazado: NOT NULL\n3\n3 | 12\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-uno-a-muchos",
        title: "Autores y libros",
        difficulty: Difficulty::Easy,
        topic: "relaciones",
        level: 1,
        concepts: &["REFERENCES", "clave foránea"],
        description_md: r#"La tabla `autores (id, nombre)` ya existe. Crea `libros` con `id` como clave primaria, `titulo` obligatorio y `autor_id` obligatorio, que debe existir en `autores`.

Tablas:

- `autores`: `id`, `nombre`"#,
        examples: &[example(
            "CREATE TABLE autores (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\nINSERT INTO autores VALUES (1, 'Borges'), (2, 'Cortázar');\n-- después\nINSERT INTO libros VALUES (1, 'Ficciones', 1);\nINSERT INTO libros VALUES (2, 'Anónimo', 9);\nINSERT INTO libros VALUES (3, 'Sin autor', NULL);\nDELETE FROM autores WHERE id = 1;\nSELECT * FROM libros;",
            "rechazado: FOREIGN KEY\nrechazado: NOT NULL\nrechazado: FOREIGN KEY\n1 | Ficciones | 1",
        )],
        constraints: &[],
        hints: &["`autor_id INTEGER NOT NULL REFERENCES autores (id)`."],
        starter_code: r#"CREATE TABLE libros (
    id INTEGER PRIMARY KEY,
    titulo TEXT NOT NULL,
    autor_id INTEGER
);
"#,
        reference_solution: r#"CREATE TABLE libros (
    id INTEGER PRIMARY KEY,
    titulo TEXT NOT NULL,
    autor_id INTEGER NOT NULL REFERENCES autores (id)
);
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE autores (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\nINSERT INTO autores VALUES (1, 'Borges'), (2, 'Cortázar');\n-- después\nINSERT INTO libros VALUES (1, 'Ficciones', 1);\nINSERT INTO libros VALUES (2, 'Anónimo', 9);\nINSERT INTO libros VALUES (3, 'Sin autor', NULL);\nDELETE FROM autores WHERE id = 1;\nSELECT * FROM libros;\n",
            "rechazado: FOREIGN KEY\nrechazado: NOT NULL\nrechazado: FOREIGN KEY\n1 | Ficciones | 1\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-muchos-a-muchos",
        title: "Etiquetas de productos",
        difficulty: Difficulty::Medium,
        topic: "relaciones",
        level: 2,
        concepts: &["tabla intermedia", "CASCADE"],
        description_md: r#"La tabla `etiquetas (id, nombre)` ya existe. Crea `producto_etiqueta` con `producto_id` y `etiqueta_id`: las dos deben existir, no puede repetirse la pareja y, al borrar una etiqueta o un producto, desaparece la relación.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `etiquetas`: `id`, `nombre`"#,
        examples: &[example(
            "CREATE TABLE etiquetas (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\nINSERT INTO etiquetas VALUES (1, 'oferta'), (2, 'nuevo');\n-- después\nINSERT INTO producto_etiqueta VALUES (1, 1), (1, 2), (10, 1);\nINSERT INTO producto_etiqueta VALUES (99, 1);\nINSERT INTO producto_etiqueta VALUES (1, 99);\nINSERT OR IGNORE INTO producto_etiqueta VALUES (1, 1);\nSELECT count(*) FROM producto_etiqueta;\nDELETE FROM etiquetas WHERE id = 2;\nDELETE FROM productos WHERE id = 10;\nSELECT * FROM producto_etiqueta;",
            "rechazado: FOREIGN KEY\nrechazado: FOREIGN KEY\n3\n1 | 1",
        )],
        constraints: &[],
        hints: &[
            "La clave primaria son las dos columnas juntas.",
            "Añade `ON DELETE CASCADE` a cada clave foránea.",
        ],
        starter_code: "CREATE TABLE producto_etiqueta (\n    producto_id INTEGER,\n    etiqueta_id INTEGER\n);\n",
        reference_solution: r#"CREATE TABLE producto_etiqueta (
    producto_id INTEGER NOT NULL REFERENCES productos (id) ON DELETE CASCADE,
    etiqueta_id INTEGER NOT NULL REFERENCES etiquetas (id) ON DELETE CASCADE,
    PRIMARY KEY (producto_id, etiqueta_id)
);
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE etiquetas (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);\nINSERT INTO etiquetas VALUES (1, 'oferta'), (2, 'nuevo');\n-- después\nINSERT INTO producto_etiqueta VALUES (1, 1), (1, 2), (10, 1);\nINSERT INTO producto_etiqueta VALUES (99, 1);\nINSERT INTO producto_etiqueta VALUES (1, 99);\nINSERT OR IGNORE INTO producto_etiqueta VALUES (1, 1);\nSELECT count(*) FROM producto_etiqueta;\nDELETE FROM etiquetas WHERE id = 2;\nDELETE FROM productos WHERE id = 10;\nSELECT * FROM producto_etiqueta;\n",
            "rechazado: FOREIGN KEY\nrechazado: FOREIGN KEY\n3\n1 | 1\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-separar-tabla",
        title: "Sacar lo repetido",
        difficulty: Difficulty::Medium,
        topic: "normalización",
        level: 2,
        concepts: &["tercera forma normal", "INSERT SELECT"],
        description_md: r#"La tabla `cursos (id, titulo, profesor, telefono)` repite el teléfono de cada profesor. Crea `profesores (nombre, telefono)`, con `nombre` como clave primaria, y llénala desde `cursos` sin repetidos.

Tablas:

- `cursos`: `id`, `titulo`, `profesor`, `telefono`"#,
        examples: &[example(
            "CREATE TABLE cursos (id INTEGER PRIMARY KEY, titulo TEXT, profesor TEXT, telefono TEXT);\nINSERT INTO cursos VALUES (1, 'SQL', 'Rosa', '555-1'), (2, 'Redes', 'Iván', '555-2'), (3, 'Python', 'Rosa', '555-1');\n-- después\nSELECT nombre, telefono FROM profesores ORDER BY nombre;",
            "Iván | 555-2\nRosa | 555-1",
        )],
        constraints: &[],
        hints: &[
            "`SELECT DISTINCT profesor, telefono FROM cursos` da cada pareja una vez.",
            "`INSERT INTO … SELECT …` los copia.",
        ],
        starter_code: r#"CREATE TABLE profesores (nombre TEXT, telefono TEXT);
INSERT INTO profesores SELECT profesor, telefono FROM cursos;
"#,
        reference_solution: r#"CREATE TABLE profesores (nombre TEXT PRIMARY KEY, telefono TEXT NOT NULL);
INSERT INTO profesores (nombre, telefono)
SELECT DISTINCT profesor, telefono FROM cursos;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE cursos (id INTEGER PRIMARY KEY, titulo TEXT, profesor TEXT, telefono TEXT);\nINSERT INTO cursos VALUES (1, 'SQL', 'Rosa', '555-1'), (2, 'Redes', 'Iván', '555-2'), (3, 'Python', 'Rosa', '555-1');\n-- después\nSELECT nombre, telefono FROM profesores ORDER BY nombre;\n",
                "Iván | 555-2\nRosa | 555-1\n",
                true,
            ),
            case(
                "más cursos",
                "CREATE TABLE cursos (id INTEGER PRIMARY KEY, titulo TEXT, profesor TEXT, telefono TEXT);\nINSERT INTO cursos VALUES (1, 'SQL', 'Rosa', '555-1'), (2, 'Redes', 'Iván', '555-2'), (3, 'Python', 'Rosa', '555-1');\nINSERT INTO cursos VALUES (4, 'Git', 'Nora', '555-3'), (5, 'Linux', 'Iván', '555-2');\n-- después\nSELECT nombre, telefono FROM profesores ORDER BY nombre;\n",
                "Iván | 555-2\nNora | 555-3\nRosa | 555-1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-lista-en-celda",
        title: "Una lista en una celda",
        difficulty: Difficulty::Easy,
        topic: "normalización",
        level: 1,
        concepts: &["primera forma normal"],
        description_md: r#"`alumnos (id, nombre, idiomas)` guarda los idiomas como `'inglés, francés'`. Crea `alumno_idioma (alumno_id, idioma)`, con las dos columnas como clave primaria, y pon una fila por idioma: Ana (1) habla `inglés` y `francés`, y Leo (2), `inglés`.

Tablas:

- `alumnos`: `id`, `nombre`, `idiomas`"#,
        examples: &[example(
            "CREATE TABLE alumnos (id INTEGER PRIMARY KEY, nombre TEXT, idiomas TEXT);\nINSERT INTO alumnos VALUES (1, 'Ana', 'inglés, francés'), (2, 'Leo', 'inglés');\n-- después\nSELECT a.nombre FROM alumnos AS a JOIN alumno_idioma AS i ON i.alumno_id = a.id WHERE i.idioma = 'inglés' ORDER BY a.nombre;\nINSERT OR IGNORE INTO alumno_idioma VALUES (1, 'inglés');\nSELECT count(*) FROM alumno_idioma;",
            "Ana\nLeo\n3",
        )],
        constraints: &[],
        hints: &[
            "Cada idioma es una fila, no un trozo de texto.",
            "`PRIMARY KEY (alumno_id, idioma)`.",
        ],
        starter_code: r#"CREATE TABLE alumno_idioma (alumno_id INTEGER, idioma TEXT);
-- TODO: añade la clave y las filas
"#,
        reference_solution: r#"CREATE TABLE alumno_idioma (
    alumno_id INTEGER NOT NULL REFERENCES alumnos (id),
    idioma TEXT NOT NULL,
    PRIMARY KEY (alumno_id, idioma)
);
INSERT INTO alumno_idioma VALUES (1, 'inglés'), (1, 'francés'), (2, 'inglés');
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE alumnos (id INTEGER PRIMARY KEY, nombre TEXT, idiomas TEXT);\nINSERT INTO alumnos VALUES (1, 'Ana', 'inglés, francés'), (2, 'Leo', 'inglés');\n-- después\nSELECT a.nombre FROM alumnos AS a JOIN alumno_idioma AS i ON i.alumno_id = a.id WHERE i.idioma = 'inglés' ORDER BY a.nombre;\nINSERT OR IGNORE INTO alumno_idioma VALUES (1, 'inglés');\nSELECT count(*) FROM alumno_idioma;\n",
            "Ana\nLeo\n3\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-nueva-columna",
        title: "Una columna nueva",
        difficulty: Difficulty::Easy,
        topic: "cambiar tablas",
        level: 1,
        concepts: &["ALTER TABLE", "DEFAULT"],
        description_md: r#"Añade a `clientes` la columna `puntos`, entera, obligatoria y con valor 0, y dale 10 puntos a los clientes de `Lima`.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example(
            "-- después\nSELECT nombre, puntos FROM clientes ORDER BY id;\nINSERT INTO clientes (id, nombre, ciudad, alta, puntos) VALUES (20, 'Zoe', 'Lima', '2026-05-01', NULL);",
            "Ana | 10\nBruno | 0\nCarla | 10\nDiego | 0\nElena | 0\nFabio | 10\nGabi | 0\nHugo | 0\nrechazado: NOT NULL",
        )],
        constraints: &[],
        hints: &[
            "Una columna `NOT NULL` nueva necesita `DEFAULT`.",
            "Después, un `UPDATE` con `WHERE`.",
        ],
        starter_code: "-- TODO: añade la columna y reparte los puntos\n",
        reference_solution: r#"ALTER TABLE clientes ADD COLUMN puntos INTEGER NOT NULL DEFAULT 0;
UPDATE clientes SET puntos = 10 WHERE ciudad = 'Lima';
"#,
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT nombre, puntos FROM clientes ORDER BY id;\nINSERT INTO clientes (id, nombre, ciudad, alta, puntos) VALUES (20, 'Zoe', 'Lima', '2026-05-01', NULL);\n",
                "Ana | 10\nBruno | 0\nCarla | 10\nDiego | 0\nElena | 0\nFabio | 10\nGabi | 0\nHugo | 0\nrechazado: NOT NULL\n",
                true,
            ),
            case(
                "otra ciudad",
                "UPDATE clientes SET ciudad = 'Lima' WHERE id = 8;\n-- después\nSELECT nombre, puntos FROM clientes ORDER BY id;\nINSERT INTO clientes (id, nombre, ciudad, alta, puntos) VALUES (20, 'Zoe', 'Lima', '2026-05-01', NULL);\n",
                "Ana | 10\nBruno | 0\nCarla | 10\nDiego | 0\nElena | 0\nFabio | 10\nGabi | 0\nHugo | 10\nrechazado: NOT NULL\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-rehacer-tabla",
        title: "Rehacer una tabla con datos",
        difficulty: Difficulty::Hard,
        topic: "cambiar tablas",
        level: 3,
        concepts: &["migración", "transacción"],
        description_md: r#"`notas (id, texto)` admite textos vacíos. En una transacción, cámbiala para que `texto` sea obligatorio y no vacío, conservando las notas válidas y descartando las demás. Al terminar debe seguir llamándose `notas`.

Tablas:

- `notas`: `id`, `texto`"#,
        examples: &[example(
            "CREATE TABLE notas (id INTEGER PRIMARY KEY, texto TEXT);\nINSERT INTO notas VALUES (1, 'comprar pan'), (2, ''), (3, NULL), (4, 'llamar');\n-- después\nSELECT * FROM notas ORDER BY id;\nINSERT INTO notas (texto) VALUES ('');\nINSERT INTO notas (texto) VALUES (NULL);\nSELECT count(*) FROM notas;",
            "1 | comprar pan\n4 | llamar\nrechazado: CHECK\nrechazado: NOT NULL\n2",
        )],
        constraints: &[],
        hints: &[
            "SQLite no añade un `CHECK` a una columna que ya existe: crea otra tabla, copia, borra la antigua y cámbiale el nombre.",
            "Copia solo las que cumplen `texto <> ''`; los nulos tampoco lo cumplen.",
            "`ALTER TABLE notas_nueva RENAME TO notas`.",
        ],
        starter_code: "DELETE FROM notas WHERE texto = '';\n",
        reference_solution: r#"BEGIN;
CREATE TABLE notas_nueva (
    id INTEGER PRIMARY KEY,
    texto TEXT NOT NULL CHECK (texto <> '')
);
INSERT INTO notas_nueva SELECT id, texto FROM notas WHERE texto <> '';
DROP TABLE notas;
ALTER TABLE notas_nueva RENAME TO notas;
COMMIT;
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE notas (id INTEGER PRIMARY KEY, texto TEXT);\nINSERT INTO notas VALUES (1, 'comprar pan'), (2, ''), (3, NULL), (4, 'llamar');\n-- después\nSELECT * FROM notas ORDER BY id;\nINSERT INTO notas (texto) VALUES ('');\nINSERT INTO notas (texto) VALUES (NULL);\nSELECT count(*) FROM notas;\n",
            "1 | comprar pan\n4 | llamar\nrechazado: CHECK\nrechazado: NOT NULL\n2\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-crear-vista",
        title: "Una vista reutilizable",
        difficulty: Difficulty::Easy,
        topic: "vistas",
        level: 1,
        concepts: &["CREATE VIEW"],
        description_md: r#"Crea la vista `disponibles` con el `id`, el `nombre` y el `precio` de los productos con stock.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT * FROM disponibles ORDER BY id;\nUPDATE productos SET stock = 0 WHERE id <> 1;\nSELECT * FROM disponibles;",
            "1 | Portátil | 900\n2 | Ratón | 20\n3 | Teclado | 45\n5 | Cuaderno | 4\n6 | Bolígrafo | 2\n7 | Silla | 120\n8 | Lámpara | 35\n10 | Tarjeta regalo | 50\n1 | Portátil | 900",
        )],
        constraints: &[],
        hints: &["`CREATE VIEW nombre AS SELECT …`."],
        starter_code: "-- TODO: crea la vista\n",
        reference_solution: "CREATE VIEW disponibles AS\nSELECT id, nombre, precio FROM productos WHERE stock > 0;\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT * FROM disponibles ORDER BY id;\nUPDATE productos SET stock = 0 WHERE id <> 1;\nSELECT * FROM disponibles;\n",
            "1 | Portátil | 900\n2 | Ratón | 20\n3 | Teclado | 45\n5 | Cuaderno | 4\n6 | Bolígrafo | 2\n7 | Silla | 120\n8 | Lámpara | 35\n10 | Tarjeta regalo | 50\n1 | Portátil | 900\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-auditoria",
        title: "Anotar los cambios de sueldo",
        difficulty: Difficulty::Medium,
        topic: "vistas",
        level: 2,
        concepts: &["CREATE TRIGGER", "OLD", "NEW"],
        description_md: r#"La tabla `historial (empleado_id, antes, despues)` ya existe. Crea un disparador que añada una fila cuando el sueldo de un empleado cambie de verdad.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`
- `historial`: `empleado_id`, `antes`, `despues`"#,
        examples: &[example(
            "CREATE TABLE historial (empleado_id INTEGER, antes INTEGER, despues INTEGER);\n-- después\nUPDATE empleados SET sueldo = sueldo + 100 WHERE id IN (4, 5);\nUPDATE empleados SET sueldo = 5000 WHERE id = 1;\nUPDATE empleados SET puesto = 'compras' WHERE id = 8;\nSELECT * FROM historial ORDER BY empleado_id;",
            "4 | 2100 | 2200\n5 | 2100 | 2200",
        )],
        constraints: &[],
        hints: &[
            "`AFTER UPDATE OF sueldo ON empleados`.",
            "`WHEN OLD.sueldo <> NEW.sueldo` evita anotar cambios que no lo son.",
        ],
        starter_code: "-- TODO: crea el disparador\n",
        reference_solution: r#"CREATE TRIGGER anotar_sueldo
AFTER UPDATE OF sueldo ON empleados
WHEN OLD.sueldo <> NEW.sueldo
BEGIN
    INSERT INTO historial VALUES (OLD.id, OLD.sueldo, NEW.sueldo);
END;
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE historial (empleado_id INTEGER, antes INTEGER, despues INTEGER);\n-- después\nUPDATE empleados SET sueldo = sueldo + 100 WHERE id IN (4, 5);\nUPDATE empleados SET sueldo = 5000 WHERE id = 1;\nUPDATE empleados SET puesto = 'compras' WHERE id = 8;\nSELECT * FROM historial ORDER BY empleado_id;\n",
            "4 | 2100 | 2200\n5 | 2100 | 2200\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-transferir",
        title: "Todo o nada",
        difficulty: Difficulty::Easy,
        topic: "transacciones",
        level: 1,
        concepts: &["BEGIN", "COMMIT"],
        description_md: r#"En una transacción, pasa 5 unidades de stock del producto 5 al 6 y confírmala. Si no la confirmas, los cambios se pierden.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT id, stock FROM productos WHERE id IN (5, 6) ORDER BY id;",
            "5 | 195\n6 | 505",
        )],
        constraints: &[],
        hints: &["`BEGIN;`, los dos `UPDATE` y `COMMIT;`."],
        starter_code: r#"BEGIN;
UPDATE productos SET stock = stock - 5 WHERE id = 5;
-- TODO: suma las unidades al producto 6 y confirma
"#,
        reference_solution: r#"BEGIN;
UPDATE productos SET stock = stock - 5 WHERE id = 5;
UPDATE productos SET stock = stock + 5 WHERE id = 6;
COMMIT;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT id, stock FROM productos WHERE id IN (5, 6) ORDER BY id;\n",
                "5 | 195\n6 | 505\n",
                true,
            ),
            case(
                "otro stock",
                "UPDATE productos SET stock = 5 WHERE id = 5;\n-- después\nSELECT id, stock FROM productos WHERE id IN (5, 6) ORDER BY id;\n",
                "5 | 0\n6 | 505\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-savepoint",
        title: "Deshacer solo una parte",
        difficulty: Difficulty::Medium,
        topic: "transacciones",
        level: 2,
        concepts: &["SAVEPOINT", "ROLLBACK TO"],
        description_md: r#"Completa la transacción para que se conserve el cambio de precio y se deshaga **solo** el borrado de las líneas.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "-- después\nSELECT precio FROM productos WHERE id = 2;\nSELECT count(*) FROM lineas;",
            "25\n19",
        )],
        constraints: &[],
        hints: &[
            "`SAVEPOINT nombre` marca un punto; va antes del borrado.",
            "`ROLLBACK TO nombre` vuelve a él y la transacción sigue abierta.",
        ],
        starter_code: "BEGIN;\nUPDATE productos SET precio = 25 WHERE id = 2;\nDELETE FROM lineas;\nROLLBACK;\n",
        reference_solution: r#"BEGIN;
UPDATE productos SET precio = 25 WHERE id = 2;
SAVEPOINT antes_de_borrar;
DELETE FROM lineas;
ROLLBACK TO antes_de_borrar;
COMMIT;
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT precio FROM productos WHERE id = 2;\nSELECT count(*) FROM lineas;\n",
            "25\n19\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-descuento-seguro",
        title: "Vender sin pasarse",
        difficulty: Difficulty::Easy,
        topic: "concurrencia",
        level: 1,
        concepts: &["UPDATE condicional", "RETURNING"],
        description_md: r#"Vende 3 unidades del producto 1 en una sola sentencia, solo si hay suficientes, y devuelve el stock que queda. Si no hay, no debe cambiar ni devolver nada.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`"#,
        examples: &[example(
            "-- después\nSELECT stock FROM productos WHERE id = 1;",
            "2\n2",
        )],
        constraints: &[],
        hints: &[
            "La condición va en el `WHERE`: `stock >= 3`.",
            "Calcula con el valor actual: `stock = stock - 3`.",
        ],
        starter_code: "UPDATE productos SET stock = 3 WHERE id = 1 RETURNING stock;\n",
        reference_solution: "UPDATE productos SET stock = stock - 3 WHERE id = 1 AND stock >= 3 RETURNING stock;\n",
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT stock FROM productos WHERE id = 1;\n",
                "2\n2\n",
                true,
            ),
            case(
                "no hay bastante",
                "UPDATE productos SET stock = 2 WHERE id = 1;\n-- después\nSELECT stock FROM productos WHERE id = 1;\n",
                "2\n",
                false,
            ),
            case(
                "justo",
                "UPDATE productos SET stock = 3 WHERE id = 1;\n-- después\nSELECT stock FROM productos WHERE id = 1;\n",
                "0\n0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-version",
        title: "Bloqueo optimista",
        difficulty: Difficulty::Medium,
        topic: "concurrencia",
        level: 2,
        concepts: &["versión"],
        description_md: r#"`articulos (id, texto, version)` controla los cambios con una versión. Leíste el artículo 1 cuando su versión era la 4. Cambia su texto a `nuevo` y sube la versión solo si nadie lo ha tocado, y devuelve la versión nueva.

Tablas:

- `articulos`: `id`, `texto`, `version`"#,
        examples: &[example(
            "CREATE TABLE articulos (id INTEGER PRIMARY KEY, texto TEXT, version INTEGER);\nINSERT INTO articulos VALUES (1, 'original', 4);\n-- después\nSELECT * FROM articulos;",
            "5\n1 | nuevo | 5",
        )],
        constraints: &[],
        hints: &[
            "Añade `AND version = 4` a la condición.",
            "Si otro lo cambió, no se actualiza ninguna fila.",
        ],
        starter_code: "UPDATE articulos SET texto = 'nuevo' WHERE id = 1 RETURNING version;\n",
        reference_solution: r#"UPDATE articulos
SET texto = 'nuevo', version = version + 1
WHERE id = 1 AND version = 4
RETURNING version;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE articulos (id INTEGER PRIMARY KEY, texto TEXT, version INTEGER);\nINSERT INTO articulos VALUES (1, 'original', 4);\n-- después\nSELECT * FROM articulos;\n",
                "5\n1 | nuevo | 5\n",
                true,
            ),
            case(
                "otro se adelantó",
                "CREATE TABLE articulos (id INTEGER PRIMARY KEY, texto TEXT, version INTEGER);\nINSERT INTO articulos VALUES (1, 'original', 4);\nUPDATE articulos SET texto = 'de otra persona', version = 5;\n-- después\nSELECT * FROM articulos;\n",
                "1 | de otra persona | 5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-crear-indice",
        title: "Un índice para buscar",
        difficulty: Difficulty::Easy,
        topic: "índices",
        level: 1,
        concepts: &["CREATE INDEX", "EXPLAIN"],
        description_md: r#"Crea el índice `pedidos_cliente` para que buscar los pedidos de un cliente no recorra toda la tabla.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "-- después\nEXPLAIN QUERY PLAN SELECT * FROM pedidos WHERE cliente_id = 1;",
            "SEARCH pedidos USING INDEX pedidos_cliente (cliente_id=?)",
        )],
        constraints: &[],
        hints: &["`CREATE INDEX nombre ON tabla (columna)`."],
        starter_code: "-- TODO: crea el índice\n",
        reference_solution: "CREATE INDEX pedidos_cliente ON pedidos (cliente_id);\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nEXPLAIN QUERY PLAN SELECT * FROM pedidos WHERE cliente_id = 1;\n",
            "SEARCH pedidos USING INDEX pedidos_cliente (cliente_id=?)\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-indice-compuesto",
        title: "El orden de las columnas",
        difficulty: Difficulty::Medium,
        topic: "índices",
        level: 2,
        concepts: &["índice compuesto"],
        description_md: r#"Crea **un** índice, `pedidos_busqueda`, que sirva para buscar por `estado` y un rango de `fecha`, y también solo por `estado`.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "-- después\nEXPLAIN QUERY PLAN SELECT cliente_id FROM pedidos WHERE estado = 'enviado' AND fecha > '2026-03-01';\nEXPLAIN QUERY PLAN SELECT cliente_id FROM pedidos WHERE estado = 'enviado';",
            "SEARCH pedidos USING INDEX pedidos_busqueda (estado=? AND fecha>?)\nSEARCH pedidos USING INDEX pedidos_busqueda (estado=?)",
        )],
        constraints: &[],
        hints: &["Primero la columna que se compara con `=` y después la del rango."],
        starter_code: "CREATE INDEX pedidos_busqueda ON pedidos (fecha, estado);\n",
        reference_solution: "CREATE INDEX pedidos_busqueda ON pedidos (estado, fecha);\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nEXPLAIN QUERY PLAN SELECT cliente_id FROM pedidos WHERE estado = 'enviado' AND fecha > '2026-03-01';\nEXPLAIN QUERY PLAN SELECT cliente_id FROM pedidos WHERE estado = 'enviado';\n",
            "SEARCH pedidos USING INDEX pedidos_busqueda (estado=? AND fecha>?)\nSEARCH pedidos USING INDEX pedidos_busqueda (estado=?)\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-indice-unico-parcial",
        title: "Un solo activo",
        difficulty: Difficulty::Hard,
        topic: "índices",
        level: 3,
        concepts: &["índice único", "índice parcial"],
        description_md: r#"`suscripciones (id, cliente_id, fin)` guarda `fin` nulo mientras está activa. Crea un índice que impida que un cliente tenga dos activas, pero permita todas las terminadas que haga falta.

Tablas:

- `suscripciones`: `id`, `cliente_id`, `fin`"#,
        examples: &[example(
            "CREATE TABLE suscripciones (id INTEGER PRIMARY KEY, cliente_id INTEGER NOT NULL, fin TEXT);\n-- después\nINSERT INTO suscripciones VALUES (1, 1, '2025-12-31'), (2, 1, '2025-12-31'), (3, 1, NULL), (4, 2, NULL);\nINSERT INTO suscripciones VALUES (5, 1, NULL);\nSELECT count(*) FROM suscripciones;",
            "rechazado: UNIQUE\n4",
        )],
        constraints: &[],
        hints: &[
            "Un índice único puede llevar `WHERE`.",
            "`… ON suscripciones (cliente_id) WHERE fin IS NULL`.",
        ],
        starter_code: "CREATE UNIQUE INDEX una_activa ON suscripciones (cliente_id, fin);\n",
        reference_solution: "CREATE UNIQUE INDEX una_activa ON suscripciones (cliente_id) WHERE fin IS NULL;\n",
        test_cases: &[case(
            "ejemplo",
            "CREATE TABLE suscripciones (id INTEGER PRIMARY KEY, cliente_id INTEGER NOT NULL, fin TEXT);\n-- después\nINSERT INTO suscripciones VALUES (1, 1, '2025-12-31'), (2, 1, '2025-12-31'), (3, 1, NULL), (4, 2, NULL);\nINSERT INTO suscripciones VALUES (5, 1, NULL);\nSELECT count(*) FROM suscripciones;\n",
            "rechazado: UNIQUE\n4\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-usar-indice",
        title: "Una condición que aprovecha el índice",
        difficulty: Difficulty::Easy,
        topic: "planes",
        level: 1,
        concepts: &["SEARCH", "rango"],
        description_md: r#"Ya hay un índice en `pedidos (fecha)`, pero esta consulta lo recorre entero por usar una función. Reescríbela con un rango para que lo use. Debe mostrar los `id` de febrero de 2026, por fecha e `id`, y después su plan.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`"#,
        examples: &[example(
            "CREATE INDEX pedidos_fecha ON pedidos (fecha);",
            "4\n5\n6\nSEARCH pedidos USING COVERING INDEX pedidos_fecha (fecha>? AND fecha<?)",
        )],
        constraints: &[],
        hints: &[
            "`fecha >= '2026-02-01' AND fecha < '2026-03-01'`.",
            "Cambia la condición en las dos sentencias.",
        ],
        starter_code: r#"SELECT id FROM pedidos WHERE strftime('%Y-%m', fecha) = '2026-02' ORDER BY fecha, id;
EXPLAIN QUERY PLAN
SELECT id FROM pedidos WHERE strftime('%Y-%m', fecha) = '2026-02' ORDER BY fecha, id;
"#,
        reference_solution: r#"SELECT id FROM pedidos WHERE fecha >= '2026-02-01' AND fecha < '2026-03-01' ORDER BY fecha, id;
EXPLAIN QUERY PLAN
SELECT id FROM pedidos WHERE fecha >= '2026-02-01' AND fecha < '2026-03-01' ORDER BY fecha, id;
"#,
        test_cases: &[case(
            "ejemplo",
            "CREATE INDEX pedidos_fecha ON pedidos (fecha);\n",
            "4\n5\n6\nSEARCH pedidos USING COVERING INDEX pedidos_fecha (fecha>? AND fecha<?)\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-indice-cobertura",
        title: "Un índice que lo cubre todo",
        difficulty: Difficulty::Medium,
        topic: "planes",
        level: 2,
        concepts: &["índice de cobertura"],
        description_md: r#"Crea el índice `lineas_ventas` para que sumar las cantidades de un producto se resuelva sin leer la tabla `lineas`.

Tablas:

- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "-- después\nEXPLAIN QUERY PLAN SELECT sum(cantidad) FROM lineas WHERE producto_id = 2;",
            "SEARCH lineas USING COVERING INDEX lineas_ventas (producto_id=?)",
        )],
        constraints: &[],
        hints: &[
            "El plan debe decir `USING COVERING INDEX`.",
            "El índice necesita la columna del filtro y la que se suma.",
        ],
        starter_code: "CREATE INDEX lineas_ventas ON lineas (producto_id);\n",
        reference_solution: "CREATE INDEX lineas_ventas ON lineas (producto_id, cantidad);\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nEXPLAIN QUERY PLAN SELECT sum(cantidad) FROM lineas WHERE producto_id = 2;\n",
            "SEARCH lineas USING COVERING INDEX lineas_ventas (producto_id=?)\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-leer-json",
        title: "Leer un campo de JSON",
        difficulty: Difficulty::Easy,
        topic: "JSON",
        level: 1,
        concepts: &["->>"],
        description_md: r#"`fichas (producto_id, datos)` guarda un JSON con `marca` y, a veces, `peso`. Muestra el `producto_id`, la marca y el peso, por orden de `producto_id`.

Tablas:

- `fichas`: `producto_id`, `datos`"#,
        examples: &[example(
            "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"peso\": 1.4, \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');",
            "1 | Nova | 1.4\n4 | Vista | NULL",
        )],
        constraints: &[],
        hints: &["`datos ->> 'marca'` devuelve el valor sin comillas."],
        starter_code: "SELECT producto_id, datos FROM fichas ORDER BY producto_id;\n",
        reference_solution: r#"SELECT producto_id, datos ->> 'marca', datos ->> 'peso' FROM fichas ORDER BY producto_id;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"peso\": 1.4, \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');\n",
                "1 | Nova | 1.4\n4 | Vista | NULL\n",
                true,
            ),
            case(
                "otra ficha",
                "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"peso\": 1.4, \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');\nINSERT INTO fichas VALUES (2, '{\"peso\": 0.1}');\n",
                "1 | Nova | 1.4\n2 | NULL | 0.1\n4 | Vista | NULL\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-json-a-filas",
        title: "De lista a filas",
        difficulty: Difficulty::Medium,
        topic: "JSON",
        level: 2,
        concepts: &["json_each"],
        description_md: r#"En `fichas`, `puertos` es una lista. Cuenta cuántos productos tienen cada puerto, de más a menos y después por nombre.

Tablas:

- `productos`: `id`, `nombre`, `categoria_id`, `precio`, `stock`
- `fichas`: `producto_id`, `datos`"#,
        examples: &[example(
            "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');",
            "hdmi | 2\nusb | 1",
        )],
        constraints: &[],
        hints: &[
            "`json_each(datos, '$.puertos')` se usa en el `FROM`, como una tabla.",
            "El valor de cada elemento está en la columna `value`.",
        ],
        starter_code: "SELECT datos ->> 'puertos' FROM fichas;\n",
        reference_solution: r#"SELECT puerto.value, count(*) AS productos
FROM fichas
JOIN json_each(fichas.datos, '$.puertos') AS puerto
GROUP BY puerto.value
ORDER BY productos DESC, puerto.value;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');\n",
                "hdmi | 2\nusb | 1\n",
                true,
            ),
            case(
                "otra ficha",
                "CREATE TABLE fichas (producto_id INTEGER PRIMARY KEY, datos TEXT NOT NULL);\nINSERT INTO fichas VALUES (1, '{\"marca\": \"Nova\", \"puertos\": [\"usb\", \"hdmi\"]}'), (4, '{\"marca\": \"Vista\", \"puertos\": [\"hdmi\"]}');\nINSERT INTO fichas VALUES (3, '{\"puertos\": [\"usb\", \"audio\", \"usb-c\"]}'), (5, '{\"puertos\": [\"usb\"]}');\n",
                "usb | 3\nhdmi | 2\naudio | 1\nusb-c | 1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-vista-sin-sueldos",
        title: "Enseñar solo lo necesario",
        difficulty: Difficulty::Easy,
        topic: "seguridad",
        level: 1,
        concepts: &["vista", "mínimo privilegio"],
        description_md: r#"Crea la vista `directorio`, con el `nombre` y el `puesto` de los empleados y sin su sueldo, para dar acceso a ella y no a la tabla.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "-- después\nSELECT * FROM directorio ORDER BY nombre;",
            "Iván | ventas\nLucía | sistemas\nNora | ventas\nPaula | sistemas\nRosa | dirección\nSaúl | sistemas\nTomás | ventas\nÓscar | sistemas",
        )],
        constraints: &[],
        hints: &["Una vista muestra solo las columnas de su `SELECT`: no uses `*`."],
        starter_code: "CREATE VIEW directorio AS SELECT * FROM empleados;\n",
        reference_solution: "CREATE VIEW directorio AS SELECT nombre, puesto FROM empleados;\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nSELECT * FROM directorio ORDER BY nombre;\n",
            "Iván | ventas\nLucía | sistemas\nNora | ventas\nPaula | sistemas\nRosa | dirección\nSaúl | sistemas\nTomás | ventas\nÓscar | sistemas\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-anonimizar",
        title: "Datos para pruebas",
        difficulty: Difficulty::Medium,
        topic: "seguridad",
        level: 2,
        concepts: &["UPDATE", "datos personales"],
        description_md: r#"Antes de copiar la base a un entorno de pruebas, cambia el nombre de cada cliente por `Cliente ID` y su correo por `clienteID@ejemplo.com`, donde `ID` es su número. Quien no tiene correo debe seguir sin él.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`"#,
        examples: &[example(
            "-- después\nSELECT id, nombre, correo FROM clientes ORDER BY id;",
            "1 | Cliente 1 | cliente1@ejemplo.com\n2 | Cliente 2 | cliente2@ejemplo.com\n3 | Cliente 3 | NULL\n4 | Cliente 4 | cliente4@ejemplo.com\n5 | Cliente 5 | cliente5@ejemplo.com\n6 | Cliente 6 | NULL\n7 | Cliente 7 | cliente7@ejemplo.com\n8 | Cliente 8 | cliente8@ejemplo.com",
        )],
        constraints: &[],
        hints: &[
            "`'Cliente ' || id` une texto y número.",
            "Con `CASE` o con dos `UPDATE` se respetan los nulos.",
        ],
        starter_code: "UPDATE clientes SET nombre = 'Cliente', correo = NULL;\n",
        reference_solution: r#"UPDATE clientes SET nombre = 'Cliente ' || id;
UPDATE clientes SET correo = 'cliente' || id || '@ejemplo.com' WHERE correo IS NOT NULL;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "-- después\nSELECT id, nombre, correo FROM clientes ORDER BY id;\n",
                "1 | Cliente 1 | cliente1@ejemplo.com\n2 | Cliente 2 | cliente2@ejemplo.com\n3 | Cliente 3 | NULL\n4 | Cliente 4 | cliente4@ejemplo.com\n5 | Cliente 5 | cliente5@ejemplo.com\n6 | Cliente 6 | NULL\n7 | Cliente 7 | cliente7@ejemplo.com\n8 | Cliente 8 | cliente8@ejemplo.com\n",
                true,
            ),
            case(
                "otro sin correo",
                "UPDATE clientes SET correo = NULL WHERE id = 1;\n-- después\nSELECT id, nombre, correo FROM clientes ORDER BY id;\n",
                "1 | Cliente 1 | NULL\n2 | Cliente 2 | cliente2@ejemplo.com\n3 | Cliente 3 | NULL\n4 | Cliente 4 | cliente4@ejemplo.com\n5 | Cliente 5 | cliente5@ejemplo.com\n6 | Cliente 6 | NULL\n7 | Cliente 7 | cliente7@ejemplo.com\n8 | Cliente 8 | cliente8@ejemplo.com\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-portable",
        title: "Una consulta para cualquier motor",
        difficulty: Difficulty::Easy,
        topic: "motores",
        level: 1,
        concepts: &["GROUP BY estricto", "portabilidad"],
        description_md: r#"SQLite acepta esta consulta, pero PostgreSQL la rechaza porque `nombre` no está agrupado, y con más datos daría un nombre cualquiera. Escribe una portable: el puesto y el **primer nombre en orden alfabético** de cada uno, por puesto.

Tablas:

- `empleados`: `id`, `nombre`, `puesto`, `sueldo`, `jefe_id`"#,
        examples: &[example(
            "",
            "dirección | Rosa\nsistemas | Lucía\nventas | Iván",
        )],
        constraints: &[],
        hints: &["`min` también funciona con textos."],
        starter_code: "SELECT puesto, nombre FROM empleados GROUP BY puesto ORDER BY puesto;\n",
        reference_solution: "SELECT puesto, min(nombre) FROM empleados GROUP BY puesto ORDER BY puesto;\n",
        test_cases: &[
            case(
                "ejemplo",
                "",
                "dirección | Rosa\nsistemas | Lucía\nventas | Iván\n",
                true,
            ),
            case(
                "otra persona",
                "INSERT INTO empleados VALUES (20, 'Alba', 'sistemas', 1800, 3);\n",
                "dirección | Rosa\nsistemas | Alba\nventas | Iván\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-tabla-estricta",
        title: "Tipos de verdad",
        difficulty: Difficulty::Medium,
        topic: "motores",
        level: 2,
        concepts: &["STRICT"],
        description_md: "Crea `medidas (id, valor)` de forma que rechace un texto en `valor`, como haría PostgreSQL. `id` es la clave primaria entera y `valor`, un `REAL` obligatorio.",
        examples: &[example(
            "-- después\nINSERT INTO medidas VALUES (1, 2.5);\nINSERT INTO medidas VALUES (2, 'mucho');\nSELECT * FROM medidas;",
            "rechazado: tipo\n1 | 2.5",
        )],
        constraints: &[],
        hints: &["En SQLite, la palabra `STRICT` va después del paréntesis final."],
        starter_code: "CREATE TABLE medidas (id INTEGER PRIMARY KEY, valor REAL NOT NULL);\n",
        reference_solution: "CREATE TABLE medidas (id INTEGER PRIMARY KEY, valor REAL NOT NULL) STRICT;\n",
        test_cases: &[case(
            "ejemplo",
            "-- después\nINSERT INTO medidas VALUES (1, 2.5);\nINSERT INTO medidas VALUES (2, 'mucho');\nSELECT * FROM medidas;\n",
            "rechazado: tipo\n1 | 2.5\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-ventas-mensuales",
        title: "Ventas de cada mes",
        difficulty: Difficulty::Easy,
        topic: "informe",
        level: 1,
        concepts: &["JOIN", "GROUP BY", "strftime"],
        description_md: r#"Muestra cada mes (`2026-01`) con el importe vendido, sin los pedidos cancelados, por orden de mes.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "2026-01 | 995\n2026-02 | 295\n2026-03 | 1225\n2026-04 | 222",
        )],
        constraints: &[],
        hints: &["Une `pedidos` con `lineas` y agrupa por el mes."],
        starter_code: "SELECT strftime('%Y-%m', fecha) AS mes, count(*) FROM pedidos GROUP BY mes;\n",
        reference_solution: r#"SELECT strftime('%Y-%m', p.fecha) AS mes, sum(l.cantidad * l.precio) AS total
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
WHERE p.estado <> 'cancelado'
GROUP BY mes
ORDER BY mes;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2026-01 | 995\n2026-02 | 295\n2026-03 | 1225\n2026-04 | 222\n",
                true,
            ),
            case(
                "otro cancelado",
                "UPDATE pedidos SET estado = 'cancelado' WHERE id = 1;\n",
                "2026-01 | 125\n2026-02 | 295\n2026-03 | 1225\n2026-04 | 222\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-crecimiento",
        title: "Crecimiento mensual",
        difficulty: Difficulty::Medium,
        topic: "informe",
        level: 2,
        concepts: &["CTE", "lag"],
        description_md: r#"Muestra cada mes, sus ventas (sin cancelados) y la diferencia con el mes anterior, `0` en el primero, por orden de mes.

Tablas:

- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "2026-01 | 995 | 0\n2026-02 | 295 | -700\n2026-03 | 1225 | 930\n2026-04 | 222 | -1003",
        )],
        constraints: &[],
        hints: &[
            "Calcula las ventas por mes en una CTE.",
            "`lag(total, 1, total)` devuelve el propio total si no hay mes anterior.",
        ],
        starter_code: r#"WITH mensual AS (
    SELECT strftime('%Y-%m', p.fecha) AS mes, sum(l.cantidad * l.precio) AS total
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    GROUP BY mes
)
SELECT mes, total FROM mensual;
"#,
        reference_solution: r#"WITH mensual AS (
    SELECT strftime('%Y-%m', p.fecha) AS mes, sum(l.cantidad * l.precio) AS total
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    WHERE p.estado <> 'cancelado'
    GROUP BY mes
)
SELECT mes, total, total - lag(total, 1, total) OVER (ORDER BY mes)
FROM mensual
ORDER BY mes;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "2026-01 | 995 | 0\n2026-02 | 295 | -700\n2026-03 | 1225 | 930\n2026-04 | 222 | -1003\n",
                true,
            ),
            case(
                "otro cancelado",
                "UPDATE pedidos SET estado = 'cancelado' WHERE id = 1;\n",
                "2026-01 | 125 | 0\n2026-02 | 295 | 170\n2026-03 | 1225 | 930\n2026-04 | 222 | -1003\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-clientes-clave",
        title: "Los clientes que sostienen las ventas",
        difficulty: Difficulty::Hard,
        topic: "informe",
        level: 3,
        concepts: &["acumulado", "porcentaje"],
        description_md: r#"Muestra el nombre, el gasto (sin cancelados) y el porcentaje **acumulado** sobre el total, con un decimal, del que más gasta al que menos. A igual gasto, por nombre.

Tablas:

- `clientes`: `id`, `nombre`, `ciudad`, `correo`, `alta`
- `pedidos`: `id`, `cliente_id`, `fecha`, `estado`
- `lineas`: `pedido_id`, `producto_id`, `cantidad`, `precio`"#,
        examples: &[example(
            "",
            "Diego | 1220 | 44.6\nAna | 1115 | 85.3\nElena | 172 | 91.6\nBruno | 160 | 97.4\nFabio | 70 | 100.0",
        )],
        constraints: &[],
        hints: &[
            "Una CTE con el gasto por cliente y, encima, dos ventanas.",
            "El acumulado usa `sum(gasto) OVER (ORDER BY gasto DESC, nombre)` y el total, `sum(gasto) OVER ()`.",
            "Multiplica por `100.0` para no perder los decimales.",
        ],
        starter_code: r#"SELECT c.nombre, sum(l.cantidad * l.precio) AS gasto
FROM clientes AS c
JOIN pedidos AS p ON p.cliente_id = c.id
JOIN lineas AS l ON l.pedido_id = p.id
GROUP BY c.id
ORDER BY gasto DESC;
"#,
        reference_solution: r#"WITH gastos AS (
    SELECT c.nombre, sum(l.cantidad * l.precio) AS gasto
    FROM clientes AS c
    JOIN pedidos AS p ON p.cliente_id = c.id
    JOIN lineas AS l ON l.pedido_id = p.id
    WHERE p.estado <> 'cancelado'
    GROUP BY c.id, c.nombre
)
SELECT nombre, gasto,
    round(100.0 * sum(gasto) OVER (ORDER BY gasto DESC, nombre) / sum(gasto) OVER (), 1)
FROM gastos
ORDER BY gasto DESC, nombre;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "",
                "Diego | 1220 | 44.6\nAna | 1115 | 85.3\nElena | 172 | 91.6\nBruno | 160 | 97.4\nFabio | 70 | 100.0\n",
                true,
            ),
            case(
                "otra compra",
                "INSERT INTO lineas VALUES (10, 1, 2, 900);\n",
                "Fabio | 1870 | 41.2\nDiego | 1220 | 68.1\nAna | 1115 | 92.7\nElena | 172 | 96.5\nBruno | 160 | 100.0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-esquema-biblioteca",
        title: "El esquema de la biblioteca",
        difficulty: Difficulty::Easy,
        topic: "proyecto",
        level: 1,
        concepts: &["CREATE TABLE", "REFERENCES"],
        description_md: "Crea `libros (id, titulo)`, `ejemplares (id, libro_id)` y `prestamos (id, ejemplar_id, socio, desde, devuelto)`. Todo es obligatorio menos `devuelto`, cada `id` es la clave primaria y las relaciones deben existir.",
        examples: &[example(
            "-- después\nINSERT INTO libros VALUES (1, 'Rayuela');\nINSERT INTO ejemplares VALUES (1, 1), (2, 1);\nINSERT INTO ejemplares VALUES (3, 9);\nINSERT INTO prestamos VALUES (1, 1, 'Ana', '2026-04-01', NULL);\nINSERT INTO prestamos VALUES (2, 9, 'Ana', '2026-04-01', NULL);\nINSERT INTO prestamos VALUES (3, 2, NULL, '2026-04-01', NULL);\nSELECT * FROM prestamos;",
            "rechazado: FOREIGN KEY\nrechazado: FOREIGN KEY\nrechazado: NOT NULL\n1 | 1 | Ana | 2026-04-01 | NULL",
        )],
        constraints: &[],
        hints: &[
            "Crea las tablas en orden: primero la que no depende de otra.",
            "`devuelto` es `NULL` mientras el libro está fuera.",
        ],
        starter_code: r#"CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL);
-- TODO: crea las otras dos tablas
"#,
        reference_solution: r#"CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL);
CREATE TABLE ejemplares (
    id INTEGER PRIMARY KEY,
    libro_id INTEGER NOT NULL REFERENCES libros (id)
);
CREATE TABLE prestamos (
    id INTEGER PRIMARY KEY,
    ejemplar_id INTEGER NOT NULL REFERENCES ejemplares (id),
    socio TEXT NOT NULL,
    desde TEXT NOT NULL,
    devuelto TEXT
);
"#,
        test_cases: &[case(
            "ejemplo",
            "-- después\nINSERT INTO libros VALUES (1, 'Rayuela');\nINSERT INTO ejemplares VALUES (1, 1), (2, 1);\nINSERT INTO ejemplares VALUES (3, 9);\nINSERT INTO prestamos VALUES (1, 1, 'Ana', '2026-04-01', NULL);\nINSERT INTO prestamos VALUES (2, 9, 'Ana', '2026-04-01', NULL);\nINSERT INTO prestamos VALUES (3, 2, NULL, '2026-04-01', NULL);\nSELECT * FROM prestamos;\n",
            "rechazado: FOREIGN KEY\nrechazado: FOREIGN KEY\nrechazado: NOT NULL\n1 | 1 | Ana | 2026-04-01 | NULL\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "sql-libros-libres",
        title: "Ejemplares disponibles",
        difficulty: Difficulty::Hard,
        topic: "proyecto",
        level: 3,
        concepts: &["LEFT JOIN", "agrupar"],
        description_md: r#"Con el esquema de la biblioteca ya creado y con datos, muestra el título de cada libro, cuántos ejemplares tiene y cuántos están libres (sin un préstamo por devolver), por título.

Tablas:

- `libros`: `id`, `titulo`
- `ejemplares`: `id`, `libro_id`
- `prestamos`: `id`, `ejemplar_id`, `socio`, `desde`, `devuelto`"#,
        examples: &[example(
            "CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL);\nCREATE TABLE ejemplares (id INTEGER PRIMARY KEY, libro_id INTEGER NOT NULL REFERENCES libros (id));\nCREATE TABLE prestamos (id INTEGER PRIMARY KEY, ejemplar_id INTEGER NOT NULL REFERENCES ejemplares (id), socio TEXT NOT NULL, desde TEXT NOT NULL, devuelto TEXT);\nINSERT INTO libros VALUES (1, 'Rayuela'), (2, 'Ficciones'), (3, 'Pedro Páramo');\nINSERT INTO ejemplares VALUES (1, 1), (2, 1), (3, 2);\nINSERT INTO prestamos VALUES (1, 1, 'Ana', '2026-03-01', '2026-03-09'), (2, 1, 'Leo', '2026-03-12', NULL), (3, 3, 'Ana', '2026-04-01', '2026-04-05');",
            "Ficciones | 1 | 1\nPedro Páramo | 0 | 0\nRayuela | 2 | 1",
        )],
        constraints: &[],
        hints: &[
            "Un ejemplar puede tener préstamos antiguos: une solo los que siguen sin devolver.",
            "Los libros sin ejemplares salen con ceros: hacen falta dos `LEFT JOIN`.",
        ],
        starter_code: r#"SELECT l.titulo, count(*)
FROM libros AS l
JOIN ejemplares AS e ON e.libro_id = l.id
GROUP BY l.id
ORDER BY l.titulo;
"#,
        reference_solution: r#"SELECT l.titulo, count(e.id), count(e.id) - count(p.id)
FROM libros AS l
LEFT JOIN ejemplares AS e ON e.libro_id = l.id
LEFT JOIN prestamos AS p ON p.ejemplar_id = e.id AND p.devuelto IS NULL
GROUP BY l.id, l.titulo
ORDER BY l.titulo;
"#,
        test_cases: &[
            case(
                "ejemplo",
                "CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL);\nCREATE TABLE ejemplares (id INTEGER PRIMARY KEY, libro_id INTEGER NOT NULL REFERENCES libros (id));\nCREATE TABLE prestamos (id INTEGER PRIMARY KEY, ejemplar_id INTEGER NOT NULL REFERENCES ejemplares (id), socio TEXT NOT NULL, desde TEXT NOT NULL, devuelto TEXT);\nINSERT INTO libros VALUES (1, 'Rayuela'), (2, 'Ficciones'), (3, 'Pedro Páramo');\nINSERT INTO ejemplares VALUES (1, 1), (2, 1), (3, 2);\nINSERT INTO prestamos VALUES (1, 1, 'Ana', '2026-03-01', '2026-03-09'), (2, 1, 'Leo', '2026-03-12', NULL), (3, 3, 'Ana', '2026-04-01', '2026-04-05');\n",
                "Ficciones | 1 | 1\nPedro Páramo | 0 | 0\nRayuela | 2 | 1\n",
                true,
            ),
            case(
                "otro préstamo",
                "CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL);\nCREATE TABLE ejemplares (id INTEGER PRIMARY KEY, libro_id INTEGER NOT NULL REFERENCES libros (id));\nCREATE TABLE prestamos (id INTEGER PRIMARY KEY, ejemplar_id INTEGER NOT NULL REFERENCES ejemplares (id), socio TEXT NOT NULL, desde TEXT NOT NULL, devuelto TEXT);\nINSERT INTO libros VALUES (1, 'Rayuela'), (2, 'Ficciones'), (3, 'Pedro Páramo');\nINSERT INTO ejemplares VALUES (1, 1), (2, 1), (3, 2);\nINSERT INTO prestamos VALUES (1, 1, 'Ana', '2026-03-01', '2026-03-09'), (2, 1, 'Leo', '2026-03-12', NULL), (3, 3, 'Ana', '2026-04-01', '2026-04-05');\nINSERT INTO prestamos VALUES (4, 3, 'Eva', '2026-04-10', NULL), (5, 2, 'Eva', '2026-04-10', NULL);\n",
                "Ficciones | 1 | 0\nPedro Páramo | 0 | 0\nRayuela | 2 | 0\n",
                false,
            ),
        ],
    },
];
