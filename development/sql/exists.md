# EXISTS y subconsultas correlacionadas

Una subconsulta **correlacionada** usa columnas de la consulta exterior, así que su resultado
depende de cada fila.

```sql
SELECT c.nombre,
    (SELECT max(p.fecha) FROM pedidos AS p WHERE p.cliente_id = c.id) AS ultimo_pedido
FROM clientes AS c
WHERE c.id >= 5
ORDER BY c.id;
```

| nombre | ultimo_pedido |
|---|---|
| Elena | 2026-04-06 |
| Fabio | 2026-04-01 |
| Gabi | `NULL` |
| Hugo | `NULL` |

Se lee así: para cada cliente, la fecha máxima de **sus** pedidos.

## EXISTS

Pregunta si hay alguna fila. Se detiene en la primera, y da igual qué columnas se elijan; lo
habitual es `SELECT 1`.

```sql
SELECT c.nombre
FROM clientes AS c
WHERE EXISTS (
    SELECT 1 FROM pedidos AS p
    WHERE p.cliente_id = c.id AND p.estado = 'entregado'
)
ORDER BY c.nombre;
```

| nombre |
|---|
| Ana |
| Bruno |
| Diego |
| Elena |

## NOT EXISTS

Es la forma más segura de buscar lo que falta. Al contrario que `NOT IN`, no falla cuando hay
nulos:

```sql
SELECT cat.nombre
FROM categorias AS cat
WHERE NOT EXISTS (SELECT 1 FROM productos AS p WHERE p.categoria_id = cat.id);
```

| nombre |
|---|
| Jardín |

## El mejor de cada grupo

El producto más caro de cada categoría: aquel para el que no existe otro más caro en la suya.

```sql
SELECT p.nombre, p.categoria_id, p.precio
FROM productos AS p
WHERE p.categoria_id IS NOT NULL
  AND NOT EXISTS (
      SELECT 1 FROM productos AS otro
      WHERE otro.categoria_id = p.categoria_id AND otro.precio > p.precio
  )
ORDER BY p.categoria_id;
```

| nombre | categoria_id | precio |
|---|---|---|
| Portátil | 1 | 900 |
| Silla | 2 | 120 |
| Cafetera | 3 | 60 |

Si hay empate salen los dos. Con [funciones de ventana](ventanas.md) se escribe de forma más
directa.

## «Todos» es dos veces «no existe»

Clientes que han recibido **todos** sus pedidos: tienen alguno y no existe uno sin entregar.

```sql
SELECT c.nombre
FROM clientes AS c
WHERE EXISTS (SELECT 1 FROM pedidos AS p WHERE p.cliente_id = c.id)
  AND NOT EXISTS (
      SELECT 1 FROM pedidos AS p
      WHERE p.cliente_id = c.id AND p.estado <> 'entregado'
  );
```

| nombre |
|---|
| Bruno |

Sin el primer `EXISTS` aparecerían también Gabi y Hugo, que no tienen pedidos.

## Rendimiento

Sobre el papel se ejecuta una vez por fila. Con un índice en la columna que se compara
(`pedidos.cliente_id`) es rápido; sin él, recorre la tabla entera cada vez.

Sigue con [consultas por pasos: WITH](cte.md).
