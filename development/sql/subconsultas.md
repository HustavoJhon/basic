# Subconsultas

Una subconsulta es un `SELECT` dentro de otra sentencia. Lo que puede hacer depende de cuántos
valores devuelve.

## Un solo valor

Se usa donde iría un número o un texto. Los productos más caros que la media:

```sql
SELECT nombre, precio
FROM productos
WHERE precio > (SELECT avg(precio) FROM productos)
ORDER BY precio;
```

| nombre | precio |
|---|---|
| Monitor | 180 |
| Portátil | 900 |

No se puede escribir `WHERE precio > avg(precio)`: en el `WHERE` todavía no hay nada resumido.

También sirve como columna:

```sql
SELECT nombre, precio - (SELECT min(precio) FROM productos) AS sobre_el_minimo
FROM productos
WHERE categoria_id = 3;
```

| nombre | sobre_el_minimo |
|---|---|
| Lámpara | 33 |
| Cafetera | 58 |

Si devuelve varias filas, PostgreSQL da un error y SQLite se queda con la primera sin avisar.
Si no devuelve ninguna, vale `NULL`.

## Una lista

```sql
SELECT nombre
FROM clientes
WHERE id IN (SELECT cliente_id FROM pedidos WHERE estado = 'pendiente')
ORDER BY nombre;
```

| nombre |
|---|
| Ana |
| Elena |
| Fabio |

A diferencia de un `JOIN`, `IN` no repite al cliente aunque tenga varios pedidos pendientes.

## Una tabla

En el `FROM` se trata como una tabla más. Permite resumir un resumen: la media de los importes
de cada pedido.

```sql
SELECT round(avg(importe), 2) AS pedido_medio
FROM (
    SELECT pedido_id, sum(cantidad * precio) AS importe
    FROM lineas
    GROUP BY pedido_id
) AS totales;
```

| pedido_medio |
|---|
| 258.08 |

Las funciones de agregación no se anidan: `avg(sum(…))` no existe.

## ¿Subconsulta o JOIN?

| Quiero | Uso |
|---|---|
| columnas de las dos tablas | `JOIN` |
| solo filtrar según otra tabla | `IN` o `EXISTS` |
| comparar con un resumen | subconsulta de un valor |
| varios pasos | una [CTE](cte.md) |

El motor suele ejecutar igual de rápido un `JOIN` y un `IN` equivalentes. Elige el que se
entienda mejor.

Sigue con [EXISTS y subconsultas correlacionadas](exists.md).
