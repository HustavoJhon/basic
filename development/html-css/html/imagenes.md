# Imágenes en HTML

```html
<img src="img/gato.jpg" alt="Gato gris dormido sobre un teclado" width="800" height="600">
```

| Atributo | Para |
|---|---|
| `src` | la ruta del archivo |
| `alt` | el texto que la sustituye |
| `width`, `height` | sus medidas reales en píxeles, sin unidad |

Con las medidas, el navegador reserva el hueco y el texto no salta cuando la imagen
termina de cargar. Para que se adapte al ancho, añade en CSS
`img { max-width: 100%; height: auto; }`.

## Escribir el alt

Lo leen los lectores de pantalla y aparece si la imagen no carga. Describe lo que aporta
la imagen en ese lugar.

| Imagen | `alt` |
|---|---|
| foto de un producto | `Zapatilla roja con suela blanca` |
| logotipo que lleva al inicio | `Inicio` |
| gráfico | el dato principal: `Las ventas subieron un 20 % en 2026` |
| adorno | vacío: `alt=""` |

No empieces por «Imagen de»: ya se anuncia. Nunca quites el atributo; sin él, algunos
lectores leen el nombre del archivo.

## Pie de imagen

```html
<figure>
  <img src="img/puente.jpg" alt="Puente colgante rojo entre la niebla" width="800" height="500">
  <figcaption>El puente, una mañana de julio.</figcaption>
</figure>
```

El `alt` sustituye a la imagen; el pie añade algo para quien también la ve.

## Formatos

| Formato | Para |
|---|---|
| AVIF, WebP | fotos: pesan mucho menos |
| JPEG | fotos, con la mayor compatibilidad |
| PNG | capturas y transparencias |
| SVG | iconos y logotipos: nítidos a cualquier tamaño |

Una foto de cámara puede pesar 8 MB. Redúcela al tamaño en que se va a ver: es lo que más
mejora la velocidad de una página.

## Una versión para cada pantalla

`srcset` ofrece varios tamaños y `sizes` dice cuánto ocupará. El navegador descarga solo
el que le conviene.

```html
<img
  src="img/playa-800.jpg"
  srcset="img/playa-400.jpg 400w, img/playa-800.jpg 800w, img/playa-1600.jpg 1600w"
  sizes="(max-width: 600px) 100vw, 800px"
  alt="Playa vacía al amanecer"
  width="800"
  height="450">
```

Se lee así: en pantallas de hasta 600 px ocupa todo el ancho; en las demás, 800 px.

`<picture>` permite además cambiar de formato o de encuadre:

```html
<picture>
  <source srcset="img/playa.avif" type="image/avif">
  <source srcset="img/playa.webp" type="image/webp">
  <img src="img/playa.jpg" alt="Playa vacía al amanecer" width="800" height="450">
</picture>
```

Se usa el primero que el navegador entienda. El `<img>` es obligatorio.

## Cargar cuando haga falta

```html
<img src="img/pie.jpg" alt="Equipo de la tienda" width="800" height="400" loading="lazy">
```

`loading="lazy"` retrasa la descarga hasta que está cerca de verse. No lo pongas en la
imagen principal, que se ve nada más entrar.

## Permiso de uso

Que una imagen esté en internet no significa que se pueda usar. Hay bancos con licencia
libre, como [Unsplash](https://unsplash.com) o
[Wikimedia Commons](https://commons.wikimedia.org); lee qué pide cada una.

## Practica

1. Añade tres imágenes a tu página y escribe un buen `alt` para cada una.
2. Convierte una foto a WebP y compara lo que pesa.
3. Quita `width` y `height`, recarga con la red limitada en el inspector y observa el salto.

Sigue con [listas](listas.md).
