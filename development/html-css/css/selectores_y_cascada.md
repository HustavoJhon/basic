# Selectores y cascada en CSS

## Selectores básicos

| Selector | Elige |
|---|---|
| `p` | todos los `<p>` |
| `.tarjeta` | los que tienen `class="tarjeta"` |
| `#menu` | el que tiene `id="menu"` |
| `[type="email"]` | los que tienen ese atributo |
| `*` | todos |

Lo normal es dar estilo con **clases**: se reutilizan y son fáciles de anular.

## Combinar

```css
/* Descendiente: a cualquier profundidad */
.tarjeta p {
  margin: 0;
}

/* Hijo directo */
.menu > li {
  display: inline-block;
}

/* El hermano que va justo después */
h2 + p {
  font-size: 1.1rem;
}

/* Las dos clases a la vez, sin espacio */
.boton.primario {
  background: navy;
}

/* Varios selectores para la misma regla */
h1,
h2,
h3 {
  line-height: 1.2;
}
```

`.boton.primario` y `.boton .primario` no son lo mismo: el segundo busca un `.primario`
**dentro** de un `.boton`.

## Estados y posiciones

```css
a:hover {
  color: crimson;
}

button:focus-visible {
  outline: 3px solid orange;
}

li:first-child {
  font-weight: bold;
}

tr:nth-child(even) {
  background: #f4f4f4;
}

button:not(.primario) {
  background: none;
}

.campo:has(input:user-invalid) {
  color: crimson;
}
```

`:has()` elige un elemento por lo que contiene: ese último da color a todo el campo
cuando su `input` tiene un error.

## Pseudoelementos

Dan estilo a una parte del elemento o añaden algo decorativo.

```css
.cita::before {
  content: "“";
  font-size: 3rem;
}

p::first-letter {
  font-size: 2em;
}

::selection {
  background: gold;
}
```

`::before` y `::after` no aparecen sin `content`. No pongas ahí información importante.

## Qué regla gana

Si dos reglas dan valores distintos a la misma propiedad, decide la **cascada**, en este
orden:

1. **Importancia**: `!important` gana a lo demás.
2. **Capas**: las reglas en `@layer` pierden ante las que no están en ninguna.
3. **Especificidad**: el selector más concreto.
4. **Orden**: la última escrita.

La especificidad se cuenta en tres columnas: ids, clases y etiquetas. Se comparan de
izquierda a derecha.

| Selector | Ids | Clases | Etiquetas |
|---|---|---|---|
| `p` | 0 | 0 | 1 |
| `.aviso` | 0 | 1 | 0 |
| `main .aviso p` | 0 | 1 | 2 |
| `#menu a` | 1 | 0 | 1 |

`#menu a` gana a cualquier número de clases. Las pseudoclases y los atributos cuentan
como clases. Un `style` en el HTML gana a todos los selectores.

```html
<p id="saludo" class="aviso">¿De qué color soy?</p>
```

```css
#saludo {
  color: green;
}

.aviso {
  color: red;
}

p {
  color: blue;
}
```

Sale verde, aunque sea la primera regla.

## Evitar peleas

- Usa selectores cortos, de una sola clase.
- Evita los `id` en el CSS.
- No uses `!important` para ganar: la próxima vez necesitarás otro. Busca en el inspector
  qué regla te gana y por qué.
- `:where()` agrupa selectores sin sumar especificidad; va bien para estilos base.

Las capas ponen orden en proyectos grandes. Las últimas de la lista tienen prioridad:

```css
@layer base, componentes;

@layer base {
  a {
    color: teal;
  }
}

@layer componentes {
  .boton {
    color: white;
  }
}
```

## Herencia

Las propiedades del texto (`color`, `font-family`, `line-height`) pasan a los elementos
de dentro. Las de caja (`margin`, `padding`, `border`) no.

| Valor | Hace |
|---|---|
| `inherit` | toma el del padre |
| `initial` | el valor inicial de la propiedad |
| `unset` | hereda si es heredable; si no, el inicial |
| `revert` | vuelve al estilo del navegador |

Por eso `font-family` se pone una vez en `body`.

## Practica

1. Da color a las filas alternas de una tabla.
2. Calcula la especificidad de `.menu li a:hover` y de `#pie a`.
3. Provoca un conflicto entre dos reglas y resuélvelo sin `!important`.

Sigue con [colores y unidades](colores_y_unidades.md).
