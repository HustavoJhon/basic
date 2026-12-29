# Variables y temas en CSS

Una variable, o propiedad personalizada, empieza por dos guiones y se lee con `var()`.

```css
:root {
  --color-marca: #0b57d0;
  --espacio: 1rem;
  --radio: 0.5rem;
}

.boton {
  background: var(--color-marca);
  padding: calc(var(--espacio) / 2) var(--espacio);
  border-radius: var(--radio);
}
```

`:root` es el elemento `<html>`: definidas ahí, valen en toda la página. Cambiar la marca
es cambiar una línea.

## Se heredan

Una variable se puede redefinir en una parte de la página, y todo lo de dentro usa el
nuevo valor.

```css
.boton {
  --fondo: #0b57d0;
  background: var(--fondo);
  color: white;
}

.boton.peligro {
  --fondo: #b3261e;
}

.boton.discreto {
  --fondo: #555;
}
```

La variante solo cambia el dato; las reglas no se repiten.

`var(--fondo, gray)` usa `gray` si la variable no existe.

## Nombres por función

Conviene nombrar para qué sirve y no qué color es: `--color-texto` sigue teniendo sentido
en modo oscuro; `--gris-oscuro`, no.

```css
:root {
  --azul-60: #0b57d0;
  --gris-10: #f5f5f5;
  --gris-90: #1f1f1f;

  --color-fondo: var(--gris-10);
  --color-texto: var(--gris-90);
  --color-acento: var(--azul-60);
}
```

Las primeras son la paleta; las segundas, las que se usan en los componentes.

## Modo oscuro

`light-dark()` reúne los dos valores. `color-scheme` indica qué modos admite la página y
adapta también los campos y las barras de desplazamiento.

```css
:root {
  color-scheme: light dark;

  --color-fondo: light-dark(#ffffff, #1d2021);
  --color-texto: light-dark(#1f1f1f, #ebdbb2);
  --color-borde: light-dark(#d0d0d0, #504945);
  --color-acento: light-dark(#0b57d0, #83a598);
}

body {
  background: var(--color-fondo);
  color: var(--color-texto);
}

a {
  color: var(--color-acento);
}
```

Sigue la preferencia del sistema sin JavaScript. En navegadores más antiguos se consigue
lo mismo redefiniendo las variables dentro de `@media (prefers-color-scheme: dark)`.

En oscuro, evita el blanco puro sobre negro puro, que cansa, y comprueba el contraste
otra vez: un acento que va bien en claro puede quedar apagado.

## Dejar elegir

Un atributo en `<html>` fija el modo por encima del sistema:

```css
:root[data-tema="claro"] {
  color-scheme: light;
}

:root[data-tema="oscuro"] {
  color-scheme: dark;
}
```

```html
<button type="button" id="tema">Cambiar tema</button>

<script>
  const raiz = document.documentElement;
  const guardado = localStorage.getItem("tema");
  if (guardado) raiz.dataset.tema = guardado;

  document.querySelector("#tema").addEventListener("click", () => {
    const sistema = matchMedia("(prefers-color-scheme: dark)").matches ? "oscuro" : "claro";
    const actual = raiz.dataset.tema ?? sistema;
    raiz.dataset.tema = actual === "oscuro" ? "claro" : "oscuro";
    localStorage.setItem("tema", raiz.dataset.tema);
  });
</script>
```

## Escalas

Con unos pocos valores para espacios y textos, la página se ve ordenada y se decide más
rápido.

```css
:root {
  --espacio-1: 0.25rem;
  --espacio-2: 0.5rem;
  --espacio-3: 1rem;
  --espacio-4: 2rem;
  --espacio-5: 4rem;

  --texto-s: 0.875rem;
  --texto-m: 1rem;
  --texto-l: 1.5rem;
  --texto-xl: 2.5rem;
}
```

## Anidar reglas

CSS permite escribir unas reglas dentro de otras. `&` es el selector de fuera.

```css
.tarjeta {
  padding: 1rem;

  &:hover {
    border-color: var(--color-acento);
  }

  & h3 {
    margin: 0;
  }

  @media (width >= 48rem) {
    padding: 2rem;
  }
}
```

Con uno o dos niveles basta: anidar más crea selectores difíciles de anular.

## Un límite

`var()` no funciona en la condición de una media query: `@media (width >= var(--corte))`
no se cumple nunca.

## Practica

1. Saca a variables los colores y espacios de tu página.
2. Añade modo oscuro con `light-dark()`.
3. Crea tres variantes de botón que solo cambien variables.

Sigue con [transiciones y animaciones](transiciones_y_animaciones.md).
