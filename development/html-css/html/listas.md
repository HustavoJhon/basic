# Listas en HTML

## Sin orden

Para elementos cuyo orden no importa.

```html
<ul>
  <li>Harina</li>
  <li>Huevos</li>
  <li>Leche</li>
</ul>
```

## Ordenadas

Para pasos o clasificaciones: cambiar el orden cambiaría el sentido.

```html
<ol>
  <li>Batir los huevos.</li>
  <li>Añadir la harina.</li>
  <li>Hornear 30 minutos.</li>
</ol>
```

| Atributo | Efecto |
|---|---|
| `start="5"` | empieza a contar en 5 |
| `reversed` | cuenta hacia atrás |
| `type="a"` | usa letras |

No escribas el número a mano: el navegador lo pone y lo corrige si añades un paso.

## Listas dentro de listas

La lista interior va **dentro** del `<li>` al que pertenece.

```html
<ul>
  <li>
    Fruta
    <ul>
      <li>Manzanas</li>
      <li>Peras</li>
    </ul>
  </li>
  <li>Verdura</li>
</ul>
```

Dentro de `<ul>` y `<ol>` solo puede haber `<li>`. Dentro de un `<li>` cabe cualquier
cosa: párrafos, imágenes u otras listas.

## Listas de descripción

Parejas de término y explicación: glosarios, fichas o preguntas frecuentes.

```html
<dl>
  <dt>HTML</dt>
  <dd>Describe el contenido de una página.</dd>

  <dt>CSS</dt>
  <dd>Define su aspecto.</dd>

  <dt>Navegador</dt>
  <dd>Programa que muestra páginas web.</dd>
  <dd>Por ejemplo, Firefox o Chromium.</dd>
</dl>
```

Un `<dt>` puede tener varios `<dd>`, y al revés.

## Menús

Un menú es una lista de enlaces. El lector de pantalla anuncia cuántos hay y permite
saltárselos.

```html
<nav aria-label="Principal">
  <ul>
    <li><a href="/" aria-current="page">Inicio</a></li>
    <li><a href="/blog/">Blog</a></li>
    <li><a href="/contacto.html">Contacto</a></li>
  </ul>
</nav>
```

Los puntos se quitan con CSS (`list-style: none`). `aria-current="page"` indica en qué
página estás.

## Contenido plegable

Para preguntas frecuentes, `<details>` abre y cierra sin JavaScript:

```html
<details>
  <summary>¿Hacéis envíos internacionales?</summary>
  <p>Sí, a toda Europa en cinco días.</p>
</details>

<details open>
  <summary>¿Puedo devolver un pedido?</summary>
  <p>Tienes 30 días desde que lo recibes.</p>
</details>
```

Con el mismo atributo `name` en varios, al abrir uno se cierran los demás.

## Elegir

| Necesitas | Usa |
|---|---|
| varios elementos sin orden | `<ul>` |
| pasos o puestos | `<ol>` |
| término y explicación | `<dl>` |
| datos con varias columnas | [una tabla](tablas.md) |

## Practica

1. Escribe una receta con los ingredientes en `<ul>` y los pasos en `<ol>`.
2. Haz el índice de un libro con capítulos y apartados anidados.
3. Crea un glosario con cinco palabras de esta ruta.

Sigue con [tablas](tablas.md).
