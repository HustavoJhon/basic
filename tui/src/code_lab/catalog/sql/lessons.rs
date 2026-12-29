//! Fichas de conceptos de SQL, con su cuestionario.

use super::CONCEPTS;
use crate::code_lab::catalog::{LessonSeed, QuestionSeed};

pub const LESSONS: &[LessonSeed] = &[
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-modelo-relacional",
        title: "El modelo relacional",
        summary: "Tablas, filas, claves y relaciones.",
        content_md: r#"# El modelo relacional

Tablas, filas, claves y relaciones.

## Conceptos

- **tabla**: conjunto de filas que describen un solo tipo de cosa.
- **clave primaria**: columna que identifica cada fila; no se repite ni falta.
- **clave foránea**: columna que guarda la clave primaria de otra tabla.
- **lenguaje declarativo**: se dice qué se quiere y el motor decide cómo obtenerlo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "tabla",
            "clave primaria",
            "clave foránea",
            "lenguaje declarativo",
        ],
        order_index: 1,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Dónde se guarda la relación si un cliente tiene muchos pedidos?",
                options: &[
                    "En una columna `cliente_id` de `pedidos`",
                    "En una lista de pedidos dentro de `clientes`",
                    "En las dos tablas a la vez",
                ],
                correct_index: 0,
                explanation: "La clave foránea va en el lado «muchos»: cada pedido tiene un solo cliente.",
            },
            QuestionSeed {
                prompt: "¿Por qué un correo no es una buena clave primaria?",
                options: &[
                    "Porque es un texto",
                    "Porque puede cambiar",
                    "Porque ocupa demasiado",
                ],
                correct_index: 1,
                explanation: "Al cambiar habría que corregirlo en todas las tablas que lo usan. Un `id` sin significado no cambia.",
            },
            QuestionSeed {
                prompt: "¿En qué orden están las filas de una tabla?",
                options: &[
                    "En el de inserción",
                    "En ninguno garantizado",
                    "En el de la clave primaria",
                ],
                correct_index: 1,
                explanation: "Si el orden importa, se pide con `ORDER BY`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-primeros-pasos",
        title: "Primeros pasos",
        summary: "Motores, la tienda de ejemplo y cómo se escribe SQL.",
        content_md: r#"# Primeros pasos

Motores, la tienda de ejemplo y cómo se escribe SQL.

## Conceptos

- **motor**: programa que guarda los datos y entiende SQL.
- **SQLite**: motor sin servidor que guarda todo en un archivo.
- **comillas simples**: rodean un texto, como 'Lima'.
- **comillas dobles**: rodean el nombre de una tabla o columna.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["motor", "SQLite", "comillas simples", "comillas dobles"],
        order_index: 2,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se escribe la condición «la ciudad es Lima»?",
                options: &[
                    r#"`ciudad = "Lima"`"#,
                    "`ciudad == Lima`",
                    "`ciudad = 'Lima'`",
                ],
                correct_index: 2,
                explanation: "Los textos van entre comillas simples; las dobles son para nombres.",
            },
            QuestionSeed {
                prompt: "¿Qué es `.tables`?",
                options: &[
                    "Una sentencia SQL estándar",
                    "Una orden del programa `sqlite3`",
                    "Una tabla del sistema",
                ],
                correct_index: 1,
                explanation: "Lo que empieza por punto lo entiende `sqlite3`, no otros motores.",
            },
            QuestionSeed {
                prompt: "¿Cómo se escribe el texto D'Angelo?",
                options: &[r#"`'D\'Angelo'`"#, "`'D'Angelo'`", "`'D''Angelo'`"],
                correct_index: 2,
                explanation: "La comilla se escribe dos veces dentro del texto.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-tipos",
        title: "Tipos de datos",
        summary: "Números, texto, fechas, dinero y conversiones.",
        content_md: r#"# Tipos de datos

Números, texto, fechas, dinero y conversiones.

## Conceptos

- **tipo exacto**: guarda el decimal tal cual, como `numeric`; sirve para dinero.
- **coma flotante**: decimal aproximado, como `REAL`; pierde precisión.
- **CAST**: convierte un valor a otro tipo.
- **división entera**: entre dos enteros se descartan los decimales.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["tipo exacto", "coma flotante", "CAST", "división entera"],
        order_index: 3,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuánto da `7 / 2`?",
                options: &["3", "3.5", "4"],
                correct_index: 0,
                explanation: "Los dos son enteros. Con `7 / 2.0` da 3.5.",
            },
            QuestionSeed {
                prompt: "¿Cómo conviene guardar un precio de 19,99 € en SQLite?",
                options: &[
                    "Como `REAL`",
                    "Como el entero 1999, en céntimos",
                    "Como el texto `19,99 €`",
                ],
                correct_index: 1,
                explanation: "`REAL` es aproximado y las sumas acaban con errores. En PostgreSQL se usa `numeric`.",
            },
            QuestionSeed {
                prompt: "¿Qué tipo le va bien a un código postal?",
                options: &["Entero", "Texto", "Decimal"],
                correct_index: 1,
                explanation: "No se opera con él y puede empezar por cero.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-select",
        title: "Consultar con SELECT",
        summary: "Elegir y calcular columnas, y quitar repetidos.",
        content_md: r#"# Consultar con SELECT

Elegir y calcular columnas, y quitar repetidos.

## Conceptos

- **proyección**: elegir qué columnas se devuelven.
- **alias**: nombre que se da a una columna o tabla con `AS`.
- **DISTINCT**: elimina las filas repetidas del resultado.
- **orden lógico**: `FROM`, `WHERE`, `GROUP BY`, `HAVING`, `SELECT`, `ORDER BY`, `LIMIT`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["proyección", "alias", "DISTINCT", "orden lógico"],
        order_index: 4,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se evalúa antes?",
                options: &["`WHERE`", "`SELECT`", "`ORDER BY`"],
                correct_index: 0,
                explanation: "Primero se eligen las filas y después se calculan las columnas.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `SELECT DISTINCT ciudad, nombre`?",
                options: &[
                    "Quita las parejas repetidas",
                    "Quita las ciudades repetidas",
                    "Da un nombre por ciudad",
                ],
                correct_index: 0,
                explanation: "`DISTINCT` se aplica a la fila entera.",
            },
            QuestionSeed {
                prompt: "¿Por qué se evita `SELECT *` en un programa?",
                options: &[
                    "Trae datos de más y puede romperse si cambia la tabla",
                    "No funciona con `WHERE`",
                    "Desordena las columnas",
                ],
                correct_index: 0,
                explanation: "Para explorar es cómodo; en un programa se escriben las columnas necesarias.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-filtrar",
        title: "Filtrar con WHERE",
        summary: "Comparaciones, listas, rangos y patrones.",
        content_md: r#"# Filtrar con WHERE

Comparaciones, listas, rangos y patrones.

## Conceptos

- **WHERE**: condición que decide qué filas se quedan.
- **IN**: compara con una lista de valores.
- **BETWEEN**: rango que incluye los dos extremos.
- **LIKE**: busca por patrón; `%` es cualquier texto y `_`, un carácter.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["WHERE", "IN", "BETWEEN", "LIKE"],
        order_index: 5,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "`a OR b AND c` equivale a…",
                options: &["`a OR (b AND c)`", "`(a OR b) AND c`", "Depende del motor"],
                correct_index: 0,
                explanation: "`AND` va antes que `OR`. Los paréntesis evitan la duda.",
            },
            QuestionSeed {
                prompt: "¿`precio BETWEEN 10 AND 20` incluye el 20?",
                options: &["No", "Sí", "Solo si es entero"],
                correct_index: 1,
                explanation: "Incluye los dos extremos.",
            },
            QuestionSeed {
                prompt: "¿Qué encuentra `nombre LIKE '_a%'`?",
                options: &[
                    "Los que empiezan por «a»",
                    "Los que contienen «a»",
                    "Los que tienen «a» en segundo lugar",
                ],
                correct_index: 2,
                explanation: "`_` es exactamente un carácter.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-nulos",
        title: "NULL: el valor que falta",
        summary: "Comparar, sustituir y evitar sus trampas.",
        content_md: r#"# NULL: el valor que falta

Comparar, sustituir y evitar sus trampas.

## Conceptos

- **NULL**: valor desconocido o que no existe; no es cero ni vacío.
- **IS NULL**: única forma de comprobar si falta un valor.
- **lógica de tres valores**: una condición puede ser verdadera, falsa o desconocida.
- **COALESCE**: devuelve el primer valor que no es nulo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["NULL", "IS NULL", "lógica de tres valores", "COALESCE"],
        order_index: 6,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué devuelve `WHERE correo = NULL`?",
                options: &["Las filas sin correo", "Ninguna fila", "Un error"],
                correct_index: 1,
                explanation: "Comparar con lo desconocido es desconocido. Se usa `IS NULL`.",
            },
            QuestionSeed {
                prompt: "¿Qué filas deja pasar `WHERE`?",
                options: &[
                    "Las que no dan falso",
                    "Las verdaderas y las desconocidas",
                    "Solo las que dan verdadero",
                ],
                correct_index: 2,
                explanation: "Una condición desconocida descarta la fila.",
            },
            QuestionSeed {
                prompt: "Si la subconsulta contiene un `NULL`, `NOT IN` devuelve…",
                options: &["Todas las filas", "Las filas sin nulos", "Ninguna fila"],
                correct_index: 2,
                explanation: "No se puede asegurar que un valor sea distinto del desconocido. Usa `NOT EXISTS`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-ordenar",
        title: "Ordenar y limitar",
        summary: "Varios criterios y paginación.",
        content_md: r#"# Ordenar y limitar

Varios criterios y paginación.

## Conceptos

- **ORDER BY**: ordena el resultado; sin él no hay orden garantizado.
- **desempate**: segundo criterio que ordena los valores iguales.
- **LIMIT**: número máximo de filas.
- **OFFSET**: filas que se saltan; es lento si es grande.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ORDER BY", "desempate", "LIMIT", "OFFSET"],
        order_index: 7,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué ordena `ORDER BY ciudad, edad DESC`?",
                options: &[
                    "La ciudad de menor a mayor y, dentro, la edad de mayor a menor",
                    "Las dos de mayor a menor",
                    "Solo la edad",
                ],
                correct_index: 0,
                explanation: "`DESC` afecta solo a la columna que lo lleva.",
            },
            QuestionSeed {
                prompt: "¿Por qué se añade el `id` al orden al paginar?",
                options: &[
                    "Para que los empates no cambien de página",
                    "Para que sea más rápido",
                    "Porque `LIMIT` lo exige",
                ],
                correct_index: 0,
                explanation: "Si el orden no es único, una fila puede repetirse o perderse entre páginas.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `LIMIT 5 OFFSET 10`?",
                options: &[
                    "Salta 5 filas y devuelve 10",
                    "Salta 10 filas y devuelve 5",
                    "Devuelve de la 5 a la 10",
                ],
                correct_index: 1,
                explanation: "Es la tercera página de cinco.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-funciones",
        title: "Texto y números",
        summary: "Funciones que transforman cada valor.",
        content_md: r#"# Texto y números

Funciones que transforman cada valor.

## Conceptos

- **función escalar**: recibe valores de una fila y devuelve uno.
- **substr**: un trozo de texto; la primera posición es 1.
- **trim**: quita espacios al principio y al final.
- **round**: redondea a los decimales indicados.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["función escalar", "substr", "trim", "round"],
        order_index: 8,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué da `substr('camino', 1, 3)`?",
                options: &["`ami`", "`cami`", "`cam`"],
                correct_index: 2,
                explanation: "SQL empieza a contar en 1. El tercer argumento es la longitud.",
            },
            QuestionSeed {
                prompt: "¿Por qué se escribe `stock * 100.0 / total`?",
                options: &[
                    "Para redondear",
                    "Para que la división tenga decimales",
                    "Para evitar nulos",
                ],
                correct_index: 1,
                explanation: "Con enteros, `5 * 100 / 893` daría 0.",
            },
            QuestionSeed {
                prompt: "¿Qué pasa al usar una función sobre la columna en el `WHERE`?",
                options: &[
                    "Se ignoran los nulos",
                    "La consulta falla",
                    "No se aprovecha el índice de esa columna",
                ],
                correct_index: 2,
                explanation: "El índice guarda los valores originales, no el resultado de la función.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-fechas",
        title: "Fechas",
        summary: "Rangos, partes de una fecha y diferencias.",
        content_md: r#"# Fechas

Rangos, partes de una fecha y diferencias.

## Conceptos

- **formato ISO**: `AAAA-MM-DD`; se ordena igual como texto que como fecha.
- **rango semiabierto**: incluye el principio y excluye el final.
- **strftime**: extrae partes de una fecha en SQLite.
- **UTC**: hora de referencia en la que conviene guardar los instantes.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["formato ISO", "rango semiabierto", "strftime", "UTC"],
        order_index: 9,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es la mejor condición para los pedidos de febrero?",
                options: &[
                    "`fecha BETWEEN '2026-02-01' AND '2026-02-31'`",
                    "`fecha >= '2026-02-01' AND fecha < '2026-03-01'`",
                    "`strftime('%m', fecha) = 2`",
                ],
                correct_index: 1,
                explanation: "Vale también con horas, no depende de cuántos días tiene el mes y usa el índice.",
            },
            QuestionSeed {
                prompt: "¿Por qué `31/05/2026` es mal formato para guardar?",
                options: &[
                    "Ocupa más",
                    "No se ordena bien ni se puede restar",
                    "Los motores lo borran",
                ],
                correct_index: 1,
                explanation: "Al compararlo como texto, primero se mira el día.",
            },
            QuestionSeed {
                prompt: "¿Qué devuelve `strftime('%m', '2026-01-05')`?",
                options: &["El texto `01`", "El número 1", "`enero`"],
                correct_index: 0,
                explanation: "Devuelve texto; para comparar con un número hay que convertirlo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-condicionales",
        title: "Condiciones con CASE",
        summary: "Elegir un valor y convertir filas en columnas.",
        content_md: r#"# Condiciones con CASE

Elegir un valor y convertir filas en columnas.

## Conceptos

- **CASE**: elige un valor según la primera condición verdadera.
- **ELSE**: valor si no se cumple ninguna; sin él es NULL.
- **tabla dinámica**: filas convertidas en columnas con `sum(CASE …)`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["CASE", "ELSE", "tabla dinámica"],
        order_index: 10,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué devuelve `CASE` si nada encaja y no hay `ELSE`?",
                options: &["0", "`NULL`", "Un error"],
                correct_index: 1,
                explanation: "Por eso conviene escribir siempre el `ELSE`.",
            },
            QuestionSeed {
                prompt: "Con `stock = 0`, ¿qué da `CASE WHEN stock < 10 THEN 'pocos' WHEN stock = 0 THEN 'agotado' END`?",
                options: &["`agotado`", "`pocos`", "Los dos"],
                correct_index: 1,
                explanation: "Se queda con la primera verdadera. La condición más concreta debe ir antes.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirve `sum(CASE WHEN estado = 'enviado' THEN 1 ELSE 0 END)`?",
                options: &[
                    "Para sumar los importes enviados",
                    "Para filtrar los enviados",
                    "Para contar los enviados",
                ],
                correct_index: 2,
                explanation: "Suma un 1 por cada fila que cumple la condición.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-agregacion",
        title: "Funciones de agregación",
        summary: "Contar, sumar y calcular medias.",
        content_md: r#"# Funciones de agregación

Contar, sumar y calcular medias.

## Conceptos

- **función de agregación**: convierte muchas filas en un valor.
- **count(*)**: cuenta filas, tengan o no nulos.
- **count(columna)**: cuenta las filas donde esa columna no es nula.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["función de agregación", "count(*)", "count(columna)"],
        order_index: 11,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es la media de 10, 20 y `NULL`?",
                options: &["15", "10", "`NULL`"],
                correct_index: 0,
                explanation: "Los nulos no cuentan: 30 entre 2.",
            },
            QuestionSeed {
                prompt: "¿Qué da `sum(precio)` si no hay filas?",
                options: &["`NULL`", "0", "Un error"],
                correct_index: 0,
                explanation: "`coalesce(sum(precio), 0)` lo convierte en 0. `count(*)` sí da 0.",
            },
            QuestionSeed {
                prompt: "¿Qué cuenta `count(DISTINCT ciudad)`?",
                options: &[
                    "Las filas con ciudad",
                    "Las ciudades diferentes",
                    "Los clientes por ciudad",
                ],
                correct_index: 1,
                explanation: "Los repetidos cuentan una vez y los nulos, ninguna.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-agrupar",
        title: "Agrupar con GROUP BY",
        summary: "Un resumen por grupo, y filtrar grupos.",
        content_md: r#"# Agrupar con GROUP BY

Un resumen por grupo, y filtrar grupos.

## Conceptos

- **GROUP BY**: reúne en una fila las que comparten valores.
- **HAVING**: filtra grupos ya formados.
- **grano**: qué representa cada fila del resultado.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["GROUP BY", "HAVING", "grano"],
        order_index: 12,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Dónde va la condición «más de 3 pedidos»?",
                options: &["En `HAVING`", "En `WHERE`", "En `ORDER BY`"],
                correct_index: 0,
                explanation: "`count(*)` no existe hasta que se agrupa, y `WHERE` actúa antes.",
            },
            QuestionSeed {
                prompt: "¿Qué columnas pueden ir en el `SELECT` junto a un `count(*)`?",
                options: &["Las del `GROUP BY`", "Cualquiera", "Solo la clave primaria"],
                correct_index: 0,
                explanation: "Las demás tendrían varios valores por grupo.",
            },
            QuestionSeed {
                prompt: "¿Qué pasa con los nulos al agrupar?",
                options: &[
                    "Forman su propio grupo",
                    "Se descartan",
                    "Van al primer grupo",
                ],
                correct_index: 0,
                explanation: "`GROUP BY` trata todos los `NULL` como iguales.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-joins",
        title: "Combinar tablas con JOIN",
        summary: "Reunir datos relacionados.",
        content_md: r#"# Combinar tablas con JOIN

Reunir datos relacionados.

## Conceptos

- **INNER JOIN**: devuelve solo las filas con pareja en las dos tablas.
- **condición de unión**: suele igualar una clave foránea con su clave primaria.
- **producto cartesiano**: todas las combinaciones, si falta la condición.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["INNER JOIN", "condición de unión", "producto cartesiano"],
        order_index: 13,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Un producto sin categoría, al hacer `JOIN categorias`…",
                options: &[
                    "Desaparece del resultado",
                    "Sale con la categoría vacía",
                    "Da un error",
                ],
                correct_index: 0,
                explanation: "No tiene pareja. Para conservarlo hace falta `LEFT JOIN`.",
            },
            QuestionSeed {
                prompt: "¿Cuántas filas da `CROSS JOIN` entre 8 clientes y 12 pedidos?",
                options: &["20", "96", "12"],
                correct_index: 1,
                explanation: "Combina cada cliente con cada pedido.",
            },
            QuestionSeed {
                prompt: "¿Qué une `ON`?",
                options: &[
                    "`clientes.id` con `pedidos.id`",
                    "`clientes.nombre` con `pedidos.fecha`",
                    "`clientes.id` con `pedidos.cliente_id`",
                ],
                correct_index: 2,
                explanation: "La clave foránea de los pedidos apunta a la clave primaria del cliente.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-joins-externos",
        title: "JOIN externos",
        summary: "Conservar y encontrar lo que no tiene pareja.",
        content_md: r#"# JOIN externos

Conservar y encontrar lo que no tiene pareja.

## Conceptos

- **LEFT JOIN**: conserva todas las filas de la izquierda y rellena con NULL.
- **anti-join**: `LEFT JOIN` con `IS NULL`: encuentra lo que no tiene pareja.
- **FULL JOIN**: conserva las filas sin pareja de los dos lados.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["LEFT JOIN", "anti-join", "FULL JOIN"],
        order_index: 14,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se cuentan los pedidos de cada cliente, con 0 para quien no tiene?",
                options: &[
                    "`LEFT JOIN` y `count(*)`",
                    "`JOIN` y `count(*)`",
                    "`LEFT JOIN` y `count(pedidos.id)`",
                ],
                correct_index: 2,
                explanation: "`count(*)` contaría la fila de relleno como un pedido.",
            },
            QuestionSeed {
                prompt: "¿Qué provoca `WHERE pedidos.estado = 'enviado'` tras un `LEFT JOIN`?",
                options: &[
                    "Que se comporte como un `JOIN` normal",
                    "Que salgan todos los clientes",
                    "Un error",
                ],
                correct_index: 0,
                explanation: "Las filas de relleno tienen `NULL` y no cumplen la condición. Debe ir en el `ON`.",
            },
            QuestionSeed {
                prompt: "¿Qué columna se compara con `NULL` en un anti-join?",
                options: &[
                    "Cualquiera de la izquierda",
                    "La clave primaria de la tabla derecha",
                    "La que más nulos tenga",
                ],
                correct_index: 1,
                explanation: "En una fila real nunca es nula, así que no hay confusión.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-joins-multiples",
        title: "Varios JOIN",
        summary: "Muchas tablas sin multiplicar filas, y una consigo misma.",
        content_md: r#"# Varios JOIN

Muchas tablas sin multiplicar filas, y una consigo misma.

## Conceptos

- **multiplicación de filas**: cada pedido se repite por cada una de sus líneas.
- **resumir antes de unir**: evita sumar de más al combinar varias tablas «muchas».
- **self join**: unir una tabla consigo misma con dos alias.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "multiplicación de filas",
            "resumir antes de unir",
            "self join",
        ],
        order_index: 15,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Un pedido con 3 líneas, unido a `lineas`, aparece…",
                options: &["3 veces", "1 vez", "9 veces"],
                correct_index: 0,
                explanation: "Cada fila del resultado es una línea.",
            },
            QuestionSeed {
                prompt: "¿Cómo se obtiene el nombre del jefe de cada empleado?",
                options: &[
                    "Con `GROUP BY jefe_id`",
                    "Uniendo `empleados` consigo misma",
                    "Con `UNION`",
                ],
                correct_index: 1,
                explanation: "Se usa la tabla dos veces: una como empleado y otra como jefe.",
            },
            QuestionSeed {
                prompt: "¿Qué se hace si dos tablas «muchas» se unen al mismo padre?",
                options: &[
                    "Resumir cada una antes de unirla",
                    "Usar `DISTINCT` en la suma",
                    "Añadir `LIMIT`",
                ],
                correct_index: 0,
                explanation: "Si no, sus filas se multiplican entre sí y las sumas salen infladas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-conjuntos",
        title: "UNION, INTERSECT y EXCEPT",
        summary: "Juntar y comparar resultados.",
        content_md: r#"# UNION, INTERSECT y EXCEPT

Juntar y comparar resultados.

## Conceptos

- **UNION**: junta filas y elimina repetidas.
- **UNION ALL**: junta filas y conserva todas.
- **INTERSECT**: filas que están en las dos consultas.
- **EXCEPT**: filas de la primera que no están en la segunda.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["UNION", "UNION ALL", "INTERSECT", "EXCEPT"],
        order_index: 16,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo se prefiere `UNION ALL`?",
                options: &[
                    "Siempre que haya `ORDER BY`",
                    "Si no hay repetidos o deben contarse",
                    "Si las columnas son distintas",
                ],
                correct_index: 1,
                explanation: "No compara las filas, así que es más rápido.",
            },
            QuestionSeed {
                prompt: "¿Qué deben tener en común las dos consultas?",
                options: &[
                    "La misma tabla",
                    "El número de columnas y tipos compatibles",
                    "El mismo `WHERE`",
                ],
                correct_index: 1,
                explanation: "Los nombres salen de la primera.",
            },
            QuestionSeed {
                prompt: "¿Cómo se buscan clientes que compraron el producto 2 y el 3?",
                options: &[
                    "Con `producto_id = 2 AND producto_id = 3`",
                    "Con `producto_id IN (2, 3)`",
                    "Con `INTERSECT` de dos consultas",
                ],
                correct_index: 2,
                explanation: "Ninguna fila tiene dos valores a la vez, e `IN` acepta a quien compró solo uno.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-dml",
        title: "Insertar, actualizar y borrar",
        summary: "Cambiar datos con seguridad.",
        content_md: r#"# Insertar, actualizar y borrar

Cambiar datos con seguridad.

## Conceptos

- **INSERT**: añade filas.
- **UPDATE**: cambia las filas que cumplen el WHERE.
- **DELETE**: borra las filas que cumplen el WHERE.
- **borrado lógico**: marcar una fila como borrada sin eliminarla.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["INSERT", "UPDATE", "DELETE", "borrado lógico"],
        order_index: 17,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `DELETE FROM pedidos;`?",
                options: &[
                    "Borra la tabla",
                    "Borra todas las filas",
                    "Pide confirmación",
                ],
                correct_index: 1,
                explanation: "Sin `WHERE` afecta a todo. La tabla queda vacía, pero existe.",
            },
            QuestionSeed {
                prompt: "¿Qué conviene hacer antes de un `UPDATE` importante?",
                options: &[
                    "Un `DROP TABLE`",
                    "Nada: siempre se puede deshacer",
                    "Un `SELECT` con el mismo `WHERE`",
                ],
                correct_index: 2,
                explanation: "Así se ve qué filas se van a tocar. Y mejor dentro de una transacción.",
            },
            QuestionSeed {
                prompt: "En `UPDATE t SET a = b, b = a`, ¿qué ocurre?",
                options: &[
                    "Se intercambian los valores",
                    "Las dos quedan con `b`",
                    "Da un error",
                ],
                correct_index: 0,
                explanation: "Las expresiones usan los valores anteriores al cambio. MySQL es la excepción.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-upsert",
        title: "Upsert y RETURNING",
        summary: "Insertar o actualizar, y recuperar lo cambiado.",
        content_md: r#"# Upsert y RETURNING

Insertar o actualizar, y recuperar lo cambiado.

## Conceptos

- **upsert**: insertar o, si ya existe, actualizar, en una sola sentencia.
- **excluded**: la fila que se intentaba insertar en un ON CONFLICT.
- **RETURNING**: devuelve las filas afectadas por un cambio.
- **INSERT SELECT**: inserta el resultado de una consulta.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["upsert", "excluded", "RETURNING", "INSERT SELECT"],
        order_index: 18,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué necesita `ON CONFLICT (correo)`?",
                options: &[
                    "Que `correo` sea la clave primaria",
                    "Una restricción única en `correo`",
                    "Un disparador",
                ],
                correct_index: 1,
                explanation: "Sin unicidad no hay conflicto que detectar.",
            },
            QuestionSeed {
                prompt: "¿Por qué no basta con comprobar antes si la fila existe?",
                options: &[
                    "Otro puede crearla entre medias",
                    "Porque es más largo",
                    "Porque `SELECT` bloquea la tabla",
                ],
                correct_index: 0,
                explanation: "Son dos pasos separados; el upsert lo hace en uno.",
            },
            QuestionSeed {
                prompt: "¿Para qué se usa `RETURNING id` en un `INSERT`?",
                options: &[
                    "Para conocer la clave recién creada",
                    "Para comprobar que no hay errores",
                    "Para insertar en otra tabla",
                ],
                correct_index: 0,
                explanation: "Evita una segunda consulta.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-subconsultas",
        title: "Subconsultas",
        summary: "Una consulta dentro de otra.",
        content_md: r#"# Subconsultas

Una consulta dentro de otra.

## Conceptos

- **subconsulta escalar**: devuelve un solo valor.
- **subconsulta de lista**: devuelve una columna, para usar con IN.
- **tabla derivada**: subconsulta en el FROM, con alias.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "subconsulta escalar",
            "subconsulta de lista",
            "tabla derivada",
        ],
        order_index: 19,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se buscan los productos más caros que la media?",
                options: &[
                    "`WHERE precio > (SELECT avg(precio) FROM productos)`",
                    "`WHERE precio > avg(precio)`",
                    "`HAVING precio > avg(precio)`",
                ],
                correct_index: 0,
                explanation: "En el `WHERE` todavía no hay nada resumido.",
            },
            QuestionSeed {
                prompt: "¿Qué ventaja tiene `IN` sobre `JOIN` para filtrar?",
                options: &[
                    "Permite mostrar columnas de las dos tablas",
                    "No repite filas si hay varias coincidencias",
                    "Conserva las filas sin pareja",
                ],
                correct_index: 1,
                explanation: "Un `JOIN` devolvería al cliente una vez por pedido.",
            },
            QuestionSeed {
                prompt: "¿Cómo se calcula la media de los totales por pedido?",
                options: &[
                    "Con `avg(sum(importe))`",
                    "Sumando en una subconsulta y haciendo la media fuera",
                    "Con dos `GROUP BY`",
                ],
                correct_index: 1,
                explanation: "Las funciones de agregación no se anidan.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-exists",
        title: "EXISTS y correlacionadas",
        summary: "Preguntar si hay alguna fila, o ninguna.",
        content_md: r#"# EXISTS y correlacionadas

Preguntar si hay alguna fila, o ninguna.

## Conceptos

- **subconsulta correlacionada**: usa columnas de la consulta exterior.
- **EXISTS**: verdadero si la subconsulta devuelve alguna fila.
- **NOT EXISTS**: forma segura de buscar lo que falta, también con nulos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["subconsulta correlacionada", "EXISTS", "NOT EXISTS"],
        order_index: 20,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué importa de las columnas que elige la subconsulta de `EXISTS`?",
                options: &[
                    "Nada: solo si hay filas",
                    "Que incluyan la clave",
                    "Que no sean nulas",
                ],
                correct_index: 0,
                explanation: "Por eso se escribe `SELECT 1`.",
            },
            QuestionSeed {
                prompt: "¿Por qué se prefiere `NOT EXISTS` a `NOT IN`?",
                options: &[
                    "Es más corto",
                    "No falla si hay nulos",
                    "Ordena el resultado",
                ],
                correct_index: 1,
                explanation: "Un solo `NULL` hace que `NOT IN` no devuelva nada.",
            },
            QuestionSeed {
                prompt: "«Todos sus pedidos están entregados» se escribe…",
                options: &[
                    "Existe un pedido suyo entregado",
                    "`count(*) = 'entregado'`",
                    "No existe un pedido suyo sin entregar",
                ],
                correct_index: 2,
                explanation: "Para «todos» se niega dos veces. Quien no tiene pedidos también lo cumple.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-cte",
        title: "Pasos con WITH",
        summary: "Dividir una consulta larga en partes con nombre.",
        content_md: r#"# Pasos con WITH

Dividir una consulta larga en partes con nombre.

## Conceptos

- **CTE**: consulta con nombre que se define con WITH y dura una sentencia.
- **encadenar**: cada paso puede usar los anteriores.
- **tabla temporal**: guarda un resultado mientras dura la conexión.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["CTE", "encadenar", "tabla temporal"],
        order_index: 21,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuánto dura una CTE?",
                options: &[
                    "La sentencia que la define",
                    "La conexión",
                    "Hasta borrarla",
                ],
                correct_index: 0,
                explanation: "Para reutilizarla en otras consultas está la vista.",
            },
            QuestionSeed {
                prompt: "¿Qué se gana frente a una subconsulta en el `FROM`?",
                options: &[
                    "Siempre es más rápida",
                    "Se lee por pasos y se puede reutilizar",
                    "Guarda los datos en disco",
                ],
                correct_index: 1,
                explanation: "El motor suele tratarlas igual; lo que mejora es la claridad.",
            },
            QuestionSeed {
                prompt: "¿Cómo se comprueba un paso intermedio?",
                options: &[
                    "Con `EXPLAIN`",
                    "Terminando con `SELECT * FROM paso`",
                    "No se puede",
                ],
                correct_index: 1,
                explanation: "Se construye y se comprueba paso a paso.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-recursivas",
        title: "Consultas recursivas",
        summary: "Jerarquías, series y calendarios.",
        content_md: r#"# Consultas recursivas

Jerarquías, series y calendarios.

## Conceptos

- **CTE recursiva**: consulta que se usa a sí misma.
- **caso base**: primeras filas, de las que parte.
- **condición de parada**: evita que se repita sin fin.
- **jerarquía**: datos en árbol, como empleados y jefes.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "CTE recursiva",
            "caso base",
            "condición de parada",
            "jerarquía",
        ],
        order_index: 22,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo termina una CTE recursiva?",
                options: &[
                    "A las 100 vueltas",
                    "Al llegar a `NULL`",
                    "Cuando el paso no produce filas nuevas",
                ],
                correct_index: 2,
                explanation: "Sin una condición que lo provoque, no termina.",
            },
            QuestionSeed {
                prompt: "¿Por qué no basta un `JOIN` para todo el equipo de una jefa?",
                options: &[
                    "No admite la misma tabla dos veces",
                    "Solo baja un nivel",
                    "Repite a la jefa",
                ],
                correct_index: 1,
                explanation: "Haría falta un `JOIN` por cada nivel, y no se sabe cuántos hay.",
            },
            QuestionSeed {
                prompt: "¿Cómo se muestran los días sin ventas?",
                options: &[
                    "Con `GROUP BY fecha`",
                    "Generando los días y uniendo con `LEFT JOIN`",
                    "Con `HAVING count(*) = 0`",
                ],
                correct_index: 1,
                explanation: "Un día sin filas no puede formar un grupo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-ventanas",
        title: "Funciones de ventana",
        summary: "Clasificar y comparar con el grupo sin perder filas.",
        content_md: r#"# Funciones de ventana

Clasificar y comparar con el grupo sin perder filas.

## Conceptos

- **función de ventana**: calcula sobre un grupo de filas sin reducirlas.
- **PARTITION BY**: separa los grupos dentro de OVER.
- **rank**: repite el número en los empates y deja hueco.
- **row_number**: numera cada fila sin repetir.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["función de ventana", "PARTITION BY", "rank", "row_number"],
        order_index: 23,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿En qué se diferencia de `GROUP BY`?",
                options: &[
                    "Es más rápida",
                    "Solo funciona con números",
                    "Conserva todas las filas",
                ],
                correct_index: 2,
                explanation: "Añade el cálculo a cada fila en lugar de resumirlas.",
            },
            QuestionSeed {
                prompt: "Con sueldos 30, 20, 20 y 10, ¿qué da `rank()`?",
                options: &["1, 2, 2, 4", "1, 2, 2, 3", "1, 2, 3, 4"],
                correct_index: 0,
                explanation: "Deja un hueco tras el empate. `dense_rank` daría 1, 2, 2, 3.",
            },
            QuestionSeed {
                prompt: "¿Cómo se filtra por el resultado de una ventana?",
                options: &[
                    "En una consulta exterior o una CTE",
                    "En el `WHERE`",
                    "En el `HAVING`",
                ],
                correct_index: 0,
                explanation: "La ventana se calcula después del `WHERE`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-acumulados",
        title: "Acumulados y comparaciones",
        summary: "Totales que avanzan, fila anterior y medias móviles.",
        content_md: r#"# Acumulados y comparaciones

Totales que avanzan, fila anterior y medias móviles.

## Conceptos

- **lag**: valor de una fila anterior.
- **marco**: qué filas de la ventana entran en el cálculo.
- **ROWS**: cuenta filas una a una.
- **RANGE**: incluye a la vez las filas empatadas; es el valor por defecto.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["lag", "marco", "ROWS", "RANGE"],
        order_index: 24,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué calcula `sum(total) OVER (ORDER BY mes)`?",
                options: &[
                    "El total de todos los meses",
                    "La diferencia con el mes anterior",
                    "El acumulado hasta cada mes",
                ],
                correct_index: 2,
                explanation: "Con `ORDER BY`, la ventana llega solo hasta la fila actual.",
            },
            QuestionSeed {
                prompt: "¿Qué devuelve `lag(total)` en la primera fila?",
                options: &["`NULL`", "0", "El mismo total"],
                correct_index: 0,
                explanation: "No hay fila anterior. `lag(total, 1, 0)` daría 0.",
            },
            QuestionSeed {
                prompt: "Dos pedidos del mismo día tienen el mismo acumulado. ¿Por qué?",
                options: &[
                    "Por defecto se usa `RANGE`",
                    "Hay un error en los datos",
                    "Falta `PARTITION BY`",
                ],
                correct_index: 0,
                explanation: "Se arregla con `ROWS` o con un desempate en el orden.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-crear-tablas",
        title: "Crear tablas",
        summary: "Columnas, tipos y restricciones.",
        content_md: r#"# Crear tablas

Columnas, tipos y restricciones.

## Conceptos

- **restricción**: regla que la base de datos hace cumplir.
- **CHECK**: condición que debe cumplir cada fila.
- **UNIQUE**: impide valores repetidos.
- **DEFAULT**: valor que se usa si no se indica otro.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["restricción", "CHECK", "UNIQUE", "DEFAULT"],
        order_index: 25,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `CHECK (edad > 0)` con un `NULL`?",
                options: &["Lo rechaza", "Lo acepta", "Lo cambia por 0"],
                correct_index: 1,
                explanation: "El resultado es desconocido, no falso. Si es obligatorio, se añade `NOT NULL`.",
            },
            QuestionSeed {
                prompt: "¿Por qué validar en la base de datos si ya lo hace la aplicación?",
                options: &[
                    "Es más rápido",
                    "Para mostrar mejores mensajes",
                    "Protege también de otros programas y cambios a mano",
                ],
                correct_index: 2,
                explanation: "Es la última barrera, común a todos.",
            },
            QuestionSeed {
                prompt: "`PRIMARY KEY (sala, dia)` impide…",
                options: &[
                    "Repetir la misma sala el mismo día",
                    "Repetir la sala",
                    "Repetir la sala o el día",
                ],
                correct_index: 0,
                explanation: "Lo que no se repite es la combinación.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-relaciones",
        title: "Relaciones y claves foráneas",
        summary: "Uno a muchos, muchos a muchos y qué pasa al borrar.",
        content_md: r#"# Relaciones y claves foráneas

Uno a muchos, muchos a muchos y qué pasa al borrar.

## Conceptos

- **uno a muchos**: la clave foránea va en el lado «muchos».
- **muchos a muchos**: necesita una tabla intermedia.
- **ON DELETE CASCADE**: al borrar el padre, borra los hijos.
- **integridad referencial**: ninguna clave foránea apunta a algo que no existe.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "uno a muchos",
            "muchos a muchos",
            "ON DELETE CASCADE",
            "integridad referencial",
        ],
        order_index: 26,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se guarda que un libro tiene varias etiquetas y al revés?",
                options: &[
                    "Con una lista de etiquetas en el libro",
                    "Con una tabla intermedia",
                    "Con `etiqueta1`, `etiqueta2` y `etiqueta3`",
                ],
                correct_index: 1,
                explanation: "Cada fila une un libro con una etiqueta.",
            },
            QuestionSeed {
                prompt: "¿Dónde es peligroso `ON DELETE CASCADE`?",
                options: &[
                    "De pedido a sus líneas",
                    "De cliente a pedidos",
                    "De libro a sus etiquetas",
                ],
                correct_index: 1,
                explanation: "Borrar un cliente eliminaría su historial de ventas.",
            },
            QuestionSeed {
                prompt: "¿Qué convierte una clave foránea en una relación uno a uno?",
                options: &[
                    "Que sea `NOT NULL`",
                    "Que además sea `UNIQUE`",
                    "Que tenga un índice",
                ],
                correct_index: 1,
                explanation: "Así cada padre tiene como mucho un hijo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-normalizacion",
        title: "Normalización",
        summary: "Evitar datos repetidos y contradictorios.",
        content_md: r#"# Normalización

Evitar datos repetidos y contradictorios.

## Conceptos

- **normalizar**: guardar cada hecho en un solo sitio.
- **redundancia**: el mismo hecho repetido, que puede contradecirse.
- **primera forma normal**: un solo valor por celda.
- **tercera forma normal**: cada columna depende solo de la clave.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "normalizar",
            "redundancia",
            "primera forma normal",
            "tercera forma normal",
        ],
        order_index: 27,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué incumple una columna con `rojo, verde, azul`?",
                options: &["La segunda", "La primera forma normal", "La tercera"],
                correct_index: 1,
                explanation: "Es una lista: no se puede buscar ni relacionar bien.",
            },
            QuestionSeed {
                prompt: "`lineas.precio` y `productos.precio`, ¿son redundantes?",
                options: &[
                    "Sí, sobra el de `lineas`",
                    "No: uno es el precio de entonces y otro, el actual",
                    "Sí, sobra el de `productos`",
                ],
                correct_index: 1,
                explanation: "Son hechos distintos. Sin el primero, subir un precio cambiaría facturas antiguas.",
            },
            QuestionSeed {
                prompt: "¿Cuándo tiene sentido desnormalizar?",
                options: &[
                    "Ante un problema de rendimiento medido",
                    "Desde el principio",
                    "Para escribir menos `JOIN`",
                ],
                correct_index: 0,
                explanation: "A cambio hay que mantener la copia al día.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-cambios",
        title: "Cambiar la estructura",
        summary: "ALTER TABLE y migraciones.",
        content_md: r#"# Cambiar la estructura

ALTER TABLE y migraciones.

## Conceptos

- **ALTER TABLE**: cambia una tabla que ya existe.
- **migración**: archivo numerado con un cambio de la estructura.
- **ampliar y reducir**: cambiar por partes para no romper la versión anterior.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ALTER TABLE", "migración", "ampliar y reducir"],
        order_index: 28,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Añadir una columna `NOT NULL` a una tabla con filas exige…",
                options: &[
                    "Un valor por defecto",
                    "Borrar las filas",
                    "Crear un índice",
                ],
                correct_index: 0,
                explanation: "Las filas que ya existen deben tener algún valor.",
            },
            QuestionSeed {
                prompt: "Una migración ya aplicada tenía un error. ¿Qué se hace?",
                options: &["Editarla", "Escribir otra que lo corrija", "Borrarla"],
                correct_index: 1,
                explanation: "Las bases de datos que ya la aplicaron no volverían a ejecutarla.",
            },
            QuestionSeed {
                prompt: "¿Cómo se renombra una columna sin parar el servicio?",
                options: &[
                    "Con un solo `RENAME`",
                    "Con `DROP` y `ADD`",
                    "Añadir la nueva, copiar, cambiar y borrar la antigua",
                ],
                correct_index: 2,
                explanation: "Durante el despliegue conviven las dos versiones de la aplicación.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-vistas",
        title: "Vistas y disparadores",
        summary: "Consultas con nombre y reacciones automáticas.",
        content_md: r#"# Vistas y disparadores

Consultas con nombre y reacciones automáticas.

## Conceptos

- **vista**: consulta con nombre; no guarda datos.
- **vista materializada**: guarda el resultado y hay que actualizarla.
- **disparador**: SQL que se ejecuta solo cuando cambia una tabla.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["vista", "vista materializada", "disparador"],
        order_index: 29,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Se cambia un dato de la tabla. ¿Qué muestra la vista?",
                options: &[
                    "El dato nuevo",
                    "El antiguo, hasta actualizarla",
                    "Un error",
                ],
                correct_index: 0,
                explanation: "Se calcula cada vez. La que queda anticuada es la materializada.",
            },
            QuestionSeed {
                prompt: "En un disparador de `UPDATE`, ¿qué es `OLD`?",
                options: &[
                    "La primera fila de la tabla",
                    "La fila antes del cambio",
                    "La versión anterior de la tabla",
                ],
                correct_index: 1,
                explanation: "`NEW` es la fila después del cambio.",
            },
            QuestionSeed {
                prompt: "¿Para qué va bien un disparador?",
                options: &[
                    "Para comprobar que un número es positivo",
                    "Para enviar correos",
                    "Para guardar un historial de cambios",
                ],
                correct_index: 2,
                explanation: "Lo segundo es trabajo de `CHECK`, y lo tercero, de la aplicación.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-transacciones",
        title: "Transacciones",
        summary: "Todo o nada.",
        content_md: r#"# Transacciones

Todo o nada.

## Conceptos

- **transacción**: grupo de cambios que se cumplen todos o ninguno.
- **COMMIT**: confirma los cambios.
- **ROLLBACK**: descarta los cambios.
- **ACID**: atomicidad, consistencia, aislamiento y durabilidad.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["transacción", "COMMIT", "ROLLBACK", "ACID"],
        order_index: 30,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "El programa se cae después de `BEGIN` y dos `UPDATE`. ¿Qué queda?",
                options: &["El primer cambio", "Ningún cambio", "Los dos cambios"],
                correct_index: 1,
                explanation: "Sin `COMMIT` no se ha confirmado nada.",
            },
            QuestionSeed {
                prompt: "¿Qué garantiza la durabilidad?",
                options: &[
                    "Que lo confirmado sobrevive a un corte",
                    "Que los datos no caducan",
                    "Que hay copia de seguridad",
                ],
                correct_index: 0,
                explanation: "Una transacción confirmada no se pierde al apagarse el equipo.",
            },
            QuestionSeed {
                prompt: "¿Qué conviene dejar fuera de una transacción?",
                options: &[
                    "Descontar el stock",
                    "Insertar las líneas",
                    "Enviar un correo",
                ],
                correct_index: 2,
                explanation: "No se puede deshacer, y alarga la transacción.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-concurrencia",
        title: "Concurrencia y aislamiento",
        summary: "Varios cambios a la vez sin pisarse.",
        content_md: r#"# Concurrencia y aislamiento

Varios cambios a la vez sin pisarse.

## Conceptos

- **actualización perdida**: dos programas leen el mismo valor y uno pisa al otro.
- **bloqueo optimista**: comprobar una versión al guardar en lugar de bloquear.
- **aislamiento**: qué ve una transacción de las demás.
- **interbloqueo**: dos transacciones se esperan la una a la otra.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "actualización perdida",
            "bloqueo optimista",
            "aislamiento",
            "interbloqueo",
        ],
        order_index: 31,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es la forma más simple de descontar stock sin pisar a otro?",
                options: &[
                    "Leer el stock, restar y guardarlo",
                    "Bloquear la base de datos",
                    "`SET stock = stock - 1`",
                ],
                correct_index: 2,
                explanation: "El cálculo se hace en la base de datos, con el valor actual.",
            },
            QuestionSeed {
                prompt: "¿Cómo se evitan los interbloqueos?",
                options: &[
                    "Con transacciones más largas",
                    "Tocando las filas siempre en el mismo orden",
                    "Quitando los índices",
                ],
                correct_index: 1,
                explanation: "Si todos empiezan por la misma fila, nadie forma un círculo.",
            },
            QuestionSeed {
                prompt: "Una transacción `SERIALIZABLE` falla por conflicto. ¿Qué se hace?",
                options: &["Repetirla", "Ignorar el error", "Quitar el `COMMIT`"],
                correct_index: 0,
                explanation: "Es lo esperado en ese nivel: el programa debe reintentarla.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-indices",
        title: "Índices",
        summary: "Encontrar filas sin recorrer la tabla.",
        content_md: r#"# Índices

Encontrar filas sin recorrer la tabla.

## Conceptos

- **índice**: copia ordenada de columnas que evita recorrer la tabla.
- **índice compuesto**: índice de varias columnas; el orden importa.
- **índice parcial**: solo contiene las filas que cumplen una condición.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["índice", "índice compuesto", "índice parcial"],
        order_index: 32,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Un índice `(estado, fecha)` no ayuda a buscar por…",
                options: &["Solo `estado`", "Solo `fecha`", "`estado` y `fecha`"],
                correct_index: 1,
                explanation: "Falta la primera columna, como buscar por nombre en una guía ordenada por apellido.",
            },
            QuestionSeed {
                prompt: "¿Qué precio tiene un índice?",
                options: &[
                    "Las consultas pierden precisión",
                    "Bloquea la tabla",
                    "Escribir es más lento y ocupa espacio",
                ],
                correct_index: 2,
                explanation: "Hay que actualizarlo con cada cambio.",
            },
            QuestionSeed {
                prompt: "¿Qué columnas suelen necesitarlo y no lo tienen?",
                options: &[
                    "Las claves foráneas",
                    "Las claves primarias",
                    "Las que son `UNIQUE`",
                ],
                correct_index: 0,
                explanation: "PostgreSQL y SQLite no lo crean solos para ellas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-planes",
        title: "Planes de ejecución",
        summary: "Averiguar por qué una consulta es lenta.",
        content_md: r#"# Planes de ejecución

Averiguar por qué una consulta es lenta.

## Conceptos

- **plan de ejecución**: pasos que sigue el motor para resolver una consulta.
- **SCAN**: recorre toda la tabla.
- **SEARCH**: va directamente a las filas con un índice.
- **N+1**: una consulta más otra por cada fila, dentro de un bucle.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["plan de ejecución", "SCAN", "SEARCH", "N+1"],
        order_index: 33,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo es normal un `SCAN`?",
                options: &[
                    "Nunca",
                    "Si la tabla es pequeña o se necesitan casi todas las filas",
                    "Solo con índices",
                ],
                correct_index: 1,
                explanation: "Usar un índice para leerlo todo sería más lento.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `EXPLAIN ANALYZE` con un `DELETE` en PostgreSQL?",
                options: &[
                    "Borra las filas de verdad",
                    "Solo muestra el plan",
                    "Da un error",
                ],
                correct_index: 0,
                explanation: "Ejecuta la sentencia. Se protege con `BEGIN` y `ROLLBACK`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se arregla un N+1?",
                options: &[
                    "Con un índice en cada columna",
                    "Con `LIMIT 1`",
                    "Con un `JOIN` o cargando todo de una vez",
                ],
                correct_index: 2,
                explanation: "El problema es el número de viajes, no lo que tarda cada consulta.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-json",
        title: "JSON",
        summary: "Leer, desplegar y crear documentos.",
        content_md: r#"# JSON

Leer, desplegar y crear documentos.

## Conceptos

- **->>**: extrae un valor de un JSON como dato de SQL.
- **json_each**: convierte los elementos de una lista en filas.
- **jsonb**: tipo JSON binario de PostgreSQL, que admite índices.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["->>", "json_each", "jsonb"],
        order_index: 34,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué diferencia hay entre `->` y `->>`?",
                options: &[
                    "El segundo busca en listas",
                    "Ninguna",
                    "El primero devuelve JSON y el segundo, el valor",
                ],
                correct_index: 2,
                explanation: "Con `->`, un texto conserva sus comillas y la comparación falla.",
            },
            QuestionSeed {
                prompt: "¿Qué dato merece una columna y no JSON?",
                options: &[
                    "El que tienen todas las filas y se filtra a menudo",
                    "El que varía de un producto a otro",
                    "El que nunca se consulta",
                ],
                correct_index: 0,
                explanation: "Una columna tiene tipo, restricciones y clave foránea.",
            },
            QuestionSeed {
                prompt: "¿Qué devuelve `datos ->> 'peso'` si no existe esa clave?",
                options: &["Un texto vacío", "`NULL`", "Un error"],
                correct_index: 1,
                explanation: "Una clave que falta no es un error.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-seguridad",
        title: "Seguridad",
        summary: "Inyección, permisos y copias.",
        content_md: r#"# Seguridad

Inyección, permisos y copias.

## Conceptos

- **inyección SQL**: texto del usuario que se ejecuta como parte de la consulta.
- **parámetro**: valor que viaja separado de la consulta.
- **mínimo privilegio**: dar solo los permisos necesarios.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["inyección SQL", "parámetro", "mínimo privilegio"],
        order_index: 35,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se evita la inyección SQL?",
                options: &[
                    "Con parámetros",
                    "Escapando las comillas a mano",
                    "Ocultando los errores",
                ],
                correct_index: 0,
                explanation: "El valor nunca se interpreta como SQL.",
            },
            QuestionSeed {
                prompt: "El usuario elige la columna para ordenar. ¿Qué se hace?",
                options: &[
                    "Pasarla como parámetro",
                    "Concatenarla tal cual",
                    "Compararla con una lista de nombres permitidos",
                ],
                correct_index: 2,
                explanation: "Los nombres de columnas no pueden ser parámetros.",
            },
            QuestionSeed {
                prompt: "¿Por qué una réplica no es una copia de seguridad?",
                options: &[
                    "También repite los borrados",
                    "Es más lenta",
                    "No guarda los índices",
                ],
                correct_index: 0,
                explanation: "Un `DELETE` por error llega a la réplica al instante.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-motores",
        title: "De SQLite a PostgreSQL y MySQL",
        summary: "Qué cambia de un motor a otro.",
        content_md: r#"# De SQLite a PostgreSQL y MySQL

Qué cambia de un motor a otro.

## Conceptos

- **dialecto**: variante de SQL de cada motor.
- **cliente y servidor**: el motor es un programa aparte al que se conectan otros.
- **tipado estricto**: el motor rechaza valores de otro tipo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["dialecto", "cliente y servidor", "tipado estricto"],
        order_index: 36,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo es SQLite una buena opción?",
                options: &[
                    "Para varios servidores escribiendo a la vez",
                    "Para dar permisos distintos a cada usuario",
                    "Para una aplicación de escritorio o móvil",
                ],
                correct_index: 2,
                explanation: "Es un archivo que usa un solo equipo, con una escritura a la vez.",
            },
            QuestionSeed {
                prompt: "¿Qué suele fallar al pasar de SQLite a PostgreSQL?",
                options: &[
                    "Los `JOIN`",
                    "Columnas que no están en el `GROUP BY`",
                    "Las claves primarias",
                ],
                correct_index: 1,
                explanation: "SQLite las acepta y PostgreSQL, no.",
            },
            QuestionSeed {
                prompt: "¿Cómo se unen dos textos en MySQL?",
                options: &["Con `concat()`", "Con `||`", "Con `+`"],
                correct_index: 0,
                explanation: "Por defecto, `||` significa «o» en MySQL.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-informe",
        title: "Informe de ventas",
        summary: "De la pregunta a unas cifras que cuadran.",
        content_md: r#"# Informe de ventas

De la pregunta a unas cifras que cuadran.

## Conceptos

- **métrica**: cifra con una definición escrita, igual en todos los informes.
- **cuadrar**: comprobar que las partes suman el total.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["métrica", "cuadrar"],
        order_index: 37,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se decide antes de escribir la consulta?",
                options: &[
                    "Qué significa exactamente cada cifra",
                    "Qué índices crear",
                    "El color de la tabla",
                ],
                correct_index: 0,
                explanation: "«Ventas» puede incluir o no cancelados, impuestos o envíos.",
            },
            QuestionSeed {
                prompt: "El total por meses no coincide con el general. ¿Qué se sospecha primero?",
                options: &[
                    "Un `JOIN` que pierde o multiplica filas",
                    "Un error del motor",
                    "El `ORDER BY`",
                ],
                correct_index: 0,
                explanation: "Se comprueba el número de filas en cada paso.",
            },
            QuestionSeed {
                prompt: "¿Por qué se cuentan los pedidos con `DISTINCT` en la vista de ventas?",
                options: &[
                    "Hay pedidos repetidos en la tabla",
                    "Para ignorar los nulos",
                    "Cada pedido tiene varias líneas",
                ],
                correct_index: 2,
                explanation: "Cada fila de la vista es una línea.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "sql-proyecto",
        title: "Diseñar una biblioteca",
        summary: "De los requisitos al esquema y sus consultas.",
        content_md: r#"# Diseñar una biblioteca

De los requisitos al esquema y sus consultas.

## Conceptos

- **requisito**: lo que el sistema debe permitir o impedir.
- **entidad**: cosa de la que se guardan datos; suele acabar en tabla.
- **índice único parcial**: garantiza un solo caso activo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["requisito", "entidad", "índice único parcial"],
        order_index: 38,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Un socio puede llevarse muchos ejemplares, y un ejemplar pasa por muchos socios» es…",
                options: &[
                    "Uno a muchos",
                    "Muchos a muchos, con una tabla `prestamos`",
                    "Uno a uno",
                ],
                correct_index: 1,
                explanation: "La tabla intermedia guarda además las fechas.",
            },
            QuestionSeed {
                prompt: "¿Cómo se impide prestar dos veces un ejemplar sin devolver?",
                options: &[
                    "Con un índice único solo para los no devueltos",
                    "Con `UNIQUE (ejemplar_id)`",
                    "Con una clave foránea",
                ],
                correct_index: 0,
                explanation: "El `UNIQUE` normal impediría volver a prestarlo después de devolverlo.",
            },
            QuestionSeed {
                prompt: "¿Por qué separar libro y ejemplar?",
                options: &[
                    "Para usar menos espacio",
                    "Porque lo exige la primera forma normal",
                    "Hay varias copias físicas del mismo libro",
                ],
                correct_index: 2,
                explanation: "El título es del libro; quien se presta es la copia.",
            },
        ],
    },
];
