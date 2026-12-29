# Filtrar filas con WHERE

`WHERE` se queda con las filas que cumplen una condición.

```sql
SELECT nombre, precio FROM productos WHERE precio >= 100 AND stock > 0;
```

| nombre | precio |
|---|---|
| Portátil | 900 |
| Silla | 120 |

| Operador | Significado |
|---|---|
| `=`, `<>` | igual, distinto (`!=` también vale) |
| `<`, `<=`, `>`, `>=` | comparaciones |
| `AND`, `OR`, `NOT` | combinar condiciones |

## AND va antes que OR

```sql
SELECT nombre, categoria_id, precio
FROM productos
WHERE categoria_id = 1 OR categoria_id = 2 AND precio > 100;
```

| nombre | categoria_id | precio |
|---|---|---|
| Portátil | 1 | 900 |
| Ratón | 1 | 20 |
| Teclado | 1 | 45 |
| Monitor | 1 | 180 |
| Silla | 2 | 120 |

Se han colado el ratón y el teclado: la condición del precio solo afecta a la categoría 2.
Con paréntesis se dice lo que se quería:

```sql
SELECT nombre, categoria_id, precio
FROM productos
WHERE (categoria_id = 1 OR categoria_id = 2) AND precio > 100;
```

| nombre | categoria_id | precio |
|---|---|---|
| Portátil | 1 | 900 |
| Monitor | 1 | 180 |
| Silla | 2 | 120 |

## Listas y rangos

`IN` compara con varios valores y `BETWEEN`, con un rango que **incluye los dos extremos**.

```sql
SELECT nombre, ciudad FROM clientes WHERE ciudad IN ('Quito', 'Cusco');
```

| nombre | ciudad |
|---|---|
| Bruno | Quito |
| Elena | Quito |
| Gabi | Cusco |

```sql
SELECT nombre, precio FROM productos WHERE precio BETWEEN 35 AND 60;
```

| nombre | precio |
|---|---|
| Teclado | 45 |
| Lámpara | 35 |
| Cafetera | 60 |
| Tarjeta regalo | 50 |

Con fechas que llevan hora, `BETWEEN` pierde casi todo el último día. Es más seguro
`fecha >= '2026-01-01' AND fecha < '2026-02-01'`.

## Buscar en un texto

En `LIKE`, `%` es cualquier texto, también vacío, y `_`, un solo carácter.

```sql
SELECT nombre FROM productos WHERE nombre LIKE '%or%';
```

| nombre |
|---|
| Portátil |
| Monitor |

| Patrón | Encuentra |
|---|---|
| `'Ca%'` | lo que empieza por «Ca» |
| `'%a'` | lo que termina en «a» |
| `'_a%'` | lo que tiene una «a» en segundo lugar |

En SQLite y MySQL, `LIKE` no distingue mayúsculas, aunque en SQLite solo con las letras sin
tilde. En PostgreSQL sí distingue, y para ignorarlas está `ILIKE`.

Sigue con [NULL: el valor que falta](nulos.md).
