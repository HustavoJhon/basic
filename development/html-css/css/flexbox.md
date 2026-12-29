# Flexbox en CSS

Reparte elementos en **una** dirección, en fila o en columna. Se activa en el contenedor y
afecta a sus hijos directos.

```html
<nav class="barra" aria-label="Principal">
  <a href="/">Inicio</a>
  <a href="/blog/">Blog</a>
  <a class="entrar" href="/entrar.html">Entrar</a>
</nav>
```

```css
.barra {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.entrar {
  margin-left: auto;
}
```

`gap` separa los elementos entre sí. `margin-left: auto` ocupa el espacio libre y empuja
el último al extremo.

## Los dos ejes

`flex-direction` decide el eje principal: `row` (por defecto) o `column`.

| Propiedad | Alinea en |
|---|---|
| `justify-content` | el eje principal |
| `align-items` | el eje perpendicular |

Si cambias a `column`, los dos intercambian su efecto. Es la confusión más frecuente.

| `justify-content` | Reparto |
|---|---|
| `flex-start`, `center`, `flex-end` | juntos, al inicio, centro o final |
| `space-between` | los extremos pegados a los bordes |
| `space-evenly` | el mismo espacio en todas partes |

| `align-items` | Efecto |
|---|---|
| `stretch` | todos igual de altos; por defecto |
| `center` | centrados |
| `baseline` | alineados por la línea del texto |

`align-self` cambia uno solo.

## Centrar

```css
.centrado {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100dvh;
}
```

## Crecer y encoger

```css
.buscador {
  display: flex;
  gap: 0.5rem;
}

.buscador input {
  flex: 1;
  min-width: 0;
}

.avatar {
  flex: none;
}
```

| Valor | Significa |
|---|---|
| `flex: 1` | ocupa el espacio libre a partes iguales |
| `flex: 2` | se lleva el doble que un `flex: 1` |
| `flex: none` | conserva su tamaño |
| `flex: 1 1 15rem` | parte de 15rem, crece y encoge |

Por defecto un elemento no encoge por debajo de su contenido. Si un texto largo o un
`input` desborda la fila, la solución suele ser `min-width: 0`.

## Varias líneas

```css
.etiquetas {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.tarjetas {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
}

.tarjetas > * {
  flex: 1 1 15rem;
}
```

Las tarjetas pasan a otra línea cuando no caben con 15rem, sin una sola media query. Las
de la última línea se estiran para llenarla; si quieres que mantengan las columnas, usa
[Grid](grid.md).

## El pie, siempre abajo

```css
body {
  display: flex;
  flex-direction: column;
  min-height: 100dvh;
  margin: 0;
}

main {
  flex: 1;
}
```

`main` crece y empuja el pie al final aunque haya poco contenido.

## El orden visual

`order` y `flex-direction: row-reverse` cambian lo que se ve, pero no el orden del
teclado ni el del lector de pantalla. Si el orden importa, cámbialo en el HTML.

## Practica

1. Haz una barra con el logotipo a la izquierda y los enlaces a la derecha.
2. Haz una lista de comentarios con el avatar fijo y el texto flexible.
3. Completa [Flexbox Froggy](https://flexboxfroggy.com/#es).

Sigue con [Grid](grid.md).
