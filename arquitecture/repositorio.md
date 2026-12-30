# Repositorio y unidad de trabajo

Un **repositorio** ofrece los objetos del dominio como si fueran una colección en memoria.
Quien lo usa pide «el pedido 7» sin saber si viene de PostgreSQL, de un archivo o de una API.

## Ejemplo

```js
class Pedido {
  constructor(id, lineas = []) {
    this.id = id;
    this.lineas = lineas;
  }
  agregar(precio, cantidad) {
    if (cantidad <= 0) throw new Error("La cantidad debe ser positiva");
    this.lineas.push({ precio, cantidad });
  }
  get total() {
    return this.lineas.reduce((suma, l) => suma + l.precio * l.cantidad, 0);
  }
}

class PedidosEnMemoria {
  #datos = new Map();
  buscar(id) {
    return this.#datos.get(id) ?? null;
  }
  guardar(pedido) {
    this.#datos.set(pedido.id, pedido);
  }
}

function agregarProducto(pedidos, id, precio, cantidad) {
  const pedido = pedidos.buscar(id) ?? new Pedido(id);
  pedido.agregar(precio, cantidad);
  pedidos.guardar(pedido);
  return pedido.total;
}

const pedidos = new PedidosEnMemoria();
agregarProducto(pedidos, 7, 10, 2);
console.log(agregarProducto(pedidos, 7, 5, 1)); // 25
```

`agregarProducto` no cambia si mañana se escribe `PedidosPostgres` con los mismos dos
métodos. Y la prueba no necesita base de datos.

## Qué debe ofrecer

- Métodos con palabras del negocio: `pendientesDe(cliente)`, no `query(sql)`.
- **Un repositorio por agregado**, no por tabla: las líneas se guardan con su pedido.
- Objetos completos y válidos, no filas a medias.

## Unidad de trabajo

Al comprar cambian el pedido y las existencias. Si cada repositorio guarda por su cuenta,
un fallo a mitad deja uno sin el otro. La **unidad de trabajo** agrupa los cambios en una
sola transacción:

```text
unidad = empezar()
  unidad.pedidos.guardar(pedido)
  unidad.existencias.guardar(producto)
unidad.confirmar()     ← se guardan los dos o ninguno
```

Muchos ORM ya la incluyen: en Entity Framework, `DbContext` acumula los cambios y
`SaveChanges` los confirma juntos.

## Cuándo no hace falta

- Un CRUD sin reglas: el ORM directamente es más corto.
- Informes con muchas tablas: una consulta SQL es más clara que diez repositorios.

## Error común

Un repositorio genérico con `buscar`, `listar`, `guardar` y `borrar` para todo. Obliga a
permitir operaciones que el negocio prohíbe, como borrar una factura.

Sigue con [DDD](ddd.md).
