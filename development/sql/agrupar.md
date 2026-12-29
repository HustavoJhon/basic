# Agrupar con GROUP BY

`GROUP BY` reparte las filas en grupos y calcula un resumen de cada uno.

```sql
SELECT ciudad, count(*) AS clientes
FROM clientes
GROUP BY ciudad
ORDER BY clientes DESC, ciudad;
```

| ciudad | clientes |
|---|---|
| Lima | 3 |
| Bogotá | 2 |
| Quito | 2 |
| Cusco | 1 |

Hay una fila por ciudad. En el `SELECT` solo pueden ir las columnas del `GROUP BY` y funciones
de agregación: cualquier otra tendría varios valores por grupo.

## Varias columnas

Crea un grupo por cada combinación:

```sql
SELECT cliente_id, estado, count(*) AS pedidos
FROM pedidos
WHERE cliente_id <= 2
GROUP BY cliente_id, estado
ORDER BY cliente_id, estado;
```

| cliente_id | estado | pedidos |
|---|---|---|
| 1 | entregado | 2 |
| 1 | enviado | 1 |
| 1 | pendiente | 1 |
| 2 | entregado | 2 |

## Por una expresión

Las ventas de cada mes:

```sql
SELECT strftime('%Y-%m', fecha) AS mes, count(*) AS pedidos
FROM pedidos
GROUP BY strftime('%Y-%m', fecha)
ORDER BY mes;
```

| mes | pedidos |
|---|---|
| 2026-01 | 3 |
| 2026-02 | 3 |
| 2026-03 | 3 |
| 2026-04 | 3 |

Los meses sin pedidos no aparecen, porque no tienen filas que agrupar. Para mostrarlos hace
falta una lista de meses, como la que se crea en [consultas recursivas](recursivas.md).

## Filtrar grupos con HAVING

`WHERE` elige filas **antes** de agrupar y `HAVING`, grupos **después**.

```sql
SELECT cliente_id, count(*) AS pedidos
FROM pedidos
WHERE estado <> 'cancelado'
GROUP BY cliente_id
HAVING count(*) >= 2
ORDER BY pedidos DESC, cliente_id;
```

| cliente_id | pedidos |
|---|---|
| 1 | 4 |
| 2 | 2 |
| 4 | 2 |
| 5 | 2 |

Si una condición no usa agregación, va en `WHERE`: descarta filas antes y trabaja menos.

## Los nulos forman un grupo

```sql
SELECT categoria_id, count(*) AS productos
FROM productos
GROUP BY categoria_id
ORDER BY categoria_id;
```

| categoria_id | productos |
|---|---|
| `NULL` | 1 |
| 1 | 4 |
| 2 | 3 |
| 3 | 2 |

Sigue con [combinar tablas con JOIN](joins.md).
