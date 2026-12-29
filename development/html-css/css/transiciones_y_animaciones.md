# Transiciones y animaciones en CSS

El movimiento sirve para explicar un cambio: qué ha aparecido, de dónde viene o que se ha
recibido una pulsación. Si no explica nada, sobra.

## Transiciones

Suavizan el paso de un valor a otro.

```css
.boton {
  background: #0b57d0;
  transition: background-color 150ms ease-out, transform 150ms ease-out;
}

.boton:hover {
  background: #0842a0;
}

.boton:active {
  transform: scale(0.97);
}
```

El orden es: propiedad, duración, curva y retraso. La transición va en el estado normal,
no en `:hover`; así funciona a la ida y a la vuelta.

Nombra las propiedades. `transition: all` anima también lo que no querías.

## Curvas y tiempos

| Curva | Para |
|---|---|
| `ease-out` | lo que aparece o responde |
| `ease-in` | lo que se va |
| `ease-in-out` | lo que se mueve de un sitio a otro |
| `linear` | giros continuos |

Entre 100 y 300 ms suele bastar. Más tiempo se percibe como lentitud, sobre todo en algo
que se repite.

## Transformaciones

```css
.muestra {
  transform: translateY(-4px) rotate(3deg) scale(1.05);
}
```

Cambian cómo se dibuja un elemento sin mover a los demás. Junto con `opacity`, son lo más
barato de animar. `width`, `height`, `top` o `margin` obligan a recalcular la página en
cada fotograma y pueden ir a tirones.

## Animaciones

`@keyframes` describe los pasos. No necesitan un cambio de estado para empezar.

```css
@keyframes aparecer {
  from {
    opacity: 0;
    transform: translateY(1rem);
  }
}

.aviso {
  animation: aparecer 250ms ease-out both;
}

@keyframes girar {
  to {
    rotate: 1turn;
  }
}

.cargando {
  width: 2rem;
  aspect-ratio: 1;
  border: 3px solid #ccc;
  border-top-color: #0b57d0;
  border-radius: 50%;
  animation: girar 800ms linear infinite;
}
```

| Propiedad | Controla |
|---|---|
| `animation-delay` | cuánto espera |
| `animation-iteration-count` | cuántas veces; `infinite` para siempre |
| `animation-direction` | `alternate` va y vuelve |
| `animation-fill-mode` | `both` conserva el estado inicial y el final |
| `animation-play-state` | `paused` la detiene |

Si falta `from` o `to`, se usa el estado actual del elemento.

## Entrar desde display: none

Un elemento oculto con `display: none` no tiene un estado desde el que partir.
`@starting-style` se lo da:

```css
dialog {
  opacity: 0;
  transition: opacity 200ms, display 200ms allow-discrete, overlay 200ms allow-discrete;
}

dialog[open] {
  opacity: 1;

  @starting-style {
    opacity: 0;
  }
}
```

`allow-discrete` mantiene el diálogo visible hasta que termina de desvanecerse. En un
navegador que no lo admita, aparece y desaparece de golpe, pero funciona.

## Respetar a quien prefiere menos movimiento

A algunas personas el movimiento les marea. El sistema permite pedir menos, y la página
debe hacer caso:

```css
@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation-duration: 0.01ms;
    animation-iteration-count: 1;
    transition-duration: 0.01ms;
    scroll-behavior: auto;
  }
}
```

Otra forma es la contraria: escribir las animaciones dentro de
`@media (prefers-reduced-motion: no-preference)`.

Lo que se mueve solo durante más de cinco segundos necesita un botón para pararlo, y nada
debe parpadear más de tres veces por segundo: puede provocar crisis epilépticas.

## Depurar

El panel Animaciones del inspector las muestra a cámara lenta y permite cambiar la curva.

## Practica

1. Añade a tus botones una respuesta al pasar por encima y otra al pulsar.
2. Haz que las tarjetas aparezcan una tras otra con `animation-delay`.
3. Activa «reducir movimiento» en tu sistema y comprueba tu página.

Sigue con el proyecto final, [un portafolio](portafolio.md).
