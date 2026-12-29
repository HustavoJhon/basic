# Metadatos y SEO en HTML

El `<head>` no se ve, pero decide cómo aparece la página en un buscador, al compartirla y
en la pestaña del navegador.

```html
<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">

    <title>Pan casero en una hora | Cocina fácil</title>
    <meta name="description" content="Receta de pan casero con cuatro ingredientes, paso a paso y sin amasadora.">
    <link rel="canonical" href="https://ejemplo.com/recetas/pan">

    <link rel="icon" href="/favicon.svg" type="image/svg+xml">
    <meta name="theme-color" content="#7c4a1e">

    <meta property="og:type" content="article">
    <meta property="og:title" content="Pan casero en una hora">
    <meta property="og:description" content="Cuatro ingredientes y sin amasadora.">
    <meta property="og:image" content="https://ejemplo.com/img/pan.jpg">
    <meta property="og:url" content="https://ejemplo.com/recetas/pan">

    <link rel="stylesheet" href="/css/estilos.css">
    <script src="/js/app.js" defer></script>
  </head>
  <body>
    <h1>Pan casero en una hora</h1>
  </body>
</html>
```

| Elemento | Para |
|---|---|
| `<title>` | el titular en el buscador y en la pestaña |
| `description` | el resumen que puede mostrar el buscador |
| `canonical` | la dirección buena si hay varias con el mismo contenido |
| `og:…` | la tarjeta al compartir en redes y mensajería |
| `icon` | el icono de la pestaña |

## Título y descripción

- Distintos en cada página, con lo importante al principio.
- El título, de unos 60 caracteres; la descripción, de unos 150. Lo que sobra se suele
  cortar.
- Describe lo que hay de verdad. El buscador puede cambiar el texto si no encaja.

## Qué ayuda a que te encuentren

1. Contenido útil, escrito con las palabras que usaría quien lo busca.
2. HTML semántico, con títulos claros.
3. Enlaces internos con textos descriptivos.
4. Direcciones legibles: `/recetas/pan` mejor que `/p?id=83`.
5. Que cargue rápido y funcione bien en el móvil.

La etiqueta `keywords` no sirve: los buscadores la ignoran desde hace años.

## Controlar qué se indexa

```html
<meta name="robots" content="noindex">
```

Pide que la página no aparezca en los resultados. No es una medida de seguridad: lo
privado se protege con una contraseña.

En la raíz del sitio, `sitemap.xml` enumera las páginas y `robots.txt` indica por dónde
no deben pasar los rastreadores.

## Cargar CSS y JavaScript

| Forma | Cuándo se ejecuta |
|---|---|
| `<script src>` | detiene la página hasta terminar |
| `<script src defer>` | al acabar de leer el HTML, en orden |
| `<script src async>` | en cuanto llega, sin orden |
| `<script type="module">` | como `defer` |

`defer` es la mejor opción casi siempre. El CSS va en el `<head>`, para que la página no
se vea un instante sin estilos.

## Datos estructurados

Describen el contenido para los buscadores, que pueden mostrar la valoración o el tiempo
de una receta:

```html
<script type="application/ld+json">
  {
    "@context": "https://schema.org",
    "@type": "Recipe",
    "name": "Pan casero",
    "totalTime": "PT1H",
    "recipeIngredient": ["Harina", "Agua", "Levadura", "Sal"]
  }
</script>
```

Deben coincidir con lo que se ve en la página.

## Medir

Lighthouse, en el inspector, puntúa rendimiento, accesibilidad y SEO, y explica cada
fallo. Mídelo en una ventana privada, sin extensiones que alteren el resultado.

## Practica

1. Completa el `<head>` de tu página.
2. Compara los títulos y descripciones de los tres primeros resultados de una búsqueda.
3. Pasa Lighthouse y arregla los avisos de SEO.

Ya tienes el contenido. Sigue con el aspecto: [primeros pasos con CSS](../css/primeros_pasos.md).
