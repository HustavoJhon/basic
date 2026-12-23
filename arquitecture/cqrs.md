# 11. CQRS

## Qué es

*Command Query Responsibility Segregation*: usar un modelo para **escribir**
(comandos) y otro para **leer** (consultas).

```text
Comando  ──▶ modelo de escritura ──▶ datos normalizados
                                        │ se proyectan
Consulta ──▶ modelo de lectura  ◀── vista lista para mostrar
```

## Por qué separar

Al escribir importan las reglas: ¿hay stock?, ¿el pago es válido? Al leer importa
la rapidez: traer en una consulta lo que muestra la pantalla. Un solo modelo para
ambas cosas suele acabar siendo malo en las dos.

## Niveles, de menos a más

1. **Mismo código, clases separadas:** misma base de datos. A menudo basta.
2. **Vistas de lectura:** tablas o vistas materializadas para las consultas.
3. **Bases de datos distintas:** por ejemplo, PostgreSQL para escribir y
   Elasticsearch para buscar.

## Ejemplo del nivel 1

```js
const pedidos = new Map();

// Comando: valida y cambia el estado.
function crearPedido({ id, lineas }) {
  if (lineas.length === 0) throw new Error("Pedido vacío");
  pedidos.set(id, { id, lineas });
}

// Consulta: no cambia nada y devuelve justo lo que necesita la pantalla.
function resumenPedido(id) {
  const { lineas } = pedidos.get(id);
  return { id, total: lineas.reduce((suma, l) => suma + l.precio * l.cantidad, 0) };
}

crearPedido({ id: 1, lineas: [{ precio: 10, cantidad: 3 }] });
console.log(resumenPedido(1)); // { id: 1, total: 30 }
```

## Relación con Event Sourcing

**Event Sourcing** guarda la lista de cambios en lugar del estado final, como un
extracto bancario. Encaja bien con CQRS, pero son independientes: puedes usar uno
sin el otro.

## Ventajas e inconvenientes

- **A favor:** cada lado se optimiza y se escala por separado.
- **En contra:** más código y, con bases separadas, lecturas algo atrasadas.

## Cuándo usarlo

- **Sí:** en la parte del sistema con lecturas pesadas o reglas complejas.
- **No:** en toda la aplicación por defecto, ni en un CRUD.
