# Unir resultados: UNION, INTERSECT y EXCEPT

`JOIN` añade columnas; estos operadores juntan **filas** de dos consultas. Las dos deben tener
el mismo número de columnas y tipos compatibles.

| Operador | Devuelve |
|---|---|
| `UNION` | lo que está en alguna, sin repetidos |
| `UNION ALL` | todo, con repetidos |
| `INTERSECT` | lo que está en las dos |
| `EXCEPT` | lo que está en la primera y no en la segunda |

```sql
SELECT nombre, 'cliente' AS tipo FROM clientes WHERE ciudad = 'Lima'
UNION ALL
SELECT nombre, 'empleado' FROM empleados WHERE puesto = 'ventas'
ORDER BY nombre;
```

| nombre | tipo |
|---|---|
| Ana | cliente |
| Carla | cliente |
| Fabio | cliente |
| Iván | empleado |
| Nora | empleado |
| Tomás | empleado |

Los nombres de las columnas salen de la primera consulta, y `ORDER BY` va una sola vez, al
final, para el conjunto.

## UNION o UNION ALL

`UNION` compara todas las filas para quitar repetidos. Si no puede haberlos, o deben contarse,
`UNION ALL` es más rápido y más claro.

```sql
SELECT count(*) AS sin_repetir FROM (
    SELECT ciudad FROM clientes UNION SELECT ciudad FROM clientes
);
```

| sin_repetir |
|---|
| 4 |

`UNION` quita también los repetidos que ya había dentro de cada consulta: había ocho clientes y
solo quedan sus cuatro ciudades.

## Comparar listas

Clientes que han comprado el producto 2 y también el 3:

```sql
SELECT p.cliente_id FROM pedidos AS p JOIN lineas AS l ON l.pedido_id = p.id
WHERE l.producto_id = 2
INTERSECT
SELECT p.cliente_id FROM pedidos AS p JOIN lineas AS l ON l.pedido_id = p.id
WHERE l.producto_id = 3
ORDER BY cliente_id;
```

| cliente_id |
|---|
| 1 |
| 4 |

No sirve `WHERE producto_id = 2 AND producto_id = 3`: ninguna **fila** tiene dos valores a la
vez.

Productos que nunca se han vendido:

```sql
SELECT id FROM productos
EXCEPT
SELECT producto_id FROM lineas;
```

| id |
|---|
| 10 |

## Una fila de total

```sql
SELECT ciudad, count(*) AS clientes FROM clientes GROUP BY ciudad
UNION ALL
SELECT 'TOTAL', count(*) FROM clientes;
```

| ciudad | clientes |
|---|---|
| Bogotá | 2 |
| Cusco | 1 |
| Lima | 3 |
| Quito | 2 |
| TOTAL | 8 |

PostgreSQL lo hace con `GROUP BY ROLLUP (ciudad)`.

Sigue con [insertar, actualizar y borrar](modificar.md).
