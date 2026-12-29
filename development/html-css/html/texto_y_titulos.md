# Texto y títulos en HTML

## Títulos

Hay seis niveles, de `<h1>` a `<h6>`. Forman el índice de la página.

```html
<h1>Recetas de cocina</h1>
<h2>Postres</h2>
<h3>Flan</h3>
<h3>Arroz con leche</h3>
<h2>Sopas</h2>
```

- Un solo `<h1>`, con el tema de la página.
- Sin saltar niveles: después de un `<h2>` va un `<h3>`.
- El nivel se elige por la jerarquía, no por el tamaño de la letra. El tamaño se cambia
  con CSS.

Quien usa un lector de pantalla se mueve por la página saltando de título en título.

## Párrafos y saltos

```html
<p>Un párrafo agrupa frases sobre una misma idea.</p>
<p>El siguiente empieza en otra línea.</p>

<p>
  Calle Mayor, 5<br>
  28001 Madrid
</p>

<hr>
```

`<br>` parte la línea y solo tiene sentido si el salto es parte del contenido, como en
una dirección o un poema. Para dejar aire entre párrafos se usa CSS. `<hr>` marca un
cambio de tema.

## Énfasis

```html
<p><strong>Atención:</strong> la oferta termina hoy.</p>
<p>No es que <em>pueda</em> venir, es que <em>quiere</em> venir.</p>
<p>Resultados para <mark>teclado</mark>.</p>
<p>Precio: <del>30 €</del> <ins>20 €</ins></p>
```

| Etiqueta | Significado |
|---|---|
| `<strong>` | importante |
| `<em>` | énfasis al leerlo |
| `<mark>` | resaltado por ser relevante ahora |
| `<del>`, `<ins>` | texto quitado y añadido |
| `<small>` | letra pequeña, como un aviso legal |
| `<sub>`, `<sup>` | subíndice y superíndice |

`<b>` e `<i>` también dan negrita y cursiva, pero sin significado. Para una razón solo
visual, usa CSS.

## Citas

```html
<blockquote cite="https://ejemplo.com/ensayo">
  <p>La simplicidad es un requisito de la fiabilidad.</p>
</blockquote>

<p>Como dice el refrán, <q>a buen entendedor, pocas palabras bastan</q>.</p>
<p>Mi novela favorita es <cite>Cien años de soledad</cite>.</p>
```

`<blockquote>` es para un bloque y `<q>`, para una cita dentro de una frase: las comillas
las pone el navegador.

## Código

```html
<p>Ejecuta <code>npm install</code> y pulsa <kbd>Enter</kbd>.</p>

<pre><code>function sumar(a, b) {
  return a + b;
}</code></pre>
```

`<pre>` respeta los espacios y los saltos de línea. Dentro, los `<` se siguen escribiendo
como `&lt;`.

## Fechas y abreviaturas

```html
<p>Publicado el <time datetime="2026-03-15">15 de marzo</time>.</p>
<p>La <abbr title="Organización Mundial de la Salud">OMS</abbr> lo recomienda.</p>
```

`datetime` da la fecha en un formato que entienden los programas.

## Sin significado: span y div

`<span>` marca un trozo de texto y `<div>`, un bloque. No dicen nada sobre el contenido;
sirven para aplicar estilos cuando ninguna otra etiqueta encaja.

```html
<p>Quedan <span class="cantidad">3</span> unidades.</p>
```

## Practica

1. Escribe la receta de un plato con título, secciones y un aviso importante.
2. Copia un artículo corto de un periódico y elige sus niveles de título.
3. Explica con `<code>` y `<pre>` cómo crear una carpeta en la terminal.

Sigue con [enlaces y rutas](enlaces_y_rutas.md).
