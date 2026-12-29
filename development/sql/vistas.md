# Vistas y disparadores

## Vistas

Una vista es una consulta con nombre. No guarda datos: se calcula cada vez que se usa.

```sql
CREATE VIEW totales AS
SELECT p.id AS pedido_id, p.cliente_id, p.estado, sum(l.cantidad * l.precio) AS importe
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
GROUP BY p.id;

SELECT * FROM totales WHERE importe > 500;
```

| pedido_id | cliente_id | estado | importe |
|---|---|---|---|
| 1 | 1 | entregado | 870 |
| 9 | 4 | enviado | 965 |

Sirve para tres cosas:

- **no repetir** la misma lógica en veinte consultas;
- **ocultar** columnas: dar acceso a una vista sin el sueldo, pero no a la tabla;
- **mantener** un nombre estable mientras las tablas cambian por debajo.

Siempre muestra los datos actuales:

```sql
UPDATE lineas SET cantidad = 2 WHERE pedido_id = 1 AND producto_id = 1;
SELECT importe FROM totales WHERE pedido_id = 1;
```

| importe |
|---|
| 1720 |

Una vista sobre otra vista sobre otra vista acaba siendo lenta y difícil de entender. Una capa
suele bastar.

## Vistas materializadas

PostgreSQL puede guardar el resultado. Es rápida de leer, pero queda anticuada hasta que se
actualiza:

```postgresql
CREATE MATERIALIZED VIEW ventas_por_producto AS
SELECT producto_id, sum(cantidad) AS unidades FROM lineas GROUP BY producto_id;

REFRESH MATERIALIZED VIEW ventas_por_producto;
```

## Disparadores

Un disparador (*trigger*) ejecuta SQL cuando cambia una tabla. `NEW` es la fila nueva y `OLD`,
la anterior.

```sql
CREATE TABLE cambios_precio (
    producto_id INTEGER NOT NULL,
    antes       INTEGER NOT NULL,
    despues     INTEGER NOT NULL
);

CREATE TRIGGER anotar_precio
AFTER UPDATE OF precio ON productos
WHEN OLD.precio <> NEW.precio
BEGIN
    INSERT INTO cambios_precio VALUES (OLD.id, OLD.precio, NEW.precio);
END;

UPDATE productos SET precio = 25 WHERE id = 2;
UPDATE productos SET precio = 45 WHERE id = 3;
SELECT * FROM cambios_precio;
```

| producto_id | antes | despues |
|---|---|---|
| 2 | 20 | 25 |

El teclado ya costaba 45: la condición `WHEN` evita anotar un cambio que no lo es.

También pueden rechazar una operación:

```sql
CREATE TRIGGER pedido_cerrado
BEFORE UPDATE ON pedidos
WHEN OLD.estado = 'entregado'
BEGIN
    SELECT RAISE(ABORT, 'un pedido entregado no se cambia');
END;

UPDATE pedidos SET estado = 'cancelado' WHERE id = 1;
```

```text
Error: un pedido entregado no se cambia
```

## Cuándo usarlos

Un disparador actúa sin que se vea en el código de la aplicación, y eso sorprende a quien busca un
error. Úsalos para auditoría o para mantener un dato derivado. Las reglas simples van mejor en
`CHECK` y las del negocio, en la aplicación.

Sigue con [transacciones](transacciones.md).
