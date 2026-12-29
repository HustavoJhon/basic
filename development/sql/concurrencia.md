# Concurrencia y aislamiento

Varias personas usan la base de datos a la vez. El **aislamiento** decide qué ve cada
transacción de las demás.

## La actualización perdida

Quedan 5 portátiles y dos ventas ocurren a la vez:

| Venta A | Venta B |
|---|---|
| lee `stock`: 5 | |
| | lee `stock`: 5 |
| guarda 5 − 1 = 4 | |
| | guarda 5 − 1 = 4 |

Se han vendido dos y el stock dice 4. El fallo es calcular en el programa con un dato que ya ha
cambiado. Hay tres soluciones.

**1. Calcular en la base de datos.** La más simple y la primera opción. La condición evita vender
lo que no hay:

```sql
UPDATE productos SET stock = stock - 1 WHERE id = 1 AND stock >= 1 RETURNING stock;
```

| stock |
|---|
| 4 |

Si no devuelve ninguna fila, no quedaba stock.

**2. Bloquear la fila al leerla.** Los demás esperan al `COMMIT`:

```postgresql
BEGIN;
SELECT stock FROM productos WHERE id = 1 FOR UPDATE;
UPDATE productos SET stock = stock - 1 WHERE id = 1;
COMMIT;
```

**3. Comprobar la versión.** Es el bloqueo **optimista**: no bloquea, pero detecta que alguien se
adelantó. Conviene cuando una persona edita un formulario durante minutos.

```sql
ALTER TABLE productos ADD COLUMN version INTEGER NOT NULL DEFAULT 1;

UPDATE productos SET precio = 850, version = version + 1
WHERE id = 1 AND version = 1
RETURNING version;
```

| version |
|---|
| 2 |

Si otro la cambió antes, su versión ya no es 1 y no se actualiza nada. Entonces se vuelve a leer y
se reintenta.

## Problemas de lectura

| Problema | Qué ocurre |
|---|---|
| lectura sucia | se ve un cambio que otro aún no ha confirmado |
| lectura no repetible | la misma fila cambia entre dos lecturas |
| lectura fantasma | aparecen filas nuevas al repetir una consulta |

## Niveles de aislamiento

| Nivel | Evita |
|---|---|
| `READ COMMITTED` | lecturas sucias |
| `REPEATABLE READ` | además, las no repetibles |
| `SERIALIZABLE` | todo: el resultado es como si fueran una detrás de otra |

PostgreSQL usa `READ COMMITTED` por defecto y MySQL, `REPEATABLE READ`. Cuanto más estricto, más
transacciones fallan por conflicto, y el programa debe **reintentarlas**.

```postgresql
BEGIN ISOLATION LEVEL SERIALIZABLE;
SELECT sum(stock) FROM productos;
COMMIT;
```

SQLite solo permite una escritura a la vez. Con `PRAGMA journal_mode = WAL`, los demás pueden
seguir leyendo mientras tanto.

## Interbloqueos

A tiene la fila 1 y espera la 2; B tiene la 2 y espera la 1. Ninguna puede avanzar, y el motor
cancela una de ellas. Se evita accediendo siempre a las filas en el **mismo orden**, por ejemplo
por `id`, y con transacciones cortas.

Sigue con [índices](indices.md).
