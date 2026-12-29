# Modelo de caja en CSS

Cada elemento es una caja con cuatro capas, de dentro afuera:

```text
┌───────────── margin ─────────────┐  separa de los demás; transparente
│ ┌─────────── border ───────────┐ │
│ │ ┌──────── padding ─────────┐ │ │  aire interior; con el fondo del elemento
│ │ │        contenido         │ │ │
│ │ └──────────────────────────┘ │ │
│ └──────────────────────────────┘ │
└──────────────────────────────────┘
```

```css
.tarjeta {
  padding: 1rem;
  border: 1px solid #ccc;
  border-radius: 0.5rem;
  margin: 1rem;
}
```

El inspector dibuja esta caja con las medidas de cada capa.

## box-sizing

Por defecto, `width` mide solo el contenido: con `width: 300px`, 20 px de relleno y 1 px
de borde, la caja ocupa 342 px. Con `border-box`, `width` lo incluye todo y ocupa 300.

```css
*,
*::before,
*::after {
  box-sizing: border-box;
}
```

Ponlo al principio de todos tus proyectos.

## Escribir los lados

```css
.lados {
  margin: 1rem; /* los cuatro */
  margin: 1rem 2rem; /* vertical, horizontal */
  margin: 1rem 2rem 3rem 4rem; /* arriba, derecha, abajo, izquierda */
}

.un-lado {
  margin-top: 1rem;
  padding-inline: 2rem; /* izquierda y derecha */
  padding-block: 1rem; /* arriba y abajo */
}
```

## Centrar un bloque

```css
.pagina {
  max-width: 60rem;
  margin-inline: auto;
  padding-inline: 1rem;
}
```

`auto` reparte el espacio que sobra a los lados. Hace falta un ancho limitado: un bloque
que ya lo ocupa todo no tiene nada que repartir.

## Márgenes que se juntan

Dos márgenes verticales vecinos no se suman: queda el mayor. Entre un párrafo con
`margin-bottom: 2rem` y otro con `margin-top: 1rem` hay 2rem.

También pasa entre un padre sin relleno ni borde y su primer hijo: el margen «se sale».
No ocurre dentro de Flexbox ni de Grid, donde se separa con `gap`.

## Bloque y en línea

| `display` | Empieza línea | Respeta `width` y `height` | Ejemplos |
|---|---|---|---|
| `block` | sí | sí | `<p>`, `<div>`, `<h1>` |
| `inline` | no | no | `<a>`, `<strong>`, `<span>` |
| `inline-block` | no | sí | `<button>` |
| `none` | desaparece | | |

Un enlace con aspecto de botón necesita `inline-block` para que su relleno separe de
verdad de las líneas de arriba y abajo.

`visibility: hidden` oculta pero conserva el hueco.

## Tamaños

```css
.imagen {
  width: 100%;
  max-width: 40rem;
  aspect-ratio: 16 / 9;
  object-fit: cover;
}

.aviso {
  min-height: 5rem;
}
```

- `max-width` es más seguro que `width`: en una pantalla pequeña la caja encoge.
- Evita `height` fijo en cajas con texto: si crece, se sale. Usa `min-height`.
- `object-fit: cover` llena la caja recortando la imagen, sin deformarla.

## Lo que desborda

| `overflow` | Hace |
|---|---|
| `visible` | se sale, por defecto |
| `hidden` | lo corta |
| `auto` | añade desplazamiento si hace falta |

Si la página se mueve hacia los lados en el móvil, algo es más ancho que la pantalla.
Para encontrarlo:

```css
* {
  outline: 1px solid red;
}
```

`outline` no ocupa espacio, así que no altera lo que buscas.

## Sombras

```css
.elevada {
  box-shadow: 0 2px 8px rgb(0 0 0 / 15%);
}
```

Los valores son: desplazamiento horizontal, vertical, difuminado y color.

## Practica

1. Haz una tarjeta con imagen, título y texto, de 20rem como máximo.
2. Calcula lo que ocupa una caja con y sin `border-box`; confírmalo en el inspector.
3. Centra una columna de texto en la página.

Sigue con [posicionamiento](posicionamiento.md).
