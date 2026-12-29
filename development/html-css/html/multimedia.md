# Multimedia y contenido incrustado en HTML

## Vídeo

```html
<video controls width="640" height="360" poster="img/portada.jpg" preload="metadata">
  <source src="video/demo.webm" type="video/webm">
  <source src="video/demo.mp4" type="video/mp4">
  <track kind="captions" src="video/demo.es.vtt" srclang="es" label="Español" default>
  <p>Tu navegador no reproduce vídeo. <a href="video/demo.mp4">Descárgalo</a>.</p>
</video>
```

| Parte | Para |
|---|---|
| `controls` | mostrar los botones; sin él no hay forma de pararlo |
| `poster` | la imagen que se ve antes de empezar |
| `preload="metadata"` | descargar solo la duración y el tamaño |
| `<source>` | varios formatos; se usa el primero compatible |
| `<track>` | subtítulos |

Los navegadores bloquean el vídeo que se reproduce solo con sonido. Uno decorativo
necesita `autoplay muted loop playsinline`, y conviene ofrecer una forma de pararlo.

## Subtítulos

Un archivo `.vtt` es texto con tiempos:

```text
WEBVTT

00:00.000 --> 00:03.000
Hola, bienvenidos.

00:03.500 --> 00:06.000
[Suena música]
Hoy vamos a crear una página.
```

Los usan personas sordas, quien mira el vídeo sin sonido y quien está aprendiendo el
idioma. Incluyen también los sonidos importantes.

## Audio

```html
<audio controls src="audio/episodio-1.mp3"></audio>
<p><a href="episodio-1-transcripcion.html">Leer la transcripción</a></p>
```

Para un pódcast, la transcripción cumple el papel de los subtítulos.

## iframe

Muestra otra página dentro de la tuya: un mapa, un vídeo de una plataforma o una
demostración.

```html
<iframe
  src="https://www.openstreetmap.org/export/embed.html?bbox=-3.71,40.41,-3.69,40.42"
  title="Mapa de la tienda en el centro de Madrid"
  width="600"
  height="400"
  loading="lazy"></iframe>
```

- `title` es obligatorio en la práctica: dice qué contiene a quien no lo ve.
- `loading="lazy"` evita cargarlo antes de llegar a él.
- Muchas webs impiden que se las incruste; en ese caso, enlázalas.

Lo incrustado puede recoger datos de tus visitas y suele pesar mucho. Para un vídeo,
una imagen que enlace a él es a menudo suficiente.

Con contenido en el que no confías, limita lo que puede hacer:

```html
<iframe src="demo.html" title="Demostración" sandbox="allow-scripts"></iframe>
```

`sandbox` sin valor lo bloquea casi todo; cada palabra añade un permiso.

## SVG

Un gráfico escrito con etiquetas. Dentro del HTML se le puede dar color con CSS.

```html
<button type="button" aria-label="Buscar">
  <svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2">
    <circle cx="10" cy="10" r="6"></circle>
    <line x1="15" y1="15" x2="21" y2="21"></line>
  </svg>
</button>
```

`currentColor` toma el color del texto. El icono se oculta a los lectores de pantalla
porque el botón ya tiene nombre.

## Que se adapte al ancho

```css
video,
iframe {
  width: 100%;
  max-width: 640px;
  height: auto;
  aspect-ratio: 16 / 9;
}
```

## Practica

1. Añade un vídeo propio con portada y subtítulos de tres frases.
2. Incrusta un mapa con su `title`.
3. Dibuja con SVG un semáforo: un rectángulo y tres círculos.

Sigue con [accesibilidad](accesibilidad.md).
