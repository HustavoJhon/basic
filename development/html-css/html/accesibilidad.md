# Accesibilidad en HTML

Una página accesible la puede usar cualquiera: con un lector de pantalla, solo con el
teclado, con poca vista, con una mano ocupada o a pleno sol. La mayor parte se consigue
usando bien el HTML de las lecciones anteriores.

## La base

- `lang` en `<html>`, para que se lea con la pronunciación correcta.
- Un `<title>` distinto en cada página.
- Títulos en orden, sin saltos.
- `alt` en las imágenes y `<label>` en los campos.
- `<button>` para acciones y `<a>` para ir a otro sitio.

## Teclado

Suelta el ratón y recorre tu página:

| Tecla | Hace |
|---|---|
| `Tab`, `Mayús+Tab` | avanzar y retroceder |
| `Enter` | seguir un enlace o pulsar un botón |
| `Espacio` | pulsar un botón o marcar una casilla |
| flechas | moverse entre opciones de un `radio` |
| `Esc` | cerrar un diálogo |

Comprueba que se llega a todo, que el orden tiene sentido y que **siempre se ve** dónde
estás. No quites el contorno del foco; si no te gusta, mejóralo:

```css
:focus-visible {
  outline: 3px solid #1a5fb4;
  outline-offset: 2px;
}
```

`tabindex="0"` hace que un elemento reciba el foco. Un número mayor altera el orden de
toda la página: evítalo.

## Saltar al contenido

Quien usa el teclado no debería cruzar todo el menú en cada página.

```html
<body>
  <a class="saltar" href="#contenido">Saltar al contenido</a>
  <header>
    <p>Mi sitio</p>
  </header>
  <main id="contenido" tabindex="-1">
    <h1>Noticias</h1>
  </main>
</body>
```

```css
.saltar {
  position: absolute;
  left: 1rem;
  top: -4rem;
}

.saltar:focus {
  top: 1rem;
}
```

Solo aparece al llegar a él con el tabulador.

## Color

- El texto necesita un contraste de al menos **4,5 a 1** con su fondo; 3 a 1 si es
  grande. El inspector lo muestra al elegir un color.
- El color no puede ser la única señal. Un campo con error necesita también un texto, y
  un enlace dentro de un párrafo, su subrayado.

## ARIA

Son atributos que añaden información para los lectores de pantalla.

| Atributo | Para |
|---|---|
| `aria-label` | dar nombre a algo que no tiene texto |
| `aria-labelledby` | tomar el nombre de otro elemento |
| `aria-describedby` | añadir una explicación |
| `aria-expanded` | decir si un menú está abierto |
| `aria-hidden="true"` | ocultar un adorno |
| `role="status"` | leer un mensaje cuando aparece |

```html
<button type="button" aria-expanded="false" aria-controls="menu">Menú</button>
<ul id="menu" hidden>
  <li><a href="/">Inicio</a></li>
</ul>

<p role="status">Se ha guardado el borrador.</p>
```

La primera regla de ARIA es no usarlo si ya hay una etiqueta que lo hace. ARIA cambia lo
que se anuncia, no lo que ocurre: `role="button"` en un `<div>` no lo hace pulsable. Y
`aria-expanded` hay que actualizarlo con JavaScript.

## Texto solo para lectores de pantalla

`display: none` oculta para todo el mundo. Esta clase oculta solo a la vista:

```css
.solo-lector {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
```

## Cómo comprobarlo

1. Recorre la página con el teclado.
2. Amplía al 200 %: nada se debe cortar ni solapar.
3. Pasa [Lighthouse](https://developer.chrome.com/docs/lighthouse) o
   [axe](https://www.deque.com/axe/) en el inspector. Detectan solo una parte de los
   problemas.
4. Prueba un lector de pantalla: Orca en Linux, NVDA en Windows, VoiceOver en macOS y
   TalkBack en Android.

## Practica

1. Usa una web conocida solo con el teclado y apunta dónde te atascas.
2. Añade a tu página el enlace para saltar al contenido.
3. Pasa Lighthouse y corrige lo que encuentre.

Sigue con [metadatos y SEO](metadatos_y_seo.md).
