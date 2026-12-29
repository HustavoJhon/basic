# Combinar tablas con JOIN

Los datos están repartidos en tablas. `JOIN` los vuelve a reunir a partir de una condición.

```sql
SELECT pedidos.id, clientes.nombre, pedidos.fecha
FROM pedidos
JOIN clientes ON clientes.id = pedidos.cliente_id
WHERE pedidos.id <= 4
ORDER BY pedidos.id;
```

| id | nombre | fecha |
|---|---|---|
| 1 | Ana | 2026-01-05 |
| 2 | Bruno | 2026-01-12 |
| 3 | Ana | 2026-01-28 |
| 4 | Carla | 2026-02-02 |

Para cada pedido se busca el cliente cuyo `id` coincide. La condición casi siempre une una
**clave foránea** con su **clave primaria**.

## Alias de tabla

Con nombres cortos se lee mejor. Si una columna existe en las dos tablas, hay que decir de
cuál es:

```sql
SELECT p.nombre AS producto, c.nombre AS categoria
FROM productos AS p
JOIN categorias AS c ON c.id = p.categoria_id
WHERE p.precio > 100
ORDER BY p.precio;
```

| producto | categoria |
|---|---|
| Silla | Oficina |
| Monitor | Informática |
| Portátil | Informática |

## Solo las parejas

`JOIN` es lo mismo que `INNER JOIN`: descarta las filas sin pareja. La tarjeta regalo no tiene
categoría y desaparece, y Jardín, que no tiene productos, también:

```sql
SELECT
    (SELECT count(*) FROM productos) AS productos,
    count(*)                         AS tras_el_join
FROM productos AS p
JOIN categorias AS c ON c.id = p.categoria_id;
```

| productos | tras_el_join |
|---|---|
| 10 | 9 |

Para conservarlas están los [JOIN externos](joins_externos.md).

## Agrupar después de unir

```sql
SELECT c.nombre AS categoria, count(*) AS productos, sum(p.stock) AS unidades
FROM categorias AS c
JOIN productos AS p ON p.categoria_id = c.id
GROUP BY c.id, c.nombre
ORDER BY unidades DESC;
```

| categoria | productos | unidades |
|---|---|---|
| Oficina | 3 | 708 |
| Informática | 4 | 70 |
| Hogar | 2 | 15 |

Se agrupa también por `c.id` porque dos categorías podrían llamarse igual.

## Olvidar la condición

Sin `ON`, cada fila se combina con todas las de la otra tabla. Es un **producto cartesiano**:

```sql
SELECT count(*) AS filas FROM clientes CROSS JOIN pedidos;
```

| filas |
|---|
| 96 |

Con `CROSS JOIN` se ve que es a propósito. La sintaxis antigua, `FROM clientes, pedidos WHERE
…`, hace lo mismo si se olvida la condición, y por eso ya no se usa.

Sigue con [JOIN externos: conservar lo que no coincide](joins_externos.md).
