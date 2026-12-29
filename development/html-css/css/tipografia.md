# Tipografía en CSS

Una página es sobre todo texto. Con cuatro decisiones ya se lee bien: fuente, tamaño,
interlineado y longitud de línea.

```css
body {
  font-family: system-ui, sans-serif;
  font-size: 1.125rem;
  line-height: 1.6;
}

.texto {
  max-width: 65ch;
}
```

## Fuentes

`font-family` es una lista: se usa la primera disponible. Termina siempre con una
genérica.

| Genérica | Aspecto |
|---|---|
| `sans-serif` | sin remates |
| `serif` | con remates |
| `monospace` | todas las letras igual de anchas |
| `system-ui` | la del sistema operativo |

Los nombres con espacios van entre comillas: `"Fira Sans", sans-serif`.

## Fuentes propias

```css
@font-face {
  font-family: "Inter";
  src: url("/fuentes/inter.woff2") format("woff2");
  font-weight: 100 900;
  font-display: swap;
}

h1,
h2 {
  font-family: "Inter", system-ui, sans-serif;
}
```

- **WOFF2** es el único formato que hace falta hoy.
- `font-weight: 100 900` indica que es una fuente variable, con todos los grosores en un
  solo archivo.
- `font-display: swap` muestra el texto con otra fuente mientras llega la buena.

Cada fuente es una descarga más. Con una o dos basta, y la del sistema no cuesta nada.
Comprueba la licencia antes de usarla.

## Tamaño e interlineado

```css
h1 {
  font-size: clamp(2rem, 1.2rem + 3vw, 3.25rem);
  line-height: 1.1;
  text-wrap: balance;
}

h2 {
  font-size: 1.5rem;
  line-height: 1.25;
}

p {
  text-wrap: pretty;
}
```

- `line-height` va sin unidad, para que se calcule con el tamaño de cada elemento. Entre
  1,5 y 1,7 para textos y cerca de 1,1 para títulos grandes.
- `text-wrap: balance` reparte las líneas de un título; `pretty` evita una palabra sola
  al final de un párrafo. Donde no se admitan, no pasa nada.

## Peso y estilo

| Propiedad | Ejemplos |
|---|---|
| `font-weight` | `400` normal, `700` negrita |
| `font-style` | `italic` |
| `text-transform` | `uppercase`, `capitalize` |
| `letter-spacing` | `0.05em`; útil en mayúsculas pequeñas |
| `text-decoration` | `underline`, `none` |
| `text-align` | `start`, `center`, `end` |

Escribe el texto normal en el HTML y ponlo en mayúsculas con CSS. `start` se adapta a los
idiomas que se escriben de derecha a izquierda. Evita `justify`: deja huecos irregulares.

## Enlaces

```css
a {
  color: #0b57d0;
  text-underline-offset: 0.15em;
}

a:hover {
  text-decoration-thickness: 2px;
}
```

Dentro de un párrafo conserva el subrayado: sin él, quien no distingue bien los colores
no ve el enlace.

## Texto que no cabe

```css
/* Una línea con puntos suspensivos */
.una-linea {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* Tres líneas como máximo */
.tres-lineas {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  overflow: hidden;
}

/* Partir direcciones largas en lugar de desbordar */
.comentario {
  overflow-wrap: anywhere;
}
```

## Jerarquía

No todo puede destacar. Decide qué se lee primero, qué después y qué al final, y usa
pocas herramientas: tamaño, peso y color. Dos o tres niveles suelen bastar.

```css
.precio {
  font-size: 1.5rem;
  font-weight: 700;
}

.nombre {
  font-weight: 600;
}

.detalle {
  font-size: 0.875rem;
  color: #595959;
}
```

## Practica

1. Da estilo a un artículo: fuente, tamaño, interlineado y ancho.
2. Quita el `max-width` y lee el texto en una pantalla ancha.
3. Descarga una fuente variable libre y úsala en los títulos.

Sigue con [modelo de caja](modelo_de_caja.md).
