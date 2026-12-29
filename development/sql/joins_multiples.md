# Varios JOIN en una consulta

Cada `JOIN` añade una tabla al resultado anterior. Conviene seguir el camino de las claves:
cliente → pedido → línea → producto.

```sql
SELECT c.nombre AS cliente, p.fecha, pr.nombre AS producto, l.cantidad
FROM clientes AS c
JOIN pedidos   AS p  ON p.cliente_id = c.id
JOIN lineas    AS l  ON l.pedido_id = p.id
JOIN productos AS pr ON pr.id = l.producto_id
WHERE c.nombre = 'Ana'
ORDER BY p.fecha, pr.nombre;
```

| cliente | fecha | producto | cantidad |
|---|---|---|---|
| Ana | 2026-01-05 | Portátil | 1 |
| Ana | 2026-01-05 | Ratón | 1 |
| Ana | 2026-01-28 | Teclado | 1 |
| Ana | 2026-03-03 | Monitor | 1 |
| Ana | 2026-04-06 | Bolígrafo | 10 |

Hay una fila por **línea**, la tabla más detallada. Antes de escribir una consulta así, piensa
qué representará cada fila del resultado.

## El error de multiplicar filas

Un pedido con tres líneas aparece tres veces. Contarlo sin cuidado da de más:

```sql
SELECT count(p.id) AS mal, count(DISTINCT p.id) AS bien
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id;
```

| mal | bien |
|---|---|
| 19 | 12 |

Con las sumas es peor, porque `DISTINCT` no lo arregla. Si se unen dos tablas «muchas» al mismo
padre, sus filas se multiplican entre sí. La solución es resumir cada una **antes** de unirla:

```sql
SELECT p.id, t.importe
FROM pedidos AS p
JOIN (
    SELECT pedido_id, sum(cantidad * precio) AS importe
    FROM lineas
    GROUP BY pedido_id
) AS t ON t.pedido_id = p.id
WHERE p.id <= 3
ORDER BY p.id;
```

| id | importe |
|---|---|
| 1 | 870 |
| 2 | 80 |
| 3 | 45 |

## Una tabla consigo misma

`empleados.jefe_id` apunta a la propia tabla. Se usa dos veces, con alias distintos:

```sql
SELECT e.nombre AS empleado, j.nombre AS jefe
FROM empleados AS e
LEFT JOIN empleados AS j ON j.id = e.jefe_id
ORDER BY e.id;
```

| empleado | jefe |
|---|---|
| Rosa | `NULL` |
| Tomás | Rosa |
| Lucía | Rosa |
| Iván | Tomás |
| Nora | Tomás |
| Óscar | Lucía |
| Paula | Lucía |
| Saúl | Óscar |

Con `LEFT JOIN` también sale Rosa, que no tiene jefe.

## Comparar filas de la misma tabla

Parejas de empleados con el mismo sueldo. La condición `<` evita emparejar a alguien consigo
mismo y repetir la pareja al revés:

```sql
SELECT a.nombre, b.nombre AS otro, a.sueldo
FROM empleados AS a
JOIN empleados AS b ON b.sueldo = a.sueldo AND a.id < b.id;
```

| nombre | otro | sueldo |
|---|---|---|
| Iván | Nora | 2100 |

## Muchos a muchos

Entre pedidos y productos está `lineas`. Para saber quién ha comprado un producto se pasa por
ella:

```sql
SELECT DISTINCT c.nombre
FROM productos AS pr
JOIN lineas   AS l ON l.producto_id = pr.id
JOIN pedidos  AS p ON p.id = l.pedido_id
JOIN clientes AS c ON c.id = p.cliente_id
WHERE pr.nombre = 'Portátil'
ORDER BY c.nombre;
```

| nombre |
|---|
| Ana |
| Diego |

Sigue con [unir resultados: UNION, INTERSECT y EXCEPT](conjuntos.md).
