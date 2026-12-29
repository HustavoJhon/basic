# Posicionamiento en CSS

Los elementos se colocan uno tras otro: es el **flujo normal**. `position` saca a uno de
su sitio.

| Valor | Se coloca respecto a | Deja su hueco |
|---|---|---|
| `static` | el flujo; es el valor inicial | sí |
| `relative` | su propio sitio | sí |
| `absolute` | el antecesor posicionado más cercano | no |
| `fixed` | la ventana | no |
| `sticky` | el flujo, hasta que llega a un límite | sí |

`top`, `right`, `bottom`, `left` y la forma corta `inset` lo mueven. En un elemento
`static` no hacen nada.

## relative y absolute juntos

El uso más habitual: algo encima de una esquina.

```html
<article class="producto">
  <span class="oferta">−20 %</span>
  <h3>Teclado</h3>
</article>
```

```css
.producto {
  position: relative;
  padding: 2rem;
  border: 1px solid #ccc;
}

.oferta {
  position: absolute;
  top: 0.5rem;
  right: 0.5rem;
}
```

Sin el `relative` del padre, la etiqueta se iría a la esquina de la página.

## Cubrir por completo

```css
.portada {
  position: relative;
  isolation: isolate;
  color: white;
}

.portada::before {
  content: "";
  position: absolute;
  inset: 0;
  background: rgb(0 0 0 / 50%);
  z-index: -1;
}
```

`inset: 0` pone los cuatro lados a cero. `isolation` se explica más abajo.

## sticky

Una cabecera que se queda arriba al desplazarse:

```css
.cabecera {
  position: sticky;
  top: 0;
  background: white;
}
```

Si no funciona, revisa dos cosas: que tenga `top` y que ningún antecesor lleve
`overflow: hidden` o `auto`. Solo se pega mientras su contenedor está a la vista.

Al saltar a una sección, la cabecera puede tapar el título. Se corrige con:

```css
html {
  scroll-padding-top: 5rem;
}
```

## fixed

```css
.ayuda {
  position: fixed;
  right: 1rem;
  bottom: 1rem;
}
```

Siempre a la vista. En el móvil ocupa un espacio valioso y puede tapar botones: úsalo
poco.

## z-index

Decide quién queda delante cuando dos elementos se solapan. Solo actúa en elementos
posicionados y en los hijos de Flexbox y Grid.

Algunos elementos crean un **contexto de apilamiento**: sus hijos se ordenan entre ellos
y nunca salen de ahí. Por eso un `z-index: 9999` puede quedar detrás de un `2`: su padre
está debajo.

Crean contexto, entre otros:

- un elemento posicionado con `z-index`;
- `opacity` menor que 1;
- `transform` o `filter`;
- `isolation: isolate`, que no hace nada más.

Define pocos niveles y dales nombre:

```css
:root {
  --capa-cabecera: 10;
  --capa-menu: 20;
  --capa-aviso: 30;
}

.menu {
  position: absolute;
  z-index: var(--capa-menu);
}
```

`<dialog>` abierto como modal se dibuja por encima de todo sin `z-index`.

## Centrar encima de algo

```css
.cartel {
  position: absolute;
  inset: 0;
  margin: auto;
  width: fit-content;
  height: fit-content;
}
```

Si no hay que superponer, [Flexbox](flexbox.md) y [Grid](grid.md) son más sencillos.

## No para maquetar

Colocar una página entera con `absolute` obliga a conocer cada medida y se rompe en
cuanto cambia un texto. Úsalo para lo que de verdad se superpone.

## Practica

1. Pon un contador en la esquina de un icono de carrito.
2. Haz una cabecera pegajosa y añade enlaces a secciones.
3. Crea dos contextos de apilamiento y comprueba que un `z-index` alto no escapa del suyo.

Sigue con [Flexbox](flexbox.md).
