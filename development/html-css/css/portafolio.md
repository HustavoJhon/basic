# Un portafolio con HTML y CSS

Una página personal completa que usa casi todo lo aprendido. Primero intenta hacerla con
los requisitos y después compara con esta solución.

## Requisitos

- Cabecera con navegación, presentación, proyectos, contacto y pie.
- De 320 px a una pantalla ancha, sin desplazamiento lateral.
- Modo claro y oscuro según el sistema.
- Se puede recorrer con el teclado y respeta quien pide menos movimiento.
- Sin JavaScript ni librerías.

## Por dónde empezar

1. Escribe **todo el HTML** y léelo sin estilos. Debe entenderse.
2. Define colores y espacios como variables.
3. Da estilo a la versión de móvil.
4. Ensancha la ventana y añade lo que haga falta.
5. Revisa teclado, contraste y Lighthouse.

## index.html

```html
<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Ada Pérez, desarrolladora web</title>
    <meta name="description" content="Portafolio de Ada Pérez: páginas rápidas y accesibles.">
    <link rel="stylesheet" href="estilos.css">
  </head>
  <body>
    <a class="saltar" href="#contenido">Saltar al contenido</a>

    <header class="cabecera">
      <div class="columna barra">
        <a class="marca" href="/">Ada Pérez</a>
        <nav aria-label="Principal">
          <ul class="menu">
            <li><a href="#proyectos">Proyectos</a></li>
            <li><a href="#contacto">Contacto</a></li>
          </ul>
        </nav>
      </div>
    </header>

    <main id="contenido" class="columna" tabindex="-1">
      <section class="presentacion">
        <h1>Hago páginas que cargan rápido y cualquiera puede usar</h1>
        <p>Desarrolladora web en Lima. Me gustan el HTML bien escrito y los detalles.</p>
        <a class="boton" href="#contacto">Escríbeme</a>
      </section>

      <section aria-labelledby="proyectos">
        <h2 id="proyectos">Proyectos</h2>
        <ul class="proyectos">
          <li class="proyecto">
            <h3><a href="proyectos/recetas.html">Recetario</a></h3>
            <p>Recetas con buscador y versión para imprimir.</p>
            <p class="tecnicas">HTML · CSS</p>
          </li>
          <li class="proyecto">
            <h3><a href="proyectos/clima.html">El tiempo</a></h3>
            <p>La previsión de la semana de un vistazo.</p>
            <p class="tecnicas">JavaScript · API</p>
          </li>
          <li class="proyecto">
            <h3><a href="proyectos/tareas.html">Tareas</a></h3>
            <p>Una lista sencilla que funciona sin conexión.</p>
            <p class="tecnicas">TypeScript</p>
          </li>
        </ul>
      </section>

      <section aria-labelledby="contacto">
        <h2 id="contacto">Contacto</h2>
        <form class="formulario" action="/contacto" method="post">
          <p>
            <label for="correo">Tu correo</label>
            <input type="email" id="correo" name="correo" required autocomplete="email">
          </p>
          <p>
            <label for="mensaje">Mensaje</label>
            <textarea id="mensaje" name="mensaje" rows="5" required></textarea>
          </p>
          <button class="boton" type="submit">Enviar</button>
        </form>
      </section>
    </main>

    <footer class="columna pie">
      <p><small>© 2026 Ada Pérez</small></p>
    </footer>
  </body>
</html>
```

## estilos.css

