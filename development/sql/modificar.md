# Insertar, actualizar y borrar

## INSERT

```sql
INSERT INTO categorias (id, nombre) VALUES (5, 'Deportes'), (6, 'Música');
SELECT * FROM categorias WHERE id >= 5;
```

| id | nombre |
|---|---|
| 5 | Deportes |
| 6 | Música |

Escribe siempre los nombres de las columnas: así la sentencia sigue valiendo si la tabla gana
otra. Las que no se nombran toman su valor por defecto o `NULL`.

La clave se puede omitir para que la asigne el motor:

```sql
INSERT INTO clientes (nombre, ciudad, alta) VALUES ('Inés', 'Lima', '2026-04-10');
SELECT id, nombre, correo FROM clientes WHERE nombre = 'Inés';
```

| id | nombre | correo |
|---|---|---|
| 9 | Inés | `NULL` |

## UPDATE

```sql
UPDATE productos
SET precio = precio + 5, stock = stock - 1
WHERE id = 2;

SELECT nombre, precio, stock FROM productos WHERE id = 2;
```

| nombre | precio | stock |
|---|---|---|
| Ratón | 25 | 39 |

Todas las expresiones usan los valores **anteriores** al cambio.

## DELETE

```sql
DELETE FROM clientes WHERE nombre = 'Inés';
SELECT count(*) AS quedan FROM clientes;
```

| quedan |
|---|
| 8 |

Un cliente con pedidos no se puede borrar: la clave foránea lo impide.

```sql
DELETE FROM clientes WHERE nombre = 'Ana';
```

```text
Error: FOREIGN KEY constraint failed
```

## El WHERE olvidado

Sin `WHERE`, `UPDATE` y `DELETE` afectan a **toda** la tabla, sin preguntar. Tres costumbres que
evitan disgustos:

1. Escribe primero un `SELECT` con ese `WHERE` y mira qué filas salen.
2. Cambia `SELECT *` por `DELETE`, o por `UPDATE … SET`.
3. Hazlo dentro de una transacción, para poder deshacerlo:

```sql
BEGIN;
DELETE FROM lineas;
SELECT count(*) AS dentro FROM lineas;
```

| dentro |
|---|
| 0 |

```sql
ROLLBACK;
SELECT count(*) AS despues FROM lineas;
```

| despues |
|---|
| 19 |

## Borrado lógico

A veces no se quiere perder el dato, solo dejar de mostrarlo. Se añade una columna como
`borrado_en` y se rellena con la fecha. A cambio, todas las consultas deben acordarse de
filtrarla.

Sigue con [upsert, RETURNING e INSERT desde una consulta](upsert.md).
