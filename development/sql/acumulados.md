# Ventanas: acumulados y comparaciones

Con `ORDER BY` dentro de `OVER`, la ventana avanza fila a fila.

```sql
WITH ventas AS (
    SELECT strftime('%Y-%m', p.fecha) AS mes, sum(l.cantidad * l.precio) AS total
    FROM pedidos AS p
    JOIN lineas AS l ON l.pedido_id = p.id
    WHERE p.estado <> 'cancelado'
    GROUP BY mes
)
SELECT mes, total, sum(total) OVER (ORDER BY mes) AS acumulado
FROM ventas
ORDER BY mes;
```

| mes | total | acumulado |
|---|---|---|
| 2026-01 | 995 | 995 |
| 2026-02 | 295 | 1290 |
| 2026-03 | 1225 | 2515 |
| 2026-04 | 222 | 2737 |

## Comparar con la fila anterior

`lag` mira hacia atrás y `lead`, hacia delante.

```sql
SELECT id, fecha,
    lag(fecha) OVER (ORDER BY fecha, id) AS anterior,
    julianday(fecha) - julianday(lag(fecha) OVER (ORDER BY fecha, id)) AS dias
FROM pedidos
WHERE cliente_id = 1
ORDER BY fecha;
```

| id | fecha | anterior | dias |
|---|---|---|---|
| 1 | 2026-01-05 | `NULL` | `NULL` |
| 3 | 2026-01-28 | 2026-01-05 | 23.0 |
| 7 | 2026-03-03 | 2026-01-28 | 34.0 |
| 11 | 2026-04-06 | 2026-03-03 | 34.0 |

La primera fila no tiene anterior y da `NULL`. Un segundo argumento dice cuántas filas saltar y
un tercero, qué valor usar si no hay: `lag(total, 1, 0)`.

## Qué filas entran

El **marco** limita la ventana. Una media móvil con la fila actual y las dos anteriores:

```sql
SELECT id, precio,
    round(avg(precio) OVER (
        ORDER BY id
        ROWS BETWEEN 2 PRECEDING AND CURRENT ROW
    ), 1) AS media_movil
FROM productos
WHERE id <= 5
ORDER BY id;
```

| id | precio | media_movil |
|---|---|---|
| 1 | 900 | 900.0 |
| 2 | 20 | 460.0 |
| 3 | 45 | 321.7 |
| 4 | 180 | 81.7 |
| 5 | 4 | 76.3 |

| Límite | Significado |
|---|---|
| `UNBOUNDED PRECEDING` | desde el principio |
| `2 PRECEDING` | dos filas antes |
| `CURRENT ROW` | la actual |
| `1 FOLLOWING` | una fila después |
| `UNBOUNDED FOLLOWING` | hasta el final |

## La trampa de los empates

Con `ORDER BY` y sin marco se usa `RANGE`, que incluye a la vez todas las filas **empatadas**.
Dos pedidos del mismo día reciben el mismo acumulado:

```sql
SELECT id, fecha,
    count(*) OVER (ORDER BY fecha)                                AS con_range,
    count(*) OVER (ORDER BY fecha ROWS UNBOUNDED PRECEDING)       AS con_rows
FROM pedidos
WHERE id BETWEEN 4 AND 7
ORDER BY id;
```

| id | fecha | con_range | con_rows |
|---|---|---|---|
| 4 | 2026-02-02 | 1 | 1 |
| 5 | 2026-02-14 | 3 | 2 |
| 6 | 2026-02-14 | 3 | 3 |
| 7 | 2026-03-03 | 4 | 4 |

Para avanzar de una en una, usa `ROWS` o añade el `id` al orden.

`last_value` tiene el mismo problema: por defecto la ventana termina en la fila actual. Necesita
`ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING`.

## Repetir una ventana

```sql
SELECT id, precio,
    min(precio) OVER hasta_aqui AS minimo,
    max(precio) OVER hasta_aqui AS maximo
FROM productos
WHERE id <= 4
WINDOW hasta_aqui AS (ORDER BY id)
ORDER BY id;
```

| id | precio | minimo | maximo |
|---|---|---|---|
| 1 | 900 | 900 | 900 |
| 2 | 20 | 20 | 900 |
| 3 | 45 | 20 | 900 |
| 4 | 180 | 20 | 900 |

Sigue con [crear tablas y restricciones](crear_tablas.md).
