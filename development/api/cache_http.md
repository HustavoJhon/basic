# Caché HTTP

La petición más rápida es la que no se hace. Con unas cabeceras, el navegador, un proxy o una
CDN pueden reutilizar una respuesta.

## Cuánto dura: Cache-Control

| Valor | Efecto |
|---|---|
| `max-age=60` | vale 60 segundos sin preguntar |
| `no-cache` | se guarda, pero hay que preguntar antes de usarla |
| `no-store` | no se guarda en ningún sitio |
| `private` | solo el navegador del usuario, no una CDN |
| `public` | también las compartidas |
| `immutable` | no cambiará nunca |

`no-cache` no significa «no guardar». Para datos sensibles, `no-store`.

## Preguntar si cambió: ETag

El servidor envía una huella del contenido. El cliente la devuelve y, si sigue igual, recibe
un **304** sin cuerpo:

```text
GET /libros/42                 → 200   ETag: "a1b2"   {…}
GET /libros/42
If-None-Match: "a1b2"          → 304   (sin cuerpo)
```

```js
import { createServer } from "node:http";
import { createHash } from "node:crypto";

let libro = { id: 42, titulo: "Rayuela" };
const servidor = createServer((peticion, respuesta) => {
  const cuerpo = JSON.stringify(libro);
  const etag = `"${createHash("sha256").update(cuerpo).digest("hex").slice(0, 12)}"`;
  respuesta.setHeader("ETag", etag);
  respuesta.setHeader("Cache-Control", "no-cache");
  if (peticion.headers["if-none-match"] === etag) return respuesta.writeHead(304).end();
  respuesta.end(cuerpo);
});
await new Promise((listo) => servidor.listen(0, listo));
const url = `http://localhost:${servidor.address().port}`;

const primera = await fetch(url);
const etag = primera.headers.get("etag");
const pedir = () => fetch(url, { headers: { "If-None-Match": etag } });
console.log((await pedir()).status); // 304
libro = { ...libro, titulo: "Bestiario" };
console.log((await pedir()).status); // 200
servidor.close();
```

## No pisar cambios ajenos

La misma huella evita que dos personas se sobrescriban. Quien edita envía la versión que
tenía:

```text
PUT /libros/42
If-Match: "a1b2"
→ 412 Precondition Failed     si alguien lo cambió antes
```

## Receta habitual

- **Archivos con huella en el nombre** (`app.9f3c.js`): `max-age=31536000, immutable`. Si
  cambian, cambia el nombre.
- **HTML:** `no-cache`, para que siempre apunte a los archivos nuevos.
- **Catálogo público:** `public, max-age=60`.
- **Datos del usuario:** `private, no-cache`, o `no-store` si son delicados.

## Error común

Poner `public` a una respuesta que depende de quién pregunta: la CDN enseñará los datos de
uno a otro. Si varía por una cabecera, dilo con `Vary`.

Sigue con [límites y reintentos](limites.md).
