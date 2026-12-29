# El modelo relacional

Una base de datos relacional guarda la información en **tablas** y las conecta por sus
valores. SQL es el lenguaje para definirlas, cambiarlas y consultarlas.

## Tablas, filas y columnas

Cada tabla describe un solo tipo de cosa. Una **fila** es un caso concreto y una
**columna**, un dato que tienen todas.

```sql
SELECT id, nombre, ciudad FROM clientes WHERE id <= 3;
```

| id | nombre | ciudad |
|---|---|---|
| 1 | Ana | Lima |
| 2 | Bruno | Quito |
| 3 | Carla | Lima |

Tres reglas que conviene recordar:

- cada celda contiene **un solo valor**, no una lista;
- todas las filas tienen las mismas columnas, aunque algún valor falte (`NULL`);
- las filas **no tienen orden**: si importa, se pide al consultar.

## Clave primaria

Identifica cada fila: no se repite y nunca falta. Suele ser un número sin significado
(`id`), porque los datos reales cambian: una persona cambia de correo o de nombre, pero su
`id` sigue siendo el mismo.

## Clave foránea

Es una columna que guarda la clave primaria de otra tabla. Así se relacionan.

```sql
SELECT id, cliente_id, fecha FROM pedidos WHERE id <= 3;
```

| id | cliente_id | fecha |
|---|---|---|
| 1 | 1 | 2026-01-05 |
| 2 | 2 | 2026-01-12 |
| 3 | 1 | 2026-01-28 |

Los pedidos 1 y 3 son del cliente 1: Ana. Su nombre no se copia en el pedido. Si cambia, se
corrige en un solo sitio.

La base de datos vigila esa relación y rechaza un pedido de un cliente que no existe:

```sql
INSERT INTO pedidos (cliente_id, fecha, estado) VALUES (99, '2026-05-01', 'pendiente');
```

```text
Error: FOREIGN KEY constraint failed
```

## Tipos de relación

| Relación | Ejemplo | Cómo se guarda |
|---|---|---|
| Uno a muchos | un cliente, muchos pedidos | la clave foránea va en el lado «muchos» |
| Muchos a muchos | un pedido, muchos productos, y al revés | una tabla intermedia (`lineas`) |
| Uno a uno | una persona, un pasaporte | clave foránea que no se puede repetir |

## Un lenguaje declarativo

En SQL se escribe **qué** se quiere, no cómo obtenerlo. El motor decide si recorre la tabla
o usa un índice. Por eso la misma consulta sirve con cien filas o con cien millones.

Las órdenes se agrupan en familias:

| Familia | Para qué | Órdenes |
|---|---|---|
| Consulta | leer | `SELECT` |
| DML | cambiar datos | `INSERT`, `UPDATE`, `DELETE` |
| DDL | cambiar la estructura | `CREATE`, `ALTER`, `DROP` |
| Transacciones | agrupar cambios | `BEGIN`, `COMMIT`, `ROLLBACK` |
| Permisos | quién puede qué | `GRANT`, `REVOKE` |

Sigue con [primeros pasos con SQL](primeros_pasos.md).
