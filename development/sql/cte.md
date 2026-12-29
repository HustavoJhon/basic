# Consultas por pasos: WITH

Una **CTE** (expresión de tabla común) da nombre a una consulta para usarla después. Vive solo
mientras se ejecuta la sentencia.

```sql
WITH totales AS (
    SELECT pedido_id, sum(cantidad * precio) AS importe
    FROM lineas
    GROUP BY pedido_id
)
SELECT p.id, p.fecha, t.importe
FROM pedidos AS p
JOIN totales AS t ON t.pedido_id = p.id
WHERE t.importe > 200
ORDER BY t.importe DESC;
```

| id | fecha | importe |
|---|---|---|
| 9 | 2026-03-21 | 965 |
| 1 | 2026-01-05 | 870 |
| 4 | 2026-02-02 | 360 |
| 5 | 2026-02-14 | 255 |

Hace lo mismo que una subconsulta en el `FROM`, pero se lee de arriba abajo.

## Encadenar pasos

Cada paso puede usar los anteriores. ¿Qué clientes gastan más que la media?

```sql
WITH gasto AS (
    SELECT p.cliente_id, sum(l.cantidad * l.precio) AS total
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    WHERE p.estado <> 'cancelado'
    GROUP BY p.cliente_id
),
media AS (
    SELECT avg(total) AS valor FROM gasto
)
SELECT c.nombre, g.total
FROM gasto AS g
JOIN clientes AS c ON c.id = g.cliente_id
CROSS JOIN media AS m
WHERE g.total > m.valor
ORDER BY g.total DESC;
```

| nombre | total |
|---|---|
| Diego | 1220 |
| Ana | 1115 |

`gasto` se usa dos veces sin repetir su código. `media` tiene una sola fila, por eso el
`CROSS JOIN` no multiplica nada.

## Construirlas

1. Escribe el primer paso y comprueba su resultado: `WITH gasto AS (…) SELECT * FROM gasto`.
2. Añade el siguiente y vuelve a comprobar.
3. Dale a cada paso el nombre de lo que contiene, no `t1` y `t2`.

## Con INSERT, UPDATE y DELETE

```sql
WITH vacias AS (
    SELECT id FROM categorias
    WHERE NOT EXISTS (SELECT 1 FROM productos WHERE categoria_id = categorias.id)
)
DELETE FROM categorias
WHERE id IN (SELECT id FROM vacias)
RETURNING nombre;
```

| nombre |
|---|
| Jardín |

## ¿CTE, vista o tabla temporal?

| | Dura | Para |
|---|---|---|
| CTE | una sentencia | ordenar una consulta larga |
| [Vista](vistas.md) | hasta borrarla | reutilizarla en muchas consultas |
| Tabla temporal | la conexión | guardar un resultado costoso y usarlo varias veces |

Sigue con [consultas recursivas](recursivas.md).
