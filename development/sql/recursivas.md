# Consultas recursivas

Una CTE recursiva se usa a sí misma. Sirve para recorrer jerarquías y para generar series.

```sql
WITH RECURSIVE numeros (n) AS (
    SELECT 1            -- punto de partida
    UNION ALL
    SELECT n + 1        -- paso: usa las filas anteriores
    FROM numeros
    WHERE n < 5         -- condición de parada
)
SELECT group_concat(n, ' ') AS serie FROM numeros;
```

| serie |
|---|
| 1 2 3 4 5 |

El paso se repite con las filas nuevas hasta que no produce ninguna. Sin condición de parada no
termina nunca.

## Recorrer una jerarquía

Todas las personas a cargo de Lucía, a cualquier nivel:

```sql
WITH RECURSIVE equipo AS (
    SELECT id, nombre, 0 AS nivel
    FROM empleados
    WHERE nombre = 'Lucía'
    UNION ALL
    SELECT e.id, e.nombre, equipo.nivel + 1
    FROM empleados AS e
    JOIN equipo ON e.jefe_id = equipo.id
)
SELECT nombre, nivel FROM equipo ORDER BY nivel, nombre;
```

| nombre | nivel |
|---|---|
| Lucía | 0 |
| Paula | 1 |
| Óscar | 1 |
| Saúl | 2 |

Un `JOIN` normal solo baja un nivel. Esta consulta baja los que haya.

## Guardar el camino

```sql
WITH RECURSIVE arbol AS (
    SELECT id, nombre AS camino FROM empleados WHERE jefe_id IS NULL
    UNION ALL
    SELECT e.id, arbol.camino || ' > ' || e.nombre
    FROM empleados AS e
    JOIN arbol ON e.jefe_id = arbol.id
)
SELECT camino FROM arbol ORDER BY camino;
```

| camino |
|---|
| Rosa |
| Rosa > Lucía |
| Rosa > Lucía > Paula |
| Rosa > Lucía > Óscar |
| Rosa > Lucía > Óscar > Saúl |
| Rosa > Tomás |
| Rosa > Tomás > Iván |
| Rosa > Tomás > Nora |

Al ordenar por el camino, cada persona queda debajo de su jefe.

## Rellenar huecos

Los días sin pedidos no aparecen al agrupar. Se genera el calendario y se une con `LEFT JOIN`:

```sql
WITH RECURSIVE dias (dia) AS (
    SELECT '2026-04-04'
    UNION ALL
    SELECT date(dia, '+1 day') FROM dias WHERE dia < '2026-04-07'
)
SELECT d.dia, count(p.id) AS pedidos
FROM dias AS d
LEFT JOIN pedidos AS p ON p.fecha = d.dia
GROUP BY d.dia
ORDER BY d.dia;
```

| dia | pedidos |
|---|---|
| 2026-04-04 | 0 |
| 2026-04-05 | 0 |
| 2026-04-06 | 2 |
| 2026-04-07 | 0 |

PostgreSQL tiene `generate_series` para esto.

## Ciclos

Si los datos forman un círculo (A manda sobre B y B sobre A), no termina. `UNION` en lugar de
`UNION ALL` descarta las filas ya vistas y corta el ciclo, siempre que no lleven una columna que
cambie, como `nivel`. Limitar el nivel es otra protección: `WHERE nivel < 20`.

Sigue con [funciones de ventana](ventanas.md).
