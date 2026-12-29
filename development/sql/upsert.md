# Upsert, RETURNING e INSERT desde una consulta

## Insertar o actualizar

Dos programas pueden intentar crear la misma fila. Consultar antes si existe no basta, porque
puede aparecer justo después. `ON CONFLICT` lo resuelve en una sola sentencia:

```sql
INSERT INTO productos (id, nombre, categoria_id, precio, stock)
VALUES (2, 'Ratón', 1, 25, 10)
ON CONFLICT (id) DO UPDATE
SET precio = excluded.precio,
    stock  = productos.stock + excluded.stock;

SELECT nombre, precio, stock FROM productos WHERE id = 2;
```

| nombre | precio | stock |
|---|---|---|
| Ratón | 25 | 50 |

`excluded` es la fila que se quería insertar. El conflicto se detecta con una clave primaria o
una restricción `UNIQUE`; sin ella no hay nada que comprobar.

Para no hacer nada si ya existe:

```sql
INSERT INTO categorias (nombre) VALUES ('Hogar') ON CONFLICT (nombre) DO NOTHING;
SELECT count(*) AS categorias FROM categorias;
```

| categorias |
|---|
| 4 |

MySQL lo escribe `ON DUPLICATE KEY UPDATE`.

## RETURNING

Devuelve las filas afectadas sin otra consulta. Lo más habitual es pedir el `id` recién creado:

```sql
INSERT INTO pedidos (cliente_id, fecha, estado)
VALUES (7, '2026-04-12', 'pendiente')
RETURNING id, estado;
```

| id | estado |
|---|---|
| 13 | pendiente |

Sirve también con `UPDATE` y `DELETE`:

```sql
UPDATE productos SET stock = 10 WHERE stock = 0 RETURNING nombre, stock;
```

| nombre | stock |
|---|---|
| Monitor | 10 |
| Cafetera | 10 |

## Insertar desde una consulta

En lugar de `VALUES` va un `SELECT`:

```sql
CREATE TABLE clientes_lima (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);

INSERT INTO clientes_lima (id, nombre)
SELECT id, nombre FROM clientes WHERE ciudad = 'Lima';

SELECT * FROM clientes_lima;
```

| id | nombre |
|---|---|
| 1 | Ana |
| 3 | Carla |
| 6 | Fabio |

Miles de filas se copian con una sola sentencia, sin que salgan de la base de datos.

## Actualizar con datos de otra tabla

```sql
UPDATE productos
SET precio = precio + 1
FROM categorias AS c
WHERE c.id = productos.categoria_id AND c.nombre = 'Oficina';

SELECT nombre, precio FROM productos WHERE categoria_id = 2;
```

| nombre | precio |
|---|---|
| Cuaderno | 5 |
| Bolígrafo | 3 |
| Silla | 121 |

`UPDATE … FROM` funciona en SQLite y PostgreSQL. MySQL usa `UPDATE … JOIN`, y la forma portable
es una subconsulta en el `WHERE`.

Sigue con [subconsultas](subconsultas.md).
