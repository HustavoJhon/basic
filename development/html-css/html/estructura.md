# Estructura de una página HTML

Un archivo HTML es texto con **etiquetas** que dicen qué es cada parte. Guarda esto como
`index.html` y ábrelo en el navegador:

```html
<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Mi primera página</title>
  </head>
  <body>
    <h1>Hola, mundo</h1>
    <p>Esta es mi primera página.</p>
  </body>
</html>
```

| Parte | Para |
|---|---|
| `<!doctype html>` | indica que es HTML moderno; siempre va en la primera línea |
| `<html lang="es">` | contiene todo y declara el idioma |
| `<head>` | datos sobre la página; no se ven en ella |
| `<meta charset>` | que las tildes y la `ñ` salgan bien |
| `<meta name="viewport">` | que se adapte al ancho del móvil |
| `<title>` | el texto de la pestaña y de los buscadores |
| `<body>` | lo que se ve |

## Elementos

Un elemento tiene etiqueta de apertura, contenido y etiqueta de cierre:

```html
<p>Un párrafo.</p>
```

Algunos no tienen contenido y no se cierran: `<img>`, `<br>`, `<hr>`, `<input>`,
`<meta>` y `<link>`.

## Atributos

Dan información adicional en la etiqueta de apertura, con la forma `nombre="valor"`.

```html
<p id="aviso" class="destacado importante">Cerrado por vacaciones.</p>
<button type="button" disabled>Comprar</button>
```

- `id` es un nombre único en toda la página.
- `class` agrupa elementos para darles estilo. Admite varias, separadas por espacios.
- `disabled` no necesita valor: basta con que esté.

## Anidar

Los elementos se colocan unos dentro de otros. Se cierran en orden inverso al de
apertura:

```html
<p>Un texto con <strong>una parte <em>importante</em></strong>.</p>
```

Esto forma un árbol, el **DOM**, que es lo que manejan CSS y JavaScript. La sangría no
cambia nada para el navegador, pero ayuda a leerlo.

## Espacios y comentarios

Varios espacios y saltos de línea seguidos cuentan como un solo espacio. Para separar
cosas se usan elementos o CSS, no espacios.

```html
<!-- Esto es un comentario: no se ve, pero cualquiera puede leerlo -->
<p>Una    frase
   en dos líneas.</p>
```

## Caracteres especiales

| Se escribe | Se ve |
|---|---|
| `&lt;` | `<` |
| `&gt;` | `>` |
| `&amp;` | `&` |
| `&nbsp;` | un espacio que no se parte entre líneas |

## El inspector

Pulsa `F12` o usa «Inspeccionar» con el botón derecho. Muestra el árbol de la página y
permite cambiarlo al vuelo, sin tocar el archivo. El navegador corrige los errores en
silencio, así que lo que ves ahí puede no coincidir con lo que escribiste.

## Practica

1. Crea la página con tu nombre como título y un párrafo sobre ti.
2. Quita el `</h1>` y observa en el inspector cómo lo arregla el navegador.
3. Muestra en la página el texto `<p>hola</p>` tal cual.

Sigue con [texto y títulos](texto_y_titulos.md).
