# Resumir con funciones de agregación

Una función de agregación convierte muchas filas en un solo valor.

```sql
SELECT
    count(*)              AS productos,
    sum(stock)            AS unidades,
    min(precio)           AS mas_barato,
    max(precio)           AS mas_caro,
    round(avg(precio), 2) AS media
FROM productos;
```

| productos | unidades | mas_barato | mas_caro | media |
|---|---|---|---|---|
| 10 | 893 | 2 | 900 | 141.6 |

`WHERE` actúa antes: solo se resumen las filas que deja pasar.

## Contar

| Expresión | Cuenta |
|---|---|
| `count(*)` | filas |
| `count(correo)` | filas donde `correo` no es nulo |
| `count(DISTINCT ciudad)` | valores distintos |

```sql
SELECT count(*) AS clientes, count(correo) AS con_correo, count(DISTINCT ciudad) AS ciudades
FROM clientes;
```

| clientes | con_correo | ciudades |
|---|---|---|
| 8 | 6 | 4 |

## Los nulos se ignoran

`sum`, `avg`, `min` y `max` no tienen en cuenta los `NULL`. En una media eso cambia el
resultado: la media de 10 y `NULL` es 10, no 5.

Sin filas, `count` da 0, pero las demás dan `NULL`:

```sql
SELECT count(*) AS cuantos, sum(precio) AS suma, coalesce(sum(precio), 0) AS suma_segura
FROM productos
WHERE precio > 5000;
```

| cuantos | suma | suma_segura |
|---|---|---|
| 0 | `NULL` | 0 |

## Unir textos

```sql
SELECT group_concat(nombre, ', ' ORDER BY nombre) AS en_lima
FROM clientes
WHERE ciudad = 'Lima';
```

| en_lima |
|---|
| Ana, Carla, Fabio |

En PostgreSQL se llama `string_agg`.

## No mezclar filas y resúmenes

`SELECT nombre, max(precio) FROM productos` parece pedir el producto más caro, pero mezcla un
valor por fila con uno por tabla. PostgreSQL lo rechaza:

```postgresql
SELECT nombre, max(precio) FROM productos;
```

SQLite lo admite y devuelve la fila del máximo, un comportamiento propio en el que no conviene
confiar. La forma portable es ordenar y quedarse con una:

```sql
SELECT nombre, precio FROM productos ORDER BY precio DESC LIMIT 1;
```

| nombre | precio |
|---|---|
| Portátil | 900 |

Sigue con [agrupar con GROUP BY](agrupar.md).
