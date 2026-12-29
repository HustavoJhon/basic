# Índices

Un índice es una copia ordenada de una o varias columnas, con la posición de cada fila. Como el
índice de un libro, evita recorrerlo entero.

Sin índice, buscar los pedidos de un cliente revisa toda la tabla (`SCAN`):

```sql
EXPLAIN QUERY PLAN SELECT * FROM pedidos WHERE cliente_id = 1;
```

```text
SCAN pedidos
```

```sql
CREATE INDEX pedidos_cliente ON pedidos (cliente_id);
EXPLAIN QUERY PLAN SELECT * FROM pedidos WHERE cliente_id = 1;
```

```text
SEARCH pedidos USING INDEX pedidos_cliente (cliente_id=?)
```

`SEARCH` va directamente a las filas. En un millón de filas, son unas veinte comparaciones en
lugar de un millón.

## Qué lleva índice

- La clave primaria y las columnas `UNIQUE` ya lo tienen.
- Las **claves foráneas**, que se usan en cada `JOIN`.
- Las columnas por las que se filtra o se ordena a menudo.

## Varias columnas

El orden importa. Un índice por `(estado, fecha)` está ordenado primero por estado y, dentro de
cada uno, por fecha, como una guía por apellido y nombre.

```sql
CREATE INDEX pedidos_estado_fecha ON pedidos (estado, fecha);
EXPLAIN QUERY PLAN
SELECT id FROM pedidos WHERE estado = 'enviado' AND fecha >= '2026-03-01';
```

```text
SEARCH pedidos USING COVERING INDEX pedidos_estado_fecha (estado=? AND fecha>?)
```

| Condición | ¿Lo usa? |
|---|---|
| `estado = …` | sí |
| `estado = … AND fecha > …` | sí, con las dos |
| `fecha > …` | no: falta la primera columna |

La regla: primero las columnas que se comparan con `=` y después la del rango o el orden.

## Condiciones que no lo aprovechan

Un índice guarda los valores de la columna, no los de una función aplicada a ella:

```sql
CREATE INDEX pedidos_fecha ON pedidos (fecha);
EXPLAIN QUERY PLAN SELECT id FROM pedidos WHERE strftime('%Y', fecha) = '2026';
```

```text
SCAN pedidos USING COVERING INDEX pedidos_fecha
```

`SCAN` indica que lo recorre entero. Con un rango sí busca:

```sql
EXPLAIN QUERY PLAN SELECT id FROM pedidos WHERE fecha >= '2026-01-01' AND fecha < '2027-01-01';
```

```text
SEARCH pedidos USING COVERING INDEX pedidos_fecha (fecha>? AND fecha<?)
```

Tampoco ayuda en `LIKE '%texto'`, que empieza por un comodín: no se sabe por dónde buscar.

## Índices especiales

```sql
-- Único: además de buscar, impide repetidos
CREATE UNIQUE INDEX productos_nombre ON productos (nombre);

-- Parcial: solo las filas que interesan
CREATE INDEX pedidos_pendientes ON pedidos (fecha) WHERE estado = 'pendiente';

-- De expresión: guarda el resultado de la función
CREATE INDEX clientes_correo ON clientes (lower(correo));
```

## No son gratis

Cada índice ocupa espacio y hay que actualizarlo en cada `INSERT`, `UPDATE` y `DELETE`. Tampoco
sirve en una tabla pequeña ni en una columna con pocos valores distintos, porque leerla entera
cuesta lo mismo. Crea los que pidan tus consultas y borra los que nadie use.

Sigue con [planes de ejecución y rendimiento](planes.md).
