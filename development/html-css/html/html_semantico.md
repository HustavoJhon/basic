# HTML semántico

Una página hecha solo con `<div>` se ve igual, pero no dice qué es cada parte. Las
etiquetas semánticas lo dicen a los lectores de pantalla, a los buscadores y a quien lee
el código.

```html
<body>
  <header>
    <a href="/">Mi blog</a>
    <nav aria-label="Principal">
      <ul>
        <li><a href="/articulos/">Artículos</a></li>
        <li><a href="/sobre-mi.html">Sobre mí</a></li>
      </ul>
    </nav>
  </header>

  <main>
    <h1>Artículos</h1>

    <article>
      <h2>Aprender HTML</h2>
      <p>Publicado el <time datetime="2026-01-10">10 de enero</time>.</p>
      <p>Lo primero es la estructura…</p>
    </article>

    <aside>
      <h2>Te puede interesar</h2>
      <p>Una guía de CSS para empezar.</p>
    </aside>
  </main>

  <footer>
    <p><small>© 2026 Mi blog</small></p>
  </footer>
</body>
```

## Las partes de una página

| Etiqueta | Contiene |
|---|---|
| `<header>` | la cabecera de la página o de un artículo |
| `<nav>` | un grupo importante de enlaces |
| `<main>` | el contenido principal; solo uno visible |
| `<article>` | algo que tendría sentido publicado aparte |
| `<section>` | una parte temática, con su título |
| `<aside>` | contenido relacionado pero secundario |
| `<footer>` | el pie de la página o de un artículo |

## ¿article, section o div?

1. ¿Se entendería fuera de esta página, como una noticia, un comentario o un producto?
   `<article>`.
2. ¿Es una parte con un título propio? `<section>`.
3. ¿Solo necesitas agrupar para dar estilo? `<div>`.

```html
<section aria-labelledby="opiniones">
  <h2 id="opiniones">Opiniones</h2>

  <article>
    <h3>Muy cómodo</h3>
    <p>Lo uso a diario.</p>
  </article>
  <article>
    <h3>Buen precio</h3>
    <p>Llegó en dos días.</p>
  </article>
</section>
```

`aria-labelledby` da nombre a la sección usando su propio título.

## Usar cada cosa para lo suyo

El navegador ya da comportamiento a los elementos. Imitarlos con un `<div>` obliga a
rehacerlo todo:

| `<button>` incluye | `<div onclick>` |
|---|---|
| recibe el foco con el tabulador | no |
| se activa con Enter y Espacio | no |
| se anuncia como botón | no |
| se puede desactivar | no |

Otros elementos que evitan código: `<details>` para plegar, `<dialog>` para ventanas,
`<progress>` para el avance y `<time>` para fechas.

## Ventanas de diálogo

```html
<button type="button" commandfor="borrar" command="show-modal">Borrar cuenta</button>

<dialog id="borrar" aria-labelledby="borrar-titulo">
  <h2 id="borrar-titulo">¿Borrar la cuenta?</h2>
  <p>No se puede deshacer.</p>
  <form method="dialog">
    <button type="submit" value="no">Cancelar</button>
    <button type="submit" value="si">Borrar</button>
  </form>
</dialog>
```

El navegador se ocupa del foco, de la tecla `Esc` y de bloquear lo de detrás.
`command` y `commandfor` son recientes; donde no funcionen, se abre desde JavaScript con
`dialogo.showModal()`.

## Comprobarlo

Desactiva el CSS: en Firefox, menú Ver → Estilo de página → Sin estilo. Si la página
sigue teniendo un orden lógico y se entiende, la estructura es buena.

## Practica

1. Dibuja en papel las partes de una web que uses y ponle una etiqueta a cada una.
2. Reescribe con etiquetas semánticas una página hecha con `<div>`.
3. Marca una receta como `<article>`, con cabecera, secciones y pie.

Sigue con [formularios](formularios.md).
