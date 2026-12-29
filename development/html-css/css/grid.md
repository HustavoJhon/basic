# Grid en CSS

Coloca elementos en **filas y columnas** a la vez. El contenedor define la rejilla y los
hijos la van llenando.

```css
.galeria {
  display: grid;
  grid-template-columns: 1fr 1fr 1fr;
  gap: 1rem;
}
```

`fr` es una parte del espacio libre. `200px 1fr` deja una columna fija y otra con el
resto; `2fr 1fr`, una el doble de ancha que la otra. `repeat(3, 1fr)` evita repetir.

## Columnas que se adaptan solas

La receta más útil de Grid:

```css
.productos {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr));
  gap: 1.5rem;
}
```

Caben tantas columnas de al menos 16rem como permita el ancho, y se reparten lo que
sobra. En un móvil queda una; en una pantalla ancha, cinco.

`auto-fit` estira las tarjetas si hay pocas. `auto-fill` reserva los huecos vacíos.

## Zonas con nombre

Dibuja la página con texto. Cada fila es una línea y un punto deja un hueco.

```html
<div class="pagina">
  <header>Cabecera</header>
  <nav aria-label="Secciones">Menú</nav>
  <main>Contenido</main>
  <footer>Pie</footer>
</div>
```

```css
.pagina {
  display: grid;
  grid-template-areas:
    "cabecera cabecera"
    "menu     contenido"
    "pie      pie";
  grid-template-columns: 14rem 1fr;
  grid-template-rows: auto 1fr auto;
  min-height: 100dvh;
}

.pagina > header {
  grid-area: cabecera;
}

.pagina > nav {
  grid-area: menu;
}

.pagina > main {
  grid-area: contenido;
}

.pagina > footer {
  grid-area: pie;
}

@media (max-width: 40rem) {
  .pagina {
    grid-template-areas:
      "cabecera"
      "menu"
      "contenido"
      "pie";
    grid-template-columns: 1fr;
    grid-template-rows: auto auto 1fr auto;
  }
}
```

En pantallas estrechas se dibuja de otra forma sin tocar el HTML.

## Ocupar varias celdas

```css
.destacado {
  grid-column: span 2;
  grid-row: span 2;
}

.a-lo-ancho {
  grid-column: 1 / -1;
}
```

Los números son **líneas**, no columnas: tres columnas tienen cuatro líneas. `-1` es la
última.

## Alinear

| Propiedad | Alinea |
|---|---|
| `justify-items` | cada elemento en su celda, en horizontal |
| `align-items` | cada elemento en su celda, en vertical |
| `justify-content`, `align-content` | toda la rejilla dentro del contenedor |
| `place-items` | las dos primeras a la vez |

Centrar cualquier cosa son dos líneas:

```css
.centro {
  display: grid;
  place-items: center;
}
```

## Superponer

Dos elementos en la misma celda se solapan sin usar `position`:

```css
.portada {
  display: grid;
}

.portada > * {
  grid-area: 1 / 1;
}

.portada > h1 {
  place-self: end center;
}
```

## Alinear entre tarjetas

`subgrid` hace que los hijos usen las filas del contenedor. Los títulos, textos y precios
de tarjetas distintas quedan a la misma altura.

```css
.tarjetas {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
}

.tarjeta {
  display: grid;
  grid-row: span 3;
  grid-template-rows: subgrid;
}
```

## ¿Flexbox o Grid?

| Situación | Usa |
|---|---|
| una fila o una columna: menús, botones | Flexbox |
| filas y columnas alineadas | Grid |
| el contenido decide los tamaños | Flexbox |
| la rejilla decide los tamaños | Grid |

Se combinan sin problema: Grid para la página y Flexbox para lo de dentro.

El inspector dibuja la rejilla con sus líneas: pulsa la etiqueta `grid` junto al elemento.

## Practica

1. Haz una galería que se adapte sola, con una foto que ocupe dos columnas.
2. Maqueta una página con cabecera, menú lateral, contenido y pie.
3. Completa [Grid Garden](https://cssgridgarden.com/#es).

Sigue con [diseño adaptable](diseno_adaptable.md).
