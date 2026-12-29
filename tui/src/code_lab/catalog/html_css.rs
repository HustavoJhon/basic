//! Ejercicios de HTML y CSS.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.
//!
//! Cada caso es una expresión de JavaScript que se evalúa en la página; véase
//! `runners/web.rs`. Todos son visibles: su nombre dice qué se comprueba.

use crate::code_lab::catalog::{CatalogSeed, ExerciseSeed, LanguageSeed, PathSeed, case, example};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "html-css-practica";

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-primera-pagina",
        title: "Tu primera página",
        difficulty: Difficulty::Easy,
        topic: "estructura",
        level: 1,
        concepts: &["doctype", "title", "h1", "p"],
        description_md: "Completa la página: el título de la pestaña es `Mi página`, y en el cuerpo hay un encabezado `h1` con `Hola` y un párrafo con cualquier texto.",
        examples: &[example("document.title", "Mi página")],
        constraints: &[],
        hints: &[
            "`title` va dentro de `head` y no se ve en la página.",
            "Lo visible va dentro de `body`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <!-- TODO: añade el título -->
</head>
<body>
  <!-- TODO: añade el encabezado y el párrafo -->
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Mi página</title>
</head>
<body>
  <h1>Hola</h1>
  <p>Esta es mi primera página.</p>
</body>
</html>
"#,
        test_cases: &[
            case("título", "document.title", "Mi página\n", true),
            case(
                "encabezado",
                r#"$("body > h1").textContent.trim()"#,
                "Hola\n",
                true,
            ),
            case(
                "párrafo con texto",
                r#"$("body > p").textContent.trim() !== """#,
                "true\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-idioma-y-anidado",
        title: "Idioma y anidado",
        difficulty: Difficulty::Medium,
        topic: "estructura",
        level: 2,
        concepts: &["lang", "atributos", "anidado"],
        description_md: "Indica que la página está en español y corrige el anidado: `strong` debe quedar dentro del párrafo, y el párrafo, dentro de `main`.",
        examples: &[example("document.documentElement.lang", "es")],
        constraints: &[],
        hints: &[
            r#"El idioma va en `<html lang="…">`."#,
            "Se cierra primero lo último que se abrió.",
        ],
        starter_code: r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <title>Anidado</title>
</head>
<body>
  <main></main>
  <p>Un texto </p><strong>importante</strong>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Anidado</title>
</head>
<body>
  <main>
    <p>Un texto <strong>importante</strong></p>
  </main>
</body>
</html>
"#,
        test_cases: &[
            case("idioma", "document.documentElement.lang", "es\n", true),
            case("anidado", r#"$$("main > p > strong").length"#, "1\n", true),
            case(
                "texto",
                r#"$("main > p").textContent.trim()"#,
                "Un texto importante\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-receta",
        title: "Encabezados en orden",
        difficulty: Difficulty::Easy,
        topic: "texto",
        level: 1,
        concepts: &["h1", "h2", "p"],
        description_md: "Marca el documento: `Pan casero` es el título y `Ingredientes` y `Pasos`, sus dos secciones. Los demás textos son párrafos.",
        examples: &[example(
            r#"$$("h1").map(h => h.textContent.trim()).join()"#,
            "Pan casero",
        )],
        constraints: &[],
        hints: &[
            "Solo un `h1`; las secciones son `h2`.",
            "El nivel indica la jerarquía, no el tamaño.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Receta</title>
</head>
<body>
  Pan casero
  Ingredientes
  Harina, agua y sal.
  Pasos
  Mezclar y hornear.
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Receta</title>
</head>
<body>
  <h1>Pan casero</h1>
  <h2>Ingredientes</h2>
  <p>Harina, agua y sal.</p>
  <h2>Pasos</h2>
  <p>Mezclar y hornear.</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "título",
                r#"$$("h1").map(h => h.textContent.trim()).join()"#,
                "Pan casero\n",
                true,
            ),
            case(
                "secciones",
                r#"$$("h2").map(h => h.textContent.trim()).join()"#,
                "Ingredientes,Pasos\n",
                true,
            ),
            case("párrafos", r#"$$("p").length"#, "2\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-enfasis",
        title: "Texto con significado",
        difficulty: Difficulty::Medium,
        topic: "texto",
        level: 2,
        concepts: &["strong", "em", "code", "time"],
        description_md: "Marca `No apagues` como importante, `todavía` con énfasis, `git push` como código y la fecha con `time` y su valor `2026-05-01`.",
        examples: &[example(r#"$("p strong").textContent"#, "No apagues")],
        constraints: &[],
        hints: &[
            "`strong` es importancia y `em`, énfasis al leer.",
            "`time` lleva la fecha para máquinas en `datetime`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Aviso</title>
</head>
<body>
  <p>No apagues el servidor todavía. Ejecuta git push antes del 1 de mayo.</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Aviso</title>
</head>
<body>
  <p>
    <strong>No apagues</strong> el servidor <em>todavía</em>. Ejecuta
    <code>git push</code> antes del <time datetime="2026-05-01">1 de mayo</time>.
  </p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "importante",
                r#"$("p strong").textContent"#,
                "No apagues\n",
                true,
            ),
            case("énfasis", r#"$("p em").textContent"#, "todavía\n", true),
            case("código", r#"$("p code").textContent"#, "git push\n", true),
            case("fecha", r#"$("p time").dateTime"#, "2026-05-01\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-enlaces",
        title: "Enlaces de un menú",
        difficulty: Difficulty::Easy,
        topic: "enlaces",
        level: 1,
        concepts: &["a", "href", "rutas relativas"],
        description_md: "Convierte los tres textos en enlaces: `Inicio` a `index.html`, `Blog` a `blog/index.html` y `Contacto` a la sección `contacto` de esta página.",
        examples: &[example(
            r#"$$("a").map(a => a.textContent.trim()).join()"#,
            "Inicio,Blog,Contacto",
        )],
        constraints: &[],
        hints: &[
            "Una ruta relativa empieza sin barra ni dominio.",
            "A una sección se llega con `#` y su `id`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Menú</title>
</head>
<body>
  <p>Inicio Blog Contacto</p>
  <h2 id="contacto">Contacto</h2>
</body>
</html>
"#,
        reference_solution: r##"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Menú</title>
</head>
<body>
  <p>
    <a href="index.html">Inicio</a>
    <a href="blog/index.html">Blog</a>
    <a href="#contacto">Contacto</a>
  </p>
  <h2 id="contacto">Contacto</h2>
</body>
</html>
"##,
        test_cases: &[
            case(
                "textos",
                r#"$$("a").map(a => a.textContent.trim()).join()"#,
                "Inicio,Blog,Contacto\n",
                true,
            ),
            case(
                "destinos",
                r#"$$("a").map(a => a.getAttribute("href")).join()"#,
                "index.html,blog/index.html,#contacto\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-enlace-externo",
        title: "Correo y pestaña nueva",
        difficulty: Difficulty::Medium,
        topic: "enlaces",
        level: 2,
        concepts: &["mailto", "target", "rel"],
        description_md: r#"El enlace al manual debe abrirse en otra pestaña, con `rel="noopener"`. El correo debe abrir un mensaje para `hola@ejemplo.com`. Cambia también `aquí` por un texto que diga a dónde lleva: `Manual de HTML`."#,
        examples: &[example(r#"$("a[href^=https]").target"#, "_blank")],
        constraints: &[],
        hints: &[
            r#"`target="_blank"` abre otra pestaña."#,
            "El destino de un correo empieza por `mailto:`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Enlaces</title>
</head>
<body>
  <p>Pulsa <a href="https://ejemplo.com/html">aquí</a>.</p>
  <p>hola@ejemplo.com</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Enlaces</title>
</head>
<body>
  <p><a href="https://ejemplo.com/html" target="_blank" rel="noopener">Manual de HTML</a></p>
  <p><a href="mailto:hola@ejemplo.com">hola@ejemplo.com</a></p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "pestaña nueva",
                r#"$("a[href^=https]").target"#,
                "_blank\n",
                true,
            ),
            case(
                "rel",
                r#"$("a[href^=https]").relList.contains("noopener")"#,
                "true\n",
                true,
            ),
            case(
                "texto claro",
                r#"$("a[href^=https]").textContent.trim()"#,
                "Manual de HTML\n",
                true,
            ),
            case(
                "correo",
                r#"$$("a[href='mailto:hola@ejemplo.com']").length"#,
                "1\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-imagen",
        title: "Una imagen completa",
        difficulty: Difficulty::Easy,
        topic: "imágenes",
        level: 1,
        concepts: &["img", "alt", "width", "height"],
        description_md: "Añade la imagen `gato.jpg`, con el texto alternativo `Gato dormido en un sofá` y un tamaño de 400 por 300.",
        examples: &[example(r#"$("img").getAttribute("src")"#, "gato.jpg")],
        constraints: &[],
        hints: &[
            "`width` y `height` van sin unidades y reservan el espacio.",
            "`img` no lleva etiqueta de cierre.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Imagen</title>
</head>
<body>
  <!-- TODO: añade la imagen -->
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Imagen</title>
</head>
<body>
  <img src="gato.jpg" alt="Gato dormido en un sofá" width="400" height="300">
</body>
</html>
"#,
        test_cases: &[
            case(
                "archivo",
                r#"$("img").getAttribute("src")"#,
                "gato.jpg\n",
                true,
            ),
            case(
                "texto alternativo",
                r#"$("img").alt"#,
                "Gato dormido en un sofá\n",
                true,
            ),
            case(
                "tamaño",
                r#"$("img").getAttribute("width") + "x" + $("img").getAttribute("height")"#,
                "400x300\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-figura",
        title: "Figura con pie",
        difficulty: Difficulty::Medium,
        topic: "imágenes",
        level: 2,
        concepts: &["figure", "figcaption", "loading"],
        description_md: "Agrupa la imagen y su texto en una figura con pie, y haz que la imagen se cargue solo al acercarse a ella. El adorno `linea.svg` no aporta información: déjale el texto alternativo vacío.",
        examples: &[example(
            r#"$$("figure > img[src='ventas.png']").length"#,
            "1",
        )],
        constraints: &[],
        hints: &[
            "`figcaption` va dentro de `figure`.",
            r#"`loading="lazy"` retrasa la carga. `alt=""` no es lo mismo que no poner `alt`."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Figura</title>
</head>
<body>
  <img src="linea.svg">
  <img src="ventas.png" alt="Las ventas se duplican de enero a junio">
  <p>Ventas de 2026</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Figura</title>
</head>
<body>
  <img src="linea.svg" alt="">
  <figure>
    <img src="ventas.png" alt="Las ventas se duplican de enero a junio" loading="lazy">
    <figcaption>Ventas de 2026</figcaption>
  </figure>
</body>
</html>
"#,
        test_cases: &[
            case(
                "figura",
                r#"$$("figure > img[src='ventas.png']").length"#,
                "1\n",
                true,
            ),
            case(
                "pie",
                r#"$("figure > figcaption").textContent.trim()"#,
                "Ventas de 2026\n",
                true,
            ),
            case(
                "carga",
                r#"$("img[src='ventas.png']").loading"#,
                "lazy\n",
                true,
            ),
            case(
                "adorno",
                r#"$("img[src='linea.svg']").getAttribute("alt") === """#,
                "true\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-listas",
        title: "La lista adecuada",
        difficulty: Difficulty::Easy,
        topic: "listas",
        level: 1,
        concepts: &["ul", "ol", "li"],
        description_md: "La compra no tiene orden; los pasos, sí. Convierte cada bloque en su tipo de lista, con un elemento por línea.",
        examples: &[example(
            r#"$$("ul > li").map(li => li.textContent.trim()).join()"#,
            "Pan,Leche,Huevos",
        )],
        constraints: &[],
        hints: &[
            "`ul` para la compra y `ol` para los pasos.",
            "Dentro de una lista solo va `li`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Listas</title>
</head>
<body>
  <h2>Compra</h2>
  <p>Pan<br>Leche<br>Huevos</p>
  <h2>Pasos</h2>
  <p>1. Batir<br>2. Freír</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Listas</title>
</head>
<body>
  <h2>Compra</h2>
  <ul>
    <li>Pan</li>
    <li>Leche</li>
    <li>Huevos</li>
  </ul>
  <h2>Pasos</h2>
  <ol>
    <li>Batir</li>
    <li>Freír</li>
  </ol>
</body>
</html>
"#,
        test_cases: &[
            case(
                "compra",
                r#"$$("ul > li").map(li => li.textContent.trim()).join()"#,
                "Pan,Leche,Huevos\n",
                true,
            ),
            case(
                "pasos",
                r#"$$("ol > li").map(li => li.textContent.trim()).join()"#,
                "Batir,Freír\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-lista-anidada",
        title: "Listas dentro de listas",
        difficulty: Difficulty::Medium,
        topic: "listas",
        level: 2,
        concepts: &["anidado", "dl", "dt", "dd"],
        description_md: "Haz que `HTML` y `CSS` sean una lista dentro de `Web`. Después, define `API` y `CLI` con una lista de descripciones.",
        examples: &[example(r#"$$("body > ul > li").length"#, "2")],
        constraints: &[],
        hints: &[
            "La lista interior va dentro del `li` de `Web`, antes de cerrarlo.",
            "`dl` contiene parejas de `dt` (término) y `dd` (descripción).",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Temas</title>
</head>
<body>
  <ul>
    <li>Web</li>
    <li>HTML</li>
    <li>CSS</li>
    <li>Datos</li>
  </ul>
  <p>API: contrato entre programas</p>
  <p>CLI: programa de terminal</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Temas</title>
</head>
<body>
  <ul>
    <li>
      Web
      <ul>
        <li>HTML</li>
        <li>CSS</li>
      </ul>
    </li>
    <li>Datos</li>
  </ul>
  <dl>
    <dt>API</dt>
    <dd>contrato entre programas</dd>
    <dt>CLI</dt>
    <dd>programa de terminal</dd>
  </dl>
</body>
</html>
"#,
        test_cases: &[
            case(
                "primer nivel",
                r#"$$("body > ul > li").length"#,
                "2\n",
                true,
            ),
            case(
                "dentro de Web",
                r#"$$("body > ul > li:first-child > ul > li").map(li => li.textContent.trim()).join()"#,
                "HTML,CSS\n",
                true,
            ),
            case(
                "términos",
                r#"$$("dl > dt").map(dt => dt.textContent.trim()).join()"#,
                "API,CLI\n",
                true,
            ),
            case("descripciones", r#"$$("dl > dt + dd").length"#, "2\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-tabla",
        title: "Una tabla de datos",
        difficulty: Difficulty::Easy,
        topic: "tablas",
        level: 1,
        concepts: &["table", "thead", "tbody", "th"],
        description_md: "Crea una tabla con las columnas `Ciudad` y `Grados` y las filas `Lima, 19` y `Quito, 14`. Separa la cabecera del cuerpo.",
        examples: &[example(
            r#"$$("thead th").map(c => c.textContent.trim()).join()"#,
            "Ciudad,Grados",
        )],
        constraints: &[],
        hints: &[
            "Las celdas de cabecera son `th` y las de datos, `td`.",
            "Cada `tr` es una fila.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Tabla</title>
</head>
<body>
  <p>Ciudad, Grados; Lima, 19; Quito, 14</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Tabla</title>
</head>
<body>
  <table>
    <thead>
      <tr><th>Ciudad</th><th>Grados</th></tr>
    </thead>
    <tbody>
      <tr><td>Lima</td><td>19</td></tr>
      <tr><td>Quito</td><td>14</td></tr>
    </tbody>
  </table>
</body>
</html>
"#,
        test_cases: &[
            case(
                "cabecera",
                r#"$$("thead th").map(c => c.textContent.trim()).join()"#,
                "Ciudad,Grados\n",
                true,
            ),
            case(
                "filas",
                r#"$$("tbody tr").map(f => [...f.cells].map(c => c.textContent.trim()).join(" ")).join()"#,
                "Lima 19,Quito 14\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-tabla-accesible",
        title: "Tabla con título y total",
        difficulty: Difficulty::Medium,
        topic: "tablas",
        level: 2,
        concepts: &["caption", "scope", "colspan"],
        description_md: "Añade el título `Gastos`, indica con `scope` que las cabeceras son de columna y crea un pie cuya celda `Total` ocupe dos columnas, seguida de `30`.",
        examples: &[example(
            r#"$("table > caption").textContent.trim()"#,
            "Gastos",
        )],
        constraints: &[],
        hints: &[
            "`caption` es el primer hijo de `table`.",
            r#"`colspan="2"` une dos columnas."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Gastos</title>
</head>
<body>
  <table>
    <!-- TODO: añade el título -->
    <thead>
      <tr><th>Día</th><th>Concepto</th><th>Euros</th></tr>
    </thead>
    <tbody>
      <tr><td>1</td><td>Luz</td><td>20</td></tr>
      <tr><td>2</td><td>Agua</td><td>10</td></tr>
    </tbody>
    <!-- TODO: añade el pie -->
  </table>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Gastos</title>
</head>
<body>
  <table>
    <caption>Gastos</caption>
    <thead>
      <tr><th scope="col">Día</th><th scope="col">Concepto</th><th scope="col">Euros</th></tr>
    </thead>
    <tbody>
      <tr><td>1</td><td>Luz</td><td>20</td></tr>
      <tr><td>2</td><td>Agua</td><td>10</td></tr>
    </tbody>
    <tfoot>
      <tr><td colspan="2">Total</td><td>30</td></tr>
    </tfoot>
  </table>
</body>
</html>
"#,
        test_cases: &[
            case(
                "título",
                r#"$("table > caption").textContent.trim()"#,
                "Gastos\n",
                true,
            ),
            case(
                "cabeceras",
                r#"$$("thead th").map(th => th.scope).join()"#,
                "col,col,col\n",
                true,
            ),
            case(
                "pie",
                r#"$$("tfoot tr > *").map(c => c.textContent.trim() + ":" + c.colSpan).join()"#,
                "Total:2,30:1\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-regiones",
        title: "Las regiones de la página",
        difficulty: Difficulty::Easy,
        topic: "semántica",
        level: 1,
        concepts: &["header", "nav", "main", "footer"],
        description_md: "Cambia cada `div` por el elemento que le corresponde: cabecera, navegación, contenido principal y pie.",
        examples: &[example(
            "[...document.body.children].map(e => e.localName).join()",
            "header,nav,main,footer",
        )],
        constraints: &[],
        hints: &[
            "Son `header`, `nav`, `main` y `footer`.",
            "No olvides cambiar también las etiquetas de cierre.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Regiones</title>
</head>
<body>
  <div>Mi sitio</div>
  <div><a href="/">Inicio</a></div>
  <div><h1>Bienvenida</h1></div>
  <div>© 2026</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Regiones</title>
</head>
<body>
  <header>Mi sitio</header>
  <nav><a href="/">Inicio</a></nav>
  <main><h1>Bienvenida</h1></main>
  <footer>© 2026</footer>
</body>
</html>
"#,
        test_cases: &[
            case(
                "regiones",
                "[...document.body.children].map(e => e.localName).join()",
                "header,nav,main,footer\n",
                true,
            ),
            case("sin div", r#"$$("div").length"#, "0\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-articulo",
        title: "Un artículo completo",
        difficulty: Difficulty::Medium,
        topic: "semántica",
        level: 2,
        concepts: &["article", "section", "aside"],
        description_md: "Dentro de `main`, crea un `article` con el `h1` y dos `section`, cada una con su `h2` y su párrafo. Los enlaces relacionados van en un `aside`, fuera del artículo.",
        examples: &[example(
            r#"$("main > article h1").textContent.trim()"#,
            "Café",
        )],
        constraints: &[],
        hints: &[
            "Un `article` se entiende por sí solo, aunque se saque de la página.",
            "Una `section` agrupa contenido bajo un encabezado.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Artículo</title>
</head>
<body>
  <main>
    <h1>Café</h1>
    <h2>Origen</h2>
    <p>Viene de Etiopía.</p>
    <h2>Preparación</h2>
    <p>Con agua a 93 °C.</p>
    <p>Relacionado: <a href="te.html">Té</a></p>
  </main>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Artículo</title>
</head>
<body>
  <main>
    <article>
      <h1>Café</h1>
      <section>
        <h2>Origen</h2>
        <p>Viene de Etiopía.</p>
      </section>
      <section>
        <h2>Preparación</h2>
        <p>Con agua a 93 °C.</p>
      </section>
    </article>
    <aside>Relacionado: <a href="te.html">Té</a></aside>
  </main>
</body>
</html>
"#,
        test_cases: &[
            case(
                "título",
                r#"$("main > article h1").textContent.trim()"#,
                "Café\n",
                true,
            ),
            case(
                "secciones",
                r#"$$("article > section").filter(s => s.querySelector("h2") && s.querySelector("p")).length"#,
                "2\n",
                true,
            ),
            case(
                "relacionados",
                r#"$$("aside a").length + " " + $$("article aside").length"#,
                "1 0\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-etiquetas",
        title: "Cada campo con su etiqueta",
        difficulty: Difficulty::Easy,
        topic: "formularios",
        level: 1,
        concepts: &["label", "for", "name", "type"],
        description_md: "Crea un formulario con un campo de texto `nombre`, un campo de correo `correo` y un botón de envío `Enviar`. Cada campo necesita su `label`.",
        examples: &[example(
            r#"$("form [name=nombre]").type + " " + $("form [name=correo]").type"#,
            "text email",
        )],
        constraints: &[],
        hints: &[
            "`for` en la etiqueta debe coincidir con el `id` del campo.",
            "Sin `name`, el valor del campo no se envía.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Contacto</title>
</head>
<body>
  <form>
    <!-- TODO: añade los campos y el botón -->
  </form>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Contacto</title>
</head>
<body>
  <form>
    <label for="nombre">Nombre</label>
    <input id="nombre" name="nombre" type="text">
    <label for="correo">Correo</label>
    <input id="correo" name="correo" type="email">
    <button type="submit">Enviar</button>
  </form>
</body>
</html>
"#,
        test_cases: &[
            case(
                "tipos",
                r#"$("form [name=nombre]").type + " " + $("form [name=correo]").type"#,
                "text email\n",
                true,
            ),
            case(
                "etiquetas",
                r#"["nombre", "correo"].map(n => $(`[name=${n}]`).labels.length).join()"#,
                "1,1\n",
                true,
            ),
            case(
                "botón",
                r#"$("form button").type + " " + $("form button").textContent.trim()"#,
                "submit Enviar\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-opciones",
        title: "Elegir entre opciones",
        difficulty: Difficulty::Medium,
        topic: "formularios",
        level: 2,
        concepts: &["radio", "fieldset", "legend", "select"],
        description_md: "Añade un grupo `Envío` con dos opciones, `normal` y `urgente`, de las que solo se pueda elegir una, con `normal` marcada. Después, una lista desplegable `pais` con los valores `pe`, `ec` y `mx`, y `ec` elegido.",
        examples: &[example(
            r#"$("fieldset > legend").textContent.trim()"#,
            "Envío",
        )],
        constraints: &[],
        hints: &[
            "Las opciones de un grupo `radio` comparten `name`: aquí, `envio`.",
            "`checked` marca un radio y `selected`, una opción.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Pedido</title>
</head>
<body>
  <form>
    <!-- TODO: añade el grupo y la lista -->
  </form>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Pedido</title>
</head>
<body>
  <form>
    <fieldset>
      <legend>Envío</legend>
      <label><input type="radio" name="envio" value="normal" checked> Normal</label>
      <label><input type="radio" name="envio" value="urgente"> Urgente</label>
    </fieldset>
    <label for="pais">País</label>
    <select id="pais" name="pais">
      <option value="pe">Perú</option>
      <option value="ec" selected>Ecuador</option>
      <option value="mx">México</option>
    </select>
  </form>
</body>
</html>
"#,
        test_cases: &[
            case(
                "grupo",
                r#"$("fieldset > legend").textContent.trim()"#,
                "Envío\n",
                true,
            ),
            case(
                "opciones",
                r#"$$("fieldset input[type=radio][name=envio]").map(r => r.value).join()"#,
                "normal,urgente\n",
                true,
            ),
            case(
                "lista",
                r#"[...$("select[name=pais]").options].map(o => o.value).join()"#,
                "pe,ec,mx\n",
                true,
            ),
            case(
                "lo que se envía",
                r#"[...new FormData($("form"))].map(p => p.join("=")).join("&")"#,
                "envio=normal&pais=ec\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-obligatorio",
        title: "Campos obligatorios",
        difficulty: Difficulty::Easy,
        topic: "validación",
        level: 1,
        concepts: &["required", "min", "max"],
        description_md: "El `usuario` es obligatorio y la `edad` es un número entre 18 y 99. Usa solo atributos.",
        examples: &[example(r#"$("[name=usuario]").checkValidity()"#, "false")],
        constraints: &[],
        hints: &[
            "`required` impide enviar el campo vacío.",
            r#"`min` y `max` solo funcionan en campos como `type="number"`."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Registro</title>
</head>
<body>
  <form>
    <label>Usuario <input name="usuario"></label>
    <label>Edad <input name="edad"></label>
    <button>Crear</button>
  </form>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Registro</title>
</head>
<body>
  <form>
    <label>Usuario <input name="usuario" required></label>
    <label>Edad <input name="edad" type="number" min="18" max="99"></label>
    <button>Crear</button>
  </form>
</body>
</html>
"#,
        test_cases: &[
            case(
                "usuario vacío",
                r#"$("[name=usuario]").checkValidity()"#,
                "false\n",
                true,
            ),
            case(
                "edades 17, 18, 99 y 100",
                r#"[17, 18, 99, 100].map(n => { $("[name=edad]").value = n; return $("[name=edad]").checkValidity(); }).join()"#,
                "false,true,true,false\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-patron",
        title: "Un formato concreto",
        difficulty: Difficulty::Medium,
        topic: "validación",
        level: 2,
        concepts: &["pattern", "minlength", "autocomplete"],
        description_md: "El `codigo` son dos letras mayúsculas, un guion y tres cifras, como `AB-123`, y es obligatorio. La `clave` es una contraseña nueva de 8 caracteres o más: indícalo también a los gestores de contraseñas.",
        examples: &[example(
            r#"["AB-123", "ab-123", "AB-1234", ""].map(v => { $("[name=codigo]").value = v; return $("[name=codigo]").checkValidity(); }).join()"#,
            "true,false,false,false",
        )],
        constraints: &[],
        hints: &[
            r#"`pattern` usa expresiones regulares y compara el valor completo: `[A-Z]{2}-\d{3}`."#,
            "El autocompletado de una contraseña nueva es `new-password`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Alta</title>
</head>
<body>
  <form>
    <label>Código <input name="codigo"></label>
    <label>Clave <input name="clave"></label>
    <button>Crear</button>
  </form>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Alta</title>
</head>
<body>
  <form>
    <label>Código <input name="codigo" required pattern="[A-Z]{2}-\d{3}" title="Como AB-123"></label>
    <label>
      Clave
      <input name="clave" type="password" minlength="8" autocomplete="new-password">
    </label>
    <button>Crear</button>
  </form>
</body>
</html>
"#,
        test_cases: &[
            case(
                "códigos",
                r#"["AB-123", "ab-123", "AB-1234", ""].map(v => { $("[name=codigo]").value = v; return $("[name=codigo]").checkValidity(); }).join()"#,
                "true,false,false,false\n",
                true,
            ),
            case(
                "clave oculta",
                r#"$("[name=clave]").type"#,
                "password\n",
                true,
            ),
            case("longitud", r#"$("[name=clave]").minLength"#, "8\n", true),
            case(
                "gestores",
                r#"$("[name=clave]").autocomplete"#,
                "new-password\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-video",
        title: "Un vídeo con controles",
        difficulty: Difficulty::Easy,
        topic: "multimedia",
        level: 1,
        concepts: &["video", "controls", "poster"],
        description_md: "Añade el vídeo `demo.mp4`, con controles, la portada `demo.jpg` y sin cargarlo entero de antemano: solo sus metadatos.",
        examples: &[example(
            r#"$("video").getAttribute("src") ?? $("video source").getAttribute("src")"#,
            "demo.mp4",
        )],
        constraints: &[],
        hints: &[
            "Sin `controls` no aparece el botón de reproducir.",
            r#"`preload="metadata"` descarga solo lo básico."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Vídeo</title>
</head>
<body>
  <!-- TODO: añade el vídeo -->
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Vídeo</title>
</head>
<body>
  <video src="demo.mp4" poster="demo.jpg" controls preload="metadata"></video>
</body>
</html>
"#,
        test_cases: &[
            case(
                "archivo",
                r#"$("video").getAttribute("src") ?? $("video source").getAttribute("src")"#,
                "demo.mp4\n",
                true,
            ),
            case("controles", r#"$("video").controls"#, "true\n", true),
            case(
                "portada",
                r#"$("video").getAttribute("poster")"#,
                "demo.jpg\n",
                true,
            ),
            case("precarga", r#"$("video").preload"#, "metadata\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-subtitulos",
        title: "Formatos y subtítulos",
        difficulty: Difficulty::Medium,
        topic: "multimedia",
        level: 2,
        concepts: &["source", "track", "iframe"],
        description_md: "Ofrece el vídeo en `charla.webm` y, si no se admite, en `charla.mp4`, cada uno con su tipo. Añade los subtítulos `charla.vtt` en español, activos por defecto. Pon también título `Mapa` al `iframe`.",
        examples: &[example(
            r#"$$("video > source").map(s => s.getAttribute("src") + " " + s.type).join()"#,
            "charla.webm video/webm,charla.mp4 video/mp4",
        )],
        constraints: &[],
        hints: &[
            "El navegador usa la primera `source` que entiende.",
            "`track` necesita `kind`, `src`, `srclang` y `label`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Charla</title>
</head>
<body>
  <video controls>
    <!-- TODO: añade los formatos y los subtítulos -->
  </video>
  <iframe srcdoc="Mapa"></iframe>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Charla</title>
</head>
<body>
  <video controls>
    <source src="charla.webm" type="video/webm">
    <source src="charla.mp4" type="video/mp4">
    <track kind="subtitles" src="charla.vtt" srclang="es" label="Español" default>
  </video>
  <iframe srcdoc="Mapa" title="Mapa"></iframe>
</body>
</html>
"#,
        test_cases: &[
            case(
                "formatos",
                r#"$$("video > source").map(s => s.getAttribute("src") + " " + s.type).join()"#,
                "charla.webm video/webm,charla.mp4 video/mp4\n",
                true,
            ),
            case(
                "subtítulos",
                r#"["kind", "src", "srclang"].map(a => $("video > track").getAttribute(a)).join(" ")"#,
                "subtitles charla.vtt es\n",
                true,
            ),
            case("activos", r#"$("video > track").default"#, "true\n", true),
            case("título del marco", r#"$("iframe").title"#, "Mapa\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-boton-de-verdad",
        title: "Un botón de verdad",
        difficulty: Difficulty::Easy,
        topic: "accesibilidad",
        level: 1,
        concepts: &["button", "aria-label"],
        description_md: "Cambia el `div` por un botón que no envíe formularios. Como solo muestra `×`, dale el nombre accesible `Cerrar`.",
        examples: &[example(
            r#"$(".cerrar").localName + " " + $(".cerrar").type"#,
            "button button",
        )],
        constraints: &[],
        hints: &[
            "Un `div` no recibe el foco ni responde al teclado.",
            "`aria-label` da nombre a un control sin texto claro.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Aviso</title>
</head>
<body>
  <div class="cerrar" onclick="this.parentElement.hidden = true">×</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Aviso</title>
</head>
<body>
  <button class="cerrar" type="button" aria-label="Cerrar" onclick="this.parentElement.hidden = true">×</button>
</body>
</html>
"#,
        test_cases: &[
            case(
                "es un botón",
                r#"$(".cerrar").localName + " " + $(".cerrar").type"#,
                "button button\n",
                true,
            ),
            case(
                "nombre",
                r#"$(".cerrar").getAttribute("aria-label")"#,
                "Cerrar\n",
                true,
            ),
            case("recibe el foco", r#"$(".cerrar").tabIndex"#, "0\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-formulario-accesible",
        title: "Un error que se oye",
        difficulty: Difficulty::Medium,
        topic: "accesibilidad",
        level: 2,
        concepts: &["aria-describedby", "aria-invalid", "role"],
        description_md: "Relaciona el mensaje de error con el campo, marca el campo como no válido y haz que el mensaje se anuncie al aparecer. Añade al principio un enlace `Saltar al contenido` que lleve a `main`.",
        examples: &[example(
            r##"document.getElementById($("#correo").getAttribute("aria-describedby")).textContent.trim()"##,
            "Falta la arroba.",
        )],
        constraints: &[],
        hints: &[
            "`aria-describedby` lleva el `id` del mensaje.",
            r#"`role="alert"` anuncia el texto."#,
            "El destino del enlace necesita un `id`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Acceso</title>
</head>
<body>
  <main>
    <label for="correo">Correo</label>
    <input id="correo" type="email">
    <p>Falta la arroba.</p>
  </main>
</body>
</html>
"#,
        reference_solution: r##"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Acceso</title>
</head>
<body>
  <a href="#contenido">Saltar al contenido</a>
  <main id="contenido">
    <label for="correo">Correo</label>
    <input id="correo" type="email" aria-invalid="true" aria-describedby="error">
    <p id="error" role="alert">Falta la arroba.</p>
  </main>
</body>
</html>
"##,
        test_cases: &[
            case(
                "mensaje relacionado",
                r##"document.getElementById($("#correo").getAttribute("aria-describedby")).textContent.trim()"##,
                "Falta la arroba.\n",
                true,
            ),
            case(
                "no válido",
                r##"$("#correo").getAttribute("aria-invalid")"##,
                "true\n",
                true,
            ),
            case(
                "se anuncia",
                r#"$("main p").getAttribute("role")"#,
                "alert\n",
                true,
            ),
            case(
                "salto",
                r##"$("body > a:first-child").getAttribute("href") === "#" + $("main").id && $("main").id !== """##,
                "true\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-cabecera",
        title: "La cabecera básica",
        difficulty: Difficulty::Easy,
        topic: "metadatos",
        level: 1,
        concepts: &["meta", "viewport", "description"],
        description_md: "Añade lo que falta en `head`: la codificación UTF-8, la vista adaptada al ancho del móvil con escala inicial 1 y la descripción `Recetas fáciles de pan`.",
        examples: &[example(
            r#"$("head meta[charset]").getAttribute("charset").toLowerCase()"#,
            "utf-8",
        )],
        constraints: &[],
        hints: &[
            "La vista es `width=device-width, initial-scale=1`.",
            r#"Una descripción es `<meta name="description" content="…">`."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <!-- TODO: codificación, vista y descripción -->
  <title>Panes</title>
</head>
<body>
  <h1>Panes</h1>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Panes</title>
  <meta name="description" content="Recetas fáciles de pan">
</head>
<body>
  <h1>Panes</h1>
</body>
</html>
"#,
        test_cases: &[
            case(
                "codificación",
                r#"$("head meta[charset]").getAttribute("charset").toLowerCase()"#,
                "utf-8\n",
                true,
            ),
            case(
                "vista",
                r#"$("meta[name=viewport]").content.replaceAll(" ", "")"#,
                "width=device-width,initial-scale=1\n",
                true,
            ),
            case(
                "descripción",
                r#"$("meta[name=description]").content"#,
                "Recetas fáciles de pan\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "html-compartir",
        title: "Al compartir la página",
        difficulty: Difficulty::Medium,
        topic: "metadatos",
        level: 2,
        concepts: &["Open Graph", "canonical", "icon"],
        description_md: "Añade el título (`Pan casero`) y la imagen (`https://ejemplo.com/pan.jpg`) que se ven al compartir, la dirección principal `https://ejemplo.com/pan` y el icono `icono.svg`.",
        examples: &[example(
            r#"$("meta[property='og:title']").content"#,
            "Pan casero",
        )],
        constraints: &[],
        hints: &[
            "Open Graph usa `property`, no `name`: `og:title`, `og:image`.",
            r#"La dirección principal es `<link rel="canonical">`."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Pan casero</title>
  <!-- TODO: añade los metadatos -->
</head>
<body>
  <h1>Pan casero</h1>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Pan casero</title>
  <meta property="og:title" content="Pan casero">
  <meta property="og:image" content="https://ejemplo.com/pan.jpg">
  <link rel="canonical" href="https://ejemplo.com/pan">
  <link rel="icon" href="icono.svg">
</head>
<body>
  <h1>Pan casero</h1>
</body>
</html>
"#,
        test_cases: &[
            case(
                "título",
                r#"$("meta[property='og:title']").content"#,
                "Pan casero\n",
                true,
            ),
            case(
                "imagen",
                r#"$("meta[property='og:image']").content"#,
                "https://ejemplo.com/pan.jpg\n",
                true,
            ),
            case(
                "dirección",
                r#"$("link[rel=canonical]").href"#,
                "https://ejemplo.com/pan\n",
                true,
            ),
            case(
                "icono",
                r#"$("link[rel=icon]").getAttribute("href")"#,
                "icono.svg\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-primera-regla",
        title: "Tu primera regla",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["regla", "color", "font-size"],
        description_md: "Haz que el `h1` sea de color `navy` y mida `40px`, y que los párrafos sean de color `gray`.",
        examples: &[example(r#"css("h1", "color")"#, "rgb(0, 0, 128)")],
        constraints: &[],
        hints: &[
            "Una regla es `selector { propiedad: valor; }`.",
            "No olvides el `;` entre propiedades.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Estilos</title>
  <style>
    /* TODO: escribe las reglas */
  </style>
</head>
<body>
  <h1>Hola</h1>
  <p>Un texto.</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Estilos</title>
  <style>
    h1 {
      color: navy;
      font-size: 40px;
    }

    p {
      color: gray;
    }
  </style>
</head>
<body>
  <h1>Hola</h1>
  <p>Un texto.</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "color del título",
                r#"css("h1", "color")"#,
                "rgb(0, 0, 128)\n",
                true,
            ),
            case("tamaño", r#"css("h1", "font-size")"#, "40px\n", true),
            case(
                "párrafos",
                r#"css("p", "color")"#,
                "rgb(128, 128, 128)\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-cascada",
        title: "Quién gana",
        difficulty: Difficulty::Medium,
        topic: "primeros pasos",
        level: 2,
        concepts: &["cascada", "herencia", "orden"],
        description_md: "Sin tocar el HTML ni usar `!important`, consigue que todo el texto sea `black` por herencia desde `body`, los párrafos `gray` y el párrafo con clase `aviso`, `red`.",
        examples: &[example(
            r#"css("p:not(.aviso)", "color")"#,
            "rgb(128, 128, 128)",
        )],
        constraints: &["No uses `!important`."],
        hints: &[
            "El color se hereda: basta con ponerlo en `body`.",
            "Una clase pesa más que una etiqueta, sin importar el orden.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cascada</title>
  <style>
    /* TODO: ordena estos estilos */
    p { color: red; }
    p { color: gray; }
  </style>
</head>
<body>
  <h1>Título</h1>
  <p>Normal</p>
  <p class="aviso">Cuidado</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cascada</title>
  <style>
    body { color: black; }
    p { color: gray; }
    .aviso { color: red; }
  </style>
</head>
<body>
  <h1>Título</h1>
  <p>Normal</p>
  <p class="aviso">Cuidado</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "párrafo",
                r#"css("p:not(.aviso)", "color")"#,
                "rgb(128, 128, 128)\n",
                true,
            ),
            case(
                "aviso",
                r#"css(".aviso", "color")"#,
                "rgb(255, 0, 0)\n",
                true,
            ),
            case(
                "sin important",
                r#"$("style").textContent.includes("!important")"#,
                "false\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-clases",
        title: "Clase, descendiente e id",
        difficulty: Difficulty::Easy,
        topic: "selectores",
        level: 1,
        concepts: &["clase", "id", "descendiente"],
        description_md: "Pon en negrita (`700`) los elementos con clase `destacado`; en `green`, los enlaces que están dentro de `nav`; y en `20px`, el elemento con id `lema`.",
        examples: &[example(
            r##"css(".destacado", "font-weight") + " " + css("#lema", "font-weight")"##,
            "700 400",
        )],
        constraints: &[],
        hints: &[
            "Una clase empieza por punto y un id, por `#`.",
            "`nav a` elige los enlaces que están dentro.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Selectores</title>
  <style>
    /* TODO */
  </style>
</head>
<body>
  <nav><a href="/">Inicio</a></nav>
  <p id="lema">Un lema</p>
  <p class="destacado">Importante <a href="/x">enlace</a></p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Selectores</title>
  <style>
    .destacado { font-weight: 700; }
    nav a { color: green; }
    #lema { font-size: 20px; }
  </style>
</head>
<body>
  <nav><a href="/">Inicio</a></nav>
  <p id="lema">Un lema</p>
  <p class="destacado">Importante <a href="/x">enlace</a></p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "clase",
                r##"css(".destacado", "font-weight") + " " + css("#lema", "font-weight")"##,
                "700 400\n",
                true,
            ),
            case(
                "enlaces de nav",
                r#"css("nav a", "color")"#,
                "rgb(0, 128, 0)\n",
                true,
            ),
            case(
                "otros enlaces",
                r#"css("p a", "color") === css("nav a", "color")"#,
                "false\n",
                true,
            ),
            case("id", r##"css("#lema", "font-size")"##, "20px\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-pseudoclases",
        title: "Elegir por posición",
        difficulty: Difficulty::Medium,
        topic: "selectores",
        level: 2,
        concepts: &["nth-child", "not", "atributo"],
        description_md: "Da fondo `lightgray` a los elementos pares de la lista, quita el borde inferior solo al último y pon en `red` los campos obligatorios.",
        examples: &[example(
            r#"$$("li").map(li => getComputedStyle(li).backgroundColor === "rgb(211, 211, 211)").join()"#,
            "false,true,false,true",
        )],
        constraints: &[],
        hints: &[
            "`li:nth-child(even)` elige los pares.",
            "`li:last-child` o `li:not(:last-child)` separan el último.",
            "Un atributo se elige con corchetes: `[required]`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lista</title>
  <style>
    li { border-bottom: 1px solid black; }
    /* TODO */
  </style>
</head>
<body>
  <ul><li>Uno</li><li>Dos</li><li>Tres</li><li>Cuatro</li></ul>
  <input name="a" required>
  <input name="b">
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lista</title>
  <style>
    li { border-bottom: 1px solid black; }
    li:nth-child(even) { background-color: lightgray; }
    li:last-child { border-bottom: none; }
    input[required] { color: red; }
  </style>
</head>
<body>
  <ul><li>Uno</li><li>Dos</li><li>Tres</li><li>Cuatro</li></ul>
  <input name="a" required>
  <input name="b">
</body>
</html>
"#,
        test_cases: &[
            case(
                "pares",
                r#"$$("li").map(li => getComputedStyle(li).backgroundColor === "rgb(211, 211, 211)").join()"#,
                "false,true,false,true\n",
                true,
            ),
            case(
                "bordes",
                r#"$$("li").map(li => getComputedStyle(li).borderBottomStyle).join()"#,
                "solid,solid,solid,none\n",
                true,
            ),
            case(
                "obligatorio",
                r#"css("[name=a]", "color") + " " + (css("[name=b]", "color") === css("[name=a]", "color"))"#,
                "rgb(255, 0, 0) false\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-colores",
        title: "Colores y transparencia",
        difficulty: Difficulty::Easy,
        topic: "colores",
        level: 1,
        concepts: &["hexadecimal", "rgb", "alfa"],
        description_md: "La `.tarjeta` tiene fondo `#1e293b` y texto `white`. La `.capa` es negra con la mitad de opacidad, sin volver transparente su texto.",
        examples: &[example(
            r#"css(".tarjeta", "background-color") + " " + css(".tarjeta", "color")"#,
            "rgb(30, 41, 59) rgb(255, 255, 255)",
        )],
        constraints: &[],
        hints: &[
            "`rgb(0 0 0 / 50%)` incluye la transparencia.",
            "`opacity` afectaría también al texto.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Colores</title>
  <style>
    /* TODO */
  </style>
</head>
<body>
  <div class="tarjeta">Tarjeta</div>
  <div class="capa">Capa</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Colores</title>
  <style>
    .tarjeta {
      background-color: #1e293b;
      color: white;
    }

    .capa {
      background-color: rgb(0 0 0 / 50%);
    }
  </style>
</head>
<body>
  <div class="tarjeta">Tarjeta</div>
  <div class="capa">Capa</div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "tarjeta",
                r#"css(".tarjeta", "background-color") + " " + css(".tarjeta", "color")"#,
                "rgb(30, 41, 59) rgb(255, 255, 255)\n",
                true,
            ),
            case(
                "capa",
                r#"css(".capa", "background-color")"#,
                "rgba(0, 0, 0, 0.5)\n",
                true,
            ),
            case("texto opaco", r#"css(".capa", "opacity")"#, "1\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-medidas",
        title: "Medidas relativas",
        difficulty: Difficulty::Medium,
        topic: "unidades",
        level: 2,
        concepts: &["rem", "em", "%", "max-width"],
        description_md: "El texto base son `20px`. Con unidades relativas, haz que `h1` mida el doble del texto base, que `.caja` ocupe el 80 % del ancho sin pasar de `600px`, y que su relleno sea la mitad de su propio tamaño de letra (`30px`).",
        examples: &[example(r#"css("h1", "font-size")"#, "40px")],
        constraints: &[],
        hints: &[
            "`rem` depende del `html` y `em`, del propio elemento.",
            "`max-width` pone el límite sin quitar el porcentaje.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Medidas</title>
  <style>
    html { font-size: 20px; }
    body { margin: 0; }
    /* TODO */
  </style>
</head>
<body>
  <h1>Título</h1>
  <div class="caja">Caja</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Medidas</title>
  <style>
    html { font-size: 20px; }
    body { margin: 0; }
    h1 { font-size: 2rem; }

    .caja {
      box-sizing: border-box;
      width: 80%;
      max-width: 600px;
      font-size: 30px;
      padding: 0.5em;
    }
  </style>
</head>
<body>
  <h1>Título</h1>
  <div class="caja">Caja</div>
</body>
</html>
"#,
        test_cases: &[
            case("título", r#"css("h1", "font-size")"#, "40px\n", true),
            case("relleno", r#"css(".caja", "padding-top")"#, "15px\n", true),
            case(
                "pantalla ancha",
                r#"css(".caja", "max-width")"#,
                "600px\n",
                true,
            ),
            case(
                "pantalla estrecha",
                "// ancho: 400\nMath.round(caja(\".caja\").ancho)",
                "320\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-parrafo",
        title: "Un texto cómodo de leer",
        difficulty: Difficulty::Easy,
        topic: "tipografía",
        level: 1,
        concepts: &["font-family", "line-height", "text-align"],
        description_md: "El `body` usa `Georgia` y, si no está, la familia genérica `serif`. Los párrafos miden `20px`, con un interlineado de `1.5` y líneas de `60ch` como máximo. El título va centrado.",
        examples: &[example(r#"css("p", "font-family")"#, "Georgia, serif")],
        constraints: &[],
        hints: &[
            "Las familias se separan con comas: `Georgia, serif`.",
            "El interlineado sin unidad se adapta al tamaño de la letra.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lectura</title>
  <style>
    /* TODO */
  </style>
</head>
<body>
  <h1>Título</h1>
  <p>Un texto largo para leer con calma.</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lectura</title>
  <style>
    body { font-family: Georgia, serif; }
    h1 { text-align: center; }

    p {
      font-size: 20px;
      line-height: 1.5;
      max-width: 60ch;
    }
  </style>
</head>
<body>
  <h1>Título</h1>
  <p>Un texto largo para leer con calma.</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "familia",
                r#"css("p", "font-family")"#,
                "Georgia, serif\n",
                true,
            ),
            case("interlineado", r#"css("p", "line-height")"#, "30px\n", true),
            case(
                "ancho limitado",
                r#"css("p", "max-width") !== "none""#,
                "true\n",
                true,
            ),
            case("título", r#"css("h1", "text-align")"#, "center\n", true),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-recortar",
        title: "Recortar con puntos suspensivos",
        difficulty: Difficulty::Medium,
        topic: "tipografía",
        level: 2,
        concepts: &["text-overflow", "white-space", "text-transform"],
        description_md: "El `.titular` ocupa una sola línea y, si no cabe, termina en puntos suspensivos. La `.etiqueta` se ve en mayúsculas, con `2px` de separación entre letras.",
        examples: &[example(r#"css(".titular", "white-space")"#, "nowrap")],
        constraints: &[],
        hints: &[
            "Hacen falta tres propiedades: `white-space`, `overflow` y `text-overflow`.",
            "El HTML no cambia: las mayúsculas las pone `text-transform`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Titular</title>
  <style>
    .titular { width: 200px; }
    /* TODO */
  </style>
</head>
<body>
  <p class="titular">Un titular demasiado largo para caber en doscientos píxeles</p>
  <p class="etiqueta">nuevo</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Titular</title>
  <style>
    .titular { width: 200px; }
    .titular {
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }

    .etiqueta {
      text-transform: uppercase;
      letter-spacing: 2px;
    }
  </style>
</head>
<body>
  <p class="titular">Un titular demasiado largo para caber en doscientos píxeles</p>
  <p class="etiqueta">nuevo</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "una línea",
                r#"css(".titular", "white-space")"#,
                "nowrap\n",
                true,
            ),
            case(
                "recorte",
                r#"css(".titular", "overflow-x") + " " + css(".titular", "text-overflow")"#,
                "hidden ellipsis\n",
                true,
            ),
            case(
                "etiqueta",
                r#"css(".etiqueta", "text-transform") + " " + css(".etiqueta", "letter-spacing")"#,
                "uppercase 2px\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-caja",
        title: "Relleno, borde y margen",
        difficulty: Difficulty::Easy,
        topic: "modelo de caja",
        level: 1,
        concepts: &["padding", "border", "margin", "border-radius"],
        description_md: "La `.tarjeta` tiene un relleno de `20px`, un borde sólido de `2px`, esquinas de `8px` y un margen inferior de `16px`.",
        examples: &[example(r#"css(".tarjeta", "padding")"#, "20px")],
        constraints: &[],
        hints: &[
            "El relleno queda dentro del borde y el margen, fuera.",
            "`border: 2px solid gray` reúne grosor, estilo y color.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Caja</title>
  <style>
    /* TODO */
  </style>
</head>
<body>
  <div class="tarjeta">Una</div>
  <div class="tarjeta">Dos</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Caja</title>
  <style>
    .tarjeta {
      padding: 20px;
      border: 2px solid gray;
      border-radius: 8px;
      margin-bottom: 16px;
    }
  </style>
</head>
<body>
  <div class="tarjeta">Una</div>
  <div class="tarjeta">Dos</div>
</body>
</html>
"#,
        test_cases: &[
            case("relleno", r#"css(".tarjeta", "padding")"#, "20px\n", true),
            case(
                "borde",
                r#"css(".tarjeta", "border-top-width") + " " + css(".tarjeta", "border-top-style")"#,
                "2px solid\n",
                true,
            ),
            case(
                "esquinas",
                r#"css(".tarjeta", "border-top-left-radius")"#,
                "8px\n",
                true,
            ),
            case(
                "separación",
                r#"caja(".tarjeta + .tarjeta").y - caja(".tarjeta").y - caja(".tarjeta").alto"#,
                "16\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-tamano-real",
        title: "El tamaño real",
        difficulty: Difficulty::Medium,
        topic: "modelo de caja",
        level: 2,
        concepts: &["box-sizing", "margin auto"],
        description_md: "La caja debe medir 300 píxeles en total, con su relleno y su borde incluidos, y quedar centrada. No cambies `width`, `padding` ni `border`.",
        examples: &[example(r#"caja(".caja").ancho"#, "300")],
        constraints: &[],
        hints: &[
            "Por defecto, `width` mide solo el contenido.",
            "`margin: 0 auto` reparte el espacio que sobra a los lados.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Centrada</title>
  <style>
    body { margin: 0; }

    .caja {
      width: 300px;
      padding: 20px;
      border: 5px solid black;
      /* TODO */
    }
  </style>
</head>
<body>
  <div class="caja">Contenido</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Centrada</title>
  <style>
    body { margin: 0; }

    .caja {
      width: 300px;
      padding: 20px;
      border: 5px solid black;
      box-sizing: border-box;
      margin: 0 auto;
    }
  </style>
</head>
<body>
  <div class="caja">Contenido</div>
</body>
</html>
"#,
        test_cases: &[
            case("ancho total", r#"caja(".caja").ancho"#, "300\n", true),
            case("centrada", r#"caja(".caja").x"#, "350\n", true),
            case(
                "en una pantalla de 600",
                "// ancho: 600\ncaja(\".caja\").x",
                "150\n",
                true,
            ),
            case(
                "sin cambios",
                r#"css(".caja", "padding-left") + " " + css(".caja", "border-left-width")"#,
                "20px 5px\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-insignia",
        title: "Una insignia en la esquina",
        difficulty: Difficulty::Easy,
        topic: "posicionamiento",
        level: 1,
        concepts: &["relative", "absolute"],
        description_md: "Coloca la `.insignia` en la esquina superior derecha de la `.tarjeta`, a `10px` de cada borde.",
        examples: &[example(r#"caja(".insignia").y - caja(".tarjeta").y"#, "10")],
        constraints: &[],
        hints: &[
            "Un elemento `absolute` se coloca respecto a su antecesor posicionado.",
            "Basta con `position: relative` en la tarjeta.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Insignia</title>
  <style>
    body { margin: 50px; }
    .tarjeta { width: 300px; height: 200px; background: lightgray; }
    .insignia { width: 40px; height: 20px; background: red; }
    /* TODO */
  </style>
</head>
<body>
  <div class="tarjeta"><span class="insignia"></span></div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Insignia</title>
  <style>
    body { margin: 50px; }
    .tarjeta { width: 300px; height: 200px; background: lightgray; }
    .insignia { width: 40px; height: 20px; background: red; }
    .tarjeta { position: relative; }
    .insignia { position: absolute; top: 10px; right: 10px; }
  </style>
</head>
<body>
  <div class="tarjeta"><span class="insignia"></span></div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "desde arriba",
                r#"caja(".insignia").y - caja(".tarjeta").y"#,
                "10\n",
                true,
            ),
            case(
                "desde la derecha",
                r#"caja(".tarjeta").x + 300 - caja(".insignia").x - caja(".insignia").ancho"#,
                "10\n",
                true,
            ),
            case(
                "la tarjeta no se mueve",
                r#"caja(".tarjeta").x + " " + caja(".tarjeta").y"#,
                "50 50\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-cabecera-fija",
        title: "Siempre a la vista",
        difficulty: Difficulty::Medium,
        topic: "posicionamiento",
        level: 2,
        concepts: &["sticky", "fixed", "z-index"],
        description_md: "La cabecera se queda pegada arriba al desplazarse, por encima del contenido. El `.boton` permanece fijo a `20px` de la esquina inferior derecha de la ventana.",
        examples: &[example(
            r#"(window.scrollTo(0, 1000), caja("header").y)"#,
            "0",
        )],
        constraints: &[],
        hints: &[
            "`position: sticky` necesita `top` para saber dónde pararse.",
            "`fixed` se coloca respecto a la ventana.",
            "`.foto` está posicionada: sin `z-index` taparía la cabecera.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cabecera</title>
  <style>
    body { margin: 0; }
    header { height: 60px; background: white; }
    .foto { position: relative; height: 3000px; background: lightblue; }
    .boton { width: 50px; height: 50px; }
    /* TODO */
  </style>
</head>
<body>
  <header>Mi sitio</header>
  <div class="foto"></div>
  <button class="boton">+</button>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cabecera</title>
  <style>
    body { margin: 0; }
    header { height: 60px; background: white; }
    .foto { position: relative; height: 3000px; background: lightblue; }
    .boton { width: 50px; height: 50px; }
    header { position: sticky; top: 0; z-index: 1; }
    .boton { position: fixed; right: 20px; bottom: 20px; }
  </style>
</head>
<body>
  <header>Mi sitio</header>
  <div class="foto"></div>
  <button class="boton">+</button>
</body>
</html>
"#,
        test_cases: &[
            case(
                "cabecera tras desplazarse",
                r#"(window.scrollTo(0, 1000), caja("header").y)"#,
                "0\n",
                true,
            ),
            case(
                "por encima",
                "(window.scrollTo(0, 1000), document.elementFromPoint(300, 30).localName)",
                "header\n",
                true,
            ),
            case(
                "botón",
                r#"(window.scrollTo(0, 500), innerWidth - caja(".boton").x - 50) + " " + (innerHeight - caja(".boton").y - 50)"#,
                "20 20\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-barra",
        title: "Una barra de navegación",
        difficulty: Difficulty::Easy,
        topic: "flexbox",
        level: 1,
        concepts: &["display flex", "justify-content", "align-items", "gap"],
        description_md: "Coloca el logo a la izquierda y el menú a la derecha, centrados en vertical. Los enlaces del menú van en fila, separados `24px`.",
        examples: &[example(
            r#"caja(".logo").x + " " + caja(".logo").y"#,
            "0 20",
        )],
        constraints: &[],
        hints: &[
            "`justify-content: space-between` separa los extremos.",
            "`align-items` alinea en el otro eje.",
            "El menú también es un contenedor flex, con su `gap`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Barra</title>
  <style>
    body { margin: 0; }
    .barra { height: 80px; }
    .logo { width: 100px; height: 40px; background: gray; }
    .menu a { width: 50px; }
    /* TODO */
  </style>
</head>
<body>
  <div class="barra">
    <div class="logo"></div>
    <nav class="menu"><a href="a">A</a><a href="b">B</a><a href="c">C</a></nav>
  </div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Barra</title>
  <style>
    body { margin: 0; }
    .barra { height: 80px; }
    .logo { width: 100px; height: 40px; background: gray; }
    .menu a { width: 50px; }
    .barra {
      display: flex;
      justify-content: space-between;
      align-items: center;
    }

    .menu {
      display: flex;
      gap: 24px;
    }
  </style>
</head>
<body>
  <div class="barra">
    <div class="logo"></div>
    <nav class="menu"><a href="a">A</a><a href="b">B</a><a href="c">C</a></nav>
  </div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "logo",
                r#"caja(".logo").x + " " + caja(".logo").y"#,
                "0 20\n",
                true,
            ),
            case(
                "menú a la derecha",
                r#"caja(".menu").x + caja(".menu").ancho"#,
                "1000\n",
                true,
            ),
            case(
                "separación",
                r#"caja("a:nth-child(2)").x - caja("a").x - caja("a").ancho"#,
                "24\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-lateral",
        title: "Barra lateral y contenido",
        difficulty: Difficulty::Medium,
        topic: "flexbox",
        level: 2,
        concepts: &["flex", "flex-wrap", "flex-direction"],
        description_md: "La `.lateral` mide siempre `200px` y no encoge; el `.contenido` ocupa el resto. Las `.ficha` crecen por igual desde `200px` y pasan a otra línea si no caben, con `10px` de separación.",
        examples: &[example(
            r#"caja(".lateral").ancho + " " + caja(".contenido").ancho"#,
            "200 800",
        )],
        constraints: &[],
        hints: &[
            "`flex: 0 0 200px` ni crece ni encoge.",
            "`flex: 1` ocupa el espacio libre.",
            "`flex-wrap: wrap` permite varias líneas.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lateral</title>
  <style>
    body { margin: 0; }
    .ficha { box-sizing: border-box; height: 50px; }
    /* TODO */
  </style>
</head>
<body>
  <div class="pagina">
    <div class="lateral">Menú</div>
    <div class="contenido">
      <div class="fichas">
        <div class="ficha">1</div><div class="ficha">2</div><div class="ficha">3</div>
      </div>
    </div>
  </div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Lateral</title>
  <style>
    body { margin: 0; }
    .ficha { box-sizing: border-box; height: 50px; }
    .pagina { display: flex; }
    .lateral { flex: 0 0 200px; }
    .contenido { flex: 1; }
    .fichas { display: flex; flex-wrap: wrap; gap: 10px; }
    .ficha { flex: 1 1 200px; }
  </style>
</head>
<body>
  <div class="pagina">
    <div class="lateral">Menú</div>
    <div class="contenido">
      <div class="fichas">
        <div class="ficha">1</div><div class="ficha">2</div><div class="ficha">3</div>
      </div>
    </div>
  </div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "anchos",
                r#"caja(".lateral").ancho + " " + caja(".contenido").ancho"#,
                "200 800\n",
                true,
            ),
            case(
                "tres fichas en fila",
                r#"$$(".ficha").map(f => Math.round(f.getBoundingClientRect().width)).join()"#,
                "260,260,260\n",
                true,
            ),
            case(
                "pantalla estrecha",
                "// ancho: 610\ncaja(\".lateral\").ancho + \" \" + $$(\".ficha\").map(f => Math.round(f.getBoundingClientRect().width)).join()",
                "200 200,200,410\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-galeria",
        title: "Una galería de tres columnas",
        difficulty: Difficulty::Easy,
        topic: "grid",
        level: 1,
        concepts: &["grid-template-columns", "fr", "gap"],
        description_md: "Coloca las fotos en tres columnas iguales, con `20px` de separación.",
        examples: &[example(r#"caja(".foto").ancho"#, "320")],
        constraints: &[],
        hints: &[
            "`1fr` es una parte del espacio libre.",
            "`repeat(3, 1fr)` evita repetir.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Galería</title>
  <style>
    body { margin: 0; }
    .foto { height: 100px; background: gray; }
    /* TODO */
  </style>
</head>
<body>
  <div class="galeria">
    <div class="foto"></div><div class="foto"></div><div class="foto"></div><div class="foto"></div>
  </div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Galería</title>
  <style>
    body { margin: 0; }
    .foto { height: 100px; background: gray; }
    .galeria {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 20px;
    }
  </style>
</head>
<body>
  <div class="galeria">
    <div class="foto"></div><div class="foto"></div><div class="foto"></div><div class="foto"></div>
  </div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "ancho de cada foto",
                r#"caja(".foto").ancho"#,
                "320\n",
                true,
            ),
            case(
                "segunda columna",
                r#"caja(".foto:nth-child(2)").x"#,
                "340\n",
                true,
            ),
            case(
                "segunda fila",
                r#"caja(".foto:nth-child(4)").x + " " + caja(".foto:nth-child(4)").y"#,
                "0 120\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-areas",
        title: "La página por áreas",
        difficulty: Difficulty::Hard,
        topic: "grid",
        level: 3,
        concepts: &["grid-template-areas", "grid-area", "auto-fit"],
        description_md: "Con `grid-template-areas`, la cabecera y el pie ocupan todo el ancho; en medio, el menú de `200px` y el contenido con el resto. La cabecera mide `60px` de alto y el pie, `40px`; el centro llena los `600px` del alto total.",
        examples: &[example(
            r#"css(".pagina", "grid-template-areas") !== "none""#,
            "true",
        )],
        constraints: &[],
        hints: &[
            r#"Cada texto de `grid-template-areas` es una fila: `"cabeza cabeza"`."#,
            "Cada hijo elige su sitio con `grid-area`.",
            "La fila central, con `1fr`, se queda con lo que sobra.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Áreas</title>
  <style>
    body { margin: 0; }
    .pagina { height: 600px; }
    /* TODO */
  </style>
</head>
<body>
  <div class="pagina">
    <header>Cabecera</header>
    <main>Contenido</main>
    <nav>Menú</nav>
    <footer>Pie</footer>
  </div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Áreas</title>
  <style>
    body { margin: 0; }
    .pagina { height: 600px; }
    .pagina {
      display: grid;
      grid-template-columns: 200px 1fr;
      grid-template-rows: 60px 1fr 40px;
      grid-template-areas:
        "cabeza cabeza"
        "menu contenido"
        "pie pie";
    }

    header { grid-area: cabeza; }
    nav { grid-area: menu; }
    main { grid-area: contenido; }
    footer { grid-area: pie; }
  </style>
</head>
<body>
  <div class="pagina">
    <header>Cabecera</header>
    <main>Contenido</main>
    <nav>Menú</nav>
    <footer>Pie</footer>
  </div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "usa áreas",
                r#"css(".pagina", "grid-template-areas") !== "none""#,
                "true\n",
                true,
            ),
            case(
                "cabecera",
                r#"Object.values(caja("header")).join()"#,
                "0,0,1000,60\n",
                true,
            ),
            case(
                "menú",
                r#"Object.values(caja("nav")).join()"#,
                "0,60,200,500\n",
                true,
            ),
            case(
                "contenido",
                r#"Object.values(caja("main")).join()"#,
                "200,60,800,500\n",
                true,
            ),
            case(
                "pie",
                r#"Object.values(caja("footer")).join()"#,
                "0,560,1000,40\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-dos-columnas",
        title: "De una columna a dos",
        difficulty: Difficulty::Easy,
        topic: "responsive",
        level: 1,
        concepts: &["media", "min-width"],
        description_md: "En el móvil las tarjetas van una debajo de otra. A partir de `700px` de ancho, en dos columnas iguales. La separación es de `20px`.",
        examples: &[example("// ancho: 400\ncaja(\".t\").ancho", "400")],
        constraints: &[],
        hints: &[
            "Escribe primero el diseño del móvil.",
            "`@media (min-width: 700px) { … }` añade lo de las pantallas anchas.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Columnas</title>
  <style>
    body { margin: 0; }
    .lista { display: grid; gap: 20px; }
    /* TODO */
  </style>
</head>
<body>
  <div class="lista"><div class="t">1</div><div class="t">2</div></div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Columnas</title>
  <style>
    body { margin: 0; }
    .lista { display: grid; gap: 20px; }
    @media (min-width: 700px) {
      .lista { grid-template-columns: 1fr 1fr; }
    }
  </style>
</head>
<body>
  <div class="lista"><div class="t">1</div><div class="t">2</div></div>
</body>
</html>
"#,
        test_cases: &[
            case("móvil", "// ancho: 400\ncaja(\".t\").ancho", "400\n", true),
            case(
                "justo en 700",
                "// ancho: 700\ncaja(\".t\").ancho",
                "340\n",
                true,
            ),
            case(
                "escritorio",
                "// ancho: 1000\ncaja(\".t\").ancho",
                "490\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-fluido",
        title: "Sin puntos de corte",
        difficulty: Difficulty::Medium,
        topic: "responsive",
        level: 2,
        concepts: &["clamp", "auto-fit", "minmax"],
        description_md: "El `h1` mide el `5vw`, pero nunca menos de `24px` ni más de `48px`. Las tarjetas ocupan tantas columnas de al menos `250px` como quepan, sin `@media`. Las imágenes no se salen de su contenedor.",
        examples: &[example("// ancho: 320\ncss(\"h1\", \"font-size\")", "24px")],
        constraints: &["No uses `@media`."],
        hints: &[
            "`clamp(mínimo, ideal, máximo)`.",
            "`repeat(auto-fit, minmax(250px, 1fr))` decide cuántas columnas hay.",
            "Para las imágenes: `max-width: 100%`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Fluido</title>
  <style>
    body { margin: 0; }
    /* TODO */
  </style>
</head>
<body>
  <h1>Título</h1>
  <div class="lista"><div class="t">1</div><div class="t">2</div><div class="t">3</div></div>
  <img width="800" height="100" alt="">
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Fluido</title>
  <style>
    body { margin: 0; }
    h1 { font-size: clamp(24px, 5vw, 48px); }
    .lista { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); }
    img { max-width: 100%; }
  </style>
</head>
<body>
  <h1>Título</h1>
  <div class="lista"><div class="t">1</div><div class="t">2</div><div class="t">3</div></div>
  <img width="800" height="100" alt="">
</body>
</html>
"#,
        test_cases: &[
            case(
                "título en 320, mínimo",
                "// ancho: 320\ncss(\"h1\", \"font-size\")",
                "24px\n",
                true,
            ),
            case(
                "título en 800",
                "// ancho: 800\ncss(\"h1\", \"font-size\")",
                "40px\n",
                true,
            ),
            case(
                "título en 1000, máximo",
                r#"css("h1", "font-size")"#,
                "48px\n",
                true,
            ),
            case(
                "columnas en 600",
                "// ancho: 600\ncaja(\".t\").ancho",
                "300\n",
                true,
            ),
            case(
                "columnas en 900",
                "// ancho: 900\ncaja(\".t\").ancho",
                "300\n",
                true,
            ),
            case(
                "imagen en 320",
                "// ancho: 320\ncaja(\"img\").ancho",
                "320\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-variables",
        title: "Un color en un solo sitio",
        difficulty: Difficulty::Easy,
        topic: "variables",
        level: 1,
        concepts: &["--variable", "var", ":root"],
        description_md: "Define en `:root` la variable `--marca` con el valor `teal` y úsala en el color del enlace y en el fondo del botón.",
        examples: &[example(r#"css(":root", "--marca").trim()"#, "teal")],
        constraints: &[],
        hints: &[
            "Las variables empiezan por dos guiones.",
            "Se leen con `var(--marca)`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Variables</title>
  <style>
    /* TODO */
    a { color: blue; }
    button { background-color: blue; }
  </style>
</head>
<body>
  <a href="/">Enlace</a>
  <button>Botón</button>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Variables</title>
  <style>
    :root { --marca: teal; }
    a { color: var(--marca); }
    button { background-color: var(--marca); }
  </style>
</head>
<body>
  <a href="/">Enlace</a>
  <button>Botón</button>
</body>
</html>
"#,
        test_cases: &[
            case(
                "variable",
                r#"css(":root", "--marca").trim()"#,
                "teal\n",
                true,
            ),
            case(
                "enlace y botón",
                r#"css("a", "color") + " " + css("button", "background-color")"#,
                "rgb(0, 128, 128) rgb(0, 128, 128)\n",
                true,
            ),
            case(
                "cambia en los dos",
                r#"(document.documentElement.style.setProperty("--marca", "red"), css("a", "color") + " " + css("button", "background-color"))"#,
                "rgb(255, 0, 0) rgb(255, 0, 0)\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-tema-oscuro",
        title: "Tema claro y oscuro",
        difficulty: Difficulty::Medium,
        topic: "temas",
        level: 2,
        concepts: &["color-scheme", "light-dark", "atributo"],
        description_md: r#"La página admite los dos temas y usa `light-dark()`: fondo `white` o `black` y texto `black` o `white`. Con `data-tema="oscuro"` en `html` se fuerza el oscuro y con `data-tema="claro"`, el claro."#,
        examples: &[example(r#"css(":root", "color-scheme")"#, "light dark")],
        constraints: &[],
        hints: &[
            "`light-dark(claro, oscuro)` necesita `color-scheme: light dark`.",
            r#"Para forzar un tema, cambia solo `color-scheme` en `:root[data-tema="oscuro"]`."#,
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Temas</title>
  <style>
    /* TODO */
    body { background-color: white; color: black; }
  </style>
</head>
<body>
  <p>Texto</p>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Temas</title>
  <style>
    :root { color-scheme: light dark; }
    :root[data-tema="claro"] { color-scheme: light; }
    :root[data-tema="oscuro"] { color-scheme: dark; }

    body {
      background-color: light-dark(white, black);
      color: light-dark(black, white);
    }
  </style>
</head>
<body>
  <p>Texto</p>
</body>
</html>
"#,
        test_cases: &[
            case(
                "admite los dos",
                r#"css(":root", "color-scheme")"#,
                "light dark\n",
                true,
            ),
            case(
                "claro",
                r#"(document.documentElement.dataset.tema = "claro", css("body", "background-color") + " " + css("p", "color"))"#,
                "rgb(255, 255, 255) rgb(0, 0, 0)\n",
                true,
            ),
            case(
                "oscuro",
                r#"(document.documentElement.dataset.tema = "oscuro", css("body", "background-color") + " " + css("p", "color"))"#,
                "rgb(0, 0, 0) rgb(255, 255, 255)\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-transicion",
        title: "Un cambio suave",
        difficulty: Difficulty::Easy,
        topic: "animaciones",
        level: 1,
        concepts: &["transition", "transform", "hover"],
        description_md: "El `.boton` cambia su `transform` en `200ms`. Al pasar el ratón por encima o recibir el foco con el teclado, crece a `1.1`.",
        examples: &[example(
            r#"css(".boton", "transition-property") + " " + css(".boton", "transition-duration")"#,
            "transform 0.2s",
        )],
        constraints: &[],
        hints: &[
            "La `transition` va en el estado normal, no en `:hover`.",
            "`scale(1.1)` es un valor de `transform`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Botón</title>
  <style>
    /* TODO */
    .boton:hover { transform: none; }
  </style>
</head>
<body>
  <button class="boton">Comprar</button>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Botón</title>
  <style>
    .boton { transition: transform 200ms; }

    .boton:hover,
    .boton:focus-visible {
      transform: scale(1.1);
    }
  </style>
</head>
<body>
  <button class="boton">Comprar</button>
</body>
</html>
"#,
        test_cases: &[
            case(
                "transición",
                r#"css(".boton", "transition-property") + " " + css(".boton", "transition-duration")"#,
                "transform 0.2s\n",
                true,
            ),
            case(
                "al pasar o enfocar",
                r#"[":hover", ":focus-visible"].map(e => [...document.styleSheets[0].cssRules].some(r => r.selectorText?.includes(e) && r.style.transform === "scale(1.1)")).join()"#,
                "true,true\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-girar",
        title: "Un indicador de carga",
        difficulty: Difficulty::Medium,
        topic: "animaciones",
        level: 2,
        concepts: &["@keyframes", "animation", "prefers-reduced-motion"],
        description_md: "Crea la animación `girar`, que da una vuelta completa, y aplícala al `.cargando` durante `1s`, a velocidad constante y sin fin. Si la persona prefiere menos movimiento, quítala.",
        examples: &[example(
            r#"["name", "duration", "timing-function", "iteration-count"].map(p => css(".cargando", "animation-" + p)).join(" ")"#,
            "girar 1s linear infinite",
        )],
        constraints: &[],
        hints: &[
            "`@keyframes girar { to { transform: rotate(360deg); } }`.",
            "Velocidad constante es `linear`; sin fin, `infinite`.",
            "La preferencia se consulta con `@media (prefers-reduced-motion: reduce)`.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cargando</title>
  <style>
    /* TODO */
  </style>
</head>
<body>
  <div class="cargando">◠</div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Cargando</title>
  <style>
    @keyframes girar {
      to { transform: rotate(360deg); }
    }

    .cargando { animation: girar 1s linear infinite; }

    @media (prefers-reduced-motion: reduce) {
      .cargando { animation: none; }
    }
  </style>
</head>
<body>
  <div class="cargando">◠</div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "animación",
                r#"["name", "duration", "timing-function", "iteration-count"].map(p => css(".cargando", "animation-" + p)).join(" ")"#,
                "girar 1s linear infinite\n",
                true,
            ),
            case(
                "vuelta completa",
                r#"[...document.styleSheets[0].cssRules].find(r => r.name === "girar").cssText.includes("rotate(360deg)")"#,
                "true\n",
                true,
            ),
            case(
                "menos movimiento",
                r#"[...document.styleSheets[0].cssRules].some(r => r.conditionText?.includes("prefers-reduced-motion: reduce") && /animation(-name)?: [^;]*none/.test(r.cssText))"#,
                "true\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-presentacion",
        title: "La presentación",
        difficulty: Difficulty::Easy,
        topic: "portafolio",
        level: 1,
        concepts: &["flexbox", "centrado", "min-height"],
        description_md: "La sección `.inicio` ocupa como mínimo todo el alto de la ventana y centra su contenido en los dos ejes, con el título encima del texto.",
        examples: &[example(r#"caja(".inicio").alto === innerHeight"#, "true")],
        constraints: &[],
        hints: &[
            "`min-height: 100vh` ocupa la ventana y crece si hace falta.",
            "Con `flex-direction: column`, los ejes se intercambian.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Portafolio</title>
  <style>
    body { margin: 0; }
    h1, p { margin: 0; width: 200px; height: 50px; }
    /* TODO */
  </style>
</head>
<body>
  <section class="inicio"><h1>Ada</h1><p>Desarrollo web</p></section>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Portafolio</title>
  <style>
    body { margin: 0; }
    h1, p { margin: 0; width: 200px; height: 50px; }
    .inicio {
      display: flex;
      flex-direction: column;
      justify-content: center;
      align-items: center;
      min-height: 100vh;
    }
  </style>
</head>
<body>
  <section class="inicio"><h1>Ada</h1><p>Desarrollo web</p></section>
</body>
</html>
"#,
        test_cases: &[
            case(
                "alto",
                r#"caja(".inicio").alto === innerHeight"#,
                "true\n",
                true,
            ),
            case(
                "centrado horizontal",
                r#"caja("h1").x + " " + caja("p").x"#,
                "400 400\n",
                true,
            ),
            case(
                "centrado vertical",
                r#"caja("h1").y + " " + caja("p").y"#,
                "350 400\n",
                true,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "css-proyectos",
        title: "Las fichas de proyectos",
        difficulty: Difficulty::Hard,
        topic: "portafolio",
        level: 3,
        concepts: &["grid", "responsive", "variables", "object-fit"],
        description_md: "Los proyectos van en una columna en el móvil y en tres desde `800px`, con `20px` de separación. Cada `.proyecto` usa `--panel` como fondo, y tiene esquinas de `12px` que recortan la imagen. La imagen ocupa todo el ancho y `160px` de alto, sin deformarse.",
        examples: &[example(
            "// ancho: 360\ncaja(\".proyecto\").ancho + \" \" + caja(\".proyecto:nth-child(2)\").x",
            "360 0",
        )],
        constraints: &[],
        hints: &[
            "`overflow: hidden` recorta lo que sale de las esquinas.",
            "`object-fit: cover` llena el hueco sin deformar.",
            "Una imagen es un elemento en línea: `display: block` evita el hueco de abajo.",
        ],
        starter_code: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Proyectos</title>
  <style>
    :root { --panel: rgb(241, 245, 249); }
    body { margin: 0; }
    /* TODO */
  </style>
</head>
<body>
  <div class="proyectos">
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Uno</h2></article>
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Dos</h2></article>
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Tres</h2></article>
  </div>
</body>
</html>
"#,
        reference_solution: r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Proyectos</title>
  <style>
    :root { --panel: rgb(241, 245, 249); }
    body { margin: 0; }
    .proyectos { display: grid; gap: 20px; }

    .proyecto {
      background-color: var(--panel);
      border-radius: 12px;
      overflow: hidden;
    }

    .proyecto img {
      display: block;
      width: 100%;
      height: 160px;
      object-fit: cover;
    }

    @media (min-width: 800px) {
      .proyectos { grid-template-columns: repeat(3, 1fr); }
    }
  </style>
</head>
<body>
  <div class="proyectos">
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Uno</h2></article>
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Dos</h2></article>
    <article class="proyecto"><img alt="" width="800" height="600"><h2>Tres</h2></article>
  </div>
</body>
</html>
"#,
        test_cases: &[
            case(
                "móvil",
                "// ancho: 360\ncaja(\".proyecto\").ancho + \" \" + caja(\".proyecto:nth-child(2)\").x",
                "360 0\n",
                true,
            ),
            case(
                "escritorio",
                r#"caja(".proyecto").ancho + " " + caja(".proyecto:nth-child(2)").x"#,
                "320 340\n",
                true,
            ),
            case(
                "ficha",
                r#"["background-color", "border-top-left-radius", "overflow-x"].map(p => css(".proyecto", p)).join(" ")"#,
                "rgb(241, 245, 249) 12px hidden\n",
                true,
            ),
            case(
                "imagen",
                r#"caja("img").ancho + "x" + caja("img").alto + " " + css("img", "object-fit")"#,
                "320x160 cover\n",
                true,
            ),
        ],
    },
];

const PATHS: &[PathSeed] = &[PathSeed {
    slug: PATH,
    title: "Práctica de HTML y CSS",
    description: "Ejercicios de cada lección de la ruta de HTML y CSS.",
    level: 1,
}];

/// Catálogo de HTML y CSS: solo ejercicios.
pub fn html_css_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "html-css",
            name: "HTML y CSS",
            sdk_command: "chromium",
        },
        paths: PATHS,
        lessons: &[],
        exercises: EXERCISES,
    }
}
