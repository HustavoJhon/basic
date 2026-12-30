# HTTP por dentro

HTTP es el protocolo de casi todas las API: un mensaje de texto para pedir y otro para
responder.

## La petición

```text
POST /v1/libros?avisar=si HTTP/1.1      ← método, ruta, parámetros
Host: api.ejemplo.com                   ← cabeceras
Content-Type: application/json
Authorization: Bearer eyJhbGciOi…
                                        ← línea en blanco
{"titulo": "Rayuela", "paginas": 600}   ← cuerpo
```

## La respuesta

```text
HTTP/1.1 201 Created
Content-Type: application/json
Location: /v1/libros/42

{"id": 42, "titulo": "Rayuela", "paginas": 600}
```

## Dónde va cada dato

| Lugar | Para | Ejemplo |
|---|---|---|
| Ruta | identificar el recurso | `/libros/42` |
| Parámetros | filtrar, ordenar, paginar | `?autor=7&orden=titulo` |
| Cabeceras | datos sobre el mensaje | idioma, formato, credenciales |
| Cuerpo | el contenido que se envía | el JSON del libro |

Nada secreto en la ruta ni en los parámetros: quedan en registros e historiales.

## Cabeceras que verás a diario

| Cabecera | Significado |
|---|---|
| `Content-Type` | formato de lo que **envío** |
| `Accept` | formato que **quiero recibir** |
| `Authorization` | quién soy |
| `Location` | dónde está lo que se acaba de crear |
| `Cache-Control` | si se puede guardar la respuesta |
| `Retry-After` | cuánto esperar antes de volver a pedir |

## Probarlo sin instalar nada

Un servidor y un cliente en el mismo archivo:

```js
import { createServer } from "node:http";

const servidor = createServer(async (peticion, respuesta) => {
  let cuerpo = "";
  for await (const trozo of peticion) cuerpo += trozo;
  const libro = JSON.parse(cuerpo);
  respuesta.writeHead(201, {
    "Content-Type": "application/json",
    Location: "/libros/42",
  });
  respuesta.end(JSON.stringify({ id: 42, ...libro }));
});
await new Promise((listo) => servidor.listen(0, listo));

const url = `http://localhost:${servidor.address().port}/libros`;
const respuesta = await fetch(url, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ titulo: "Rayuela" }),
});
console.log(respuesta.status); // 201
console.log(respuesta.headers.get("location")); // /libros/42
console.log(await respuesta.json()); // { id: 42, titulo: 'Rayuela' }
servidor.close();
```

En la terminal, `curl -i` muestra las cabeceras de la respuesta y `curl -v` también las de la
petición.

## Sin memoria

Cada petición se entiende sola: el servidor no recuerda la anterior. Por eso las credenciales
viajan **en todas**. A cambio, cualquier copia del servidor puede atender cualquier petición.

## HTTPS

Es HTTP dentro de un canal cifrado (TLS). Impide leer o cambiar los mensajes por el camino.
En una API pública no es opcional: sin él, cualquiera en la red copia el token.

## Error común

`fetch` no falla con un 404 o un 500: solo si no hubo respuesta. Hay que mirar
`respuesta.ok` antes de usar el contenido.

Sigue con los [estilos de API](estilos.md).
