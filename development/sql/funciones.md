# Funciones de texto y números

Una función recibe valores de la fila y devuelve otro. Se usa en `SELECT`, `WHERE` y
`ORDER BY`.

## Texto

```sql
SELECT
    upper(nombre)         AS mayusculas,
    length(nombre)        AS letras,
    substr(nombre, 1, 3)  AS inicio,
    replace(nombre, 'a', '4') AS cambiado
FROM productos
WHERE id IN (2, 7);
```

| mayusculas | letras | inicio | cambiado |
|---|---|---|---|
| RATóN | 5 | Rat | R4tón |
| SILLA | 5 | Sil | Sill4 |

| Función | Resultado |
|---|---|
| `upper`, `lower` | mayúsculas, minúsculas |
| `trim(texto)` | sin espacios al principio ni al final |
| `length(texto)` | número de caracteres |
| `substr(texto, inicio, cuántos)` | un trozo; empieza en 1, no en 0 |
| `replace(texto, viejo, nuevo)` | cambia todas las apariciones |
| `instr(texto, buscado)` | posición, o 0; en PostgreSQL es `strpos` |

En SQLite, `upper` y `lower` no cambian las letras con tilde ni la ñ:

```sql
SELECT upper('lápiz') AS en_sqlite;
```

| en_sqlite |
|---|
| LáPIZ |

Se combinan de dentro hacia fuera. El dominio de cada correo:

```sql
SELECT nombre, substr(correo, instr(correo, '@') + 1) AS dominio
FROM clientes
WHERE id <= 2;
```

| nombre | dominio |
|---|---|
| Ana | ejemplo.com |
| Bruno | ejemplo.com |

## Números

```sql
SELECT round(12.345, 2) AS redondeo, abs(-8) AS sin_signo, max(3, 7) AS mayor;
```

| redondeo | sin_signo | mayor |
|---|---|---|
| 12.35 | 8 | 7 |

`max(a, b)` con varios argumentos es de SQLite; en los demás motores se llama `greatest`, y
`max` es solo la función de agregación.

Un porcentaje, sin caer en la división entera:

```sql
SELECT nombre, stock, round(stock * 100.0 / 893, 1) AS porcentaje
FROM productos
WHERE stock > 50;
```

| nombre | stock | porcentaje |
|---|---|---|
| Cuaderno | 200 | 22.4 |
| Bolígrafo | 500 | 56.0 |
| Tarjeta regalo | 100 | 11.2 |

## Funciones en el WHERE

Aplicar una función a la columna impide usar su índice, porque hay que calcularla en todas las
filas. `WHERE precio + 10 > 50` se escribe mejor `WHERE precio > 40`. Se explica en
[índices](indices.md).

Sigue con [fechas en SQL](fechas.md).
