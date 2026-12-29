# Transacciones

Una transacción agrupa varias sentencias para que se cumplan **todas o ninguna**.

Vender un producto son dos cambios: apuntar la línea y descontar el stock. Si el programa falla
entre los dos, los datos quedan mal.

```sql
BEGIN;
INSERT INTO lineas (pedido_id, producto_id, cantidad, precio) VALUES (12, 1, 2, 900);
UPDATE productos SET stock = stock - 2 WHERE id = 1;
COMMIT;

SELECT stock FROM productos WHERE id = 1;
```

| stock |
|---|
| 3 |

`COMMIT` confirma los cambios y `ROLLBACK` los descarta:

```sql
BEGIN;
UPDATE productos SET precio = 1;
ROLLBACK;

SELECT max(precio) AS mas_caro FROM productos;
```

| mas_caro |
|---|
| 900 |

Fuera de una transacción, cada sentencia es una por sí sola: un `UPDATE` de mil filas las cambia
todas o ninguna.

## ACID

| Letra | Propiedad | Significa |
|---|---|---|
| A | atomicidad | todo o nada |
| C | consistencia | se pasa de un estado válido a otro válido |
| I | aislamiento | no se ven los cambios a medias de los demás |
| D | durabilidad | lo confirmado sobrevive a un corte de luz |

## Cuando algo falla

El patrón, en cualquier lenguaje:

```python
import sqlite3

conexion = sqlite3.connect("tienda.db")
try:
    with conexion:  # COMMIT al salir, ROLLBACK si hay un error
        conexion.execute("UPDATE productos SET stock = stock - 1 WHERE id = 2")
        conexion.execute("UPDATE productos SET stock = stock - 99 WHERE id = 3")
except sqlite3.IntegrityError as error:
    print("Nada ha cambiado:", error)
```

En SQLite, un error deshace la sentencia que falla, pero la transacción **sigue abierta**. En
PostgreSQL queda anulada y solo admite `ROLLBACK`. En los dos casos, el programa debe deshacerla.

## Puntos de guardado

`SAVEPOINT` permite deshacer solo una parte:

```sql
BEGIN;
UPDATE productos SET stock = 100 WHERE id = 1;
SAVEPOINT antes_de_probar;
DELETE FROM lineas;
ROLLBACK TO antes_de_probar;
COMMIT;

SELECT (SELECT stock FROM productos WHERE id = 1) AS stock, count(*) AS lineas FROM lineas;
```

| stock | lineas |
|---|---|
| 100 | 20 |

## Consejos

- Que sean **cortas**: mientras están abiertas, bloquean a otros.
- No esperes dentro a una persona ni a un servicio externo.
- Un correo enviado no se deshace. Envíalo después del `COMMIT`.
- Agrupar muchos `INSERT` en una transacción es mucho más rápido que confirmarlos uno a uno.

Sigue con [concurrencia y aislamiento](concurrencia.md).
