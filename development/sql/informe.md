# Un informe de ventas paso a paso

Un informe real combina casi todo lo anterior. La pregunta: **¿cómo evolucionan las ventas y qué
clientes las sostienen?**

## 1. Definir las palabras

«Ventas» puede ser muchas cosas. Aquí: la suma de `cantidad × precio` de los pedidos **no
cancelados**, por la fecha del pedido. Escribirlo evita que dos informes den cifras distintas.

Como se va a repetir, se guarda en una vista:

```sql
CREATE VIEW ventas AS
SELECT p.id AS pedido_id, p.cliente_id, p.fecha, l.producto_id,
       l.cantidad, l.cantidad * l.precio AS importe
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
WHERE p.estado <> 'cancelado';

SELECT count(DISTINCT pedido_id) AS pedidos, sum(importe) AS total FROM ventas;
```

| pedidos | total |
|---|---|
| 11 | 2737 |

Ese total es la referencia: todo lo que venga después debe sumar lo mismo.

## 2. Evolución mensual

```sql
WITH mensual AS (
    SELECT strftime('%Y-%m', fecha) AS mes,
           count(DISTINCT pedido_id) AS pedidos,
           sum(importe) AS total
    FROM ventas
    GROUP BY mes
)
SELECT mes, pedidos, total,
    total - lag(total) OVER (ORDER BY mes) AS diferencia,
    sum(total) OVER (ORDER BY mes)         AS acumulado
FROM mensual
ORDER BY mes;
```

| mes | pedidos | total | diferencia | acumulado |
|---|---|---|---|---|
| 2026-01 | 3 | 995 | `NULL` | 995 |
| 2026-02 | 2 | 295 | -700 | 1290 |
| 2026-03 | 3 | 1225 | 930 | 2515 |
| 2026-04 | 3 | 222 | -1003 | 2737 |

El acumulado termina en el total de antes. Los pedidos se cuentan con `DISTINCT` porque cada uno
tiene varias líneas.

## 3. Los clientes que más compran

```sql
WITH gasto AS (
    SELECT cliente_id, sum(importe) AS total FROM ventas GROUP BY cliente_id
)
SELECT c.nombre, g.total,
    round(100.0 * g.total / sum(g.total) OVER (), 1) AS porcentaje,
    rank() OVER (ORDER BY g.total DESC) AS puesto
FROM gasto AS g
JOIN clientes AS c ON c.id = g.cliente_id
ORDER BY puesto, c.nombre;
```

| nombre | total | porcentaje | puesto |
|---|---|---|---|
| Diego | 1220 | 44.6 | 1 |
| Ana | 1115 | 40.7 | 2 |
| Elena | 172 | 6.3 | 3 |
| Bruno | 160 | 5.8 | 4 |
| Fabio | 70 | 2.6 | 5 |

## 4. Ventas por categoría

Sin perder la tarjeta regalo ni las categorías sin ventas:

```sql
SELECT coalesce(cat.nombre, 'sin categoría') AS categoria,
       coalesce(sum(v.importe), 0) AS total
FROM categorias AS cat
FULL JOIN productos AS p ON p.categoria_id = cat.id
LEFT JOIN ventas AS v ON v.producto_id = p.id
GROUP BY cat.id
ORDER BY total DESC, categoria;
```

| categoria | total |
|---|---|
| Informática | 2100 |
| Oficina | 472 |
| Hogar | 165 |
| Jardín | 0 |
| sin categoría | 0 |

## 5. Comprobar

- ¿Suman lo mismo el total, los meses, los clientes y las categorías?
- ¿Cuántas filas sale en cada paso? ¿Son las que esperabas?
- ¿Qué pasa con los nulos, los cancelados y los que no compran?
- Elige un cliente y calcula su total a mano.

```sql
SELECT (SELECT sum(importe) FROM ventas)
     = (SELECT sum(v.importe) FROM ventas AS v JOIN clientes AS c ON c.id = v.cliente_id)
    AS cuadra;
```

| cuadra |
|---|
| 1 |

Sigue con [proyecto: diseñar una biblioteca](proyecto.md).
