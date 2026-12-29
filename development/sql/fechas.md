# Fechas en SQL

SQLite no tiene un tipo fecha: guarda textos con el formato **ISO**, `AAAA-MM-DD`. Va del año
al día, así que el orden alfabético coincide con el cronológico.

```sql
SELECT id, fecha FROM pedidos
WHERE fecha >= '2026-02-01' AND fecha < '2026-03-01'
ORDER BY fecha, id;
```

| id | fecha |
|---|---|
| 4 | 2026-02-02 |
| 5 | 2026-02-14 |
| 6 | 2026-02-14 |

Este rango, con el principio incluido y el final no, funciona igual con horas, en febrero y
en años bisiestos.

## Sacar una parte

```sql
SELECT id, strftime('%Y', fecha) AS anio, strftime('%m', fecha) AS mes
FROM pedidos
WHERE id <= 2;
```

| id | anio | mes |
|---|---|---|
| 1 | 2026 | 01 |
| 2 | 2026 | 01 |

| Código | Parte |
|---|---|
| `%Y`, `%m`, `%d` | año, mes, día |
| `%H`, `%M`, `%S` | hora, minuto, segundo |
| `%w` | día de la semana: 0 es domingo |
| `%Y-%m` | año y mes juntos, útil para agrupar |

El resultado es texto: `'01'`, no `1`.

## Sumar y restar

```sql
SELECT
    date('2026-01-31', '+7 days')        AS en_una_semana,
    date('2026-01-31', 'start of month') AS primer_dia,
    date('2026-01-31', 'start of month', '+1 month', '-1 day') AS ultimo_dia;
```

| en_una_semana | primer_dia | ultimo_dia |
|---|---|---|
| 2026-02-07 | 2026-01-01 | 2026-01-31 |

`date('now')` es la fecha de hoy, en hora UTC.

Los días entre dos fechas se obtienen con `julianday`:

```sql
SELECT julianday('2026-03-10') - julianday('2026-01-12') AS dias;
```

| dias |
|---|
| 57.0 |

## En PostgreSQL

Tiene tipos y operadores propios, más claros:

```postgresql
SELECT
    DATE '2026-01-31' + 7                    AS en_una_semana,
    date_trunc('month', DATE '2026-01-31')   AS primer_dia,
    extract(month FROM DATE '2026-01-31')    AS mes,
    DATE '2026-03-10' - DATE '2026-01-12'    AS dias;
```

| Para | SQLite | PostgreSQL | MySQL |
|---|---|---|---|
| hoy | `date('now')` | `current_date` | `curdate()` |
| sumar un mes | `date(f, '+1 month')` | `f + interval '1 month'` | `date_add(f, interval 1 month)` |
| año y mes | `strftime('%Y-%m', f)` | `to_char(f, 'YYYY-MM')` | `date_format(f, '%Y-%m')` |

## Zonas horarias

Guarda los instantes en UTC y conviértelos a la hora local al mostrarlos. En PostgreSQL, usa
`timestamptz` y no `timestamp`. Una fecha sin hora, como un cumpleaños, no lleva zona.

Sigue con [condiciones con CASE](condicionales.md).
