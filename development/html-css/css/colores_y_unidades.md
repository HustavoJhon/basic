# Colores y unidades en CSS

## Formas de escribir un color

```css
.muestras {
  color: tomato;
  background-color: #1d2021;
  border-color: rgb(204 36 29);
  outline-color: hsl(200 80% 40%);
  text-decoration-color: oklch(65% 0.2 30);
}
```

| Forma | Ventaja |
|---|---|
| nombre | rápida para probar |
| `#rrggbb` | la que dan los programas de diseño |
| `hsl(tono saturación luz)` | fácil de ajustar a mano |
| `oklch(luz croma tono)` | la luz se corresponde con lo que se percibe |

En `oklch`, dos colores con la misma luz se ven igual de claros. Sirve para crear
paletas: cambias el tono y el contraste se mantiene parecido.

## Transparencia

Se añade detrás de una barra. `opacity` afecta a todo el elemento, incluido su texto.

```css
.velo {
  background-color: rgb(0 0 0 / 50%);
}

.desactivado {
  opacity: 0.5;
}
```

## Mezclar y degradar

```css
.boton {
  background-color: royalblue;
}

.boton:hover {
  background-color: color-mix(in oklch, royalblue, black 15%);
}

.portada {
  background-image: linear-gradient(135deg, #7c3aed, #ec4899);
}
```

## Contraste

El texto necesita al menos 4,5 a 1 con su fondo. El gris `#999` sobre blanco se queda en
2,8: muy visto, pero difícil de leer. `#666` llega a 5,7. El selector de color del
inspector muestra el valor.

## Unidades

| Unidad | Relativa a | Buena para |
|---|---|---|
| `px` | nada | bordes y sombras |
| `rem` | el tamaño de letra de la página | texto y espacios |
| `em` | el tamaño de letra del elemento | espacios que crecen con su texto |
| `%` | el contenedor | anchos |
| `vw`, `vh` | la ventana | secciones a pantalla completa |
| `dvh` | la ventana, según las barras del móvil | altura completa en móviles |
| `ch` | el ancho del `0` | longitud de las líneas |
| `fr` | el espacio libre | columnas de [Grid](grid.md) |

`1rem` son 16 px salvo que la persona haya elegido otro tamaño en su navegador. Con el
texto en `px` se ignora esa preferencia; con `rem` se respeta.

```css
.boton {
  font-size: 1.125rem;
  padding: 0.5em 1em;
  border: 1px solid;
  border-radius: 0.25em;
}

.boton.grande {
  font-size: 1.5rem;
}
```

Como el relleno está en `em`, el botón grande crece entero al cambiar solo la letra.

## Calcular y limitar

```css
.contenido {
  width: calc(100% - 2rem);
}

.columna {
  width: min(100% - 2rem, 70ch);
  margin-inline: auto;
}

h1 {
  font-size: clamp(1.75rem, 1rem + 3vw, 3rem);
}
```

- `calc` mezcla unidades. Los signos `+` y `-` necesitan espacios alrededor.
- `min` toma el valor más pequeño: la columna ocupa el ancho disponible hasta 70
  caracteres.
- `clamp(mínimo, ideal, máximo)` hace que el título crezca con la ventana sin pasarse.

## Practica

1. Crea tres botones de colores distintos con la misma luz en `oklch`.
2. Aumenta el tamaño de letra del navegador y compara un texto en `px` con otro en `rem`.
3. Comprueba el contraste de los textos de tu página.

Sigue con [tipografía](tipografia.md).
