# Primeros pasos con CSS

## Una regla

```css
h1 {
  color: darkblue;
  font-size: 2rem;
}
```

El **selector** (`h1`) dice a qué se aplica. Entre llaves van las **declaraciones**: una
propiedad, dos puntos, un valor y punto y coma.

## Enlazar la hoja de estilos

Crea dos archivos en la misma carpeta. `index.html`:

```html
<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Probar CSS</title>
    <link rel="stylesheet" href="estilos.css">
  </head>
  <body>
    <h1>Mi página</h1>
    <p class="entrada">Una introducción destacada.</p>
    <p>Un párrafo normal con <a href="#">un enlace</a>.</p>
  </body>
</html>
```

`estilos.css`:

```css
body {
  max-width: 60ch;
  margin: 2rem auto;
  padding: 0 1rem;
  font-family: system-ui, sans-serif;
  line-height: 1.6;
}

.entrada {
  font-size: 1.25rem;
  color: #555;
}

a:hover {
  text-decoration-thickness: 3px;
}
```

Con esas pocas líneas la página ya se lee bien. Úsala para probar los ejemplos de las
siguientes lecciones.

## Tres formas de añadir CSS

| Forma | Cuándo |
|---|---|
| archivo con `<link>` | siempre que puedas: sirve para todas las páginas |
| `<style>` en el `<head>` | pruebas o una página suelta |
| `style="color: red"` | casi nunca: no se reutiliza y cuesta anularlo |

## Lo que ya viene puesto

El navegador trae sus estilos: márgenes en los párrafos, enlaces azules, títulos grandes.
Cambian un poco de uno a otro, y por eso muchos proyectos empiezan igualando lo básico:

```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
}

img,
video {
  display: block;
  max-width: 100%;
  height: auto;
}

button,
input,
select,
textarea {
  font: inherit;
}
```

Cada línea se explica en las lecciones que siguen.

## Los errores no avisan

CSS ignora lo que no entiende y continúa. Esta regla solo aplica la segunda línea:

```text
p {
  colr: red;
  font-weight: bold;
}
```

El inspector (`F12`) es la herramienta principal: elige un elemento y verás las reglas
que se le aplican, las tachadas que han perdido y las que tienen un error. Puedes
cambiar valores ahí mismo hasta dar con el bueno.

Si nada cambia, comprueba en la pestaña Red que `estilos.css` no da un 404.

## Comentarios

```css
/* Los comentarios de CSS van así; // no funciona */
.aviso {
  color: crimson;
}
```

## Practica

1. Crea los dos archivos y cambia los colores.
2. Escribe mal una propiedad y encuéntrala en el inspector.
3. Cambia desde el inspector el `max-width` hasta que te guste.

Sigue con [selectores y cascada](selectores_y_cascada.md).
