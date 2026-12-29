# Planes de ejecución y rendimiento

Antes de optimizar, **mide**. El plan dice qué hace el motor con una consulta.

## Leer un plan

```sql
EXPLAIN QUERY PLAN
SELECT c.nombre, count(*)
FROM pedidos AS p
JOIN clientes AS c ON c.id = p.cliente_id
WHERE p.estado = 'entregado'
GROUP BY c.id;
```

```text
SCAN p
SEARCH c USING INTEGER PRIMARY KEY (rowid=?)
USE TEMP B-TREE FOR GROUP BY
```

| En el plan | Significa |
|---|---|
| `SCAN tabla` | la recorre entera |
| `SEARCH tabla USING INDEX` | va directamente a las filas |
| `USING COVERING INDEX` | le basta el índice, sin mirar la tabla |
| `USE TEMP B-TREE` | ordena o agrupa aparte |

`SCAN` no siempre es malo: en una tabla pequeña, o si se necesitan casi todas las filas, es lo más
rápido. Es una señal cuando la tabla es grande y el resultado, pequeño.

## En PostgreSQL

`EXPLAIN` muestra lo previsto y `EXPLAIN ANALYZE` ejecuta la consulta y añade el tiempo real:

```postgresql
EXPLAIN (ANALYZE, BUFFERS)
SELECT * FROM pedidos WHERE cliente_id = 1;
```

Busca el paso que más tarda y compara las filas previstas con las reales. Si difieren mucho, las
estadísticas están anticuadas: `ANALYZE pedidos;`. Con un `UPDATE` o `DELETE`, ponlo dentro de una
transacción y termina con `ROLLBACK`, porque los cambios se hacen de verdad.

## Un índice que lo cubre todo

Si el índice contiene todas las columnas de la consulta, no hace falta la tabla:

```sql
CREATE INDEX lineas_producto ON lineas (producto_id, cantidad);
EXPLAIN QUERY PLAN SELECT sum(cantidad) FROM lineas WHERE producto_id = 2;
```

```text
SEARCH lineas USING COVERING INDEX lineas_producto (producto_id=?)
```

## El problema N+1

Es el más frecuente en las aplicaciones y no se ve en ningún plan. Se piden los pedidos y luego,
en un bucle, el cliente de cada uno: 1 consulta + N. Cien pedidos son 101 viajes a la base de
datos.

```sql
SELECT p.id, p.fecha, c.nombre
FROM pedidos AS p
JOIN clientes AS c ON c.id = p.cliente_id
ORDER BY p.id
LIMIT 2;
```

| id | fecha | nombre |
|---|---|---|
| 1 | 2026-01-05 | Ana |
| 2 | 2026-01-12 | Bruno |

Un `JOIN` lo hace en uno. Los ORM suelen tener una opción para cargar las relaciones junto con el
objeto.

## Lista de comprobación

1. ¿Hay un índice para el `WHERE` y para cada `JOIN`?
2. ¿Alguna condición aplica una función a la columna?
3. ¿Se piden solo las columnas y filas necesarias?
4. ¿Se repite la consulta dentro de un bucle?
5. ¿Se pagina con un `OFFSET` muy grande?
6. ¿Se resume antes de unir, o después de multiplicar filas?

Cambia una sola cosa cada vez, con datos de tamaño parecido al real, y vuelve a medir.

Sigue con [JSON en SQL](json.md).
