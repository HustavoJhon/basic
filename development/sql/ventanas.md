# Funciones de ventana

`GROUP BY` reduce cada grupo a una fila. Una función de **ventana** calcula sobre un grupo de
filas, pero **las conserva todas**.

```sql
SELECT nombre, puesto, sueldo,
    round(avg(sueldo) OVER (PARTITION BY puesto)) AS media_puesto
FROM empleados
WHERE puesto <> 'dirección'
ORDER BY puesto, nombre;
```

| nombre | puesto | sueldo | media_puesto |
|---|---|---|---|
| Lucía | sistemas | 3800 | 2825.0 |
| Paula | sistemas | 2900 | 2825.0 |
| Saúl | sistemas | 1900 | 2825.0 |
| Óscar | sistemas | 2700 | 2825.0 |
| Iván | ventas | 2100 | 2467.0 |
| Nora | ventas | 2100 | 2467.0 |
| Tomás | ventas | 3200 | 2467.0 |

`OVER` la convierte en función de ventana y `PARTITION BY` separa los grupos. Con `OVER ()` el
grupo es todo el resultado.

## Numerar y clasificar

```sql
SELECT nombre, sueldo,
    row_number() OVER (ORDER BY sueldo DESC, id) AS numero,
    rank()       OVER (ORDER BY sueldo DESC)     AS puesto,
    dense_rank() OVER (ORDER BY sueldo DESC)     AS sin_huecos
FROM empleados
WHERE sueldo < 3000
ORDER BY numero;
```

| nombre | sueldo | numero | puesto | sin_huecos |
|---|---|---|---|---|
| Paula | 2900 | 1 | 1 | 1 |
| Óscar | 2700 | 2 | 2 | 2 |
| Iván | 2100 | 3 | 3 | 3 |
| Nora | 2100 | 4 | 3 | 3 |
| Saúl | 1900 | 5 | 5 | 4 |

| Función | En un empate |
|---|---|
| `row_number` | numera todas las filas, sin repetir |
| `rank` | repite el número y deja un hueco |
| `dense_rank` | repite el número, sin hueco |

## Los primeros de cada grupo

Una ventana se calcula después del `WHERE`, así que no se puede filtrar por ella en la misma
consulta. Se hace en dos pasos:

```sql
WITH clasificados AS (
    SELECT nombre, categoria_id, precio,
        row_number() OVER (PARTITION BY categoria_id ORDER BY precio DESC, id) AS orden
    FROM productos
    WHERE categoria_id IS NOT NULL
)
SELECT categoria_id, nombre, precio
FROM clasificados
WHERE orden <= 2
ORDER BY categoria_id, orden;
```

| categoria_id | nombre | precio |
|---|---|---|
| 1 | Portátil | 900 |
| 1 | Monitor | 180 |
| 2 | Silla | 120 |
| 2 | Cuaderno | 4 |
| 3 | Cafetera | 60 |
| 3 | Lámpara | 35 |

Es la respuesta habitual a «los N mejores de cada…» y a «el último registro de cada…».

## Porcentaje sobre el total

```sql
SELECT nombre, stock,
    round(100.0 * stock / sum(stock) OVER (), 1) AS porcentaje
FROM productos
WHERE stock > 0
ORDER BY stock DESC
LIMIT 3;
```

| nombre | stock | porcentaje |
|---|---|---|
| Bolígrafo | 500 | 56.0 |
| Cuaderno | 200 | 22.4 |
| Tarjeta regalo | 100 | 11.2 |

`LIMIT` actúa al final: el total incluye todos los productos, no solo los tres que se ven.

Sigue con [ventanas: acumulados y comparaciones](acumulados.md).
