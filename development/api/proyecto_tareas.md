# Proyecto: una API de tareas

Una API completa y sin dependencias, para ver juntas las piezas: rutas, validación, errores
uniformes, autenticación, permisos y paginación. Funciona con Node, en un solo archivo.

## El contrato

| Método y ruta | Hace | Respuestas |
|---|---|---|
| `GET /tareas?limit=&cursor=` | lista las mías | 200, 401 |
| `POST /tareas` | crea una | 201, 401, 422 |
| `PATCH /tareas/{id}` | cambia título o estado | 200, 401, 404, 422 |
| `DELETE /tareas/{id}` | la borra | 204, 401, 404 |

## El código

```js
import { createServer } from "node:http";

const usuarios = new Map([["token-ada", "ada"], ["token-eva", "eva"]]);
const tareas = new Map();
let siguienteId = 1;

class ErrorApi extends Error {
  constructor(estado, codigo, detalle) {
    super(codigo);
    Object.assign(this, { estado, codigo, detalle });
  }
}

function autenticar(peticion) {
  const token = peticion.headers.authorization?.replace(/^Bearer /, "");
  const usuario = usuarios.get(token);
  if (!usuario) throw new ErrorApi(401, "sin_sesion");
  return usuario;
}

async function leerJson(peticion) {
  let texto = "";
  for await (const trozo of peticion) {
    texto += trozo;
    if (texto.length > 10_000) throw new ErrorApi(413, "demasiado_grande");
  }
  try {
    return JSON.parse(texto);
  } catch {
    throw new ErrorApi(400, "json_invalido");
  }
}

// Solo salen los campos conocidos: nadie puede cambiar el dueño.
function validar(datos, parcial = false) {
  const limpio = {};
  if (datos?.titulo !== undefined || !parcial) {
    const titulo = typeof datos?.titulo === "string" ? datos.titulo.trim() : "";
    if (!titulo) throw new ErrorApi(422, "campo_invalido", "titulo");
    limpio.titulo = titulo;
  }
  if (datos?.hecha !== undefined) {
    if (typeof datos.hecha !== "boolean") throw new ErrorApi(422, "campo_invalido", "hecha");
    limpio.hecha = datos.hecha;
  }
  return limpio;
}

function propia(id, usuario) {
  const tarea = tareas.get(Number(id));
  if (!tarea || tarea.dueno !== usuario) throw new ErrorApi(404, "no_encontrada");
  return tarea;
}

const publica = ({ dueno, ...tarea }) => tarea;

async function atender(peticion) {
  const url = new URL(peticion.url, "http://localhost");
  const [, recurso, id] = url.pathname.split("/");
  if (recurso !== "tareas") throw new ErrorApi(404, "ruta_desconocida");
  const usuario = autenticar(peticion);

  switch (`${peticion.method} ${id ? "una" : "todas"}`) {
    case "GET todas": {
      const limit = Math.min(Math.max(Number(url.searchParams.get("limit")) || 20, 1), 100);
      const cursor = Number(url.searchParams.get("cursor")) || 0;
      const mias = [...tareas.values()].filter((t) => t.dueno === usuario && t.id > cursor);
      const datos = mias.slice(0, limit).map(publica);
      return [200, { datos, siguiente: mias.length > limit ? datos.at(-1).id : null }];
    }
    case "POST todas": {
      const datos = validar(await leerJson(peticion));
      const tarea = { id: siguienteId++, hecha: false, ...datos, dueno: usuario };
      tareas.set(tarea.id, tarea);
      return [201, publica(tarea), { Location: `/tareas/${tarea.id}` }];
    }
    case "PATCH una": {
      const tarea = propia(id, usuario);
      Object.assign(tarea, validar(await leerJson(peticion), true));
      return [200, publica(tarea)];
    }
    case "DELETE una":
      tareas.delete(propia(id, usuario).id);
      return [204];
    default:
      throw new ErrorApi(405, "metodo_no_permitido");
  }
}

const servidor = createServer(async (peticion, respuesta) => {
  let resultado;
  try {
    resultado = await atender(peticion);
  } catch (error) {
    if (!(error instanceof ErrorApi)) console.error(error); // solo en el registro
    const { estado = 500, codigo = "error_interno", detalle } = error;
    resultado = [estado, { codigo, detalle }];
  }
  const [estado, cuerpo, cabeceras] = resultado;
  respuesta.writeHead(estado, { "Content-Type": "application/json", ...cabeceras });
  respuesta.end(cuerpo && JSON.stringify(cuerpo));
});
await new Promise((listo) => servidor.listen(Number(process.env.PORT ?? 0), listo));

// Una vuelta completa, como lo haría un cliente.
const base = `http://localhost:${servidor.address().port}`;
async function pedir(quien, metodo, ruta, datos) {
  const respuesta = await fetch(base + ruta, {
    method: metodo,
    headers: { Authorization: `Bearer token-${quien}` },
    body: datos && JSON.stringify(datos),
  });
  const texto = await respuesta.text();
  return { estado: respuesta.status, cuerpo: texto ? JSON.parse(texto) : null };
}

const creada = await pedir("ada", "POST", "/tareas", { titulo: "Leer", dueno: "eva" });
console.log(creada.cuerpo); // { id: 1, hecha: false, titulo: 'Leer' }
console.log((await pedir("ada", "PATCH", "/tareas/1", { hecha: true })).cuerpo.hecha); // true
console.log((await pedir("eva", "GET", "/tareas/1")).estado); // 405
console.log((await pedir("eva", "DELETE", "/tareas/1")).estado); // 404
console.log((await pedir("nadie", "GET", "/tareas")).estado); // 401
console.log((await pedir("ada", "POST", "/tareas", {})).cuerpo.detalle); // titulo
servidor.close();
```

## Lo importante

- **Todos los errores salen por un único sitio**, con el mismo formato. Lo inesperado se
  registra y al cliente solo le llega «error interno».
- `validar` construye un objeto nuevo: el `dueno` que envió el cliente se ignora.
- `propia` responde 404 ante una tarea ajena: no confirma que existe.

## Ampliaciones

1. Añade `GET /tareas/{id}`, que ahora responde 405.
2. Guarda los datos en SQLite con `node:sqlite`.
3. Añade `ETag` y `If-Match` para no pisar cambios.
4. Limita a 60 peticiones por minuto y usuario.
5. Escribe el [OpenAPI](openapi.md) y las [pruebas](pruebas.md) de cada fila de la tabla.
