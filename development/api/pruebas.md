# Probar una API

Las pruebas más útiles de una API la usan como un cliente: hacen una petición real y miran
la respuesta. No les importa cómo está escrita por dentro, así que sobreviven a los cambios.

## Qué comprobar en cada ruta

1. El caso normal: código, cuerpo y lo que quedó guardado.
2. Datos incorrectos: 400 o 422 con el campo que falla.
3. Lo que no existe: 404.
4. Sin sesión: 401. Con otro usuario: 403 o 404.

La cuarta es la que más se olvida y la más peligrosa.

## Con el probador de Node

```js
import { createServer } from "node:http";
import { test, before, after } from "node:test";
import assert from "node:assert/strict";

function crearApi() {
  const libros = new Map([[1, { id: 1, titulo: "Rayuela" }]]);
  return createServer(async (peticion, respuesta) => {
    const enviar = (estado, datos) => {
      respuesta.writeHead(estado, { "Content-Type": "application/json" });
      respuesta.end(JSON.stringify(datos));
    };
    if (peticion.method === "POST" && peticion.url === "/libros") {
      let texto = "";
      for await (const trozo of peticion) texto += trozo;
      const { titulo } = JSON.parse(texto);
      if (!titulo) return enviar(422, { campo: "titulo" });
      const libro = { id: libros.size + 1, titulo };
      libros.set(libro.id, libro);
      return enviar(201, libro);
    }
    const libro = libros.get(Number(peticion.url.split("/")[2]));
    return libro ? enviar(200, libro) : enviar(404, { codigo: "no_encontrado" });
  });
}

let servidor, base;
before(async () => {
  servidor = crearApi();
  await new Promise((listo) => servidor.listen(0, listo)); // puerto libre
  base = `http://localhost:${servidor.address().port}`;
});
after(() => servidor.close());

const crear = (datos) =>
  fetch(`${base}/libros`, { method: "POST", body: JSON.stringify(datos) });

test("lo creado se puede leer", async () => {
  const creado = await crear({ titulo: "Ficciones" });
  assert.equal(creado.status, 201);
  const { id } = await creado.json();
  const leido = await fetch(`${base}/libros/${id}`);
  assert.equal((await leido.json()).titulo, "Ficciones");
});

test("sin título se rechaza y dice qué falta", async () => {
  const respuesta = await crear({});
  assert.equal(respuesta.status, 422);
  assert.equal((await respuesta.json()).campo, "titulo");
});

test("un libro que no existe da 404", async () => {
  assert.equal((await fetch(`${base}/libros/99`)).status, 404);
});
```

Se ejecuta con `node --test`.

## La base de datos

Usa la misma que en producción, en un contenedor. Una distinta en memoria acepta cosas que la
real rechaza. Para que las pruebas no se estorben, cada una empieza con datos limpios o
deshace su transacción al acabar.

## Los servicios de otros

No llames a la pasarela de pago desde las pruebas: sustitúyela por un doble que responda lo
que necesites, también errores y tardanzas. Aparte, una prueba suelta contra su entorno de
prácticas avisa si cambió el contrato.

## Pruebas de carga

`k6`, `autocannon` u `oha` lanzan muchas peticiones. Mira el **percentil 95**, no la media: si
la media es 100 ms pero el 5 % espera 4 segundos, uno de cada veinte se desespera. Hazlo
siempre contra un servidor tuyo.

## Error común

Comprobar solo el código. Un 200 con el cuerpo vacío pasa la prueba y rompe la web.

Sigue con las [versiones](diseno_rest.md#6-versiones) y [OpenAPI](openapi.md).
