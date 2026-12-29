# Tipos de datos en SQL

El tipo de una columna dice qué valores admite, cómo se comparan y qué operaciones tienen
sentido.

## Los más usados

| Para guardar | PostgreSQL | SQLite |
|---|---|---|
| enteros | `integer`, `bigint` | `INTEGER` |
| decimales exactos (dinero) | `numeric(10, 2)` | `INTEGER` en céntimos |
| decimales aproximados | `double precision` | `REAL` |
| texto | `text`, `varchar(80)` | `TEXT` |
| verdadero o falso | `boolean` | `INTEGER` con 0 y 1 |
| fecha | `date` | `TEXT` como `2026-05-31` |
| fecha y hora | `timestamptz` | `TEXT` |
| datos binarios | `bytea` | `BLOB` |
| documentos | `jsonb` | `TEXT` con JSON |

## Dinero

Los decimales aproximados pierden precisión:

```sql
SELECT 0.1 + 0.2 = 0.3 AS iguales, round(0.1 + 0.2, 2) AS redondeado;
```

| iguales | redondeado |
|---|---|
| 0 | 0.3 |

`0` significa falso. Para el dinero se usa un decimal exacto o un entero en céntimos, nunca
`REAL` ni `float`.

## La división entre enteros

Dos enteros dan un entero, sin decimales. Basta con que uno sea decimal para evitarlo.

```sql
SELECT 7 / 2 AS entera, 7 / 2.0 AS decimal, 7 % 2 AS resto;
```

| entera | decimal | resto |
|---|---|---|
| 3 | 3.5 | 1 |

## Convertir

`CAST` cambia de tipo:

```sql
SELECT CAST('42' AS INTEGER) + 1 AS numero, CAST(3.9 AS INTEGER) AS sin_decimales;
```

| numero | sin_decimales |
|---|---|
| 43 | 3 |

Un número guardado como texto se ordena mal, porque se compara letra a letra:

```sql
SELECT '9' > '10' AS como_texto, 9 > 10 AS como_numero;
```

| como_texto | como_numero |
|---|---|
| 1 | 0 |

## SQLite es más flexible

En SQLite una columna acepta valores de otro tipo, salvo que la tabla sea `STRICT`. Los demás
motores siempre lo rechazan.

```sql
CREATE TABLE medidas (valor INTEGER) STRICT;
INSERT INTO medidas VALUES ('mucho');
```

```text
Error: cannot store TEXT value in INTEGER column medidas.valor
```

## Elegir bien

- Un teléfono o un código postal es **texto**: no se suma y puede empezar por cero.
- Una fecha es una fecha, no un texto como `31/05/2026`, que ni se ordena ni se resta.
- Un valor de una lista cerrada, como el estado de un pedido, se limita con `CHECK` o con
  otra tabla.
- Pon el tamaño de un `varchar` solo si hay un límite real.

Sigue con [consultar con SELECT](select.md).
