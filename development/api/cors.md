# CORS

El navegador impide que una página lea respuestas de otro **origen**: la combinación de
protocolo, dominio y puerto. `http://localhost:3000` y `http://localhost:8080` son orígenes
distintos. **CORS** son las cabeceras con las que un servidor dice «a este sí».

## A quién protege

A los **usuarios**, no al servidor. Sin esa regla, cualquier web que visites podría leer tu
correo usando tu sesión. `curl`, una app móvil u otro servidor no aplican CORS: por eso la
misma petición funciona en la terminal y falla en el navegador.

## Petición simple

```text
Navegador → GET /libros            Origin: https://tienda.com
Servidor  ← 200                    Access-Control-Allow-Origin: https://tienda.com
```

Si falta la cabecera, la petición **llegó y se ejecutó**, pero la página no puede leer la
respuesta.

## Petición previa

Con `PUT`, `DELETE`, JSON o cabeceras propias, el navegador pregunta antes con `OPTIONS`
(*preflight*):

```text
OPTIONS /libros/42
Origin: https://tienda.com
Access-Control-Request-Method: DELETE

204 No Content
Access-Control-Allow-Origin: https://tienda.com
Access-Control-Allow-Methods: GET, POST, DELETE
Access-Control-Allow-Headers: Content-Type, Authorization
Access-Control-Max-Age: 600
```

`Max-Age` evita repetir la pregunta durante diez minutos.

## En el servidor

```js
import { createServer } from "node:http";

const permitidos = new Set(["https://tienda.com", "http://localhost:3000"]);

const servidor = createServer((peticion, respuesta) => {
  const origen = peticion.headers.origin;
  respuesta.setHeader("Vary", "Origin");
  if (permitidos.has(origen)) {
    respuesta.setHeader("Access-Control-Allow-Origin", origen);
    respuesta.setHeader("Access-Control-Allow-Methods", "GET, POST, DELETE");
    respuesta.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");
  }
  if (peticion.method === "OPTIONS") return respuesta.writeHead(204).end();
  respuesta.end("ok");
});
await new Promise((listo) => servidor.listen(0, listo));

const url = `http://localhost:${servidor.address().port}`;
const pedir = (Origin) => fetch(url, { method: "OPTIONS", headers: { Origin } });
const buena = await pedir("https://tienda.com");
const mala = await pedir("https://otra.com");
console.log(buena.headers.get("access-control-allow-origin")); // https://tienda.com
console.log(mala.headers.get("access-control-allow-origin")); // null
servidor.close();
```

`Vary: Origin` avisa a las cachés de que la respuesta cambia según quién pregunta.

## Con cookies

Hace falta `Access-Control-Allow-Credentials: true` en el servidor y
`fetch(url, { credentials: "include" })` en el cliente. Con credenciales no se admite `*`: hay
que nombrar el origen.

## Errores comunes

- **Repetir cualquier `Origin` recibido** y permitir credenciales: equivale a quitar la
  protección. Usa una lista.
- Creer que CORS impide llamar a la API. Para eso están la autenticación y los permisos.
- Que un error 500 llegue sin las cabeceras: el navegador habla de CORS y oculta el fallo
  real. Mira el registro del servidor.
- Intentar arreglarlo en el cliente con `mode: "no-cors"`: devuelve una respuesta que no se
  puede leer.

Sigue con la [caché HTTP](cache_http.md).
