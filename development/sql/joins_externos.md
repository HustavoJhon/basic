# JOIN externos: conservar lo que no coincide

`LEFT JOIN` conserva **todas** las filas de la tabla de la izquierda. Si no hay pareja, rellena
con `NULL`.

```sql
SELECT c.nombre, p.id AS pedido
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
WHERE c.id >= 5
ORDER BY c.id, p.id;
```

| nombre | pedido |
|---|---|
| Elena | 6 |
| Elena | 12 |
| Fabio | 10 |
| Gabi | `NULL` |
| Hugo | `NULL` |

Gabi y Hugo no tienen pedidos, pero aparecen.

## Encontrar lo que falta

Si después se filtra por `NULL`, quedan solo los que no tienen pareja:

```sql
SELECT c.nombre
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
WHERE p.id IS NULL
ORDER BY c.nombre;
```

| nombre |
|---|
| Gabi |
| Hugo |

Se comprueba la clave primaria de la otra tabla, que nunca es nula en una fila real.

## Contar sin equivocarse

```sql
SELECT c.nombre, count(*) AS mal, count(p.id) AS bien
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
WHERE c.id >= 5
GROUP BY c.id, c.nombre
ORDER BY c.id;
```

| nombre | mal | bien |
|---|---|---|
| Elena | 2 | 2 |
| Fabio | 1 | 1 |
| Gabi | 1 | 0 |
| Hugo | 1 | 0 |

`count(*)` cuenta la fila de relleno. `count(p.id)` ignora los nulos.

## ¿ON o WHERE?

En un `LEFT JOIN` no da igual. Una condición sobre la tabla derecha en el `WHERE` descarta las
filas de relleno y lo convierte en un `JOIN` normal:

```sql
SELECT c.nombre, p.id AS pendiente
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id
WHERE p.estado = 'pendiente' AND c.id >= 5
ORDER BY c.id;
```

| nombre | pendiente |
|---|---|
| Elena | 12 |
| Fabio | 10 |

En el `ON`, solo decide qué pedidos se emparejan:

```sql
SELECT c.nombre, p.id AS pendiente
FROM clientes AS c
LEFT JOIN pedidos AS p ON p.cliente_id = c.id AND p.estado = 'pendiente'
WHERE c.id >= 5
ORDER BY c.id;
```

| nombre | pendiente |
|---|---|
| Elena | 12 |
| Fabio | 10 |
| Gabi | `NULL` |
| Hugo | `NULL` |

## Los demás

| Tipo | Conserva |
|---|---|
| `INNER JOIN` | solo las parejas |
| `LEFT JOIN` | todo lo de la izquierda |
| `RIGHT JOIN` | todo lo de la derecha |
| `FULL JOIN` | todo lo de los dos lados |

`RIGHT JOIN` se usa poco: basta con cambiar el orden de las tablas. `FULL JOIN` sirve para
comparar dos listas; MySQL no lo tiene.

```sql
SELECT p.nombre AS producto, c.nombre AS categoria
FROM productos AS p
FULL JOIN categorias AS c ON c.id = p.categoria_id
WHERE p.id IS NULL OR c.id IS NULL;
```

| producto | categoria |
|---|---|
| Tarjeta regalo | `NULL` |
| `NULL` | Jardín |

Sigue con [varios JOIN en una consulta](joins_multiples.md).