```css
:root {
  color-scheme: light dark;

  --fondo: light-dark(#fbf9f4, #1d2021);
  --superficie: light-dark(#ffffff, #282828);
  --texto: light-dark(#28251f, #ebdbb2);
  --texto-suave: light-dark(#625c50, #bdae93);
  --borde: light-dark(#ddd6c8, #504945);
  --acento: light-dark(#8f3f0b, #fabd2f);
  --sobre-acento: light-dark(#ffffff, #1d2021);
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

html {
  scroll-padding-top: 5rem;
}

body {
  display: flex;
  flex-direction: column;
  min-height: 100dvh;
  margin: 0;
  background: var(--fondo);
  color: var(--texto);
  font-family: system-ui, sans-serif;
  font-size: 1.0625rem;
  line-height: 1.6;
}

main {
  flex: 1;
}

main:focus {
  outline: none;
}

h1,
h2,
h3 {
  line-height: 1.2;
  text-wrap: balance;
}

h1 {
  max-width: 20ch;
  margin: 0;
  font-size: clamp(2rem, 1.2rem + 4vw, 3.75rem);
}

h2 {
  margin-block: 4rem 1.5rem;
  font-size: 1.75rem;
}

a {
  color: var(--acento);
  text-underline-offset: 0.2em;
}

:focus-visible {
  outline: 3px solid var(--acento);
  outline-offset: 3px;
}

.columna {
  width: min(100% - 2rem, 64rem);
  margin-inline: auto;
}

.saltar {
  position: absolute;
  top: -5rem;
  left: 1rem;
  z-index: 2;
  padding: 0.5rem 1rem;
  background: var(--superficie);
}

.saltar:focus {
  top: 1rem;
}

.cabecera {
  position: sticky;
  top: 0;
  z-index: 1;
  background: var(--fondo);
  border-bottom: 1px solid var(--borde);
}

.barra {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0 1.5rem;
  padding-block: 0.5rem;
}

.marca {
  color: inherit;
  font-weight: 700;
  text-decoration: none;
}

.menu {
  display: flex;
  gap: 1.25rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.menu a {
  display: inline-block;
  padding-block: 0.5rem;
}

.presentacion {
  padding-block: clamp(3rem, 10vw, 7rem) 1rem;
}

.presentacion p {
  max-width: 50ch;
  color: var(--texto-suave);
  font-size: 1.25rem;
}

.boton {
  display: inline-block;
  padding: 0.65rem 1.25rem;
  border: 0;
  border-radius: 0.4rem;
  background: var(--acento);
  color: var(--sobre-acento);
  font: inherit;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
}

.boton:hover {
  background: color-mix(in oklch, var(--acento), var(--texto) 20%);
}

.proyectos {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(17rem, 100%), 1fr));
  gap: 1.25rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.proyecto {
  position: relative;
  padding: 1.5rem;
  border: 1px solid var(--borde);
  border-radius: 0.6rem;
  background: var(--superficie);
}

.proyecto h3,
.proyecto p {
  margin: 0 0 0.5rem;
}

/* El enlace del título cubre la tarjeta entera */
.proyecto a::after {
  content: "";
  position: absolute;
  inset: 0;
}

.proyecto:hover {
  border-color: var(--acento);
}

.tecnicas {
  color: var(--texto-suave);
  font-size: 0.9rem;
}

.formulario {
  max-width: 32rem;
}

.formulario label {
  display: block;
  margin-bottom: 0.25rem;
  font-weight: 600;
}

.formulario input,
.formulario textarea {
  width: 100%;
  padding: 0.6rem 0.75rem;
  border: 1px solid var(--texto-suave);
  border-radius: 0.4rem;
  background: var(--superficie);
  color: inherit;
  font: inherit;
}

.pie {
  margin-top: 4rem;
  padding-block: 1.5rem;
  border-top: 1px solid var(--borde);
  color: var(--texto-suave);
}

@media (prefers-reduced-motion: no-preference) {
  html {
    scroll-behavior: smooth;
  }

  .boton,
  .proyecto {
    transition: background-color 150ms ease-out, border-color 150ms ease-out;
  }
}
```

## De dónde sale cada cosa

| En la página | Lección |
|---|---|
| secciones y encabezados | [HTML semántico](../html/html_semantico.md) |
| formulario | [formularios](../html/formularios.md) |
| saltar al contenido | [accesibilidad](../html/accesibilidad.md) |
| cabecera pegajosa y tarjeta pulsable | [posicionamiento](posicionamiento.md) |
| barra | [Flexbox](flexbox.md) |
| proyectos sin media queries | [Grid](grid.md) |
| modo oscuro | [variables y temas](variables_y_temas.md) |

El formulario necesita un servidor que reciba los datos. Mientras no lo tengas, cambia el
bloque por un enlace `mailto:`.

## Publicarlo

[GitHub Pages](https://pages.github.com) sirve páginas estáticas gratis:

1. Sube los archivos a un repositorio, con `index.html` en la raíz.
2. En Settings → Pages, elige la rama `main` como origen.
3. En un minuto estará en `https://usuario.github.io/repositorio/`.

En esa dirección el sitio no está en la raíz del dominio. Por eso conviene enlazar con
rutas relativas, y cambiar el `href="/"` de la marca por `href="./"`.

## Cómo seguir

1. Cambia los textos, los colores y los proyectos por los tuyos.
2. Añade una página de detalle para un proyecto.
3. Consigue más de 90 en las cuatro notas de Lighthouse.
4. Añade un botón de tema con [JavaScript](../../javascript/README.md).
