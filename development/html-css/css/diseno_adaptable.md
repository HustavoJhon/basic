# Diseño adaptable (responsive) en CSS

Una misma página debe funcionar en un móvil, en una tableta y en una pantalla grande. El
primer paso está en el HTML; sin esta línea, el móvil finge ser un ordenador y encoge
todo:

```html
<meta name="viewport" content="width=device-width, initial-scale=1">
```

## Primero, lo fluido

Muchos diseños se adaptan sin condiciones si se evitan los tamaños fijos:

```css
.columna {
  width: min(100% - 2rem, 70rem);
  margin-inline: auto;
}

img {
  max-width: 100%;
  height: auto;
}

.tarjetas {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr));
  gap: clamp(1rem, 3vw, 2rem);
}
```

## Media queries

Aplican reglas solo si se cumple una condición.

```css
.disposicion {
  display: grid;
  gap: 1.5rem;
}

@media (width >= 48rem) {
  .disposicion {
    grid-template-columns: 1fr 18rem;
  }
}
```

Empezar por el móvil (*mobile first*) sale más corto: una columna es lo que hace el
navegador solo, y se va añadiendo cuando hay sitio.

`(width >= 48rem)` es lo mismo que `(min-width: 48rem)`, la forma que verás en código
anterior.

**¿Dónde pongo el corte?** Donde el diseño deje de verse bien, no en la medida de un
modelo de teléfono. Estrecha la ventana hasta que algo se rompa: ahí va.

## Más que el ancho

```css
@media (hover: hover) {
  .tarjeta:hover {
    box-shadow: 0 4px 12px rgb(0 0 0 / 20%);
  }
}

@media (prefers-color-scheme: dark) {
  body {
    background: #1d2021;
    color: #ebdbb2;
  }
}

@media (prefers-reduced-motion: reduce) {
  * {
    animation: none;
    transition: none;
  }
}

@media print {
  nav,
  footer {
    display: none;
  }
}
```

| Condición | Se cumple si |
|---|---|
| `hover: hover` | hay ratón; en táctil no existe pasar por encima |
| `pointer: coarse` | se maneja con el dedo |
| `prefers-color-scheme: dark` | el sistema está en modo oscuro |
| `prefers-reduced-motion: reduce` | se ha pedido menos movimiento |
| `print` | se está imprimiendo |

## Container queries

Una tarjeta puede estar en una columna estrecha dentro de una pantalla ancha. Lo que
importa entonces es el ancho de **su contenedor**:

```css
.zona {
  container-type: inline-size;
}

.ficha {
  display: grid;
  gap: 1rem;
}

@container (width >= 30rem) {
  .ficha {
    grid-template-columns: 10rem 1fr;
  }
}
```

El elemento que se mide es el contenedor y los que cambian son sus descendientes: no se
puede consultar a sí mismo. Usa media queries para la página y container queries para las
piezas que se reutilizan.

## Cómodo para el dedo

- Zonas para tocar de unos 44 × 44 px, con separación entre ellas.
- Texto de los campos de 16 px como mínimo: con menos, Safari en iPhone amplía la página
  al entrar en ellos.
- Nada que solo funcione al pasar el ratón por encima.
- Nunca bloquees el zoom con `user-scalable=no`.

```css
.boton {
  min-height: 2.75rem;
  padding: 0.5rem 1rem;
}
```

## Comprobarlo

El modo de dispositivo del inspector (`Ctrl+Mayús+M`) simula anchos y orientaciones.
Prueba los intermedios, no solo los predefinidos, y desde 320 px. Después, abre la página
en un teléfono de verdad.

## Practica

1. Convierte una página de dos columnas en una sola para el móvil.
2. Haz una tarjeta que cambie según su contenedor y ponla en dos sitios distintos.
3. Imprime tu página en PDF y quita con `@media print` lo que sobre.

Sigue con [variables y temas](variables_y_temas.md).
