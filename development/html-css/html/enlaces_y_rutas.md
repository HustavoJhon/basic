# Enlaces y rutas en HTML

`<a>` crea un enlace. `href` es el destino.

```html
<p>Consulta la <a href="https://developer.mozilla.org/es/">documentación de MDN</a>.</p>
```

El texto debe entenderse por sí solo. «Descargar el informe» dice adónde lleva; «pincha
aquí», no.

## Rutas

```text
sitio/
├── index.html
├── contacto.html
├── img/
│   └── logo.png
└── blog/
    ├── index.html
    └── primera-entrada.html
```

Desde `blog/primera-entrada.html`:

| `href` | Lleva a |
|---|---|
| `index.html` | `blog/index.html`, en la misma carpeta |
| `../contacto.html` | `contacto.html`, una carpeta más arriba |
| `../img/logo.png` | la imagen |
| `/contacto.html` | `contacto.html`, desde la raíz del sitio |
| `https://ejemplo.com` | otro sitio |

Las rutas que empiezan por `/` necesitan un servidor: si abres el archivo con doble clic,
la raíz es la de tu disco. Para probar en local:

```bash
python3 -m http.server 8000     # y abre http://localhost:8000
```

Los servidores suelen distinguir mayúsculas: `Logo.png` y `logo.png` son archivos
distintos. Escribe los nombres en minúsculas, sin espacios ni tildes.

## Dentro de la página

`#` seguido de un `id` lleva a ese elemento.

```html
<ul>
  <li><a href="#precios">Precios</a></li>
  <li><a href="#contacto">Contacto</a></li>
</ul>

<h2 id="precios">Precios</h2>
<h2 id="contacto">Contacto</h2>
```

También funciona hacia otra página: `contacto.html#mapa`.

## Correo, teléfono y descargas

```html
<ul>
  <li><a href="mailto:hola@ejemplo.com">hola@ejemplo.com</a></li>
  <li><a href="tel:+34910000000">910 000 000</a></li>
  <li><a href="informe.pdf" download>Descargar el informe (PDF, 2 MB)</a></li>
</ul>
```

Indicar el formato y el tamaño evita sorpresas.

## Abrir en otra pestaña

```html
<a href="https://ejemplo.com" target="_blank" rel="noopener">Ejemplo (se abre en otra pestaña)</a>
```

Úsalo poco y avisa: quien navega ya puede abrir una pestaña si quiere. `rel="noopener"`
impide que la página nueva controle la tuya; los navegadores actuales ya lo aplican.

## Enlace o botón

- **Enlace**: lleva a otro sitio. Se puede copiar y abrir en otra pestaña.
- **Botón**: hace algo en la página, como abrir un menú o enviar datos.

Un `<a href="#">` con JavaScript para hacer de botón confunde al teclado y a los lectores
de pantalla. Usa `<button type="button">`.

## Enlazar algo más que texto

```html
<a href="/producto/12">
  <h3>Teclado mecánico</h3>
  <p>80 €</p>
</a>
```

Puede contener casi cualquier cosa, salvo otro enlace o un botón.

## Practica

1. Crea tres páginas enlazadas entre sí, con una de ellas en una carpeta.
2. Añade a una página larga un índice que lleve a cada sección.
3. Corrige tres enlaces «aquí» que encuentres en alguna web.

Sigue con [imágenes](imagenes.md).
