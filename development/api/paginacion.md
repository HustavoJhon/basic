# Paginar bien

Devolver una lista entera funciona con 50 elementos y tumba el servidor con 500 000. Toda
lista que pueda crecer necesita un límite, también cuando el cliente no lo pide.

## Por página: limit y offset

```text
GET /pedidos?limit=20&offset=40     → del 41 al 60
```

Fácil y permite saltar a la página 7, pero tiene dos problemas:

- **Lento al final:** para saltar 100 000 filas, la base de datos las recorre.
- **Se descoloca:** si entra un pedido nuevo mientras lees, ves repetido el último.

```js
let pedidos = [5, 4, 3, 2, 1]; // del más nuevo al más viejo
const pagina = (limit, offset) => pedidos.slice(offset, offset + limit);

console.log(pagina(2, 0)); // [ 5, 4 ]
pedidos = [6, ...pedidos]; // llega uno nuevo
console.log(pagina(2, 2)); // [ 4, 3 ]
```

El 4 ha salido dos veces.

## Por cursor

En vez de «sáltate 40», se pide «los siguientes a este»:

```js
const pedidos = [6, 5, 4, 3, 2, 1].map((id) => ({ id }));

function listar(limit, cursor) {
  const desde = cursor ? Number(atob(cursor)) : Infinity;
  const encontrados = pedidos.filter((p) => p.id < desde).slice(0, limit + 1);
  const datos = encontrados.slice(0, limit);
  const hayMas = encontrados.length > limit;
  return { datos, siguiente: hayMas ? btoa(String(datos.at(-1).id)) : null };
}

let pagina = listar(4);
console.log(pagina.datos.map((p) => p.id)); // [ 6, 5, 4, 3 ]
pagina = listar(4, pagina.siguiente);
console.log(pagina.datos.map((p) => p.id)); // [ 2, 1 ]
console.log(pagina.siguiente); // null
```

En SQL es `WHERE id < ? ORDER BY id DESC LIMIT ?`, que con un índice cuesta lo mismo en la
primera página que en la última. Pedir uno más de los necesarios dice si quedan más.

El cursor se codifica para dejar claro que es **opaco**: el cliente lo devuelve tal cual y no
lo construye. Así se puede cambiar por dentro.

## ¿Cuál?

| Caso | Mejor |
|---|---|
| Tabla de administración con números de página | `offset` |
| Listas que cambian mucho, desplazamiento infinito | cursor |
| Exportar o sincronizar todo | cursor |

## Orden estable

Si se ordena por fecha y dos pedidos la comparten, su orden puede cambiar entre páginas. Añade
siempre un desempate único: `ORDER BY fecha DESC, id DESC`, y guarda los dos en el cursor.

## La respuesta

```json
{
  "datos": [{ "id": 6 }, { "id": 5 }],
  "siguiente": "NQ=="
}
```

El total es opcional: contar todas las filas puede costar más que la propia página.

## Errores comunes

- No poner un máximo: alguien pedirá `limit=1000000`.
- Devolver el arreglo suelto. Con un objeto se pueden añadir campos sin romper a nadie.
- Permitir ordenar por cualquier columna sin índice.

Sigue con la [autenticación](autenticacion.md).
